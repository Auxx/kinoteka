# Picture Adjustments Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The viewer adjusts brightness, contrast and gamma while watching: a panel with three sliders in the control bar, opened by a toggle button between Full screen and the separator, or keys 1 to 6; each file remembers its values. A file nobody adjusted looks exactly as it does today (issue #96).

**Architecture:** A new plain Rust module `src/adjustments.rs` holds the rules (clamp, snap, step, defaults, the saved values), mirroring `src/contrast.rs`; `RecentFile` in `src/state.rs` gains an `adjustments` key and `loadfile_command` in `src/playback.rs` carries the saved values. The `Player` bridge (`src/bridge/player.rs`) exposes the three values' properties, the panel's state and the invokables that change them; `qml/Controls.qml` gains the toggle button and the panel row above the seek bar; `qml/Main.qml` gains the six shortcuts, the one save-debounce `Timer` and the Play → Contrast ratio rename. Three more Breeze icons are bundled (`brightness-high`, `contrast`, `adjustcurves`), with Segoe Fluent Icons glyph overrides on Windows in `cpp/icons.cpp`.

**Tech Stack:** Rust (serde, cxx-qt 0.10), QML (Qt Quick Controls 2), Rust unit tests and integration tests that read the QML sources.

**Spec:** `docs/superpowers/specs/2026-12-21-picture-adjustments-design.md` (owner-approved, 2026-12-21); issue #96. Task 1 turns it into the requirements: REQ-PLAY-010 (picture adjustments), REQ-PLAY-009's new name (Contrast ratio), and changes to REQ-UI-001, REQ-UI-002 and REQ-UI-003.

## Global Constraints

- **Toolchain.** Rust 1.100.1 (`rust-toolchain.toml`), edition 2024; cxx-qt 0.10; Qt 6.12.1 in the PR checks and the release build.
- **Where code goes.** Logic goes into plain Rust modules under `src/` with unit tests next to it; `src/bridge/` only wires them to QML.
- **Branch and pull request.** Work on `picture-adjustments`, branched from `picture-adjustments-design` (the approved spec's branch, `51b8632`). The pull request says `Closes #96` and merges only once the design branch has merged into `master`; nothing is pushed to `master` directly.
- **The anti-goal.** A file nobody adjusted must look exactly as it does today: for such a file the `loadfile` command carries no per-file options and no `set` command runs. The defaults are read but never sent to mpv — mpv already has them from `mpv.conf`.
- **Per-file options.** mpv takes them after the playlist index: `loadfile <path> replace -1 opt1,opt2`. File-local options are dropped when the file stops, so the saved values go back with every file's `loadfile`, exactly like the saved contrast (AC-PLAY-009.6).
- **`state.json`.** The saved contrast's key stays `contrast`, so saved choices are kept. The saved adjustments' key is `adjustments` _(plan's call; the spec leaves the name to the builder)_: an object with `brightness`, `contrast` and `gamma`, each a number; a value at its default is not written, and a file with none writes no key at all.
- **Commits and pull request titles** are plain sentences for users, as `CLAUDE.md` says: no type prefix, a capital letter, no full stop. Commit messages end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **PR checks.** `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo xtask check-version`.
- **Requirement IDs.** Tests that prove an acceptance criterion start their name with it, e.g. `ac_play_010_3_round_trip`.
- **Words.** The glossary's terms in code comments, docs and UI text: picture adjustments, adjustment panel, saved adjustments, saved contrast ratio, full-screen controls.

## Review Focus

1. **The anti-goal.** With nothing saved and `mpv.conf` at its defaults, the `loadfile` command carries no options and no `set` command runs, so the picture is bit-identical to today's build. Task 4's test pins the command; the hand check in Task 10 compares the picture.
2. **The per-file lifecycle.** mpv drops file-local options when a file ends. The saved values must come back with every file's `loadfile`, and for a file mpv opens itself (a drop, a playlist entry) from `mpv_opened` — the same route the saved contrast takes (AC-PLAY-009.6).
3. **The panel at 640 px.** Three sliders with their icons share the width at the window's minimum width without overlapping, and no button in the row below moves.
4. **Full screen.** The hover area grows with the open panel (both overlays bind their height to `controls.implicitHeight + 16`), dragging one of the new sliders keeps the controls open as the seek bar does, and the panel's open state survives entering and leaving full screen.
5. **Saving.** A change reaches `state.json` once the user stops adjusting and whenever the position is saved, not at each step of a drag; an invalid saved value is dropped alone (AC-PLAY-010.5).
6. **Windows glyphs.** Three new overrides in `cpp/icons.cpp`; where the font lacks a glyph the bundled Breeze copy shows, so no button is blank (AC-UI-002.7).

---

### Task 1: The requirements

**Files:**
- Modify: `docs/requirements/playback.md` (a new REQ-PLAY-010; REQ-PLAY-009's name)
- Modify: `docs/requirements/main-window.md` (REQ-UI-001, REQ-UI-002, REQ-UI-003)

**Interfaces:**
- Produces: REQ-PLAY-010 (picture adjustments) with AC-PLAY-010.1 to .6, the name Contrast ratio for REQ-PLAY-009's menu, and the UI rules the later tasks' tests name (`ac_ui_002_13` to `ac_ui_002_16`, `ac_ui_003_10`).

- [ ] **Step 1: `playback.md`.** After REQ-PLAY-009, add **REQ-PLAY-010: Picture adjustments**, in the file's voice, from the spec's "Defaults and saving" section: the viewer adjusts mpv's `brightness`, `contrast` and `gamma` (-100 to 100, 0 neutral) with the panel in the control bar (REQ-UI-002) and keys 1 to 6 (REQ-UI-003); the values apply to the current file only and change the picture at once, without restarting it; the defaults are mpv's three values after `mpv.conf` is loaded, read once at start (0 unless `mpv.conf` sets them); the three values are saved separately in `state.json` with the file's Recent files entry, like the saved contrast ratio; one value back to its default is removed, so the file follows `mpv.conf` for it again; a change is written once the user stops adjusting and whenever the position is saved, not at each step. Acceptance criteria:
  - **AC-PLAY-010.1** Each value changes the current file's picture at once, without restarting it; the next file plays with its own saved values or the defaults.
  - **AC-PLAY-010.2** The defaults are mpv's `brightness`, `contrast` and `gamma` after `mpv.conf` is loaded, read once at start (mpv's own, 0, when `mpv.conf` sets none). A value a conditional profile sets later is not the default. _(My call.)_
  - **AC-PLAY-010.3** The saved values are written with the file's entry, kept when the file is finished, dropped with its Recent files entry (AC-PLAY-004.5), and not saved for a URL. A value set back to its default is removed, so the file follows `mpv.conf` for it again.
  - **AC-PLAY-010.4** A change reaches `state.json` once the user stops adjusting and whenever the position is saved (AC-PLAY-004.2), not at each step of a drag. _(My call.)_
  - **AC-PLAY-010.5** A `state.json` without saved adjustments loads with none; a saved value Kinoteka can't read is dropped without affecting the rest of the state (not AC-PLAY-004.7's `state.json.bad`).
  - **AC-PLAY-010.6** The same on Windows and Linux, and for SDR and HDR files alike. _(My call.)_

  Then rename the menu: REQ-PLAY-009's heading stays **Contrast**, but its text and every mention of the menu read **Play → Contrast ratio**, and the file's opening line ("and the contrast") names the contrast ratio and the picture adjustments. The requirement's own term stays "saved contrast" only where the key `contrast` is meant; the UI term becomes **saved contrast ratio** (the glossary follows in Task 9).

- [ ] **Step 2: `main-window.md`.**
  - REQ-UI-001: **`&Contrast`** ▸ becomes **`&Contrast ratio`** ▸ (the mnemonic stays `C`); AC-UI-001.8's "The Contrast submenu" becomes "The Contrast ratio submenu".
  - REQ-UI-002: the bar holds, after **Full screen** and before the separator, a **Picture adjustments** toggle button (tooltip `Picture adjustments`, shown pressed while the panel is open). The **adjustment panel** is a row above the seek bar with Brightness, Contrast and Gamma, in that order, sharing the width equally: each an icon with its name as a tooltip and a horizontal slider, -100 to 100, showing the value in effect for the current file, with a visible notch at 0 (also when `mpv.conf` sets another default). A drag snaps to 0 within 4 of it and otherwise gives whole numbers; the wheel changes the value by 1 per notch, up raises it; the picture changes live while dragging. The panel slides in and out in 150 ms, like the full-screen controls' fade. It is closed at start and its state is not saved; it stays as it is across files and when full screen is entered or left. In full screen it hides and returns with the full-screen controls; their hover area is as tall as the bar, the open panel included; dragging one of these sliders keeps the controls open, as the seek bar does. The sliders and the shortcuts are disabled with no file loaded and while a file the user opened is loading; the toggle button always works. Like the rest of the bar, nothing in it takes the keyboard focus. The icons gain three freedesktop names (`brightness-high`, `contrast`, `adjustcurves`); Kinoteka bundles eleven Breeze icons instead of eight.
  - Add the panel's rules as acceptance criteria **AC-UI-002.13** (the button: its place, tooltip, pressed state, always enabled), **AC-UI-002.14** (the panel row: the three sliders, their range, notch, snapping, wheel, live picture, equal width, no keyboard focus), **AC-UI-002.15** (the animation, the state across files and full screen, the hover area, the drag keeping the controls open), **AC-UI-002.16** (disabled with no file loaded and while a file the user opened is loading). _(My call: the numbering.)_
  - **AC-UI-002.1**'s order gains the toggle button between Full screen and its separator, and the panel row above the seek bar (AC-UI-002.13 to .16 carry its rules); REQ-UI-002's icon-name list and its "eight icons" sentence gain the three names and count eleven; the full-screen paragraph's drag rule and AC-UI-002.9's name the three sliders too.
  - The Windows glyph exception covers the three new icons as well: REQ-UI-002's "The one exception is **Full screen** on Windows…" paragraph and **AC-UI-002.6** gain the picture adjustments' glyphs — Brightness (U+E706), Contrast (U+E7A1) and the line chart AreaChart (U+E9D2) for Gamma and the Picture adjustments button, as the spec's icon table lists — so "the one exception" reads as the exceptions, Full screen and the picture adjustments (Task 6's `ac_ui_002_6_windows_picture_glyphs` test proves it).
  - REQ-UI-003: the input table gains six rows — **1 / 2** Contrast down / up by 1, **3 / 4** Brightness down / up by 1, **5 / 6** Gamma down / up by 1 — repeating while held, working with the panel closed, the values stopping at -100 and 100, and following the requirement's own rules (any keyboard layout, not while a menu or dialog has the focus). Add **AC-UI-003.10** for them.

