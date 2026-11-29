//! Converting QML (logical) geometry to Win32 (physical) pixels.

/// Scales a logical rectangle by the device pixel ratio and rounds each value
/// to the nearest pixel. Width and height are at least 1.
pub fn physical_rect(x: f64, y: f64, w: f64, h: f64, dpr: f64) -> (i32, i32, i32, i32) {
    let p = |v: f64| (v * dpr).round() as i32;
    (p(x), p(y), p(w).max(1), p(h).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_rect_scales_and_rounds() {
        assert_eq!(physical_rect(10.0, 20.5, 640.0, 360.0, 1.5), (15, 31, 960, 540));
        assert_eq!(physical_rect(10.4, 20.6, 640.0, 360.0, 1.0), (10, 21, 640, 360));
        assert_eq!(physical_rect(0.0, 0.0, 0.2, 0.2, 1.0), (0, 0, 1, 1));
    }
}
