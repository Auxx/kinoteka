//! mpv options and key bindings for the prototype.

use crate::cli::FsControls;

/// Client message sent by mpv when the user asks to toggle full screen.
pub const MSG_TOGGLE_FS: &str = "kinoteka-toggle-fullscreen";
/// Client message sent by mpv when the user asks to leave full screen.
pub const MSG_EXIT_FS: &str = "kinoteka-exit-fullscreen";

/// Options set before `mpv_initialize`. The first six mirror the owner's
/// mpv.net `mpv.conf` so the colour comparison is fair.
pub fn mpv_options(fs: FsControls) -> Vec<(&'static str, &'static str)> {
    let mut o = vec![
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
    ];
    match fs {
        FsControls::Qt => o.push(("osc", "no")),
        FsControls::Osc => {
            o.push(("osc", "yes"));
            o.push(("script-opts", "osc-layout=bottombar,osc-visibility=never,osc-hidetimeout=2000"));
        }
    }
    o
}

/// Key bindings installed with mpv's `keybind` command, as (key, command).
/// They fire when mpv's video window has the focus.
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
    use crate::cli::FsControls;

    fn get<'a>(opts: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
        opts.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    #[test]
    fn common_options_match_spec() {
        for fs in [FsControls::Qt, FsControls::Osc] {
            let o = mpv_options(fs);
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
            ] {
                assert_eq!(get(&o, k), Some(v), "{k} for {fs:?}");
            }
        }
    }

    #[test]
    fn qt_variant_disables_osc() {
        assert_eq!(get(&mpv_options(FsControls::Qt), "osc"), Some("no"));
    }

    #[test]
    fn osc_variant_enables_osc() {
        let o = mpv_options(FsControls::Osc);
        assert_eq!(get(&o, "osc"), Some("yes"));
        let so = get(&o, "script-opts").unwrap();
        for part in ["osc-layout=bottombar", "osc-visibility=never", "osc-hidetimeout=2000"] {
            assert!(so.split(',').any(|p| p == part), "missing {part} in {so}");
        }
    }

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
}
