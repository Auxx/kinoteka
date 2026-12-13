//! The AppImage's check of the host's Qt (AC-PKG-004.3, D-4.7):
//! `packaging/linux/appimage-qt-check.sh` against fake library folders.
#![cfg(target_os = "linux")]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

/// The Qt libraries the check requires.
const MODULES: [&str; 8] = ["Core", "Gui", "Qml", "Quick", "QuickControls2", "Widgets", "DBus", "WaylandClient"];

/// A library `lib/<name>.so.<soname>.<rest>` with its `lib/<name>.so.<soname>`
/// link, as a distribution installs it.
fn library(root: &Path, name: &str, soname: &str, version: &str) {
    let lib = root.join("lib");
    fs::create_dir_all(&lib).unwrap();
    let real = format!("{name}.so.{version}");
    fs::write(lib.join(&real), b"").unwrap();
    let link = lib.join(format!("{name}.so.{soname}"));
    let _ = fs::remove_file(&link);
    symlink(&real, link).unwrap();
}

/// Removes a library and its link.
fn remove_library(root: &Path, name: &str, soname: &str) {
    let lib = root.join("lib");
    let link = lib.join(format!("{name}.so.{soname}"));
    let real = fs::read_link(&link).unwrap();
    fs::remove_file(lib.join(real)).unwrap();
    fs::remove_file(link).unwrap();
}

fn file(root: &Path, path: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, b"").unwrap();
}

const WAYLAND_PLUGIN: &str = "lib/qt6/plugins/platforms/libqwayland.so";
const CONTROLS: &str = "lib/qt6/qml/QtQuick/Controls/qmldir";
const KDE_DESKTOP: &str = "lib/qt6/qml/org/kde/desktop/qmldir";
const DIALOGS: &str = "lib/qt6/qml/QtQuick/Dialogs/qmldir";
const LAYOUTS: &str = "lib/qt6/qml/QtQuick/Layouts/qmldir";

/// A host with everything the check asks for: Qt `qt` and libwayland-client
/// `0.<wayland>` (libwayland 1.23.1 is `libwayland-client.so.0.23.1`).
fn host(qt: &str, wayland: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    for module in MODULES {
        library(dir.path(), &format!("libQt6{module}"), "6", qt);
    }
    library(dir.path(), "libwayland-client", "0", wayland);
    library(dir.path(), "libwayland-egl", "1", "1.23.1");
    for path in [WAYLAND_PLUGIN, CONTROLS, DIALOGS, LAYOUTS, KDE_DESKTOP] {
        file(dir.path(), path);
    }
    dir
}

