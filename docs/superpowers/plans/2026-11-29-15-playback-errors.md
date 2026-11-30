# Playback Errors Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 15 of [the MVP index](2026-11-29-00-mvp-roadmap.md): a file
that can't be played, and a recent file that no longer exists, show a
non-modal message with the file name and the reason. Nothing skips on to the
next file.

**Architecture:** The player emits one signal with a title and a text; the
texts come from a pure function so they can be tested. QML shows them in a
`MessageDialog` (QtQuick.Dialogs), which is a native dialog on Windows and
KDE, so it is its own window above the video (D-1.2). One dialog: a second
error replaces the first one's text. _(Plan's calls.)_

**Tech Stack:** QtQuick.Dialogs `MessageDialog`.

> **As built:** a plain QML `Window` (transient to the main window,
> `Qt.Dialog`, a `Label` with `textFormat: Text.PlainText`) instead of
> `MessageDialog`. On KDE Plasma there is no native message dialog, and Qt's
> fallback renders the text as markup when it looks like HTML, so `<b>.mkv`
> showed as a bold `.mkv` with the blank line lost (AC-PLAY-008.5).

**Spec:** `docs/requirements/playback.md` REQ-PLAY-008, REQ-PLAY-005 (the
missing recent file).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Copy _(plan's call)_, with `{name}` the file name (not the full path) and
  `{reason}` mpv's error string:
  - can't play — title `Can't play this file`, text `{name}` + blank line +
    `mpv says: {reason}`;
  - missing recent file — title `File not found`, text `{name}` + blank line +
    `It may have been moved or deleted. It has been removed from Recent
    files.`
- `modality: Qt.NonModal`; buttons: `OK` only.
- Every message is also logged at `error` with the full path.

## Review Focus

- **A file that fails during auto-advance** shows the message and the player
  stays idle on it, with Previous enabled → Task 2 step 4.
- **Two errors in a row** (a broken file then another) → one dialog with the
  last text → Task 2 step 4.
- **The dialog while in full screen** shows above the video on both
  platforms → Task 2 step 4 (owner on the other platform).
- **A name with characters that look like markup** (`<b>.mkv`) is shown as
  text → `MessageDialog.text` is plain text; Task 1 test
  `names_are_not_markup` keeps the name unchanged.
- **The file is opened from the command line and fails** → same message →
  Task 2 step 4.

---

### Task 1: The texts

**Files:**

- Create: `src/messages.rs`
- Modify: `src/lib.rs`

**Interfaces:**

- Produces: `pub struct Message { pub title: String, pub text: String }`;
  `messages::cannot_play(path: &Path, reason: &str) -> Message`;
  `messages::recent_file_missing(path: &Path) -> Message`.

- [ ] **Step 1: Write the failing tests**: `ac_play_008_1_cannot_play_text`
      (exact copy for `C:\x\Ep 1.mkv` / `/x/Ep 1.mkv` and `unrecognized file
      format`); `ac_play_008_2_missing_text`; `names_are_not_markup`.
- [ ] **Step 2: Run them and see them fail** — `cargo test messages`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: error message texts`

---

### Task 2: Showing them

**Files:**

- Create: `qml/ErrorDialog.qml`
- Modify: `src/bridge/player.rs`, `qml/Main.qml`, `build.rs` (QML file list),
  `docs/product/mvp.md`

**Interfaces:**

- Consumes: `current_path` (plan 11), `openRecent` (plan 12).
- Produces (QML): signal `errorOccurred(title: string, text: string)` on
  `Player`; `ErrorDialog` with a `show(title, text)` function.

- [ ] **Step 1: Emit**: on `EndFile { error: Some(reason) }` emit
      `cannot_play(current_path, reason)`; in `openRecent` for a missing file
      emit `recent_file_missing` after removing it. Log each.
- [ ] **Step 2: Show**: `ErrorDialog.qml` wraps `MessageDialog` with the
      settings above; `Main.qml` connects `onErrorOccurred` to it.
- [ ] **Step 3: Add the file** to the QML module list in `build.rs`.
- [ ] **Step 4: Run the app**: open a text file renamed to `bad.mkv` —
      expected: the message, the UI idle, Kinoteka usable with the dialog
      still open; put `bad.mkv` between two good files and let the first end
      — expected: the message, no skip; open a second bad file with the
      dialog open — one dialog, new text; repeat in full screen; start with
      `kinoteka bad.mkv`. For the missing recent file, plan 17 adds the menu:
      call `openRecent(0)` from a temporary `Shortcut` (not committed) after
      deleting the newest recent file — expected: the message and the list
      shorter by one.
- [ ] **Step 5: Check and commit** — as in the index's "Verifying"; MVP
      "2. Playback" row **Built**; set this plan's row to **Done**; commit
      `feat: show playback errors`.
