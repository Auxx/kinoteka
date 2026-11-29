# Keyboard Shortcuts Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 21 of [the MVP index](2026-11-29-00-mvp-roadmap.md): Space,
Alt+Enter and Ctrl+O work wherever the focus is in Kinoteka, on both
platforms; then the owner checks the whole MVP UI and HDR on development
builds.

**Architecture:** Two bindings per shortcut, as F11 and Esc have now. Qt
`Shortcut`s cover every Qt window (all input on Linux; menus, overlays and the
main window on Windows). On Windows mpv's video window takes the keyboard when
it has the focus, so mpv key bindings send a `script-message` that the player
turns into the same action. The message mapping, today `fs_request`, becomes
a general `ui_request`.

**Tech Stack:** as before.

**Spec:** `docs/requirements/main-window.md` REQ-UI-003.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Messages (constants in `src/mpv/config.rs`): `kinoteka-toggle-fullscreen`
  and `kinoteka-exit-fullscreen` (as now), plus `kinoteka-toggle-pause` and
  `kinoteka-open`.
- Windows mpv bindings, added to `mpv_keybindings()`: `SPACE` →
  `script-message kinoteka-toggle-pause`; `Alt+ENTER` →
  `script-message kinoteka-toggle-fullscreen`; `Ctrl+o` →
  `script-message kinoteka-open`. The existing three stay.
- Qt shortcuts in `Main.qml`, with the default `context: Qt.WindowShortcut`
  (not `ApplicationShortcut`: an open menu is its own window and must keep
  Space for itself; the Windows full-screen overlay doesn't take focus, so
  keys stay with the main window): `Space` →
  `togglePause()` (enabled when `hasFile`); `Alt+Return` and `Alt+Enter` →
  `toggleFullscreen()`; `Ctrl+O` is the Open action's (plan 17). F11 and Esc
  as now.
- `kinoteka-open` reaches QML as a `Player` signal `openRequested()`, which
  opens the file dialog.
- Every control in the bar keeps `focusPolicy: Qt.NoFocus` (the volume slider
  included), so Space is never eaten by a focused button or slider.

## Review Focus

- **Space with the video focused on Windows** (click the video first) →
  Task 2 step 3.
- **Space while a menu is open** goes to the menu, not Play/Pause → Task 2
  step 3.
- **Alt+Enter in full screen** leaves it, and the windowed size comes back →
  Task 2 step 3.
- **Ctrl+O in full screen** opens the dialog above the video, or leaves full
  screen first _(plan's call: the native dialog is its own window; if it
  shows under the video on either platform, `openRequested` leaves full
  screen before opening it)_ → Task 2 step 3.
- **Keyboard layouts** where `o` isn't on the same key (Cyrillic) → Qt maps
  shortcuts by layout; mpv binds by character → Task 2 step 3 with a Russian
  layout on Windows.

---

### Task 1: The messages

**Files:**

- Modify: `src/mpv/config.rs`, `src/playback.rs`

**Interfaces:**

- Produces: `pub enum UiRequest { ToggleFullscreen, ExitFullscreen,
  TogglePause, Open }` and `playback::ui_request(args: &[String]) ->
  Option<UiRequest>`, replacing `FsRequest` / `fs_request`; constants
  `MSG_TOGGLE_PAUSE`, `MSG_OPEN`.

- [ ] **Step 1: Update the tests**: `fullscreen_message_mapping` becomes
      `ui_message_mapping` with all four messages and an unknown one;
      `keybindings` (Windows) asserts the six bindings above.
- [ ] **Step 2: Run them and see them fail** — `cargo test`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: shortcut messages from mpv`

---

### Task 2: The shortcuts

**Files:**

- Modify: `src/bridge/player.rs`, `qml/Main.qml`, `qml/Controls.qml` (if a
  control lacks `NoFocus`), `docs/product/mvp.md`

**Interfaces:**

- Consumes: `UiRequest`, `ui_request`.
- Produces (QML): signal `openRequested()` on `Player`.

- [ ] **Step 1: Handle the requests** in `handle_event`: `TogglePause` →
      `toggle_pause`; `Open` → emit `openRequested`.
- [ ] **Step 2: Add the Qt shortcuts** and connect `onOpenRequested`.
- [ ] **Step 3: Run the app** on both platforms (owner on the one the
      implementer lacks). For each of Space, Alt+Enter, Ctrl+O, F11, Esc,
      double-click: with the main window focused, with the video clicked
      first, in full screen with the controls collapsed and expanded.
      Expected: each does its action once; Space with a menu open does not
      toggle playback; Ctrl+O in full screen shows the dialog where it can be
      used; on Windows with a Russian layout, Ctrl+O still opens the dialog
      (if mpv doesn't fire, the Qt shortcut does when Qt has focus — note
      what happens in the pull request).
- [ ] **Step 4: Commit** — `feat: Space, Alt+Enter and Ctrl+O everywhere`

---

### Task 3: Owner checkpoint — the MVP UI on development builds

**Files:**

- Create: `docs/release/checkpoint-dev-builds.md`
- Modify: `docs/product/mvp.md`

- [ ] **Step 1: The owner plays** an HDR10 file and an SDR file on Windows
      (`scripts/run.ps1 -Release`) and Linux (`scripts/run.sh --release`),
      side by side with standalone mpv, windowed and full screen, and walks
      through every menu entry, control and shortcut of REQ-UI and every
      requirement of REQ-PLAY.
- [ ] **Step 2: Record** the result in `docs/release/checkpoint-dev-builds.md`:
      date, machines, libmpv versions (from the log), pass/fail per
      requirement, and each problem found. A problem becomes a fix in this
      pull request if small, else a new plan row in the index.
- [ ] **Step 3: Check and commit** — as in the index's "Verifying"; MVP
      "3. Main window" row **Built**; set this plan's row to **Done**; commit
      `docs: owner checkpoint on development builds`.
