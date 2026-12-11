import QtQuick
import QtQuick.Controls

// Full-screen controls: a separate top-level window above the video.
//
// It always covers the control bar's area along the bottom edge of the screen.
// Collapsed, it is almost invisible; being a Qt window, it gets mouse events
// straight from Windows (mpv's video window never sees them). When the mouse
// enters it, the control bar fades in.
Window {
    id: overlay

    required property var player
    required property Window ownerWindow

    property bool expanded: false

    // Owned by the main window, so it stays above it (and only above it).
    transientParent: ownerWindow
    flags: Qt.FramelessWindowHint | Qt.Tool | Qt.WindowDoesNotAcceptFocus
    // Not on the welcome screen (AC-UI-009.1).
    visible: player.fullscreen && !player.welcome
    screen: ownerWindow.screen

    x: screen.virtualX
    width: screen.width
    // As tall as the control bar whether collapsed or not: the whole area is
    // the hover target.
    height: controls.implicitHeight + 16
    y: screen.virtualY + screen.height - height

    // Fully transparent pixels let mouse events fall through to the window
    // below on Windows, so the window keeps a tiny bit of alpha; the bar's
    // own background (in the panel below) fades over it.
    color: "#01000000"

    onVisibleChanged: expanded = false

    // Enter expands, leave collapses (no time-out: owner's decision at
    // checkpoint 3). A drag on the seek bar or the volume slider keeps it
    // open until release.
    HoverHandler {
        id: windowHover
        onHoveredChanged: {
            if (hovered)
                overlay.expanded = true
            else if (!controls.dragging)
                overlay.expanded = false
        }
    }

    // The bar fades in on enter and out on leave; the window itself keeps its
    // size. Disabled while collapsed, so an invisible button can't be clicked.
    Item {
        id: panel
        anchors.fill: parent
        opacity: overlay.expanded ? 1 : 0
        enabled: overlay.expanded
        Behavior on opacity {
            NumberAnimation {
                duration: 150
                easing.type: Easing.InOutQuad
            }
        }

        Rectangle {
            anchors.fill: parent
            color: "#b0000000"
        }

        Controls {
            id: controls
            player: overlay.player
            // Always on the dark background: light text and icons in a light
            // theme too.
            palette.windowText: "#eff0f1"
            palette.buttonText: "#eff0f1"
            separatorColor: "#66eff0f1"
            showFileName: true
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
}
