//! The AppImage's launch hook chooses system Qt mode or bundled Qt mode
//! (AC-PKG-004.3, .10 to .12): `packaging/linux/appimage-hook.sh` sourced
//! under `set -e`, as AppRun does, with a stub of the check of the host's Qt.
#![cfg(target_os = "linux")]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

const HOOK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/linux/appimage-hook.sh");
const CHECK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/linux/appimage-qt-check.sh");

/// A fake `APPDIR` whose check prints `text` and returns `code`.
fn appdir(code: i32, text: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    let share = dir.path().join("usr/share/kinoteka");
    fs::create_dir_all(&share).unwrap();
    fs::write(share.join("appimage-qt-check.sh"), format!("kinoteka_host_qt() {{ echo '{text}'; return {code}; }}\n"))
        .unwrap();
    dir
}

/// A fake `APPDIR` with the real check script.
fn appdir_with_real_check() -> TempDir {
    let dir = TempDir::new().unwrap();
    let share = dir.path().join("usr/share/kinoteka");
    fs::create_dir_all(&share).unwrap();
    fs::copy(CHECK, share.join("appimage-qt-check.sh")).unwrap();
    dir
}

/// What the hook left: its stderr and the environment after it.
struct Run {
    stderr: String,
    env: BTreeMap<String, String>,
    appdir: String,
}

impl Run {
    fn var(&self, name: &str) -> Option<&str> {
        self.env.get(name).map(String::as_str)
    }

    /// `LD_LIBRARY_PATH` without the libva fallback, which the hook puts
    /// first on a host without libva; it shares no library with the rest.
    fn library_path(&self) -> String {
        let path = self.var("LD_LIBRARY_PATH").unwrap_or("");
        let fallback = format!("{}/usr/lib/libva-fallback", self.appdir);
        path.split(':').filter(|p| *p != fallback).collect::<Vec<_>>().join(":")
    }
}

