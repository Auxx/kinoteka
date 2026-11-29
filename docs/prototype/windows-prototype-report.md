# Windows prototype: report

> Date: 2026-11-29 · Branch: `prototype/windows`
> Spec: [`../superpowers/specs/2026-11-29-windows-prototype-design.md`](../superpowers/specs/2026-11-29-windows-prototype-design.md)
> Detailed log: [`checkpoints.md`](checkpoints.md)

## Verdict

**Yes.** On Windows 11 the proposed architecture delivers both correct HDR and
an MPC-HC-style UI that is visible and usable with the mouse, in windowed and
full-screen modes. The architecture is Rust + cxx-qt + Qt Quick, with libmpv
embedded through `wid` so that mpv keeps its own D3D11 HDR swapchain.

The UI works only if it follows one rule: **anything Qt shows over the video
must be its own native window** (D-1.2). The rest of this report explains why.

| Criterion | Windowed | Full screen | Evidence |
| --- | --- | --- | --- |
| HDR plays with correct colours | **Pass** | **Pass** | Owner: colours match mpv.net (checkpoint 1); full screen "works, no issues with the playback" (checkpoint 3). |
| SDR plays with correct colours | **Pass** | **Pass** | Same owner checks; at checkpoint 1 the owner was asked to check an HDR file and an SDR file. |
| UI visible and usable with the mouse | **Pass** (after the menu fix) | **Pass** (after the double-click fix) | Owner checkpoints 1–3; builder's own checks with UI Automation and real mouse input. |
| No stutter or flicker while the controls show or hide | n/a | **Pass** | Owner, checkpoint 3. |

The **mpv OSC fallback** (spec §5, plan Task 6) was **not built**. The Qt
overlay worked, so the owner dropped the fallback as redundant. The
`--fs-controls` switch was removed with it.

## What was built

- **Main window** (Qt Quick, FluentWinUI3 style):
  - Menu bar with **File → Open file…**, which opens the native file dialog.
  - Video area.
  - Full-width **seek bar**: live keyframe seeks while dragging, exact seek on
    release.
  - **Play/Pause** button and the time text (`m:ss` or `h:mm:ss`).
- **Video:** a plain Win32 child window (`KinotekaVideoHost`) placed over the
  video area in physical pixels. libmpv renders into it through `wid` with
  `vo=gpu-next` and `target-colorspace-hint=yes`, plus the owner's other
  mpv.net options.
- **Full screen:**
  - Toggled by double-clicking the video or F11; Esc leaves.
  - Menu and controls hide; the cursor hides after 2 s over the video.
  - The controls are a **separate frameless Qt window**, owned by the main
    window. Collapsed, it's a 12 px strip along the bottom edge with alpha
    1/255. When the mouse enters, it expands to the seek bar and Play/Pause;
    when the mouse leaves, it collapses. There's no time-out (owner's
    decision).
- **Tooling:**
  - `scripts/run.ps1`: build, deploy Qt, run. Flags: `-Screen`, `-File`,
    `-MpvDll`.
  - `scripts/dev-env.ps1`: VS 2022 environment and `QMAKE`.
  - `KINOTEKA_DEBUG` and `KINOTEKA_MPV_LOG` for diagnostics.
- **Tests:** 23 unit tests and a libmpv smoke test:
  - CLI parsing, mpv options, playback state, time format, EOF restart, seek
    commands.
  - URL → path conversion with spaces, `#`, Cyrillic and UNC paths.
  - DPI rounding.
  - Re-enabling mpv's window.

## libmpv versions

| | libmpv | FFmpeg |
| --- | --- | --- |
| Kinoteka (shinchiro `20261111`) | `v0.42.0-38-gbcde6b93c` | `N-128766-gcd4e96eb3` |
| mpv.net (reference) | `v0.37.0-152-gbd5d8e41` | — |

The colours matched even across these versions. `run.ps1 -MpvDll` can swap in
mpv.net's DLL for a like-for-like comparison; it wasn't needed.

## Problems found and how they were solved

1. **Menus hidden under the video (airspace).**
   - *Cause:* a Qt Quick `Menu` is drawn inside the main window's scene by
     default, and mpv's native child window sits above it.
   - *Fix:* `popupType: Popup.Window`.
   - *Side issue:* the separate window shows at full size for one frame before
     the style's open animation starts.
   - *Fix:* no enter/exit transitions.
   - *Rule:* every popup over the video uses `Popup.Window` or
     `Popup.Native`, or is a separate window, and is not animated unless
     tested (D-1.2).
