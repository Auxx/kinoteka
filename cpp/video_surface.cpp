#include "video_surface.h"

#include "color_surface.h"
#include "own_subsurface.h"

#include "kinoteka/src/bridge/video.cxx.h"

#include <QtCore/QDebug>
#include <QtCore/QTimer>
#include <QtGui/QGuiApplication>
#include <QtGui/QPlatformSurfaceEvent>
#include <QtGui/QScreen>
#include <QtGui/qpa/qplatformnativeinterface.h>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>

#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <mpv/render_gl.h>
#include <wayland-client.h>
#include <wayland-egl.h>

#include "viewporter-client-protocol.h"

#include <climits>
#include <cstring>
#include <ctime>
#include <future>

#ifndef EGL_COLOR_COMPONENT_TYPE_EXT
#define EGL_COLOR_COMPONENT_TYPE_EXT 0x3339
#define EGL_COLOR_COMPONENT_TYPE_FIXED_EXT 0x333A
#define EGL_COLOR_COMPONENT_TYPE_FLOAT_EXT 0x333B
#endif

namespace {

constexpr unsigned int GL_BACK_ = 0x0405;

bool debug()
{
    static const bool on = qEnvironmentVariableIsSet("KINOTEKA_DEBUG");
    return on;
}

// The reason fallBackToQpa is given when KINOTEKA_SURFACE=qpa forces it.
constexpr const char* FORCED = "KINOTEKA_SURFACE";

// The source asked for by KINOTEKA_SURFACE: unset or own for Own, qpa to
// force the fallback (to check it on a compositor that supports Own).
SurfaceSource requested_source()
{
    const QByteArray v = qgetenv("KINOTEKA_SURFACE");
    if (v == "qpa")
        return SurfaceSource::Qpa;
    if (!v.isEmpty() && v != "own")
        qWarning("kinoteka: unknown KINOTEKA_SURFACE=%s, using own", v.constData());
    return SurfaceSource::Own;
}

// The window's wl_surface through the QPA native interface, without Qt's
// private QWaylandWindow; null if it has no platform window or no surface.
wl_surface* qpa_surface(QWindow* w)
{
    if (!w->handle())
        return nullptr;
    auto* native = QGuiApplication::platformNativeInterface();
    if (!native)
        return nullptr;
    return static_cast<wl_surface*>(native->nativeResourceForWindow("surface", w));
}

// The application's wl_display and wl_compositor through the QPA native
// interface. Not through Qt's QWaylandApplication native interface: Qt hands
// that out only to a binary built against the same revision of it (1 in Qt
// 6.10, 2 in 6.11), so a binary built against an older Qt would not find
// Wayland on a newer one. Null when not on Wayland.
void* qpa_integration_resource(const char* name)
{
    auto* native = QGuiApplication::platformNativeInterface();
    return native ? native->nativeResourceForIntegration(name) : nullptr;
}

wl_display* qpa_display()
{
    return static_cast<wl_display*>(qpa_integration_resource("wl_display"));
}

wl_compositor* qpa_compositor()
{
    return static_cast<wl_compositor*>(qpa_integration_resource("compositor"));
}

void trace(const char* name, const void* surface)
{
    if (debug())
        qInfo("kinoteka: surface event %s wl_surface 0x%llx", name,
              static_cast<unsigned long long>(reinterpret_cast<quintptr>(surface)));
}

void* get_proc_address(void*, const char* name)
{
    return reinterpret_cast<void*>(eglGetProcAddress(name));
}

void on_mpv_update(void* ctx)
{
    static_cast<KinotekaVideoSurface*>(ctx)->wake();
}

void on_frame_done(void* data, wl_callback* cb, uint32_t)
{
    wl_callback_destroy(cb);
    *static_cast<wl_callback**>(data) = nullptr;
}

const wl_callback_listener frame_listener = {on_frame_done};

// How long to wait for the compositor's frame callback before rendering
// anyway (e.g. the surface isn't visible yet, or the window is minimised).
constexpr long FRAME_TIMEOUT_NS = 100'000'000;

} // namespace

// Everything that lives on the render thread: the EGL context and surface,
// and mpv's render context.
class VideoRenderer {
public:
    explicit VideoRenderer(KinotekaVideoSurface* owner)
        : m_owner(owner)
    {
    }

