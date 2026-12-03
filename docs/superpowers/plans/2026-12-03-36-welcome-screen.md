# Welcome Screen Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Until the first file loads without an error, the video area shows a
themed welcome screen (icon, Welcome, Open file… / Open URL…, scrollable
Recent files) instead of a black native video window.

**Architecture:** `PlaybackState` gains a one-way `played` flag, set by the
first `FileLoaded` that counts. The `Player` bridge exposes it to QML as
`welcome` (true until then) and, when it flips, shows the native video
window, which is now created hidden (Windows host HWND without `WS_VISIBLE`;
Linux surface without the `setVisible(true)` at creation). A new
`qml/WelcomeScreen.qml` fills `videoArea` while `welcome` is true.

**Tech Stack:** Rust 2024, cxx-qt 0.10, QML (Qt 6.11, Qt Quick Controls),
C++ (`cpp/video_surface.cpp`), Win32 via the `windows` crate.

**Spec:** `docs/superpowers/specs/2026-12-03-welcome-screen-design.md`

## Global Constraints

- The welcome screen shows from start until the first file **loads without
  an error** (`FileLoaded` of `LoadKind::Requested` or `LoadKind::Own`, not
  `Superseded`); failed opens keep it; once gone it never returns until
  restart.
- Background: `palette.window` (theme), never black, while the welcome
  screen shows.
- No native video window is visible while the welcome screen shows.
- The control bar and menu bar are unchanged; the control bar stays visible
  and disabled.
- Texts, exactly: heading `Welcome`; buttons `Open file…` and `Open URL…`;
  list title `Recent files`; empty-list hint `Or drop a video file here`.
- Recent list: the whole `mpvPlayer.recentFiles` (up to 20), 10 rows
  visible, scrolls; each row the file name, the folder below it, smaller and
  dimmer; both `Text.PlainText`, elided.
- Nothing on the welcome screen takes keyboard focus (`focusPolicy:
  Qt.NoFocus`), like the control bar (REQ-UI-002).
- Icon: `qrc:/kinoteka/icon-256.png` (already embedded by `build.rs`
  `app_icons()`), shown at 128 px.
- Requirement IDs: new **REQ-UI-009: Welcome screen**, AC-UI-009.1–009.6 as
  drafted in Task 5. Rust tests that prove an AC are named `ac_ui_009_N_…`.
- Work on a branch `feat/welcome-screen`. Never commit to `master`. Commit
  messages follow the repo's style (`feat(ui): …`, `docs: …`) and end with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Before each commit, the PR checks pass locally: `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`.
- Never delete files with `rm`; move them aside and list leftovers for the
  owner.

## Review Focus

1. A recent file deleted from disk, clicked on the welcome screen → the
   error from AC-PLAY-008.2 shows and the welcome screen stays (Task 1 test
   `ac_ui_009_4_failed_open_keeps_welcome`; Task 4 checks it by hand).
2. Clicking a recent row reorders `recentFiles` under the click → the row's
   handler must defer like the menu does (`Qt.callLater(() =>
   mpvPlayer.openRecent(i))`), or the wrong file opens (Task 3).
3. File → Recent files → Clear list while the welcome screen shows → the
   list is replaced by the hint at once, not after a restart (Task 3, the
   list binds to `mpvPlayer.recentFiles`; Task 4 checks it).
4. A short window (the 640 px minimum width, a few hundred px of video
   area) → the list shows fewer rows and still scrolls; the icon, heading
   and buttons never overlap it or get clipped above (Task 3).
5. File names with `&`, `<i>` or very long paths → shown as they are,
   elided, never markup (Task 3, plain text as in `RecentFileItem.qml`).

---

### Task 1: `played` flag and the Player's `welcome` property

**Files:**
- Modify: `src/playback.rs` (struct `PlaybackState`, `apply`, tests)
- Modify: `src/bridge/player.rs` (qproperty block near line 40, struct
  defaults near line 298, `handle_event` near line 1077)

**Interfaces:**
- Produces: `PlaybackState::played: bool` (pub, default `false`; set to
  `true` in the `LoadKind::Requested` and `LoadKind::Own` arms of
  `MpvEvent::FileLoaded`, never cleared).
- Produces: QML property `mpvPlayer.welcome: bool` (qproperty
  `welcome`, READ + NOTIFY, initial `true`), set to `!state.played` in
  `handle_event`. Task 2 hooks the native show onto its true→false change.

- [ ] **Step 1: Branch and commit the spec and plan**

```bash
git switch -c feat/welcome-screen
git add docs/superpowers/specs/2026-12-03-welcome-screen-design.md docs/superpowers/plans/2026-12-03-36-welcome-screen.md
git commit -m "docs: welcome screen design and plan"
```

