# Windows Fixes 01 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 21a of [the MVP index](2026-11-29-00-mvp-roadmap.md): fix the
six problems the owner found testing on Windows, and show the current file's
name in the title bar.

**Architecture:** On Windows, mpv's video window stops taking input: it stays
disabled (as libmpv leaves it) and Kinoteka's host window lets the mouse fall
through to the Qt window (`HTTRANSPARENT`), so Qt handles all input on both
platforms (D-3.1) and the mpv key bindings and `script-message`s go. The
other fixes are QML, against the FluentWinUI3 style's defaults, plus one new
`Player` property for the window title.

**Tech Stack:** as before (Rust + cxx-qt, Qt 6.12 Quick, libmpv, `windows`
crate).

**Spec:** `docs/prompts/windows-bugs-01.md` (the owner's report); the
behaviour it changes is in `docs/requirements/main-window.md` REQ-UI-001 to
003, which this plan updates, and D-3.1 in `docs/architecture/decisions.md`.

**Branch:** `windows-fixes` (never push to `master`).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply
  (fmt, Clippy `-D warnings`, `cargo test` on both platforms, one
  conventional commit per task, tests proving an AC start with its ID).
- Shortcuts are handled by Qt only, on both platforms; no mpv key bindings
  remain. Qt `Shortcut`s match by key, so any keyboard layout works.
- The volume slider is a plain slider: no tick marks.
- The track separator shows only when there is at least one track below it.
- The menu bar has no vertical padding on Windows.
- Window title: `{file name} — Kinoteka` (an em dash with spaces) for the
  current file (even one that failed to play), `Kinoteka` with none.
  _(Plan's call.)_
- Owner checks are run by the implementer on the platform they have and by
  the owner on the other; QML changes apply to Linux too.

## Root causes found while planning

- **Volume slider background:** `stepSize: 1` with `from: 0, to: 100` makes
  FluentWinUI3's `Slider.qml` draw 101 tick marks above and below the groove
  (`__isDiscrete`); KDE's style draws tick marks for a step too.
- **Menu bar padding:** FluentWinUI3's `MenuBar.qml` takes `topPadding` and
  `bottomPadding` from `Config.controls.toolbar`.
- **File menu on the other monitor (hypothesis, to confirm in Task 2):**
  FluentWinUI3's `Menu.qml` has negative insets for its shadow
  (`leftInset: -__config.background.leftShadow`), so the File menu's popup
  window starts a few pixels left of the window's left edge. Snapped left,
  that edge is the screen's edge, the popup window's top-left falls on
  another screen (or none), and Qt places the popup on that screen. Other
  menus start further right; snapped right nothing crosses an edge.
- **Video can be dragged:** `VideoHost::enable_children` re-enables mpv's
  window, so mpv gets the mouse and its `window-dragging` moves its child
  window inside the host. Task 1 removes the cause.

## Review Focus

- **A click on the video, then Space / Ctrl+O / Alt+Enter on Windows**:
  keys now reach Qt's `Shortcut`s, never mpv → Task 1 step 7.
- **A non-standard Cyrillic layout** (Windows' "Russian - Mnemonic", or
  Ukrainian): Ctrl+O on the key marked `O` opens the dialog → Task 1 step 7.
- **Double-click and cursor hiding over the video on Windows**, now Qt's
  `TapHandler` and `MouseArea` instead of mpv's: double-click toggles full
  screen once; in full screen the cursor hides after 2 s and comes back on
  movement → Task 1 step 7.
- **The File menu with the window snapped left, maximised, or on a monitor
  with a different scale**, and Recent files' submenu near the right edge:
  every menu opens on the window's own monitor, next to its entry → Task 2
  step 5.
- **A title for a file name with `&`, Cyrillic, or after Next /
  auto-advance / a failed file** → Task 4 steps 1 and 6.

---

### Task 1: Windows input through Qt

**Files:**

- Modify: `src/video_host.rs`, `src/mpv/config.rs`, `src/playback.rs`,
  `src/bridge/player.rs`, `qml/Main.qml`,
  `docs/requirements/main-window.md` (REQ-UI-003),
  `docs/architecture/decisions.md` (D-3.1),
  `docs/superpowers/plans/2026-11-29-00-mvp-roadmap.md`

**Interfaces:**

- Produces: nothing new. Removes `VideoHost::enable_children`,
  `mpv_keybindings`, `MSG_TOGGLE_FS`, `MSG_EXIT_FS`, `MSG_TOGGLE_PAUSE`,
  `MSG_OPEN`, `UiRequest`, `ui_request`, and the `openRequested` signal.
  `MpvEvent::ClientMessage` stays in `src/mpv/handle.rs`; the player ignores
  it.

- [ ] **Step 1: Write the failing tests.**
  - In `src/video_host.rs`, replace `enable_children_re_enables_mpv_window`
    with `ac_ui_003_2_mouse_falls_through_to_qt`: create a top-level
    `STATIC` window and a `VideoHost` in it, then
    `SendMessageW(host, WM_NCHITTEST, …)` returns `HTTRANSPARENT` (`-1`).
  - In `src/mpv/config.rs`: `windows_options` expects
    `[("vo","gpu-next"), ("target-colorspace-hint","yes"),
    ("keep-open","yes"), ("input-default-bindings","no"),
    ("cursor-autohide","no"), ("osc","no")]`; new test
    `pinned_after_init_turns_off_vo_keyboard` asserts
    `("input-vo-keyboard","no")` is in `pinned_after_init()` on every
    platform; `guarded_options(&mpv_options())` contains `cursor-autohide`
    (it is no longer changed at run time). Delete `keybindings`.
  - In `src/playback.rs`, delete `ui_message_mapping`.
- [ ] **Step 2: Run them and see them fail** — `cargo test` (Windows).
  Expected: the hit-test and options tests fail.
- [ ] **Step 3: Implement.**
  - `wnd_proc` returns `LRESULT(HTTRANSPARENT as isize)` for
    `WM_NCHITTEST`, else `DefWindowProcW`. Mouse input over the video
    (mpv's disabled window passes it to the host) then goes to the Qt window
    on the same thread. Delete `enable_children` and its call on
    `VideoReconfig` in `player.rs`.
  - `mpv_options()` (Windows) drops `input-vo-keyboard`;
    `pinned_after_init()` pushes `("input-vo-keyboard","no")` on every
    platform. `SET_AT_RUNTIME` becomes empty (keep the constant and its use
    only if Clippy is happy with an empty slice; else delete both);
    `apply_fullscreen` no longer sets `cursor-autohide`.
  - Delete `mpv_keybindings`, the `keybind` loop in `attach_video`, the
    `MSG_*` constants, `UiRequest`, `ui_request`, the `ClientMessage` arm in
    `handle_event` (a `ClientMessage` is ignored like `Log`), and the
    `open_requested` signal.
  - `Main.qml`: delete the `Connections { function onOpenRequested() }`
    block. Rewrite the comments that say mpv handles input on Windows (the
    `TapHandler` one, the shortcuts block): Qt handles all input over the
    video on both platforms.
- [ ] **Step 4: Run them and see them pass** — `cargo test`; `cargo clippy
  --all-targets -- -D warnings`.
- [ ] **Step 5: Update the documents.**
  - REQ-UI-003: replace the paragraph from "On Linux, Qt handles…" to
    "_(My call.)_" with: Qt handles all keyboard and mouse input on both
    platforms, the video included (D-3.1); mpv's video window takes no input.
    AC-UI-003.2 becomes "On Windows, each shortcut also works after a click
    on the video, and a press and drag on the video does nothing."
    AC-UI-003.7 becomes "Shortcuts work with any keyboard layout active:
    Ctrl+O is the key marked `O` on a Russian (standard or Mnemonic) or any
    other layout." Add "(Owner report, 2026-11-30.)".
  - D-3.1: Windows now does the same; drop "the real app should move
    Windows…", add "(Done in plan 21a, 2026-11-30.)".
  - Index: add row `21a | [Windows fixes 01](2026-11-30-21a-windows-fixes.md)
    | windows-fixes | Windows input through Qt, menu and slider fixes, file
    name in the title | 21 | In progress` under Part D.
- [ ] **Step 6: Build and run** — `. ./scripts/dev-env.ps1;
  ./scripts/run.ps1 <a video>`. Expected: starts and plays.
- [ ] **Step 7: Check by hand (Windows).** With a file playing: click the
  video, then Space, Ctrl+O, Alt+Enter, F11, Esc — each acts once.
  Double-click the video — full screen toggles once. Press and drag on the
  video — nothing moves. In full screen, the cursor hides after 2 s still
  and returns on movement, never over the expanded controls. Add the
  "Russian - Mnemonic" layout in Windows settings, switch to it, Ctrl+O —
  the dialog opens. Linux (owner): the same list still passes.
- [ ] **Step 8: Commit** — `fix: Windows input through Qt`

---

### Task 2: Menus

**Files:**

- Modify: `qml/PopupMenu.qml`, `qml/Main.qml`,
  `docs/requirements/main-window.md` (AC-UI-001.2, AC-UI-001.5)

**Interfaces:** none.

- [ ] **Step 1: Confirm the File menu's cause.** Temporarily log in
  `PopupMenu.onOpened`: `title`, `leftInset`, and the popup's global
  rectangle (`parent.mapToGlobal(x, y)`), plus `mainWindow.x`/`screen.name`.
  Run, snap the window left on each monitor, open File and Play. Expected:
  File's global x minus its shadow is left of the screen's `virtualX`;
  Play's is not. If that's not what the log shows, stop and use
  superpowers:systematic-debugging before step 2.
- [ ] **Step 2: Fix it in `PopupMenu.qml`.** In `onAboutToShow`, when the
  popup's left edge including the shadow (global x + `leftInset`, which is
  negative) is left of `parent.Window.window.screen.virtualX`, add the
  difference to `x`. If Qt places the window before `aboutToShow` takes
  effect (step 5 still fails), fall back to `leftInset: 0` for a menu whose
  `parent` is a `MenuBarItem` (only the left shadow goes). Remove the
  temporary logging. Leave a comment naming the cause.
- [ ] **Step 3: No padding round the menu bar.** In `Main.qml`'s
  `MenuBar`: `topPadding: 0` and `bottomPadding: 0`, with a comment that
  FluentWinUI3 takes them from its toolbar config.
- [ ] **Step 4: Separator only above tracks.** The two `MenuSeparator`s in
  Audio track / Subtitle track get `visible: !mpvPlayer.tracksLoading &&
  mpvPlayer.audioTracks.length > 0` (respectively `subtitleTracks`); the
  `height` binding stays. The `insertItem(index + 3, …)` offsets don't
  change: the separator stays in the menu, hidden.
- [ ] **Step 5: Check by hand (Windows).** Snap the window left on each
  monitor, then right, then maximise it, and with two monitors at different
  scales: File, Play, Help, Recent files and the track submenus each open on
  the window's monitor beside their entry. The menu bar is as tall as
  Notepad's. A file with no subtitles: Subtitle track shows No subtitles
  with no separator under it; a file with tracks shows the separator; while
  loading, only Loading tracks shows. Linux (owner): menus and separators
  look as before, apart from the separator rule.
- [ ] **Step 6: Update the documents.** AC-UI-001.2 adds: "Each opens on
  the main window's monitor, also when the window is snapped to a screen
  edge or maximised." AC-UI-001.5 adds: "The separator under No audio / No
  subtitles shows only when tracks follow it." REQ-UI-001 adds: "The menu
  bar has no padding above or below it." Each with "(Owner report,
  2026-11-30.)".
- [ ] **Step 7: Commit** — `fix: menu placement, menu bar padding, track
  separator`

---

### Task 3: A plain volume slider

**Files:**

- Modify: `src/playback.rs`, `qml/Controls.qml`,
  `docs/requirements/main-window.md` (AC-UI-002.5)

**Interfaces:**

- Changes: `volume_command(v: f64) -> Vec<String>` rounds to a whole number
  after clamping (the slider no longer steps by 1).

- [ ] **Step 1: Write the failing test** in `src/playback.rs`:
  `volume_command_rounds_to_whole_numbers` — `volume_command(40.4)` ==
  `["set","volume","40"]`, `volume_command(40.6)` == `["set","volume","41"]`,
  `volume_command(99.7)` == `["set","volume","100"]`.
- [ ] **Step 2: Run it and see it fail** — `cargo test
  volume_command_rounds`. Expected: FAIL (`40.4`).
- [ ] **Step 3: Implement**: `slider_volume(v).round()` in
  `volume_command`; delete `stepSize: 1` from `volumeSlider` in
  `Controls.qml`.
- [ ] **Step 4: Run it and see it pass** — same command, then `cargo test`.
- [ ] **Step 5: Check by hand** in light and dark themes on Windows (owner
  on Linux/KDE): the slider is groove, filled track and handle, with no
  marks; dragging changes the volume; the full-screen controls' slider looks
  the same. Add to AC-UI-002.5: "The volume slider is a plain slider, with
  no tick marks. (Owner report, 2026-11-30.)"
- [ ] **Step 6: Commit** — `fix: plain volume slider`

---

### Task 4: The file name in the title bar

**Files:**

- Modify: `src/messages.rs`, `src/bridge/player.rs`, `qml/Main.qml`,
  `docs/requirements/main-window.md` (new REQ-UI-006),
  `docs/superpowers/plans/2026-11-29-00-mvp-roadmap.md`

**Interfaces:**

- Produces: `pub fn window_title(current: Option<&Path>) -> String` in
  `src/messages.rs` (uses the module's existing `name(path)`); `Player`
  property `#[qproperty(QString, window_title, READ, NOTIFY)]` (QML
  `windowTitle`), initially `Kinoteka`.

- [ ] **Step 1: Write the failing tests** in `src/messages.rs`:
  - `ac_ui_006_1_title_with_file`: `window_title(Some(Path::new(dir/"Show
    S01E02.mkv")))` == `"Show S01E02.mkv — Kinoteka"`; with
    `"Кино & Co.mkv"` == `"Кино & Co.mkv — Kinoteka"`.
  - `ac_ui_006_1_title_without_file`: `window_title(None)` == `"Kinoteka"`.
- [ ] **Step 2: Run them and see them fail** — `cargo test ac_ui_006`.
  Expected: FAIL, `window_title` not found.
- [ ] **Step 3: Implement** `window_title`, the property, and a private
  `set_current_path(self: Pin<&mut Self>, path: PathBuf)` in `player.rs`
  that sets `current_path` and, if the title changed, `window_title` and its
  signal; use it at both places that set `current_path` (`open_path`,
  `mpv_opened`). `Main.qml`: `title: mpvPlayer.windowTitle`.
- [ ] **Step 4: Run them and see them pass** — `cargo test`; `cargo clippy
  --all-targets -- -D warnings`; `cargo fmt --check`.
- [ ] **Step 5: Add REQ-UI-006 "Window title"** to `main-window.md`: the
  title is `{file name} — Kinoteka` for the current file (glossary), and
  `Kinoteka` with no file; the name shows as it is. AC-UI-006.1: the title
  follows the current file when it is opened by any route (Open, Recent
  files, Previous/Next, auto-advance, the command line), also when it can't
  be played. "(Owner request, 2026-11-30.)" Update the file's intro list of
  what it covers.
- [ ] **Step 6: Check by hand**: open a file — its name shows in the title
  bar and the taskbar; Next and auto-advance change it; a file that fails to
  play keeps its name in the title; start with no file — `Kinoteka`.
- [ ] **Step 7: Finish** — set row 21a to **Done** in the index; run the
  index's "Verifying" list on Windows (CI covers Linux); commit
  `feat: current file name in the title bar`.
