import QtQuick
import QtQuick.Controls

// Full-screen controls on Wayland: a child window of the video area (a
// wl_subsurface stacked above the video subsurface). Wayland clients can't
// place top-level windows, so the Windows approach (a separate owned
// top-level window, FsOverlay.qml) doesn't apply here.
//
// It always covers the control bar's area along the bottom edge; collapsed, it
// is transparent. A subsurface's input region covers the whole surface, alpha
// or not, so it still gets the mouse. When the mouse enters, the control bar
// fades in; when it leaves, it fades out (no time-out).
Window {
    id: overlay

    required property var player
    required property Item area

    property bool expanded: false

    // A child window of the main window (see Component.onCompleted); x/y are
    // in the main window's coordinates. In full screen the video area fills it.
    x: 0
    y: area.height - height
    width: area.width
    // As tall as the control bar whether collapsed or not: the whole area is
    // the hover target.
    height: controls.implicitHeight + 16
    // Not on the welcome screen (AC-UI-009.1).
    visible: player.fullscreen && !player.welcome
    flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
    color: "transparent"

    // Keep it above the video subsurface, which is created after this window.
    onVisibleChanged: {
        expanded = false
        if (visible)
            raise()
    }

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
            inlineTips: true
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
