import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts

import com.kinoteka.app

ApplicationWindow {
    id: mainWindow

    width: 1280
    // The control bar fits without overlap (AC-UI-002.1).
    minimumWidth: 640
    visible: true

    // The first size: 720 px of video plus the bars, once their heights have
    // settled. Not a lasting binding: the bars' heights change later (an icon
    // that swaps, the style), and a live binding would then resize the window
    // over full screen, a maximised window or the user's own size.
    property bool firstFrameShown: false
    onFrameSwapped: firstFrameShown = true
    Binding on height {
        when: !mainWindow.firstFrameShown && !mpvPlayer.fullscreen
        value: 720 + menuBar.implicitHeight + controlBar.implicitHeight
        restoreMode: Binding.RestoreNone
    }
    title: mpvPlayer.windowTitle

    // When a menu of the menu bar last closed (Date.now()): the press that
    // closes a menu reaches the video too, and is not a click on it.
    property double menuClosedAt: 0

    Player {
        id: mpvPlayer
    }

    menuBar: MenuBar {
        visible: !mpvPlayer.fullscreen
        // FluentWinUI3 pads the menu bar like a toolbar (8 px above and below,
        // a 48 px background); other Windows apps, and KDE, have no padding
        // round it. As tall as its entries.
        topPadding: 0
        bottomPadding: 0
        implicitHeight: implicitContentHeight
        PopupMenu {
            id: fileMenu
            title: qsTr("&File")
            onClosed: mainWindow.menuClosedAt = Date.now()
            Action {
                text: qsTr("&Open file…")
                // Handed to the full-screen Shortcut below while the menu
                // bar is hidden.
                shortcut: mpvPlayer.fullscreen ? "" : "Ctrl+O"
                onTriggered: fileDialog.open()
            }
            Action {
                text: qsTr("Open &URL…")
                shortcut: mpvPlayer.fullscreen ? "" : "Ctrl+U"
                onTriggered: openUrlDialog.open()
            }
            PopupMenu {
                id: recentMenu
                title: qsTr("&Recent files")
                // The submenu's entry follows this (AC-UI-001.4).
                enabled: mpvPlayer.recentFiles.length > 0
                Instantiator {
                    model: mpvPlayer.recentFiles
                    delegate: RecentFileItem {
                        required property int index
                        // After the menu has handled the click: opening
                        // reorders Recent files, which replaces this entry
                        // before the menu's own handler could close it.
                        onTriggered: {
                            const i = index
                            Qt.callLater(() => mpvPlayer.openRecent(i))
                        }
                    }
                    onObjectAdded: (index, object) => recentMenu.insertItem(index, object)
                    onObjectRemoved: (index, object) => recentMenu.removeItem(object)
                }
                MenuSeparator {}
                Action {
                    text: qsTr("&Clear list")
                    onTriggered: mpvPlayer.clearRecent()
                }
            }
            Action {
                text: qsTr("&Edit mpv.conf")
                onTriggered: mpvPlayer.editConfig()
            }
            MenuSeparator {}
            Action {
                text: qsTr("E&xit")
                // The same shutdown as the close button, saving the state.
                onTriggered: mainWindow.close()
            }
        }
        PopupMenu {
            id: playMenu
            title: qsTr("&Play")
            onClosed: mainWindow.menuClosedAt = Date.now()
            PopupMenu {
                id: audioMenu
                title: qsTr("&Audio track")
                enabled: mpvPlayer.hasFile || mpvPlayer.tracksLoading
                ActionGroup { id: audioGroup }
                TrackItem {
                    trackIndex: -1
                    activeIndex: mpvPlayer.audioIndex
                    group: audioGroup
                    label: qsTr("No audio")
                    // Only Loading tracks shows until the file has loaded.
                    visible: !mpvPlayer.tracksLoading
                    height: visible ? implicitHeight : 0
                    onChosen: i => mpvPlayer.selectAudio(i)
                }
                // Only above tracks (AC-UI-001.5).
                MenuSeparator {
                    visible: !mpvPlayer.tracksLoading && mpvPlayer.audioTracks.length > 0
                    height: visible ? implicitHeight : 0
                }
                // Until the file has loaded and mpv has listed its tracks
                // (AC-UI-001.5).
                MenuItem {
                    text: qsTr("Loading tracks…")
                    enabled: false
                    visible: mpvPlayer.tracksLoading
                    height: visible ? implicitHeight : 0
                }
                Instantiator {
                    model: mpvPlayer.audioTracks
                    delegate: TrackItem {
                        required property int index
                        required property string modelData
                        trackIndex: index
                        activeIndex: mpvPlayer.audioIndex
                        group: audioGroup
                        label: modelData
                        onChosen: i => mpvPlayer.selectAudio(i)
                    }
                    // After No audio, the separator and Loading tracks.
                    onObjectAdded: (index, object) => audioMenu.insertItem(index + 3, object)
                    onObjectRemoved: (index, object) => audioMenu.removeItem(object)
                }
            }
            PopupMenu {
                id: subtitleMenu
                title: qsTr("&Subtitle track")
                enabled: mpvPlayer.hasFile || mpvPlayer.tracksLoading
                ActionGroup { id: subtitleGroup }
                TrackItem {
                    trackIndex: -1
                    activeIndex: mpvPlayer.subtitleIndex
                    group: subtitleGroup
                    label: qsTr("No subtitles")
                    // Only Loading tracks shows until the file has loaded.
                    visible: !mpvPlayer.tracksLoading
                    height: visible ? implicitHeight : 0
                    onChosen: i => mpvPlayer.selectSubtitle(i)
                }
                // Only above tracks (AC-UI-001.5).
                MenuSeparator {
                    visible: !mpvPlayer.tracksLoading && mpvPlayer.subtitleTracks.length > 0
                    height: visible ? implicitHeight : 0
                }
                // Until the file has loaded and mpv has listed its tracks
                // (AC-UI-001.5).
                MenuItem {
                    text: qsTr("Loading tracks…")
                    enabled: false
                    visible: mpvPlayer.tracksLoading
                    height: visible ? implicitHeight : 0
                }
                Instantiator {
                    model: mpvPlayer.subtitleTracks
                    delegate: TrackItem {
                        required property int index
                        required property string modelData
                        trackIndex: index
                        activeIndex: mpvPlayer.subtitleIndex
                        group: subtitleGroup
                        label: modelData
                        onChosen: i => mpvPlayer.selectSubtitle(i)
                    }
                    // After No subtitles, the separator and Loading tracks.
                    onObjectAdded: (index, object) => subtitleMenu.insertItem(index + 3, object)
                    onObjectRemoved: (index, object) => subtitleMenu.removeItem(object)
                }
            }
            PopupMenu {
                id: contrastMenu
                title: qsTr("&Contrast ratio")
                // REQ-PLAY-009, AC-UI-001.8. Not while a file loads: the
                // contrast is already the new file's, but a pick would be
                // saved on the file mpv still has.
                enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
                ActionGroup { id: contrastGroup }
                TrackItem {
                    trackIndex: 0
                    activeIndex: mpvPlayer.contrastIndex
                    group: contrastGroup
                    label: qsTr("&Auto")
                    mnemonic: true
                    onChosen: i => mpvPlayer.selectContrast(i)
                }
                TrackItem {
                    trackIndex: 1
                    activeIndex: mpvPlayer.contrastIndex
                    group: contrastGroup
                    label: qsTr("&Infinite")
                    mnemonic: true
                    onChosen: i => mpvPlayer.selectContrast(i)
                }
                // Only when mpv.conf sets a number (AC-PLAY-009.1).
                TrackItem {
                    trackIndex: 2
                    activeIndex: mpvPlayer.contrastIndex
                    group: contrastGroup
                    label: qsTr("%1:1 (mpv.conf)").arg(mpvPlayer.contrastDefault)
                    visible: mpvPlayer.contrastDefault !== ""
                    height: visible ? implicitHeight : 0
                    onChosen: i => mpvPlayer.selectContrast(i)
                }
            }
        }
        PopupMenu {
            id: helpMenu
            title: qsTr("&Help")
            onClosed: mainWindow.menuClosedAt = Date.now()
            Action {
                text: qsTr("&About Kinoteka")
                onTriggered: aboutWindow.show()
            }
        }
    }

    About {
        id: aboutWindow
        ownerWindow: mainWindow
        player: mpvPlayer
    }

    ErrorDialog {
        id: errorDialog
        ownerWindow: mainWindow
    }
    OpenUrlDialog {
        id: openUrlDialog
        ownerWindow: mainWindow
        player: mpvPlayer
    }
    Connections {
        target: mpvPlayer
        function onErrorOccurred(title, text) {
            errorDialog.show(title, text)
        }
    }

    FileDialog {
        id: fileDialog
        title: qsTr("Open file")
        // The video files of the folder list, from VIDEO_EXTENSIONS in
        // src/folder.rs (upper case too on Linux).
        nameFilters: [
            qsTr("Video files (%1)").arg(mpvPlayer.videoPatterns.join(" ")),
            qsTr("All files (*)")
        ]
        onAccepted: mpvPlayer.openFileUrl(selectedFile.toString())
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // Placeholder for the native video window, which mpv draws into.
        Rectangle {
            id: videoArea
            Layout.fillWidth: true
            Layout.fillHeight: true
            // The theme's background under the welcome screen (REQ-UI-009).
            color: mpvPlayer.welcome ? palette.window : "black"

            function syncVideoRect() {
                if (!mainWindow.contentItem)
                    return
                const p = videoArea.mapToItem(null, 0, 0)
                mpvPlayer.setVideoRect(p.x, p.y, width, height, mainWindow.screen.devicePixelRatio)
            }

            onXChanged: syncVideoRect()
            onYChanged: syncVideoRect()
            onWidthChanged: syncVideoRect()
            onHeightChanged: syncVideoRect()

            // Input over the video reaches Qt on both platforms (D-3.1): the
            // Linux video surface ignores input, and on Windows the video
            // host window lets the mouse through and mpv's window takes none.
            // Every left click plays or pauses, so the two clicks of a
            // double-click cancel out and it only toggles full screen
            // (AC-UI-003.9). A press and drag is no tap (DragThreshold).
            // A press while a menu is open, or just after one closed, closed
            // that menu: its tap does nothing (AC-UI-003.9).
            // Not on the welcome screen (AC-UI-009.6).
            TapHandler {
                enabled: !mpvPlayer.welcome
                property bool closedMenu: false
                onPressedChanged: if (pressed)
                    closedMenu = fileMenu.visible || playMenu.visible || helpMenu.visible
                        || Date.now() - mainWindow.menuClosedAt < 250
                onTapped: if (!closedMenu) mpvPlayer.togglePause()
                onDoubleTapped: mpvPlayer.toggleFullscreen()
            }

            // A file dropped on the video opens as by Open… (REQ-UI-007);
            // drags reach Qt like the mouse does (D-3.1). A drag with no
            // local file in it is refused (AC-UI-007.3). Every drop is a
            // copy, never the move Shift proposes: a move tells Explorer to
            // delete the dropped file.
            DropArea {
                anchors.fill: parent
                property bool canOpen: false
                onEntered: (drag) => {
                    canOpen = mpvPlayer.canDrop(drag.urls.map(u => u.toString()))
                    if (canOpen)
                        drag.accept(Qt.CopyAction)
                    else
                        drag.accepted = false
                }
                onPositionChanged: (drag) => {
                    if (canOpen)
                        drag.accept(Qt.CopyAction)
                }
                onDropped: (drop) => {
                    mpvPlayer.openDropped(drop.urls.map(u => u.toString()))
                    drop.accept(Qt.CopyAction)
                    mainWindow.raise()
                    mainWindow.requestActivate()
                }
            }

            // In full screen, hide the cursor after 2 s without movement.
            MouseArea {
                id: cursorArea
                anchors.fill: parent
                acceptedButtons: Qt.NoButton
                hoverEnabled: true
                property bool idle: false
                cursorShape: mpvPlayer.fullscreen && idle && !mpvPlayer.welcome ? Qt.BlankCursor : Qt.ArrowCursor
                onPositionChanged: {
                    idle = false
                    cursorTimer.restart()
                }
                Timer {
                    id: cursorTimer
                    interval: 2000
                    running: mpvPlayer.fullscreen
                    onTriggered: cursorArea.idle = true
                }
                Connections {
                    target: mpvPlayer
                    function onFullscreenChanged() {
                        cursorArea.idle = false
                    }
                }
            }

            // Until the first file loads (REQ-UI-009). Above the mouse
            // areas, so its buttons and rows get hover and clicks; drops
            // still reach the DropArea, as nothing here accepts them.
            Loader {
                anchors.fill: parent
                // A window shorter than the screen cuts it off here, not
                // over the menu bar or the control bar.
                clip: true
                active: mpvPlayer.welcome
                sourceComponent: WelcomeScreen {
                    player: mpvPlayer
                    onOpenFileRequested: fileDialog.open()
                    onOpenUrlRequested: openUrlDialog.open()
                }
            }
        }

        // The theme's background, so nothing under the bar shows through it
        // in a small window. Hidden in full screen and on the welcome screen
        // (AC-UI-009.1); the first window height still counts it, so the
        // video area gives up its height when it appears. The 8 px round
        // the bar match the full-screen controls' space (AC-UI-002.10).
        Rectangle {
            id: controlBar
            Layout.fillWidth: true
            implicitHeight: controls.implicitHeight + 16
            visible: !mpvPlayer.fullscreen && !mpvPlayer.welcome
            color: palette.window

            Controls {
                id: controls
                anchors.fill: parent
                anchors.margins: 8
                player: mpvPlayer
            }
        }
    }

    // Full screen follows the Player. Remember the windowed state (normal or
    // maximised) so leaving full screen restores it.
    property int windowedVisibility: Window.Windowed
    Connections {
        target: mpvPlayer
        function onFullscreenChanged() {
            if (mpvPlayer.fullscreen) {
                mainWindow.windowedVisibility = mainWindow.visibility
                mainWindow.showFullScreen()
            } else if (mainWindow.windowedVisibility === Window.Maximized) {
                mainWindow.showMaximized()
            } else {
                mainWindow.showNormal()
            }
        }
    }

    // Every shortcut is Qt's, on both platforms (REQ-UI-003): mpv's video
    // window never takes the keyboard. Qt matches them by key, so they work
    // with any keyboard layout (AC-UI-003.7). Window shortcuts, not
    // application ones: an open menu is its own window and keeps Space for
    // itself, and a dialog of Kinoteka's takes no shortcuts (AC-UI-003.3).
    // Toggles don't repeat while the key is held.
    Shortcut {
        sequence: "Space"
        enabled: mpvPlayer.hasFile
        autoRepeat: false
        onActivated: mpvPlayer.togglePause()
    }
    Shortcut {
        sequences: ["Alt+Return", "Alt+Enter"]
        autoRepeat: false
        onActivated: mpvPlayer.toggleFullscreen()
    }
    Shortcut {
        sequence: "F11"
        autoRepeat: false
        onActivated: mpvPlayer.toggleFullscreen()
    }
    // Ctrl+O and Ctrl+U are the File → Open file and Open URL actions' while
    // the menu bar shows; in full screen the menu bar is hidden, so these take
    // over. Never both at once: two shortcuts with the same keys in one window
    // block each other.
    Shortcut {
        sequence: "Ctrl+O"
        enabled: mpvPlayer.fullscreen
        onActivated: fileDialog.open()
    }
    Shortcut {
        sequence: "Ctrl+U"
        enabled: mpvPlayer.fullscreen
        onActivated: openUrlDialog.open()
    }
    Shortcut {
        sequence: "Esc"
        enabled: mpvPlayer.fullscreen
        onActivated: mpvPlayer.exitFullscreen()
    }
    // The picture adjustments (REQ-UI-003): by 1 per press, repeating while
    // held, panel open or closed alike; the values stop at -100 and 100.
    Shortcut {
        sequence: "1"
        enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
        autoRepeat: true
        onActivated: mpvPlayer.stepAdjustment("contrast", -1)
    }
    Shortcut {
        sequence: "2"
        enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
        autoRepeat: true
        onActivated: mpvPlayer.stepAdjustment("contrast", 1)
    }
    Shortcut {
        sequence: "3"
        enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
        autoRepeat: true
        onActivated: mpvPlayer.stepAdjustment("brightness", -1)
    }
    Shortcut {
        sequence: "4"
        enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
        autoRepeat: true
        onActivated: mpvPlayer.stepAdjustment("brightness", 1)
    }
    Shortcut {
        sequence: "5"
        enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
        autoRepeat: true
        onActivated: mpvPlayer.stepAdjustment("gamma", -1)
    }
    Shortcut {
        sequence: "6"
        enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
        autoRepeat: true
        onActivated: mpvPlayer.stepAdjustment("gamma", 1)
    }

    // The save debounce (AC-PLAY-010.4): one timer for the whole app — both
    // full-screen overlays hold their own Controls, so one here covers the
    // panel's sliders and the keys alike — restarted on every change of the
    // three values, and it writes state.json once the user stops.
    Timer {
        id: adjustmentsSaveTimer
        interval: 600
        onTriggered: mpvPlayer.saveAdjustments()
    }
    Connections {
        target: mpvPlayer
        function onAdjustBrightnessChanged() { adjustmentsSaveTimer.restart() }
        function onAdjustContrastChanged() { adjustmentsSaveTimer.restart() }
        function onAdjustGammaChanged() { adjustmentsSaveTimer.restart() }
    }

    // Full-screen controls: a separate top-level window on Windows, a child
    // window (subsurface) over the video on Wayland.
    Component {
        id: windowsOverlay
        FsOverlay {
            player: mpvPlayer
            ownerWindow: mainWindow
        }
    }
    Component {
        id: waylandOverlay
        FsOverlayWayland {
            player: mpvPlayer
            area: videoArea
        }
    }
    Loader {
        id: overlayLoader
        sourceComponent: Qt.platform.os === "windows" ? windowsOverlay : waylandOverlay
    }

    onScreenChanged: {
        console.info("kinoteka: window on screen", screen.name)
        videoArea.syncVideoRect()
    }

    // Testing aid: --quit-after=SECONDS closes the window like its X button.
    Timer {
        interval: mpvPlayer.quitAfter * 1000
        running: mpvPlayer.quitAfter > 0
        onTriggered: mainWindow.close()
    }

    // Stop mpv before Qt destroys the native window (and mpv's child window
    // with it).
    onClosing: {
        // The Wayland overlay is a child window of this one (QWindow::setParent
        // also makes it our QObject child), so unload it before this window is
        // destroyed, or both this window and the Loader would delete it.
        overlayLoader.active = false
        aboutWindow.close()
        mpvPlayer.shutdown()
    }

    Component.onCompleted: {
        console.info("kinoteka: window on screen", screen.name, "of", Qt.application.screens.map(s => s.name).join(","))
        const screens = Qt.application.screens
        if (mpvPlayer.initialScreen >= 0 && mpvPlayer.initialScreen < screens.length) {
            const s = screens[mpvPlayer.initialScreen]
            x = s.virtualX + (s.width - width) / 2
            y = s.virtualY + (s.height - height) / 2
        }
        mpvPlayer.attachVideo(videoArea)
        videoArea.syncVideoRect()
    }
}
