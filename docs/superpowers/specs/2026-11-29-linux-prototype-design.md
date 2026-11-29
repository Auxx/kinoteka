# Linux prototype: HDR playback with MPC-HC-style controls on Wayland

> Status: **Draft, awaiting approval** (builder check done)
> Date: 2026-11-29

Background: the [Windows prototype design](2026-11-29-windows-prototype-design.md)
and its [report](../../prototype/windows-prototype-report.md). The project brief
(`docs/HDR_PLAYER_PROJECT.md`) is **outdated** (owner); where it differs from
this document, this document wins. In particular the brief's "Phase 0: HDR
spike with no real UI" is replaced by this prototype.

Items marked _(My call.)_ were proposed by Claude during the design
conversation and not explicitly confirmed by the owner; they can be revisited
cheaply. Everything else was decided by the owner.

## 1. Intent

The Windows prototype proved that Rust + cxx-qt + Qt Quick + libmpv, with the
video in its own native surface, delivers correct HDR **and** a usable
MPC-HC-style UI on Windows 11. This prototype asks the same question on the
owner's Linux desktop:

> On Fedora 45 + KDE Plasma (Wayland) with HDR enabled, can the split-surface
> architecture (an SDR Qt Quick UI plus a separate, HDR-tagged video surface
> that libmpv renders into) deliver correct HDR **and** an MPC-HC-style UI that
> is visible and usable with the mouse in both windowed and full-screen modes?

It's a feasibility experiment, not the start of the product's UI. Its main
output is a **verdict with evidence**, in a report (section 9).

## 2. Success criteria (the owner's, same as on Windows)

1. Videos, **both HDR and SDR**, play with correct colours in **windowed and
   full-screen** modes.
2. The UI is **visible and usable with the mouse** in **windowed and
   full-screen** modes.
