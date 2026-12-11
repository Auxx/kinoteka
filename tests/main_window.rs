//! The main window's size in `qml/Main.qml` (REQ-UI-002, REQ-UI-003), and
//! what it shows on the welcome screen (REQ-UI-009).

fn qml(name: &str) -> String {
    std::fs::read_to_string(format!("{}/qml/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// The first height is applied only until the first frame: a live `height:`
/// binding on the window re-runs whenever a bar's implicit height changes (the
/// Full screen button swapping its icon) and shrinks a full-screen window to
/// 720 px of video plus the bars, leaving the desktop visible below it.
#[test]
fn window_height_is_not_a_live_binding() {
    let qml = qml("Main.qml");
    assert!(!qml.lines().any(|l| l.starts_with("    height:")), "ApplicationWindow has a live `height:` binding");
    assert!(qml.contains("Binding on height {"));
    assert!(qml.contains("when: !mainWindow.firstFrameShown && !mpvPlayer.fullscreen"));
    assert!(qml.contains("restoreMode: Binding.RestoreNone"));
}

#[test]
fn ac_ui_009_1_no_control_bar_on_welcome_screen() {
    assert!(qml("Main.qml").contains("visible: !mpvPlayer.fullscreen && !mpvPlayer.welcome"));
}

#[test]
fn ac_ui_009_1_no_full_screen_controls_on_welcome_screen() {
    for file in ["FsOverlay.qml", "FsOverlayWayland.qml"] {
        assert!(qml(file).contains("visible: player.fullscreen && !player.welcome"), "{file}");
    }
}

#[test]
fn ac_ui_002_10_windowed_bar_padded_like_full_screen() {
    let main = qml("Main.qml");
    assert!(main.contains("implicitHeight: controls.implicitHeight + 16"));
    // The margin must belong to the bar's own `Controls`, not any other item.
    let lines: Vec<&str> = main.lines().map(str::trim).collect();
    assert!(
        lines.windows(4).any(|w| w == ["Controls {", "id: controls", "anchors.fill: parent", "anchors.margins: 8"]),
        "the bar's Controls is placed 8 px in from its edges"
    );
    for file in ["FsOverlay.qml", "FsOverlayWayland.qml"] {
        assert!(qml(file).contains("height: controls.implicitHeight + 16"), "{file}");
    }
}

#[test]
fn ac_ui_002_10_space_under_seek_bar() {
    // The root column's (one level of indent); `lines()` drops the CR of a
    // CRLF checkout.
    assert!(qml("Controls.qml").lines().any(|l| l == "    spacing: 4"));
}

#[test]
fn first_height_counts_the_padded_bar() {
    assert!(qml("Main.qml").contains("value: 720 + menuBar.implicitHeight + controlBar.implicitHeight"));
}