- [ ] **Step 3: Owner check.** The owner reads the new and changed requirement text (the spec is approved; this step only settles its words).

- [ ] **Step 4: Commit.**

```bash
git add docs/requirements/playback.md docs/requirements/main-window.md
git commit -m "The requirements name the picture adjustments and rename Play → Contrast to Contrast ratio

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 2: The adjustments module

**Files:**
- Create: `src/adjustments.rs` (doc comment: mpv's `brightness`, `contrast` and `gamma` for the current file, their defaults from `mpv.conf`, and the saved values, REQ-PLAY-010)
- Modify: `src/lib.rs` (`pub mod adjustments;`, the list being alphabetical, before `pub mod app_dirs;`)

**Interfaces:**
- Produces: `NAMES: [&str; 3]` (`["brightness", "contrast", "gamma"]`), `MIN`/`MAX` (f64, -100/100), `SNAP_RADIUS` (4.0), `clamp(v) -> f64`, `snap(v) -> f64`, `step(v, steps) -> f64`, `parse_default(Option<&str>) -> f64`, `SavedAdjustments { brightness, contrast, gamma: Option<f64> }` (with `is_empty`), `deserialize_adjustments` (the lenient reader, like `deserialize_contrast`), `set_command(name, value) -> Vec<String>`, `loadfile_options(&SavedAdjustments) -> Option<String>`.

- [ ] **Step 1: Write the failing tests** in `src/adjustments.rs`'s `#[cfg(test)] mod tests`, mirroring `src/contrast.rs`'s tests. The rules:

```rust
use super::*;

#[test]
fn ac_play_010_1_values_clamp() {
    assert_eq!(clamp(42.5), 42.5);
    assert_eq!(clamp(150.0), 100.0);
    assert_eq!(clamp(-150.0), -100.0);
    // The wheel and the shortcuts step without snapping, and stop at the ends.
    assert_eq!(step(0.5, 1.0), 1.5);
    assert_eq!(step(100.0, 1.0), 100.0);
    assert_eq!(step(-100.0, -1.0), -100.0);
}

#[test]
fn ac_ui_002_14_a_drag_snaps_to_zero_within_4() {
    assert_eq!(snap(0.0), 0.0);
    assert_eq!(snap(2.5), 0.0);
    assert_eq!(snap(4.0), 0.0);
    assert_eq!(snap(-4.0), 0.0);
    assert_eq!(snap(4.2), 4.0);
    assert_eq!(snap(-5.6), -6.0);
    assert_eq!(snap(150.0), 100.0);
}

#[test]
fn ac_play_010_2_default_from_mpv() {
    assert_eq!(parse_default(Some("0.000000")), 0.0);
    assert_eq!(parse_default(Some("25")), 25.0);
    // Anything Kinoteka can't read is mpv's own default, 0.
    assert_eq!(parse_default(Some("")), 0.0);
    assert_eq!(parse_default(Some("lots")), 0.0);
    assert_eq!(parse_default(Some("nan")), 0.0);
    assert_eq!(parse_default(None), 0.0);
    assert_eq!(parse_default(Some("150")), 100.0);
}

#[test]
fn ac_play_010_3_lenient_reading() {
    #[derive(serde::Deserialize)]
    struct W {
        #[serde(default, deserialize_with = "deserialize_adjustments")]
        a: SavedAdjustments,
    }
    let read = |j: &str| serde_json::from_str::<W>(j).unwrap().a;
    assert_eq!(read(r#"{"a":{"brightness":20}}"#), SavedAdjustments { brightness: Some(20.0), ..Default::default() });
    // One odd value is dropped alone; the others stay.
    let s = read(r#"{"a":{"brightness":20,"contrast":"x","gamma":150}}"#);
    assert_eq!(s.brightness, Some(20.0));
    assert_eq!(s.contrast, None);
    assert_eq!(s.gamma, None);
    // A whole object that isn't one is dropped alone too.
    assert!(read(r#"{"a":"x"}"#).is_empty());
    assert!(read(r#"{"a":{}}"#).is_empty());
    assert!(read(r#"{}"#).is_empty());
    assert!(SavedAdjustments::default().is_empty());
}

#[test]
fn ac_play_010_3_written_only_when_set() {
    assert_eq!(serde_json::to_string(&SavedAdjustments::default()).unwrap(), "{}");
    let s = SavedAdjustments { brightness: Some(20.0), contrast: None, gamma: Some(-10.0) };
    assert_eq!(serde_json::to_string(&s).unwrap(), r#"{"brightness":20.0,"gamma":-10.0}"#);
    assert_eq!(s.loadfile_options().as_deref(), Some("brightness=20,gamma=-10"));
    assert_eq!(SavedAdjustments::default().loadfile_options(), None);
}

#[test]
fn ac_play_010_1_set_command() {
    assert_eq!(set_command("brightness", 20.0), ["set", "file-local-options/brightness", "20"]);
    assert_eq!(set_command("gamma", -2.5), ["set", "file-local-options/gamma", "-2.5"]);
}
```