3. No stutter or flicker while the full-screen controls show or hide (the
   Windows report's fourth row; carried over). _(My call.)_

"Correct colours" means visually matching **the mpv installed on this
machine** (Fedora's `mpv` 0.41), run as the owner normally runs it, with
`~/.config/mpv/mpv.conf` (owner's decision):

```
vo=gpu-next
profile=high-quality
hwdec=nvdec
target-colorspace-hint=yes
gpu-api=vulkan
gpu-context=waylandvk
auto-window-resize=no
keep-open=yes
video-sync=display-resample
alang=eng,en
slang=eng,en
save-position-on-quit=yes
watch-later-options=start,aid,sid
interpolation=yes
tscale=oversample
geometry=1600x900
```

**The owner judges the match by eye at each checkpoint** (owner's decision,
as on Windows). The builder doesn't declare a colour pass itself.

Expected difference: through the render API, libmpv very likely uses mpv's
older `gpu` renderer rather than `gpu-next` (libplacebo), so tone mapping and
dithering may differ slightly even when the architecture works. If the owner
sees a difference, the builder runs a diagnostic comparison against
`mpv --vo=gpu --gpu-api=opengl` (otherwise the same options) to tell whether
the gap comes from the architecture or from the renderer, and reports it. The
owner then decides; a renderer-only gap would point to a bundled libmpv
(AppImage / Flatpak) rather than a different architecture. _(My call on the
diagnostic.)_ The builder confirms which renderer libmpv actually uses at
checkpoint 1.

Sample files:

- HDR: `/mnt/y/downloads/shows/Clarksons.Farm.S05.2160p.WEB/Clarksons.Farm.2026.S05E07.Sickening.2160p.AMZN.WEB-DL.DD.5.1.HDR.H.265.mkv`
  (the same file used on Windows; HDR10, HEVC, 2160p).
- SDR: the owner supplies one through File → Open file…, or the builder uses
  mpv's `av://lavfi:testsrc2` for its own checks. _(My call.)_

## 3. Goals, non-goals, anti-goals

**Goals**

- Prove or disprove the split-surface architecture on KDE Wayland with HDR.
- The **same UI as the Windows prototype ended up with** (section 4), so the
  two reports compare like with like.
- Find out what the Windows rule "anything over the video is its own native
  window" (D-1.2) becomes on Wayland.
- Keep the Windows build working: the Linux code is added next to the
  Windows code in the same crate, not instead of it. _(My call.)_
- Owner checkpoints during the build (section 8).

**Non-goals**

- Packaging. The owner will ship **AppImage and Flatpak** later, which lets
  Kinoteka bundle its own libmpv. This prototype uses **Fedora's system
  libmpv (0.41)** first (owner's decision).
- Building or pinning our own libmpv. Allowed only if a checkpoint shows
  Fedora's 0.41 is the cause of a failure, and only after the owner agrees.
- X11 / XWayland. The prototype must run as a native Wayland client.
  _(My call; X11 doesn't reliably carry HDR to the compositor.)_
- Other compositors (GNOME, Sway). KWin only.
- Any controls beyond section 4, mpv's OSC fallback (dropped on Windows as
  redundant), a general `VideoSurface` abstraction.

**Anti-goals** (failure even if it "works")

- HDR that only works because the **whole window** is HDR and the Qt UI is
  brightness-corrected (the rejected "single HDR window" approach). The UI
  surface stays SDR; only the video surface is tagged HDR.
- Running under XWayland, or switching mpv to its own separate top-level
  window, to get HDR.
- Using **Kirigami** components in the UI (D-1.1).
- Hiding a failure: if a part doesn't work, the report says so plainly, with
  what was tried.

## 4. What the user sees

Same as the Windows prototype **as built** (see its report, "What was built"),
not as its spec first proposed:

### Windowed mode (MPC-HC layout)

Top to bottom in one top-level window:

1. **Menu bar**: **File → Open file…**, which opens the file dialog (native
   KDE dialog through the portal / platform theme if available). The chosen
   file starts playing.
2. **Video area** filling the space between the menu bar and the controls.
3. **Seek bar**, full width: live keyframe seeks while dragging, exact seek on
   release. Time text `m:ss` / `h:mm:ss`.
4. **Control row**: one **Play/Pause** toggle.

Fixed initial size (1280×720 logical), no resize when a file opens.

Qt Quick Controls style: **`org.kde.desktop`** (KDE's Qt Quick Controls style,
installed as `kf6-qqc2-desktop-style`), falling back to **Fusion** if it
causes problems. It's a style, not Kirigami UI components, so it doesn't
break D-1.1, but it does load `libKirigamiPlatform` at runtime; the report
notes that for packaging. A native look is nice-to-have, not pass/fail.
_(My call.)_

### Full-screen mode

- Toggled by **double-clicking the video** and **F11**; **Esc** leaves.
- Menu bar and controls hide; the video fills the output the window is on.
  The cursor hides after 2 s without movement over the video.
- **Hot strip** (as on Windows): a 12 px (logical) strip along the bottom edge
  receives the mouse. When the mouse enters, it expands to the seek bar and
  Play/Pause over the bottom of the video; when the mouse leaves, it
  collapses. **No time-out** (owner's decision on Windows, carried over).
- The expanded controls may have a semi-transparent dark background.

## 5. Architecture (as decided)

The owner picked the **split surface** approach. The alternatives were a
single HDR Qt window with mpv drawn inside the scene (overlays trivial, but
the UI must be brightness-corrected, GL HDR in Qt is unproven, and Linux and
Windows would diverge) and XWayland with `wid` embedding exactly as on Windows
(dropped: HDR doesn't reliably reach X11 clients).

Facts that shape it (checked on the owner's machine, 2026-11-29):

- libmpv's `wid` embedding is **X11-only**; libmpv can't embed its own window
  into another client's surface on Wayland.
- The libmpv render API in 0.41 offers only **OpenGL** and **software**
  (`render.h`). So on Linux, **mpv draws through OpenGL into a surface
  Kinoteka owns**, and Kinoteka (not mpv) is responsible for telling KWin
  that surface is HDR.
- Qt 6.11.2's Wayland plugin contains a `wp_color_manager_v1`
  (color-management-v1) client, and `QSurfaceFormat` has
  `setColorSpace(QColorSpace)`. Whether that's enough to tag a child window as
  BT.2020/PQ is unverified (first risk below).
- On Wayland, a child `QWindow` of a top-level window becomes a
  **`wl_subsurface`**, positioned relative to its parent.

The design:

- **Main window:** Qt Quick, SDR, as on Windows.
- **Video surface:** a child `QWindow` (OpenGL surface type, 10-bit or FP16
  format) placed over the QML video area, i.e. a `wl_subsurface` of the main
  window. libmpv renders into it with the **render API**
  (`MPV_RENDER_API_TYPE_OPENGL`), on its own render thread or driven by
  `mpv_render_context_set_update_callback`. The surface is tagged with a
  **BT.2020 / PQ** image description through color-management-v1, and mpv is
  told to output that: `target-trc=pq`, `target-prim=bt.2020`, and
  `target-peak` from the output's reported luminance (or KWin's preferred
  image description via the surface feedback object).
- **Colour pipeline: copy `target-colorspace-hint`.** Standalone mpv tags its
  surface with each file's own colour space and HDR metadata (primaries,
  transfer, mastering luminance, MaxCLL/MaxFALL) and lets KWin tone-map. The
  prototype does the same, so it compares like with like: when a file loads
  (and on `video-params` changes), it reads mpv's output colour parameters and
  sets a matching color-management-v1 image description on the video surface,
  and mpv outputs that colour space without tone-mapping it itself. SDR files
  get an SDR (sRGB / BT.709) description, so KWin applies the owner's SDR
  brightness as it does for standalone mpv. The fixed "always PQ, mpv
  tone-maps to `target-peak`" setup is the fallback if per-file tagging
  doesn't work. _(My call, after the builder check.)_
- **Input:** the video surface is ours, not mpv's, so Qt receives the mouse
  and keyboard on it. Kinoteka handles double-click, cursor auto-hide and
  shortcuts in Qt and forwards what mpv needs. This settles the Windows
  report's open "input strategy" question for Linux: **the host handles
  input**. _(My call.)_
- **Overlays (what D-1.2 becomes on Wayland):**
  - **Menus and other popups:** `Popup.Window`, unanimated, as on Windows.
    On Wayland these become `xdg_popup` surfaces, which the compositor shows
    above the whole window, video included.
  - **Full-screen controls:** a Wayland client **can't position its own
    top-level window** on screen, so the Windows "separate owned top-level
    window" doesn't work here. Instead the hot strip is a **second child
    `QWindow` (Qt Quick) stacked above the video subsurface**, positioned at
    the bottom edge of the main window. It's an SDR surface with per-pixel
    alpha. When expanded, it covers the controls' area; when collapsed, the
    12 px strip.
  - Alternative the builder may try if the above misbehaves: put the video
    subsurface **below** the main surface (`wl_subsurface.place_below`) and
    leave a transparent hole in the Qt scene, so Qt content drawn in the
    main scene is naturally above the video. It needs raw access to the
    `wl_subsurface`. Report whichever was used and why.
- **Shutdown:** the Windows rule carries over in spirit: free mpv's render
  context (with the GL context current) before the video `QWindow` and its
  GL context are destroyed, from `onClosing`.

### Known risks the builder must deal with

In the order the build should hit them (riskiest first):

1. **Tagging the child surface as HDR.** If Qt's `QSurfaceFormat` colour
   space doesn't produce a PQ / BT.2020 image description on a **child**
   window, use the native `wl_surface` (via `QNativeInterface` / the
   `qt6-qtbase-private-devel` platform headers) and call
   color-management-v1 directly (C++ with `wayland-scanner`, or Rust with
   `wayland-client` + `wayland-protocols`). Verify with `WAYLAND_DEBUG=1`
   and KWin's debug console. If neither works, stop and report at
   checkpoint 1; don't fall back to the single-window approach without the
   owner.
2. **10-bit / FP16 GL surface on NVIDIA Wayland** (EGL, driver 620.70).
   PQ needs at least 10 bits per channel; 8-bit causes banding.
3. **Fractional scaling.** Both monitors use 1.5× (DP-3: 1.49167). The video
   surface must be rendered at physical pixels, exactly covering the QML
   video area, with no blurry compositor scaling.
4. **Frame pacing.** `video-sync=display-resample` with the render API needs
   correct swap timing (`mpv_render_context_report_swap`); desync vs sync
   subsurface mode. Smoothness is judged by eye against standalone mpv.
5. **Hardware decoding with GL output.** Use **`hwdec=nvdec`**: on this
   machine mpv crashes without it (owner). Check that nvdec's GL interop
   works with the OpenGL render API on NVIDIA Wayland; if it doesn't,
   `nvdec-copy` is acceptable for the prototype. Don't use `auto`. The
   report says which was used.
6. **Renderer difference** (`gpu` vs `gpu-next`), see section 2.
7. **Fedora's libmpv 0.41.** Expected to be fine, because on this path mpv
   doesn't do Wayland colour management itself. If it's the cause of a
   failure, report it at the checkpoint (section 3, non-goals).

## 6. mpv configuration

Options set in code (the prototype doesn't read mpv config files), mirroring
the Windows set plus what the render API path needs:

```
vo=libmpv
profile=high-quality
hwdec=nvdec           # required on this machine; nvdec-copy only if interop fails
video-sync=display-resample
interpolation=yes
tscale=oversample
keep-open=yes
# Output colour space: follows the file (section 5, colour pipeline), e.g.
# target-trc / target-prim / target-peak set from video-params.
```

`interpolation` and `tscale` are taken from the owner's `mpv.conf` to keep the
comparison fair; `gpu-api`, `gpu-context` and `target-colorspace-hint` don't
apply to the render API (Kinoteka does the tagging itself). _(My call.)_

The report records `mpv-version`, `ffmpeg-version`, the hwdec actually used,
and the option differences from the owner's standalone `mpv.conf`
(`interpolation`, `tscale`, `gpu-api`, `gpu-context`, … don't apply or aren't
set). _(My call.)_

## 7. Environment and constraints

Checked on the owner's machine (2026-11-29):

| Item              | Version / detail                                                       |
| ----------------- | ---------------------------------------------------------------------- |
| OS / desktop      | Fedora 45, KDE Plasma 6.8.3, KWin Wayland                              |
| GPU / driver      | NVIDIA RTX 5080, driver 620.70.10                                      |
| Rust              | rustup 1.29.3; toolchain 1.100.1 from `rust-toolchain.toml`            |
| C++               | GCC 16.2                                                               |
| Qt                | 6.11.2 (Fedora packages, incl. `-devel`, `-private-devel`, qtwayland)  |
| libmpv            | 0.41.0 (Fedora `mpv-libs`, `mpv-devel`)                                |
| Wayland           | wayland-protocols 1.50, `wayland-info` available                       |
| Displays          | DP-2 (primary) 2560×1440 @1.5×, DP-3 (secondary) @1.49167×; both HDR + WCG on |
| Reference player  | `mpv` 0.41 with `~/.config/mpv/mpv.conf` (section 2)                   |
| Shell             | Fish                                                                   |

Display setups in scope: HDR on, on either monitor, and moving the window
between them. HDR off is an optional extra check. _(My call.)_

Constraints:

- **Same crate, both platforms.** Windows-only code (`src/video_host.rs`, the
  `windows` crate, `dumpbin`/`lib.exe` steps in `build.rs`) becomes
  `cfg(windows)`; the Linux video surface is `cfg(target_os = "linux")`.
  Shared code (playback state, CLI, seek logic, QML) stays shared.
  _(My call.)_
- **Build:** plain `cargo build` / `cargo run` works on Linux with the
  system Qt (`qmake6`) and system libmpv found via `pkg-config`. A POSIX `sh`
  script (`scripts/run.sh`) builds and runs, with `--file` and `--screen`
  flags like `run.ps1`. No Bash-only syntax (owner uses Fish). _(My call.)_
- **Launching during development:** whenever the builder runs the app, it
  should open on the **secondary monitor (DP-3)**, as on Windows. Wayland
  doesn't let clients place windows, so the builder adds a **KWin window
  rule** that matches only Kinoteka's window and forces it onto DP-3 (owner
  approved). It's added through KWin's own config (`~/.config/kwinrulesrc`
  plus a KWin reconfigure), documented in the README with how to remove it.
  Full screen goes on the output the window is on.
- **Windows build:** it can't be built from this machine (its `build.rs`
  needs Windows Qt, the libmpv DLL and MSVC tools). The builder keeps all
  Windows-only code behind `cfg(windows)` and reviews it; as the last step,
  the owner boots Windows and runs `./scripts/run.ps1` once to confirm it
  still builds and runs. _(My call.)_
- Work happens on a branch `prototype/linux`. _(My call.)_
- Keep `KINOTEKA_DEBUG` and `KINOTEKA_MPV_LOG`.

## 8. Owner checkpoints

The build stops at each checkpoint, tells the owner how to build and run it
and what to check, and waits for their go-ahead. Their feedback may change
the next steps.

1. **HDR video in the window.** Main window with File → Open file…, the
   sample HDR file and an SDR file playing in the tagged video subsurface.
   Check: colours match standalone mpv (windowed), the UI isn't brightened or
   dimmed, resizing keeps the video placed and sharp, moving between monitors
   works.
2. **Windowed controls.** Seek bar (click, drag, time text), Play/Pause, the
   menu opening over the video.
   (At every checkpoint the owner compares colours against standalone mpv
   themselves; section 2.)
3. **Full screen with the hot-strip overlay.** Double-click / F11 / Esc, the
   UI hides, the strip expands and collapses, controls work, colours in full
   screen match standalone mpv in full screen, no stutter or flicker, on both
   monitors.

## 9. Deliverable: the report

`docs/prototype/linux-prototype-report.md`, in the same shape as the Windows
report _(My call.)_:

- Verdict per criterion and mode.
- What was built; findings per checkpoint (the detailed log goes in
  `docs/prototype/checkpoints.md` under a Linux heading).
- Problems found and how they were solved, with root causes.
- libmpv / FFmpeg versions, hwdec used, option differences from standalone mpv.
- **What this means for the architecture:** what D-1.2 becomes across both
  platforms, the input strategy, what the `VideoSurface` split looks like
  now that both implementations exist, and anything relevant to AppImage /
  Flatpak (Qt version, the KDE style's dependencies, bundling libmpv).

Also: update `docs/architecture/decisions.md` (D-1.2 for Wayland, and any new
decisions) and mark the brief as superseded where it's outdated. _(My call.)_

## 10. Left to the builder

- How the child `QWindow` is created and kept in sync with the QML video
  item's geometry (and with fractional scale).
- Whether the HDR tag goes through Qt's API or raw color-management-v1, and
  in C++ or Rust.
- Render-thread design for `mpv_render_context` (GL context ownership,
  update callback → Qt event).
- How to read mpv's output colour parameters and map them to a
  color-management-v1 image description (and the output's luminance, for
  the fallback).
- Automated tests: keep the existing ones passing on Linux; new tests minimal.