    bool init()
    {
        m_wlDisplay = qpa_display();
        if (!m_wlDisplay) {
            qWarning("kinoteka: not running on Wayland");
            return false;
        }
        m_queue = wl_display_create_queue(m_wlDisplay);
        m_display = eglGetPlatformDisplay(EGL_PLATFORM_WAYLAND_KHR, m_wlDisplay, nullptr);
        if (m_display == EGL_NO_DISPLAY || !eglInitialize(m_display, nullptr, nullptr)) {
            qWarning("kinoteka: cannot initialise EGL");
            return false;
        }
        eglBindAPI(EGL_OPENGL_API);
        if (!chooseConfig())
            return false;
        m_context = eglCreateContext(m_display, m_config, EGL_NO_CONTEXT, nullptr);
        if (m_context == EGL_NO_CONTEXT
            || !eglMakeCurrent(m_display, EGL_NO_SURFACE, EGL_NO_SURFACE, m_context)) {
            qWarning("kinoteka: cannot create the EGL context (0x%x)", eglGetError());
            return false;
        }

        mpv_opengl_init_params gl_init {get_proc_address, nullptr};
        mpv_render_param params[] = {
            {MPV_RENDER_PARAM_API_TYPE, const_cast<char*>(MPV_RENDER_API_TYPE_OPENGL)},
            {MPV_RENDER_PARAM_OPENGL_INIT_PARAMS, &gl_init},
            {MPV_RENDER_PARAM_WL_DISPLAY, m_wlDisplay},
            {MPV_RENDER_PARAM_INVALID, nullptr},
        };
        int rc = mpv_render_context_create(&m_render, m_owner->m_mpv, params);
        if (rc < 0) {
            qWarning("kinoteka: mpv_render_context_create failed: %s", mpv_error_string(rc));
            m_render = nullptr;
            return false;
        }
        mpv_render_context_set_update_callback(m_render, on_mpv_update, m_owner);
        // mpv doesn't learn the default framebuffer's depth, and
        // profile=high-quality's dither-depth=auto then quantises to 8 bits.
        // FP16 needs no dithering; 10-bit dithers to 10.
        const char* dither = m_internalFormat == 0x881A ? "no" : m_internalFormat == 0x8059 ? "10" : "auto";
        mpv_set_property_string(m_owner->m_mpv, "dither-depth", dither);
        return true;
    }

    // Own: the viewport and the logical size it maps the buffer onto. Set
    // before setSurface/resize; applied with the next frame's commit.
    void setViewport(wp_viewport* v, int w, int h)
    {
        if (v == m_viewport && w == m_destW && h == m_destH)
            return;
        m_viewport = v;
        m_destW = w;
        m_destH = h;
        m_destDirty = true;
    }

    // Replaces the EGL window surface (null: none, e.g. the wl_surface is
    // about to be destroyed).
    void setSurface(wl_surface* s, int w, int h)
    {
        dropSurface();
        m_destDirty = true;
        if (!s)
            return;
        // Frame callbacks are requested through a wrapper on our own queue.
        m_frameSurface = static_cast<wl_surface*>(wl_proxy_create_wrapper(s));
        wl_proxy_set_queue(reinterpret_cast<wl_proxy*>(m_frameSurface), m_queue);
        m_window = wl_egl_window_create(s, w, h);
        m_surface = eglCreatePlatformWindowSurface(m_display, m_config, m_window, nullptr);
        if (m_surface == EGL_NO_SURFACE || !eglMakeCurrent(m_display, m_surface, m_surface, m_context)) {
            qWarning("kinoteka: cannot create the EGL window surface (0x%x)", eglGetError());
            dropSurface();
            return;
        }
        // The context was first made current without a surface, which leaves
        // the default framebuffer's draw/read buffers at GL_NONE.
        using SetBuffer = void (*)(unsigned int);
        if (auto f = reinterpret_cast<SetBuffer>(eglGetProcAddress("glDrawBuffer")))
            f(GL_BACK_);
        if (auto f = reinterpret_cast<SetBuffer>(eglGetProcAddress("glReadBuffer")))
            f(GL_BACK_);
        // Non-blocking swaps: with interval 1, NVIDIA's EGL waits for the
        // frame callback while holding a global lock, which deadlocks against
        // Qt's own EGL use on the GUI thread. Pacing comes from our own frame
        // callbacks instead (waitForFrame).
        eglSwapInterval(m_display, 0);
    }

    void resize(int w, int h)
    {
        if (m_window)
            wl_egl_window_resize(m_window, w, h, 0, 0);
    }

