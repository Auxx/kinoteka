# Windows Prototype Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Windows player prototype (Rust + cxx-qt + Qt Quick + libmpv via
`wid`) with MPC-HC-style controls. It proves whether HDR/SDR playback is correct and
whether the controls work in windowed and full-screen modes, with two
full-screen control variants (Qt hot-strip overlay and mpv OSC).

**Architecture:** One Qt Quick main window: menu bar, video area and controls.
A raw Win32 child HWND sits over the video area, and libmpv renders into it
through `wid` with its own D3D11 HDR swapchain. A cxx-qt `Player` QObject
mirrors mpv's state, which comes from a background mpv event thread, into QML.
The playback logic lives in a pure Rust `PlaybackState` that has unit tests.
In full screen, a separate frameless QML `Window` forms a thin hot strip that
expands into the controls. Alternatively, mpv's stock OSC is used.

**Tech Stack:** Rust 1.100.1 (MSVC), cxx-qt / cxx-qt-lib / cxx-qt-build 0.10,
Qt 6.12.1 `msvc2022_64` (Quick, QuickControls2, QuickDialogs2), `windows` crate
0.62, `url` crate, and libmpv from shinchiro `20261111` through a hand-written
FFI.

**Spec:** `docs/superpowers/specs/2026-11-29-windows-prototype-design.md`

## Global Constraints

