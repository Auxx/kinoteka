//! Every icon the control bar names is bundled (REQ-UI-002, AC-UI-002.7), so
//! no button is ever blank where the platform's icon theme lacks one.

use std::collections::BTreeSet;
use std::path::PathBuf;

fn manifest_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(manifest_path(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// `name` is a freedesktop icon name: lowercase words joined by single dashes
/// (`media-skip-backward`, `view-fullscreen`).
fn is_freedesktop_name(s: &str) -> bool {
    s.split('-').count() >= 2
        && s.split('-').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase()))
}

/// The `name` is bundled: its SVG is in `qml/icons/`, `build.rs` puts that SVG
/// in the resources and lists the name in the `hicolor` theme's icons, and
/// `qml/icons/README.md` names its source.
fn assert_bundled(name: &str) {
    let svg = manifest_path(&format!("qml/icons/{name}.svg"));
    assert!(svg.exists(), "{} is missing; copy it from the pinned breeze-icons release", svg.display());
    let build_rs = read("build.rs");
    assert!(
        build_rs.contains(&format!("qml/icons/{name}.svg")),
        "build.rs does not put qml/icons/{name}.svg in the resources"
    );
    assert!(
        build_rs.contains(&format!("\"{name}\"")),
        "build.rs does not list \"{name}\" in the hicolor theme's icons"
    );
    let icons_readme = read("qml/icons/README.md");
    assert!(icons_readme.contains(&format!("`{name}.svg`")), "qml/icons/README.md does not name `{name}.svg`");
}

/// Every icon name `qml/Controls.qml` asks the icon engine for: each
/// double-quoted freedesktop name on a line containing `iconName:`.
fn control_bar_icon_names() -> BTreeSet<String> {
    let controls = read("qml/Controls.qml");
    let mut names = BTreeSet::new();
    for line in controls.lines().filter(|l| l.contains("iconName:")) {
        // The quoted parts are the odd fields of the split.
        for quoted in line.split('"').skip(1).step_by(2) {
            if is_freedesktop_name(quoted) {
                names.insert(quoted.to_owned());
            }
        }
    }
    names
}

/// AC-UI-002.7: every icon the control bar names is bundled, so a button can
/// never be blank.
#[test]
fn every_control_bar_icon_is_bundled() {
    let names = control_bar_icon_names();
    assert!(!names.is_empty(), "no icon names found on the iconName: lines of qml/Controls.qml");
    for name in &names {
        assert_bundled(name);
    }
}

/// The full-screen button's two icons (REQ-UI-002).
#[test]
fn full_screen_icons_are_bundled() {
    assert_bundled("view-fullscreen");
    assert_bundled("view-restore");
}

/// AC-UI-002.1: the control bar has a Full screen button; AC-UI-002.2: it
/// shows both icons, chosen by whether the window is in full screen.
#[test]
fn ac_ui_002_1_full_screen_button_uses_both_icons() {
    let names = control_bar_icon_names();
    assert!(
        names.contains("view-fullscreen"),
        "no Full screen button with the view-fullscreen icon in qml/Controls.qml"
    );
    assert!(names.contains("view-restore"), "no Full screen button with the view-restore icon in qml/Controls.qml");
}
