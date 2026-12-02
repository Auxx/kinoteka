# MVP Additions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add four things the MVP missed: saved audio and subtitle tracks per
file, a click on the video to play or pause, opening a file by dropping it on
the video, and a check that every package registers Kinoteka for "Open with".

**Architecture:** The saved tracks sit next to the saved position in each
Recent files entry in `state.json`. They are saved whenever the position is
and restored when mpv reports `file-loaded`, by switching `aid`/`sid` to the
saved track ids if the file still has those tracks. The click and the drop are
QML on `videoArea` (Qt handles all input over the video, D-3.1). The drop
passes the URLs to Rust, which picks one file and opens it through
`open_path`, the same route as File → Open…. The "Open with" check adds the
missing desktop-file test and an owner check of each installed package.

**Tech Stack:** Rust (cxx-qt bridge), QML (Qt 6 Quick), libmpv, serde_json,
NSIS, MSIX, freedesktop `.desktop`.

**Spec:** `docs/requirements/playback.md` (REQ-PLAY-004, REQ-PLAY-006),
`docs/requirements/main-window.md` (REQ-UI-003, new REQ-UI-007),
`docs/requirements/packages.md` (AC-PKG-001.4). Task 1 writes the changes;
the owner approves them before Task 2 starts.

## Global Constraints

- Work on a branch (`feat/mvp-additions`) and merge through a pull request;
  nothing is pushed to `master` directly.
- PR checks must pass: `cargo fmt --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask
  check-version`, `cargo xtask check-pins`.
- Use the glossary's terms in code comments, docs and UI text (saved
  position, current file, folder list, track, Recent files, full-screen
  controls). New term from Task 1: **saved tracks**.
- Every change that implements part of the MVP updates "Implementation
  status" in `docs/product/mvp.md` in the same commit.
- Commit messages end with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. A `state.json` whose saved track has an unexpected value (`"audio": "x"`,
   `"audio": -1`, hand-edited or written by a later version) must load with
   that field empty, not be renamed to `state.json.bad` with every Recent
   file lost. Test in Task 2.
2. A saved track id the file no longer has (the file was re-muxed, an
   external `.srt` next to it was deleted) must leave mpv's own pick for that
   kind, never silence the audio or hide subtitles by selecting a missing id.
   Test in Task 2.
3. A double-click on the video must leave playing/paused as it was while it
   toggles full screen; the click that closes an open menu must not play or
   pause. Owner check in Task 3.
4. A drop of a folder, of a link dragged from a browser, or of several files
   at once must do something predictable: folders and non-local URLs are
   skipped, several files give one file. Tests in Task 4.
5. In the Flatpak, a file dropped from Dolphin must arrive as its real host
   path, not a document-portal path (`/run/user/<uid>/doc/…`); otherwise the
   folder list is empty and Previous/Next are disabled. Owner check in
   Task 4.

---

### Task 1: Requirements

The owner reviews this task's diff before any code is written.

**Files:**
- Modify: `docs/requirements/playback.md` (intro's list of routes,
  REQ-PLAY-004, REQ-PLAY-006)
- Modify: `docs/requirements/main-window.md` (REQ-UI-003, new REQ-UI-007)
- Modify: `docs/requirements/packages.md` (AC-PKG-001.4)
- Modify: `docs/product/mvp.md` (area 2 Tracks, area 3 Keyboard and mouse,
  Out of scope table, Implementation status)
- Modify: `docs/product/vision.md:96` (remove the line from the "later" list)
- Modify: `docs/product/glossary.md` (add **Saved tracks** under Playback)