- Qt kit: `C:\Qt\6.12.1\msvc2022_64` only. Never use `mingw_64`. Builds find it through `QMAKE=C:\Qt\6.12.1\msvc2022_64\bin\qmake.exe`.
- libmpv: `third_party/mpv/windows-x86_64/{bin/libmpv-2.dll, include/mpv, lib/libmpv.dll.a}`. This directory is git-ignored and must never be committed.
- No Kirigami. Use plain Qt Quick / Qt Quick Controls with the `FluentWinUI3` style. The `Windows` style is allowed if it looks more native.
- The video must stay in mpv's own swapchain via `wid`. Do not use the render API, and do not draw video pixels in Qt.
- mpv options, set in code: `vo=gpu-next`, `profile=high-quality`, `target-colorspace-hint=yes`, `video-sync=display-resample`, `hwdec=auto`, `keep-open=yes`. Do not read any mpv.conf.
- The only UI is the File → Open file… menu, the seek bar (with time/duration text) and the Play/Pause button. Nothing else.
- Full screen toggles on a double-click on the video and on F11. Esc leaves full screen. Controls and cursor hide after about 2000 ms without movement.
- The initial window client size is 1280×720. The window never resizes itself when a file is opened.
- Whenever the agent runs the app, it passes `--screen=1` (the owner's secondary monitor).
- Shell snippets in docs must be PowerShell or POSIX sh. No Bash-only syntax.
- At the end of every commit message, add: `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **Paths with spaces, `#`, `%` and non-ASCII characters (e.g. Cyrillic):** the file dialog returns a `file:///` URL, and it must reach mpv as the correct local path. The test goes in Task 3 (`url_to_path`).
2. **Play pressed at the end of a file:** with `keep-open=yes`, mpv pauses at EOF and ignores unpausing. Expected: Play restarts the file from 0. The test goes in Task 4 (`toggle_commands_at_eof_restarts`).
3. **No file loaded, or unknown duration:** the seek bar is disabled, nothing divides by zero, and the time text reads `--:-- / --:--`. Tests go in Task 4.
4. **An unplayable file (not a video, or a corrupt file):** the UI returns to the idle state and isn't stuck showing an old position. The error is logged to stderr. The test goes in Task 4 (`end_file_error_resets_state`).
5. **Display scaling other than 100%:** QML gives logical coordinates, but the child HWND needs physical pixels, otherwise the video is offset or clipped. The test goes in Task 3 (`physical_rect_scales_and_rounds`).

---

## File structure

| File | Responsibility |
|---|---|
| `Cargo.toml` | Dependencies, `[lib]` + `[[bin]]` so pure logic is testable |
| `build.rs` | cxx-qt build + QML module, link libmpv (generate `mpv.lib` if needed), copy `libmpv-2.dll` next to binaries |
| `src/main.rs` | Parse CLI, set style, start `QGuiApplication` + `QQmlApplicationEngine` |
| `src/lib.rs` | Module declarations |
| `src/cli.rs` | `CliOptions` parsing + global `OnceLock` |
| `src/mpv/ffi.rs` | `extern "C"` subset of `client.h` |
| `src/mpv/handle.rs` | Safe `Mpv` wrapper + event thread |
| `src/mpv/config.rs` | Option list and keybindings per variant |
| `src/playback.rs` | Pure `PlaybackState` and the command builders |
| `src/video_host.rs` | Win32 child HWND: create, position, destroy |
| `src/geometry.rs` | `physical_rect` |
| `src/paths.rs` | `url_to_path` |
| `src/bridge/player.rs` | cxx-qt `Player` QObject |
| `cpp/window_id.h`, `cpp/window_id.cpp` | `quint64 kinoteka_window_id(QQuickItem*)` helper |
| `qml/Main.qml` | Main window: menu, video placeholder item, controls |
| `qml/Controls.qml` | Seek bar + time text + Play/Pause (reused by overlay) |
| `qml/FsOverlay.qml` | Full-screen hot-strip overlay window |
| `scripts/run.ps1` | Build + deploy Qt DLLs + run, with `-Screen`, `-FsControls`, `-MpvDll`, `-File` |
| `README.md` | Build/run notes, where `third_party/mpv` comes from |

## Interfaces shared across tasks

```rust
// src/cli.rs
pub enum FsControls { Qt, Osc }
pub struct CliOptions { pub fs_controls: FsControls, pub screen: Option<usize>, pub file: Option<String> }
pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<CliOptions, String>;
pub fn options() -> &'static CliOptions;          // set once in main via `set_options`
pub fn set_options(o: CliOptions);

// src/mpv/config.rs
pub fn mpv_options(fs: FsControls) -> Vec<(&'static str, &'static str)>;
pub fn mpv_keybindings() -> Vec<(&'static str, &'static str)>;   // (key, command)
pub const MSG_TOGGLE_FS: &str = "kinoteka-toggle-fullscreen";
pub const MSG_EXIT_FS: &str = "kinoteka-exit-fullscreen";

// src/mpv/handle.rs
pub enum MpvEvent { TimePos(Option<f64>), Duration(Option<f64>), Pause(bool), EofReached(bool),
                    FileLoaded, EndFile { error: Option<String> }, ClientMessage(Vec<String>), Shutdown }
pub struct Mpv { /* Arc-shared raw handle */ }
impl Mpv {
    pub fn new(options: &[(&str, &str)]) -> Result<Mpv, String>;   // create, set options, initialize
    pub fn command(&self, args: &[&str]) -> Result<(), String>;
    pub fn set_property_string(&self, name: &str, value: &str) -> Result<(), String>;
    pub fn get_property_string(&self, name: &str) -> Option<String>;
    pub fn start_events(&self, on_event: impl FnMut(MpvEvent) + Send + 'static); // spawns thread
    pub fn shutdown(self);                                           // quit, join thread, terminate_destroy
}

// src/playback.rs
pub struct PlaybackState { pub position: Option<f64>, pub duration: Option<f64>, pub paused: bool,
                           pub eof: bool, pub has_file: bool }
impl PlaybackState {
    pub fn apply(&mut self, e: &MpvEvent);
    pub fn seekable(&self) -> bool;            // has_file && duration > 0
    pub fn time_text(&self) -> String;         // "m:ss / m:ss", "h:mm:ss / h:mm:ss" if duration ≥ 1h, "--:-- / --:--" if unknown
    pub fn toggle_commands(&self) -> Vec<Vec<String>>;
}
pub fn seek_command(seconds: f64, exact: bool) -> Vec<String>;

// src/geometry.rs
pub fn physical_rect(x: f64, y: f64, w: f64, h: f64, dpr: f64) -> (i32, i32, i32, i32);
// src/paths.rs
pub fn url_to_path(url: &str) -> Result<String, String>;
// src/video_host.rs
pub struct VideoHost { /* HWND */ }
impl VideoHost { pub fn new(parent_hwnd: u64) -> Result<VideoHost, String>; pub fn hwnd(&self) -> u64;
                 pub fn set_rect(&self, r: (i32, i32, i32, i32)); }
```

QML-facing `Player` (QML element `Player`, module `com.kinoteka.app`):
- Properties: `position: f64`, `duration: f64` (0 when unknown), `paused: bool`, `hasFile: bool`, `seekable: bool`, `timeText: QString`, `fullscreen: bool`, `fsControlsOsc: bool` (read-only, from CLI), `initialScreen: i32` (−1 = default).
- Invokables: `attachVideo(item: *QQuickItem)`, `setVideoRect(x, y, w, h, dpr: f64)`, `openUrl(url: QString)`, `togglePause()`, `seek(seconds: f64, exact: bool)`, `toggleFullscreen()`, `exitFullscreen()`.

---

### Task 1: Build scaffold, empty window, run script

**Files:**
- Modify: `Cargo.toml`, `src/main.rs`
- Create: `build.rs`, `src/lib.rs`, `src/cli.rs`, `src/bridge/mod.rs`, `src/bridge/player.rs` (a stub with `initialScreen` and `fsControlsOsc` only), `qml/Main.qml`, `scripts/run.ps1`, `README.md`

**Interfaces:**
- Produces: `cli::{FsControls, CliOptions, parse_args, options, set_options}`, QML module `com.kinoteka.app`, `scripts/run.ps1`.

- [ ] **Step 1: Write the failing tests** in `src/cli.rs` (`#[cfg(test)]`):
  - `defaults`: `parse_args(["kinoteka"])` gives `fs_controls == Qt`, `screen == None`, `file == None`.
  - `fs_controls_osc`: `["kinoteka", "--fs-controls=osc"]` gives `Osc`. `--fs-controls=qt` gives `Qt`. `--fs-controls=x` gives `Err`.
  - `screen_index`: `["kinoteka", "--screen=1"]` gives `Some(1)`. `--screen=a` gives `Err`.
  - `positional_file`: `["kinoteka", "C:\\v\\a b.mkv"]` gives `file == Some("C:\\v\\a b.mkv")`.
  - `unknown_flag`: `--bogus` gives `Err`.
- [ ] **Step 2: Run** `cargo test --lib cli`. Expected: it fails to compile or the tests fail.
- [ ] **Step 3: Implement `parse_args` and the `OnceLock` holder**. Parse by hand without a CLI crate: the first argument is the exe and is skipped.
- [ ] **Step 4: Run** `cargo test --lib cli`. Expected: 5 passed.
- [ ] **Step 5: Build plumbing.**
  - `Cargo.toml`: dependencies `cxx`, `cxx-qt`, `cxx-qt-lib` (features for `qt_gui` and `qt_qml`), `windows` 0.62 (features `Win32_Foundation`, `Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Gdi`, `Win32_System_LibraryLoader`) and `url`. Build dependency: `cxx-qt-build`.
  - `build.rs`:
    1. Build the QML module `com.kinoteka.app` with `qml/*.qml` and `src/bridge/player.rs`, and require the Qt modules `Quick`, `QuickControls2` and `Qml`.
    2. Add the search path `third_party/mpv/windows-x86_64/lib` and link `mpv`. If `link.exe` rejects `libmpv.dll.a`, generate `mpv.lib` into `OUT_DIR` from the DLL exports instead (`dumpbin /exports` → `.def` → `lib /def:mpv.def /machine:x64 /name:libmpv-2.dll`) and link that.
    3. Copy `libmpv-2.dll` to `target/<profile>/` and `target/<profile>/deps/`.
    4. Use `rerun-if-changed` on `qml/`, `cpp/` and `third_party/mpv`.
- [ ] **Step 6: Minimal app.**
  - `main.rs` steps:
    1. `set_options(parse_args(env::args())?)`.
    2. If `QT_QUICK_CONTROLS_STYLE` is unset, set it to `FluentWinUI3`.
    3. Create `QGuiApplication` and `QQmlApplicationEngine`.
    4. Load `qrc:/qt/qml/com/kinoteka/app/qml/Main.qml` and run `exec`.
  - `Main.qml`: an `ApplicationWindow` with a 1280×720 content area, title `Kinoteka`, and a `menuBar` holding `Menu { title: "&File"; Action { text: "&Open file…" } }`. Below it, a black `Item { id: videoArea }` with `Layout.fillHeight`. If `player.initialScreen >= 0`, the window is placed centered on `Qt.application.screens[player.initialScreen]`.
- [ ] **Step 7: `scripts/run.ps1`.**
  - Parameters: `-Screen` (default `1`), `-FsControls` (`qt`/`osc`, default `qt`), `-File`, `-MpvDll` (optional path), `-Release`.
  - Steps:
    1. Set `$env:QMAKE`.
    2. Run `cargo build`.
    3. Run `windeployqt --qmldir qml <exe>` once, or whenever the stamp file is older than the exe.
    4. If `-MpvDll` is given, copy that DLL over `target/<profile>/libmpv-2.dll`. Otherwise copy the `third_party` one.
    5. Launch the exe with `--screen=$Screen --fs-controls=$FsControls [$File]`.
- [ ] **Step 8: `README.md`.** It covers:
  - Prerequisites, copied from the spec's environment table.
  - Where libmpv comes from: shinchiro/mpv-winbuild-cmake release `20261111`, the `mpv-dev-x86_64-…` asset, unpacked into `third_party/mpv/windows-x86_64/{bin,include,lib}`.
  - The one-line build-and-run command, `./scripts/run.ps1`.
- [ ] **Step 9: Verify.** Run `./scripts/run.ps1`. Expected: a 1280×720 FluentWinUI3 window titled Kinoteka opens on the secondary monitor, with a File menu containing "Open file…" and a black area. Close it.
- [ ] **Step 10: Commit.** Run `git add` on `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/`, `qml/`, `scripts/` and `README.md`, then `git commit -m "Scaffold cxx-qt Qt Quick app with run script"`.

### Task 2: libmpv FFI, safe wrapper, options

**Files:**
- Create: `src/mpv/mod.rs`, `src/mpv/ffi.rs`, `src/mpv/handle.rs`, `src/mpv/config.rs`, `tests/mpv_smoke.rs`

**Interfaces:**
- Consumes: `cli::FsControls`.
- Produces: `Mpv`, `MpvEvent`, `mpv_options`, `mpv_keybindings`, `MSG_TOGGLE_FS`, `MSG_EXIT_FS` (signatures above).

- [ ] **Step 1: Write the failing tests.**
  - `config.rs`:
    - `common_options_match_spec`: for both variants, the options contain exactly `vo=gpu-next`, `profile=high-quality`, `target-colorspace-hint=yes`, `video-sync=display-resample`, `hwdec=auto`, `keep-open=yes`, `input-default-bindings=no`, `input-vo-keyboard=yes` and `cursor-autohide=no`.
    - `qt_variant_disables_osc`: `osc=no`.
    - `osc_variant_enables_osc`: `osc=yes`, and `script-opts` contains `osc-layout=bottombar`, `osc-visibility=never` and `osc-hidetimeout=2000`.
    - `keybindings`: `MBTN_LEFT_DBL` maps to `script-message kinoteka-toggle-fullscreen`, `F11` to the same, and `ESC` to `script-message kinoteka-exit-fullscreen`.
  - `tests/mpv_smoke.rs` (`mpv_version_is_042`): `Mpv::new(&[("vo","null"),("ao","null")])` gives `Ok`, and `get_property_string("mpv-version")` starts with `"mpv v0.42"`. Then `shutdown()`.
- [ ] **Step 2: Run** `cargo test`. Expected: it fails to compile.
- [ ] **Step 3: Implement `ffi.rs`.**
  - Declare only these: `mpv_create`, `mpv_initialize`, `mpv_set_option_string`, `mpv_command`, `mpv_set_property_string`, `mpv_get_property_string`, `mpv_free`, `mpv_observe_property`, `mpv_wait_event`, `mpv_wakeup`, `mpv_terminate_destroy`, `mpv_error_string`, plus `mpv_event`, `mpv_event_property`, `mpv_event_end_file` and `mpv_event_client_message`.
  - Copy the structs and enum values from `include/mpv/client.h`, with `#[link(name = "mpv")]`.
- [ ] **Step 4: Implement `handle.rs` and `config.rs`.**
  - `start_events`:
    1. Observe `time-pos` (double), `duration` (double), `pause` (flag) and `eof-reached` (flag).
    2. Spawn a thread that loops on `mpv_wait_event(-1.0)` and maps each event to `MpvEvent`. A property with `MPV_FORMAT_NONE` maps to `None`. `MPV_END_FILE_REASON_ERROR` becomes an error carrying `mpv_error_string`.
    3. Stop after `Shutdown`.
  - `shutdown`: send the `quit` command, join the thread, then call `mpv_terminate_destroy`.
  - `Mpv` is `Send + Sync`, since the mpv client API is thread-safe.
- [ ] **Step 5: Run** `cargo test`. Expected: all tests pass, including `mpv_version_is_042`.
- [ ] **Step 6: Commit.** Use the message `Add minimal libmpv FFI wrapper and option sets`.

### Task 3: Embedded video + File → Open (Checkpoint 1)

**Files:**
- Create: `src/geometry.rs`, `src/paths.rs`, `src/video_host.rs`, `cpp/window_id.h`, `cpp/window_id.cpp`
- Modify: `src/bridge/player.rs`, `qml/Main.qml`, `build.rs` (compile `cpp/`)

**Interfaces:**
- Consumes: `Mpv`, `mpv_options`, `mpv_keybindings`, `cli::options()`.
- Produces: `Player.attachVideo`, `Player.setVideoRect`, `Player.openUrl`, `physical_rect`, `url_to_path`, `VideoHost`.

- [ ] **Step 1: Write the failing tests.**
  - `geometry::physical_rect_scales_and_rounds`:
    - `physical_rect(10.0, 20.5, 640.0, 360.0, 1.5)` returns `(15, 31, 960, 540)`.
    - `physical_rect(10.4, 20.6, 640.0, 360.0, 1.0)` returns `(10, 21, 640, 360)` (each value rounded to the nearest integer).
    - Width and height never go below 1, so `(0.,0.,0.2,0.2,1.0)` gives `(0,0,1,1)`.
  - `paths::url_to_path_*`:
    - `file:///C:/Videos/a%20b%23c.mkv` gives `C:\Videos\a b#c.mkv`.
    - `file:///C:/%D0%9A%D0%B8%D0%BD%D0%BE/x.mkv` gives `C:\Кино\x.mkv`.
    - `file://server/share/x.mkv` gives `\\server\share\x.mkv`.
    - `http://x` gives `Err`.
- [ ] **Step 2: Run** `cargo test --lib geometry paths`. Expected: the tests fail.
- [ ] **Step 3: Implement** `physical_rect` (round x/y/w/h independently, clamp w/h ≥ 1) and `url_to_path` (`url::Url::parse(..)?.to_file_path()`).
- [ ] **Step 4: Run** the same tests. Expected: they pass.
- [ ] **Step 5: Implement `VideoHost`.**
  - Register a window class `KinotekaVideoHost` once, with a black brush.
  - Call `CreateWindowExW(0, class, "", WS_CHILD|WS_VISIBLE|WS_CLIPSIBLINGS|WS_CLIPCHILDREN, …, parent)`.
  - `set_rect` uses `SetWindowPos(.., HWND_TOP, x, y, w, h, SWP_NOACTIVATE)`.
  - `Drop` calls `DestroyWindow`.
- [ ] **Step 6: Implement the `Player` bridge pieces.**
  - `cpp/window_id.cpp`: `kinoteka_window_id(QQuickItem*)` returns `item->window()->winId()`.
  - `attachVideo(item)`, which runs once:
    1. Create a `VideoHost` on that HWND.
    2. Create `Mpv::new(&mpv_options(options().fs_controls) + ("wid", host.hwnd()))`.
    3. Bind each `mpv_keybindings()` entry through the `keybind <key> <cmd>` command.
    4. `start_events`. The callback forwards each event to the Qt thread with `CxxQtThread::queue` and stores it there. In this task, only log the events to stderr.
    5. Log `mpv-version` and `ffmpeg-version` to stderr.
    6. If `options().file` is set, open it.
  - `setVideoRect(...)`: `host.set_rect(physical_rect(...))`.
  - `openUrl(url)`: `loadfile <url_to_path(url)> replace`.
  - On application exit, `Mpv::shutdown` runs before the `VideoHost` drops.
- [ ] **Step 7: Wire up the QML.**
  - Instantiate `Player { id: player }`.
  - In `Component.onCompleted`, call `player.attachVideo(videoArea)`.
  - On changes to `videoArea`'s x, y, width or height, and to the window's `screen`, call `player.setVideoRect(p.x, p.y, w, h, Screen.devicePixelRatio)`, where `p = videoArea.mapToItem(null, 0, 0)`.
  - Add `FileDialog { nameFilters: ["Video files (*.mkv *.mp4 *.m4v *.mov *.webm *.ts *.m2ts *.avi)", "All files (*)"] }`. Its `onAccepted` calls `player.openUrl(selectedFile)`, and the "Open file…" action opens it.
- [ ] **Step 8: Verify.**
  - Run `./scripts/run.ps1`, use File → Open file… with an HDR file, then an SDR file. Resize and maximize the window.
  - Expected: video plays inside the black area at the right position, with no overlap of the menu bar, and the window size doesn't change on open. The stderr log shows `mpv v0.42.0-38-gbcde6b93c`.
- [ ] **Step 9: Commit.** Use the message `Embed libmpv via wid child window and open files`.
- [ ] **Step 10: STOP, owner checkpoint 1.**
  - Tell the owner to run `./scripts/run.ps1` and check:
    - HDR and SDR files look identical to mpv.net, windowed, on both monitors.
    - The video stays correctly placed while resizing and while moving the window between monitors.
  - Also give them the mpv version from the log, and ask for mpv.net's version (its About / `mpv-version`).
  - If colours differ, offer `./scripts/run.ps1 -MpvDll C:\soft\mpv.net\libmpv-2.dll` to compare.
  - Record their findings in `docs/prototype/checkpoints.md`, and wait for their go-ahead.

### Task 4: Playback state and windowed controls (Checkpoint 2)

**Files:**
- Create: `src/playback.rs`, `qml/Controls.qml`
- Modify: `src/bridge/player.rs`, `qml/Main.qml`

**Interfaces:**
- Consumes: `MpvEvent`.
- Produces: `PlaybackState`, `seek_command`, and `Player` properties `position`, `duration`, `paused`, `hasFile`, `seekable`, `timeText` plus invokables `togglePause` and `seek`. `Controls.qml` has the properties `required property Player player`.

- [ ] **Step 1: Write the failing tests** in `src/playback.rs`.
  - `idle_state`: on default, `seekable()` is false and `time_text()` is `"--:-- / --:--"`.
  - `time_text_formats`:
    - position 5.4 with duration 125 gives `"0:05 / 2:05"`.
    - position 3725 with duration 7200 gives `"1:02:05 / 2:00:00"`.
  - `unknown_duration_not_seekable`: has_file is true, but duration is `None` or `Some(0.0)`, so `seekable()` is false.
  - `toggle_commands_plain`: when paused is false, the result is `[["set","pause","yes"]]`, and when paused is true, it's `[["set","pause","no"]]`.
  - `toggle_commands_at_eof_restarts`: with eof and paused both true, the result is `[["seek","0","absolute+exact"],["set","pause","no"]]`.
  - `seek_command_modes`:
    - `seek_command(12.5, false)` gives `["seek","12.5","absolute+keyframes"]`.
    - `seek_command(12.5, true)` gives `["seek","12.5","absolute+exact"]`.
  - `file_loaded_sets_has_file` and `end_file_error_resets_state`: after FileLoaded, TimePos(10) and Duration(100), applying `EndFile{error:Some(..)}` sets `has_file` to false and both `position` and `duration` to `None`.
- [ ] **Step 2: Run** `cargo test --lib playback`. Expected: the tests fail.
- [ ] **Step 3: Implement `PlaybackState::apply`, the derived methods and `seek_command`.**
  - `EndFile{error: None}` (a normal replace or stop) also resets the state.
  - EOF with `keep-open` doesn't emit EndFile, so it keeps the state.
- [ ] **Step 4: Run** `cargo test --lib playback`. Expected: they pass.
- [ ] **Step 5: Hook the bridge up.**
  - The queued event handler calls `state.apply(&e)` on the Qt thread, then updates the six properties.
  - `EndFile` errors are logged to stderr.
  - `togglePause` runs `toggle_commands()`.
  - `seek(s, exact)` sends `seek_command`, but only when `seekable()` is true.
- [ ] **Step 6: Build `Controls.qml`.**
  - Layout: a `ColumnLayout` with a full-width `Slider` on top and a `RowLayout` below it, holding a Play/Pause `Button` and a `Label { text: player.timeText }`.
  - Play/Pause button: its icon/text is "Play" when paused or when there's no file, and "Pause" otherwise. It's enabled only when `player.hasFile`.
  - Slider settings: `from: 0`, `to: Math.max(player.duration, 1)`, `enabled: player.seekable`.
  - Slider value: it follows `player.position` only while `!pressed`.
  - Dragging calls `onMoved: player.seek(value, false)`, rate-limited to one call per 100 ms by a `Timer`.
  - Releasing calls `onPressedChanged: if (!pressed) player.seek(value, true)`.
  - In `Main.qml`, place `Controls` below `videoArea`.
- [ ] **Step 7: Verify.** Run `./scripts/run.ps1 -File <an HDR file>`. Expected:
  - Clicking and dragging the seek bar both seek.
  - The time text updates.
  - Play/Pause toggles.
  - At EOF, Play restarts from the beginning.
  - Opening a `.txt` file through "All files" returns the UI to idle.
- [ ] **Step 8: Commit.** Use the message `Add playback state and windowed seek bar / play-pause controls`.
- [ ] **Step 9: STOP, owner checkpoint 2.** Ask the owner to try the windowed controls with the mouse, record the findings in `docs/prototype/checkpoints.md`, and wait for their go-ahead.

### Task 5: Full screen with the Qt hot-strip overlay (Checkpoint 3)

**Files:**
- Create: `qml/FsOverlay.qml`
- Modify: `src/bridge/player.rs`, `qml/Main.qml`

**Interfaces:**
- Consumes: `Controls.qml`, `MSG_TOGGLE_FS`, `MSG_EXIT_FS`, `MpvEvent::ClientMessage`.
- Produces: `Player.fullscreen`, `toggleFullscreen()`, `exitFullscreen()`.

- [ ] **Step 1: Write the failing test** in `src/playback.rs` (`fullscreen_message_mapping`). `fs_request(&["kinoteka-toggle-fullscreen"])` returns `Some(FsRequest::Toggle)`, the exit message returns `Some(FsRequest::Exit)`, and anything else returns `None`. Add `pub enum FsRequest { Toggle, Exit }` and `pub fn fs_request(args: &[String]) -> Option<FsRequest>`.
- [ ] **Step 2: Run** `cargo test --lib playback`. Expected: the test fails. Then implement `fs_request` and run it again until it passes.
- [ ] **Step 3: Implement full screen in the bridge.**
  - `ClientMessage` events go through `fs_request` to `toggleFullscreen`/`exitFullscreen`.
  - Whenever `fullscreen` changes, set mpv's `cursor-autohide` to `2000` in full screen and `no` when windowed.
  - Also handle the Qt-side shortcuts: in `Main.qml`, add `Shortcut { sequence: "F11" }` and `Shortcut { sequence: "Esc"; enabled: player.fullscreen }`, for when Qt has focus.
- [ ] **Step 4: Make `Main.qml` follow full screen.**
  - `visibility: player.fullscreen ? Window.FullScreen : Window.Windowed`. Remember the windowed geometry so leaving full screen restores it.
  - In full screen, the `menuBar` and `Controls` get `visible: !player.fullscreen`, so `videoArea` fills the window. The existing geometry handlers keep the HWND in sync.
- [ ] **Step 5: Build `FsOverlay.qml`.**
  - Window setup:
    - It's a `Window` with `flags: Qt.FramelessWindowHint | Qt.Tool | Qt.WindowStaysOnTopHint | Qt.WindowDoesNotAcceptFocus` and `transientParent: mainWindow`.
    - It's visible only when `player.fullscreen && !player.fsControlsOsc`.
    - Its `screen` is `mainWindow.screen`.
  - Geometry: `x`/`width` match the screen's `virtualX`/`width`, and `y = screen.virtualY + screen.height - height`.
  - Two states:
    - **strip:** height 12 and `color: "#01000000"`, which keeps alpha non-zero so Windows delivers hover events.
    - **expanded:** height equal to `Controls`' implicit height plus 16, `color: "#B0000000"`, with a `Controls { player: player }` inside.
  - Transitions:
    - A `HoverHandler` entering the window switches it to expanded.
    - Leaving the window, or 2000 ms without pointer movement while not over a control and not dragging the slider, switches it back to strip.
  - If 12 px with `#01` alpha doesn't receive hover, try the alpha at `#02`, or handle `WM_NCHITTEST` through `QAbstractNativeEventFilter`. Record whichever was needed.
- [ ] **Step 6: Verify.**
  - Run `./scripts/run.ps1 -File <an HDR file>`.
  - Check full-screen entry and exit with a double-click on the video, F11 and Esc.
  - Move the pointer to the bottom edge, then seek and pause from the overlay.
  - Expected: the overlay never hides behind the video, the cursor hides after about 2 s, and the same works with `-Screen 0`.
- [ ] **Step 7: Commit.** Use the message `Add full screen with Qt hot-strip overlay controls`.
- [ ] **Step 8: STOP, owner checkpoint 3.**
  - The owner checks:
    - Full-screen colours match mpv.net in full screen.
    - Nothing stutters or flickers when the overlay shows or hides.
    - The strip reacts reliably.
    - Both monitors work.
  - Optionally capture the PresentMon presentation mode with the overlay shown and hidden.
  - Record the findings and wait.

### Task 6: mpv OSC fallback variant (Checkpoint 4)

**Files:**
- Modify: `src/bridge/player.rs`

**Interfaces:**
- Consumes: `cli::options().fs_controls`, `Player.fullscreen`.

- [ ] **Step 1: Write the failing test** in `src/mpv/config.rs` (`osc_visibility_command`):
  - `osc_visibility_command(true)` returns `["script-message","osc-visibility","auto","no-osd"]`.
  - `osc_visibility_command(false)` returns `["script-message","osc-visibility","never","no-osd"]`.
- [ ] **Step 2: Run, implement, re-run.** `cargo test --lib config` fails, then passes once `osc_visibility_command` is implemented.
- [ ] **Step 3: Wire it up.**
  - In the `Osc` variant, every `fullscreen` change sends `osc_visibility_command(fullscreen)`.
  - The Qt overlay is already hidden by its `visible` binding.
  - Windowed mode keeps the Qt controls.
- [ ] **Step 4: Verify.** Run `./scripts/run.ps1 -FsControls osc -File <an HDR file>`. Expected:
  - The OSC appears in full screen when the mouse moves, seek and play/pause both work, and it never appears in windowed mode.
  - Double-click, F11 and Esc still work.
  - If the OSC doesn't load (no Lua), log it and report that as the result.
- [ ] **Step 5: Commit.** Use the message `Add mpv OSC full-screen controls variant`.
- [ ] **Step 6: STOP, owner checkpoint 4.** The owner repeats the checkpoint 3 checks with `-FsControls osc`. Record the findings and wait.

### Task 7: Decisions, brief fix, report

**Files:**
- Modify: `docs/architecture/decisions.md`, `docs/HDR_PLAYER_PROJECT.md`
- Create: `docs/prototype/windows-prototype-report.md` (and keep `docs/prototype/checkpoints.md`)

- [ ] **Step 1: Record the decision.** In `decisions.md`, replace the placeholder D-1 section with **D-1: UI toolkit** and add **D-1.1**: "The UI uses plain Qt Quick / Qt Quick Controls, not Kirigami, so it looks native on Windows and KDE (owner decision, 2026-11-29)."
- [ ] **Step 2: Fix the brief.** In `docs/HDR_PLAYER_PROJECT.md`, replace each mention of Kirigami with Qt Quick and add a note pointing to D-1.1. Verify with `rg -n Kirigami docs/HDR_PLAYER_PROJECT.md`. Expected: the only match is the D-1.1 note.
- [ ] **Step 3: Write the report** with the sections spec §9 requires:
  - A verdict table: rows for each criterion × mode × variant, and columns for the result (pass, fail or partial) and the evidence.
  - Per-checkpoint observations, including the owner's.
  - Problems and workarounds, e.g. the hot-strip alpha and the import-library route.
  - Both libmpv versions.
  - How the OSC differs from the spec §4 behaviour.
  - Implications for the Linux spike and the real UI.
- [ ] **Step 4: Commit.** Use the message `Record UI toolkit decision and Windows prototype report`.