/// Runs `kinoteka_host_qt 6.10.3` on the fake host, whose `ldconfig -p`
/// lists the links in its `lib`; returns the exit code and stdout.
fn check(host: &TempDir) -> (i32, String) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/linux/appimage-qt-check.sh");
    let out = Command::new("bash")
        .arg("-c")
        .arg(
            r#". "$1"
fake_host=$2
kinoteka_qt_ldconfig() { for f in "$fake_host"/lib/*.so.[0-9]; do [ -L "$f" ] && echo "${f##*/} $f"; done; }
kinoteka_host_qt 6.10.3"#,
        )
        .arg("check")
        .arg(script)
        .arg(host.path())
        .output()
        .expect("bash runs");
    assert!(out.stderr.is_empty(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap(), String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
}

/// Asserts a failed check whose reason ends with `suffix`.
fn fails_with_suffix(host: &TempDir, suffix: &str) {
    let (code, reason) = check(host);
    assert_eq!(code, 1, "{reason}");
    assert!(reason.ends_with(suffix), "reason {reason:?} doesn't end with {suffix:?}");
}

#[test]
fn ac_pkg_004_3_complete_host_qt_passes() {
    assert_eq!(check(&host("6.11.2", "0.23.1")), (0, "6.11.2".to_owned()));
}

#[test]
fn ac_pkg_004_3_older_patch_release_passes() {
    assert_eq!(check(&host("6.10.0", "0.23.1")), (0, "6.10.0".to_owned()));
}

#[test]
fn ac_pkg_004_3_older_minor_fails() {
    assert_eq!(check(&host("6.9.3", "0.23.1")), (1, "Qt 6.9.3 is older than 6.10".to_owned()));
}

#[test]
fn ac_pkg_004_3_no_qt() {
    let h = host("6.11.2", "0.23.1");
    remove_library(h.path(), "libQt6Core", "6");
    assert_eq!(check(&h), (1, "no Qt 6 on the system".to_owned()));
}

#[test]
fn ac_pkg_004_3_missing_library() {
    let h = host("6.11.2", "0.23.1");
    remove_library(h.path(), "libQt6WaylandClient", "6");
    assert_eq!(check(&h), (1, "libQt6WaylandClient.so.6 is missing".to_owned()));
}

#[test]
fn ac_pkg_004_3_mixed_versions() {
    let h = host("6.11.2", "0.23.1");
    remove_library(h.path(), "libQt6Widgets", "6");
    library(h.path(), "libQt6Widgets", "6", "6.10.0");
    assert_eq!(check(&h), (1, "libQt6Widgets.so.6 is 6.10.0, not 6.11.2".to_owned()));
}

#[test]
fn ac_pkg_004_3_missing_wayland_plugin() {
    let h = host("6.11.2", "0.23.1");
    fs::remove_file(h.path().join(WAYLAND_PLUGIN)).unwrap();
    fails_with_suffix(&h, "platforms/libqwayland.so is missing");
}

#[test]
fn ac_pkg_004_3_missing_controls() {
    let h = host("6.11.2", "0.23.1");
    fs::remove_dir_all(h.path().join("lib/qt6/qml/QtQuick/Controls")).unwrap();
    fails_with_suffix(&h, "qml/QtQuick/Controls is missing");
}

#[test]
fn ac_pkg_004_3_missing_kde_desktop_style() {
    let h = host("6.11.2", "0.23.1");
    fs::remove_dir_all(h.path().join("lib/qt6/qml/org/kde/desktop")).unwrap();
    fails_with_suffix(&h, "qml/org/kde/desktop is missing");
}

#[test]
fn ac_pkg_004_3_old_libwayland() {
    assert_eq!(check(&host("6.11.2", "0.22.0")), (1, "libwayland-client 1.22 is older than 1.23".to_owned()));
}

#[test]
fn ac_pkg_004_3_missing_libwayland() {
    let h = host("6.11.2", "0.23.1");
    remove_library(h.path(), "libwayland-client", "0");
    assert_eq!(check(&h), (1, "libwayland-client.so.0 is missing".to_owned()));
}

#[test]
fn ac_pkg_004_3_missing_dialogs() {
    let h = host("6.11.2", "0.23.1");
    fs::remove_dir_all(h.path().join("lib/qt6/qml/QtQuick/Dialogs")).unwrap();
    fails_with_suffix(&h, "qml/QtQuick/Dialogs is missing");
}

#[test]
fn ac_pkg_004_3_missing_layouts() {
    let h = host("6.11.2", "0.23.1");
    fs::remove_dir_all(h.path().join("lib/qt6/qml/QtQuick/Layouts")).unwrap();
    fails_with_suffix(&h, "qml/QtQuick/Layouts is missing");
}

/// The binary needs libwayland-egl itself, and the AppImage keeps its copy
/// for bundled Qt mode only (D-4.7).
#[test]
fn ac_pkg_004_3_missing_libwayland_egl() {
    let h = host("6.11.2", "0.23.1");
    remove_library(h.path(), "libwayland-egl", "1");
    assert_eq!(check(&h), (1, "libwayland-egl.so.1 is missing".to_owned()));
}

/// Every QML module Kinoteka imports is one the check requires, so that a
/// new import can't pass the check on a system without that module.
#[test]
fn ac_pkg_004_3_check_covers_every_qml_import() {
    let script =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/linux/appimage-qt-check.sh")).unwrap();
    let qml = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    for entry in fs::read_dir(&qml).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "qml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for module in
            text.lines().filter_map(|l| l.trim().strip_prefix("import ")).map(|l| l.split_whitespace().next().unwrap())
        {
            // QtQuick itself comes with libQt6Quick; com.kinoteka.app is Kinoteka's own.
            if module == "QtQuick" || module.starts_with("com.kinoteka") {
                continue;
            }
            let dir = module.replace('.', "/");
            assert!(script.contains(&format!("$qml/{dir}/qmldir")), "the check doesn't require {module}");
        }
    }
}
