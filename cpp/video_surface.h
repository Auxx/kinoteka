// Include guard, not #pragma once: the build also copies this header into its
// include directory, so it can be reached through two paths.
#ifndef KINOTEKA_VIDEO_SURFACE_H
#define KINOTEKA_VIDEO_SURFACE_H

// Linux video surface: a wl_subsurface of the main window that libmpv renders
// into through the OpenGL render API (D-2.1).
//
// Kinoteka owns the video's wl_surface and its subsurface (OwnSubsurface);
// Qt owns only the main window's wl_surface, found through the QPA native
// interface. If the compositor can't give Kinoteka its own subsurface, the
// fallback is a child QWindow, whose wl_surface Qt owns and Kinoteka finds
// through the QPA native interface as well. Neither uses Qt's private
// QWaylandWindow, so the video surface doesn't tie the binary to one Qt
// version.
//
// Kinoteka drives the surface's EGL itself, on its own render thread, because
// Qt's EGL config chooser can't pick the FP16 (float) configs that NVIDIA
// offers for HDR. The surface ignores input, so mouse and keyboard reach the
// Qt Quick window.

#include <QtGui/QWindow>

#include <condition_variable>
#include <cstddef>
#include <memory>
#include <mutex>
#include <thread>

class QQuickItem;
struct mpv_handle;
struct wl_surface;
struct VideoColorSpec; // cxx shared struct, src/bridge/video.rs
class VideoRenderer;   // render-thread state, video_surface.cpp
class ColorSurface;    // color_surface.h
class OwnSubsurface;   // own_subsurface.h
struct wp_viewport;

// Where the video's wl_surface comes from. Own: a wl_subsurface Kinoteka
// creates itself; the QWindow then never gets a platform window and only
// carries the geometry. Qpa, the fallback for the rest of the run when Own
// can't be set up (or KINOTEKA_SURFACE=qpa): the QWindow's own wl_surface,
// found through the QPA native resource "surface" and followed through the
// window's events.
enum class SurfaceSource { Own, Qpa };

class KinotekaVideoSurface : public QWindow {
public:
    KinotekaVideoSurface(QWindow* parent, mpv_handle* mpv);
    ~KinotekaVideoSurface() override;

    // Starts the render thread and waits until mpv's render context exists,
    // so files can be loaded right after. False if it couldn't be created.
    bool start();

    // Tags the surface's colour space (color-management-v1); reapplied when
    // the wl_surface changes. False if not supported.
    bool setColor(const VideoColorSpec& c);

    // Called from mpv's update callback (any thread).
    void wake();

    // Shows the video: the first file has loaded. In Own, the subsurface is
    // created now.
    void showVideo();

    // Places the video, in logical pixels of the main window.
    void place(int x, int y, int w, int h);

protected:
    bool event(QEvent* e) override;
    bool eventFilter(QObject* watched, QEvent* e) override;
    void resizeEvent(QResizeEvent* e) override;

private:
    friend class VideoRenderer;

    void updateSize();
    void updateDisplayFps();
    void takeQpaSurface();
    void followQpaSurface(QEvent* e);
    bool createOwn();
    void destroyOwn();
    void followParent(QEvent* e);
    void positionOwn();
    void watchSiblings();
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
    int m_logicalW = 1; // Own: the viewport's destination
    int m_logicalH = 1;
    wp_viewport* m_viewport = nullptr; // Own only

    std::thread m_thread;

    // GUI thread only.
    SurfaceSource m_source = SurfaceSource::Own;
    bool m_shown = false;               // showVideo() was called
    wl_surface* m_guiSurface = nullptr; // the surface last passed to setSurface
    std::unique_ptr<OwnSubsurface> m_own;
    QPoint m_ownPos; // the subsurface's position last set, in the main window's wl_surface
    std::unique_ptr<ColorSurface> m_color;
    std::unique_ptr<VideoColorSpec> m_lastColor;
};

// Creates the surface as a child of `item`'s window, hidden until
// kinoteka_video_show, or null if it has none or the render context can't be
// created.
std::unique_ptr<KinotekaVideoSurface> kinoteka_video_create(QQuickItem* item, std::size_t mpv_handle);
// Shows the surface: the first file has loaded, and the welcome screen under
// it goes (REQ-UI-009). In Own the subsurface is created only now, so nothing
// covers the welcome screen.
void kinoteka_video_show(KinotekaVideoSurface& s);
// Places the surface, in logical pixels of the main window.
void kinoteka_video_set_geometry(KinotekaVideoSurface& s, double x, double y, double w, double h);
bool kinoteka_video_set_color(KinotekaVideoSurface& s, const VideoColorSpec& c);

#endif