- [ ] **Step 2: Write the failing tests in `src/playback.rs`'s test module**

```rust
/// A file that fails to load leaves the welcome screen (AC-UI-009.4).
#[test]
fn ac_ui_009_4_failed_open_keeps_welcome() {
    let mut s = PlaybackState::default();
    s.start_loading(Some(1));
    s.apply(&MpvEvent::StartFile { entry: 1 });
    s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()), entry: 1 });
    assert!(!s.played);
}

/// The first file that loads ends the welcome screen for good, also when a
/// later file fails or is closed (AC-UI-009.5).
#[test]
fn ac_ui_009_5_first_load_ends_welcome_for_good() {
    let mut s = PlaybackState::default();
    assert!(!s.played);
    s.start_loading(Some(1));
    s.apply(&MpvEvent::StartFile { entry: 1 });
    s.apply(&MpvEvent::FileLoaded);
    assert!(s.played);
    s.start_loading(Some(2));
    s.apply(&MpvEvent::StartFile { entry: 2 });
    s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
    s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()), entry: 2 });
    assert!(s.played);
}

/// A file asked for before the last one, loaded on the way, is not "the
/// first file loaded" (LoadKind::Superseded).
#[test]
fn superseded_load_does_not_end_welcome() {
    let mut s = PlaybackState::default();
    s.start_loading(Some(1));
    s.start_loading(Some(2));
    s.apply(&MpvEvent::StartFile { entry: 1 });
    s.apply(&MpvEvent::FileLoaded);
    assert!(!s.played);
}
```

- [ ] **Step 3: Run them to verify they fail**

Run: `cargo test --lib playback::tests::ac_ui_009 playback::tests::superseded_load_does_not_end_welcome`
Expected: compile error, `no field 'played'`.

- [ ] **Step 4: Add `pub played: bool` to `PlaybackState`** with a doc
  comment (`A file has loaded since start: the welcome screen is gone for
  good (REQ-UI-009).`) and set it in the two arms named above.

- [ ] **Step 5: Run the tests**

Run: `cargo test --lib playback`
Expected: all pass, the three new ones included.

- [ ] **Step 6: Add the `welcome` qproperty to `Player`**: field
  `welcome: bool` initialised to `true`; in `handle_event`, next to
  `set_has_file`, `self.as_mut().set_welcome(!s.played);`.

- [ ] **Step 7: PR checks and commit**

Run the three commands from Global Constraints; expected: clean.

```bash
git add src/playback.rs src/bridge/player.rs
git commit -m "feat(ui): Player.welcome until the first file loads"
```

### Task 2: Native video window hidden until the first load

**Files:**
- Modify: `src/video_host.rs` (Windows: create without `WS_VISIBLE`, add
  `show`, test)
- Modify: `cpp/video_surface.cpp`, `cpp/video_surface.h` (Linux: drop
  `setVisible(true)` from `kinoteka_video_create`, add `kinoteka_video_show`)
- Modify: `src/bridge/video.rs` (cxx declaration)
- Modify: `src/bridge/player.rs` (`handle_event`: show on the
  true→false change of `welcome`)

**Interfaces:**
- Consumes: `PlaybackState::played`, `Player.welcome` (Task 1).
- Produces: `VideoHost::show(&self)` (Windows, `ShowWindow(hwnd,
  SW_SHOWNA)`); `fn kinoteka_video_show(s: Pin<&mut KinotekaVideoSurface>)`
  (Linux, `s.setVisible(true)`); a private
  `fn show_video(self: Pin<&mut Player>)` in `player.rs` calling whichever
  exists.

- [ ] **Step 1: Write the failing Windows test in `src/video_host.rs`**

```rust
/// The video host is hidden until the first file loads (AC-UI-009.1).
#[test]
fn ac_ui_009_1_host_starts_hidden() {
    // A top-level STATIC window as in ac_ui_003_2, then:
    let host = VideoHost::new(top.0 as u64).unwrap();
    assert!(!IsWindowVisible(HWND(host.hwnd() as *mut _)).as_bool());
    host.show();
    // The parent is never shown, so check the style bit, not IsWindowVisible.
    let style = GetWindowLongW(HWND(host.hwnd() as *mut _), GWL_STYLE) as u32;
    assert!(style & WS_VISIBLE.0 != 0);
}
```

This runs on the PR checks' Windows runner; locally on Linux it is
compiled out.

- [ ] **Step 2: Windows**: remove `WS_VISIBLE` from `CreateWindowExW`'s
  style, add `pub fn show(&self)`. `set_rect`'s `SetWindowPos` without
  `SWP_SHOWWINDOW` keeps a hidden window hidden, so the geometry is right
  when it appears.