(Lenient reading, exactly like `deserialize_contrast` in `src/contrast.rs`: `deserialize_adjustments` is a generic `deserialize_with` function that reads a `serde_json::Value` — an object keeps the finite numbers within -100..100 of its three keys, and anything else, a whole non-object included, is none. `SavedAdjustments` needs no `Deserialize` of its own; `RecentFile` reads it through this function (Task 3). It derives `Debug`, `Clone`, `Copy`, `Default`, `PartialEq` and `Serialize`, each field with `skip_serializing_if = "Option::is_none"`.)

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test --package kinoteka adjustments` (or `cargo test --lib adjustments`)
Expected: the new tests FAIL (the module doesn't exist yet); the rest PASS.

- [ ] **Step 3: Implement** the module as above. `set_command` builds `["set", "file-local-options/<name>", value]` (mpv's option per file only, like `target-contrast`); `loadfile_options` joins `"<name>=<value>"` for the values set, in `NAMES` order. `f64`'s `Display` always writes a dot, whatever the locale.

- [ ] **Step 4: Run the tests and the PR checks** → all PASS.

- [ ] **Step 5: Commit.**

```bash
git add src/adjustments.rs src/lib.rs
git commit -m "The picture adjustments' rules live in their own module

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 3: The saved adjustments in `state.json`

**Files:**
- Modify: `src/state.rs` (`RecentFile`; `AppState`; the header comment)
- Test: `src/state.rs`'s `mod tests`

**Interfaces:**
- Produces: `RecentFile.adjustments: SavedAdjustments` (the `state.json` key `adjustments`, not written when empty); `AppState::save_adjustments(&mut self, path: &Path, adjustments: SavedAdjustments)` and `AppState::saved_adjustments(&self, path: &Path) -> SavedAdjustments`, mirroring `save_contrast`/`saved_contrast`.

- [ ] **Step 1: Write the failing tests** in `src/state.rs`'s `mod tests`:

```rust
#[test]
fn ac_play_010_3_round_trip() {
    let t = tempfile::tempdir().unwrap();
    let mut state = state_with(&["a.mkv", "b.mkv"]);
    state.save_adjustments(&p("a.mkv"), SavedAdjustments { brightness: Some(20.0), contrast: None, gamma: Some(-10.0) });
    state.save(t.path()).unwrap();
    let text: String = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap().split_whitespace().collect();
    assert!(text.contains(r#""adjustments":{"#), "{text}");
    assert_eq!(text.matches("adjustments").count(), 1, "none written for b.mkv: {text}");
    let loaded = AppState::load(t.path());
    assert_eq!(loaded.saved_adjustments(&p("a.mkv")).brightness, Some(20.0));
    assert_eq!(loaded.saved_adjustments(&p("b.mkv")), SavedAdjustments::default());
}

#[test]
fn ac_play_010_3_none_is_not_written() {
    let t = tempfile::tempdir().unwrap();
    state_with(&["a.mkv"]).save(t.path()).unwrap();
    let text = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap();
    assert!(!text.contains("adjustments"), "{text}");
}

#[test]
fn ac_play_010_3_kept_when_finished_dropped_with_the_entry() {
    let mut state = state_with(&["a.mkv"]);
    let adj = SavedAdjustments { brightness: Some(20.0), contrast: None, gamma: None };
    state.save_adjustments(&p("a.mkv"), adj);
    state.stopped(&p("a.mkv"), 100.0, Some(100.0), true);
    assert_eq!(state.saved_adjustments(&p("a.mkv")), adj);
    state.remove(&p("a.mkv"));
    state.opened(&p("a.mkv"));
    assert_eq!(state.saved_adjustments(&p("a.mkv")), SavedAdjustments::default());
}

#[test]
fn ac_play_010_5_bad_adjustment_is_dropped_alone() {
    let t = tempfile::tempdir().unwrap();
    write_state(
        t.path(),
        r#"{"recent":[{"path":"a.mkv","position":5.0,"adjustments":{"brightness":"x","contrast":2}},{"path":"b.mkv","adjustments":"no"}]}"#,
    );
    let state = AppState::load(t.path());
    assert_eq!(state.recent.len(), 2);
    assert_eq!(state.recent[0].position, Some(5.0));
    assert_eq!(state.recent[0].adjustments.contrast, Some(2.0));
    assert!(state.recent[0].adjustments.brightness.is_none());
    assert!(state.recent[1].adjustments.is_empty());
    assert!(!t.path().join("state.json.bad").exists());
}

#[test]
fn adjustments_of_a_file_not_in_recent_files_are_not_saved() {
    let mut state = state_with(&["a.mkv"]);
    state.save_adjustments(&p("b.mkv"), SavedAdjustments { brightness: Some(20.0), ..Default::default() });
    assert_eq!(state.saved_adjustments(&p("b.mkv")), SavedAdjustments::default());
    assert_eq!(state.recent_paths(), vec![p("a.mkv")]);
}
```

(`SavedAdjustments` derives `Default`, `PartialEq` and `Debug`, so the tests compare with it directly.)

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test --lib state`
Expected: the new tests FAIL; the others PASS.

- [ ] **Step 3: Implement.** `RecentFile` gains the field with `#[serde(deserialize_with = "deserialize_adjustments", skip_serializing_if = "SavedAdjustments::is_empty")]` — as the `contrast` field has, the struct's own `#[serde(default)]` covering a missing key — and its doc comment names REQ-PLAY-010. `save_adjustments` and `saved_adjustments` mirror `save_contrast`/`saved_contrast` exactly, including "a file not on Recent files is ignored; a finished file keeps them". Update the module's header comment to name REQ-PLAY-010.

