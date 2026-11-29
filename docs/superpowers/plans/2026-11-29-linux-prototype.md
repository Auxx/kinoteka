# Linux Prototype Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Run the Windows prototype's UI (menu, seek bar, Play/Pause, full
screen with a hot-strip overlay) natively on KDE Wayland. The video goes in
its own HDR-tagged surface that libmpv renders into. Owner checkpoints decide
whether HDR/SDR colours match standalone mpv.

**Architecture:** The Qt Quick main window stays SDR. A C++ child `QWindow`
(a `wl_subsurface`) sits over the video area. libmpv draws into it through the
OpenGL render API, and a small color-management-v1 client tags that surface
with each file's own colour space, copying what `target-colorspace-hint` does.
The surface ignores input, so Qt and QML handle all mouse and keyboard input.
The full-screen controls are a second child window stacked above the video.
Windows code stays in the same crate behind `cfg(windows)`.

**Tech Stack:** Rust 1.100.1, cxx / cxx-qt / cxx-qt-lib / cxx-qt-build 0.10,
Fedora Qt 6.11.2 (Quick, QuickControls2, Widgets, Gui private headers),
Fedora libmpv 0.41 (`client.h` + `render_gl.h`), wayland-client +
`wayland-scanner` with `staging/color-management/color-management-v1.xml`
(wayland-protocols 1.50), GCC 16.

**Spec:** `docs/superpowers/specs/2026-11-29-linux-prototype-design.md`
(read it first). Background: `docs/prototype/windows-prototype-report.md`.

## Global Constraints

