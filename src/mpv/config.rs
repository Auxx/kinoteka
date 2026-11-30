//! mpv options and key bindings.

use std::path::Path;

use crate::conf::filter::is_ignored;

/// Client message sent by mpv when the user asks to toggle full screen.
pub const MSG_TOGGLE_FS: &str = "kinoteka-toggle-fullscreen";
/// Client message sent by mpv when the user asks to leave full screen.
pub const MSG_EXIT_FS: &str = "kinoteka-exit-fullscreen";
/// Client message sent by mpv when the user asks to play or pause.
pub const MSG_TOGGLE_PAUSE: &str = "kinoteka-toggle-pause";
/// Client message sent by mpv when the user asks to open a file.
pub const MSG_OPEN: &str = "kinoteka-open";

/// Kinoteka's own options, set before `mpv_initialize` (and again after it,
/// see [`reapply_after_init`]). Playback options such as `profile` and
/// `hwdec` come from `mpv.conf` (REQ-CONF-002).
#[cfg(windows)]
pub fn mpv_options() -> Vec<(&'static str, &'static str)> {
    vec![
        ("vo", "gpu-next"),
        ("target-colorspace-hint", "yes"),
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

/// Kinoteka's own options on Linux, where mpv renders through the render API
/// into Kinoteka's own surface. The output colour space (`target-*`) is set
/// per file, see `crate::color`.
#[cfg(not(windows))]
pub fn mpv_options() -> Vec<(&'static str, &'static str)> {
    vec![
        ("vo", "libmpv"),
        ("keep-open", "yes"),
        // Input is handled by Qt; mpv has no window of its own.
        ("input-default-bindings", "no"),
        ("osc", "no"),
    ]
}

/// The options that make mpv load the filtered copy in `mpv_dir` and nothing
/// else: never `~/.config/mpv` or `portable_config` (REQ-CONF-003).
pub fn conf_options(mpv_dir: &Path) -> Vec<(&'static str, String)> {
    vec![("config", "yes".into()), ("config-dir", mpv_dir.to_string_lossy().into_owned())]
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
    let own = own.iter().filter(|(k, _)| is_reapplied(k));
    for (name, value) in own.chain(pinned_after_init().iter()) {
        if let Err(e) = mpv.set_property_string(name, value) {
            log::warn!("{e}");
        }
    }
}

/// Own options Kinoteka changes itself while playing, so they aren't kept.
const SET_AT_RUNTIME: &[&str] = &["cursor-autohide"];

/// The options to keep at their values once mpv has started (see
/// `Mpv::start_events`): those [`reapply_after_init`] sets, except the ones
/// Kinoteka changes itself. A profile applied through `profile-cond` while a
/// file plays can't change them either (AC-CONF-004.6).
pub fn guarded_options<'a>(own: &[(&'a str, &'a str)]) -> Vec<&'a str> {
    let own = own.iter().map(|(k, _)| *k).filter(|k| is_reapplied(k) && !SET_AT_RUNTIME.contains(k));
    own.chain(pinned_after_init().into_iter().map(|(k, _)| k)).collect()
}

fn is_reapplied(name: &str) -> bool {
    is_ignored(name) && !BEFORE_INIT_ONLY.contains(&name)
}

/// Starts mpv with `own` (Kinoteka's options plus any extra, such as `wid`)
/// and the filtered copy in `mpv_dir`, then sets the ignored options again
/// ([`reapply_after_init`]). If mpv won't start with the copy, the error is
/// logged and mpv starts without it (AC-CONF-003.2). With no `mpv_dir`, mpv
/// loads no configuration at all.
pub fn start_mpv(own: &[(&str, &str)], mpv_dir: Option<&Path>) -> Result<super::Mpv, String> {
    let mpv = match mpv_dir {
        Some(dir) => {
            let conf = conf_options(dir);
            let mut opts = own.to_vec();
            opts.extend(conf.iter().map(|(k, v)| (*k, v.as_str())));
            super::Mpv::new(&opts).or_else(|e| {
                log::error!("mpv won't start with mpv.conf ({e}); starting without it");
                super::Mpv::new(&with_no_config(own))
            })?
        }
        None => super::Mpv::new(&with_no_config(own))?,
    };
    reapply_after_init(&mpv, own);
    for cmd in after_init_commands() {
        if let Err(e) = mpv.command(&cmd) {
            log::warn!("{e}");
        }
    }
    Ok(mpv)
}

/// Commands run once mpv has started with `mpv.conf`. A track chosen in one
/// file isn't kept for the next (AC-PLAY-006.6): setting `aid` or `sid`
/// changes mpv's option, which would otherwise last; `reset-on-next-file`
/// sets it back to its start-up value, the one from `mpv.conf`. Appended, so
/// the user's own entries stay.
pub fn after_init_commands() -> Vec<Vec<&'static str>> {
    ["aid", "sid"].iter().map(|o| vec!["change-list", "reset-on-next-file", "append", o]).collect()
}

fn with_no_config<'a>(own: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut opts = own.to_vec();
    opts.push(("config", "no"));
    opts
}