- [ ] **Step 3: Linux**: in `kinoteka_video_create`, remove
  `surface->setVisible(true)`, so `start()` runs with no `wl_surface`.
  `watchSurface()` already connects `surfaceCreated`, and
  `VideoRenderer::render` returns early on `EGL_NO_SURFACE`, so the first
  show hands the surface to the render thread. Add
  `kinoteka_video_show` (header, `.cpp`, `src/bridge/video.rs`), with a
  comment that the surface stays hidden until the first file loads
  (REQ-UI-009). Also check that `updateSize()` and `updateDisplayFps()` in
  `start()` cope with a hidden window; if `updateSize` needs the surface,
  call it again from the show.

- [ ] **Step 4: Player**: in `handle_event`, read the old `welcome` before
  `set_welcome`; on true→false call `show_video()`.

- [ ] **Step 5: Run on Linux with a file and without**

Run: `scripts/run.sh --quit-after=8 <a video file>`
Expected, with `KINOTEKA_DEBUG=1` set: video plays; the log line
`kinoteka: video wl_surface` appears only after the file loads; no EGL
errors.
Run: `scripts/run.sh --quit-after=4`
Expected: no video window; the area is still the black `Rectangle` (the
panel comes in Task 3), and the window closes cleanly (no hang in
`setSurface(nullptr)` at shutdown with no surface ever made).

- [ ] **Step 6: PR checks and commit**

```bash
git add src/video_host.rs cpp/video_surface.cpp cpp/video_surface.h src/bridge/video.rs src/bridge/player.rs
git commit -m "feat(ui): video window hidden until the first file loads"
```

### Task 3: `WelcomeScreen.qml` in the video area

**Files:**
- Create: `qml/WelcomeScreen.qml`
- Modify: `build.rs` (add `"qml/WelcomeScreen.qml"` to `qml_files`)
- Modify: `qml/Main.qml` (`videoArea`)

**Interfaces:**
- Consumes: `mpvPlayer.welcome`, `mpvPlayer.recentFiles`,
  `mpvPlayer.openRecent(int)` (existing), `fileDialog.open()`,
  `openUrlDialog.open()` (existing ids in `Main.qml`).
- Produces: `WelcomeScreen { required property var player; signal
  openFileRequested(); signal openUrlRequested() }`; `Main.qml` connects
  the signals to `fileDialog.open()` / `openUrlDialog.open()`.

