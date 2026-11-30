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
    // FluentWinUI3 draws the menu's shadow outside it (negative insets), so
    // the popup window starts left of the menu. For File, the first menu,
    // that is left of the main window; with the window against a screen's
    // left edge (snapped, maximised) the popup window's corner falls on
    // another screen and Qt moves the menu there. Keep the shadow's edge on
    // the main window's screen (AC-UI-001.2).
    property real edgeShift: 0
    onAboutToShow: {
        edgeShift = 0
        const win = parent ? parent.Window.window : null
        if (!win)
            return
        // The parent's origin, not the shadow's edge: mapToGlobal of a point
        // on another screen comes back in that screen's coordinates.
        const entry = parent.mapToGlobal(0, 0).x + x
        const left = entry + Math.min(leftInset, 0)
        // Only the shadow crossing the edge: an entry on another screen (a
        // window across two monitors) keeps its menu next to it.
        if (entry >= win.screen.virtualX && left < win.screen.virtualX) {
            edgeShift = win.screen.virtualX - left
            x += edgeShift
        }
    }
    // Back to the content's size, for the next time it opens.
    onClosed: {
        x -= edgeShift
        edgeShift = 0
        width = undefined
        height = undefined
    }
}
