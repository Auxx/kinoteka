import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The message for a file that can't be played or a recent file that no longer
// exists (REQ-PLAY-008): non-modal, OK only, its own window above the video
// (D-1.2). There is one: another error while it shows replaces its text
// (AC-PLAY-008.4).
//
// Not a QtQuick.Dialogs MessageDialog: where the platform has no native one
// (KDE), Qt's fallback reads the text as markup when it looks like HTML, and a
// name like `<b>.mkv` must show as it is (AC-PLAY-008.5).
Window {
    id: dialog

    required property Window ownerWindow

    // Owned by the main window, so it stays above it, in full screen too.
    transientParent: ownerWindow
    flags: Qt.Dialog | Qt.WindowTitleHint | Qt.WindowCloseButtonHint
    modality: Qt.NonModal
    color: palette.window

    width: 480
    height: layout.implicitHeight + 32

    function show(title, text) {
        dialog.title = title
        message.text = text
        dialog.visible = true
        dialog.raise()
        dialog.requestActivate()
    }

    ColumnLayout {
        id: layout
        anchors.fill: parent
        anchors.margins: 16
        spacing: 16

        Label {
            id: message
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }

        Button {
            Layout.alignment: Qt.AlignRight
            text: qsTr("OK")
            focus: true
            onClicked: dialog.close()
            Keys.onReturnPressed: dialog.close()
            Keys.onEscapePressed: dialog.close()
        }
    }
}
