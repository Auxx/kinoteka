# Linux prototype: report

> Date: 2026-11-29 · Branch: `prototype/linux`
> Spec: [`../superpowers/specs/2026-11-29-linux-prototype-design.md`](../superpowers/specs/2026-11-29-linux-prototype-design.md)
> Detailed log: [`checkpoints.md`](checkpoints.md#linux-prototype)

## Verdict

**Yes.** On Fedora 45 with KDE Plasma 6.8 (Wayland, HDR on), the
split-surface architecture delivers correct HDR **and** the same
MPC-HC-style UI as the Windows prototype, usable with the mouse in windowed
and full-screen modes. The UI is an SDR Qt Quick window; the video is a
separate HDR-tagged subsurface that libmpv renders into.

| Criterion | Windowed | Full screen | Evidence |
| --- | --- | --- | --- |
| HDR plays with correct colours | **Pass** | **Pass** | Owner: "colours match mpv" (checkpoint 1); full screen checked at checkpoint 3. |
| SDR plays with correct colours | **Pass** | **Pass** | Owner, checkpoints 1 and 3 (own SDR file). |
| UI visible and usable with the mouse | **Pass** | **Pass** | Owner, checkpoints 2+3: "everything works". |
| No stutter or flicker while the controls show or hide | n/a | **Pass** | Owner, checkpoint 3. |

After the final-review fixes (display sync on, no 8-bit dithering), the
owner tested multiple videos again: "everything works exceptionally well".

Reference: the owner's own `mpv` 0.41 with `~/.config/mpv/mpv.conf`
(`vo=gpu-next`, `gpu-api=vulkan`, `target-colorspace-hint=yes`), side by
side on the same monitor.

## What was built

- **Main window** (Qt Quick, `org.kde.desktop` style): File → Open file…,
  the video area, the seek bar with time text, Play/Pause. Same QML as the
  Windows prototype.
- **Video:** a child `QWindow` of the main window, which on Wayland is a
  `wl_subsurface` placed over the video area.
  - libmpv renders into it through the **OpenGL render API** (`vo=libmpv`),
    with `hwdec=nvdec`.
  - Kinoteka drives the surface's **EGL itself**, on a render thread: an
    **FP16** float config, non-blocking swaps, frames paced by its own
    `wl_surface.frame` callbacks.
  - The surface ignores input, so Qt gets all mouse and keyboard input.
- **HDR tagging:** on every video reconfiguration Kinoteka reads mpv's
  `video-params`, tags the video surface through **color-management-v1**,
  and sets mpv's `target-prim`/`target-trc`/`target-peak` to match:
  - HDR10: PQ, BT.2020, mastering primaries and luminance, MaxCLL, MaxFALL;
    `target-peak=10000`, so mpv passes PQ through and KWin tone-maps.
  - HLG: HLG, BT.2020 (unit-tested mapping; not tried with an HLG file).
  - SDR: gamma 2.2 with the file's primaries (sRGB/BT.709, P3).
  - This copies what `target-colorspace-hint=yes` does in standalone mpv.
  - If KWin rejects a tag, the surface is left untagged and mpv outputs SDR
    to match, so the two never disagree.
- **Full screen:** double-click, F11, Esc. The controls are a second child
  window (subsurface) stacked above the video: a transparent 12 px strip that
  expands on hover and collapses on leave, no time-out. The cursor hides
  after 2 s without movement (QML).
- **Tooling:**
  - `scripts/run.sh [--release] [--fullscreen] [--quit-after=SECONDS] [FILE]`.
  - `scripts/kwin-rule.sh install|remove|status`: a KWin window rule
    (app ID `kinoteka`) that opens the app on DP-3 during development.
  - `KINOTEKA_DEBUG`, `KINOTEKA_MPV_LOG`, `KINOTEKA_VIDEO_BITS=8|10|16`.
- **Tests:** 32 unit tests (adds the colour mapping, buffer sizes at
  fractional scales, Linux paths, Linux mpv options, CLI flags) and the
  libmpv smoke test, now per platform.
- **Windows code** stays in the same crate behind `cfg(windows)`.

## Versions and options

| | |
| --- | --- |
| libmpv | `v0.41.0` (Fedora `mpv-libs`) |
| FFmpeg | `9.0.2` |
| Qt | 6.11.2 (Fedora) |
| `hwdec-current` | `nvdec` |
| Video surface | FP16 (16 bits per channel, float), `dither-depth=no` |
| Renderer | mpv's `gpu` renderer (gl_video), **not** `gpu-next` |

Option differences from the owner's `mpv.conf`:

- Not applicable through the render API: `vo=gpu-next`, `gpu-api=vulkan`,
  `gpu-context=waylandvk`, `target-colorspace-hint` (Kinoteka does the
  tagging itself).
- Not set (not colour-related): `alang`, `slang`, `save-position-on-quit`,
  `watch-later-options`, `geometry`, `auto-window-resize`.
- Set the same: `profile=high-quality`, `hwdec=nvdec`,
  `video-sync=display-resample`, `interpolation=yes`, `tscale=oversample`,
  `keep-open=yes`.
- Set in addition:
  - **`display-fps-override`**, from the monitor's refresh rate (160 Hz
    here), updated when the window changes monitor. mpv can't measure the
    refresh rate through the render API; without it, display sync and
    interpolation stay off.
  - **`dither-depth=no`** for the FP16 surface. Otherwise
    `profile=high-quality`'s `dither-depth=auto` quantises to 8 bits,
    because mpv doesn't learn the default framebuffer's depth.
