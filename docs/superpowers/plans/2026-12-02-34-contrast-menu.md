# Contrast Menu Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add **Play → Contrast ▸** (Auto, Infinite, and the `mpv.conf`
number when there is one), switching mpv's `target-contrast` for the current
file only, with the choice saved per file like saved tracks.

**Architecture:** The default is mpv's `target-contrast` read once after
`mpv_initialize` (what `mpv.conf` set, else `auto`). A file's saved choice
(`"auto"` or `"inf"`) sits on its Recent files entry in `state.json`. It is
applied as a per-file `loadfile` option and switched mid-file through
`file-local-options/target-contrast`, so mpv puts the default back by
itself when the file ends. The pure parts (the default, the menu's marked
entry, what a pick means, the commands) live in a new `src/contrast.rs`.

**Tech Stack:** Rust (cxx-qt bridge), QML (Qt 6 Quick), libmpv, serde_json.

**Spec:** `docs/superpowers/specs/2026-12-02-contrast-menu-design.md`
(approved by the owner, 2026-12-02). Task 1 turns it into requirements; the
owner approves them before Task 2 starts.

## Global Constraints

- Branch `contrast-menu`; merge through a pull request, never push to
  `master`.
- PR checks must pass: `cargo fmt --check`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask
  check-version`, `cargo xtask check-pins`.
- Glossary terms in comments, docs and UI text (saved position, saved
  tracks, current file, Recent files, finished file). New term from Task 1:
  **saved contrast**.
- Menu text exactly: `&Contrast`, `&Auto`, `&Infinite`, `<n>:1 (mpv.conf)`.
- mpv values exactly: `auto`, `inf`; option `target-contrast`; property
  `file-local-options/target-contrast`.
- `target-contrast` is not added to `IGNORED`; Kinoteka sets it nowhere
  except through this feature.
- Tests proving an AC start their name with it (`ac_play_009_3_…`).
- Commit messages end with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. A file with a saved choice followed by a file without one: the second
   must play with the `mpv.conf` default, not the first file's value (the
   file-local reset must really happen, also on auto-advance and on a load
   superseded by another). Test of the loadfile command in Task 2; owner
   check in Task 3.
2. `mpv.conf` with `target-contrast=5000` (or `inf`): the default entry is
   marked for an untouched file, and choosing it on a file with a choice
   removes the choice from `state.json`. Tests in Task 2.
3. A hand-edited `state.json` with `"contrast": 3` or `"contrast": "max"`
   loads with no saved contrast, keeps the rest, and is never renamed to
   `state.json.bad`. Test in Task 2.
4. An `mpv.conf` value mpv reports in a form Kinoteka doesn't expect
   (`"5000.000000"`, empty, the property missing): the menu still works,
   with Auto and Infinite only. Test in Task 2.
5. Picking an entry while a new file is still loading must not save the
   choice on the file being replaced. The submenu is disabled while
   `tracksLoading`, and the pick saves on `playing_path`; check d in Task 3.

---

### Task 1: Requirements

The owner reviews this task's diff before any code is written.

**Files:**
- Modify: `docs/requirements/playback.md` (new REQ-PLAY-009 after
  REQ-PLAY-008)
- Modify: `docs/requirements/main-window.md` (REQ-UI-001 list, new
  AC-UI-001.8)
- Modify: `docs/product/glossary.md` (Playback, after **Saved tracks**)
- Modify: `docs/product/mvp.md` (area 2: a **Contrast.** paragraph after
  **Tracks.**; Implementation status note)

- [ ] **Step 1: REQ-PLAY-009 Contrast.** Intro: Play → Contrast sets mpv's
  `target-contrast` for the current file; the reason (SDR black shown grey on
  an HDR output, 2026-12-02) in one sentence. Acceptance criteria, each
  from the spec:
  - **AC-PLAY-009.1** Entries Auto (`auto`) and Infinite (`inf`); when
    `mpv.conf` sets a number `n`, a last entry `n:1 (mpv.conf)`.
  - **AC-PLAY-009.2** The default is `target-contrast` after `mpv.conf` is
    loaded, read once at start; a file with no saved contrast plays with it
    and the menu marks it. A value a conditional profile sets later is not
    the default. _(My call.)_
  - **AC-PLAY-009.3** Choosing an entry applies at once, without restarting
    the file, to the current file only; the next file plays with its own
    saved contrast or the default.
  - **AC-PLAY-009.4** Choosing the entry that equals the default removes the
    file's saved contrast. _(My call.)_
  - **AC-PLAY-009.5** The saved contrast is written right after it is chosen
    and whenever the position is saved; kept when the file is finished;
    dropped with its Recent files entry; a URL's is not saved. _(My call.)_
  - **AC-PLAY-009.6** Opened again by any route, the file plays with its
    saved contrast from the start (a file mpv opens itself: from when it
    has loaded), and the menu marks it.
  - **AC-PLAY-009.7** A `state.json` without it loads with none; a value
    other than `"auto"` or `"inf"` is dropped alone, never a reason for
    `state.json.bad`.
  - **AC-PLAY-009.8** Same on Windows and Linux; enabled for SDR and HDR
    files alike. _(My call.)_
- [ ] **Step 2: Main window.** In REQ-UI-001 under `&Play`, after Subtitle
  track: "**`&Contrast`** ▸: **`&Auto`**, **`&Infinite`**, and the
  `mpv.conf` value when it is a number (REQ-PLAY-009)." Add
  **AC-UI-001.8**: the Contrast submenu is disabled when no file is loaded;
  its entries are radio style with the value in effect marked, also right
  after a pick; the number entry reads `<n>:1 (mpv.conf)`.
- [ ] **Step 3: Glossary and MVP.** Glossary: "**Saved contrast**: the
  Play → Contrast choice kept with a file in `state.json` and applied when
  it is next opened (REQ-PLAY-009). _Avoid_ contrast memory, black level
  setting." MVP area 2: a short **Contrast.** paragraph; status note
  "contrast: requirements written, not built (plan 34)".
- [ ] **Step 4: Commit and ask the owner to review**

```bash
git add docs
git commit -m "docs: contrast menu requirements"
```

---

### Task 2: The contrast model and saved contrast

**Files:**
- Create: `src/contrast.rs` (model, commands, tests)
- Modify: `src/lib.rs` (`pub mod contrast;`)
- Modify: `src/state.rs` (`RecentFile.contrast`, two methods, tests)
- Modify: `src/playback.rs` (`loadfile_command` takes the contrast, tests)
- Modify: `src/bridge/player.rs` (the one existing `loadfile_command` call
  passes `None` for now, so the crate builds)

**Interfaces:**
- Produces, in `src/contrast.rs`:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Contrast { Auto, Infinite }`,
    serialized as mpv's value: `"auto"`, `"inf"`.
  - `pub fn deserialize_contrast<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Contrast>, D::Error>`
    (lenient, as `tracks::deserialize_choice`).
  - `impl Contrast { pub fn mpv_value(self) -> &'static str }`
  - `#[derive(Debug, Clone, PartialEq, Eq)] pub enum ContrastDefault { Auto, Infinite, Ratio(u32) }`
  - `pub fn parse_default(s: Option<&str>) -> ContrastDefault`
  - `pub fn active_index(default: &ContrastDefault, saved: Option<Contrast>) -> i32`
    (0 Auto, 1 Infinite, 2 the number entry)
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ContrastPick { Choice(Contrast), Default }`
  - `pub fn pick(default: &ContrastDefault, index: i32) -> Option<ContrastPick>`
  - `pub fn set_command(default: &ContrastDefault, saved: Option<Contrast>) -> Vec<String>`
    (`["set", "file-local-options/target-contrast", <value in effect>]`)
  - `impl ContrastDefault { pub fn ratio(&self) -> Option<u32> }`
- Produces, in `src/state.rs`:
  - `RecentFile.contrast: Option<Contrast>`, `#[serde(deserialize_with =
    "deserialize_contrast", skip_serializing_if = "Option::is_none")]`.
  - `pub fn save_contrast(&mut self, path: &Path, contrast: Option<Contrast>)`
    (`None` clears; a path not on Recent files is ignored)
  - `pub fn saved_contrast(&self, path: &Path) -> Option<Contrast>`
- Changes, in `src/playback.rs`:
  `pub fn loadfile_command(path: &OsStr, start: Option<f64>, contrast: Option<Contrast>) -> Vec<OsString>`

- [ ] **Step 1: Write the failing tests in `src/contrast.rs`**

```rust
#[test]
fn ac_play_009_2_default_from_mpv() {
    assert_eq!(parse_default(Some("auto")), ContrastDefault::Auto);
    assert_eq!(parse_default(Some("inf")), ContrastDefault::Infinite);
    assert_eq!(parse_default(Some("5000")), ContrastDefault::Ratio(5000));
    // Anything else falls back to mpv's own default (Review Focus 4).
    assert_eq!(parse_default(Some("5000.000000")), ContrastDefault::Ratio(5000));
    assert_eq!(parse_default(Some("")), ContrastDefault::Auto);
    assert_eq!(parse_default(None), ContrastDefault::Auto);
}

