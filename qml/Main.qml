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
            player: mpvPlayer
        }
    }

    onScreenChanged: videoArea.syncVideoRect()

    Component.onCompleted: {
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
