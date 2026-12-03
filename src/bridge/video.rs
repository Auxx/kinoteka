//! Linux video surface (C++, `cpp/video_surface.h`): a child window that
//! libmpv renders into through the render API.

use crate::color::SurfaceColor;
use crate::geometry::buffer_size;

#[cxx_qt::bridge]
pub mod ffi {
    /// `SurfaceColor` flattened for C++. Values are color-management-v1
    /// enum values; 0 means "not set" for `max_cll` and `max_fall`.
    struct VideoColorSpec {
        primaries: u32,
        transfer: u32,
        has_mastering_luminance: bool,
        mastering_min: f64,
        mastering_max: f64,
        has_mastering_primaries: bool,
        /// Red x, y, green x, y, blue x, y, white x, y.
        mastering_xy: [f64; 8],
        max_cll: u32,
        max_fall: u32,
    }

    /// A buffer size in physical pixels.
    struct BufferSize {
        w: i32,
        h: i32,
    }

    unsafe extern "C++" {
        include!("video_surface.h");
        type QQuickItem;
        type KinotekaVideoSurface;

        /// Creates the surface inside `item`'s window; null if it has none.
        ///
        /// # Safety
        /// `item` must be a live QQuickItem, and `mpv_handle` a live
        /// `mpv_handle*` that outlives the surface.
        unsafe fn kinoteka_video_create(item: *mut QQuickItem, mpv_handle: usize) -> UniquePtr<KinotekaVideoSurface>;

        /// Shows the surface, hidden since its creation (REQ-UI-009).
        fn kinoteka_video_show(s: Pin<&mut KinotekaVideoSurface>);

        /// Places the surface, in logical pixels of the main window.
        fn kinoteka_video_set_geometry(s: Pin<&mut KinotekaVideoSurface>, x: f64, y: f64, w: f64, h: f64);

        /// Tags the surface's colour space; false if not supported.
        fn kinoteka_video_set_color(s: Pin<&mut KinotekaVideoSurface>, c: &VideoColorSpec) -> bool;
    }

    extern "Rust" {
        fn kinoteka_buffer_size(w: f64, h: f64, dpr: f64) -> BufferSize;
    }
}

fn kinoteka_buffer_size(w: f64, h: f64, dpr: f64) -> ffi::BufferSize {
    let (w, h) = buffer_size(w, h, dpr);
    ffi::BufferSize { w, h }
}

impl From<&SurfaceColor> for ffi::VideoColorSpec {
    fn from(c: &SurfaceColor) -> Self {
        let (has_ml, (mmin, mmax)) = match c.mastering_luminance {
            Some(l) => (true, l),
            None => (false, (0.0, 0.0)),
        };
        let (has_mp, xy) = match c.mastering_primaries {
            Some(p) => (true, [p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1, p[3].0, p[3].1]),
            None => (false, [0.0; 8]),
        };
        ffi::VideoColorSpec {
            primaries: c.primaries as u32,
            transfer: c.transfer as u32,
            has_mastering_luminance: has_ml,
            mastering_min: mmin,
            mastering_max: mmax,
            has_mastering_primaries: has_mp,
            mastering_xy: xy,
            max_cll: c.max_cll.unwrap_or(0),
            max_fall: c.max_fall.unwrap_or(0),
        }
    }
}
