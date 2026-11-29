# Windows prototype: HDR playback with MPC-HC-style controls

> Status: **Draft, awaiting approval**
> Date: 2026-11-29

Background: [`docs/HDR_PLAYER_PROJECT.md`](../../HDR_PLAYER_PROJECT.md) (the
project brief). This document overrides the brief where they differ.

Items marked _(My call.)_ were proposed by Claude during the design
conversation and not explicitly confirmed by the owner; they can be revisited
cheaply. Everything else was decided by the owner.

## 1. Intent

Kinoteka is a libmpv-based desktop video player whose reason to exist is
**correct HDR output** (see the brief, section 1). Before building the real app,
this prototype answers one question on Windows:

> Can the proposed architecture (Rust + Qt Quick UI + libmpv, with the video in
> its own native surface) deliver correct HDR **and** an MPC-HC-style UI that is
> visible and usable with the mouse in both windowed and full-screen modes?

The prototype is a feasibility experiment, not the start of the product's UI.
Its main output is a **verdict with evidence**, written up in a report (section
9). Code quality matters only to the extent that it makes the verdict
trustworthy.

## 2. Success criteria (the owner's)

1. Videos, **both HDR and SDR**, play with correct colours in **windowed and
   full-screen** modes.
2. The UI is **visible and usable with the mouse** in **windowed and
   full-screen** modes.

"Correct colours" means visually matching **mpv.net** on the same machine and
display, using the same mpv options (section 6). _(My call.)_

## 3. Goals, non-goals, anti-goals

**Goals**

- Prove or disprove the split-surface architecture on Windows 11 with HDR
  enabled.
- Exercise the riskiest UI part: controls that appear **over** a natively
  rendered HDR video in full screen.
- If the Qt overlay fails, try mpv's built-in on-screen controller (OSC) as a
  fallback, and report on both.
- Let the owner test the prototype themselves at fixed checkpoints during
  the build (section 8).

**Non-goals** (not in this prototype)

- Linux / Wayland (a later spike, Phase 0 in the brief).
- Any controls beyond the ones listed in section 4: no volume, stop,
  next/previous, playlist, tracks, subtitles menu, settings, resume, history,
  HDR indicator, or keyboard shortcuts beyond those listed.
- Packaging, an installer, or a deploy story beyond "it runs from the build
  directory".
- A general `VideoSurface` abstraction. The trait from the brief may be
  sketched, with only the Windows implementation. _(My call.)_

**Anti-goals** (would make it a failure even if it "works")

- HDR that only works because Qt draws the video (e.g. via the libmpv render
  API into a Qt-owned swapchain). The video must stay in mpv's own D3D11
  swapchain, because that is what the architecture claims.
- Using **Kirigami**. The owner rejected it because it forces the KDE visual
  style; the UI must use plain **Qt Quick / Qt Quick Controls** so it looks
  native on Windows (and later on KDE). This supersedes the brief's mention of
  Kirigami.
- Hiding a failure. If the overlay or the OSC fallback has problems, the
  report says so plainly, with what was tried.

## 4. What the user sees

### Windowed mode (MPC-HC layout)

From top to bottom, in a single top-level window:

1. **Menu bar** with one menu, **File**, containing one item, **Open file…**.
   It opens a native file dialog for choosing a video file, and the chosen file
   starts playing. A Qt Quick `MenuBar` is acceptable; it doesn't need to be the
   OS-native menu (owner approved).
2. **Video area** filling the space between the menu bar and the controls.
3. **Seek bar**, full window width. Clicking or dragging it changes the
   playback position. While dragging, it seeks live (fast/keyframe seeks), and
   on release it does an exact seek. _(My call.)_ It should also show the
   current time and duration as text. _(My call.)_
4. **Control row** below the seek bar, with a single **Play/Pause** toggle
   button.

In windowed mode, the controls never overlap the video.