#[test]
fn ac_play_009_2_marked_entry() {
    use ContrastDefault as D;
    assert_eq!(active_index(&D::Auto, None), 0);
    assert_eq!(active_index(&D::Infinite, None), 1);
    assert_eq!(active_index(&D::Ratio(5000), None), 2);
    assert_eq!(active_index(&D::Ratio(5000), Some(Contrast::Auto)), 0);
    assert_eq!(active_index(&D::Auto, Some(Contrast::Infinite)), 1);
}

#[test]
fn ac_play_009_4_picking_the_default_clears() {
    use ContrastDefault as D;
    assert_eq!(pick(&D::Auto, 1), Some(ContrastPick::Choice(Contrast::Infinite)));
    assert_eq!(pick(&D::Auto, 0), Some(ContrastPick::Default));
    assert_eq!(pick(&D::Infinite, 1), Some(ContrastPick::Default));
    assert_eq!(pick(&D::Infinite, 0), Some(ContrastPick::Choice(Contrast::Auto)));
    assert_eq!(pick(&D::Ratio(5000), 0), Some(ContrastPick::Choice(Contrast::Auto)));
    assert_eq!(pick(&D::Ratio(5000), 2), Some(ContrastPick::Default));
    // No number entry without a number; out of range is nothing.
    assert_eq!(pick(&D::Auto, 2), None);
    assert_eq!(pick(&D::Auto, -1), None);
}