    void render(int w, int h, bool force)
    {
        if (!m_render)
            return;
        const uint64_t flags = mpv_render_context_update(m_render);
        if (m_surface == EGL_NO_SURFACE || (!(flags & MPV_RENDER_UPDATE_FRAME) && !force))
            return;
        // Tell mpv the real format of the window's framebuffer, or it assumes
        // 8-bit RGBA and dithers its output down to 8 bits.
        mpv_opengl_fbo fbo {0, w, h, m_internalFormat};
        int flip_y = 1;
        mpv_render_param params[] = {
            {MPV_RENDER_PARAM_OPENGL_FBO, &fbo},
            {MPV_RENDER_PARAM_FLIP_Y, &flip_y},
            {MPV_RENDER_PARAM_INVALID, nullptr},
        };
        waitForFrame();
        mpv_render_context_render(m_render, params);
        // Ask for a frame callback; the swap's commit carries the request.
        m_frame = wl_surface_frame(m_frameSurface);
        wl_callback_add_listener(m_frame, &frame_listener, &m_frame);
        // The new logical size lands in the same commit as the buffer of the
        // new size.
        if (m_viewport && m_destDirty) {
            wp_viewport_set_destination(m_viewport, m_destW, m_destH);
            m_destDirty = false;
        }
        eglSwapBuffers(m_display, m_surface);
        mpv_render_context_report_swap(m_render);
    }

    // Waits (up to FRAME_TIMEOUT_NS) until the compositor is ready for the
    // next frame, i.e. the previous frame's callback fired: vsync pacing.
    void waitForFrame()
    {
        timespec deadline;
        clock_gettime(CLOCK_MONOTONIC, &deadline);
        deadline.tv_nsec += FRAME_TIMEOUT_NS;
        deadline.tv_sec += deadline.tv_nsec / 1'000'000'000;
        deadline.tv_nsec %= 1'000'000'000;
        while (m_frame) {
            timespec now;
            clock_gettime(CLOCK_MONOTONIC, &now);
            long left = (deadline.tv_sec - now.tv_sec) * 1'000'000'000L + (deadline.tv_nsec - now.tv_nsec);
            if (left <= 0)
                break;
            timespec timeout {left / 1'000'000'000L, left % 1'000'000'000L};
            if (wl_display_dispatch_queue_timeout(m_wlDisplay, m_queue, &timeout) <= 0)
                break;
        }
        if (m_frame) { // timed out: stop waiting for that one
            wl_callback_destroy(m_frame);
            m_frame = nullptr;
        }
    }

