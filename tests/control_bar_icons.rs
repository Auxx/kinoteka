//! Every icon the control bar names is bundled, so no button is ever blank
//! (REQ-UI-002, AC-UI-002.7), and Full screen has its own glyphs on Windows
//! (AC-UI-002.6).

use std::collections::BTreeSet;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// `name` is in `qml/icons/`, in both of `build.rs`'s resource lists and in
/// the icons' README.
fn assert_bundled(name: &str) {
    let svg = format!("{}/qml/icons/{name}.svg", env!("CARGO_MANIFEST_DIR"));
    assert!(std::path::Path::new(&svg).is_file(), "missing qml/icons/{name}.svg");
    let build = read("build.rs");
    assert!(build.contains(&format!("\"qml/icons/{name}.svg\"")), "build.rs's qrc_resources lacks {name}");
    assert!(build.contains(&format!("\"{name}\"")), "build.rs's hicolor_icons lacks {name}");
    assert!(read("qml/icons/README.md").contains(&format!("`{name}.svg`")), "qml/icons/README.md lacks {name}");
}

/// A freedesktop icon name: lowercase words joined by `-`, or one word.
fn is_icon_name(s: &str) -> bool {
    s.split('-').all(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()))
}

/// Every icon name on an `iconName:` line of `Controls.qml`.
fn control_bar_icon_names() -> BTreeSet<String> {
    read("qml/Controls.qml")
        .lines()
        .filter(|l| l.contains("iconName:"))
        .flat_map(|l| l.split('"').skip(1).step_by(2).map(str::to_owned).collect::<Vec<_>>())
        .filter(|s| is_icon_name(s))
        .collect()
}

#[test]
fn every_control_bar_icon_is_bundled() {
    let names = control_bar_icon_names();
    assert!(names.len() >= 6, "found only {names:?} in Controls.qml");
    for name in &names {
        assert_bundled(name);
    }
}

#[test]
fn full_screen_icons_are_bundled() {
    assert_bundled("view-fullscreen");
    assert_bundled("view-restore");
}

#[test]
fn picture_adjustment_icons_are_bundled() {
    assert_bundled("brightness-high");
    assert_bundled("contrast");
    assert_bundled("adjustcurves");
}

#[test]
fn ac_ui_002_1_full_screen_button_uses_both_icons() {
    let names = control_bar_icon_names();
    assert!(names.contains("view-fullscreen"), "Controls.qml lacks view-fullscreen: {names:?}");
    assert!(names.contains("view-restore"), "Controls.qml lacks view-restore: {names:?}");
}

/// The Windows glyphs for the Full screen button (AC-UI-002.6, issue #64):
/// each override is one line of `cpp/icons.cpp` naming the icon and the
/// code point.
#[test]
fn ac_ui_002_6_windows_full_screen_glyphs() {
    let cpp = read("cpp/icons.cpp");
    let line = |name: &str| cpp.lines().find(|l| l.contains(&format!("\"{name}\""))).unwrap_or_default().to_owned();
    assert!(line("view-fullscreen").contains("0xE92D"), "view-fullscreen → ChromeFullScreen");
    assert!(line("view-restore").contains("0xE92C"), "view-restore → ChromeBackToWindow");
}

/// The Windows glyphs for the picture adjustments' icons (AC-UI-002.6,
/// issue #96), as the Full screen button's overrides.
#[test]
fn ac_ui_002_6_windows_picture_glyphs() {
    let cpp = read("cpp/icons.cpp");
    let line = |name: &str| cpp.lines().find(|l| l.contains(&format!("\"{name}\""))).unwrap_or_default().to_owned();
    assert!(line("brightness-high").contains("0xE706"), "brightness-high → Brightness");
    assert!(line("contrast").contains("0xE7A1"), "contrast → Contrast");
    assert!(line("adjustcurves").contains("0xE9D2"), "adjustcurves → AreaChart");
}