/// Key bindings installed with mpv's `keybind` command, as (key, command).
/// They fire when mpv's video window has the focus.
#[cfg(windows)]
pub fn mpv_keybindings() -> Vec<(&'static str, &'static str)> {
    vec![
        ("MBTN_LEFT_DBL", "script-message kinoteka-toggle-fullscreen"),
        ("F11", "script-message kinoteka-toggle-fullscreen"),
        ("ESC", "script-message kinoteka-exit-fullscreen"),
        ("SPACE", "script-message kinoteka-toggle-pause"),
        ("Alt+ENTER", "script-message kinoteka-toggle-fullscreen"),
        ("Alt+KP_ENTER", "script-message kinoteka-toggle-fullscreen"),
        // mpv matches the character the key types, not the key: Caps Lock
        // and the Russian layout give other characters (AC-UI-003.7).
        ("Ctrl+o", "script-message kinoteka-open"),
        ("Ctrl+O", "script-message kinoteka-open"),
        ("Ctrl+щ", "script-message kinoteka-open"),
        ("Ctrl+Щ", "script-message kinoteka-open"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A track chosen in one file doesn't carry over to the next: mpv resets
    /// `aid` and `sid` to their start-up (`mpv.conf`) values per file, with
    /// the user's own `reset-on-next-file` entries kept.
    #[test]
    fn ac_play_006_6_track_choice_resets_per_file() {
        let cmds = after_init_commands();
        assert!(cmds.contains(&vec!["change-list", "reset-on-next-file", "append", "aid"]));
        assert!(cmds.contains(&vec!["change-list", "reset-on-next-file", "append", "sid"]));
    }

    fn get<'a>(opts: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
        opts.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    /// Options that `mpv.conf` sets now; the code must not.
    const FROM_MPV_CONF: [&str; 5] = ["profile", "hwdec", "video-sync", "interpolation", "tscale"];

    #[cfg(windows)]
    #[test]
    fn windows_options() {
        assert_eq!(
            mpv_options(),
            [
                ("vo", "gpu-next"),
                ("target-colorspace-hint", "yes"),
                ("keep-open", "yes"),
                ("input-default-bindings", "no"),
                ("input-vo-keyboard", "yes"),
                ("cursor-autohide", "no"),
                ("osc", "no"),
            ]
        );
        for k in FROM_MPV_CONF {
            assert_eq!(get(&mpv_options(), k), None, "{k}");
        }
    }

    #[test]
    fn conf_options_point_at_the_folder() {
        let dir = std::path::Path::new("data").join("Кинотека dir").join("mpv");
        assert_eq!(
            conf_options(&dir),
            [("config", "yes".to_string()), ("config-dir", dir.to_str().unwrap().to_string())]
        );
    }

    #[cfg(windows)]
    #[test]
    fn keybindings() {
        let k = mpv_keybindings();
        let get = |key: &str| k.iter().find(|(x, _)| *x == key).map(|(_, c)| *c);
        assert_eq!(get("MBTN_LEFT_DBL"), Some("script-message kinoteka-toggle-fullscreen"));
        assert_eq!(get("F11"), Some("script-message kinoteka-toggle-fullscreen"));
        assert_eq!(get("ESC"), Some("script-message kinoteka-exit-fullscreen"));
        assert_eq!(get("SPACE"), Some("script-message kinoteka-toggle-pause"));
        assert_eq!(get("Alt+ENTER"), Some("script-message kinoteka-toggle-fullscreen"));
        assert_eq!(get("Alt+KP_ENTER"), Some("script-message kinoteka-toggle-fullscreen"));
        // mpv matches the character typed: Caps Lock and the Russian layout
        // (AC-UI-003.7).
        for key in ["Ctrl+o", "Ctrl+O", "Ctrl+щ", "Ctrl+Щ"] {
            assert_eq!(get(key), Some("script-message kinoteka-open"), "{key}");
        }
        assert_eq!(k.len(), 10);
        assert_eq!(MSG_TOGGLE_FS, "kinoteka-toggle-fullscreen");
        assert_eq!(MSG_EXIT_FS, "kinoteka-exit-fullscreen");
        assert_eq!(MSG_TOGGLE_PAUSE, "kinoteka-toggle-pause");
        assert_eq!(MSG_OPEN, "kinoteka-open");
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
    fn linux_options() {
        assert_eq!(
            mpv_options(),
            [("vo", "libmpv"), ("keep-open", "yes"), ("input-default-bindings", "no"), ("osc", "no")]
        );
        for k in FROM_MPV_CONF {
            assert_eq!(get(&mpv_options(), k), None, "{k}");
        }
    }
}
