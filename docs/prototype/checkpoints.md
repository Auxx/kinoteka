# Windows prototype: checkpoint log

Findings at each owner checkpoint of the
Windows prototype ([spec](../superpowers/specs/2026-11-29-windows-prototype-design.md)).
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

## Linux prototype

Findings at each owner checkpoint of the
Linux prototype ([spec](../superpowers/specs/2026-11-29-linux-prototype-design.md)).
Input for the Linux report.

### Checkpoint 1: HDR video in the window (2026-11-29)

**Builder's own check.** Played the owner's HDR episode and mpv's
`av://lavfi:testsrc2` on DP-3 (1.49167× scaling).

- The video is a `wl_subsurface` of the main window, placed exactly over the
  video area and letterboxed. Its buffer is 1909×1074 at 1.49167× (sharp,
  no compositor scaling).
- `hwdec-current = nvdec`. libmpv `v0.41.0` (Fedora), FFmpeg `9.0.2`.
- Surface format: **FP16** (16 bits per channel, float).
- Colour tags sent to KWin (color-management-v1), accepted (`ready2`):
  - HDR episode: PQ, BT.2020, mastering primaries P3-D65, mastering
    luminance 0.0001–1000 cd/m², MaxCLL 1000, MaxFALL 233. mpv outputs PQ
    with `target-peak=10000`, so it doesn't tone-map; KWin does.
  - SDR test source: gamma 2.2, sRGB primaries.
- **Renderer:** the render API uses mpv's older `gpu` renderer (gl_video),
  not `gpu-next` (libplacebo).
- Closing the window during playback: the process exits about 0.8 s later.

**Found while building.**

- **No 10-bit window configs** on NVIDIA's Wayland EGL, only 8-bit and FP16,
  and Qt's EGL config chooser can't select FP16. The video surface therefore
  drives its own EGL on the child window's `wl_surface` (Qt still owns the
  window and the subsurface).
- **Deadlock with vsync swaps.** With swap interval 1, NVIDIA's
  `eglSwapBuffers` waits for the compositor's frame callback while holding a
  global lock that Qt's own EGL setup on the GUI thread needs, and the main
  window can't commit its first frame. The video surface now swaps without
  blocking and paces itself with its own frame callbacks.
- **mpv needs `LC_NUMERIC=C`.** `QApplication` sets the locale from the
  environment and `mpv_create` then fails ("Non-C locale detected").
- **Render context before the first file.** Created at startup (the context
  made current without a surface, then `glDrawBuffer(GL_BACK)` once the
  window surface is bound), otherwise mpv's video output fails with
  "No render context set".

**Owner's findings.** Colours match standalone mpv; everything checked works
(HDR and SDR, UI brightness, resizing, moving between monitors, smoothness).
Asked why the embedded mpv uses the `gpu` renderer: libmpv's render API
(`vo=libmpv`) in 0.41 is built on the `gpu` renderer; `gpu-next` only drives
contexts mpv creates itself. For PQ it makes no difference here, because mpv
passes PQ through and KWin tone-maps. Whether a newer libmpv offers
`gpu-next` through the render API is a question for the bundled libmpv.

### Checkpoints 2 and 3: windowed controls, full screen with the hot strip (2026-11-29)

Merged into one stop: the builder has no way to drive the mouse on Wayland,
and the owner had already used the menu over the video at checkpoint 1.

**Builder's own check.** With `--fullscreen` on DP-3:

- `xdg_toplevel.set_fullscreen` on DP-3, video buffer 3840×2160.
- The overlay is a second `wl_subsurface`, created after the video one and
  therefore stacked above it. Forced open, its controls draw over the HDR
  video.
- The video `wl_surface` isn't recreated when entering full screen, so its
  HDR tag stays.
- Closing (windowed or full screen) exits about 1 s later, 4 of 4 runs.

**Found while building.**

- Qt 6.11's QML `Window` has no `parent` property, so the overlay is made a
  child window from C++ (`QWindow::setParent`).
- That also makes it a QObject child of the main window, so closing crashed
  (double delete by the main window and the `Loader`). The overlay is now
  unloaded in `onClosing`.
- Qt's `surfaceDestroyed` signal reached the video surface after its own
  destructor had run (crash or hang at shutdown). The surface now destroys
  its platform window itself.

**Owner's findings.** Everything works: seek bar, Play/Pause, double-click,
F11/Esc, the hot strip, cursor hiding, colours in full screen, on both
monitors.

### After the final review (2026-11-29)

- **HDR → SDR → HDR in one session** (Review Focus 3), builder check: a
  playlist of 3 s of the HDR episode, an SDR test source, then the episode
  again. The surface is retagged each time: PQ/BT.2020, then gamma 2.2/sRGB,
  then PQ/BT.2020 (`WAYLAND_DEBUG`).
- **Display sync was off** during checkpoints 1–3: mpv can't measure the
  refresh rate through the render API. Now set from the monitor
  (`display-fps-override`), so `display-resample` and interpolation work.
  **Owner rechecked** with multiple videos after the fixes: "everything
  works exceptionally well".
- **8-bit dithering** of mpv's output removed (`dither-depth=no` on the FP16
  surface).
