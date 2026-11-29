# Previous, Next and Auto-Advance Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 11 of [the MVP index](2026-11-29-00-mvp-roadmap.md): Previous
and Next play the neighbouring files of the folder list, and a file that
reaches its end is followed by the next one.

**Architecture:** `Player` gets one route for opening a file, `open_path`,
which every way of opening uses (file dialog, command line, Previous/Next,
auto-advance, and later Recent files). It remembers the current path and
publishes whether neighbours exist. Auto-advance reacts to mpv's
`eof-reached` turning true (with `keep-open`, mpv stays on the last frame and
pauses there). The buttons are temporary text buttons in `Controls.qml`; plan
20 turns them into icons.

**Tech Stack:** as before.

**Spec:** `docs/requirements/playback.md` REQ-PLAY-002, REQ-PLAY-003.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Opening a file always starts it playing: `open_path` sends `set pause no`
  after `loadfile`, because mpv keeps the pause it had at the end of the
  previous file. _(Plan's call.)_
- `has_previous` / `has_next` are recomputed from `folder::neighbours` when a
  file loads and again right before Previous, Next or auto-advance acts (the
  folder may have changed).
- Auto-advance happens once per end: on the change of `eof-reached` from false
  to true, not on every repeated `true`.
- A file that fails never reaches `eof-reached`, so nothing advances past it
  (REQ-PLAY-003).

## Review Focus

- **Seeking to the very end** auto-advances, like playing to the end →
  Task 1 test `advances_when_eof_turns_true`.
- **The last file of the folder** stops on its last frame, Play restarts it
  as before → Task 2 step 5.
- **The next file is paused** after a keep-open end → Task 2 step 5 checks it
  plays.
- **A neighbour deleted between load and click** → `play_next` recomputes;
  if the file is gone mpv's load fails and the UI shows idle (plan 15 adds the
  message) → Task 2 step 5.
- **Repeated `eof-reached = true`** events don't skip two files → Task 1 test
  `advances_once_per_end`.

---

### Task 1: When to advance

**Files:**

- Modify: `src/playback.rs`

**Interfaces:**

- Produces: `PlaybackState::apply` returns `bool`, true when this event
  turned `eof` from false to true ("reached the end"); existing callers ignore
  it.

- [ ] **Step 1: Write the failing tests**: `advances_when_eof_turns_true`;
      `advances_once_per_end` (true, true → only the first is `true`);
      `eof_false_does_not_advance`; `new_file_resets_eof` (`EndFile` then
      `EofReached(true)` again → `true`).
- [ ] **Step 2: Run them and see them fail** — `cargo test playback`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: detect the end of a file`

---

### Task 2: Previous, Next and the end

**Files:**

- Modify: `src/bridge/player.rs`, `qml/Controls.qml`, `docs/product/mvp.md`

**Interfaces:**

- Consumes: `folder::neighbours` (plan 09); `PlaybackState::apply`'s result.
- Produces (QML): properties `hasPrevious: bool`, `hasNext: bool`;
  invokables `playPrevious()`, `playNext()`. Rust: `fn open_path(self:
  Pin<&mut Self>, path: PathBuf)` and `current_path: Option<PathBuf>` on
  `PlayerRust`, which plans 12 and 15 extend.

- [ ] **Step 1: Route every open through `open_path`**: `open_url`, the
      command-line file in `attach_video`. `load` becomes private to it.
- [ ] **Step 2: Add the properties and invokables**; set the properties on
      `FileLoaded`, and on an `EndFile` with an error recompute them from the
      failed file, which stays `current_path` (AC-PLAY-002.2, 003.3). Both
      are false only while `current_path` is `None`.
- [ ] **Step 3: Auto-advance**: in `handle_event`, when `apply` returns true
      and `neighbours(current).next` is `Some`, call `open_path` with it.
- [ ] **Step 4: Temporary buttons**: `Previous` and `Next` text buttons on
      either side of Play/Pause in `Controls.qml`, `enabled` from the
      properties, `focusPolicy: Qt.NoFocus`, same width as Play/Pause.
- [ ] **Step 5: Run the app** on a folder with `08.mkv` … `11.mkv` (short
      clips: `ffmpeg -f lavfi -i testsrc2=d=5 08.mkv` etc.). Expected:
      opening `08` disables Previous; Next goes to `09`; `09` playing to its
      end starts `10` playing (not paused); seeking to the end of `10` starts
      `11`; `11` stops at its end with Next disabled, and Play restarts it;
      deleting `10.mkv` while on `09` makes Next go to `11`. Check in the full
      screen controls too (they use `Controls.qml`).
- [ ] **Step 6: Check and commit** — as in the index's "Verifying"; MVP
      "2. Playback" note "Previous/Next and auto-advance built"; set this
      plan's row to **Done**; commit `feat: previous, next and auto-advance`.
