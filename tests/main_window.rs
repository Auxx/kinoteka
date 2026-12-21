//! The main window's size in `qml/Main.qml` (REQ-UI-002, REQ-UI-003), the
//! picture adjustments' shortcuts and the save debounce (REQ-UI-003,
//! REQ-PLAY-010), the Contrast ratio menu's name (REQ-UI-001), and what it
//! shows on the welcome screen (REQ-UI-009).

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

/// The picture adjustments' shortcuts (REQ-UI-003, issue #96): keys 1 to 6,
/// repeating while held, disabled with no file loaded and while a file
/// the user opened is loading, like the Contrast ratio submenu.
#[test]
fn ac_ui_003_10_shortcuts_step_the_adjustments() {
    let qml = qml("Main.qml");
    let keys = [
        ("1", "contrast", "-1"),
        ("2", "contrast", "1"),
        ("3", "brightness", "-1"),
        ("4", "brightness", "1"),
        ("5", "gamma", "-1"),
        ("6", "gamma", "1"),
    ];
    for (key, name, steps) in keys {
        let needle = format!("sequence: \"{key}\"");
        let at = qml.find(&needle).unwrap_or_else(|| panic!("Main.qml lacks {needle}"));
        // The block runs from the `sequence` to the Shortcut's closing
        // brace: a fixed byte window could cut it short or past the end of
        // the file, and an index mid-character panics (Main.qml's comments
        // carry non-ASCII, e.g. "Loading tracks…").
        let end = qml[at..].find('}').unwrap_or(qml.len() - at);
        let block = &qml[at..at + end];
        assert!(block.contains(&format!("stepAdjustment(\"{name}\", {steps})")), "{key} doesn't step {name}");
        assert!(block.contains("autoRepeat: true"), "{key} doesn't repeat while held");
        assert!(
            block.contains("enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading"),
            "{key} is not disabled as it must be"
        );
    }
}

/// One save debounce for the whole app (AC-PLAY-010.4): a single Timer in
/// Main.qml, restarted on every change of the three values — the panel's
/// sliders and the shortcuts alike. Both full-screen overlays hold their own
/// Controls, so a timer in Controls.qml would run twice.
#[test]
fn ac_play_010_4_one_debounce_timer_in_main_qml() {
    // Not `let qml = ...`: this test reads two files, and the local would
    // hide the `qml()` helper (as `ac_ui_002_10_windowed_bar_padded_like_full_screen`'s `main` does).
    let main = qml("Main.qml");
    assert_eq!(main.matches("saveAdjustments()").count(), 1, "the debounce must be one timer, in Main.qml");
    assert!(
        !qml("Controls.qml").contains("saveAdjustments"),
        "the debounce is one timer in Main.qml, not in each Controls"
    );
    assert!(main.contains("interval: 600"));
    for signal in ["onAdjustBrightnessChanged", "onAdjustContrastChanged", "onAdjustGammaChanged"] {
        assert!(
            main.contains(&format!("function {signal}() {{ adjustmentsSaveTimer.restart() }}")),
            "Main.qml doesn't restart the debounce on {signal}"
        );
    }
}

/// Play → Contrast is now Play → Contrast ratio (REQ-UI-001, issue #96);
/// the mnemonic stays `C` and the saved key in `state.json` stays `contrast`.
#[test]
fn ac_ui_001_1_menu_is_named_contrast_ratio() {
    let qml = qml("Main.qml");
    assert!(qml.contains(r#"qsTr("&Contrast ratio")"#));
    assert!(!qml.contains(r#"qsTr("&Contrast")"#));
}
