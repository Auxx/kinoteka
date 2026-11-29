# Windows prototype: checkpoint log

Findings at each owner checkpoint of the
[Windows prototype plan](../superpowers/plans/2026-11-29-windows-prototype.md).
Input for the final [report](windows-prototype-report.md).

## Checkpoint 1: video in the window (2026-11-29)

**Builder's own check.** Played mpv's `av://lavfi:testsrc2` on the secondary
monitor at 150% display scaling. The video is placed exactly under the menu
bar, follows window resizes with correct letterboxing, and the app shuts down
cleanly.

**libmpv versions.** Kinoteka uses `v0.42.0-38-gbcde6b93c` (shinchiro
`20261111`, FFmpeg `N-128766-gcd4e96eb3`). mpv.net bundles
`v0.37.0-152-gbd5d8e41`.

**Owner's findings.**

- Colours match mpv.net.
- **Issue: the File menu opened underneath the video** and could not be seen
  or clicked. The cause is the "airspace" problem. A Qt Quick `Menu` is drawn
  inside the main window's own scene by default, and mpv's native child window
  sits above that scene. Anything Qt draws over the video area is therefore
  hidden.
  - **Fix:** `popupType: Popup.Window` on the menu (Qt 6.8+), so it gets its
    own native top-level window. Checked with a screenshot: the menu now opens
    over the video.
  - **Consequence for the architecture:** every Qt popup that can overlap the
    video (menus, tooltips, context menus, dialogs drawn in the scene) must use
    `Popup.Window` or `Popup.Native`, or be a separate window. The same rule
    is why the full-screen controls are a separate window.

## Checkpoint 2: windowed controls (2026-11-29)

**Builder's own check.** Used UI Automation on the owner's HDR episode
(50:57) and on a generated clip. Play/Pause works, Play at the end of a file
restarts it, and an unplayable file returns the UI to idle. Mouse seeking
couldn't be automated without taking over the owner's cursor.

**Found while building.** The FluentWinUI3 style wasn't applied: setting
`QT_QUICK_CONTROLS_STYLE` from Rust doesn't reach Qt, because Qt reads the C
runtime's copy of the environment. Qt fell back to the classic Windows style,
which gave a white-on-white Pause button in dark mode. It's now set with
`QQuickStyle::setStyle`.

**Owner's findings.**

- Seek bar, Play/Pause and the menu all work.
- **Issue: the menu's open animation.** With `Popup.Window`, the menu's window
  appears at full size for one frame, then hides and plays the style's slow
  open animation. **Fix:** no enter/exit transitions; the menu opens
  instantly, which the owner accepted as an option.
  - **Consequence:** popups in their own window (`Popup.Window`) don't
    animate cleanly in Qt 6.12. Keep them unanimated, or test the animation
    carefully.

## Checkpoint 3: full screen with the Qt hot-strip overlay (2026-11-29)

**Builder's own check.** Used the owner's HDR episode on the secondary
monitor.

- F11 fills the 3840×2160 screen.
- The strip is 12 logical px (18 physical) along the bottom edge, as a
  layered, non-activating tool window owned by the main window.
- Moving the real cursor to the bottom edge expands the strip to the full
  controls; leaving collapses it.
- Esc restores the windowed state and hides the overlay.
- An alpha of `#01` (1/255) is enough for Windows to deliver mouse events to
  the strip.

**Owner's findings.**

- Full screen works, with no stutter or other playback issues while the
  overlay opens and closes.
- **Change:** no 2-second auto-hide. The overlay closes only when the mouse
  leaves it (owner's decision; this replaces the time-out in spec §4).
- **Issue: double-clicking the video didn't toggle full screen** (F11/Esc
  did).
  - **Root cause:** when embedded, libmpv disables its own window
    (`w32_common.c`: `if (w32->parent) EnableWindow(w32->window, 0);`), so
    Windows sends all mouse input to the host window. That's our
    `KinotekaVideoHost`, which ignored it. mpv's `MBTN_LEFT_DBL` binding was
    installed but never fired. Confirmed by double-clicking with mpv's window
    disabled (no event), then re-enabled (event arrives).
  - **Fix:** `VideoHost::enable_children()` re-enables mpv's window on every
    `MPV_EVENT_VIDEO_RECONFIG`. mpv then handles the mouse itself
    (double-click, cursor auto-hide, and the OSC in the fallback variant).
    Checked with a real double-click into and out of full screen.
  - **Consequence for the architecture:** with `wid` on Windows, either the
    host handles mouse input and forwards it to mpv (the libmpv default; this
    is what mpv.net does), or the host re-enables mpv's window. The prototype
    does the latter. Clicking the video then gives mpv's window the keyboard
    focus, so key bindings must exist both in mpv (`keybind`) and in Qt
    (`Shortcut`).
