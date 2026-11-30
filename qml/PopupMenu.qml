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
}
