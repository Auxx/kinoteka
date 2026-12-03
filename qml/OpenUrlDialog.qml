import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// File → Open URL… (REQ-UI-008): a field for an http(s) link, Open and
// Cancel. Modal to the main window, its own window above the video, in full
// screen too (D-1.2). The link is checked when Open is pressed; a bad one
// shows its error under the field and the dialog stays open (AC-UI-008.2).
Window {
    id: dialog

    required property Window ownerWindow
    required property var player

    property string error: ""

    transientParent: ownerWindow
    flags: Qt.Dialog | Qt.WindowTitleHint | Qt.WindowCloseButtonHint
    modality: Qt.WindowModal
    color: palette.window
    title: qsTr("Open URL")

    width: 480
    height: layout.implicitHeight + 32

    function open() {
        field.text = ""
        dialog.error = ""
        dialog.visible = true
        dialog.raise()
        dialog.requestActivate()
        field.forceActiveFocus()
    }

    function tryOpen() {
        if (!openButton.enabled)
            return
        const err = dialog.player.openWebUrl(field.text)
        if (err === "") {
            dialog.close()
        } else {
            dialog.error = err
            field.selectAll()
            field.forceActiveFocus()
        }
    }

    ColumnLayout {
        id: layout
        anchors.fill: parent
        anchors.margins: 16
        spacing: 8

        // QtQuick has no buddy mnemonics, so no `&` here.
        Label {
            text: qsTr("URL:")
        }

        TextField {
            id: field
            Layout.fillWidth: true
            placeholderText: "https://"
            onTextEdited: dialog.error = ""
            onAccepted: dialog.tryOpen()
        }

        // Always one line tall, so an error doesn't resize the window.
        // Breeze's negative text colour, readable on light and dark.
        Label {
            Layout.fillWidth: true
            Layout.minimumHeight: fontMetrics.height
            text: dialog.error
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            color: "#da4453"
            FontMetrics {
                id: fontMetrics
            }
        }

        DialogButtonBox {
            Layout.fillWidth: true
            Layout.topMargin: 8
            padding: 0
            Button {
                id: openButton
                text: qsTr("Open")
                highlighted: true
                enabled: field.text.trim().length > 0
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
                // Qt Quick buttons press on Space only; Enter on a focused
                // button does what the button says, as in KDE and Windows.
                Keys.onReturnPressed: dialog.tryOpen()
                Keys.onEnterPressed: dialog.tryOpen()
            }
            Button {
                text: qsTr("Cancel")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
                Keys.onReturnPressed: dialog.close()
                Keys.onEnterPressed: dialog.close()
            }
            onAccepted: dialog.tryOpen()
            onRejected: dialog.close()
        }
    }

    // Wherever the focus is in the dialog (AC-UI-008.1).
    Shortcut {
        sequence: "Esc"
        onActivated: dialog.close()
    }
}
