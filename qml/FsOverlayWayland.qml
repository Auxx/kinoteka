import QtQuick
import QtQuick.Controls

// Full-screen controls on Wayland: a child window of the video area (a
// wl_subsurface stacked above the video subsurface). Wayland clients can't
// place top-level windows, so the Windows approach (a separate owned
// top-level window, FsOverlay.qml) doesn't apply here.
//
// Collapsed, it is a transparent 12 px strip along the bottom edge. A
// subsurface's input region covers the whole surface, alpha or not, so the
// strip still gets the mouse. When the mouse enters, it expands into the
// control bar; when it leaves, it collapses (no time-out).
Window {
    id: overlay

    required property var player
    required property Item area

    readonly property int stripHeight: 12
    readonly property int expandedHeight: controls.implicitHeight + 16
    property bool expanded: false

    // A child window of the main window (see Component.onCompleted); x/y are
    // in the main window's coordinates. In full screen the video area fills it.
    x: 0
    y: area.height - height
    width: area.width
    height: expanded ? expandedHeight : stripHeight
    visible: player.fullscreen
    flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
    color: expanded ? "#b0000000" : "transparent"

    // Keep it above the video subsurface, which is created after this window.
    onVisibleChanged: {
        expanded = false
        if (visible)
            raise()
    }
    onHeightChanged: if (visible) raise()

    Component.onCompleted: player.embedWindow(overlay, area)

    HoverHandler {
        id: windowHover
        onHoveredChanged: {
            if (hovered)
                overlay.expanded = true
            else if (!controls.dragging)
                overlay.expanded = false
        }
    }

    Controls {
        id: controls
        player: overlay.player
        visible: overlay.expanded
        // Always on the dark background: light text and icons in a light
        // theme too.
        palette.windowText: "#eff0f1"
        palette.buttonText: "#eff0f1"
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        anchors.bottomMargin: 8

        // Releasing the seek bar or the volume slider outside the window collapses it.
        onDraggingChanged: if (!dragging && !windowHover.hovered) overlay.expanded = false
    }
}
