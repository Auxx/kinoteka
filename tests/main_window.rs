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