- [ ] **Step 1: Playback.** In the intro, add "a file dropped on the video
  (REQ-UI-007)" to the routes a file is opened by. In REQ-PLAY-006, replace
  "A choice is not remembered for the next file. _(My call.)_" with: each
  file's audio and subtitle track are saved with its position (REQ-PLAY-004)
  and restored when it is opened again by any route; a file with no saved
  tracks starts with mpv's pick. Replace AC-PLAY-006.6 and add:
  - **AC-PLAY-006.6** A file with no saved tracks starts with the tracks mpv
    picks with `mpv.conf` applied; a choice made in one file never carries
    over to another file.
  - **AC-PLAY-006.7** The active audio track and subtitle track, No audio and
    No subtitles included, are saved whenever the file's position is saved
    (AC-PLAY-004.2). They are kept when the file is finished (its position is
    cleared, its tracks are not), and dropped with its Recent files entry
    (AC-PLAY-004.5). _(My call.)_
  - **AC-PLAY-006.8** Opened again by any route, the file plays with its
    saved tracks from the start, and the Play menu marks them.
  - **AC-PLAY-006.9** A saved track the file no longer has (by mpv's track
    id) is not restored: that kind starts with mpv's pick; the other kind is
    still restored. A secondary subtitle (`secondary-sid`) is not saved.
    _(My call.)_
  - **AC-PLAY-006.10** A `state.json` written before this change loads with
    no saved tracks; a saved track value Kinoteka can't read is dropped
    without affecting the rest of the state (not AC-PLAY-004.7's
    `state.json.bad`). _(My call.)_
- [ ] **Step 2: Main window, click.** Add the row `| Click | Play/Pause (on
  the video) |` to the REQ-UI-003 table, above Double-click, and:
  - **AC-UI-003.9** A left click on the video plays or pauses, as Space does,
    in the window and in full screen; with no file it does nothing. Each
    click of a double-click plays or pauses, so a double-click toggles full
    screen and leaves playing or paused as it was. A press and drag, a right
    or middle click, a click on the control bar or the full-screen controls,
    and a click that closes an open menu don't play or pause. _(My call.)_
- [ ] **Step 3: Main window, drop.** Add REQ-UI-007 "Drag and drop": a file
  dropped on the video is opened as by File → Open…. Acceptance criteria:
  - **AC-UI-007.1** A local file dropped on the video, in the window or in
    full screen, is opened through the same route as File → Open…: it
    resumes, goes to the top of Recent files, sets the title, and shows the
    error if it can't be played (REQ-PLAY-008). The main window is brought
    forward. _(My call.)_
  - **AC-UI-007.2** Of several dropped items, the video files (REQ-PLAY-001)
    win, and of those the first in natural order is opened; with no video
    file among them, the first file in natural order is opened. One file is
    opened per drop. _(My call.)_
  - **AC-UI-007.3** Folders and anything that isn't a local file (a link
    from a browser) are skipped; a drag with nothing left is refused (the
    cursor shows it can't be dropped) and a drop of it does nothing.
    _(My call.)_
  - **AC-UI-007.4** Dropping on the menu bar, the control bar or the
    full-screen controls does nothing. _(My call: the request names the
    video.)_
  - **AC-UI-007.5** In the Flatpak, a dropped file keeps its real path, so
    its folder list, Previous and Next work as for File → Open….
  Add `drag-and-drop` to REQ-CONF-004's ignored options (reason: Kinoteka
  handles input) if the configuration file lists them; the README table is
  changed in Task 4.
- [ ] **Step 4: Packages.** In AC-PKG-001.4, say that the AppImage has no
  installer: it registers once integrated by Gear Lever or AppImageLauncher,
  which install its `.desktop` file. _(My call.)_
- [ ] **Step 5: MVP, vision, glossary.** MVP area 2 Tracks: replace "A choice
  is not remembered for the next file" with the saved tracks. MVP area 3:
  add the click and drag and drop. Remove "Remembering audio/subtitle choice
  per file" from the Out of scope table and from `vision.md`'s later list.
  Glossary, after **Saved position**: "**Saved tracks**: the audio and
  subtitle track kept with a file in `state.json` and restored when it is
  next opened (REQ-PLAY-006). _Avoid_ track memory, remembered tracks." Add
  "saved tracks, click to play/pause, drag and drop: requirements written,
  not built" to the Notes of areas 2 and 3 in Implementation status.
- [ ] **Step 6: Commit and ask the owner to review.**

```bash
git switch -c feat/mvp-additions
git add docs
git commit -m "docs: saved tracks, click to play/pause, drag and drop"
```

---

### Task 2: Saved tracks

**Files:**
- Modify: `src/tracks.rs` (add `TrackChoice`, `active_choice`,
  `restore_command`)
