import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Seek bar + Play/Pause row. Used below the video in windowed mode and in the
// full-screen overlay.
ColumnLayout {
    id: root

    required property var player
    // True while the user drags the seek bar (the overlay stays open then).
    readonly property bool seeking: seekBar.pressed

    spacing: 0

    Slider {
        id: seekBar
        Layout.fillWidth: true
        from: 0
        to: Math.max(root.player.duration, 1)
        enabled: root.player.seekable
        focusPolicy: Qt.NoFocus

        // Follow playback, except while the user holds the handle.
        Binding on value {
            value: root.player.position
            when: !seekBar.pressed
            restoreMode: Binding.RestoreNone
        }

        property real pendingSeek: -1

        // Live (keyframe) seeks while dragging, at most one per 100 ms.
        onMoved: {
            if (throttle.running) {
                pendingSeek = value
            } else {
                root.player.seek(value, false)
                throttle.start()
            }
        }
        // Exact seek where the user lets go.
        onPressedChanged: {
            if (!pressed) {
                throttle.stop()
                pendingSeek = -1
                root.player.seek(value, true)
            }
        }

        Timer {
            id: throttle
            interval: 100
            onTriggered: {
                if (seekBar.pendingSeek >= 0 && seekBar.pressed) {
                    root.player.seek(seekBar.pendingSeek, false)
                    seekBar.pendingSeek = -1
                    start()
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.leftMargin: 8
        Layout.rightMargin: 8
        Layout.bottomMargin: 4

        // Temporary text buttons; plan 20 turns them into icons.
        Button {
            text: qsTr("Previous")
            enabled: root.player.hasPrevious
            focusPolicy: Qt.NoFocus
            Layout.preferredWidth: 90
            onClicked: root.player.playPrevious()
        }

        Button {
            id: playPause
            readonly property bool showPlay: root.player.paused || !root.player.hasFile
            text: showPlay ? qsTr("Play") : qsTr("Pause")
            enabled: root.player.hasFile
            focusPolicy: Qt.NoFocus
            Layout.preferredWidth: 90
            onClicked: root.player.togglePause()
        }

        Button {
            text: qsTr("Next")
            enabled: root.player.hasNext
            focusPolicy: Qt.NoFocus
            Layout.preferredWidth: 90
            onClicked: root.player.playNext()
        }

        Item { Layout.fillWidth: true }

        Label {
            text: root.player.timeText
            font.family: "Segoe UI"
            font.features: { "tnum": 1 }
        }
    }
}
