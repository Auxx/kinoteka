// Include guard, not #pragma once: the build also copies this header into its
// include directory, so it can be reached through two paths.
#ifndef KINOTEKA_COLOR_SURFACE_H
#define KINOTEKA_COLOR_SURFACE_H

// A color-management-v1 client for one wl_surface: tags it with an image
// description built from a VideoColorSpec. Uses its own wl_event_queue, so it
// never dispatches Qt's queue. Use from one thread (the GUI thread).

#include <memory>
#include <set>

struct wl_display;
struct wl_event_queue;
struct wl_surface;
struct wp_color_manager_v1;
struct wp_color_management_surface_v1;
struct VideoColorSpec;

class ColorSurface {
public:
    // Null if the compositor has no wp_color_manager_v1.
    static std::unique_ptr<ColorSurface> create(wl_display* display, wl_surface* surface);
    ~ColorSurface();

    // Sets the surface's image description; it takes effect on the surface's
    // next commit. False (and logged) if the compositor can't do it; the
    // surface is then left untagged.
    bool set(const VideoColorSpec& c);

    // Filled by the manager's events.
    std::set<unsigned> features, transfers, primaries;
    bool done = false;

private:
    ColorSurface() = default;
    bool apply(const VideoColorSpec& c);

    wl_display* m_display = nullptr;
    wl_event_queue* m_queue = nullptr;
    wp_color_manager_v1* m_manager = nullptr;
    wp_color_management_surface_v1* m_surface = nullptr;
};

#endif