- [ ] **Step 1: Build `WelcomeScreen.qml`** as an `Item` filling its parent
  with a `Rectangle` of `palette.window`, and a centred `ColumnLayout`:
  - `Image` `qrc:/kinoteka/icon-256.png`, 128×128, `sourceSize` 256;
  - `Label` `Welcome`, heading size (`font.pixelSize` about 2× the
    default, bold);
  - `RowLayout` with two `Button`s `Open file…`, `Open URL…`, both
    `focusPolicy: Qt.NoFocus`, emitting the two signals;
  - `Label` `Recent files` and a `ListView` (`clip: true`,
    `ScrollBar.vertical: ScrollBar {}`, `boundsBehavior:
    Flickable.StopAtBounds`), `model: player.recentFiles`. Height: 10 rows,
    capped by the space left (`Layout.preferredHeight: Math.min(10 *
    rowHeight, available)`, `Layout.fillHeight` within a column whose
    `Layout.maximumHeight` is the parent's height minus margins), so a short
    window shows fewer rows (Review Focus 4);
  - a `Label` `Or drop a video file here` in place of the list, title
    included, when `player.recentFiles.length === 0` (dimmer, like the
    folder line);
  - the column's width: `Math.min(parent.width - 2 * margin, 560)`.
- [ ] **Step 2: The row delegate** (inline component in
  `WelcomeScreen.qml`): an `ItemDelegate` (`focusPolicy: Qt.NoFocus`,
  `width: ListView.view.width`) whose `contentItem` is a `ColumnLayout` of
  two `Label`s, both `textFormat: Text.PlainText`, `elide:
  Text.ElideRight`: the file name (split as `RecentFileItem.qml` does, `\`
  only on Windows) and the folder (the path without its last part, smaller
  `font.pointSize` and `opacity` about 0.7). `onClicked`: `const i = index;
  Qt.callLater(() => player.openRecent(i))` (Review Focus 2). Full path as
  a `ToolTip` after 500 ms, plain text, like the menu entry.
- [ ] **Step 3: Wire it into `Main.qml`'s `videoArea`**:
  - `color: mpvPlayer.welcome ? palette.window : "black"`;
  - a `Loader` (`anchors.fill: parent`, `active: mpvPlayer.welcome`) of
    `WelcomeScreen`, declared after the `TapHandler` and before the
    `DropArea`, so the drop still reaches `DropArea` (it covers the whole
    area, welcome or not);
  - the `TapHandler` gets `enabled: !mpvPlayer.welcome` (no play/pause or
    full-screen toggle from clicks on the welcome screen; F11 and
    Alt+Enter still work).
- [ ] **Step 4: Register it in `build.rs`** and build:
  `cargo build`. Expected: no QML warnings in the run log about
  `WelcomeScreen` (unknown type, binding loops).
- [ ] **Step 5: Smoke run**

Run: `scripts/run.sh --quit-after=6`
Expected: the welcome screen on the theme background; then with a file
argument, the screen gives way to the video once it loads.

- [ ] **Step 6: PR checks and commit**

```bash
git add qml/WelcomeScreen.qml qml/Main.qml build.rs
git commit -m "feat(ui): welcome screen until the first file loads"
```

### Task 4: CHECKPOINT — the owner reviews the UI

Stop here. No docs work until the owner is happy with the look.

- [ ] **Step 1: Launch the app for the owner** in the background, no
  `--quit-after`: `scripts/run.sh` (debug build; the KWin rule puts it on
  the secondary monitor). Tell the owner it is running and what to try:
  - the welcome screen with their real Recent files (scrolling past 10);
  - Open file… and Open URL… from the buttons;
  - a missing recent file → error, welcome screen stays (Review Focus 1);
  - File → Recent files → Clear list → the hint (Review Focus 3);
  - resizing the window small (Review Focus 4);
  - dropping a file on the welcome screen;
  - opening a file → the video replaces the screen, and stays even after
    a later failed open.
- [ ] **Step 2: Wait for the owner's feedback.** Apply each UI change in
  `qml/WelcomeScreen.qml` / `qml/Main.qml`, relaunch, and repeat until the
  owner says the UI is done. Commit each round
  (`fix(ui): welcome screen …`) after the PR checks pass. Record any change
  that contradicts the spec in the spec's **Decided** section as the
  owner's.

### Task 5: Requirements, glossary and MVP status

**Files:**
- Modify: `docs/requirements/main-window.md` (new REQ-UI-009 after
  REQ-UI-008; AC-UI-005.4; REQ-UI-007)
- Modify: `docs/product/glossary.md` (Main window group)
- Modify: `docs/product/mvp.md` (§3 Main window and its status)

- [ ] **Step 1: Write REQ-UI-009: Welcome screen** in the file's style (a
  description, then **Acceptance criteria**), reflecting the UI as approved
  at the checkpoint. Draft ACs, tests already named after them:
  - **AC-UI-009.1** At start, the video area shows the welcome screen on the
    theme's window background; no video window is shown.
  - **AC-UI-009.2** Its Open file… and Open URL… buttons do what the File
    menu entries do.
  - **AC-UI-009.3** It lists all of Recent files, newest first: file name,
    folder below it, plain text; 10 rows show and the rest scroll; a click
    opens the file as the menu entry does; with no recent files the hint
    `Or drop a video file here` shows instead.
  - **AC-UI-009.4** A file that fails to open, by any route, shows the error
    (REQ-PLAY-008) and leaves the welcome screen.
  - **AC-UI-009.5** The first file that loads hides the welcome screen until
    Kinoteka restarts, also when that file came from the command line.
  - **AC-UI-009.6** A file dropped on it opens as on the video (REQ-UI-007);
    a click or double-click on it neither plays nor toggles full screen;
    none of it takes keyboard focus.

  Mark the calls from the spec's **My calls** with _(My call.)_.
- [ ] **Step 2: Update AC-UI-005.4** (no file → "starts with the welcome
  screen (REQ-UI-009) and no file open") and REQ-UI-007's drop target (the
  video **or the welcome screen**).
- [ ] **Step 3: Glossary**: add **Welcome screen** to the Main window group
  after **Control bar**: "The panel the video area shows from start until
  the first file loads: the app icon, Open file… and Open URL…, and Recent
  files (REQ-UI-009). _Avoid_ start page, splash screen, home screen."
- [ ] **Step 4: MVP**: add the welcome screen to §3 Main window, and append
  `Welcome screen (plan 36)` to the status table's row
  `| 3. Main window |` the way Open URL (plan 35) was recorded there.
- [ ] **Step 5: Commit**

```bash
git add docs/requirements/main-window.md docs/product/glossary.md docs/product/mvp.md
git commit -m "docs: welcome screen requirements and glossary"
```
