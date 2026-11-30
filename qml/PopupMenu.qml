import QtQuick
import QtQuick.Controls

// Every menu and submenu (D-1.2, AC-UI-001.2).
Menu {
    // A separate native window: popups drawn inside the main window's scene
    // would end up underneath mpv's native video window.
    popupType: Popup.Window
    // No open/close animation: the window would show at full size for a
    // frame before the style's animation starts.
    enter: Transition {}
    exit: Transition {}

    // Entries added or removed while the menu is open (the track lists
    // filling in once a file has loaded): an open menu keeps the size it
    // opened with, so it follows its content here.
    onImplicitHeightChanged: if (opened) height = implicitHeight
    onImplicitWidthChanged: if (opened) width = implicitWidth
    // Back to the content's size, for the next time it opens.
    onClosed: {
        width = undefined
        height = undefined
    }
}
