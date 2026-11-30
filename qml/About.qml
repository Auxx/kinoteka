import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Help → About Kinoteka (REQ-UI-004): non-modal, its own window above the
// video (D-1.2), owned by the main window. There is one: opening it again
// brings it forward (AC-UI-004.2).
Window {
    id: about

    required property Window ownerWindow
    required property var player

    title: qsTr("About Kinoteka")
    transientParent: ownerWindow
    // Customize: only the hints listed, so no minimise or maximise button.
    flags: Qt.Dialog | Qt.CustomizeWindowHint | Qt.WindowTitleHint | Qt.WindowCloseButtonHint
    modality: Qt.NonModal
    color: palette.window

    // Fixed size from the content, a long mpv version included (AC-UI-004.1).
    // At least wide enough for the title bar's text.
    readonly property int contentWidth: Math.max(320, Math.ceil(layout.implicitWidth) + 2 * layout.anchors.margins)
    readonly property int contentHeight: Math.ceil(layout.implicitHeight) + 2 * layout.anchors.margins
    width: contentWidth
    height: contentHeight
    minimumWidth: contentWidth
    maximumWidth: contentWidth
    minimumHeight: contentHeight
    maximumHeight: contentHeight

    function show() {
        // raise() doesn't restore a minimised window (AC-UI-004.2).
        if (about.visibility === Window.Minimized)
            about.showNormal()
        about.visible = true
        about.raise()
        about.requestActivate()
        closeButton.forceActiveFocus()
    }

    ColumnLayout {
        id: layout
        anchors.fill: parent
        anchors.margins: 16
        spacing: 16

        // Selectable, so the versions can be copied into a bug report
        // (AC-UI-004.4).
        TextEdit {
            id: versions
            readOnly: true
            selectByMouse: true
            textFormat: TextEdit.PlainText
            color: about.palette.windowText
            selectionColor: about.palette.highlight
            selectedTextColor: about.palette.highlightedText
            font: closeButton.font
            text: "Kinoteka " + about.player.appVersion + "\n"
                + (about.player.mpvVersion.length > 0
                   ? "libmpv " + about.player.mpvVersion
                   : qsTr("libmpv (not started)"))
        }

        Button {
            id: closeButton
            Layout.alignment: Qt.AlignRight
            text: qsTr("Close")
            focus: true
            onClicked: about.close()
            Keys.onReturnPressed: about.close()
        }
    }

    // Esc wherever the focus is in this window (AC-UI-004.3).
    Shortcut {
        sequence: "Esc"
        onActivated: about.close()
    }
}
