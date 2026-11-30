import QtQuick
import QtQuick.Controls

// One entry of File → Recent files (AC-UI-001.3).
MenuItem {
    id: item

    required property string modelData
    // `\` separates folders only on Windows; on Linux it can be part of a name.
    readonly property string fileName: modelData.split(Qt.platform.os === "windows" ? /[\\/]/ : /\//).pop()

    // `&` doubled so the item sets no mnemonic from the name (AC-UI-001.3).
    text: fileName.replace(/&/g, "&&")

    // The name shown as it is. The styles' own labels don't: KDE's shows
    // `&&` as `&&` and reads `<i>` as markup.
    contentItem: Label {
        text: item.fileName
        textFormat: Text.PlainText
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
        font: item.font
        color: item.highlighted ? item.palette.highlightedText : item.palette.text
    }

    // The full path tells files with the same name apart; its own window, or
    // the menu's window clips it.
    readonly property alias pathToolTip: pathToolTip
    ToolTip {
        id: pathToolTip
        popupType: Popup.Window
        visible: item.hovered
        delay: 500
        text: item.modelData
        // The path as it is, never markup.
        contentItem: Label {
            text: pathToolTip.text
            textFormat: Text.PlainText
            font: pathToolTip.font
            wrapMode: Text.Wrap
            color: pathToolTip.palette.toolTipText
        }
    }
}