- Modify: `src/state.rs` (`RecentFile` fields, `save_tracks`, `saved_tracks`)
- Modify: `src/bridge/player.rs` (`record_stop`, `handle_event`, new
  `restore_tracks`)
- Modify: `docs/product/mvp.md` (status)

**Interfaces:**
- Produces, in `src/tracks.rs`:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum TrackChoice { Off, Id(i64) }`
    with serde as mpv's own value: `Id(2)` ↔ `2`, `Off` ↔ `"no"`.
  - `pub fn active_choice(menu: &TrackMenu) -> Option<TrackChoice>`
  - `pub fn restore_command(kind: TrackKind, menu: &TrackMenu, saved: Option<TrackChoice>) -> Option<Vec<String>>`
- Produces, in `src/state.rs`:
  - `RecentFile { path, position, audio: Option<TrackChoice>, subtitle: Option<TrackChoice> }`,
    both new fields skipped when `None`.
  - `pub fn save_tracks(&mut self, path: &Path, audio: Option<TrackChoice>, subtitle: Option<TrackChoice>)`
  - `pub fn saved_tracks(&self, path: &Path) -> (Option<TrackChoice>, Option<TrackChoice>)`

- [ ] **Step 1: Write the failing tests in `src/tracks.rs`**

```rust
fn menu_of(ids: &[i64], active: i32) -> TrackMenu {
    TrackMenu { labels: ids.iter().map(|i| i.to_string()).collect(), ids: ids.to_vec(), active }
}

#[test]
fn ac_play_006_7_active_choice() {
    assert_eq!(active_choice(&menu_of(&[1, 2], 1)), Some(TrackChoice::Id(2)));
    assert_eq!(active_choice(&menu_of(&[1, 2], -1)), Some(TrackChoice::Off));
    // No tracks of the kind known (a file still loading, or none): nothing to save.
    assert_eq!(active_choice(&TrackMenu::default()), None);
}

#[test]
fn ac_play_006_8_restores_a_saved_track() {
    let m = menu_of(&[1, 2, 3], 0);
    assert_eq!(restore_command(TrackKind::Audio, &m, Some(TrackChoice::Id(3))), Some(select_command(TrackKind::Audio, Some(3))));
    assert_eq!(restore_command(TrackKind::Subtitle, &m, Some(TrackChoice::Off)), Some(select_command(TrackKind::Subtitle, None)));
}

#[test]
fn ac_play_006_9_missing_track_keeps_mpvs_pick() {
    let m = menu_of(&[1, 2], 0);
    assert_eq!(restore_command(TrackKind::Audio, &m, Some(TrackChoice::Id(5))), None);
    assert_eq!(restore_command(TrackKind::Subtitle, &TrackMenu::default(), Some(TrackChoice::Id(1))), None);
}

#[test]
fn already_active_or_nothing_saved_sends_nothing() {
    let m = menu_of(&[1, 2], 1);
    assert_eq!(restore_command(TrackKind::Audio, &m, Some(TrackChoice::Id(2))), None);
    assert_eq!(restore_command(TrackKind::Audio, &menu_of(&[1], -1), Some(TrackChoice::Off)), None);
    assert_eq!(restore_command(TrackKind::Audio, &m, None), None);
}
```

- [ ] **Step 2: Write the failing tests in `src/state.rs`** (reuse the
  module's `p`, `state_with` and `write_state` helpers)

```rust
#[test]
fn ac_play_006_7_tracks_round_trip_as_mpv_values() {
    let dir = tempfile::tempdir().unwrap();
    let mut state = state_with(&["a.mkv"]);
    state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), Some(TrackChoice::Off));
    state.save(dir.path()).unwrap();
    let text = std::fs::read_to_string(dir.path().join(STATE_FILE)).unwrap();
    assert!(text.contains(r#""audio":2"#) || text.contains(r#""audio": 2"#));
    assert!(text.contains(r#""no""#));
    assert_eq!(AppState::load(dir.path()).saved_tracks(&p("a.mkv")), (Some(TrackChoice::Id(2)), Some(TrackChoice::Off)));
}

#[test]
fn ac_play_006_7_none_leaves_a_kind_as_saved() {
    let mut state = state_with(&["a.mkv"]);
    state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), Some(TrackChoice::Id(4)));
    state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(1)), None);
    assert_eq!(state.saved_tracks(&p("a.mkv")), (Some(TrackChoice::Id(1)), Some(TrackChoice::Id(4))));
}

