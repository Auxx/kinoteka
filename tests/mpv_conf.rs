//! mpv loading Kinoteka's filtered `mpv.conf` (REQ-CONF-003, REQ-CONF-004),
//! with the real libmpv.

use std::path::{Path, PathBuf};

use kinoteka::conf::filter::is_ignored;
use kinoteka::mpv::config::{guarded_options, mpv_options, pinned_after_init, reapply_after_init, start_mpv};
use kinoteka::mpv::{Mpv, MpvEvent};

/// A folder with a non-ASCII name and a space, holding `mpv.conf` = `text`.
fn conf_dir(t: &tempfile::TempDir, text: &str) -> PathBuf {
    let dir = t.path().join("Кинотека mpv");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("mpv.conf"), text).unwrap();
    dir
}

fn start(dir: &Path) -> Result<Mpv, String> {
    let dir = dir.to_str().unwrap();
    Mpv::new(&[("vo", "null"), ("ao", "null"), ("config", "yes"), ("config-dir", dir)])
}

fn get(mpv: &Mpv, name: &str) -> String {
    mpv.get_property_string(name).unwrap_or_else(|| panic!("property {name}"))
}

#[test]
fn ac_conf_003_1_options_apply() {
    let t = tempfile::tempdir().unwrap();
    let mpv = start(&conf_dir(&t, "interpolation=yes\n")).unwrap();
    assert_eq!(get(&mpv, "interpolation"), "yes");
}

#[test]
fn profiles_load() {
    let t = tempfile::tempdir().unwrap();
    let mpv = start(&conf_dir(&t, "profile=p\n[p]\nvolume=33\n")).unwrap();
    assert_eq!(get(&mpv, "volume"), "33.000000");
}

#[test]
fn ac_conf_003_2_bad_lines_do_not_stop_mpv() {
    let t = tempfile::tempdir().unwrap();
    let mpv = start(&conf_dir(&t, "no-such-option=1\n=\ninterpolation=yes\n")).unwrap();
    assert_eq!(get(&mpv, "interpolation"), "yes");
}

/// Kinoteka's own options as the test runs them: no real video output.
fn own_options() -> Vec<(&'static str, &'static str)> {
    mpv_options().into_iter().map(|(k, v)| if k == "vo" { (k, "null") } else { (k, v) }).collect()
}

/// The own options a profile could change: those on the ignored list.
fn own_ignored() -> Vec<(&'static str, &'static str)> {
    own_options().into_iter().filter(|(k, _)| is_ignored(k)).collect()
}

fn assert_builtin_profiles_change_nothing(text: &str) {
    let t = tempfile::tempdir().unwrap();
    let mut opts = own_options();
    let dir = conf_dir(&t, text);
    let dir = dir.to_str().unwrap();
    opts.extend([("ao", "null"), ("config", "yes"), ("config-dir", dir)]);
    let mpv = Mpv::new(&opts).unwrap();
    reapply_after_init(&mpv, &own_options());

    let plain = Mpv::new(&[("vo", "null"), ("ao", "null"), ("config", "no")]).unwrap();
    for (name, value) in own_ignored() {
        assert_eq!(get(&mpv, name), get(&plain_with(&[(name, value)]), name), "{name} in {text:?}");
    }
    for (name, _) in pinned_after_init() {
        assert_eq!(get(&mpv, name), get(&plain, name), "{name} in {text:?}");
    }
}

/// A libmpv without `mpv.conf`, with `opts` set: how mpv reports their values.
fn plain_with(opts: &[(&str, &str)]) -> Mpv {
    let mut all = vec![("vo", "null"), ("ao", "null"), ("config", "no")];
    all.extend_from_slice(opts);
    Mpv::new(&all).unwrap()
}

#[test]
fn ac_conf_004_6_builtin_profiles_change_nothing() {
    assert_builtin_profiles_change_nothing("profile=pseudo-gui\nprofile=encoding\nprofile=libmpv\n");
    assert_builtin_profiles_change_nothing("profile=p\n[p]\nprofile=pseudo-gui\nprofile=encoding\nprofile=libmpv\n");
}

#[test]
fn start_mpv_loads_the_copy_and_pins_options() {
    let t = tempfile::tempdir().unwrap();
    let dir = conf_dir(
        &t,
        "interpolation=yes
profile=encoding
",
    );
    let mpv = start_mpv(&[("vo", "null"), ("ao", "null"), ("keep-open", "yes")], Some(&dir)).unwrap();
    assert_eq!(get(&mpv, "interpolation"), "yes");
    assert_eq!(get(&mpv, "keep-open"), "yes");
    assert_eq!(get(&mpv, "vo"), "null");
}

#[test]
fn start_mpv_without_a_copy_loads_nothing() {
    let mpv = start_mpv(&[("vo", "null"), ("ao", "null")], None).unwrap();
    assert_eq!(get(&mpv, "config"), "no");
}

/// Waits up to two seconds for an event from `rx` that `pred` accepts.
fn wait_for(rx: &std::sync::mpsc::Receiver<MpvEvent>, pred: impl Fn(&MpvEvent) -> bool) -> bool {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while let Some(left) = end.checked_duration_since(std::time::Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(e) if pred(&e) => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    false
}

#[test]
fn ac_conf_003_2_bad_lines_are_reported() {
    let t = tempfile::tempdir().unwrap();
    let dir = conf_dir(&t, "no-such-option=1\ninterpolation=yes\n");
    let mpv = start_mpv(&[("vo", "null"), ("ao", "null")], Some(&dir)).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    mpv.start_events(&[], move |e| {
        let _ = tx.send(e);
    });
    let reported = wait_for(&rx, |e| matches!(e, MpvEvent::Log { text, .. } if text.contains("no-such-option")));
    mpv.shutdown();
    assert!(reported, "mpv reported no message about the bad line");
}

#[test]
fn ac_conf_004_6_builtin_profiles_applied_later_change_nothing() {
    // As `profile-cond` does it: a profile applied while mpv runs.
    let t = tempfile::tempdir().unwrap();
    let dir = conf_dir(&t, "");
    let own = [("vo", "null"), ("ao", "null"), ("keep-open", "yes"), ("osc", "no")];
    let mpv = start_mpv(&own, Some(&dir)).unwrap();
    mpv.start_events(&guarded_options(&own), |_| {});
    mpv.command(&["apply-profile", "encoding"]).unwrap();
    mpv.command(&["apply-profile", "pseudo-gui"]).unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let settled = || get(&mpv, "keep-open") == "yes" && get(&mpv, "vo") == "null" && get(&mpv, "force-window") == "no";
    while !settled() && std::time::Instant::now() < end {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let (keep_open, vo, force_window) = (get(&mpv, "keep-open"), get(&mpv, "vo"), get(&mpv, "force-window"));
    mpv.shutdown();
    assert_eq!((keep_open.as_str(), vo.as_str(), force_window.as_str()), ("yes", "null", "no"));
}

#[test]
fn guarded_options_skip_before_init_and_unlisted() {
    let own = [("vo", "gpu-next"), ("cursor-autohide", "no"), ("wid", "1"), ("log-file", "x")];
    let guarded = guarded_options(&own);
    assert!(guarded.contains(&"vo"));
    assert!(guarded.contains(&"force-window"));
    // Qt hides the cursor now; mpv's setting stays as Kinoteka set it.
    assert!(guarded.contains(&"cursor-autohide"));
    for name in ["wid", "log-file"] {
        assert!(!guarded.contains(&name), "{name}");
    }
}
