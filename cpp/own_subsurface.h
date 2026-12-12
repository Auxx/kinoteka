// Include guard, not #pragma once: the build also copies this header into its
// include directory, so it can be reached through two paths.
#ifndef KINOTEKA_OWN_SUBSURFACE_H
#define KINOTEKA_OWN_SUBSURFACE_H

// The video's own wl_surface and wl_subsurface, created and owned by Kinoteka
// with libwayland rather than taken from a Qt child window (prototype, plan
// 0.4.0-08, KINOTEKA_SURFACE=own). Only the parent, the main window's
// wl_surface, comes from Qt.
//
// The subsurface is desynchronised, so the render thread's commits show
// straight away; its position and stacking are parent state and apply on
// the parent's next commit, which Qt makes. Its input region is empty, so
// mouse and keyboard reach the Qt Quick window. A wp_viewport maps the buffer
// (in device pixels) onto the logical size, and the buffer scale stays 1.
//
// Created and destroyed on the GUI thread; the render thread only draws on
// surface() and sets viewport()'s destination.

#include <memory>

struct wl_display;
struct wl_compositor;
struct wl_event_queue;
struct wl_surface;
struct wl_subcompositor;
struct wl_subsurface;
struct wp_viewporter;
struct wp_viewport;

class OwnSubsurface {
public:
    // Null if the compositor lacks wl_subcompositor or wp_viewporter; `why`
    // then names what is missing.
    static std::unique_ptr<OwnSubsurface> create(wl_display* display, wl_compositor* compositor, wl_surface* parent,
                                                 const char** why);
    // Destroys the viewport, the subsurface, the surface and the globals. The
    // EGL surface on surface() must already be gone.
    ~OwnSubsurface();

    wl_surface* surface() const { return m_surface; }
    wp_viewport* viewport() const { return m_viewport; }

    // In logical pixels of the parent; applied on the parent's next commit.
    void setPosition(int x, int y);
    // Puts the video directly above the parent, below every other subsurface
    // of it (the full-screen controls); applied on the parent's next commit.
    void placeLowest();

private:
    OwnSubsurface() = default;

    wl_event_queue* m_queue = nullptr;
    wl_subcompositor* m_subcompositor = nullptr;
    wp_viewporter* m_viewporter = nullptr;
    wl_surface* m_parent = nullptr;
    wl_surface* m_surface = nullptr;
    wl_subsurface* m_subsurface = nullptr;
    wp_viewport* m_viewport = nullptr;
};

#endif
