//! The order of the control bar's row: buttons, separators and text, as
//! `qml/Controls.qml` lays them out (REQ-UI-002).

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn controls_qml() -> String {
    read("qml/Controls.qml")
}

/// Byte offset of the first `needle` in `qml`.
fn position(qml: &str, needle: &str) -> usize {
    qml.find(needle).unwrap_or_else(|| panic!("Controls.qml lacks {needle:?}"))
}

#[test]
fn ac_ui_002_11_separators_group_the_buttons() {
    let qml = controls_qml();
    assert_eq!(qml.matches("ToolSeparator {").count(), 2);
    let first = position(&qml, "ToolSeparator {");
    let second = first + 1 + position(&qml[first + 1..], "ToolSeparator {");
    assert!(position(&qml, "playNext()") < first && first < position(&qml, "timeText"));
    assert!(position(&qml, "toggleFullscreen()") < second && second < position(&qml, "toggleMute()"));
}

/// The full-screen controls draw on a dark background in both themes, so
/// both full-screen windows give the separators a light line, as they give
/// the text light colours (AC-UI-002.11).
#[test]
fn ac_ui_002_11_separators_show_in_the_full_screen_controls() {
    assert!(controls_qml().contains("property color separatorColor"));
    for file in ["qml/FsOverlay.qml", "qml/FsOverlayWayland.qml"] {
        assert!(read(file).contains("separatorColor: \"#66eff0f1\""), "{file} leaves the separators dark");
    }
}

/// FluentWinUI3's vertical separator is taller than the buttons (48 px to
/// 36 px); each separator takes the row's height instead of setting it, so
/// the control bar stays as tall as before (AC-UI-002.11).
#[test]
fn ac_ui_002_11_separators_keep_the_row_height() {
    let qml = controls_qml();
    for (i, (at, _)) in qml.match_indices("ToolSeparator {").enumerate() {
        let block = &qml[at..at + position(&qml[at..], "Binding {")];
        assert!(block.contains("Layout.fillHeight: true"), "separator {i} doesn't fill the row");
        assert!(block.contains("Layout.preferredHeight: 0"), "separator {i} sets the row's height");
    }
}

#[test]
fn ac_ui_002_12_file_name_after_time_in_full_screen_only() {
    let qml = controls_qml();
    assert!(qml.contains("property bool showFileName: false"));
    assert!(qml.contains("textFormat: Text.PlainText"));
    assert!(qml.contains("elide: Text.ElideRight"));
    let name = position(&qml, "root.player.fileName");
    assert!(position(&qml, "timeText") < name && name < position(&qml, "toggleFullscreen()"));
    for file in ["FsOverlay.qml", "FsOverlayWayland.qml"] {
        assert!(read(&format!("qml/{file}")).contains("showFileName: true"), "{file}");
    }
    assert!(!read("qml/Main.qml").contains("showFileName"));
}

/// On Wayland the full-screen controls are a child window, which Qt can't
/// use as a popup window's transient parent (#78): their tooltips stay
/// inside it. Everywhere else the tooltips are windows of their own.
#[test]
fn wayland_full_screen_controls_keep_tooltips_inside() {
    let qml = controls_qml();
    assert!(qml.contains("property bool inlineTips: false"));
    assert_eq!(qml.matches("popupType: root.inlineTips ? Popup.Item : Popup.Window").count(), 2);
    assert!(!qml.contains("popupType: Popup.Window"));
    assert!(qml.contains("singleLine: root.inlineTips"));
    assert!(read("qml/FsOverlayWayland.qml").contains("inlineTips: true"));
    for file in ["qml/FsOverlay.qml", "qml/Main.qml"] {
        assert!(!read(file).contains("inlineTips"), "{file}");
    }
    let tip = read("qml/PlainToolTip.qml");
    assert!(tip.contains("property bool singleLine: false"));
    assert!(tip.contains("Text.ElideMiddle"));
}

/// A collapsed panel is disabled, and a control may still count as hovered
/// after its window was hidden under the mouse: its tooltip shows only while
/// the control is enabled, so none shows over collapsed full-screen controls.
#[test]
fn full_screen_controls_show_no_tooltip_while_collapsed() {
    let qml = controls_qml();
    assert!(qml.contains("visible: button.hovered && button.enabled && button.tip !== \"\""));
    assert!(qml.contains("visible: fileNameHover.hovered && fileNameLabel.enabled && fileNameLabel.truncated"));
}

