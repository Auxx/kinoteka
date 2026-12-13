import QtQuick
import QtQuick.Controls

// A tooltip whose text is shown as it is, never markup: file names and paths
// (AC-UI-001.3). The styles' own content items read `<i>` as markup.
ToolTip {
    id: tip

    // One line, at most as wide as the window less 8 px on each side, elided
    // in the middle: for a tooltip that can't leave its window.
    property bool singleLine: false

    Binding on width {
        when: tip.singleLine && tip.parent !== null
        value: Math.min(tip.implicitWidth, tip.parent.Window.width - 16)
    }

    contentItem: Label {
        // Union's ToolTip sizes itself from its content item's maximumWidth;
        // without one its width is NaN and it loops in polish(). As wide as
        // Union's own: 70 average characters, then it wraps.
        readonly property real maximumWidth: metrics.averageCharacterWidth * 70

        text: tip.text
        textFormat: Text.PlainText
        font: tip.font
        wrapMode: tip.singleLine ? Text.NoWrap : Text.Wrap
        elide: tip.singleLine ? Text.ElideMiddle : Text.ElideNone
        color: tip.palette.toolTipText

        FontMetrics {
            id: metrics
            font: tip.font
        }
    }
}