/// Sources the hook under `set -e` with `vars` set, from a clean
/// environment, and runs `after` once it ends.
fn source_hook(appdir: &Path, vars: &[(&str, &str)], after: &str) -> (std::process::Output, String) {
    let appdir = appdir.to_str().unwrap().to_owned();
    let mut cmd = Command::new("bash");
    cmd.arg("-c")
        .arg(format!(r#"set -e; this_dir=$APPDIR; . "{HOOK}"; echo END; {after}"#))
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap())
        .env("APPDIR", &appdir);
    for (name, value) in vars {
        cmd.env(name, value);
    }
    let out = cmd.output().expect("bash runs");
    (out, appdir)
}

fn run(appdir: &TempDir, vars: &[(&str, &str)]) -> Run {
    let (out, dir) = source_hook(appdir.path(), vars, "env -0");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    // Review Focus 5: a failing check never ends the hook under `set -e`.
    let env = stdout.strip_prefix("END\n").unwrap_or_else(|| panic!("the hook didn't reach its end: {stderr}"));
    let env = env.split('\0').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
    Run { stderr, env, appdir: dir }
}

#[test]
fn ac_pkg_004_3_system_qt_mode_when_the_check_passes() {
    let r = run(&appdir(0, "6.11.2"), &[]);
    assert_eq!(r.stderr, "kinoteka: AppImage on the system's Qt 6.11.2\n");
}

#[test]
fn ac_pkg_004_10_system_qt_mode_keeps_the_session() {
    let r = run(
        &appdir(0, "6.11.2"),
        &[("QT_PLUGIN_PATH", "/x"), ("QT_QPA_PLATFORMTHEME", "kde"), ("QML_IMPORT_PATH", "/y")],
    );
    assert_eq!(r.var("QT_PLUGIN_PATH"), Some("/x"));
    assert_eq!(r.var("QT_QPA_PLATFORMTHEME"), Some("kde"));
    assert_eq!(r.var("QML_IMPORT_PATH"), Some("/y"));
    assert_eq!(r.var("QT_QUICK_CONTROLS_STYLE"), None);
    assert_eq!(r.var("QT_QPA_PLATFORM"), Some("wayland"));
    assert!(!r.library_path().contains("usr/lib/qt"), "LD_LIBRARY_PATH: {:?}", r.var("LD_LIBRARY_PATH"));
}

#[test]
fn ac_pkg_004_11_bundled_qt_mode_when_the_check_fails() {
    let dir = appdir(1, "Qt 6.4.2 is older than 6.10");
    let r = run(
        &dir,
        &[
            ("QT_PLUGIN_PATH", "/x"),
            ("QT_QPA_PLATFORMTHEME", "kde"),
            ("QML_IMPORT_PATH", "/y"),
            ("QT_STYLE_OVERRIDE", "Breeze"),
            ("QML2_IMPORT_PATH", "/z"),
            ("QT_QPA_PLATFORM_PLUGIN_PATH", "/w"),
        ],
    );
    let a = &r.appdir;
    assert_eq!(r.stderr, "kinoteka: AppImage on the bundled Qt (Qt 6.4.2 is older than 6.10)\n");
    assert!(
        r.library_path().starts_with(&format!("{a}/usr/lib/qt/lib:{a}/usr/lib")),
        "LD_LIBRARY_PATH: {:?}",
        r.var("LD_LIBRARY_PATH")
    );
    assert_eq!(r.var("QT_PLUGIN_PATH"), Some(format!("{a}/usr/lib/qt/plugins").as_str()));
    assert_eq!(r.var("QML_IMPORT_PATH"), Some(format!("{a}/usr/lib/qt/qml").as_str()));
    assert_eq!(r.var("QT_QUICK_CONTROLS_STYLE"), Some("Fusion"));
    assert_eq!(r.var("QT_QPA_PLATFORMTHEME"), Some("xdgdesktopportal"));
    assert_eq!(r.var("QT_QPA_PLATFORM"), Some("wayland"));
    assert_eq!(r.var("QT_STYLE_OVERRIDE"), None);
    assert_eq!(r.var("QML2_IMPORT_PATH"), None);
    assert_eq!(r.var("QT_QPA_PLATFORM_PLUGIN_PATH"), None);
}

#[test]
fn ac_pkg_004_11_bundled_qt_mode_keeps_a_chosen_style() {
    let dir = appdir(1, "no Qt 6 on the system");
    let style =
        |value| run(&dir, &[("QT_QUICK_CONTROLS_STYLE", value)]).var("QT_QUICK_CONTROLS_STYLE").map(str::to_owned);
    assert_eq!(style("Material").as_deref(), Some("Material"));
    assert_eq!(style("org.kde.desktop").as_deref(), Some("Fusion"));
    assert_eq!(style("org.kde.union").as_deref(), Some("Fusion"));
}

#[test]
fn ac_pkg_004_12_forced_bundled() {
    let r = run(&appdir(0, "6.11.2"), &[("KINOTEKA_APPIMAGE_QT", "bundled")]);
    assert_eq!(r.stderr, "kinoteka: AppImage on the bundled Qt (KINOTEKA_APPIMAGE_QT=bundled)\n");
    assert_eq!(r.var("QT_QUICK_CONTROLS_STYLE"), Some("Fusion"));
}

#[test]
fn ac_pkg_004_12_forced_system_on_a_failing_host() {
    let r = run(&appdir(1, "no Qt 6 on the system"), &[("KINOTEKA_APPIMAGE_QT", "system")]);
    assert_eq!(
        r.stderr,
        "kinoteka: AppImage on the system's Qt (KINOTEKA_APPIMAGE_QT=system, though: no Qt 6 on the system)\n"
    );
    assert!(!r.library_path().contains("usr/lib/qt"));
}

#[test]
fn hook_leaves_no_variables_behind() {
    // AppRun sources the hook into the shell that starts Kinoteka.
    let dir = appdir_with_real_check();
    let (out, _) =
        source_hook(dir.path(), &[], "set | grep -E '^kinoteka_' || true; declare -F | grep kinoteka_ || true");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout, "END\n", "left behind:\n{stdout}stderr: {}", String::from_utf8_lossy(&out.stderr));
}
