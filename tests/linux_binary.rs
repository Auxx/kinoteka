//! The Linux binary takes no private Qt symbol, so it isn't tied to the Qt it
//! was built against: the video surface uses none of Qt's private Wayland
//! interface (issue #81), and the QML is compiled to bytecode only, without
//! the C++ that calls `QQmlPrivate` (issue #82).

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

/// Qt hands out a `QNativeInterface` only to a binary built against the same
/// revision of it (`QWaylandApplication` is 1 in Qt 6.10, 2 in 6.11), so one
/// would tie the binary to the Qt it was built against all the same.
#[test]
fn video_surface_uses_no_native_interface() {
    for (name, text) in cpp_sources() {
        assert!(!text.contains("QNativeInterface::"), "{name} uses a QNativeInterface");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn binary_needs_no_private_qt_symbols() {
    let out = std::process::Command::new("objdump")
        .args(["-T", env!("CARGO_BIN_EXE_kinoteka")])
        .output()
        .expect("objdump not found; install binutils");
    assert!(out.status.success(), "objdump -T failed");
    let table = String::from_utf8_lossy(&out.stdout);
    let private: Vec<&str> = table.lines().filter(|l| l.contains("_PRIVATE_API")).collect();
    assert!(private.is_empty(), "private Qt symbols:\n{}", private.join("\n"));
}
