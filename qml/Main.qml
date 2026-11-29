import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.kinoteka.app

ApplicationWindow {
    id: mainWindow

    width: 1280
    height: 720 + menuBar.implicitHeight
    visible: true
    title: "Kinoteka"

    Player {
        id: player
    }

    menuBar: MenuBar {
        Menu {
            title: qsTr("&File")
            Action {
                text: qsTr("&Open file…")
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            id: videoArea
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: "black"
        }
    }

    Component.onCompleted: {
        const screens = Qt.application.screens
        if (player.initialScreen >= 0 && player.initialScreen < screens.length) {
            const s = screens[player.initialScreen]
            x = s.virtualX + (s.width - width) / 2
            y = s.virtualY + (s.height - height) / 2
        }
    }
}
