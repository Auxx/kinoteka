# About Window Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 19 of [the MVP index](2026-11-29-00-mvp-roadmap.md): Help →
About Kinoteka opens a non-modal window with the Kinoteka version and the
libmpv version.

**Architecture:** The player exposes the two strings as constant-ish
properties (the mpv version is only known once mpv has started). `About.qml`
is a separate `Window` — not a `Dialog` drawn in the main window's scene,
which would sit under the video (D-1.2) — created once and brought forward on
later opens.

**Tech Stack:** Qt Quick `Window`.

**Spec:** `docs/requirements/main-window.md` REQ-UI-001 (Help), REQ-UI-004.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Text (REQ-UI-004, plan 16): `Kinoteka {version}` and
  `libmpv {mpv-version}`; a `Close` button. `{version}` is
  `env!("CARGO_PKG_VERSION")`. Before mpv has started, the mpv line reads
  `libmpv (not started)`.
- The window: title `About Kinoteka`, `transientParent` the main window,
  `modality: Qt.NonModal`, fixed size from its content, not resizable.
  Opening it again calls `raise()` and `requestActivate()` on the existing
  one.
- The text is selectable, so a user can copy versions into a bug report.
  _(Plan's call.)_

## Review Focus

- **About over a playing video** stays usable and the video keeps playing →
  step 4.
- **About opened twice** → one window, brought forward → step 4.
- **Closing the main window with About open** → both close, shutdown runs
  once → step 4.
- **Full screen** (the menu bar is hidden) → nothing to check; About is only
  reachable from the menu.
- **A long git-describe mpv version** fits without clipping → step 4 on
  Windows (`v0.42.0-38-gbcde6b93c`).

---

### Task 1: The window

**Files:**

- Create: `qml/About.qml`
- Modify: `src/bridge/player.rs`, `qml/Main.qml`, `build.rs` (QML file list),
  `docs/product/mvp.md`

**Interfaces:**

- Consumes: `PopupMenu` (plan 17).
- Produces (QML): `Player` properties `appVersion: string` (constant),
  `mpvVersion: string` (set once in `attach_video`).

- [ ] **Step 1: Write the failing test** in `src/lib.rs`:
      `app_version_is_the_crate_version` — `kinoteka::app_version() ->
      &'static str` returns `env!("CARGO_PKG_VERSION")`, which the property
      and plan 04's startup log line use.
- [ ] **Step 2: Run it and see it fail** — `cargo test app_version`.
- [ ] **Step 3: Implement** the function and both properties; the Help menu
      with `&About Kinoteka`; `About.qml`.
- [ ] **Step 4: Run the app**: open About while a file plays. Expected: a
      separate window above the main one, the two lines, the video playing
      and controllable; About again — the same window comes forward; select
      and copy the mpv line; close the main window — both close, no errors
      in the log.
- [ ] **Step 5: Check and commit** — as in the index's "Verifying"; MVP
      "3. Main window" note "About built"; set this plan's row to **Done**;
      commit `feat: About window`.