/// The picture adjustments' toggle button (REQ-UI-002, issue #96): between
/// Full screen and the separator before Mute, always enabled.
#[test]
fn ac_ui_002_13_adjustments_button_between_full_screen_and_separator() {
    let qml = controls_qml();
    let fs = position(&qml, "toggleFullscreen()");
    let button = position(&qml, "tip: qsTr(\"Picture adjustments\")");
    let separator = position(&qml, "id: secondSeparator");
    assert!(fs < button && button < separator);
    // The toggle button is enabled with or without a file, like Full screen:
    // its own block, from its `IconButton {` to the separator, disables
    // nothing. Both ends are ASCII anchors, so the slice never cuts a
    // character in half (a fixed byte window could reach past the button and
    // land mid-character).
    let start = fs + position(&qml[fs..], "IconButton {");
    let block = &qml[start..separator];
    assert!(!block.contains("enabled:"), "the toggle button must not be disabled");
}

/// The adjustment panel: a row above the seek bar with the three sliders,
/// in order, sharing the width equally (REQ-UI-002, issue #96).
#[test]
fn ac_ui_002_14_panel_row_above_the_seek_bar() {
    let qml = controls_qml();
    assert!(position(&qml, "id: brightnessSlider") < position(&qml, "id: seekBar"));
    let brightness = position(&qml, "id: brightnessSlider");
    let contrast = position(&qml, "id: contrastSlider");
    let gamma = position(&qml, "id: gammaSlider");
    assert!(brightness < contrast && contrast < gamma);
    // The three sliders' range; the volume slider's `to: 100` is the fourth.
    assert_eq!(qml.matches("from: -100").count(), 3);
    assert_eq!(qml.matches("to: 100").count(), 4);
    // Nothing in the panel takes the keyboard focus: the bar's three today
    // (the seek bar, the volume slider, the IconButton component) plus the
    // panel's three sliders.
    assert_eq!(qml.matches("focusPolicy: Qt.NoFocus").count(), 6);
    // The sliders are disabled with no file loaded and while a file the user
    // opened is loading (AC-UI-002.16), as the Contrast ratio submenu is.
    assert_eq!(qml.matches("enabled: root.player.hasFile && !root.player.tracksLoading").count(), 3);
    // The open state is the Player's, so it survives files and full screen.
    assert!(qml.contains("root.player.adjustmentsOpen"));
    // The closed panel is invisible, so the layout gives it no space and no
    // spacing (AC-UI-002.10, AC-UI-002.1): the bar is exactly as tall as
    // without the panel while it is closed, and the row's tooltips and wheel
    // handlers stay quiet.
    assert!(qml.contains("visible: shown > 0"), "the closed panel must take no space");
    // The notch shares the background's z: declared children are inserted
    // before the style's background, so the background paints over the notch,
    // and the handle - a separate item at z: 0 in FluentWinUI3, drawn by the
    // background itself in the KDE styles - covers it at 0 instead of the
    // notch crossing it.
    assert_eq!(qml.matches("z: -1").count(), 3, "each of the three notches must sit under the background");
    assert_eq!(qml.matches("z: 1").count(), 0, "a notch above the handle crosses it");
}

/// Dragging one of the adjustment sliders keeps the full-screen controls
/// open, as the seek bar does (REQ-UI-002, AC-UI-002.9).
#[test]
fn ac_ui_002_15_dragging_an_adjustment_slider_keeps_the_controls_open() {
    let qml = controls_qml();
    let dragging = position(&qml, "readonly property bool dragging:");
    // `position` counts from the slice it searches, so add `dragging` back to
    // get an absolute index (as `ac_ui_002_11_separators_group_the_buttons` does).
    let line = &qml[dragging..dragging + position(&qml[dragging..], "\n")];
    for slider in ["seekBar", "volumeSlider", "brightnessSlider", "contrastSlider", "gammaSlider"] {
        assert!(line.contains(&format!("{slider}.pressed")), "{slider} is not in `dragging`: {line}");
    }
}
