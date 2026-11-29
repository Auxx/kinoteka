import QtQuick
import QtQuick.Controls

// Full-screen controls: a separate top-level window above the video.
//
// Collapsed, it is a thin, almost invisible strip along the bottom edge of the
// screen. Being a Qt window, it gets mouse events straight from Windows (mpv's
// video window never sees them). When the mouse enters the strip, the window
// expands into the seek bar + Play/Pause row.
Window {
    id: overlay

    required property var player
    required property Window mainWindow

    readonly property int stripHeight: 12
    readonly property int expandedHeight: controls.implicitHeight + 16
    property bool expanded: false

    // Owned by the main window, so it stays above it (and only above it).
    transientParent: mainWindow
    flags: Qt.FramelessWindowHint | Qt.Tool | Qt.WindowDoesNotAcceptFocus
    visible: player.fullscreen && !player.fsControlsOsc
    screen: mainWindow.screen

    x: screen.virtualX
    width: screen.width
    height: expanded ? expandedHeight : stripHeight
    y: screen.virtualY + screen.height - height

    // Fully transparent pixels let mouse events fall through to the window
    // below on Windows, so the strip keeps a tiny bit of alpha.
    color: expanded ? "#b0000000" : "#01000000"

    onVisibleChanged: expanded = false

    // Enter expands, leave collapses (no time-out: owner's decision at
    // checkpoint 3). A drag on the seek bar keeps it open until release.
    HoverHandler {
        id: windowHover
        onHoveredChanged: {
            if (hovered)
                overlay.expanded = true
            else if (!controls.seeking)
                overlay.expanded = false
        }
    }

    Controls {
        id: controls
        player: overlay.player
        visible: overlay.expanded
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        anchors.bottomMargin: 8

        // Releasing the seek bar outside the window collapses it.
        onSeekingChanged: if (!seeking && !windowHover.hovered) overlay.expanded = false
    }
}
