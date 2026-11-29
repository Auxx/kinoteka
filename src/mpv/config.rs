//! mpv options and key bindings for the prototype.

/// Client message sent by mpv when the user asks to toggle full screen.
pub const MSG_TOGGLE_FS: &str = "kinoteka-toggle-fullscreen";
/// Client message sent by mpv when the user asks to leave full screen.
pub const MSG_EXIT_FS: &str = "kinoteka-exit-fullscreen";

/// Options set before `mpv_initialize`. The first six mirror the owner's
/// mpv.net `mpv.conf` so the colour comparison is fair.
#[cfg(windows)]
pub fn mpv_options() -> Vec<(&'static str, &'static str)> {
    vec![
        ("vo", "gpu-next"),
        ("profile", "high-quality"),
        ("target-colorspace-hint", "yes"),
        ("video-sync", "display-resample"),
        ("hwdec", "auto"),
        ("keep-open", "yes"),
        // Only our own bindings; mpv's defaults (q = quit, etc.) are off.
        ("input-default-bindings", "no"),
        ("input-vo-keyboard", "yes"),
        // Turned on in full screen only.
        ("cursor-autohide", "no"),
        // Full-screen controls are Qt's; mpv's OSC stays off.
        ("osc", "no"),
    ]
}

/// Options set before `mpv_initialize` on Linux, where mpv renders through
/// the render API into Kinoteka's own surface. Mirrors the owner's
/// `~/.config/mpv/mpv.conf` where it applies. The output colour space
/// (`target-*`) is set per file, see `crate::color`.
#[cfg(not(windows))]
pub fn mpv_options() -> Vec<(&'static str, &'static str)> {
    vec![
        ("vo", "libmpv"),
        ("profile", "high-quality"),
        // Required on the owner's machine: mpv crashes without it.
        ("hwdec", "nvdec"),
        ("video-sync", "display-resample"),
        ("interpolation", "yes"),
        ("tscale", "oversample"),
        ("keep-open", "yes"),
        // Input is handled by Qt; mpv has no window of its own.
        ("input-default-bindings", "no"),
        ("osc", "no"),
    ]
}

/// Key bindings installed with mpv's `keybind` command, as (key, command).
/// They fire when mpv's video window has the focus.
#[cfg(windows)]
pub fn mpv_keybindings() -> Vec<(&'static str, &'static str)> {
    vec![
        ("MBTN_LEFT_DBL", "script-message kinoteka-toggle-fullscreen"),
        ("F11", "script-message kinoteka-toggle-fullscreen"),
        ("ESC", "script-message kinoteka-exit-fullscreen"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(opts: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
        opts.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    #[cfg(windows)]
    #[test]
    fn options_match_spec() {
        let o = mpv_options();
        for (k, v) in [
            ("vo", "gpu-next"),
            ("profile", "high-quality"),
            ("target-colorspace-hint", "yes"),
            ("video-sync", "display-resample"),
            ("hwdec", "auto"),
            ("keep-open", "yes"),
            ("input-default-bindings", "no"),
            ("input-vo-keyboard", "yes"),
            ("cursor-autohide", "no"),
            ("osc", "no"),
        ] {
            assert_eq!(get(&o, k), Some(v), "{k}");
        }
        assert_eq!(get(&o, "script-opts"), None);
    }

    #[cfg(windows)]
    #[test]
    fn keybindings() {
        let k = mpv_keybindings();
        let get = |key: &str| k.iter().find(|(x, _)| *x == key).map(|(_, c)| *c);
        assert_eq!(get("MBTN_LEFT_DBL"), Some("script-message kinoteka-toggle-fullscreen"));
        assert_eq!(get("F11"), Some("script-message kinoteka-toggle-fullscreen"));
        assert_eq!(get("ESC"), Some("script-message kinoteka-exit-fullscreen"));
        assert_eq!(MSG_TOGGLE_FS, "kinoteka-toggle-fullscreen");
        assert_eq!(MSG_EXIT_FS, "kinoteka-exit-fullscreen");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_options_pin_nvdec() {
        let o = mpv_options();
        for (k, v) in [
            ("vo", "libmpv"),
            ("profile", "high-quality"),
            ("hwdec", "nvdec"),
            ("video-sync", "display-resample"),
            ("interpolation", "yes"),
            ("tscale", "oversample"),
            ("keep-open", "yes"),
            ("input-default-bindings", "no"),
            ("osc", "no"),
        ] {
            assert_eq!(get(&o, k), Some(v), "{k}");
        }
        assert!(!o.contains(&("hwdec", "auto")));
    }
}
