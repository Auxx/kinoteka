//! mpv options and key bindings for the prototype.

use crate::conf::filter::is_ignored;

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

/// Options that only take effect before `mpv_initialize`, so they aren't set
/// again afterwards.
pub const BEFORE_INIT_ONLY: &[&str] = &["wid", "config", "config-dir"];

/// The ignored options that a built-in profile of the pinned libmpv sets
/// (`profile-list`, from its `etc/builtin.conf`) and Kinoteka doesn't set
/// itself, each with libmpv's value when it loads no `mpv.conf`. Set after
/// `mpv_initialize`, so `profile=pseudo-gui` and the like change nothing
/// (AC-CONF-004.6).
pub fn pinned_after_init() -> Vec<(&'static str, &'static str)> {
    let mut pinned = vec![
        // pseudo-gui, encoding
        ("force-window", "no"),
        // pseudo-gui; libmpv keeps running with no file
        ("idle", "yes"),
        // encoding
        ("resume-playback", "yes"),
    ];
    // libmpv. Windows sets it itself.
    if cfg!(not(windows)) {
        pinned.push(("input-vo-keyboard", "no"));
    }
    pinned
}

/// Sets, as properties of an initialised `mpv`, Kinoteka's own options from
/// `own` that are on the ignored list, then [`pinned_after_init`]: whatever a
/// profile in `mpv.conf` changed, they have Kinoteka's values (REQ-CONF-004).
/// A property that can't be set is logged and skipped.
pub fn reapply_after_init(mpv: &super::Mpv, own: &[(&str, &str)]) {
    let own = own.iter().filter(|(k, _)| is_ignored(k) && !BEFORE_INIT_ONLY.contains(k));
    for (name, value) in own.chain(pinned_after_init().iter()) {
        if let Err(e) = mpv.set_property_string(name, value) {
            log::warn!("{e}");
        }
    }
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

    /// Every ignored option that a built-in profile of this libmpv sets is
    /// either Kinoteka's own, set before initialisation only, or pinned.
    #[test]
    fn ac_conf_004_6_pinned_after_init_covers_builtin_profiles() {
        let mpv = crate::mpv::Mpv::new(&[("vo", "null"), ("ao", "null"), ("config", "no")]).unwrap();
        let profiles = mpv.get_property_string("profile-list").unwrap();
        let own = mpv_options();
        let pinned = pinned_after_init();
        let mut seen = 0;
        for chunk in profiles.split("\"key\":\"").skip(1) {
            let name = &chunk[..chunk.find('"').unwrap()];
            if !crate::conf::filter::is_ignored(name) || BEFORE_INIT_ONLY.contains(&name) {
                continue;
            }
            seen += 1;
            assert!(
                get(&own, name).is_some() || get(&pinned, name).is_some(),
                "a built-in profile sets {name}; add it to pinned_after_init()"
            );
        }
        assert!(seen > 0, "no built-in profile sets an ignored option: {profiles}");
    }

    #[test]
    fn pinned_after_init_leaves_own_options_alone() {
        let own = mpv_options();
        for (name, _) in pinned_after_init() {
            assert_eq!(get(&own, name), None, "{name}");
            assert!(crate::conf::filter::is_ignored(name), "{name}");
        }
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