- Measured over 20 s of 4K HDR at 160 Hz with display sync on: at most 1
  dropped frame, 3–5 mistimed frames, vsync jitter about 4.5%; mpv estimates
  the display at 159.99 Hz (our frame-callback pacing).

**Renderer.** libmpv's render API in 0.41 is built on the `gpu` renderer;
`gpu-next` only drives graphics contexts mpv creates itself. For PQ content
this made no visible difference, because mpv passes PQ through and KWin does
the tone mapping. It would matter for scaling, debanding, dithering, and
tone mapping in cases KWin leaves to the app.

## Problems found and how they were solved

1. **No 10-bit window format.**
   - *Cause:* NVIDIA's Wayland EGL offers only 8-bit and FP16 window configs,
     and Qt's EGL config chooser can't select float configs ("Cannot find
     EGLConfig").
   - *Fix:* the video surface drives its own EGL on the child window's
     `wl_surface`, which it gets through Qt's private `QWaylandWindow`
     interface. Qt still owns the window and the subsurface.
2. **Deadlock with vsync swaps.**
   - *Cause:* with swap interval 1, NVIDIA's `eglSwapBuffers` waits for the
     compositor's frame callback while holding a global lock. Qt's GUI thread
     needs that lock to create the main window's EGL surface, so the main
     window never commits and the callback never comes. Confirmed with
     thread stacks.
   - *Fix:* non-blocking swaps, with pacing from Kinoteka's own frame
     callbacks on a private event queue (100 ms timeout).
3. **mpv refused to start** ("Non-C locale detected").
   - *Cause:* `QApplication` (needed by the `org.kde.desktop` style) sets the
     locale from the environment.
   - *Fix:* `setlocale(LC_NUMERIC, "C")` after creating it.
4. **"No render context set".**
   - *Cause:* the first file loaded before the render context existed.
   - *Fix:* the render context is created at startup, with the GL context
     current without a surface.
   - *Side issue:* a context first made current without a surface keeps its
     draw buffer at `GL_NONE`, which gave a black video. Now set to
     `GL_BACK` once the window surface is bound.
5. **Overlay as a child window.**
   - *Cause:* Qt 6.11's QML `Window` has no `parent` property.
   - *Fix:* the overlay is reparented from C++ (`QWindow::setParent`).
   - *Side issue:* that also makes it a QObject child of the main window,
     and closing crashed with a double delete. The overlay is now unloaded
     in `onClosing`.
6. **Shutdown crash and hang.**
   - *Cause:* Qt's `surfaceDestroyed` signal reached the video surface
     after its own destructor had run.
   - *Fix:* the surface disconnects that signal and destroys its platform
     window itself.
   - *Rule:* with the render API, free the render context before
     `mpv_terminate_destroy` (D-2.4).
7. **Found in the final review, fixed after the checkpoints:**
   - mpv dithered its output to 8 bits ("Dither to 8") despite the FP16
     surface. Fixed with `dither-depth=no` and the real framebuffer format.
   - Display sync was off (`display-sync-active=no`), so
     `display-resample` and interpolation weren't active during the owner's
     checkpoints. Fixed with `display-fps-override`.
   - A rejected tag would have left the previous file's tag on the surface
     while mpv already rendered the new file. Fixed: the surface is untagged
     and mpv falls back to SDR.
8. **Qt logs went to the journal.** Qt logs to journald when stderr isn't a
   terminal; `run.sh` sets `QT_FORCE_STDERR_LOGGING=1`.

## What this means for the architecture

- **Split surface on Wayland: confirmed** (D-2.1, D-2.2). An HDR-tagged
  video subsurface under an SDR Qt UI gives colours that match standalone
  mpv, with no UI brightness hacks.
- **Overlays (D-1.2) across both platforms:** "anything over the video is
  its own surface" holds on both. The kind of surface differs:
  - Windows: owned top-level windows.
  - Wayland: child windows (subsurfaces) and `xdg_popup`s.
  - Shared QML (`Controls.qml`) works in both; only the overlay's window
    wrapper differs per platform.
- **Input (D-3.1):** on Linux the host handles all input and mpv only gets
  commands. That's simpler than the Windows prototype (key bindings in both
  mpv and Qt). The real app should do the same on Windows, by forwarding
  mouse input from the host window instead of re-enabling mpv's window.