The window opens at a fixed initial size (e.g. 1280×720 client area) and does
**not** resize itself when a file is opened (brief, section 6). _(My call on
the exact size.)_

Qt Quick Controls style: **Windows** or **FluentWinUI3**, whichever looks more
native on Windows 11 in practice. _(My call.)_ A native look is a nice-to-have
here, not a pass/fail criterion. _(My call.)_

### Full-screen mode

- Entered and left by **double-clicking the video** and by **F11**, and left by
  **Esc**. _(My call.)_
- Menu bar, seek bar and control row are hidden, and the video fills the whole
  monitor the window is on.
- When the mouse moves into the **bottom area** of the screen (about the height
  of the seek bar plus the control row), the seek bar and the Play/Pause row
  appear as an **overlay over the bottom of the video**, full screen width.
  They hide again when the mouse leaves that area, or after about 2 seconds
  without mouse movement while the pointer isn't over a control. _(My call on
  the timings.)_
- The mouse cursor hides after about 2 seconds of inactivity over the video and
  reappears on movement. _(My call.)_
- The overlay may have a semi-transparent dark background so the controls are
  readable over bright HDR content. _(My call.)_

## 5. Architecture (as decided)

- **Language / bridge:** Rust core, **cxx-qt** for the Rust ↔ Qt bridge,
  **Qt Quick (QML)** for the UI.
- **Video:** a **native child window (HWND)** positioned over the video area of
  the main window. libmpv is embedded into it with the **`wid`** option, so mpv
  creates and owns its **D3D11 swapchain** and handles HDR output itself
  (`vo=gpu-next`, `target-colorspace-hint=yes`). Qt never touches the video
  pixels.
