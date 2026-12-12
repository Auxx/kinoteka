#include "own_subsurface.h"

#include <wayland-client.h>

#include "viewporter-client-protocol.h"

#include <cstring>

namespace {

struct Bind {
    wl_subcompositor* subcompositor = nullptr;
    wp_viewporter* viewporter = nullptr;
};

void on_global(void* data, wl_registry* registry, uint32_t name, const char* interface, uint32_t)
{
    auto* bind = static_cast<Bind*>(data);
    if (std::strcmp(interface, wl_subcompositor_interface.name) == 0 && !bind->subcompositor) {
        bind->subcompositor
            = static_cast<wl_subcompositor*>(wl_registry_bind(registry, name, &wl_subcompositor_interface, 1));
    } else if (std::strcmp(interface, wp_viewporter_interface.name) == 0 && !bind->viewporter) {
        bind->viewporter = static_cast<wp_viewporter*>(wl_registry_bind(registry, name, &wp_viewporter_interface, 1));
    }
}

void on_global_remove(void*, wl_registry*, uint32_t) {}

const wl_registry_listener registry_listener = {on_global, on_global_remove};

} // namespace

std::unique_ptr<OwnSubsurface> OwnSubsurface::create(wl_display* display, wl_compositor* compositor,
                                                     wl_surface* parent, const char** why)
{
    std::unique_ptr<OwnSubsurface> own(new OwnSubsurface);
    // Our own queue for the registry roundtrip, so Qt's queue is never
    // dispatched here. The globals, the subsurface and the viewport have no
    // events.
    own->m_queue = wl_display_create_queue(display);
    auto* wrapper = static_cast<wl_display*>(wl_proxy_create_wrapper(display));
    wl_proxy_set_queue(reinterpret_cast<wl_proxy*>(wrapper), own->m_queue);
    wl_registry* registry = wl_display_get_registry(wrapper);
    wl_proxy_wrapper_destroy(wrapper);

    Bind bind;
    wl_registry_add_listener(registry, &registry_listener, &bind);
    wl_display_roundtrip_queue(display, own->m_queue);
    wl_registry_destroy(registry);
    own->m_subcompositor = bind.subcompositor;
    own->m_viewporter = bind.viewporter;
    if (!own->m_subcompositor) {
        *why = "the compositor has no wl_subcompositor";
        return nullptr; // the destructor destroys what was bound
    }
    if (!own->m_viewporter) {
        *why = "the compositor has no wp_viewporter";
        return nullptr;
    }

    own->m_parent = parent;
    // On Qt's compositor proxy: the surface's events (enter, leave) go to
    // Qt's queue, which has no listener for them and drops them.
    own->m_surface = wl_compositor_create_surface(compositor);
    // No input: an empty input region.
    wl_region* region = wl_compositor_create_region(compositor);
    wl_surface_set_input_region(own->m_surface, region);
    wl_region_destroy(region);
    own->m_subsurface = wl_subcompositor_get_subsurface(own->m_subcompositor, own->m_surface, parent);
    wl_subsurface_set_desync(own->m_subsurface);
    own->placeLowest();
    own->m_viewport = wp_viewporter_get_viewport(own->m_viewporter, own->m_surface);
    // Applies the input region; the first buffer comes from the render thread.
    wl_surface_commit(own->m_surface);
    wl_display_flush(display);
    return own;
}

OwnSubsurface::~OwnSubsurface()
{
    if (m_viewport)
        wp_viewport_destroy(m_viewport);
    if (m_subsurface)
        wl_subsurface_destroy(m_subsurface);
    if (m_surface)
        wl_surface_destroy(m_surface);
    if (m_viewporter)
        wp_viewporter_destroy(m_viewporter);
    if (m_subcompositor)
        wl_subcompositor_destroy(m_subcompositor);
    if (m_queue)
        wl_event_queue_destroy(m_queue);
}

void OwnSubsurface::setPosition(int x, int y)
{
    wl_subsurface_set_position(m_subsurface, x, y);
}

void OwnSubsurface::placeLowest()
{
    wl_subsurface_place_above(m_subsurface, m_parent);
}
