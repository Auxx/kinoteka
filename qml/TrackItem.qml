import QtQuick
import QtQuick.Controls

// One entry of Play → Audio track, Subtitle track (AC-UI-001.5) or Contrast
// (AC-UI-001.8).
MenuItem {
    id: item

    // The entry's index in the player's list; -1 for No audio / No subtitles.
    required property int trackIndex
    // The player's active index for this kind of track.
    required property int activeIndex
    // The submenu's exclusive group, which the style draws as radio bullets.
    required property ActionGroup group
    required property string label
    // True for Kinoteka's own texts with a mnemonic (`&Auto`); false for a
    // text shown as it is, such as a track label.
    property bool mnemonic: false

    // Asks for this track; the bullet moves once mpv reports it.
    signal chosen(int trackIndex)

    readonly property bool active: trackIndex === activeIndex

    action: Action {
        id: trackAction
        // `&` doubled so the item sets no mnemonic from a track label.
        text: item.mnemonic ? item.label : item.label.replace(/&/g, "&&")
        checkable: true
        checked: item.active
        ActionGroup.group: item.group
        onTriggered: item.chosen(item.trackIndex)
        // The bullet always shows mpv's active track (AC-UI-001.5). A click
        // checks the clicked entry and the exclusive group unchecks the
        // previous one; KDE's mnemonic toggles an entry without triggering
        // it. Whatever changed it, the entry takes its value from the player
        // again, after the change has finished (doing it at once fights the
        // exclusive group); the bullet moves once mpv reports the switch.
        onCheckedChanged: () => {
            if (trackAction.checked !== item.active)
                Qt.callLater(item.rebind)
        }
    }

    function rebind() {
        trackAction.checked = Qt.binding(() => item.active)
    }

    // The label shown as it is. The styles' own labels don't: KDE's shows
    // `&&` as `&&` and reads `<i>` as markup.
    contentItem: Label {
        // A mnemonic's `&` isn't shown (as Qt's own menus do without Alt).
        text: item.mnemonic ? item.label.replace(/&(.)/g, "$1") : item.label
        textFormat: Text.PlainText
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
        font: item.font
        // Clear of the radio bullet, which the styles draw at the same x.
        leftPadding: !item.mirrored && item.indicator ? item.indicator.width + item.spacing : 0
        rightPadding: item.mirrored && item.indicator ? item.indicator.width + item.spacing : 0
        color: item.highlighted ? item.palette.highlightedText : item.palette.text
    }
}