#[test]
fn ac_play_009_3_set_command() {
    use ContrastDefault as D;
    let set = |v: &str| vec!["set".to_string(), "file-local-options/target-contrast".into(), v.into()];
    assert_eq!(set_command(&D::Auto, Some(Contrast::Infinite)), set("inf"));
    assert_eq!(set_command(&D::Ratio(5000), None), set("5000"));
    assert_eq!(set_command(&D::Infinite, Some(Contrast::Auto)), set("auto"));
}

#[test]
fn ac_play_009_7_lenient_reading() {
    #[derive(serde::Deserialize)]
    struct W { #[serde(default, deserialize_with = "deserialize_contrast")] c: Option<Contrast> }
    let read = |j: &str| serde_json::from_str::<W>(j).unwrap().c;
    assert_eq!(read(r#"{"c":"inf"}"#), Some(Contrast::Infinite));
    assert_eq!(read(r#"{"c":"auto"}"#), Some(Contrast::Auto));
    assert_eq!(read(r#"{"c":"max"}"#), None);
    assert_eq!(read(r#"{"c":3}"#), None);
    assert_eq!(read(r#"{}"#), None);
}
```

- [ ] **Step 2: Write the failing tests in `src/state.rs`** (the module's
  `p`, `state_with`, `write_state` helpers)

```rust
#[test]
fn ac_play_009_5_contrast_round_trips_as_mpv_value() {
    let t = tempfile::tempdir().unwrap();
    let mut state = state_with(&["a.mkv", "b.mkv"]);
    state.save_contrast(&p("a.mkv"), Some(Contrast::Infinite));
    state.save(t.path()).unwrap();
    let text: String = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap().split_whitespace().collect();
    assert!(text.contains(r#""contrast":"inf""#), "{text}");
    assert_eq!(text.matches("contrast").count(), 1, "none written for b.mkv");
    let loaded = AppState::load(t.path());
    assert_eq!(loaded.saved_contrast(&p("a.mkv")), Some(Contrast::Infinite));
    assert_eq!(loaded.saved_contrast(&p("b.mkv")), None);
}

#[test]
fn ac_play_009_4_none_clears() {
    let mut state = state_with(&["a.mkv"]);
    state.save_contrast(&p("a.mkv"), Some(Contrast::Auto));
    state.save_contrast(&p("a.mkv"), None);
    assert_eq!(state.saved_contrast(&p("a.mkv")), None);
}

#[test]
fn ac_play_009_5_kept_when_finished_dropped_with_the_entry() {
    let mut state = state_with(&["a.mkv"]);
    state.save_contrast(&p("a.mkv"), Some(Contrast::Infinite));
    state.stopped(&p("a.mkv"), 100.0, Some(100.0), true);
    assert_eq!(state.saved_contrast(&p("a.mkv")), Some(Contrast::Infinite));
    state.remove(&p("a.mkv"));
    state.opened(&p("a.mkv"));
    assert_eq!(state.saved_contrast(&p("a.mkv")), None);
}

#[test]
fn contrast_of_a_file_not_in_recent_files_is_not_saved() {
    let mut state = state_with(&["a.mkv"]);
    state.save_contrast(&p("b.mkv"), Some(Contrast::Infinite));
    assert_eq!(state.recent_paths(), vec![p("a.mkv")]);
}

#[test]
fn ac_play_009_7_bad_contrast_is_dropped_alone() {
    let t = tempfile::tempdir().unwrap();
    write_state(t.path(), r#"{"recent":[{"path":"a.mkv","position":5.0,"audio":2,"contrast":"max"},{"path":"b.mkv","contrast":3}]}"#);
    let state = AppState::load(t.path());
    assert_eq!(state.recent.len(), 2);
    assert_eq!(state.recent[0].position, Some(5.0));
    assert_eq!(state.saved_tracks(Path::new("a.mkv")).0, Some(TrackChoice::Id(2)));
    assert_eq!(state.saved_contrast(Path::new("a.mkv")), None);
    assert_eq!(state.saved_contrast(Path::new("b.mkv")), None);
    assert!(!t.path().join("state.json.bad").exists());
}
```

- [ ] **Step 3: Write the failing tests in `src/playback.rs`**

```rust
#[test]
fn ac_play_009_6_loadfile_with_contrast() {
    let s = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
    let f = OsStr::new("a.mkv");
    assert_eq!(loadfile_command(f, None, None), s(&["loadfile", "a.mkv", "replace"]));
    assert_eq!(loadfile_command(f, Some(12.5), None), s(&["loadfile", "a.mkv", "replace", "-1", "start=12.5"]));
    assert_eq!(
        loadfile_command(f, None, Some(Contrast::Infinite)),
        s(&["loadfile", "a.mkv", "replace", "-1", "target-contrast=inf"])
    );
    assert_eq!(
        loadfile_command(f, Some(12.5), Some(Contrast::Auto)),
        s(&["loadfile", "a.mkv", "replace", "-1", "start=12.5,target-contrast=auto"])
    );
}
```

  Update the existing `loadfile_command` tests to pass `None` as the third
  argument.

- [ ] **Step 4: Run them to verify they fail**

Run: `cargo test --lib contrast:: state:: playback::`
Expected: compile errors for `contrast`, `save_contrast`, `saved_contrast`
and the third `loadfile_command` argument.

- [ ] **Step 5: Implement `src/contrast.rs`**, with a module comment citing
  REQ-PLAY-009. `parse_default`: trim; `"inf"` → Infinite; a number (parse
  as `f64`, finite, ≥ 1, rounded to `u32`) → Ratio; anything else → Auto.
  `pick`: index 0 → Auto, 1 → Infinite, 2 → only with a Ratio; a pick
  equal to the default (`Auto`/`Auto`, `Infinite`/`Infinite`, 2 with a
  Ratio) is `Default`. `set_command`'s value: `saved.mpv_value()`, else the
  default's (`auto`, `inf`, or the number).

- [ ] **Step 6: Implement the state methods and `loadfile_command`.** The
  state methods look the path up with `index_of(&normalize(path))` as
  `save_tracks` does. `loadfile_command` adds the index `-1` and one
  comma-joined option string when either `start` or `contrast` is given.

- [ ] **Step 7: Run the tests to verify they pass**

Run: `cargo test --workspace`
Expected: PASS

- [ ] **Step 8: Commit**

```bash
git add src/contrast.rs src/lib.rs src/state.rs src/playback.rs src/bridge/player.rs
git commit -m "feat: contrast model and saved contrast"
```

---

### Task 3: Play → Contrast

**Files:**
- Modify: `src/bridge/player.rs`
- Modify: `qml/Main.qml` (submenu after `subtitleMenu`, ~line 173)
- Modify: `README.md` (`## mpv.conf`, after the volume/mute paragraph)
- Modify: `docs/product/mvp.md` (status)

**Interfaces:**
- Consumes: everything Task 2 produces.
- Produces, on `Player` (QML names in brackets):
  - `#[qproperty(i32, contrast_index, READ, NOTIFY)]` [`contrastIndex`]:
    `active_index` for the current file.
  - `#[qproperty(QString, contrast_default, READ, CONSTANT)]`
    [`contrastDefault`]: the number as text when the default is a Ratio,
    else empty. Set once in `attach_video`, before QML reads it (use
    `READ, NOTIFY` instead if cxx-qt won't let a CONSTANT change after
    construction).
  - `#[qinvokable] fn select_contrast(self: Pin<&mut Player>, index: i32)`
    [`selectContrast`].
- Private fields on `PlayerRust`: `contrast_default: ContrastDefault`,
  `contrast: Option<Contrast>` (the current file's saved contrast, also for
  a URL, which isn't saved).

- [ ] **Step 1: Read the default.** In `attach_video`, right after
  `start_mpv` succeeds and before `start_events`:
  `parse_default(mpv.get_property_string("target-contrast").as_deref())`;
  log it at info (`target-contrast = …`); store it and `contrast_default`.

- [ ] **Step 2: Apply on open.**
  - `open_path`: `let contrast = self.app_state.saved_contrast(&path);`
    next to `start`; pass it to `loadfile_command`; on `Ok` store it in
    `contrast` and publish `contrast_index`.
  - `mpv_opened` (a file mpv opened itself): set `contrast` from
    `saved_contrast(&path)` (`None` for a URL) and, when `Some`, run
    `set_command`; publish `contrast_index`.
  - A private `fn publish_contrast(self: Pin<&mut Self>)` sets
    `contrast_index` from `active_index(&contrast_default, contrast)` when it
    changed.

- [ ] **Step 3: `select_contrast`.** `pick(&contrast_default, index)`;
  `None` → return. Otherwise `contrast` = `Some(c)` for `Choice(c)`, `None`
  for `Default`; run `set_command(&contrast_default, contrast)`; when
  `playing_path` is set, `app_state.save_contrast(path, contrast)` and
  `save_state()`; `publish_contrast()`. Comment citing AC-PLAY-009.3 to
  009.5.

- [ ] **Step 4: The submenu in `qml/Main.qml`**, after `subtitleMenu`:

```qml
PopupMenu {
    id: contrastMenu
    title: qsTr("&Contrast")
    // REQ-PLAY-009, AC-UI-001.8. Not while a file loads: `contrast` is
    // already the new file's, `playing_path` still the old one's.
    enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
    ActionGroup { id: contrastGroup }
    TrackItem { trackIndex: 0; activeIndex: mpvPlayer.contrastIndex; group: contrastGroup
                label: qsTr("&Auto"); onChosen: i => mpvPlayer.selectContrast(i) }
    TrackItem { trackIndex: 1; …; label: qsTr("&Infinite"); … }
    TrackItem { trackIndex: 2; …; label: qsTr("%1:1 (mpv.conf)").arg(mpvPlayer.contrastDefault)
                visible: mpvPlayer.contrastDefault !== ""; height: visible ? implicitHeight : 0 }
}
```

  `TrackItem` shows its label as plain text with `&` doubled, so Auto and
  Infinite would lose their mnemonics. Give `TrackItem` a
  `property bool mnemonic: false`; when true, the action text is the label
  as it is and the `contentItem` label shows it without the `&` (keep the
  plain-text path for tracks unchanged). Update `TrackItem.qml`'s header
  comment to say it also serves Play → Contrast.

- [ ] **Step 5: README.** In `## mpv.conf`, after the volume and mute
  paragraph: "`target-contrast` is the default for **Play → Contrast**:
  every file plays with it unless a different contrast was chosen for that
  file in the menu, which Kinoteka saves in `state.json`. On Windows with
  the display in HDR mode, `target-contrast=inf` shows SDR black as black."

- [ ] **Step 6: Build and run the tests**

Run: `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
Expected: no warnings, PASS.

- [ ] **Step 7: Check in the running app** (Windows, display in HDR mode;
  the owner repeats steps a–d on Linux). Start with no `target-contrast` in
  `mpv.conf`.
  a. `cargo xtask run -- "<Dead-End Job S01E07>"`: the first frames are grey;
     Play → Contrast marks Auto. Pick Infinite: black at once, playback
     doesn't restart. `state.json` has `"contrast":"inf"` on that entry.
  b. Next (another episode): plays grey, menu marks Auto (Review Focus 1).
     Previous: black from its first frame, Infinite marked. Let one with
     Infinite auto-advance into one without: the second is grey.
  c. Pick Auto on the first file: `contrast` is gone from its entry.
     Restart Kinoteka and reopen it from Recent files: Auto marked.
  d. While a file is still loading (open a large file over the network),
     the Contrast submenu is disabled (Review Focus 5).
  e. Add `target-contrast=5000` to `mpv.conf`, restart: the menu has
     `5000:1 (mpv.conf)`, marked for an untouched file; Infinite on a file,
     then `5000:1 (mpv.conf)` again removes its `contrast`. With
     `target-contrast=inf` instead: Infinite is marked, no third entry.
  f. Mnemonics: Alt+P, C, I picks Infinite.

- [ ] **Step 8: Update the status and commit.** MVP area 2 status:
  "contrast built (plan 34)".

```bash
git add src/bridge/player.rs qml/Main.qml qml/TrackItem.qml README.md docs/product/mvp.md
git commit -m "feat: Play → Contrast with saved contrast per file"
```
