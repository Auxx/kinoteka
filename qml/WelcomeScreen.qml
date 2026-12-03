import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The welcome screen (REQ-UI-009): what the video area shows from start until
// the first file loads. The video window is hidden meanwhile, so this can be
// ordinary Qt content (D-1.2). Nothing here takes the keyboard focus, like the
// control bar (REQ-UI-002), so the window's shortcuts keep working.
Item {
    id: root

    required property var player

    signal openFileRequested()
    signal openUrlRequested()

    // The rows shown before the list scrolls.
    readonly property int visibleRows: 10
    readonly property int margin: 24
    readonly property real baseSize: Qt.application.font.pointSize > 0 ? Qt.application.font.pointSize : 10

    // A row's height, from a row that is never shown.
    RecentRow {
        id: probe
        visible: false
        modelData: "probe/probe"
        index: -1
    }

    Rectangle {
        anchors.fill: parent
        color: root.palette.window
    }

    ColumnLayout {
        id: column
        anchors.centerIn: parent
        // Long names and paths are elided; the tooltip shows them whole.
        width: Math.min(root.width - 2 * root.margin, 500)
        // Shorter than it wants in a short window: the list gives way first.
        height: Math.min(implicitHeight, root.height - 2 * root.margin)
        spacing: 12

        Image {
            Layout.alignment: Qt.AlignHCenter
            Layout.preferredWidth: 128
            Layout.preferredHeight: 128
            source: "qrc:/kinoteka/icon-256.png"
            sourceSize: Qt.size(256, 256)
            fillMode: Image.PreserveAspectFit
        }

        Label {
            Layout.alignment: Qt.AlignHCenter
            text: qsTr("Welcome")
            font.pointSize: root.baseSize * 2
            font.bold: true
            color: root.palette.windowText
        }

        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: 8
            Layout.bottomMargin: 8
            spacing: 12
            Button {
                text: qsTr("Open file…")
                focusPolicy: Qt.NoFocus
                onClicked: root.openFileRequested()
            }
            Button {
                text: qsTr("Open URL…")
                focusPolicy: Qt.NoFocus
                onClicked: root.openUrlRequested()
            }
        }

        Label {
            visible: list.count > 0
            text: qsTr("Recent files")
            font.bold: true
            color: root.palette.windowText
        }

        ListView {
            id: list
            visible: count > 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: Math.min(count, root.visibleRows) * probe.height
            Layout.minimumHeight: Math.min(count, 1) * probe.height
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            activeFocusOnTab: false
            model: root.player.recentFiles
            ScrollBar.vertical: ScrollBar {
                focusPolicy: Qt.NoFocus
            }
            delegate: RecentRow {
                width: ListView.view.width
            }
        }

        // With no recent files (AC-UI-009.3).
        Label {
            visible: list.count === 0
            Layout.alignment: Qt.AlignHCenter
            text: qsTr("Or drop a video file here")
            opacity: 0.7
            color: root.palette.windowText
        }
    }

    // One recent file: its name, and its folder below, smaller and dimmer.
    // Both as they are, never markup (as in RecentFileItem.qml).
    component RecentRow: ItemDelegate {
        id: row

        required property string modelData
        required property int index

        // `\` separates folders only on Windows; on Linux it can be part of
        // a name.
        readonly property int nameStart: Math.max(modelData.lastIndexOf("/"),
            Qt.platform.os === "windows" ? modelData.lastIndexOf("\\") : -1)
        readonly property string fileName: modelData.substring(nameStart + 1)
        readonly property string folder: nameStart > 0 ? modelData.substring(0, nameStart) : modelData.substring(0, 1)

        focusPolicy: Qt.NoFocus

        contentItem: ColumnLayout {
            spacing: 0
            Label {
                Layout.fillWidth: true
                text: row.fileName
                textFormat: Text.PlainText
                elide: Text.ElideRight
                color: row.highlighted ? row.palette.highlightedText : row.palette.text
            }
            Label {
                Layout.fillWidth: true
                text: row.folder
                textFormat: Text.PlainText
                elide: Text.ElideMiddle
                font.pointSize: root.baseSize * 0.85
                opacity: 0.7
                color: row.highlighted ? row.palette.highlightedText : row.palette.text
            }
        }

        // After the click has been handled: opening reorders Recent files,
        // which replaces this row under the click.
        onClicked: {
            const i = index
            Qt.callLater(() => root.player.openRecent(i))
        }

        // The full path, as it is, never markup.
        ToolTip {
            id: pathToolTip
            visible: row.hovered
            delay: 500
            text: row.modelData
            contentItem: Label {
                text: pathToolTip.text
                textFormat: Text.PlainText
                font: pathToolTip.font
                wrapMode: Text.Wrap
                color: pathToolTip.palette.toolTipText
            }
        }
    }
}