2. **Double-clicking the video did nothing.**
   - *Cause:* when it has a parent, libmpv disables its own window
     (`w32_common.c`: `if (w32->parent) EnableWindow(w32->window, 0);`), so
     Windows sends mouse input to the host window instead.
   - *Fix:* `VideoHost::enable_children()` re-enables mpv's window on every
     `MPV_EVENT_VIDEO_RECONFIG`. mpv then handles double-click and cursor
     auto-hide itself.
   - *Trade-off:* clicking the video gives mpv's window the keyboard focus, so
     key bindings exist both in mpv (`keybind`) and in Qt (`Shortcut`).
   - *Alternative:* keep mpv's window disabled and forward mouse events from
     the host to mpv (`mouse x y`, `keydown MBTN_LEFT`). That's what mpv.net
     does, and it keeps input in Qt's hands. The real app should decide
     between the two; see below.
3. **Wrong Qt Quick Controls style.**
   - *Symptom:* the classic Windows style was used, which gave white-on-white
     buttons in dark mode.
   - *Cause:* `QT_QUICK_CONTROLS_STYLE` set from Rust doesn't reach Qt,
     because Qt reads the C runtime's copy of the environment.
   - *Fix:* `QQuickStyle::setStyle` through a small C++ helper.
4. **Build environment.**
   - *Mixed toolchains:* the installed Qt was MinGW-only, and Rust + cxx-qt
     need the MSVC kit, so the owner added `msvc2022_64`.
   - *Wrong Visual Studio picked:* a partial VS 18 install (no x64 libraries)
     was picked over VS 2022, which gave `LNK1104 msvcrt.lib`.
     `scripts/dev-env.ps1` now loads VS 2022's `vcvars64`.
   - *Qt DLLs:* cxx-qt links the release Qt DLLs even in debug builds, so
     `windeployqt` must run with `--release`.
   - *Import library:* `mpv.lib` is generated from the DLL's exports, instead
     of using the MinGW `libmpv.dll.a`.
5. **Shutdown order** (found in the final code review).
   - *Cause:* closing the window makes Qt destroy the native window tree,
     including mpv's child window, before Rust stopped mpv in `Drop`. A
     diagnostic confirmed the video window no longer existed at that point.
   - *Fix:* `Player.shutdown()` is called from `onClosing`, so mpv stops while
     its window still exists.
   - *Rule:* with `wid`, always stop mpv before its parent window goes away.
6. **The hot strip receiving mouse events.** As expected, a fully transparent
   pixel in a layered window lets the mouse through. An alpha of `#01` was
   enough; no hit-test hook was needed.

## What this means for the architecture

- **Split surface on Windows: confirmed.** `wid` embedding plus a separate
  overlay window gives correct HDR with an SDR Qt UI on top, with no
  brightness hacks and no visible cost to playback.
- **Overlays are windows, not scene items.** Design every overlay that
  appears over the video (controls, menus, tooltips, future OSD or playlist
  panels) as a separate top-level window, owned by the main window. Qt Quick
  makes this cheap (`Window`, `Popup.Window`). The cost is no shared
  animations or transitions with the main scene.
- **Choose an input strategy before the real app.** The options are mpv
  handling its own mouse input (what the prototype does) or the host handling
  it and forwarding it to mpv. Forwarding keeps keyboard focus and shortcuts
  entirely in Qt, which matters once there are more shortcuts and context
  menus.
- **Linux spike (Phase 0).** The same "overlay = separate window" idea maps to
  a separate `wl_subsurface` or a separate toplevel above the video
  subsurface on Wayland. The airspace problem will be the same, so plan the
  overlay as its own surface from the start. Two of the Windows findings don't
  carry over: the input fix (mpv disabling its window) and the CRT
  environment fix are Windows-specific.
- **Qt Quick instead of Kirigami (D-1.1)** works well. FluentWinUI3 looks
  native on Windows 11 in dark mode.

## Deviations from the spec

| Spec | What happened | Why |
| --- | --- | --- |
| §4: controls hide after ~2 s without movement | No time-out; they hide when the mouse leaves | Owner's decision at checkpoint 3 |
| §5: mpv OSC fallback, `--fs-controls` | Not built; switch removed | Owner's decision: the Qt overlay works |
| §5: overlay `WindowStaysOnTopHint` (plan) | Not used; ownership keeps it above the main window | A topmost strip would float over other apps after Alt+Tab |
| §7: one-command build | `scripts/run.ps1`, plus `scripts/dev-env.ps1` for plain `cargo` | The machine has a partial VS 18 install that breaks linking |