#[test]
fn ac_play_006_7_finished_file_keeps_its_tracks() {
    let mut state = state_with(&["a.mkv"]);
    state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), None);
    state.stopped(&p("a.mkv"), 100.0, Some(100.0), true);
    assert_eq!(state.saved_tracks(&p("a.mkv")).0, Some(TrackChoice::Id(2)));
}

#[test]
fn ac_play_006_7_tracks_dropped_with_the_entry() {
    let mut state = state_with(&["a.mkv"]);
    state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), None);
    state.remove(&p("a.mkv"));
    state.opened(&p("a.mkv"));
    assert_eq!(state.saved_tracks(&p("a.mkv")), (None, None));
}

#[test]
fn ac_play_006_10_bad_track_value_is_dropped_alone() {
    let dir = tempfile::tempdir().unwrap();
    write_state(dir.path(), r#"{"recent":[{"path":"a.mkv","position":5.0,"audio":"x","subtitle":-1}]}"#);
    let state = AppState::load(dir.path());
    assert_eq!(state.recent.len(), 1);
    assert_eq!(state.recent[0].position, Some(5.0));
    assert_eq!(state.saved_tracks(Path::new("a.mkv")), (None, None));
    assert!(!dir.path().join("state.json.bad").exists());
}
```

  Add `audio`/`subtitle` to the existing `unknown_fields_are_ignored` /
  `partial_file_loads` expectations only if they construct `RecentFile`
  literally (they will need `..Default::default()`).

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test --lib tracks:: state::`
Expected: compile errors for `TrackChoice`, `active_choice`,
`restore_command`, `save_tracks`, `saved_tracks`.

- [ ] **Step 4: Implement `TrackChoice`, `active_choice`, `restore_command`
  in `src/tracks.rs`**

  Serde for `TrackChoice`: serialize `Id(n)` as the integer and `Off` as
  `"no"`. Deserialization goes through a lenient helper used as
  `#[serde(default, deserialize_with = "…")]` on the two `RecentFile` fields:
  it reads any `serde_json::Value` and maps a non-negative integer to `Id`,
  `"no"` to `Off`, anything else to `None`. `restore_command` returns `None`
  when `saved` is `None`, when `Id(n)` is not in `menu.ids`, when the menu has
  no tracks, or when the saved choice is already the active one; otherwise
  `Some(select_command(kind, id))`.

- [ ] **Step 5: Implement `save_tracks` and `saved_tracks` in
  `src/state.rs`**

  Both look the path up with `index_of(&normalize(path))`; `save_tracks` on a
  path not in Recent files does nothing; a `None` argument leaves that kind
  as it is. `stopped` is unchanged (it never touches tracks).

- [ ] **Step 6: Run the tests to verify they pass**

Run: `cargo test --lib tracks:: state::`
Expected: PASS

- [ ] **Step 7: Wire it into `src/bridge/player.rs`**

  - `record_stop`: when `playing_path` is set and `state.has_file`, also call
    `app_state.save_tracks(path, active_choice(&audio_menu),
    active_choice(&subtitle_menu))`. Every save route (another file opened,
    auto-advance, exit, the 30 s save, mpv ending the file) already goes
    through `record_stop` before the menus are cleared, so nothing else
    changes. Keep the tracks save outside the `Some(position)` condition so a
    file with no reported position yet still saves its tracks.
  - New `fn restore_tracks(self: Pin<&mut Self>)`: looks up
    `app_state.saved_tracks(playing_path)` and runs `restore_command` for
    audio with `audio_menu` and subtitles with `subtitle_menu`.
  - `handle_event`: right after the `refresh_tracks(true)` match, when
    `e == MpvEvent::FileLoaded`, `!self.state.is_loading()` and
    `playing_path` is a local path, call `restore_tracks()`. This covers
    every route, `mpv_opened` included. The `aid`/`sid` change mpv then
    reports refreshes the menus through the existing `TracksChanged` path.

- [ ] **Step 8: Check in the running app**

Run: `cargo xtask run -- <a file with 2+ audio and 2+ subtitle tracks>`.
Pick audio 2 and No subtitles, close Kinoteka, start it again with the same
file: audio 2 plays from the start, no subtitles show, the Play menu marks
both. Open a different file: it starts with mpv's pick. Open the first file
from Recent files: its tracks are back. Expected: as described, and
`state.json` has `"audio":2,"subtitle":"no"` on that entry.

- [ ] **Step 9: Update the status and commit**

  In `docs/product/mvp.md`, area 2 Notes: saved tracks built.

```bash
git add src/tracks.rs src/state.rs src/bridge/player.rs docs/product/mvp.md
git commit -m "feat: save and restore audio and subtitle tracks per file"
```

---

### Task 3: Click on the video plays or pauses

**Files:**
- Modify: `qml/Main.qml:231-233` (the `TapHandler` on `videoArea`)
- Modify: `docs/product/mvp.md` (status)

**Interfaces:**
- Consumes: `mpvPlayer.togglePause()` and `mpvPlayer.toggleFullscreen()`
  (existing invokables).

- [ ] **Step 1: Add `onTapped: mpvPlayer.togglePause()` to the existing
  `TapHandler`**, next to `onDoubleTapped`, with a comment citing
  AC-UI-003.9: every left click toggles, so the two clicks of a double-click
  cancel out. Keep the handler's default `acceptedButtons` (left only) and
  `gesturePolicy` (`DragThreshold`, so a press and drag is no tap).
  `toggle_pause` already does nothing with no file and restarts at the end
  of a file.

- [ ] **Step 2: Check in the running app, on Windows and on Linux**

Run: `cargo xtask run -- <file>`. Expected:
  - a click on the video pauses, the next plays (the Play/Pause icon
    follows);
  - a double-click toggles full screen and the video is still playing (or
    still paused) afterwards, in the window and in full screen;
  - a click on the full-screen controls, a right click, and a press and drag
    on the video don't play or pause;
  - open the File menu, then click on the video to close it: the menu
    closes and playback doesn't change. If it does change, stop and report
    it: the fix (ignoring a tap within one double-click interval of a menu
    closing) is a decision for the owner, not for this step.

- [ ] **Step 3: Update the status and commit**

```bash
git add qml/Main.qml docs/product/mvp.md
git commit -m "feat: click on the video to play or pause"
```

---

### Task 4: Drag and drop

**Files:**
- Create: `src/drop.rs` (the pick, with its tests)
- Modify: `src/lib.rs` (`pub mod drop;`)
- Modify: `src/bridge/player.rs` (two invokables)
- Modify: `qml/Main.qml` (a `DropArea` in `videoArea`)
- Modify: `src/mpv/config.rs` (`drag-and-drop=no` on Windows),
  `src/conf/filter.rs` (`IGNORED`), `README.md` (ignored options table)
- Modify: `docs/product/mvp.md` (status)

**Interfaces:**
- Consumes: `paths::url_to_path(&str) -> Result<PathBuf, String>`,
  `folder::is_video(&Path) -> bool`, `folder::natural_cmp(&OsStr, &OsStr) -> Ordering`,
  `Player::open_path(PathBuf)`.
- Produces:
  - `pub fn pick_dropped(urls: &[String]) -> Option<PathBuf>` in `src/drop.rs`
  - `#[qinvokable] fn can_drop(self: &Player, urls: &QStringList) -> bool`
    (QML `canDrop`)
  - `#[qinvokable] fn open_dropped(self: Pin<&mut Player>, urls: &QStringList)`
    (QML `openDropped`)

- [ ] **Step 1: Write the failing tests in `src/drop.rs`** (with `tempfile`;
  build URLs with `url::Url::from_file_path` or the helper the `paths`
  tests use)

```rust
#[test]
fn ac_ui_007_1_one_file() {
    // a.mkv exists in dir
    assert_eq!(pick_dropped(&[url(&a_mkv)]), Some(a_mkv));
}

#[test]
fn ac_ui_007_2_video_files_win_then_natural_order() {
    // dir: "Ep 10.mkv", "Ep 2.mkv", "notes.txt"
    assert_eq!(pick_dropped(&[url(&notes), url(&ep10), url(&ep2)]), Some(ep2));
}

#[test]
fn ac_ui_007_2_without_a_video_file_the_first_file_in_natural_order() {
    // dir: "b.xyz", "a.xyz"
    assert_eq!(pick_dropped(&[url(&b), url(&a)]), Some(a));
}

#[test]
fn ac_ui_007_3_folders_and_web_links_are_skipped() {
    assert_eq!(pick_dropped(&[url(&subfolder), "https://example.com/v.mkv".into()]), None);
    assert_eq!(pick_dropped(&[url(&subfolder), url(&a_mkv)]), Some(a_mkv));
    assert_eq!(pick_dropped(&[]), None);
}
```

- [ ] **Step 2: Run them to verify they fail**

Run: `cargo test --lib drop::`
Expected: FAIL to compile, `pick_dropped` not defined.

- [ ] **Step 3: Implement `pick_dropped` in `src/drop.rs`**

  `url_to_path` each URL, skipping errors; skip paths where `is_dir()`;
  among what's left take the video files if there are any, else all; return
  the minimum by `natural_cmp` of the file names.

- [ ] **Step 4: Run them to verify they pass**

Run: `cargo test --lib drop::`
Expected: PASS

- [ ] **Step 5: Add `can_drop` and `open_dropped` to the bridge**

  Both convert the `QStringList` to `Vec<String>` and call `pick_dropped`.
  `can_drop` returns whether it found a file; `open_dropped` calls
  `open_path` with it and does nothing on `None`. Log the dropped URLs at
  debug level.

- [ ] **Step 6: Add the `DropArea` to `videoArea` in `qml/Main.qml`**

  `anchors.fill: parent`; `onEntered: (drag) => drag.accepted =
  mpvPlayer.canDrop(drag.urls.map(u => u.toString()))`; `onDropped: (drop)
  => { mpvPlayer.openDropped(drop.urls.map(u => u.toString()));
  drop.acceptProposedAction(); mainWindow.raise();
  mainWindow.requestActivate() }`. Comment citing REQ-UI-007 and D-3.1.

- [ ] **Step 7: Turn off mpv's own drop handling**

  Add `("drag-and-drop", "no")` to the Windows `mpv_options()` with the
  comment "Drops are Qt's (REQ-UI-007)"; add `exact("drag-and-drop", INPUT)`
  to `IGNORED`; add `drag-and-drop` to the INPUT row of the README's ignored
  options table. Extend the existing tests: the `mpv_options` test asserts
  the pair on Windows, and a filter test does
  `assert_one_ignored("drag-and-drop=replace\n", "drag-and-drop")`. Run
  `cargo test --workspace`; expected PASS (the README/IGNORED agreement test,
  if there is one, included).

- [ ] **Step 8: Check in the running app**

  On Windows and on Linux (development build), then in the Flatpak:
  - drop an `.mkv` from Explorer / Dolphin on the video while another file
    plays: the dropped file opens at its saved position, is first in Recent
    files, the title follows, Kinoteka comes to the front and Space works at
    once;
  - drop three files: the first video file in natural order opens;
  - drag a folder, then a link from a browser: the cursor shows "no drop";
  - drop on the control bar: nothing happens;
  - in full screen: the drop works;
  - Flatpak only: after the drop, Previous and Next are enabled for a file in
    the middle of a folder, and `kinoteka.log` shows the real path, not
    `/run/user/…/doc/…`. If it shows a portal path, stop and report it.

- [ ] **Step 9: Update the status and commit**

```bash
git add src/drop.rs src/lib.rs src/bridge/player.rs qml/Main.qml src/mpv/config.rs src/conf/filter.rs README.md docs/product/mvp.md
git commit -m "feat: open a file dropped on the video"
```

---

### Task 5: "Open with" registration check

What I found reading the packaging: the NSIS installer writes
`OpenWithProgids` and `Applications\kinoteka.exe\SupportedTypes` for all 14
extensions, and the MSIX has a `windows.fileTypeAssociation` for them; both
are checked against `VIDEO_EXTENSIONS` by `tests/packaging.rs`. The `.desktop`
file (used by the Flatpak and the AppImage) lists 12 MIME types that cover the
14 extensions, but no test checks it, and `.avi` is listed only by its old
name `video/x-msvideo` (current shared-mime-info calls it `video/vnd.avi`,
with the old name as an alias). No package has had its "Open with" entry
checked on an installed system yet; the owner checks in plans 25–29 are
pending.

**Files:**
- Modify: `tests/packaging.rs`
- Modify: `packaging/linux/org.hexmode.Kinoteka.desktop` (add `video/vnd.avi;`)

- [ ] **Step 1: Write the failing test in `tests/packaging.rs`**

```rust
/// The MIME type shared-mime-info gives each extension of the folder list.
const MIME: &[(&str, &[&str])] = &[
    ("mkv", &["video/x-matroska"]), ("mp4", &["video/mp4"]), ("m4v", &["video/x-m4v"]),
    ("webm", &["video/webm"]), ("avi", &["video/vnd.avi", "video/x-msvideo"]),
    ("mov", &["video/quicktime"]), ("wmv", &["video/x-ms-wmv"]), ("ts", &["video/mp2t"]),
    ("m2ts", &["video/mp2t"]), ("mts", &["video/mp2t"]), ("mpg", &["video/mpeg"]),
    ("mpeg", &["video/mpeg"]), ("ogv", &["video/ogg"]), ("flv", &["video/x-flv"]),
];

#[test]
fn ac_pkg_001_4_desktop_file_lists_every_video_extensions_mime_types() {
    let desktop = std::fs::read_to_string("packaging/linux/org.hexmode.Kinoteka.desktop").unwrap();
    let listed: Vec<&str> = desktop.lines().find_map(|l| l.strip_prefix("MimeType=")).unwrap()
        .split(';').filter(|m| !m.is_empty()).collect();
    let exts: Vec<&str> = MIME.iter().map(|(e, _)| *e).collect();
    assert_eq!(exts, kinoteka::folder::VIDEO_EXTENSIONS, "update MIME with VIDEO_EXTENSIONS");
    for (ext, types) in MIME {
        for t in *types {
            assert!(listed.contains(t), ".{ext}: {t} missing from MimeType");
        }
    }
    assert!(desktop.lines().any(|l| l.starts_with("Exec=") && l.contains("%f")));
}
```

  (Adjust the crate path and the comparison to how the NSIS test reads
  `VIDEO_EXTENSIONS`.)

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test --test packaging`
Expected: FAIL, `.avi: video/vnd.avi missing from MimeType`.

- [ ] **Step 3: Add `video/vnd.avi;` to `MimeType=` in the `.desktop` file**

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test --test packaging`, and on Linux
`desktop-file-validate packaging/linux/org.hexmode.Kinoteka.desktop`.
Expected: PASS, no validator output.

- [ ] **Step 5: Commit**

```bash
git add tests/packaging.rs packaging/linux/org.hexmode.Kinoteka.desktop
git commit -m "test: the desktop file registers every video extension"
```

- [ ] **Step 6: Owner check of each installed package** (from the release
  build of this branch's merge, or the next release)

  For each package, on a machine where another player is the default for
  `.mkv`:
  - **NSIS:** right-click an `.mkv`, `.mp4`, `.ts` and `.avi` in Explorer →
    Open with: Kinoteka is listed with its icon; choosing it once plays the
    file at its saved position; the default app is unchanged. Uninstall:
    Kinoteka is gone from Open with.
  - **MSIX:** the same, installed with `scripts/sign-msix-test.ps1`.
  - **Flatpak:** `gio mime video/x-matroska` (and `video/mp4`, `video/mp2t`,
    `video/vnd.avi`) lists `org.hexmode.Kinoteka.desktop` under registered
    applications, not as the default; Dolphin → Open With shows it and plays
    the file.
  - **AppImage:** integrate with Gear Lever, then the same `gio mime` and
    Dolphin checks.

  Record the result in `docs/product/mvp.md` (area 4 Notes) in the commit
  that closes this plan.

---

## Not in this plan

- Opening a file from Explorer or Dolphin while Kinoteka is running starts a
  second Kinoteka; there is no single-instance handling. Not requested, so
  not changed.
