#include "color_surface.h"

#include "kinoteka/src/bridge/video.cxx.h"

#include <QtCore/QDebug>

#include <wayland-client.h>

#include "color-management-v1-client-protocol.h"

#include <cmath>
#include <cstring>

namespace {

bool debug()
{
    static const bool on = qEnvironmentVariableIsSet("KINOTEKA_DEBUG");
    return on;
}

// --- wp_color_manager_v1 events ---------------------------------------------

void on_intent(void*, wp_color_manager_v1*, uint32_t) {}

void on_feature(void* data, wp_color_manager_v1*, uint32_t f)
{
    static_cast<ColorSurface*>(data)->features.insert(f);
}

void on_tf(void* data, wp_color_manager_v1*, uint32_t tf)
{
    static_cast<ColorSurface*>(data)->transfers.insert(tf);
}

void on_primaries(void* data, wp_color_manager_v1*, uint32_t p)
{
    static_cast<ColorSurface*>(data)->primaries.insert(p);
}

void on_done(void* data, wp_color_manager_v1*)
{
    static_cast<ColorSurface*>(data)->done = true;
}

const wp_color_manager_v1_listener manager_listener = {on_intent, on_feature, on_tf, on_primaries, on_done};

// --- registry ----------------------------------------------------------------

struct Bind {
    wp_color_manager_v1* manager = nullptr;
};

void on_global(void* data, wl_registry* registry, uint32_t name, const char* interface, uint32_t version)
{
    if (std::strcmp(interface, wp_color_manager_v1_interface.name) == 0) {
        const uint32_t v = version < 3 ? version : 3;
        static_cast<Bind*>(data)->manager = static_cast<wp_color_manager_v1*>(
            wl_registry_bind(registry, name, &wp_color_manager_v1_interface, v));
    }
}

void on_global_remove(void*, wl_registry*, uint32_t) {}

const wl_registry_listener registry_listener = {on_global, on_global_remove};

// --- wp_image_description_v1 events --------------------------------------------

enum class DescState { Pending, Ready, Failed };

void on_desc_failed(void* data, wp_image_description_v1*, uint32_t cause, const char* msg)
{
    *static_cast<DescState*>(data) = DescState::Failed;
    qWarning("kinoteka: image description failed (%u): %s", cause, msg);
}

void on_desc_ready(void* data, wp_image_description_v1*, uint32_t)
{
    *static_cast<DescState*>(data) = DescState::Ready;
}

void on_desc_ready2(void* data, wp_image_description_v1*, uint32_t, uint32_t)
{
    *static_cast<DescState*>(data) = DescState::Ready;
}

const wp_image_description_v1_listener desc_listener = {on_desc_failed, on_desc_ready, on_desc_ready2};

} // namespace

std::unique_ptr<ColorSurface> ColorSurface::create(wl_display* display, wl_surface* surface)
{
    std::unique_ptr<ColorSurface> cs(new ColorSurface);
    cs->m_display = display;
    cs->m_queue = wl_display_create_queue(display);

    auto* wrapper = static_cast<wl_display*>(wl_proxy_create_wrapper(display));
    wl_proxy_set_queue(reinterpret_cast<wl_proxy*>(wrapper), cs->m_queue);
    wl_registry* registry = wl_display_get_registry(wrapper);
    wl_proxy_wrapper_destroy(wrapper);

    Bind bind;
    wl_registry_add_listener(registry, &registry_listener, &bind);
    wl_display_roundtrip_queue(display, cs->m_queue);
    wl_registry_destroy(registry);
    if (!bind.manager) {
        qWarning("kinoteka: the compositor has no wp_color_manager_v1");
        return nullptr; // the destructor destroys the queue
    }
    cs->m_manager = bind.manager;
    wp_color_manager_v1_add_listener(cs->m_manager, &manager_listener, cs.get());
    while (!cs->done && wl_display_roundtrip_queue(display, cs->m_queue) >= 0) {
    }

    // Requests on this wrapper's children inherit our queue.
    auto* surfaceWrapper = static_cast<wl_surface*>(wl_proxy_create_wrapper(surface));
    wl_proxy_set_queue(reinterpret_cast<wl_proxy*>(surfaceWrapper), cs->m_queue);
    cs->m_surface = wp_color_manager_v1_get_surface(cs->m_manager, surfaceWrapper);
    wl_proxy_wrapper_destroy(surfaceWrapper);
    return cs;
}

