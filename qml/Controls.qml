import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The control bar: the adjustment panel's row of three sliders above the seek
// bar, shown while the Picture adjustments button is pressed, then the seek bar
// over Previous, Play/Pause, Next, a separator, the time, Full screen, Picture
// adjustments, a separator, Mute and the volume slider. Used below the video in windowed
// mode and in the full-screen controls, which also show the current file's
// name after the time.
ColumnLayout {
    id: root

    required property var player
    // True while the user drags the seek bar, the volume slider or one of the
    // adjustment sliders (the full-screen controls stay open then).
    readonly property bool dragging: seekBar.pressed || volumeSlider.pressed || brightnessSlider.pressed || contrastSlider.pressed || gammaSlider.pressed
    // The separators' line. The full-screen windows set it: FluentWinUI3 draws
    // the line in a fixed colour per colour scheme, and the light theme's
    // vanishes on their dark background. Transparent: the style's own colour.
    property color separatorColor: "transparent"
    // The current file's name after the time. The full-screen windows set it:
    // there the title bar that shows the name is hidden (AC-UI-002.12).
    property bool showFileName: false
    // Tooltips inside this item's window. The Wayland full-screen controls set
    // it: they are a child window, which Qt can't use as a popup window's
    // transient parent (#78). That window is above the video anyway (D-1.2).
    property bool inlineTips: false

    // 4 px between the seek bar and the row of buttons (AC-UI-002.10).
    spacing: 4

    // The adjustment panel: a row of Brightness, Contrast and Gamma above the
    // seek bar, shown while the Picture adjustments button is pressed
    // (REQ-PLAY-010, AC-UI-002.14). Its height animates in and out in 150 ms,
    // like the full-screen controls' fade (AC-UI-002.15); the video follows
    // the growing bar without flicker (Task 7's prototype). Its open state is
    // the Player's, so it survives files and full screen.
    Item {
        id: adjustmentPanel
        Layout.fillWidth: true
        // The row's own height; the panel grows to it when open, to nothing
        // when closed.
        property real shown: root.player.adjustmentsOpen ? adjustmentRow.implicitHeight : 0
        Layout.preferredHeight: shown
        // Invisible while closed, so the layout gives the panel no space and
        // no spacing (AC-UI-002.10, AC-UI-002.1): the bar is exactly as tall
        // as without the panel, and the row's tooltips and wheel handlers
        // stay quiet. The animation below still runs.
        visible: shown > 0
        Behavior on shown {
            NumberAnimation { duration: 150; easing.type: Easing.InOutQuad }
        }
        // Hide the row while the panel is smaller than it.
        clip: true

        RowLayout {
            id: adjustmentRow
            // Hugs the seek bar as the panel grows, so the row slides into
            // place above it.
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.leftMargin: 8
            anchors.rightMargin: 8
            spacing: 8

            IconButton {
                iconName: "brightness-high"
                tip: qsTr("Brightness")
            }
            Slider {
                id: brightnessSlider
                Layout.fillWidth: true
                from: -100
                to: 100
                focusPolicy: Qt.NoFocus
                enabled: root.player.hasFile && !root.player.tracksLoading

                // Follow the player's value, except while the user holds the
                // handle. No stepSize: the bridge needs the raw drag value and
                // the styles would draw a tick per step.
                Binding on value {
                    value: root.player.adjustBrightness
                    when: !brightnessSlider.pressed
                    restoreMode: Binding.RestoreNone
                }

                // A drag snaps (the bridge owns the rule) and the handle shows
                // the snapped value; setValue does not emit moved, so this
                // cannot loop.
                onMoved: {
                    root.player.setAdjustment("brightness", value, true)
                    value = root.player.adjustBrightness
                }

                // The wheel steps by 1 per notch, up raising it, no snapping;
                // a whole notch accumulates from finer wheels and touchpads.
                WheelHandler {
                    property real notch: 0
                    onWheel: (event) => {
                        notch += event.angleDelta.y
                        while (notch >= 120) {
                            notch -= 120
                            root.player.stepAdjustment("brightness", 1)
                        }
                        while (notch <= -120) {
                            notch += 120
                            root.player.stepAdjustment("brightness", -1)
                        }
                    }
                }

                // A visible notch at 0, at the middle of the -100..100 range,
                // whatever default mpv.conf sets (AC-UI-002.14). The notch
                // shares the background's z, and children declared here are
                // inserted before the style's background, so the background
                // paints over it: the handle - a separate item at z: 0 in
                // FluentWinUI3, drawn by the background itself in the KDE
                // styles - always covers the notch at 0, and the groove
                // crosses it elsewhere. A higher z would cross the handle.
                Rectangle {
                    z: -1
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.verticalCenter: parent.verticalCenter
                    width: 2
                    height: 14
                    radius: 1
                    color: "#808080"
                }
            }

            IconButton {
                iconName: "contrast"
                tip: qsTr("Contrast")
            }
            Slider {
                id: contrastSlider
                Layout.fillWidth: true
                from: -100
                to: 100
                focusPolicy: Qt.NoFocus
                enabled: root.player.hasFile && !root.player.tracksLoading

                Binding on value {
                    value: root.player.adjustContrast
                    when: !contrastSlider.pressed
                    restoreMode: Binding.RestoreNone
                }

                onMoved: {
                    root.player.setAdjustment("contrast", value, true)
                    value = root.player.adjustContrast
                }

                WheelHandler {
                    property real notch: 0
                    onWheel: (event) => {
                        notch += event.angleDelta.y
                        while (notch >= 120) {
                            notch -= 120
                            root.player.stepAdjustment("contrast", 1)
                        }
                        while (notch <= -120) {
                            notch += 120
                            root.player.stepAdjustment("contrast", -1)
                        }
                    }
                }

                // A visible notch at 0, at the middle of the -100..100 range,
                // whatever default mpv.conf sets (AC-UI-002.14). The notch
                // shares the background's z, and children declared here are
                // inserted before the style's background, so the background
                // paints over it: the handle - a separate item at z: 0 in
                // FluentWinUI3, drawn by the background itself in the KDE
                // styles - always covers the notch at 0, and the groove
                // crosses it elsewhere. A higher z would cross the handle.
                Rectangle {
                    z: -1
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.verticalCenter: parent.verticalCenter
                    width: 2
                    height: 14
                    radius: 1
                    color: "#808080"
                }
            }

            IconButton {
                iconName: "adjustcurves"
                tip: qsTr("Gamma")
            }
            Slider {
                id: gammaSlider
                Layout.fillWidth: true
                from: -100
                to: 100
                focusPolicy: Qt.NoFocus
                enabled: root.player.hasFile && !root.player.tracksLoading

                Binding on value {
                    value: root.player.adjustGamma
                    when: !gammaSlider.pressed
                    restoreMode: Binding.RestoreNone
                }

                onMoved: {
                    root.player.setAdjustment("gamma", value, true)
                    value = root.player.adjustGamma
                }

                WheelHandler {
                    property real notch: 0
                    onWheel: (event) => {
                        notch += event.angleDelta.y
                        while (notch >= 120) {
                            notch -= 120
                            root.player.stepAdjustment("gamma", 1)
                        }
                        while (notch <= -120) {
                            notch += 120
                            root.player.stepAdjustment("gamma", -1)
                        }
                    }
                }

                // A visible notch at 0, at the middle of the -100..100 range,
                // whatever default mpv.conf sets (AC-UI-002.14). The notch
                // shares the background's z, and children declared here are
                // inserted before the style's background, so the background
                // paints over it: the handle - a separate item at z: 0 in
                // FluentWinUI3, drawn by the background itself in the KDE
                // styles - always covers the notch at 0, and the groove
                // crosses it elsewhere. A higher z would cross the handle.
                Rectangle {
                    z: -1
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.verticalCenter: parent.verticalCenter
                    width: 2
                    height: 14
                    radius: 1
                    color: "#808080"
                }
            }
        }
    }

    Slider {
        id: seekBar
        Layout.fillWidth: true
        // In line with the row of buttons below.
        Layout.leftMargin: 8
        Layout.rightMargin: 8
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

        IconButton {
            iconName: "media-skip-backward"
            tip: qsTr("Previous")
            enabled: root.player.hasPrevious
            onClicked: root.player.playPrevious()
        }

        IconButton {
            readonly property bool showPlay: root.player.paused || !root.player.hasFile
            iconName: showPlay ? "media-playback-start" : "media-playback-pause"
            tip: showPlay ? qsTr("Play") : qsTr("Pause")
            enabled: root.player.hasFile
            onClicked: root.player.togglePause()
        }

        IconButton {
            iconName: "media-skip-forward"
            tip: qsTr("Next")
            enabled: root.player.hasNext
            onClicked: root.player.playNext()
        }

        // Separators group the buttons (AC-UI-002.11).
        ToolSeparator {
            id: firstSeparator
            // As tall as the row, without setting its height: FluentWinUI3's
            // separator is taller than the buttons.
            Layout.fillHeight: true
            Layout.preferredHeight: 0
            Binding {
                target: firstSeparator.contentItem
                property: "color"
                value: root.separatorColor
                when: root.separatorColor.a > 0
            }
        }

        Label {
            Layout.leftMargin: 8
            text: root.player.timeText
            // From the palette, so the full-screen controls can make it light.
            color: palette.windowText
            font.family: "Segoe UI"
            font.features: { "tnum": 1 }
        }

        // The current file's name, as it is (never markup), in the full-screen
        // controls. It takes the remaining width and shrinks to nothing before
        // any button moves; elided, it shows the whole name on hover
        // (AC-UI-002.12).
        Label {
            id: fileNameLabel
            visible: root.showFileName
            Layout.leftMargin: 8
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            // A long name doesn't widen the row; it gets what is left.
            Layout.preferredWidth: 0
            text: root.player.fileName
            textFormat: Text.PlainText
            elide: Text.ElideRight
            color: palette.windowText
            font.family: "Segoe UI"

            HoverHandler { id: fileNameHover }

            // Above the video (D-1.2): its own window, or inside the Wayland
            // full-screen controls (`inlineTips`), on one line.
            PlainToolTip {
                id: fileNameTip
                // Not while disabled (collapsed full-screen controls; see IconButton).
                visible: fileNameHover.hovered && fileNameLabel.enabled && fileNameLabel.truncated
                text: fileNameLabel.text
                delay: Qt.styleHints.mousePressAndHoldInterval
                popupType: root.inlineTips ? Popup.Item : Popup.Window
                singleLine: root.inlineTips

                // Inside the window: above the label, but never past its top edge.
                Binding on y {
                    when: root.inlineTips
                    // Mapped when it shows: the layout has settled by then.
                    value: fileNameTip.visible ? Math.max(-fileNameLabel.mapToItem(null, 0, 0).y, -fileNameTip.implicitHeight - 4)
                                               : -fileNameTip.implicitHeight - 4
                }
            }
        }

        // Takes the remaining width when there is no name; shrinks first in a
        // narrow window.
        Item {
            visible: !root.showFileName
            Layout.fillWidth: true
        }

        // Not checkable: the icon shows the state. Enabled with or without a
        // file, like F11.
        IconButton {
            iconName: root.player.fullscreen ? "view-restore" : "view-fullscreen"
            tip: root.player.fullscreen ? qsTr("Exit full screen") : qsTr("Full screen")
            onClicked: root.player.toggleFullscreen()
        }

        // The picture adjustments' toggle (AC-UI-002.13): shown pressed while
        // the panel is open, and it works with or without a file, like Full
        // screen. The bridge's property is read-only, so the click goes
        // through the invokable.
        IconButton {
            iconName: "adjustcurves"
            tip: qsTr("Picture adjustments")
            checkable: true
            checked: root.player.adjustmentsOpen
            onClicked: root.player.toggleAdjustments()
        }

        ToolSeparator {
            id: secondSeparator
            Layout.fillHeight: true
            Layout.preferredHeight: 0
            Binding {
                target: secondSeparator.contentItem
                property: "color"
                value: root.separatorColor
                when: root.separatorColor.a > 0
            }
        }

        IconButton {
            iconName: root.player.muted ? "audio-volume-muted" : "audio-volume-high"
            tip: root.player.muted ? qsTr("Unmute") : qsTr("Mute")
            checkable: true
            checked: root.player.muted
            onClicked: root.player.toggleMute()
        }

        Slider {
            id: volumeSlider
            Layout.preferredWidth: 120
            from: 0
            to: 100
            // No stepSize: the styles draw a tick mark per step (101 here).
            // The player rounds the volume itself.
            enabled: !root.player.muted
            focusPolicy: Qt.NoFocus
            onMoved: root.player.setVolume(value)

            // Follow mpv's volume (mpv.conf, the saved volume), except while
            // the user holds the handle.
            Binding on value {
                value: root.player.volume
                when: !volumeSlider.pressed
                restoreMode: Binding.RestoreNone
            }
        }
    }

    // An icon button: the platform's icon by its freedesktop name, else the
    // bundled Breeze copy (REQ-UI-002), tinted with the style's text colour.
    // On Windows the icon comes through `image://themeicon/` (cpp/icons.h),
    // because Qt Quick's `icon.name` never reaches the Fluent glyphs. On
    // Linux `icon.name` finds the theme's icon or, in the `hicolor` theme
    // every loader searches last, the bundled copy (build.rs); `icon.source`
    // is the bundled copy again, for styles that fall back to it themselves.
    component IconButton: ToolButton {
        id: button
        required property string iconName
        property string tip
        readonly property bool platformEngine: Qt.platform.os === "windows"

        display: AbstractButton.IconOnly
        focusPolicy: Qt.NoFocus
        icon.name: platformEngine ? "" : iconName
        icon.source: platformEngine ? "image://themeicon/" + iconName : "icons/" + iconName + ".svg"
        icon.width: 20
        icon.height: 20
        icon.color: palette.buttonText

        // Above the video (D-1.2): its own window, or inside the Wayland
        // full-screen controls (`inlineTips`).
        ToolTip {
            id: buttonTip
            // Not while disabled: the collapsed full-screen controls are, and
            // a control may still count as hovered after its window was hidden
            // under the mouse.
            visible: button.hovered && button.enabled && button.tip !== ""
            text: button.tip
            delay: Qt.styleHints.mousePressAndHoldInterval
            popupType: root.inlineTips ? Popup.Item : Popup.Window

            // Inside the window: above the button, but never past its top edge.
            Binding on y {
                when: root.inlineTips
                // Mapped when it shows: the layout has settled by then.
                value: buttonTip.visible ? Math.max(-button.mapToItem(null, 0, 0).y, -buttonTip.implicitHeight - 4)
                                         : -buttonTip.implicitHeight - 4
            }
        }
    }
}
