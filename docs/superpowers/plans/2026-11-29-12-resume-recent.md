# Resume and Recent Files Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 12 of [the MVP index](2026-11-29-00-mvp-roadmap.md): every file
opened goes on the recent list and starts at its saved position; positions are
saved when a file stops and every 30 seconds while it plays; QML gets the list
to build the Recent files menu from (plan 17).

**Architecture:** `PlayerRust` owns an `AppState` (plan 10), loaded when the
player is created. `open_path` (plan 11) records the file that stops, adds the
new one, and loads it with mpv's per-file `start` option. The 30-second save
rides on `time-pos` events, so no timer is needed.

**Tech Stack:** as before; `cxx-qt-lib`'s `QStringList`.

**Spec:** `docs/requirements/playback.md` REQ-PLAY-004, REQ-PLAY-005 (the
missing-file message is plan 15).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Load command: `loadfile <path> replace -1 start=<seconds>` when there is a
  saved position, `loadfile <path> replace` otherwise. (mpv ≥ 0.38 takes the
  index argument; Windows has 0.42, Fedora 0.41.)
- A file stops, and `AppState::stopped` is called with mpv's last
  `time-pos`, `duration` and `eof`, when: another file is opened (before its
  `loadfile`), the file reaches its end (`at_end = true`), and `shutdown`
  runs. Then `state.json` is saved.
- `shutdown` saves `state.json` even with no file open (plan 14's volume
  relies on it).
- While a file plays (not paused), the position is saved when 30 s have
  passed since the last save, checked on each `time-pos` event.
- `recentFiles` holds full paths, newest first; plan 17 shows the file name.
- `openRecent(i)` on a file that no longer exists removes it from the list
  and logs a `warn`; plan 15 adds the message window.
- The `AppState` field on `PlayerRust` is `app_state`, next to the existing
  `state: PlaybackState`.

## Review Focus

- **Reopening the file that is playing** saves its position first, so it
  restarts where it is → Task 2 step 5.
- **A file opened for the first time** has no `start=` → Task 1 test
  `loadfile_without_a_position`.
- **A decimal comma locale**: `start=` must use a dot (`1164.2`, not
  `1164,2`); Rust's `to_string` does → Task 1 test `loadfile_with_a_position`.
- **Shutdown while paused** at a position still saves it → Task 2 step 5.
- **The state file can't be written** → playback goes on, `error` in the log →
  `save` errors are logged, never unwrapped.

---

### Task 1: The commands and the clock

**Files:**

- Modify: `src/playback.rs`

**Interfaces:**

- Produces: `playback::loadfile_command(path: &str, start: Option<f64>) ->
  Vec<String>`; `pub const SAVE_EVERY: Duration = Duration::from_secs(30)`;
  `playback::due_for_save(last: Instant, now: Instant) -> bool`.

- [ ] **Step 1: Write the failing tests**: `loadfile_without_a_position`
      (`["loadfile", p, "replace"]`); `loadfile_with_a_position`
      (`["loadfile", p, "replace", "-1", "start=1164.2"]`); `due_after_30s`;
      `not_due_before_30s`.
- [ ] **Step 2: Run them and see them fail** — `cargo test playback`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: load a file at a position`

---

### Task 2: The player

**Files:**

- Modify: `src/bridge/player.rs`, `docs/product/mvp.md`

**Interfaces:**

- Consumes: `AppState` (plan 10); `open_path`, `current_path` (plan 11);
  `app_dirs::data_dir()`.
- Produces (QML): property `recentFiles: QStringList`; invokables
  `openRecent(index: int)`, `clearRecent()`. Rust: `fn file_stopped(self:
  Pin<&mut Self>, at_end: bool)` (records and saves), which plan 14 also uses
  to save the volume.

- [ ] **Step 1: Load the state** in `PlayerRust::default()` and set
      `recent_files` from it.
- [ ] **Step 2: Record stops and opens** in `open_path` (stop the current
      file, `opened`, `loadfile_command` with `resume_position`), on the end
      (`apply` returned true, before auto-advance), and in `shutdown`; refresh
      `recent_files` after each change.
- [ ] **Step 3: Save every 30 s** in `handle_event` on `TimePos` when playing
      and `due_for_save`.
- [ ] **Step 4: Add `openRecent` and `clearRecent`.**
- [ ] **Step 5: Run the app** with a temp `KINOTEKA_DATA_DIR`. Expected:
      play a file to 1:00, open another, open the first again — it starts at
      1:00; pause at 2:00 and close Kinoteka — it starts at 2:00 next time;
      seek to the last 5% and open another — the first starts at 0:00 next
      time; open a file twice — it appears once; `state.json` has the list
      newest first; kill the process (Task Manager / `kill -9`) after 40 s of
      playing, start again and open that file — it resumes within 30 s of where
      it was (AC-PLAY-004.2).
- [ ] **Step 6: Check and commit** — as in the index's "Verifying"; MVP
      "2. Playback" note "Resume and recent files built (menu in plan 17)";
      set this plan's row to **Done**; commit `feat: resume and recent files`.
