import QtQuick
import QtQuick.Controls

// A tooltip whose text is shown as it is, never markup: file names and paths
// (AC-UI-001.3). The styles' own content items read `<i>` as markup.
ToolTip {
    id: tip

    contentItem: Label {
        // Union's ToolTip sizes itself from its content item's maximumWidth;
        // without one its width is NaN and it loops in polish(). As wide as
        // Union's own: 70 average characters, then it wraps.
        readonly property real maximumWidth: metrics.averageCharacterWidth * 70

        text: tip.text
        textFormat: Text.PlainText
        font: tip.font
        wrapMode: Text.Wrap
        color: tip.palette.toolTipText

        FontMetrics {
            id: metrics
            font: tip.font
        }
    }
}