ColorSurface::~ColorSurface()
{
    if (m_surface)
        wp_color_management_surface_v1_destroy(m_surface);
    if (m_manager)
        wp_color_manager_v1_destroy(m_manager);
    if (m_queue)
        wl_event_queue_destroy(m_queue);
}

bool ColorSurface::set(const VideoColorSpec& c)
{
    const bool ok = apply(c);
    // On failure, leave the surface untagged (KWin then assumes sRGB with
    // gamma 2.2) rather than keeping the previous file's tag; the caller
    // makes mpv output SDR to match.
    if (!ok)
        wp_color_management_surface_v1_unset_image_description(m_surface);
    return ok;
}

bool ColorSurface::apply(const VideoColorSpec& c)
{
    if (!features.count(WP_COLOR_MANAGER_V1_FEATURE_PARAMETRIC)) {
        qWarning("kinoteka: the compositor has no parametric image descriptions");
        return false;
    }
    if (!transfers.count(c.transfer) || !primaries.count(c.primaries)) {
        qWarning("kinoteka: transfer function %u or primaries %u not supported", c.transfer, c.primaries);
        return false;
    }
    const bool mastering = features.count(WP_COLOR_MANAGER_V1_FEATURE_SET_MASTERING_DISPLAY_PRIMARIES);

    wp_image_description_creator_params_v1* p = wp_color_manager_v1_create_parametric_creator(m_manager);
    wp_image_description_creator_params_v1_set_tf_named(p, c.transfer);
    wp_image_description_creator_params_v1_set_primaries_named(p, c.primaries);
    if (mastering && c.has_mastering_primaries) {
        const auto& xy = c.mastering_xy;
        auto m = [](double v) { return static_cast<int32_t>(std::lround(v * 1'000'000)); };
        wp_image_description_creator_params_v1_set_mastering_display_primaries(
            p, m(xy[0]), m(xy[1]), m(xy[2]), m(xy[3]), m(xy[4]), m(xy[5]), m(xy[6]), m(xy[7]));
    }
    if (mastering && c.has_mastering_luminance) {
        const auto min = static_cast<uint32_t>(std::lround(c.mastering_min * 10'000));
        const auto max = static_cast<uint32_t>(std::lround(c.mastering_max));
        // The protocol requires max L > min L (invalid_luminance otherwise).
        if (static_cast<double>(max) > c.mastering_min)
            wp_image_description_creator_params_v1_set_mastering_luminance(p, min, max);
    }
    if (c.max_cll > 0)
        wp_image_description_creator_params_v1_set_max_cll(p, c.max_cll);
    if (c.max_fall > 0)
        wp_image_description_creator_params_v1_set_max_fall(p, c.max_fall);

    DescState state = DescState::Pending;
    wp_image_description_v1* desc = wp_image_description_creator_params_v1_create(p); // destroys p
    wp_image_description_v1_add_listener(desc, &desc_listener, &state);
    while (state == DescState::Pending && wl_display_roundtrip_queue(m_display, m_queue) >= 0) {
    }
    const bool ok = state == DescState::Ready;
    if (ok)
        wp_color_management_surface_v1_set_image_description(m_surface, desc,
                                                             WP_COLOR_MANAGER_V1_RENDER_INTENT_PERCEPTUAL);
    wp_image_description_v1_destroy(desc);
    if (debug())
        qInfo("kinoteka: video surface tagged tf=%u primaries=%u mastering=%g..%g cll=%u fall=%u: %s", c.transfer,
              c.primaries, c.has_mastering_luminance ? c.mastering_min : 0.0,
              c.has_mastering_luminance ? c.mastering_max : 0.0, c.max_cll, c.max_fall, ok ? "ok" : "failed");
    return ok;
}