- [ ] **Step 4: Run the tests and the PR checks** → all PASS.

- [ ] **Step 5: Commit.**

```bash
git add src/state.rs
git commit -m "Each file can remember its brightness, contrast and gamma

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 4: The load command carries the saved values

**Files:**
- Modify: `src/playback.rs` (`loadfile_command` and its doc comment)
- Test: `src/playback.rs`'s `mod tests`

**Interfaces:**
- Changes: `loadfile_command(path: &OsStr, start: Option<f64>, contrast: Option<Contrast>, adjustments: &SavedAdjustments) -> Vec<OsString>`; the per-file options gain `SavedAdjustments::loadfile_options()` after `start=` and `target-contrast=`.

- [ ] **Step 1: Write the failing test** in `src/playback.rs`'s `mod tests`, and update the three existing call sites (`loadfile_without_a_position`, `loadfile_with_a_position`, `ac_play_009_6_loadfile_with_contrast`) to pass `&SavedAdjustments::default()`:

```rust
#[test]
fn ac_play_010_1_loadfile_with_saved_adjustments() {
    let p = std::ffi::OsStr::new("/v/a.mkv");
    let adj = SavedAdjustments { brightness: Some(20.0), contrast: Some(-10.0), gamma: None };
    assert_eq!(
        loadfile_command(p, None, None, &adj),
        ["loadfile", "/v/a.mkv", "replace", "-1", "brightness=20,contrast=-10"]
    );
    // The anti-goal: nothing saved, no options at all.
    assert_eq!(
        loadfile_command(p, None, None, &SavedAdjustments::default()),
        ["loadfile", "/v/a.mkv", "replace"]
    );
    assert_eq!(
        loadfile_command(p, Some(12.5), Some(Contrast::Auto), &adj),
        ["loadfile", "/v/a.mkv", "replace", "-1", "start=12.5,target-contrast=auto,brightness=20,contrast=-10"]
    );
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test --lib playback`
Expected: the new test FAILs (and the old ones until the signature change); the rest PASS.

- [ ] **Step 3: Implement.** Chain `adjustments.loadfile_options()` into the options after the contrast's, and extend the doc comment: the saved adjustments ride along as per-file options, which mpv drops when the file ends (AC-PLAY-010.1, like AC-PLAY-009.6).

- [ ] **Step 4: Run the tests and the PR checks** → all PASS.

- [ ] **Step 5: Commit.**

```bash
git add src/playback.rs
git commit -m "A file plays with its saved picture adjustments from the start

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 5: The Player bridge

**Files:**
- Modify: `src/bridge/player.rs` (the `cxx_qt::bridge` module; `PlayerRust`; `attach_video`; `open_path`; `load`; `mpv_opened`; `handle_event` needs no change)

**Interfaces:**
- Produces (QML): `player.adjustBrightness`, `player.adjustContrast`, `player.adjustGamma` (f64, READ NOTIFY — the value in effect for the current file); `player.adjustmentsOpen` (bool, READ NOTIFY — the panel's state, shared by the windowed bar and the full-screen controls so it stays as it is across files and full screen; _(plan's call; the spec leaves where it lives to the builder)_); invokables `toggleAdjustments()` (flips the panel's state), `setAdjustment(name: string, value: real, snap: bool)` (the slider's drag, `snap` true), `stepAdjustment(name: string, steps: int)` (the wheel and the shortcuts, no snapping) and `saveAdjustments()` (queues `state.json` when a change is pending; the one `Timer` in `Main.qml` — Task 8 — calls it once the user stops adjusting). Every new property is READ NOTIFY and every change goes through an invokable, as `volume`, `muted` and `fullscreen` are: QML never writes `adjustmentsOpen`.
- Uses: `src/adjustments.rs` (Task 2) and `AppState::save_adjustments`/`saved_adjustments` (Task 3).

- [ ] **Step 1: The bridge module.** Three `#[qproperty(f64, adjust_brightness/adjust_contrast/adjust_gamma, READ, NOTIFY)]` with the doc comment "The value in effect for the current file (REQ-PLAY-010)"; `#[qproperty(bool, adjustments_open, READ, NOTIFY)]` for the panel's state (READ NOTIFY like `volume` and `fullscreen` — QML never writes a property in this app); the invokables above with their doc comments naming REQ-PLAY-010 and AC-PLAY-010.4.

- [ ] **Step 2: `PlayerRust`.** Fields: `adjust_brightness`, `adjust_contrast`, `adjust_gamma` (f64, the values in effect, published like `volume`), `adjustments_open: bool` (the panel's state, false at start, never saved), `adjust_defaults: [f64; 3]` (after `mpv.conf`, read once at start, AC-PLAY-010.2), `adjustments: SavedAdjustments` (the current file's saved values), `adjustments_dirty: bool`. Defaults in `Default`: `0.0` three times, `false`, `[0.0; 3]`, `SavedAdjustments::default()`, `false`.

- [ ] **Step 3: `attach_video`.** After the `target-contrast` read, read `brightness`, `contrast` and `gamma` the same way (`get_property_string`, `parse_default` each, log the three as that one logs `target-contrast`), store them, and publish. Nothing is sent to mpv: the anti-goal (Global Constraints).

- [ ] **Step 4: The change route.** `set_adjustment(name, value, snap)`: find the value's place in `NAMES` (an unknown name does nothing); the new value is `clamp`, and `snap` too when `snap`; equal to the current value in effect, nothing happens. Otherwise set the in-memory `adjustments` field to it — the value in effect for the current file, always updated exactly as `select_contrast` always sets `contrast` (`src/bridge/player.rs` line 604) — run `set_command` and publish. Then record for the file: only the `app_state` write is gated on `playing_path` (when it is set, `app_state.save_adjustments` with the value set or, when it equals the default, removed — a URL is never on Recent files, so nothing is saved for it, AC-PLAY-010.3), and `adjustments_dirty = true`, but no `save_state()` here: the one `Timer` in `Main.qml` (Task 8) calls `save_adjustments()` once the user stops (AC-PLAY-010.4), and the in-memory values ride every save that already happens (the file stop, the 30 s save, shutdown), so "whenever the position is saved" holds whatever the debounce does. `step_adjustment(name, steps)`: the same route from the value in effect with `step`. `toggle_adjustments()`: flips `adjustments_open` and notifies. `save_adjustments()`: `save_state()` when dirty, and clears the flag.

