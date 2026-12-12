// Include guard, not #pragma once: the build also copies this header into its
// include directory, so it can be reached through two paths.
#ifndef KINOTEKA_VIDEO_SURFACE_H
#define KINOTEKA_VIDEO_SURFACE_H

// Linux video surface: a child QWindow of the main window (on Wayland a
// wl_subsurface) that libmpv renders into through the OpenGL render API.
//
// Qt owns the window and its wl_surface; Kinoteka drives the surface's EGL
// itself, on its own render thread, because Qt's EGL config chooser can't
// pick the FP16 (float) configs that NVIDIA offers for HDR. The window
// ignores input, so mouse and keyboard reach the Qt Quick window.

#include <QtGui/QWindow>

#include <condition_variable>
#include <cstddef>
#include <memory>
#include <mutex>
#include <thread>

class QQuickItem;
class QTimer;
namespace QNativeInterface::Private {
struct QWaylandWindow;
}
struct mpv_handle;
struct wl_surface;
struct VideoColorSpec; // cxx shared struct, src/bridge/video.rs
class VideoRenderer;   // render-thread state, video_surface.cpp
class ColorSurface;    // color_surface.h
class OwnSubsurface;   // own_subsurface.h
struct wp_viewport;

// How the video's wl_surface is found, chosen at start by KINOTEKA_SURFACE
// (prototypes, plans 0.4.0-07 and 08): Qt's private QWaylandWindow interface
// and its surfaceCreated/surfaceDestroyed signals (qt, the default), the QPA
// native resource "surface" plus the window's own events (qpa), or a
// wl_subsurface Kinoteka creates itself (own; the QWindow then never gets a
// platform window and only carries the geometry).
enum class SurfaceSource { Qt, Qpa, Own };

class KinotekaVideoSurface : public QWindow {
public:
    KinotekaVideoSurface(QWindow* parent, mpv_handle* mpv);
    ~KinotekaVideoSurface() override;

    // Starts the render thread and waits until mpv's render context exists,
    // so files can be loaded right after. False if it couldn't be created.
    bool start();

    // Tags the surface's colour space (color-management-v1); reapplied if
    // Qt recreates the wl_surface. False if not supported.
    bool setColor(const VideoColorSpec& c);

    // Called from mpv's update callback (any thread).
    void wake();

    SurfaceSource source() const { return m_source; }

    // Shows the video: the first file has loaded.
    void showVideo();

    // Places the video, in logical pixels of the main window.
    void place(int x, int y, int w, int h);

    // Starts hiding and re-showing the video every KINOTEKA_SURFACE_CHURN
    // milliseconds, if that is set (debugging aid of the surface
    // prototypes). Qt may keep the wl_surface across a hide (Qt 6.11 does)
    // or destroy and recreate it. In own mode the subsurface is destroyed and
    // created again.
    void startChurn();

protected:
    bool event(QEvent* e) override;
    bool eventFilter(QObject* watched, QEvent* e) override;
    void resizeEvent(QResizeEvent* e) override;

private:
    friend class VideoRenderer;

    void updateSize();
    void updateDisplayFps();
    void watchSurface();
    void watchQtSurface(QNativeInterface::Private::QWaylandWindow* wl);
    void followQpaSurface(QEvent* e);
    bool createOwn();
    void destroyOwn();
    void restackOwn();
    void fallBackToQpa(const char* why);
    void setSurface(wl_surface* s);
    void renderLoop(VideoRenderer& r);

    mpv_handle* m_mpv;

    // Shared with the render thread, guarded by m_mutex.
    std::mutex m_mutex;
    std::condition_variable m_cv;
    bool m_quit = false;
    bool m_dirty = false;
    bool m_resized = false;
    bool m_redraw = false;
    bool m_surfaceChanged = false;
    bool m_rendering = false;
    wl_surface* m_surface = nullptr;
    int m_width = 1;  // buffer, device pixels
    int m_height = 1;
    int m_logicalW = 1; // own: the viewport's destination
    int m_logicalH = 1;
    wp_viewport* m_viewport = nullptr; // own only

    std::thread m_thread;

    // GUI thread only.
    SurfaceSource m_source;
    QObject* m_wl = nullptr;            // Qt's QWaylandWindow native interface (qt)
    wl_surface* m_guiSurface = nullptr; // the surface last passed to setSurface
    QTimer* m_churn = nullptr;
    std::unique_ptr<OwnSubsurface> m_own;
    std::unique_ptr<ColorSurface> m_color;
    std::unique_ptr<VideoColorSpec> m_lastColor;
};

// Creates the surface as a child of `item`'s window, hidden until
// kinoteka_video_show, or null if it has none or the render context can't be
// created.
std::unique_ptr<KinotekaVideoSurface> kinoteka_video_create(QQuickItem* item, std::size_t mpv_handle);
// Shows the surface: the first file has loaded, and the welcome screen under
// it goes (REQ-UI-009). In own mode the subsurface is created only now, so
// nothing covers the welcome screen.
void kinoteka_video_show(KinotekaVideoSurface& s);
// Places the surface, in logical pixels of the main window.
void kinoteka_video_set_geometry(KinotekaVideoSurface& s, double x, double y, double w, double h);
bool kinoteka_video_set_color(KinotekaVideoSurface& s, const VideoColorSpec& c);

#endif