- Native Wayland client only. Never run under XWayland and never set `QT_QPA_PLATFORM=xcb`. mpv never opens its own top-level window.
- Kinoteka's Qt UI surface stays SDR and untagged. Only the video surface gets an image description.
- No Kirigami components in the UI (D-1.1). The `org.kde.desktop` Qt Quick Controls style is allowed, with Fusion as the fallback.
- System Qt only (`qmake6`, 6.11.2) and system libmpv (0.41, found with `pkg-config mpv`). Don't build or pin another libmpv without the owner's consent.
- mpv options on Linux: `vo=libmpv`, `profile=high-quality`, `hwdec=nvdec` (never `auto`; `nvdec-copy` only if nvdec's GL interop fails, and say so), `video-sync=display-resample`, `interpolation=yes`, `tscale=oversample`, `keep-open=yes`, plus `target-prim`/`target-trc`/`target-peak` per file from `color::mpv_targets`. Don't read any mpv.conf.
- UI: only File → Open file…, the seek bar with time text, and Play/Pause. Double-click on the video or F11 toggles full screen, and Esc leaves it. The full-screen hot strip is 12 logical px, expands on enter, collapses on leave, and has no time-out. In full screen, the cursor hides after 2000 ms without movement over the video.
- Initial window size is 1280×720 logical plus the menu and controls. The window never resizes itself when a file opens.
- Whenever the agent runs the app, the KWin rule from Task 1 must be installed, so the app opens on DP-3. Don't leave the app running on DP-2.
- The owner judges colours by eye at checkpoints. The builder never declares a colour pass. The reference is `mpv <file>` with the owner's `~/.config/mpv/mpv.conf`.
- The Windows code must stay intact behind `cfg(windows)`. Don't delete or rewrite `video_host.rs`, `run.ps1`, `dev-env.ps1` or `fetch-libmpv.ps1`.
- Scripts are POSIX `sh` (the owner uses Fish). No Bash-only syntax in scripts or docs.
- Every commit message ends with:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`
- Work on branch `prototype/linux`.

## Review Focus

1. **Moving the window between DP-2 (1.5×) and DP-3 (1.49167×):** the video buffer must be re-sized to the new physical size and stay sharp and exactly aligned. The test goes in Task 3 (`buffer_size_fractional_scales`).
2. **Files with missing or partial colour metadata:** empty or `auto` primaries, `max-cll` 0, no mastering luminance. Expected: they're treated as SDR BT.709 / gamma 2.2, or HDR without the missing fields, never a protocol error or a crash. Tests go in Task 2 (`unknown_params_default_to_sdr`, `zero_cll_is_unset`).
3. **Switching files HDR → SDR → HDR:** the surface tag and mpv's targets must follow every file, not keep the previous one. The test goes in Task 2 (`sdr_resets_target_peak`), and the verification in Task 4 Step 6.
4. **Closing the window while playing, windowed or in full screen:** the app exits within 2 s. The render context must be freed before `mpv_terminate_destroy`, because otherwise it deadlocks. The verification goes in Task 3 Step 7.
5. **Entering and leaving full screen, or moving monitors, recreating the `wl_surface`:** the HDR tag must still be applied afterwards. The verification goes in Task 5 Step 5.

---

## File structure

| File | Responsibility |
|---|---|
| `Cargo.toml` | `windows` becomes a `[target.'cfg(windows)'.dependencies]`; add build-dep `pkg-config` |
| `build.rs` | Shared cxx-qt build; `cfg(windows)` mpv import-lib path (existing code, moved into `windows_mpv()`); Linux: `pkg-config mpv` + `wayland-client`, `wayland-scanner` codegen, Qt GuiPrivate include path, Widgets module |
| `src/color.rs` | Pure: mpv `video-params` → `SurfaceColor` → mpv target options (new) |
| `src/bridge/video.rs` | `cxx::bridge` (Linux): shared struct `VideoColorSpec`, the `KinotekaVideoSurface` C++ functions (new) |
| `src/bridge/player.rs` | `cfg` split of the video attachment; colour update on `VideoReconfig` |
| `src/bridge/app.rs` | Style default per platform; Linux app start through C++ |
| `src/mpv/config.rs` | `mpv_options()` per platform; `mpv_keybindings()` Windows-only |
| `src/mpv/handle.rs` | Add `Mpv::raw()` |
| `src/paths.rs` | Windows tests `cfg(windows)`; Linux tests added |
| `src/geometry.rs` | Add `buffer_size` |
| `src/video_host.rs`, `src/lib.rs` | `video_host` becomes `#[cfg(windows)]` |
| `cpp/app.h`, `cpp/app.cpp` | Linux: `QApplication`, desktop file name `kinoteka`, style, QML load, exec (new) |
| `cpp/video_surface.h`, `cpp/video_surface.cpp` | Linux: child `QWindow`, GL context, mpv render context, render loop (new) |
| `cpp/color_surface.h`, `cpp/color_surface.cpp` | Linux: color-management-v1 client for one `wl_surface` (new) |
| `qml/Main.qml` | Double-tap to toggle full screen, cursor auto-hide, per-platform overlay loader |
| `qml/FsOverlayWayland.qml` | Full-screen hot strip as a child `Window` (new) |
| `tests/mpv_smoke.rs` | Expected version per platform |
| `scripts/run.sh` | Build and run (new) |
| `scripts/kwin-rule.sh` | Install/remove the DP-3 window rule (new) |
| `README.md` | Linux prerequisites, build/run, KWin rule |
| `docs/prototype/checkpoints.md`, `docs/prototype/linux-prototype-report.md` | Findings, report |

## Interfaces shared across tasks

```rust
// src/color.rs
#[repr(u32)] pub enum Primaries { Srgb = 1, Bt2020 = 6, DciP3 = 8, DisplayP3 = 9 }  // = protocol values
#[repr(u32)] pub enum Transfer  { Gamma22 = 2, Pq = 11, Hlg = 13 }                   // = protocol values
pub struct VideoColor {
    pub primaries: String, pub gamma: String,                        // mpv video-params/primaries, /gamma
    pub min_luma: Option<f64>, pub max_luma: Option<f64>,            // mastering display, cd/m²
    pub max_cll: Option<f64>, pub max_fall: Option<f64>,
    pub mastering_primaries: Option<[(f64, f64); 4]>,                // r, g, b, white (x, y)
}
impl VideoColor { pub fn from_mpv(get: impl Fn(&str) -> Option<String>) -> VideoColor; }
pub struct SurfaceColor {
    pub primaries: Primaries, pub transfer: Transfer,
    pub mastering_luminance: Option<(f64, f64)>, pub mastering_primaries: Option<[(f64, f64); 4]>,
    pub max_cll: Option<u32>, pub max_fall: Option<u32>,
}
pub fn surface_color(v: &VideoColor) -> SurfaceColor;
pub fn mpv_targets(c: &SurfaceColor) -> Vec<(&'static str, String)>;   // target-prim, target-trc, target-peak

// src/geometry.rs
pub fn buffer_size(w: f64, h: f64, dpr: f64) -> (i32, i32);   // round(w*dpr), round(h*dpr), each ≥ 1

// src/mpv/handle.rs
impl Mpv { pub fn raw(&self) -> usize; }                       // mpv_handle* for the C++ render context
```

```cpp
// cpp/video_surface.h (Linux). VideoColorSpec is the cxx shared struct from src/bridge/video.rs:
//   { primaries: u32, transfer: u32, has_mastering_luminance: bool, mastering_min: f64, mastering_max: f64,
//     has_mastering_primaries: bool, mastering_xy: [f64; 8], max_cll: u32, max_fall: u32 }   // 0 = unset
class KinotekaVideoSurface;   // QWindow subclass
std::unique_ptr<KinotekaVideoSurface> kinoteka_video_create(QQuickItem* item, std::size_t mpv_handle);
void kinoteka_video_set_geometry(KinotekaVideoSurface& s, double x, double y, double w, double h); // logical px, in the main window
bool kinoteka_video_set_color(KinotekaVideoSurface& s, const VideoColorSpec& c);                  // false: not supported, logged

// cpp/app.h (Linux)
int kinoteka_exec(const QString& qml_url, const QString& style);
```

The QML-facing `Player` keeps its Windows interface unchanged: `attachVideo`,
`setVideoRect`, `openUrl`, `togglePause`, `seek`, `toggleFullscreen`,
`exitFullscreen`, `shutdown`, and the existing properties. On Linux,
`setVideoRect` ignores `dpr`, because Qt scales child windows itself.

---

### Task 1: Linux build, empty window on DP-3, tests green

**Files:**
- Modify: `Cargo.toml`, `build.rs`, `src/lib.rs`, `src/main.rs`, `src/bridge/app.rs`, `src/bridge/player.rs`, `src/mpv/config.rs`, `src/paths.rs`, `tests/mpv_smoke.rs`, `README.md`
- Create: `cpp/app.h`, `cpp/app.cpp`, `scripts/run.sh`, `scripts/kwin-rule.sh`

**Interfaces:**
- Produces: `kinoteka_exec`, the Linux branch of `build.rs` (later tasks add C/C++ files to it), the per-platform `mpv_options()`, `scripts/run.sh [--file PATH] [--release]`, `scripts/kwin-rule.sh install|remove`.

- [ ] **Step 1: Split the tests by platform.**
  - `paths.rs`: the three Windows-path tests become `#[cfg(windows)]`. Add these Linux tests (`#[cfg(unix)]`):
    - `url_to_path_unix_spaces_and_hash`: `file:///mnt/y/a%20b%23c.mkv` gives `/mnt/y/a b#c.mkv`.
    - `url_to_path_unix_non_ascii`: `file:///mnt/%D0%9A%D0%B8%D0%BD%D0%BE/x.mkv` gives `/mnt/Кино/x.mkv`.
  - `tests/mpv_smoke.rs`: the expected prefix is `mpv v0.42` on Windows and `mpv v0.41` on Linux (`cfg!` branch). Rename the test to `mpv_version_matches_platform`.
  - In `config.rs`, add `#[cfg(target_os = "linux")] linux_options_pin_nvdec`: `mpv_options()` contains `("hwdec","nvdec")`, `("vo","libmpv")`, `("interpolation","yes")` and `("tscale","oversample")`, and contains no `hwdec=auto`.
- [ ] **Step 2: Make it build on Linux.**
  - `windows` crate: move it to `[target.'cfg(windows)'.dependencies]`.
  - `video_host`: `#[cfg(windows)]` on the module, and on its uses in `player.rs` (the `host` field, `enable_children`, `wid`).
  - `mpv_keybindings()` and the `keybind` loop: `cfg(windows)`.
  - `build.rs`:
    - Keep the shared `CxxQtBuilder` call.
    - Move `link_mpv`/`generate_import_lib` behind `cfg(windows)`. Use `CARGO_CFG_TARGET_OS`, because `cfg` in a build script describes the host.
    - On Linux, `pkg_config::probe_library("mpv")`, and add `qt_module("Widgets")`.
  - `config.rs` `mpv_options()` on Linux:
    - `vo=libmpv`, `profile=high-quality`, `hwdec=nvdec`, `video-sync=display-resample`, `interpolation=yes`, `tscale=oversample`, `keep-open=yes`.
    - `input-default-bindings=no`, `osc=no`.
- [ ] **Step 3: Run** `cargo test`. Expected: all tests pass, including `mpv_version_matches_platform` and the new path tests.
- [ ] **Step 4: Start the app on Linux.**
  - `cpp/app.cpp` `kinoteka_exec(qml_url, style)`:
    1. Create a `QApplication`. `org.kde.desktop` draws through `QStyle`, so a `QGuiApplication` isn't enough.
    2. Call `setDesktopFileName("kinoteka")`, so the Wayland `app_id` is `kinoteka`.
    3. Call `QQuickStyle::setStyle(style)`.
    4. Load the QML and return `exec()`.
  - `main.rs`: on Linux, call it through `bridge::app`. Windows keeps its current path.
  - Style default: `org.kde.desktop` on Linux, `FluentWinUI3` on Windows. `QT_QUICK_CONTROLS_STYLE` still overrides it.
  - On Linux, `attachVideo` only logs `mpv-version` from an `Mpv::new` with `vo=null`; Task 3 replaces this.
- [ ] **Step 5: Write the scripts.**
  - `scripts/run.sh`:
    - Uses `set -eu` and `QMAKE=${QMAKE:-qmake6}`.
    - Runs `cargo build` (`--release` if given), then runs `target/<profile>/kinoteka [file]`.
    - Exits with a message if `scripts/kwin-rule.sh status` reports the rule missing.
  - `scripts/kwin-rule.sh install|remove|status`:
    - Writes one rule group `kinoteka-dev` to `kwinrulesrc` with `kwriteconfig6`:
      - match `wmclass=kinoteka`, exact match;
      - force the screen to DP-3's KWin index.
    - Find the exact keys by creating the rule once in System Settings → Window Rules and reading `~/.config/kwinrulesrc`.
    - Keeps `[General] count`/`rules` in sync.
    - Runs `dbus-send --session --dest=org.kde.KWin --type=method_call /KWin org.kde.KWin.reconfigure`.
    - `remove` deletes the group and reconfigures.
- [ ] **Step 6: Verify.**
  - Run `scripts/kwin-rule.sh install`, then `scripts/run.sh`.
  - Expected:
    - An empty Kinoteka window opens **on DP-3**, styled `org.kde.desktop`.
    - stderr shows `mpv v0.41.0`.
    - `WAYLAND_DISPLAY` is in use (check that `QT_QPA_PLATFORM` is unset and stderr has no `xcb` warning).
  - Run `scripts/kwin-rule.sh remove`, then `install` again: both work.
- [ ] **Step 7: Update the docs.** Add a Linux section to the README:
  - the `dnf install` line from this conversation (`rustup qt6-qtbase-devel qt6-qtbase-private-devel qt6-qtdeclarative-devel qt6-qtwayland-devel mpv-devel wayland-protocols-devel wayland-utils vulkan-headers`);
  - `rustup-init -y --default-toolchain none`;
  - `run.sh`;
  - the KWin rule and how to remove it.
- [ ] **Step 8: Commit.** Use the message `Build and run on Linux with system Qt and libmpv`.

### Task 2: Colour mapping (pure Rust)

**Files:**
- Create: `src/color.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Produces: everything under `src/color.rs` in "Interfaces shared across tasks".

- [ ] **Step 1: Write the failing tests** in `color.rs`.
  - `hdr10_maps_to_pq_bt2020`:
    - Input: `VideoColor { primaries:"bt.2020", gamma:"pq", min_luma:Some(0.005), max_luma:Some(1000.0), max_cll:Some(1000.0), max_fall:Some(400.0), mastering_primaries:None }`.
    - `surface_color` gives `Bt2020`, `Pq`, `mastering_luminance == Some((0.005, 1000.0))`, `max_cll == Some(1000)` and `max_fall == Some(400)`.
    - `mpv_targets` gives exactly `[("target-prim","bt.2020"), ("target-trc","pq"), ("target-peak","10000")]`. At peak 10000, mpv never tone-maps PQ, and KWin does it, as with `target-colorspace-hint`.
  - `sdr_bt709_maps_to_gamma22`: `"bt.709"` / `"bt.1886"` gives `Srgb`, `Gamma22` and no metadata. The targets are `[("target-prim","bt.709"),("target-trc","gamma2.2"),("target-peak","auto")]`.
  - `sdr_resets_target_peak`: after an HDR10 mapping, an SDR mapping's targets contain `("target-peak","auto")`.
  - `hlg_maps_to_hlg`: `"bt.2020"` / `"hlg"` gives `Bt2020`, `Hlg`, and the targets `target-trc=hlg`, `target-peak=auto`.
  - `wide_gamut_sdr_keeps_primaries`: `"display-p3"` / `"srgb"` gives `DisplayP3`, `Gamma22`, `target-prim=display-p3`. `"dci-p3"` gives `DciP3`.
  - `unknown_params_default_to_sdr`: `""` / `"auto"` gives `Srgb`, `Gamma22`, no metadata.
  - `zero_cll_is_unset`: `max_cll:Some(0.0)` and `max_fall:Some(0.0)` give `None`. `max_luma:None` gives `mastering_luminance: None`.
  - `sdr_drops_hdr_metadata`: an SDR file with `max_luma:Some(100.0)` still has `mastering_luminance: None`.
  - `from_mpv_parses_numbers`: `from_mpv` with a map closure returns:
    - `"1000.000000"` as `Some(1000.0)`;
    - a missing key as `None`;
    - all 8 `video-params/prim-{red,green,blue,white}-{x,y}` present as `Some([...])`, in r, g, b, w order;
    - any one of them missing as `None`.
- [ ] **Step 2: Run** `cargo test --lib color`. Expected: the tests fail to compile (no `color` module yet).
- [ ] **Step 3: Implement** `color.rs`. Only PQ and HLG carry mastering and CLL metadata. Mastering luminance needs both min and max. Round CLL and FALL to `u32`, with 0 becoming `None`.
- [ ] **Step 4: Run** `cargo test`. Expected: all tests pass.
- [ ] **Step 5: Commit.** Use the message `Map mpv video colour to Wayland image descriptions`.

### Task 3: Video surface with the render API (untagged)

**Files:**
- Create: `cpp/video_surface.h`, `cpp/video_surface.cpp`, `src/bridge/video.rs`
- Modify: `build.rs`, `src/geometry.rs`, `src/mpv/handle.rs`, `src/bridge/mod.rs`, `src/bridge/player.rs`

**Interfaces:**
- Consumes: `mpv_options()` (Task 1), `Mpv::new`.
- Produces: `kinoteka_video_create`, `kinoteka_video_set_geometry`, `Mpv::raw`, `buffer_size`. `kinoteka_video_set_color` is a stub returning `false` until Task 4.

- [ ] **Step 1: Write the failing test.**
  - `geometry::buffer_size_fractional_scales`:
    - `buffer_size(1280.0, 720.0, 1.5)` returns `(1920, 1080)`.
    - `buffer_size(1280.0, 720.0, 1.49167)` returns `(1909, 1074)`.
    - `buffer_size(0.2, 0.2, 1.0)` returns `(1, 1)`.
- [ ] **Step 2: Run** `cargo test --lib geometry`. Expected: it fails; then implement `buffer_size` and run again: it passes.
- [ ] **Step 3: Implement `KinotekaVideoSurface`** (`QWindow`, `OpenGLSurface`).
  - Window setup:
    - It's created as a child of `item->window()`, with `Qt::WindowTransparentForInput`, so all input reaches the Qt Quick window (D-1.2 on Wayland, input owned by the host).
    - Its format requests RGB 10/10/10/2 and `swapInterval(0)`. Log the format it actually gets (bits per channel).
  - Render context: on first expose, its own `QOpenGLContext` creates the mpv render context with:
    - `MPV_RENDER_PARAM_API_TYPE=opengl`;
    - `OPENGL_INIT_PARAMS`, with `get_proc_address` taken from the context;
    - `MPV_RENDER_PARAM_WL_DISPLAY`, from `QNativeInterface::QWaylandApplication::display()`.
  - Render loop:
    - The mpv update callback posts `requestUpdate()` with a queued invoke.
    - On `UpdateRequest`, do these in order:
      1. `mpv_render_context_update`
      2. `makeCurrent`
      3. render into FBO 0 at `buffer_size(width, height, devicePixelRatio)`, with `flip_y=1`
      4. `swapBuffers`
      5. `mpv_render_context_report_swap`
    - Render on the GUI thread first. If checkpoint 1 shows stutter, move rendering to a dedicated render thread (spec §10).
  - Destructor: `makeCurrent`, `mpv_render_context_free`, `doneCurrent`.
  - `kinoteka_video_set_geometry` calls `setGeometry` in logical px. Qt handles the fractional scale through viewporter.
  - Build: add `cpp/video_surface.cpp`. Add the Qt GuiPrivate include path (`$(qmake6 -query QT_INSTALL_HEADERS)/QtGui/6.11.2` and `/QtGui/6.11.2/QtGui`, version taken from `qmake6 -query QT_VERSION`) for `qpa/qplatformwindow_p.h`.
- [ ] **Step 4: Wire it into `Player`** (`cfg(target_os = "linux")`).
  - `attachVideo`:
    1. `Mpv::new(mpv_options())`, plus the `KINOTEKA_MPV_LOG` options, as on Windows
    2. `kinoteka_video_create(item, mpv.raw())`
    3. `start_events`
    4. Store `video: Option<UniquePtr<KinotekaVideoSurface>>`.
  - `setVideoRect` calls `kinoteka_video_set_geometry(x, y, w, h)`.
  - Shutdown order (`shutdown()` and `Drop`): **drop `video` first** (it frees the render context), then `mpv.shutdown()`. This is the reverse of Windows: `mpv_terminate_destroy` waits for the render context to be freed.
- [ ] **Step 5: Run** `cargo test`. Expected: all tests pass.
- [ ] **Step 6: Verify video and geometry.**
  - Run `scripts/run.sh 'av://lavfi:testsrc2'`, then the sample HDR file through File → Open file…:

    `/mnt/y/downloads/shows/Clarksons.Farm.S05.2160p.WEB/Clarksons.Farm.2026.S05E07.Sickening.2160p.AMZN.WEB-DL.DD.5.1.HDR.H.265.mkv`
  - Expected:
    - The video is exactly inside the black area, sharp, and follows resizes.
    - Opening a file doesn't resize the window.
    - stderr shows the GL format bits and the hwdec used: check `hwdec-current`, which should be `nvdec`.
  - `WAYLAND_DEBUG=1 scripts/run.sh 2>&1 | grep -E 'wl_subsurface|set_desync'` shows a `wl_subsurface` for the video window. If `set_desync` is absent and the video only updates when the UI repaints, call `set_desync` through the platform window, and note it.
  - HDR colours aren't expected yet (untagged).
- [ ] **Step 7: Verify shutdown (Review Focus 4).**
  - Start playback, then close the window: the process exits within 2 s.
  - Repeat in full screen after Task 5.
  - Repeat with `KINOTEKA_DEBUG=1`: no errors after `Shutdown`.
- [ ] **Step 8: Commit.** Use the message `Render libmpv into a child Wayland subsurface`.

### Task 4: HDR tagging per file (Checkpoint 1)

**Files:**
- Create: `cpp/color_surface.h`, `cpp/color_surface.cpp`
- Modify: `build.rs`, `cpp/video_surface.cpp`, `src/bridge/video.rs`, `src/bridge/player.rs`

**Interfaces:**
- Consumes: `VideoColor::from_mpv`, `surface_color`, `mpv_targets` (Task 2); `KinotekaVideoSurface` (Task 3).
- Produces: a working `kinoteka_video_set_color`, and `From<&SurfaceColor> for VideoColorSpec` in `src/bridge/video.rs`.

- [ ] **Step 1: Check Qt's own colour management first.**
  - Run `WAYLAND_DEBUG=1 scripts/run.sh 2>&1 | grep wp_color_management_surface_v1`.
  - If Qt already calls `get_surface` for the **video** window, a second `get_surface` is a protocol error (`surface_exists`). In that case, stop and report it. The fallback is Qt's own `QSurfaceFormat::setColorSpace` with a fixed BT.2020/PQ tag, mpv tone-mapping to the output's peak (spec §5), and that needs the owner's go-ahead.
  - If Qt only does it for the main window, or not at all, continue.
- [ ] **Step 2: Generate the protocol code.**
  - `build.rs` (Linux): run `wayland-scanner client-header` and `private-code` on `/usr/share/wayland-protocols/staging/color-management/color-management-v1.xml` (path from `pkg-config --variable=pkgdatadir wayland-protocols`) into `OUT_DIR`.
  - Compile the `.c` and add `OUT_DIR` to the include path through `CxxQtBuilder`'s cc builder hook.
  - Link `wayland-client` (`pkg_config::probe_library`).
- [ ] **Step 3: Implement `ColorSurface`.**
  - Setup:
    - Constructed from `wl_display*` and the video window's `wl_surface*`, taken from `QPlatformWindow` through `qpa/qplatformwindow_p.h`.
    - Uses its own `wl_event_queue` and a display proxy wrapper, so it never dispatches Qt's queue.
    - Binds `wp_color_manager_v1` (version ≤ 3) and records the supported features, primaries and transfer functions.
    - Calls `get_surface` once.
  - `set(spec)`:
    1. `create_parametric_creator`
    2. `set_tf_named`, `set_primaries_named`
    3. If set, and only when the feature is advertised:
       - `set_mastering_luminance(min×10000, max)` and `set_mastering_display_primaries` (xy×1 000 000);
       - `set_max_cll` and `set_max_fall` when they aren't 0.
    4. `create`, then a roundtrip on its queue until `ready` or `failed`.
    5. `set_image_description(desc, perceptual)`.
    6. Destroy the description.
  - It returns `false`, with a log line, on `failed` or on an unsupported transfer function or primaries.
  - The tag takes effect on the next swap.
- [ ] **Step 4: Apply the tag on every video reconfiguration.**
  - In `Player::handle_event`, on `MpvEvent::VideoReconfig` (Linux):
    1. `c = surface_color(&VideoColor::from_mpv(|k| mpv.get_property_string(k)))`
    2. Set every `mpv_targets(&c)` entry with `set_property_string`.
    3. `kinoteka_video_set_color(video, &c.into())`
    4. Log the `SurfaceColor` when `KINOTEKA_DEBUG` is set.
  - The video is already rendering by then, so a brief untagged first frame is acceptable. Note it in the checkpoint log if visible.
- [ ] **Step 5: Run** `cargo test`. Expected: all tests pass.
- [ ] **Step 6: Verify (Review Focus 3).**
  - Run `WAYLAND_DEBUG=1 scripts/run.sh <sample HDR file>`.
  - Expected:
    - `set_tf_named(11)`, `set_primaries_named(6)`, the mastering and CLL values, then `set_image_description` on the video surface's id.
    - In KWin's debug console (or `KWIN_DEBUG`), the video surface shows PQ / BT.2020.
  - Open the SDR test source (`av://lavfi:testsrc2` isn't available from the dialog, so use an SDR file or run with it as the argument), then the HDR file again: the tag changes to `tf 2 / primaries 1` and back.
- [ ] **Step 7: Commit.** Use the message `Tag the video subsurface with each file's colour space`.
- [ ] **Step 8: STOP, owner checkpoint 1.**
  - Tell the owner to run these two side by side on DP-3:
    - `scripts/run.sh "<sample HDR file>"`
    - `mpv "<sample HDR file>"` (their `mpv.conf`)
    - Then the same with an SDR file of their choice.
  - Ask them to check:
    - colours and highlights match standalone mpv;
    - the Kinoteka UI isn't brighter or dimmer than other SDR windows;
    - resizing keeps the video placed and sharp;
    - moving the window to DP-2 and back works.
  - Report to them:
    - the libmpv/FFmpeg versions;
    - `hwdec-current`;
    - the GL bits;
    - which renderer libmpv is using (`vo_gpu`/gl_video vs libplacebo: check `KINOTEKA_MPV_LOG` for `vo/libmpv` init lines and libplacebo messages).
  - If they see a colour difference:
    - Run the diagnostic `mpv --vo=gpu --gpu-api=opengl --hwdec=nvdec --profile=high-quality --target-colorspace-hint=yes "<file>"` and ask them to compare again (spec §2).
    - Report whether the gap follows the renderer or the architecture.
  - Record everything under a new `## Linux prototype` heading in `docs/prototype/checkpoints.md`, commit, and wait for their go-ahead.

### Task 5: Windowed controls and full screen with the Wayland hot strip (Checkpoints 2 and 3)

**Files:**
- Create: `qml/FsOverlayWayland.qml`
- Modify: `qml/Main.qml`, `build.rs` (QML file list)

**Interfaces:**
- Consumes: `Player` (unchanged interface), `qml/Controls.qml`.
- Produces: the Linux full-screen behaviour.

- [ ] **Step 1: Verify the windowed controls (no new code expected).**
  - Seek bar: click, drag live, release exact; time text.
  - Play/Pause, and Play at EOF restarts.
  - File menu opens over the video as an `xdg_popup`: check `WAYLAND_DEBUG` for `xdg_popup`.
  - Fix anything Linux-specific that's broken.
- [ ] **Step 2: STOP, owner checkpoint 2.**
  - Tell the owner to run `scripts/run.sh "<sample HDR file>"` and check the seek bar, Play/Pause, and the menu over the video, plus colours against standalone mpv.
  - Record the findings in `checkpoints.md`, commit, and wait.
- [ ] **Step 3: Host-side input in `Main.qml`.**
  - Inside `videoArea`, add:
    - `TapHandler { onDoubleTapped: mpvPlayer.toggleFullscreen() }`
    - a `HoverHandler` plus a 2000 ms `Timer`. In full screen, the timer sets the `cursorShape` of a full-size `MouseArea` (`acceptedButtons: Qt.NoButton`, `hoverEnabled: true`) to `Qt.BlankCursor`; any movement restarts it and restores `Qt.ArrowCursor`.
  - The existing `Shortcut`s already cover F11 and Esc, because keyboard focus never leaves the Qt window.
  - These handlers are harmless on Windows, where mpv's own window takes the mouse.
- [ ] **Step 4: Create `FsOverlayWayland.qml`.**
  - A `Window` with `parent: videoArea` (a child window, Qt ≥ 6.7), so it becomes a `wl_subsurface`.
  - Geometry: `x: 0`, `width: videoArea.width`, `height: expanded ? controls.implicitHeight + 16 : 12`, `y: videoArea.height - height`.
  - `color: expanded ? "#b0000000" : "transparent"`, with `visible: player.fullscreen`.
  - On `visibleChanged` and `heightChanged`, call `raise()` so it stacks above the video subsurface.
  - Same `HoverHandler` and seek-drag logic as `FsOverlay.qml`, with no time-out.
  - In `Main.qml`, choose the overlay with a `Loader`: `FsOverlay.qml` when `Qt.platform.os === "windows"`, otherwise `FsOverlayWayland.qml`.
  - Add the file to the `qml_files` list in `build.rs`.
  - If the child window misbehaves (stacking, transparency or input), try the spec's alternative: the video subsurface goes *below* the main surface (`wl_subsurface.place_below`) with a transparent `videoArea`. Record which one was used and why.
- [ ] **Step 5: Verify (Review Focus 5).**
  - On DP-3:
    - Double-click, F11 and Esc all work.
    - In full screen, the strip at the bottom edge expands on hover and collapses on leave.
    - The seek bar works from the overlay.
    - The cursor hides after 2 s and comes back on movement.
  - `WAYLAND_DEBUG=1` after entering and leaving full screen twice: if the video `wl_surface` was recreated, `set_image_description` is sent again for the new surface. Otherwise, reapply the tag on `QPlatformSurfaceEvent::SurfaceCreated` and confirm.
  - Close while in full screen: the process exits within 2 s.
- [ ] **Step 6: Commit.** Use the message `Full screen on Wayland with a child-window hot strip`.
- [ ] **Step 7: STOP, owner checkpoint 3.** Tell the owner to check:
  - Double-click, F11 and Esc.
  - The strip reacts reliably at the bottom edge, and the controls work.
  - No stutter or flicker when the overlay shows or hides.
  - The overlay never hides behind the video.
  - Full-screen colours against `mpv --fs "<file>"`.
  - All of this on both monitors.
  
  Record the findings in `checkpoints.md`, commit, and wait.

### Task 6: Decisions, brief, report

**Files:**
- Create: `docs/prototype/linux-prototype-report.md`
- Modify: `docs/architecture/decisions.md`, `docs/HDR_PLAYER_PROJECT.md`, `docs/prototype/checkpoints.md`

- [ ] **Step 1: Update decisions.**
  - **D-1.2** gets a Wayland clause: overlays are child windows (subsurfaces) stacked above the video, or `xdg_popup`s, because Wayland clients can't place top-level windows. Use whatever checkpoint 3 actually confirmed.
  - New decisions as found, numbered **D-1.3** onward: host-owned input on Linux, per-file colour tagging, the shutdown order with the render API. Each cites the report.
- [ ] **Step 2: Mark the brief outdated.** Add a note at the top of `docs/HDR_PLAYER_PROJECT.md` saying it's superseded by the Windows and Linux prototype specs and reports, in particular the §5 phase plan and the Kirigami mentions. Don't rewrite the brief.
- [ ] **Step 3: Write the report.** Use the Windows report's shape: verdict table per criterion and mode, what was built, the libmpv/FFmpeg versions, `hwdec-current`, the renderer libmpv used, option differences from the owner's `mpv.conf`, and problems with their root causes. Then a **What this means for the architecture** section covering:
  - D-1.2 across both platforms;
  - the input strategy;
  - the `VideoSurface` split, now that both implementations exist;
  - AppImage/Flatpak: the Qt version, the `org.kde.desktop` style's `libKirigamiPlatform` dependency, and bundling a libmpv (gpu-next in the render API, if the renderer gap mattered).
  
  Plus a deviations table.
- [ ] **Step 4: Ask the owner for the Windows check.** Ask them to boot Windows and run `./scripts/run.ps1` once, then record the result in the report ("Windows build still works: yes/no").
- [ ] **Step 5: Commit.** Use the message `Linux prototype report and decisions`.
