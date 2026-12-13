//! The Linux video surface uses none of Qt's private Wayland interface, so it
//! doesn't tie the binary to the Qt it was built against (issue #81). QML's
//! compiled code still does; the AppImage plans (0.5.0-02, 04) remove that.

use std::fs;
use std::path::Path;

/// Every C++ file under `cpp/`: its name and its text.
fn cpp_sources() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("cpp");
    let mut sources = Vec::new();
    for entry in fs::read_dir(&dir).expect("cpp/ is readable") {
        let path = entry.unwrap().path();
        let is_cpp = matches!(path.extension().and_then(|e| e.to_str()), Some("h" | "cpp" | "hpp" | "mm"));
        if is_cpp {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            sources.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    assert!(!sources.is_empty(), "no C++ files in {}", dir.display());
    sources
}

#[test]
fn video_surface_uses_no_private_qt_header() {
    for (name, text) in cpp_sources() {
        assert!(!text.contains("_p.h>"), "{name} includes a private Qt header");
        assert!(!text.contains("QNativeInterface::Private"), "{name} uses Qt's private interface");
    }
}

#[test]
fn video_surface_uses_no_native_interface() {
    // Qt hands out its native interfaces only to a binary built against the
    // same revision of them, so they would tie the binary to the Qt it was
    // built against (D-4.7). Comments included, so nobody reaches for one.
    for (name, text) in cpp_sources() {
        assert!(!text.contains("QNativeInterface::"), "{name} uses a QNativeInterface");
    }
}

/// In system Qt mode the AppImage relies on the binary listing every Qt
/// library before libmpv, so that the libraries both need resolve to the
/// system's (D-4.7).
#[cfg(target_os = "linux")]
#[test]
fn binary_lists_qt_before_libmpv() {
    let out = std::process::Command::new("readelf")
        .args(["-d", env!("CARGO_BIN_EXE_kinoteka")])
        .output()
        .expect("readelf not found; install binutils");
    assert!(out.status.success(), "readelf -d failed");
    let table = String::from_utf8_lossy(&out.stdout);
    let needed: Vec<&str> = table
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next())
        .collect();
    let mpv = needed
        .iter()
        .position(|n| *n == "libmpv.so.2")
        .unwrap_or_else(|| panic!("libmpv.so.2 is not NEEDED: {needed:?}"));
    let late: Vec<&&str> = needed[mpv..].iter().filter(|n| n.starts_with("libQt6")).collect();
    assert!(late.is_empty(), "Qt libraries after libmpv.so.2: {late:?} in {needed:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn binary_needs_no_private_qtgui_symbols() {
    let out = std::process::Command::new("objdump")
        .args(["-T", env!("CARGO_BIN_EXE_kinoteka")])
        .output()
        .expect("objdump not found; install binutils");
    assert!(out.status.success(), "objdump -T failed");
    let table = String::from_utf8_lossy(&out.stdout);
    let private: Vec<&str> = table
        .lines()
        .filter(|l| l.contains("_PRIVATE_API"))
        // QML's compiled code: the AppImage plans (0.5.0-02, 04) decide.
        .filter(|l| !l.contains("QQmlPrivate"))
        .collect();
    assert!(private.is_empty(), "private Qt symbols:\n{}", private.join("\n"));
}