- **Full-screen overlay (primary approach):** a **separate, frameless,
  transparent top-level Qt Quick window**, owned by the main window, that sits
  above the video and holds the seek bar and Play/Pause. It shares playback
  state with the main window's controls (same Rust/QML backend object).
  **Hot-strip mechanism (owner's idea):** in full screen, the overlay window is
  always present as a **thin, (nearly) invisible strip about 8–16 px high**
  along the bottom edge of the screen. Because the strip is a Qt window, it
  receives mouse events directly from Windows, without going through mpv. When
  the mouse enters the strip, the window **expands** to the full height of the
  controls and shows them. When it hides, it shrinks back to the strip. This is
  how the Qt variant detects "mouse at the bottom edge", and it means mpv's
  child window does not need to forward mouse movement for that.
  Watch out: on Windows, pixels that are fully transparent in a per-pixel-alpha
  (layered) window let clicks and hovers pass through to the window below. The
  strip may need a tiny non-zero alpha (or an explicit hit-test) to receive
  mouse events. The report notes what was needed.
- **Full-screen overlay (fallback):** **mpv's built-in OSC** (`osc.lua`),
  rendered by mpv inside its own swapchain. It is used **only in full screen**.
  Windowed mode keeps the Qt controls in both variants. _(My call.)_
  Use the **stock `osc.lua`** with the `bottombar` layout and only light
  `script-opts` tuning (e.g. a deadzone so it reacts near the bottom, shorter
  hide timeout); do **not** fork it. Its extra buttons (volume, tracks,
  playlist, title) and different behaviour are acceptable for the fallback, and
  the report states how it differs from section 4. _(My call.)_
- **Choosing the variant:** a command-line switch selects the full-screen
  controls, e.g. `kinoteka.exe --fs-controls=qt` (the default) or
  `--fs-controls=osc`, so the owner can compare both builds' behaviour from one
  binary. _(My call.)_

### Known risks the builder must deal with

- **Mouse input over the video.** mpv's child window receives mouse messages.
  In the Qt variant, the hot strip (above) handles "mouse at the bottom edge".
  Double-clicks on the video (to toggle full screen) and cursor auto-hide must
  still work even though the cursor is over mpv's HWND. Options include mpv's own input
  (`input-cursor`, `mouse-pos` property, key bindings for `MBTN_LEFT_DBL`),
  making the child window transparent to input, or polling the cursor position
  in Rust. This is left to the builder, but the chosen method must also work
  for the OSC variant (where mpv **must** receive the mouse input).
- **Overlay staying on top.** The overlay must stay above mpv's swapchain in
  full screen without making the video stutter or flicker. Full screen goes on
  whichever monitor the main window is on, and the overlay must follow it
  there.
- **Presentation mode.** A window over a full-screen D3D11 swapchain can push
  Windows out of independent-flip into composed presentation. This is
  acceptable **if** HDR output and smoothness are unaffected; the report should
  note what mode was observed if it can be determined (e.g. PresentMon), but
  that measurement is optional.
- **Lua in libmpv.** The OSC fallback needs a libmpv build with Lua. The build
  in `third_party/mpv` reports `mpv v0.42.0-38-gbcde6b93c` and contains the
  built-in `osc.lua`, so this is expected to work; confirm at checkpoint 4.
- **Import library.** `third_party/mpv/windows-x86_64/lib/libmpv.dll.a` is a
  MinGW-style import library. If the MSVC linker rejects it, generate an
  `mpv.lib` from `libmpv-2.dll` (`dumpbin /exports` → `.def` → `lib /def:`) as
  part of the build.

## 6. mpv configuration

To make the comparison with mpv.net fair, the prototype passes libmpv the same
options as the owner's mpv.net config (`%APPDATA%\mpv.net\mpv.conf`):

```
vo=gpu-next
profile=high-quality
target-colorspace-hint=yes
video-sync=display-resample
hwdec=auto
keep-open=yes
```

`keep-open=yes` comes from the brief and is needed so the player doesn't close
or lose its state at the end of the file. _(My call.)_ The prototype does
**not** read mpv's or mpv.net's config files; it sets these options in code.
_(My call.)_ It does load the OSC script in the `osc` variant.

mpv.net bundles its own `libmpv-2.dll` (`C:\soft\mpv.net\libmpv-2.dll`), which
may be a different version from `third_party/mpv`. The report must record both
versions (e.g. `mpv-version` / `ffmpeg-version` properties) so that any colour
differences can be attributed correctly.

If colours differ from mpv.net, the builder may add a way to point the
prototype at another `libmpv-2.dll` (e.g. an environment variable or
command-line switch) and try mpv.net's DLL to compare like with like. The
default build stays on `third_party/mpv`. A colour mismatch is reported at the
checkpoint, and the owner decides there whether to continue to the UI work.
_(My call.)_

## 7. Environment and constraints

Verified on the owner's machine (2026-11-29):

| Item                    | Location / version                                                     |
| ----------------------- | ---------------------------------------------------------------------- |
| Rust                    | 1.100.1, `x86_64-pc-windows-msvc` (pinned in `rust-toolchain.toml`)    |
| C++ toolchain           | VS 2022 Build Tools, MSVC 14.44, Windows SDK 10.0.26100 / 10.0.28000   |
| Qt                      | 6.12.1, **`C:\Qt\6.12.1\msvc2022_64`** (do not use `mingw_64`)         |
| CMake / Ninja           | `C:\Qt\Tools\CMake_64`, `C:\Qt\Tools\Ninja`                            |
| libmpv                  | `third_party/mpv/windows-x86_64/` (`bin/libmpv-2.dll`, `include/mpv/`, `lib/libmpv.dll.a`) |
| Reference player        | mpv.net, `C:\soft\mpv.net\mpvnet.exe`                                  |
| OS / GPU                | Windows 11, NVIDIA RTX 5080                                            |
| Displays                | **Two HDR monitors**, same model and same settings                     |
| libmpv source           | [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake/releases), release **`20261111`** (`mpv v0.42.0-38-gbcde6b93c`) |

**Display setups in scope:** Windows HDR **on**, on either monitor, and moving
the window (windowed and full screen) between the two. Both monitors are HDR
with identical settings, so mixed HDR/SDR monitor setups are out of scope.
Windows HDR **off** is an optional extra check, not part of the verdict.
_(My call.)_

**Launching during development:** whenever the builder runs the prototype
itself, it opens on the **secondary monitor** so it doesn't cover the owner's
IDE and terminal (owner's request). A command-line switch such as
`--screen=<n>` (or "open on the non-primary monitor" by default in debug
builds) is fine. _(My call on the mechanism.)_

Constraints:

- `third_party/mpv/` is **git-ignored**. The build must find it at that path
  and must not commit it. The README or build notes must say where it comes
  from (the shinchiro release above, which asset, and where to unpack it).
- The code lives in this repository's existing Cargo crate (`kinoteka`),
  replacing the placeholder `src/main.rs`.
- Scripts and docs: keep any shell snippets POSIX `sh` or PowerShell; no
  Bash-only syntax in docs (the brief's dev-environment note).
- The binary must run from the build output with the needed DLLs (Qt, libmpv)
  found, e.g. by copying them or running `windeployqt` as a build step. A
  one-command way to build and run must be documented.

## 8. Owner checkpoints

The owner wants to test the prototype **themselves as it is built**. The build
stops at each checkpoint, tells the owner exactly how to build and run it and
what to check, and waits for their go-ahead before continuing. Their feedback
may change the next steps.

1. **Video in the window.** The main window with the File → Open file… menu,
   and the chosen file playing in the embedded mpv child window. Check:
   an HDR file and an SDR file look the same as in mpv.net (windowed),
   and resizing the window keeps the video correctly placed.
2. **Windowed controls.** Seek bar (click, drag, time display) and Play/Pause
   working in windowed mode.
3. **Full screen with the Qt overlay.** Double-click / F11 / Esc, the UI hides,
   the overlay appears at the bottom edge and works with the mouse. Check:
   colours in full screen against mpv.net full screen, no stutter or flicker
   when the overlay shows or hides, the overlay never hides behind the video,
   the hot strip reacts reliably at the bottom edge, and all of this works on
   both monitors.
4. **Full screen with the mpv OSC fallback** (`--fs-controls=osc`). Same checks
   as checkpoint 3.

Checkpoint 4 is built regardless of how checkpoint 3 turns out (owner's
decision), so the report can compare the two.

## 9. Deliverable: the report

At the end, write `docs/prototype/windows-prototype-report.md` _(My call on the
path.)_ with:

- The verdict on the question in section 1, per success criterion and per
  mode (windowed / full screen) and per overlay variant (Qt / OSC).
- What was observed at each checkpoint, including the owner's own findings.
- Problems hit, workarounds used, and anything that would change the
  architecture in the brief.
- The libmpv versions compared (prototype vs mpv.net).
- Implications for the Linux spike and for the real app's UI.

Also, as part of this work _(My call.)_:

- Record the Kirigami → Qt Quick decision in `docs/architecture/decisions.md`
  (as D-1.1) and fix the brief's mentions of Kirigami.

## 10. Left to the builder

- cxx-qt version and project layout (Cargo-driven `cxx-qt-build` vs CMake).
- libmpv bindings: the `libmpv2` crate or a small hand-written FFI over
  `client.h` (only a handful of calls are needed). Whatever is chosen must
  deliver mpv events (time position, duration, pause state) to the Qt thread
  safely.
- How the child HWND is created and kept positioned over the QML video area
  (e.g. a `QWindow::fromWinId` / foreign window, or a raw Win32 child window
  synced to a QML item's geometry).
- The exact mouse-detection method (section 5, known risks).
- Test HDR/SDR sample files: the owner supplies their own, chosen through
  File → Open file….
- Automated tests: minimal or none; this is a throwaway prototype.
