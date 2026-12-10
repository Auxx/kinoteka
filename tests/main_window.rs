//! The main window's size in `qml/Main.qml` (REQ-UI-002, REQ-UI-003).

fn main_qml() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/qml/Main.qml")).unwrap()
}

/// The first height is applied only until the first frame: a live `height:`
/// binding on the window re-runs whenever a bar's implicit height changes (the
/// Full screen button swapping its icon) and shrinks a full-screen window to
/// 720 px of video plus the bars, leaving the desktop visible below it.
#[test]
fn window_height_is_not_a_live_binding() {
    let qml = main_qml();
    assert!(!qml.lines().any(|l| l.starts_with("    height:")), "ApplicationWindow has a live `height:` binding");
    assert!(qml.contains("Binding on height {"));
    assert!(qml.contains("when: !mainWindow.firstFrameShown && !mpvPlayer.fullscreen"));
    assert!(qml.contains("restoreMode: Binding.RestoreNone"));
}