- **`VideoSurface` split:** both implementations now exist, and they differ
  more than the brief expected:
  - Windows: a child HWND, mpv's own swapchain (`wid`), mpv tags the
    output itself.
  - Wayland: a child `QWindow`, the render API, Kinoteka's own EGL and
    render thread, Kinoteka tags the surface.

  A common interface needs roughly: create inside an item's window, set
  geometry, notify on video reconfiguration (Wayland: retag), shut down
  before mpv.
- **The video renderer is Kinoteka's responsibility on Linux:** frame
  pacing, bit depth and colour tagging. These are now our code, not mpv's.
- **AppImage / Flatpak:**
  - *Qt:* 6.11 is enough. The video surface uses Qt's **private** Wayland
    window interface, so a bundled Qt must match the headers it was built
    against.
  - *Style:* `org.kde.desktop` needs `QApplication` (Qt Widgets) and loads
    `libKirigamiPlatform` at runtime. It's a style, not Kirigami UI
    components (D-1.1), but it has to be bundled or come from the KDE
    runtime.
  - *libmpv:* the render API forces mpv's `gpu` renderer in 0.41. When
    bundling our own libmpv, check whether a newer one offers `gpu-next`
    through the render API.
  - *Desktop file:* ship `kinoteka.desktop`. Without it, Qt warns "App info
    not found for 'kinoteka'" when registering with the portal.
- **NVIDIA specifics** (no 10-bit EGL window configs, the swap deadlock)
  shaped the video surface. It hasn't been tried on AMD or Intel GPUs, whose
  EGL may offer 10-bit configs and behave differently on swaps.

## Deviations from the spec

| Spec | What happened | Why |
| --- | --- | --- |
| §5: child `QWindow` with Qt's OpenGL, 10-bit or FP16 | Child `QWindow`, but Kinoteka's own EGL; FP16 | Qt can't pick FP16 configs; NVIDIA has no 10-bit ones |
| §10: render on the GUI thread first | Dedicated render thread from the start | Own EGL with paced swaps would stall the UI |
| §5: overlay as a child window via QML | Reparented from C++ | QML `Window.parent` isn't available in Qt 6.11 |
| §7: `run.sh` with `--file` and `--screen` | `--file`, `--fullscreen`, `--quit-after`; no `--screen` | The KWin rule chooses the monitor; the other two are testing aids |
| §8: checkpoints 2 and 3 separate | One stop | No input automation for the builder; the menu was already checked at checkpoint 1 |

## Windows build

The Windows code is behind `cfg(windows)` and was reviewed, but it can't be
built on this machine. **Pending:** the owner builds and runs it once on
Windows (`./scripts/run.ps1`).
