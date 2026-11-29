import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts

import com.kinoteka.app

ApplicationWindow {
    id: mainWindow

    width: 1280
    height: 720 + menuBar.implicitHeight + controls.implicitHeight
    visible: true
    title: "Kinoteka"

    Player {
        id: mpvPlayer
    }

    menuBar: MenuBar {
        visible: !mpvPlayer.fullscreen
        Menu {
            title: qsTr("&File")
            // A separate native window: popups drawn inside the main window's
            // scene would end up underneath mpv's native video window.
            popupType: Popup.Window
            // No open/close animation: the window would show at full size for
            // a frame before the style's animation starts.
            enter: Transition {}
            exit: Transition {}
            Action {
                text: qsTr("&Open file…")
                onTriggered: fileDialog.open()
            }
        }
    }

    FileDialog {
        id: fileDialog
        title: qsTr("Open file")
        nameFilters: [
            qsTr("Video files (*.mkv *.mp4 *.m4v *.mov *.webm *.ts *.m2ts *.avi)"),
            qsTr("All files (*)")
        ]
        onAccepted: mpvPlayer.openUrl(selectedFile.toString())
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Placeholder for the native video window, which mpv draws into.
        Rectangle {
            id: videoArea
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: "black"

            function syncVideoRect() {
                if (!mainWindow.contentItem)
                    return
                const p = videoArea.mapToItem(null, 0, 0)
                mpvPlayer.setVideoRect(p.x, p.y, width, height, mainWindow.screen.devicePixelRatio)
            }

            onXChanged: syncVideoRect()
            onYChanged: syncVideoRect()
            onWidthChanged: syncVideoRect()
            onHeightChanged: syncVideoRect()
        }

        Controls {
            id: controls
            Layout.fillWidth: true
            visible: !mpvPlayer.fullscreen
            player: mpvPlayer
        }
    }

    // Full screen follows the Player. Remember the windowed state (normal or
    // maximised) so leaving full screen restores it.
    property int windowedVisibility: Window.Windowed
    Connections {
        target: mpvPlayer
        function onFullscreenChanged() {
            if (mpvPlayer.fullscreen) {
                mainWindow.windowedVisibility = mainWindow.visibility
                mainWindow.showFullScreen()
            } else if (mainWindow.windowedVisibility === Window.Maximized) {
                mainWindow.showMaximized()
            } else {
                mainWindow.showNormal()
            }
        }
    }

    // Keys when a Qt window has the focus; mpv's own key bindings cover the
    // case where its video window has it.
    Shortcut {
        sequence: "F11"
        onActivated: mpvPlayer.toggleFullscreen()
    }
    Shortcut {
        sequence: "Esc"
        enabled: mpvPlayer.fullscreen
        onActivated: mpvPlayer.exitFullscreen()
    }

    FsOverlay {
        player: mpvPlayer
        mainWindow: mainWindow
    }

    onScreenChanged: {
        console.info("kinoteka: window on screen", screen.name)
        videoArea.syncVideoRect()
    }

    // Testing aid: --quit-after=SECONDS closes the window like its X button.
    Timer {
        interval: mpvPlayer.quitAfter * 1000
        running: mpvPlayer.quitAfter > 0
        onTriggered: mainWindow.close()
    }

    // Stop mpv before Qt destroys the native window (and mpv's child window
    // with it).
    onClosing: mpvPlayer.shutdown()

    Component.onCompleted: {
        console.info("kinoteka: window on screen", screen.name, "of", Qt.application.screens.map(s => s.name).join(","))
        const screens = Qt.application.screens
        if (mpvPlayer.initialScreen >= 0 && mpvPlayer.initialScreen < screens.length) {
            const s = screens[mpvPlayer.initialScreen]
            x = s.virtualX + (s.width - width) / 2
            y = s.virtualY + (s.height - height) / 2
        }
        mpvPlayer.attachVideo(videoArea)
        videoArea.syncVideoRect()
    }
}
