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