- [ ] **Step 5: The file routes.** Every route that makes a file current writes the in-memory `adjustments` field before publishing, as the contrast route does — `publish_adjustments` reads that field, so a route that skips the write leaves the panel showing the file before, and the keys and the wheel step from it. `load` gains an `adjustments` parameter and passes them to `loadfile_command` (Task 4); its two callers are `open_path` and `open_web_url`, and the write is `load`'s own, in the arm where the command was sent, exactly where `rust.contrast = contrast` and `publish_contrast()` sit (`src/bridge/player.rs` lines 779–781): `open_path` reads `saved_adjustments` and passes them; `open_web_url` (`src/bridge/player.rs` line 516) passes empty ones, so `loadfile_command` carries no options, nothing is recorded for a URL, and the panel shows the defaults. `mpv_opened` writes the field too, before its commands and its publish, as it does with `rust.contrast = contrast` (`src/bridge/player.rs` line 874): it reads the saved values — none for a URL, as for the contrast — sets `self.adjustments = saved`, and runs `set_command` for each value set — mpv has already put back the previous file's per-file values (AC-PLAY-010.1, like AC-PLAY-009.6). Without that write, a file mpv opened itself (a drop, a playlist entry) would keep the previous file's values in the panel and the keys, and a URL mpv opened would inherit them. `publish_adjustments` sets the three properties to the in-memory `adjustments` field — the value in effect, not a re-read of what is saved, so a URL's drag does not jump back to the default while mpv keeps the new value — and is called wherever `publish_contrast` is.

