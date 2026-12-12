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