    void shutdown()
    {
        if (m_render) {
            eglMakeCurrent(m_display, m_surface, m_surface, m_context);
            mpv_render_context_set_update_callback(m_render, nullptr, nullptr);
            mpv_render_context_free(m_render);
            m_render = nullptr;
        }
        dropSurface();
        if (m_context != EGL_NO_CONTEXT) {
            eglMakeCurrent(m_display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
            eglDestroyContext(m_display, m_context);
            m_context = EGL_NO_CONTEXT;
        }
        // No eglTerminate: the EGLDisplay is shared with Qt.
        if (m_queue) {
            wl_event_queue_destroy(m_queue);
            m_queue = nullptr;
        }
    }

private:
    bool chooseConfig()
    {
        // FP16 first: PQ needs more than 8 bits, and NVIDIA's Wayland EGL has
        // no RGB10_A2 window configs. KINOTEKA_VIDEO_BITS=8|10|16 forces one.
        const int forced = qEnvironmentVariableIntValue("KINOTEKA_VIDEO_BITS");
        for (int bits : {16, 10, 8}) {
            if (forced && bits != forced)
                continue;
            const EGLint attrs[] = {
                EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE, EGL_OPENGL_BIT,
                EGL_RED_SIZE, bits,
                EGL_GREEN_SIZE, bits,
                EGL_BLUE_SIZE, bits,
                EGL_COLOR_COMPONENT_TYPE_EXT,
                bits == 16 ? EGL_COLOR_COMPONENT_TYPE_FLOAT_EXT : EGL_COLOR_COMPONENT_TYPE_FIXED_EXT,
                EGL_NONE,
            };
            EGLint n = 0;
            EGLConfig configs[64];
            if (!eglChooseConfig(m_display, attrs, configs, 64, &n))
                continue;
            // eglChooseConfig sorts deeper configs first; take an exact match.
            for (EGLint i = 0; i < n; ++i) {
                EGLint r = 0, a = 0;
                eglGetConfigAttrib(m_display, configs[i], EGL_RED_SIZE, &r);
                eglGetConfigAttrib(m_display, configs[i], EGL_ALPHA_SIZE, &a);
                if (r == bits) {
                    m_config = configs[i];
                    // GL_RGBA16F, GL_RGB10_A2, GL_RGBA8
                    m_internalFormat = bits == 16 ? 0x881A : bits == 10 ? 0x8059 : 0x8058;
                    qInfo("kinoteka: video surface EGL config: %d bits per channel%s, alpha %d", bits,
                          bits == 16 ? " (float)" : "", a);
                    return true;
                }
            }
        }
        qWarning("kinoteka: no suitable EGL config for the video surface");
        return false;
    }

    void dropSurface()
    {
        if (m_surface != EGL_NO_SURFACE) {
            eglMakeCurrent(m_display, EGL_NO_SURFACE, EGL_NO_SURFACE, m_context);
            eglDestroySurface(m_display, m_surface);
            m_surface = EGL_NO_SURFACE;
        }
        if (m_window) {
            wl_egl_window_destroy(m_window);
            m_window = nullptr;
        }
        if (m_frame) {
            wl_callback_destroy(m_frame);
            m_frame = nullptr;
        }
        if (m_frameSurface) {
            wl_proxy_wrapper_destroy(m_frameSurface);
            m_frameSurface = nullptr;
        }
    }

    KinotekaVideoSurface* m_owner;
    EGLDisplay m_display = EGL_NO_DISPLAY;
    EGLConfig m_config = nullptr;
    int m_internalFormat = 0;
    EGLContext m_context = EGL_NO_CONTEXT;
    EGLSurface m_surface = EGL_NO_SURFACE;
    wl_egl_window* m_window = nullptr;
    mpv_render_context* m_render = nullptr;
    wl_display* m_wlDisplay = nullptr;
    wl_event_queue* m_queue = nullptr;
    wl_surface* m_frameSurface = nullptr; // wrapper on m_queue
    wl_callback* m_frame = nullptr;        // pending frame callback
    wp_viewport* m_viewport = nullptr;     // Own: owned by OwnSubsurface
    int m_destW = 1;
    int m_destH = 1;
    bool m_destDirty = false;
};

KinotekaVideoSurface::KinotekaVideoSurface(QWindow* parent, mpv_handle* mpv)
    : QWindow(parent)
    , m_mpv(mpv)
{
    // Qt never draws into this window; Kinoteka's own EGL does.
    setSurfaceType(QSurface::RasterSurface);
    // Input goes to the Qt Quick window underneath (host-owned input).
    setFlag(Qt::WindowTransparentForInput);
}

KinotekaVideoSurface::~KinotekaVideoSurface()
{
    // Runs before the wl_surface is destroyed, and before
    // mpv_terminate_destroy (which waits for the render context to be freed).
    // The render thread drops its EGL surface as it shuts down.
    if (m_thread.joinable()) {
        {
            std::lock_guard lock(m_mutex);
            m_quit = true;
        }
        m_cv.notify_all();
        m_thread.join();
    }
    m_color.reset(); // before its wl_surface goes away
    // Own: the EGL surface is gone, so the subsurface can go.
    m_own.reset();
    // Qpa: destroy the platform window (and its wl_surface) now, while this
    // object is still whole; ~QWindow would do it later, and its events would
    // reach followQpaSurface() on a half-destroyed object.
    destroy();
}

bool KinotekaVideoSurface::start()
{
    std::promise<bool> ready;
    auto started = ready.get_future();
    m_thread = std::thread([this, &ready] {
        VideoRenderer r(this);
        const bool ok = r.init();
        ready.set_value(ok);
        if (ok)
            renderLoop(r);
        r.shutdown();
    });
    if (!started.get()) {
        m_thread.join();
        return false;
    }
    if (requested_source() == SurfaceSource::Qpa) {
        fallBackToQpa(FORCED);
    } else if (parent()) {
        // No platform window, so no DevicePixelRatioChange of its own: follow
        // the main window's. The subsurface comes with showVideo(), which
        // logs the source once it is final.
        parent()->installEventFilter(this);
    }
    updateSize();
    // mpv can't measure the refresh rate through the render API; without it
    // display sync (video-sync=display-resample, interpolation) stays off.
    QWindow* top = parent() ? parent() : this;
    QObject::connect(top, &QWindow::screenChanged, this, [this] { updateDisplayFps(); });
    updateDisplayFps();
    return true;
}

void KinotekaVideoSurface::renderLoop(VideoRenderer& r)
{
    std::unique_lock lock(m_mutex);
    for (;;) {
        m_cv.wait(lock, [this] { return m_quit || m_dirty || m_resized || m_redraw || m_surfaceChanged; });
        if (m_quit)
            return;
        const int w = m_width, h = m_height;
        r.setViewport(m_viewport, m_logicalW, m_logicalH);
        const bool surfaceChanged = m_surfaceChanged;
        const bool resized = m_resized;
        const bool redraw = m_redraw;
        if (surfaceChanged) {
            // Done under the lock: setSurface(nullptr) on the GUI thread
            // waits for it before Qt destroys the wl_surface.
            r.setSurface(m_surface, w, h);
            m_surfaceChanged = false;
            m_cv.notify_all();
        }
        m_dirty = m_resized = m_redraw = false;
        lock.unlock();
        if (resized && !surfaceChanged)
            r.resize(w, h);
        r.render(w, h, resized || redraw || surfaceChanged);
        lock.lock();
    }
}

void KinotekaVideoSurface::wake()
{
    {
        std::lock_guard lock(m_mutex);
        m_dirty = true;
    }
    m_cv.notify_all();
}

// Qpa: takes the window's wl_surface if it has one already; event() follows
// it from here on.
void KinotekaVideoSurface::takeQpaSurface()
{
    if (wl_surface* s = qpa_surface(this))
        setSurface(s);
}

void KinotekaVideoSurface::setSurface(wl_surface* s)
{
    if (debug())
        qInfo() << "kinoteka: video wl_surface" << static_cast<void*>(s);
    m_guiSurface = s;
    // The colour-management object belongs to the old wl_surface.
    m_color.reset();
    if (s) {
        if (auto* display = qpa_display())
            m_color = ColorSurface::create(display, s);
        if (m_color && m_lastColor)
            m_color->set(*m_lastColor);
    }
    std::unique_lock lock(m_mutex);
    m_surface = s;
    m_surfaceChanged = true;
    m_cv.notify_all();
    if (!s) {
        // Don't let the wl_surface be destroyed while EGL still uses it.
        m_cv.wait(lock, [this] { return !m_surfaceChanged || m_quit; });
    }
}

void KinotekaVideoSurface::updateDisplayFps()
{
    QWindow* top = parent() ? parent() : this;
    QScreen* s = top->screen();
    if (!s || s->refreshRate() <= 0)
        return;
    const QByteArray fps = QByteArray::number(s->refreshRate(), 'f', 3);
    mpv_set_property_string(m_mpv, "display-fps-override", fps.constData());
    if (debug())
        qInfo("kinoteka: display-fps-override = %s (%s)", fps.constData(), qPrintable(s->name()));
}

void KinotekaVideoSurface::updateSize()
{
    const bool own = m_source == SurfaceSource::Own;
    const double dpr = own && parent() ? parent()->devicePixelRatio() : devicePixelRatio();
    const BufferSize size = kinoteka_buffer_size(width(), height(), dpr);
    const int lw = qMax(1, width()), lh = qMax(1, height());
    {
        std::lock_guard lock(m_mutex);
        if (size.w == m_width && size.h == m_height && (!own || (lw == m_logicalW && lh == m_logicalH)))
            return;
        m_width = size.w;
        m_height = size.h;
        m_logicalW = lw;
        m_logicalH = lh;
        m_resized = true;
    }
    if (debug())
        qInfo("kinoteka: video buffer %dx%d (dpr %g)", size.w, size.h, dpr);
    m_cv.notify_all();
}

bool KinotekaVideoSurface::event(QEvent* e)
{
    if (m_source == SurfaceSource::Qpa)
        followQpaSurface(e);
    switch (e->type()) {
    case QEvent::Show:
        trace("Show", qpa_surface(this));
        break;
    case QEvent::Hide:
        trace("Hide", qpa_surface(this));
        break;
    case QEvent::Expose:
        trace(isExposed() ? "Expose exposed" : "Expose unexposed", qpa_surface(this));
        break;
    case QEvent::PlatformSurface:
        trace(static_cast<QPlatformSurfaceEvent*>(e)->surfaceEventType() == QPlatformSurfaceEvent::SurfaceCreated
                  ? "PlatformSurface SurfaceCreated"
                  : "PlatformSurface SurfaceAboutToBeDestroyed",
              qpa_surface(this));
        break;
    case QEvent::DevicePixelRatioChange:
        updateSize();
        break;
    default:
        break;
    }
    return QWindow::event(e);
}

// Qpa: picks the surface up on expose and lets go of it before Qt can
// destroy it. On hide Qt sends an un-expose before the Hide event, and its
// platform window may already have dropped the wl_surface by the Hide, so
// both let go; a later expose picks the surface up again even if Qt reuses
// the address.
void KinotekaVideoSurface::followQpaSurface(QEvent* e)
{
    bool drop = false;
    switch (e->type()) {
    case QEvent::Hide:
        drop = true;
        break;
    case QEvent::PlatformSurface:
        drop = static_cast<QPlatformSurfaceEvent*>(e)->surfaceEventType()
            == QPlatformSurfaceEvent::SurfaceAboutToBeDestroyed;
        break;
    case QEvent::Expose:
        if (!isExposed()) {
            drop = true;
        } else if (wl_surface* s = qpa_surface(this); s && s != m_guiSurface) {
            setSurface(s);
        }
        break;
    default:
        break;
    }
    if (drop && m_guiSurface)
        setSurface(nullptr);
}

bool KinotekaVideoSurface::eventFilter(QObject* watched, QEvent* e)
{
    if (m_source == SurfaceSource::Own) {
        if (watched == parent())
            followParent(e);
        else if (e->type() == QEvent::Expose)
            // A sibling (the full-screen controls) was shown; Qt's raise() of
            // it doesn't know about our subsurface. After Qt is done with it.
            QTimer::singleShot(0, this, [this] { restackOwn(); });
    }
    return QWindow::eventFilter(watched, e);
}

// Own: follows the main window. Its scale sets the buffer size; its frame
// margins (when Qt draws the decorations, e.g. not in full screen) offset the
// video inside its wl_surface; a new child window (the full-screen controls)
// gets the filter that keeps it above the video. If Qt destroys its
// wl_surface, the subsurface goes first and comes back on the new one.
void KinotekaVideoSurface::followParent(QEvent* e)
{
    switch (e->type()) {
    case QEvent::DevicePixelRatioChange:
        updateSize();
        break;
    case QEvent::Expose:
    case QEvent::Resize:
        positionOwn();
        break;
    case QEvent::ChildAdded:
        // The child isn't fully constructed yet.
        QTimer::singleShot(0, this, [this] { watchSiblings(); });
        break;
    case QEvent::PlatformSurface:
        if (static_cast<QPlatformSurfaceEvent*>(e)->surfaceEventType()
            == QPlatformSurfaceEvent::SurfaceAboutToBeDestroyed) {
            destroyOwn();
        } else if (m_shown && !m_own) {
            createOwn();
        }
        break;
    default:
        break;
    }
}

void KinotekaVideoSurface::showVideo()
{
    if (m_shown)
        return;
    m_shown = true;
    if (m_source == SurfaceSource::Own) {
        if (createOwn())
            qInfo("kinoteka: video surface: own");
    } else {
        setVisible(true);
    }
}

void KinotekaVideoSurface::place(int x, int y, int w, int h)
{
    setGeometry(x, y, w, h);
    if (m_source != SurfaceSource::Own)
        return; // resizeEvent() follows
    positionOwn();
    updateSize();
}

// Own: the video's position in the main window's wl_surface: its place in
// the window's content, plus the frame margins of decorations Qt draws
// itself (QWindow::frameMargins() is those on xdg-shell; zero when the
// compositor draws them). Restacks only when it moved.
void KinotekaVideoSurface::positionOwn()
{
    if (!m_own || !parent())
        return;
    const QMargins m = parent()->frameMargins();
    const QPoint pos(x() + m.left(), y() + m.top());
    if (pos == m_ownPos)
        return;
    m_ownPos = pos;
    m_own->setPosition(pos.x(), pos.y());
    restackOwn();
}

// Own: creates the subsurface and puts the EGL on it; on failure, Qpa for the
// rest of the run.
bool KinotekaVideoSurface::createOwn()
{
    wl_display* display = qpa_display();
    wl_compositor* compositor = qpa_compositor();
    wl_surface* parentSurface = parent() ? qpa_surface(parent()) : nullptr;
    const char* why = nullptr;
    if (!display || !compositor)
        why = "not running on Wayland";
    else if (!parentSurface)
        why = "the main window has no wl_surface";
    else
        m_own = OwnSubsurface::create(display, compositor, parentSurface, &why);
    if (!m_own) {
        fallBackToQpa(why);
        return false;
    }
    trace("own subsurface created", m_own->surface());
    {
        std::lock_guard lock(m_mutex);
        m_viewport = m_own->viewport();
    }
    m_ownPos = QPoint(INT_MIN, INT_MIN);
    positionOwn(); // also restacks
    watchSiblings();
    updateSize();
    setSurface(m_own->surface()); // also tags the colour space again
    return true;
}

// Own: the EGL surface first, then the subsurface, before the main window's
// wl_surface goes.
void KinotekaVideoSurface::destroyOwn()
{
    if (!m_own)
        return;
    trace("own subsurface destroyed", m_own->surface());
    {
        std::lock_guard lock(m_mutex);
        m_viewport = nullptr;
    }
    setSurface(nullptr);
    m_own.reset();
}

// Own: the main window's other child windows (the full-screen controls) get
// the filter whose Expose restacks the video below them.
void KinotekaVideoSurface::watchSiblings()
{
    if (!parent())
        return;
    for (QWindow* w : parent()->findChildren<QWindow*>(Qt::FindDirectChildrenOnly)) {
        if (w != this && w->parent() == parent())
            w->installEventFilter(this); // again: Qt keeps one
    }
}

// Own: the video below Qt's child windows (the full-screen controls). Order
// and position are the parent's state: ask Qt to commit it.
void KinotekaVideoSurface::restackOwn()
{
    if (!m_own || !parent())
        return;
    m_own->placeLowest();
    if (auto* top = qobject_cast<QQuickWindow*>(parent()))
        top->update();
    else
        parent()->requestUpdate();
}

// Switches to Qpa for the rest of the run: at start if KINOTEKA_SURFACE=qpa
// forces it (why is FORCED), or when the first file loads if Own can't be set
// up. The window gets its platform window now, and shows if the video
// should already be visible.
void KinotekaVideoSurface::fallBackToQpa(const char* why)
{
    const bool forced = std::strcmp(why, FORCED) == 0;
    if (forced)
        qInfo("kinoteka: video surface: qpa (KINOTEKA_SURFACE)");
    else
        qWarning("kinoteka: own subsurface unavailable: %s, using qpa", why);
    {
        std::lock_guard lock(m_mutex);
        m_viewport = nullptr;
    }
    m_source = SurfaceSource::Qpa;
    create();
    takeQpaSurface();
    if (m_shown)
        setVisible(true);
    if (!forced)
        qInfo("kinoteka: video surface: qpa");
}

void KinotekaVideoSurface::resizeEvent(QResizeEvent*)
{
    updateSize();
}

bool KinotekaVideoSurface::setColor(const VideoColorSpec& c)
{
    m_lastColor = std::make_unique<VideoColorSpec>(c);
    if (!m_color)
        return false;
    const bool ok = m_color->set(c);
    // The tag applies on the next commit: draw a frame even when paused.
    {
        std::lock_guard lock(m_mutex);
        m_redraw = true;
    }
    m_cv.notify_all();
    return ok;
}

std::unique_ptr<KinotekaVideoSurface> kinoteka_video_create(QQuickItem* item, std::size_t mpv_handle)
{
    if (!item || !item->window())
        return nullptr;
    // Hidden until the first file loads (REQ-UI-009): in Own the subsurface
    // comes with the show; in Qpa the platform window is created at start,
    // its wl_surface comes with the show, and until then the render thread
    // draws nothing.
    auto surface = std::make_unique<KinotekaVideoSurface>(item->window(), reinterpret_cast<::mpv_handle*>(mpv_handle));
    if (!surface->start())
        return nullptr;
    return surface;
}

void kinoteka_video_show(KinotekaVideoSurface& s)
{
    s.showVideo();
}

void kinoteka_video_set_geometry(KinotekaVideoSurface& s, double x, double y, double w, double h)
{
    s.place(qRound(x), qRound(y), qMax(1, qRound(w)), qMax(1, qRound(h)));
}

bool kinoteka_video_set_color(KinotekaVideoSurface& s, const VideoColorSpec& c)
{
    return s.setColor(c);
}