- [ ] **Step 6: Run the PR checks** → all PASS (the bridge has no unit tests of its own; its rules are Task 2's).

- [ ] **Step 7: Check by hand** (Windows and KDE Wayland, an HDR and an SDR file, `./scripts/run.ps1` / `scripts/run.sh`): a slider changes the picture live; the values stop at -100 and 100; a file mpv opens by drop plays with its saved values, and the panel shows them, not the file before's; the panel's open state survives a round trip to full screen; after adjusting a file, opening another and back shows each file's own values.

- [ ] **Step 8: Commit.**

```bash
git add src/bridge/player.rs
git commit -m "The player carries the picture adjustments to the controls

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 6: Three more bundled icons

**Files:**
- Create: `qml/icons/brightness-high.svg`, `qml/icons/contrast.svg`, `qml/icons/adjustcurves.svg`
- Modify: `build.rs` (both lists), `qml/icons/README.md` (the table), `cpp/icons.cpp` (`glyphFor`)
- Test: `tests/control_bar_icons.rs`

**Interfaces:**
- Produces: the three icons bundled and findable by name on every platform; the Windows glyph overrides Brightness U+E706, Contrast U+E7A1, AreaChart U+E9D2 (the spec's "line chart"; the verified name in Segoe Fluent Icons is AreaChart).

- [ ] **Step 1: Write the failing tests** in `tests/control_bar_icons.rs`:

```rust
#[test]
fn picture_adjustment_icons_are_bundled() {
    assert_bundled("brightness-high");
    assert_bundled("contrast");
    assert_bundled("adjustcurves");
}

/// The Windows glyphs for the picture adjustments' icons (AC-UI-002.6,
/// issue #96), as the Full screen button's overrides.
#[test]
fn ac_ui_002_6_windows_picture_glyphs() {
    let cpp = read("cpp/icons.cpp");
    let line = |name: &str| cpp.lines().find(|l| l.contains(&format!("\"{name}\""))).unwrap_or_default().to_owned();
    assert!(line("brightness-high").contains("0xE706"), "brightness-high → Brightness");
    assert!(line("contrast").contains("0xE7A1"), "contrast → Contrast");
    assert!(line("adjustcurves").contains("0xE9D2"), "adjustcurves → AreaChart");
}
```

Also widen the existing `is_icon_name` helper: today it requires the name to contain a `-`, so `every_control_bar_icon_is_bundled` silently skips `contrast` and `adjustcurves` (one word each) and stops guarding them once Task 7's `Controls.qml` names them. A single lowercase word is a valid freedesktop name too, so drop that requirement:

```rust
/// A freedesktop icon name: lowercase words joined by `-`, or one word.
fn is_icon_name(s: &str) -> bool {
    s.split('-').all(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()))
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test --test control_bar_icons`
Expected: both new tests FAIL; the others PASS.

- [ ] **Step 3: The SVGs.** Download the three files, unchanged, from the pinned release the README names (breeze-icons v6.29.0, commit `a806a2dbc75b9d7d089c2d0053bc5db46a31340a`), all from `icons/actions/22/` (all three exist there; none is in `status/`):

```powershell
$c = "a806a2dbc75b9d7d089c2d0053bc5db46a31340a"
foreach ($n in "brightness-high", "contrast", "adjustcurves") {
  Invoke-WebRequest -Uri "https://invent.kde.org/frameworks/breeze-icons/-/raw/$c/icons/actions/22/$n.svg" `
    -OutFile "qml/icons/$n.svg"
}
```

- [ ] **Step 4: `build.rs`.** Add `"qml/icons/brightness-high.svg"`, `"qml/icons/contrast.svg"` and `"qml/icons/adjustcurves.svg"` to the `qrc_resources` list next to the other eight, and the same three names to the `actions` list in `hicolor_icons()`.

- [ ] **Step 5: `qml/icons/README.md`.** Three table rows, `icons/actions/22/<name>.svg` as the source path, keeping the table's order by use: the three after `view-restore.svg` and before the two volume icons.

- [ ] **Step 6: `cpp/icons.cpp`.** Three lines in `glyphFor`, after the Full screen pair, each naming the glyph:

```cpp
if (id == QLatin1String("brightness-high")) return QString(QChar(0xE706)); // Brightness
if (id == QLatin1String("contrast")) return QString(QChar(0xE7A1)); // Contrast
if (id == QLatin1String("adjustcurves")) return QString(QChar(0xE9D2)); // AreaChart
```

Where the font lacks a glyph, `iconFor` already falls back to the theme's `id`, ending with the bundled copy, so no button is blank (AC-UI-002.7).

- [ ] **Step 7: Run the tests and the PR checks** → all PASS. (`every_control_bar_icon_is_bundled` picks the three up once Task 7's `Controls.qml` names them.)

- [ ] **Step 8: Commit.**

```bash
git add qml/icons/brightness-high.svg qml/icons/contrast.svg qml/icons/adjustcurves.svg \
  qml/icons/README.md build.rs cpp/icons.cpp tests/control_bar_icons.rs
git commit -m "Three more icons for the picture adjustments, with Windows glyphs

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 7: The toggle button and the panel

**Files:**
- Modify: `qml/Controls.qml` (the header comment; the toggle button; the panel row; `dragging`)
- Test: `tests/control_bar_layout.rs`

**Interfaces:**
- Produces: in `Controls.qml`, `id: brightnessSlider` / `contrastSlider` / `gammaSlider`, the tooltip `Picture adjustments`, and the root's `dragging` counting the three sliders; in `qml/Main.qml` and both full-screen overlays, nothing (they bind to `controls.implicitHeight`, which grows with the panel).
- Uses: the Player's `adjustmentsOpen`, `adjustBrightness`/`adjustContrast`/`adjustGamma`, `toggleAdjustments()`, `setAdjustment`, `stepAdjustment` (Task 5) and the three icons (Task 6). The save debounce is not here: it is the one `Timer` in `Main.qml` (Task 8).

- [ ] **Step 1: Prototype the animation first — the one piece no test can see, and the risky one.** Both full-screen overlays bind their height and y to `controls.implicitHeight + 16`, the windowed bar binds its `implicitHeight` to it too, and the windowed video area follows the bar: an animated height resizes the video's native window every frame, and the picture can flicker or stutter. Add a temporary placeholder above the seek bar — an `Item` whose height animates from 0 to the panel row's height over 150 ms (`Easing.InOutQuad`), triggered by a click or a loop, with a coloured `Rectangle` inside — and run the app (`./scripts/run.ps1` / `scripts/run.sh`), windowed and in full screen, on both platforms, while the row slides in and out: watch the video and the overlay's edge. If it flickers or stutters, the panel gets the fallback instead: the row's height jumps by one step (the bar and the overlays resize once per open and close, not every frame) and only the contents fade in and out over 150 ms (`opacity`, `Easing.InOutQuad`), like the full-screen controls' fade. Note which way won — Step 4 builds the panel around it, and the placeholder does not go into the commit.

- [ ] **Step 2: Write the failing tests** in `tests/control_bar_layout.rs`:

```rust
/// The picture adjustments' toggle button (REQ-UI-002, issue #96): between
/// Full screen and the separator before Mute, always enabled.
#[test]
fn ac_ui_002_13_adjustments_button_between_full_screen_and_separator() {
    let qml = controls_qml();
    let fs = position(&qml, "toggleFullscreen()");
    let button = position(&qml, "tip: qsTr(\"Picture adjustments\")");
    let separator = position(&qml, "id: secondSeparator");
    assert!(fs < button && button < separator);
    // The toggle button is enabled with or without a file, like Full screen:
    // its own block, from its `IconButton {` to the separator, disables
    // nothing. Both ends are ASCII anchors, so the slice never cuts a
    // character in half (a fixed byte window could reach past the button and
    // land mid-character).
    let start = fs + position(&qml[fs..], "IconButton {");
    let block = &qml[start..separator];
    assert!(!block.contains("enabled:"), "the toggle button must not be disabled");
}

/// The adjustment panel: a row above the seek bar with the three sliders,
/// in order, sharing the width equally (REQ-UI-002, issue #96).
#[test]
fn ac_ui_002_14_panel_row_above_the_seek_bar() {
    let qml = controls_qml();
    assert!(position(&qml, "id: brightnessSlider") < position(&qml, "id: seekBar"));
    let brightness = position(&qml, "id: brightnessSlider");
    let contrast = position(&qml, "id: contrastSlider");
    let gamma = position(&qml, "id: gammaSlider");
    assert!(brightness < contrast && contrast < gamma);
    // The three sliders' range; the volume slider's `to: 100` is the fourth.
    assert_eq!(qml.matches("from: -100").count(), 3);
    assert_eq!(qml.matches("to: 100").count(), 4);
    // Nothing in the panel takes the keyboard focus: the bar's three today
    // (the seek bar, the volume slider, the IconButton component) plus the
    // panel's three sliders.
    assert_eq!(qml.matches("focusPolicy: Qt.NoFocus").count(), 6);
    // The sliders are disabled with no file loaded and while a file the user
    // opened is loading (AC-UI-002.16), as the Contrast ratio submenu is.
    assert_eq!(qml.matches("enabled: root.player.hasFile && !root.player.tracksLoading").count(), 3);
    // The open state is the Player's, so it survives files and full screen.
    assert!(qml.contains("root.player.adjustmentsOpen"));
}

/// Dragging one of the adjustment sliders keeps the full-screen controls
/// open, as the seek bar does (REQ-UI-002, AC-UI-002.9).
#[test]
fn ac_ui_002_15_dragging_an_adjustment_slider_keeps_the_controls_open() {
    let qml = controls_qml();
    let dragging = position(&qml, "readonly property bool dragging:");
    // `position` counts from the slice it searches, so add `dragging` back to
    // get an absolute index (as `ac_ui_002_11_separators_group_the_buttons` does).
    let line = &qml[dragging..dragging + position(&qml[dragging..], "\n")];
    for slider in ["seekBar", "volumeSlider", "brightnessSlider", "contrastSlider", "gammaSlider"] {
        assert!(line.contains(&format!("{slider}.pressed")), "{slider} is not in `dragging`: {line}");
    }
}
```

- [ ] **Step 3: Run it to verify it fails**

Run: `cargo test --test control_bar_layout`
Expected: the three new tests FAIL; the others PASS.

- [ ] **Step 4: `Controls.qml`.**
  - The header comment gains the panel: "the adjustment panel's row of three sliders above the seek bar, shown while the Picture adjustments button is pressed".
  - The toggle button, between the Full screen `IconButton` and `secondSeparator`: the `IconButton` component with `iconName: "adjustcurves"`, `tip: qsTr("Picture adjustments")`, `checkable: true`, `checked: root.player.adjustmentsOpen`, `onClicked: root.player.toggleAdjustments()`, and no `enabled:` (it always works). The bridge's properties are read-only, so the click goes through the invokable, as every change in this app does.
  - The panel row, the root `ColumnLayout`'s first child, above `seekBar`: shown while `root.player.adjustmentsOpen` — an `Item` (or `RowLayout`) wrapping a `RowLayout` of the three sliders, each `Layout.fillWidth: true` so they share the width equally. Each slider: `id: brightnessSlider` (then `contrastSlider`, `gammaSlider`), `from: -100`, `to: 100`, `focusPolicy: Qt.NoFocus`, `enabled: root.player.hasFile && !root.player.tracksLoading` (AC-UI-002.16), a `Binding on value` to `root.player.adjustBrightness` (…`adjustContrast`, `adjustGamma`) `when: !x.pressed` with `restoreMode: Binding.RestoreNone`, as the volume slider's — and no `stepSize`, as the volume slider's: the styles draw a tick mark per step, and the bridge needs the raw drag value (its snap rule rounds after the snap check, so 4.2 stays 4, while a pre-rounded 4 would snap to 0).
  - A drag snaps _(plan's call on where: the QML side calls the bridge, which owns the rule)_ and the handle shows the snap while dragging — the `Binding on value` is off while pressed, so `onMoved` sets the value back from the player after the bridge published it (`setValue` moves the handle and emits `valueChanged`, not `moved`, so this cannot loop):

    ```qml
    onMoved: {
        root.player.setAdjustment("brightness", value, true)
        value = root.player.adjustBrightness
    }
    ```

    …and the same for `"contrast"` and `"gamma"` (`adjustContrast`, `adjustGamma`). Not `stepSize: 1` with `snapMode`: a uniform step cannot express the rule (snap to 0 within 4 of it, whole numbers otherwise), it would pre-round the value the bridge needs raw, and the styles would draw a tick mark per step.
  - The wheel, per slider: a `WheelHandler` — the `Slider`'s own wheel stays off (`Control.wheelEnabled` is false by default on Qt 6.12) and would step by `stepSize` (0.1 unset), not the 1 the requirement names — accumulating to a whole notch and stepping through the bridge, like the keys (most mice send `angleDelta.y` in multiples of 120; finer wheels and touchpads send less, so accumulate until a whole notch, as Qt's own advice for `QWheelEvent` says):

    ```qml
    WheelHandler {
        property real notch: 0
        onWheel: (event) => {
            notch += event.angleDelta.y
            while (notch >= 120) {
                notch -= 120
                root.player.stepAdjustment("brightness", 1)
            }
            while (notch <= -120) {
                notch += 120
                root.player.stepAdjustment("brightness", -1)
            }
        }
    }
    ```

    …and the same for `"contrast"` and `"gamma"`; up raises it, no snapping. _(The builder confirms the handler works with FluentWinUI3 and `org.kde.desktop`.)_
  - The icon before each slider: the `IconButton` component with `iconName: "brightness-high"` / `"contrast"` / `"adjustcurves"`, `tip: qsTr("Brightness")` / `qsTr("Contrast")` / `qsTr("Gamma")`, and no `onClicked` (it only shows the name); _(plan's call: a plain `Image` with a `ToolTip` fits as well.)_
  - The notch at 0 _(plan's call; the spec leaves the drawing to the builder)_: a thin vertical `Rectangle` per slider, mapped to the 0 position of its track, in a colour that shows on the style's groove in both themes and on the full-screen controls' dark background.
  - The animation, as Step 1 decided: the row slides in and out in 150 ms, like the full-screen fade (`Easing.InOutQuad`, duration 150) — an animated height on the wrapping `Item` feeding `Layout.preferredHeight`, if the prototype showed no flicker; otherwise the fallback: the height jumps by one step and only the contents fade over 150 ms. The video must not flicker while it runs (Task 10's hand check confirms).
  - `dragging` gains the three sliders, the whole expression on this one line (the test reads it as one): `seekBar.pressed || volumeSlider.pressed || brightnessSlider.pressed || contrastSlider.pressed || gammaSlider.pressed`.
  - The save debounce is not here _(plan's call; the spec leaves the delay to the builder)_: it is the one `Timer` (600 ms) in `Main.qml` (Task 8), restarted on the Player's three change signals — both full-screen overlays hold their own `Controls`, so a timer in this file would run twice, and the keys 1 to 6 change the values too.

- [ ] **Step 5: Run the tests and the PR checks** → all PASS. (`tests/main_window.rs`'s `ac_ui_002_10_space_under_seek_bar` pins the root column's `spacing: 4`; the panel row joins the column above the seek bar without changing it.)

- [ ] **Step 6: Check by hand**, windowed and in full screen, on both platforms: the panel fits at 640 px with no overlap and no button moves; the toggle shows pressed; a drag snaps to 0 near the middle and gives whole numbers elsewhere, and the handle shows the snapped value while dragging; the wheel steps by 1 per notch (one step, also with a fine wheel); the picture changes live; the notch shows at 0 also with a `brightness=` in `mpv.conf`; the panel's state survives files and a round trip to full screen; the hover area covers the open panel; dragging a slider keeps the full-screen controls open; the sliders are disabled with no file loaded and while a file loads, and the toggle button works all the same; nothing takes the keyboard focus (Space after a click still plays or pauses, AC-UI-003.4).

- [ ] **Step 7: Commit.**

```bash
git add qml/Controls.qml tests/control_bar_layout.rs
git commit -m "A panel with three sliders adjusts the picture from the control bar

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 8: The shortcuts, the save debounce and the Contrast ratio rename

**Files:**
- Modify: `qml/Main.qml` (the Shortcut block; the save debounce `Timer`; `contrastMenu`)
- Test: `tests/main_window.rs` (its doc comment gains the shortcuts, the debounce and the menu name)

**Interfaces:**
- Produces: in `qml/Main.qml`, six `Shortcut`s for the keys 1 to 6 calling `mpvPlayer.stepAdjustment`, one save-debounce `Timer` (`adjustmentsSaveTimer`, 600 ms) restarted on the Player's three change signals — the panel's sliders and the shortcuts alike (AC-PLAY-010.4) — and the menu titled `&Contrast ratio`.

- [ ] **Step 1: Write the failing tests** in `tests/main_window.rs`:

```rust
/// The picture adjustments' shortcuts (REQ-UI-003, issue #96): keys 1 to 6,
/// repeating while held, disabled with no file loaded and while a file
/// the user opened is loading, like the Contrast ratio submenu.
#[test]
fn ac_ui_003_10_shortcuts_step_the_adjustments() {
    let qml = qml("Main.qml");
    let keys = [("1", "contrast", "-1"), ("2", "contrast", "1"), ("3", "brightness", "-1"), ("4", "brightness", "1"), ("5", "gamma", "-1"), ("6", "gamma", "1")];
    for (key, name, steps) in keys {
        let needle = format!("sequence: \"{key}\"");
        let at = qml.find(&needle).unwrap_or_else(|| panic!("Main.qml lacks {needle}"));
        // The block runs from the `sequence` to the Shortcut's closing
        // brace: a fixed byte window could cut it short or past the end of
        // the file, and an index mid-character panics (Main.qml's comments
        // carry non-ASCII, e.g. "Loading tracks…").
        let end = qml[at..].find('}').unwrap_or(qml.len() - at);
        let block = &qml[at..at + end];
        assert!(block.contains(&format!("stepAdjustment(\"{name}\", {steps})")), "{key} doesn't step {name}");
        assert!(block.contains("autoRepeat: true"), "{key} doesn't repeat while held");
        assert!(block.contains("enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading"), "{key} is not disabled as it must be");
    }
}

/// One save debounce for the whole app (AC-PLAY-010.4): a single Timer in
/// Main.qml, restarted on every change of the three values — the panel's
/// sliders and the shortcuts alike. Both full-screen overlays hold their own
/// Controls, so a timer in Controls.qml would run twice.
#[test]
fn ac_play_010_4_one_debounce_timer_in_main_qml() {
    // Not `let qml = ...`: this test reads two files, and the local would
    // hide the `qml()` helper (as `ac_ui_002_10_windowed_bar_padded_like_full_screen`'s `main` does).
    let main = qml("Main.qml");
    assert_eq!(main.matches("saveAdjustments()").count(), 1, "the debounce must be one timer, in Main.qml");
    assert!(!qml("Controls.qml").contains("saveAdjustments"), "the debounce is one timer in Main.qml, not in each Controls");
    assert!(main.contains("interval: 600"));
    for signal in ["onAdjustBrightnessChanged", "onAdjustContrastChanged", "onAdjustGammaChanged"] {
        assert!(main.contains(&format!("function {signal}() {{ adjustmentsSaveTimer.restart() }}")), "Main.qml doesn't restart the debounce on {signal}");
    }
}

/// Play → Contrast is now Play → Contrast ratio (REQ-UI-001, issue #96);
/// the mnemonic stays `C` and the saved key in `state.json` stays `contrast`.
#[test]
fn ac_ui_001_1_menu_is_named_contrast_ratio() {
    let qml = qml("Main.qml");
    assert!(qml.contains(r#"qsTr("&Contrast ratio")"#));
    assert!(!qml.contains(r#"qsTr("&Contrast")"#));
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test --test main_window`
Expected: the three new tests FAIL; the others PASS.

- [ ] **Step 3: `qml/Main.qml`.**
  - The six shortcuts after the `Esc` one, in the Shortcut block's comment's voice (Qt's, on both platforms, matching keys; these repeat while held, unlike the toggles):

```qml
// The picture adjustments (REQ-UI-003): by 1 per press, repeating while
// held, panel open or closed alike; the values stop at -100 and 100.
Shortcut {
    sequence: "1"
    enabled: mpvPlayer.hasFile && !mpvPlayer.tracksLoading
    autoRepeat: true
    onActivated: mpvPlayer.stepAdjustment("contrast", -1)
}
```

    …and the same for `2` to `6` as the test's table says (`stepAdjustment("contrast", 1)`, `stepAdjustment("brightness", -1)`, …).
  - The save debounce after the Shortcut block (Task 7's panel and these shortcuts alike): one `Timer`, not one per `Controls` — both full-screen overlays hold their own `Controls`, so one here is the only one that covers everything — restarted on every change of the three values, and writing `state.json` once the user stops (AC-PLAY-010.4):

```qml
// The save debounce (AC-PLAY-010.4): one timer for the whole app — both
// full-screen overlays hold their own Controls, so one here covers the
// panel's sliders and the keys alike — restarted on every change of the
// three values, and it writes state.json once the user stops.
Timer {
    id: adjustmentsSaveTimer
    interval: 600
    onTriggered: mpvPlayer.saveAdjustments()
}
Connections {
    target: mpvPlayer
    function onAdjustBrightnessChanged() { adjustmentsSaveTimer.restart() }
    function onAdjustContrastChanged() { adjustmentsSaveTimer.restart() }
    function onAdjustGammaChanged() { adjustmentsSaveTimer.restart() }
}
```

  - `contrastMenu`'s title becomes `qsTr("&Contrast ratio")`; its comment keeps naming REQ-PLAY-009.

- [ ] **Step 4: Run the tests and the PR checks** → all PASS.

- [ ] **Step 5: Check by hand**, windowed and in full screen: each key steps its value by 1 with the panel closed (the panel shows the new value when opened); holding a key repeats; a menu or dialog open, the keys go to it (AC-UI-003.3); a Russian layout steps the same key (AC-UI-003.7); the values stop at -100 and 100; drag a slider and watch `state.json`: it changes once the drag stops, not at each step (AC-PLAY-010.4); Play → Contrast ratio opens as before and marks the value in effect.

- [ ] **Step 6: Commit.**

```bash
git add qml/Main.qml tests/main_window.rs
git commit -m "Keys 1 to 6 adjust the picture, and the menu says Contrast ratio

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 9: The docs

**Files:**
- Modify: `docs/product/glossary.md`, `docs/product/mvp.md`, `README.md`

**Interfaces:**
- Produces: the glossary's four terms; the MVP and the README naming the Contrast ratio menu, the panel and the shortcuts where they list them.

- [ ] **Step 1: `docs/product/glossary.md`.** In the Playback group: rename **Saved contrast** to **Saved contrast ratio** (the **Play → Contrast ratio** choice kept with a file in `state.json` under the key `contrast`, and applied when it is next opened; a file without one plays with the `target-contrast` of `mpv.conf`), and add **Picture adjustments** (the brightness, contrast and gamma values the viewer adjusts for the current file, with mpv's options of the same names; REQ-PLAY-010) and **Saved adjustments** (the three values kept with a file in `state.json` and applied when it is next opened; a value at its default is not kept). In the Main window group: add **Adjustment panel** (the row of the three sliders in the control bar, opened by the Picture adjustments button; REQ-UI-002), and the **Control bar** entry gains the panel. Each new term has its _Avoid_ list, as the group's others do.

- [ ] **Step 2: `docs/product/mvp.md`.** The **Contrast.** section becomes **Contrast ratio.** and its entry reads **Play → Contrast ratio**; after it, a short **Picture adjustments.** entry: the adjustment panel's three sliders and the keys 1 to 6, each file remembering its values (REQ-PLAY-010, issue #96). The keyboard table under **Keyboard and mouse.** gains the rows `1 / 2`, `3 / 4`, `5 / 6` (status "new"). _(The index's rule that `mvp.md` is not updated for 0.5.0 is for the 0.5.0 plans; the spec names this file, so it is updated here.)_

- [ ] **Step 3: `README.md`.** The `target-contrast` paragraph (~line 540) names **Play → Contrast ratio**; the Licences paragraph (~line 604) says eleven icons instead of eight. The README lists no keyboard shortcuts, so none is added; if the builder mentions the panel elsewhere (the control bar's description), it says Picture adjustments and the keys 1 to 6.

- [ ] **Step 4: Commit.**

```bash
git add docs/product/glossary.md docs/product/mvp.md README.md
git commit -m "The docs describe the picture adjustments and the Contrast ratio

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
```

---

### Task 10: The checks, the owner check and the pull request

**Files:** none (this task verifies the plan's last task).

- [ ] **Step 1: The PR checks**, on Windows and, with `KINOTEKA_DEPS=$HOME/kinoteka-deps` exported for a build against the pinned libraries, on Linux (the `linux-dev` skill says how): `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo xtask check-version`. All PASS.

- [ ] **Step 2: Hand checks**, on Windows and on KDE Wayland, with an HDR and an SDR file (`./scripts/run.ps1` / `scripts/run.sh`; on Linux also against Fedora's Qt):
  - Each value changes the picture live, in both renderers (`gpu-next` on Windows, `libmpv` on Linux), for SDR and HDR alike (AC-PLAY-010.1, AC-PLAY-010.6).
  - The panel's animation doesn't make the video flicker, in the window and in full screen.
  - The panel works in full screen: it hides and returns with the controls, the hover area covers it while it is open, and dragging a slider keeps the controls open until release (AC-UI-002.15).
  - The anti-goal: a file nobody adjusted looks exactly as it does on a build from before this plan — compare the same frame side by side, with `mpv.conf` at its defaults and with a `brightness=` in it (the notch then stays at 0 while the picture follows `mpv.conf`, AC-PLAY-010.2).
  - Saving: adjust a file, open another, come back — each file keeps its own values; set one back to its default and restart — `state.json` no longer holds it, and the file follows `mpv.conf` for it; quit mid-drag — the value is still there after the restart (the shutdown save); a URL plays and takes no saved values, and none are written for it (AC-PLAY-010.3).
  - The keys 1 to 6 with the panel closed, holding one, and a Russian layout (AC-UI-003.10, AC-UI-003.7).
  - The bar at 640 px with the panel open: nothing overlaps, no button moves (AC-UI-002.1, AC-UI-002.14).

- [ ] **Step 3: Owner check** (the spec's Checks): the owner runs the same hand checks on their machines — Windows and KDE Wayland, with an HDR and an SDR file — and approves the picture's behaviour and the panel's feel.

- [ ] **Step 4: Pull request.** Title as a commit message: `Brightness, contrast and gamma can be adjusted per file from a panel in the control bar`. The description links the spec and the issue and says:

```
Closes #96
```

It merges only once `picture-adjustments-design` has merged into `master` (Global Constraints).