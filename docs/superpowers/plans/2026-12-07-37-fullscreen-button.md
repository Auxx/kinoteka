# Full-Screen Button Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The control bar gets a **Full screen** icon button, just before
Mute, that toggles full screen; the full-screen controls get it too.

**Architecture:** QML only on the behaviour side: `qml/Controls.qml` gains
one `IconButton` calling the existing `Player::toggle_fullscreen`
(`toggleFullscreen()` in QML) and reading the existing `fullscreen`
property. Because `Controls.qml` is shared, the full-screen controls get
the button for free (AC-UI-002.3). Two Breeze icons join the bundled
fallbacks (REQ-UI-002, AC-UI-002.7), with a new test that every icon name
in `Controls.qml` is bundled, so a button can never be blank.

**Tech Stack:** QML (Qt 6.11, Qt Quick Controls), cxx-qt 0.10 build
(`build.rs`), Rust 2024 integration tests.

**Spec:** the owner's request (2026-12-07): "Add a button to controls bar
which toggles full screen mode. The new button should sit before "Mute"
button." — plus `docs/requirements/main-window.md` REQ-UI-002, which Task 1
amends.

## Global Constraints

- Row order (AC-UI-002.1, amended): Previous, Play/Pause, Next, the time
  text, the space, **Full screen**, Mute, the volume slider.
- Icons by freedesktop name: `view-fullscreen` while windowed,
  `view-restore` in full screen. _(My call: the names Qt's Windows icon
  engine maps to the Segoe Fluent "FullScreen" and "BackToWindow" glyphs,
  and Breeze has both.)_
- Tooltip says what a click does: `Full screen` while windowed,
  `Exit full screen` in full screen (wording as REQ-UI-003's "full screen",
  two words). _(My call.)_
- Not checkable (the icon already shows the state); no keyboard focus
  (`IconButton` sets `focusPolicy: Qt.NoFocus`); always enabled, with or
  without a file, like F11. _(My call.)_
- Bundled copies come unchanged from breeze-icons **v6.29.0** (commit
  `a806a2dbc75b9d7d089c2d0053bc5db46a31340a`), the release the six existing
  icons come from: `icons/actions/22/view-fullscreen.svg`,
  `icons/actions/22/view-restore.svg`.
- Glossary terms: "full screen", "control bar", "full-screen controls";
  never "fullscreen" in prose or UI text.
- Work on a branch `feat/fullscreen-button`. Never commit to `master`.
  Commit messages end with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Before each commit the PR checks pass locally: `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`.
- Never delete files with `rm`; move them aside and list leftovers for the
  owner.

## Review Focus

1. Click **Exit full screen** in the full-screen controls → the window
   returns to its windowed state (normal or maximised, as `Main.qml`'s
   `onFullscreenChanged` remembers) and the full-screen controls do not
   stay visible or leave a stuck tooltip (Task 2, Step 4 checks by hand).
2. Click **Full screen** in the windowed bar → the windowed bar's tooltip
   does not linger over the video in full screen, and the full-screen
   controls (now under the mouse at the bottom edge) fade in normally
   (Task 2, Step 4).
3. The window at its minimum width → one more button must still fit with
   nothing overlapping; the space shrinks first (AC-UI-002.1; Task 2,
   Step 4).
4. A platform theme without `view-fullscreen` / `view-restore` (the
   AppImage, a minimal Linux theme) → the bundled Breeze copy shows, never
   a blank button (AC-UI-002.7; Task 1 test
   `every_control_bar_icon_is_bundled`).
5. Space after clicking the button → still Play/Pause, not a second click
   on the button (no focus; Task 2, Step 4).

---

### Task 1: Requirements and bundled icons

**Files:**
- Modify: `docs/requirements/main-window.md` (REQ-UI-002 text,
  AC-UI-002.1, AC-UI-002.2)
- Modify: `docs/product/mvp.md:283-292` (control bar list)
- Create: `qml/icons/view-fullscreen.svg`, `qml/icons/view-restore.svg`
- Modify: `qml/icons/README.md` (table), `README.md:546` ("six icons" →
  "eight icons")
- Modify: `build.rs:37-44` (`qrc_resources` list), `build.rs:159`
  (`hicolor_icons` "actions" list)
- Test: `tests/control_bar_icons.rs` (new)

**Interfaces:**
- Produces: `qml/icons/view-fullscreen.svg` and `qml/icons/view-restore.svg`
  in the resources at `icons/<name>.svg` (relative to `Controls.qml`) and
  `:/icons/hicolor/22x22/actions/<name>.svg`.

- [ ] **Step 1: Amend REQ-UI-002**

  In the requirement text, the row reads "… empty space; **Full screen** as
  an icon button; **Mute** as an icon button; the volume slider (0–100)";
  add `view-fullscreen` and `view-restore` to the list of freedesktop names
  and "these six icons" → "these eight icons". Add a sentence: "Full screen
  toggles full screen, as F11 does (REQ-UI-003). (Owner request,
  2026-12-07.)"
  AC-UI-002.1: insert "Full screen," between "the remaining width," and
  "Mute". AC-UI-002.2: add "Full screen shows the full-screen icon and the
  tooltip `Full screen` while windowed, and the restore icon and `Exit full
  screen` in full screen." Mirror the row change in `docs/product/mvp.md`.

- [ ] **Step 2: Write the tests** in `tests/control_bar_icons.rs`

  A helper `fn assert_bundled(name: &str)`: `qml/icons/<name>.svg` exists
  (paths from `env!("CARGO_MANIFEST_DIR")`); `build.rs` contains
  `"qml/icons/<name>.svg"` and `"<name>"` (a plain `contains` is enough for
  the `hicolor_icons` list); `qml/icons/README.md` contains
  `` `<name>.svg` ``.
  A helper `fn control_bar_icon_names() -> BTreeSet<String>`: every
  double-quoted string on a line of `qml/Controls.qml` containing
  `iconName:` that matches `^[a-z]+(-[a-z]+)+$`.
  - `every_control_bar_icon_is_bundled`: the set is non-empty (6 names
    today) and `assert_bundled` holds for each. This one guards
    AC-UI-002.7 and passes already.
  - `full_screen_icons_are_bundled`: `assert_bundled("view-fullscreen")`
    and `assert_bundled("view-restore")`.

- [ ] **Step 3: Run them to verify**

  Run: `cargo test --test control_bar_icons`
  Expected: `every_control_bar_icon_is_bundled` PASS;
  `full_screen_icons_are_bundled` FAIL on the missing
  `qml/icons/view-fullscreen.svg`.

- [ ] **Step 4: Add the icons**

  Download the two SVGs from the pinned commit
  (`https://invent.kde.org/frameworks/breeze-icons/-/raw/<commit>/icons/actions/22/<name>.svg`)
  into `qml/icons/`, unchanged; read each before committing. Add rows to
  the README table (source paths as in Global Constraints). Add both paths
  to `build.rs`'s `qrc_resources` list and both names to the "actions"
  array in `hicolor_icons`. `index.theme` needs no change (`22x22/actions`
  exists).

- [ ] **Step 5: Run the test and the PR checks**

  Run: `cargo test --test control_bar_icons` → PASS; then the three PR
  checks → all pass.

- [ ] **Step 6: Commit**

```bash
git add docs/requirements/main-window.md docs/product/mvp.md README.md \
  qml/icons/view-fullscreen.svg qml/icons/view-restore.svg qml/icons/README.md \
  build.rs tests/control_bar_icons.rs
git commit -m "feat(ui): bundle the full-screen button's Breeze icons"
```

### Task 2: The Full screen button

**Files:**
- Modify: `qml/Controls.qml:5-7` (header comment), `qml/Controls.qml:107`
  (new button between the spacer `Item` and Mute)
- Test: `tests/control_bar_icons.rs`

**Interfaces:**
- Consumes: Task 1's bundled icons; QML `player.fullscreen` (bool, with
  `fullscreenChanged`) and `player.toggleFullscreen()`, both existing in
  `src/bridge/player.rs`.

- [ ] **Step 1: Extend the test**

  New test `ac_ui_002_1_full_screen_button_uses_both_icons`:
  `control_bar_icon_names()` contains `view-fullscreen` and `view-restore`.

- [ ] **Step 2: Run it to verify it fails**

  Run: `cargo test --test control_bar_icons`
  Expected: the new test FAILs on the missing `view-fullscreen`; the other
  two pass.

- [ ] **Step 3: Add the button**

  An `IconButton` right before Mute: `iconName` `view-restore` when
  `root.player.fullscreen`, else `view-fullscreen`; `tip` per Global
  Constraints; `onClicked: root.player.toggleFullscreen()`. Write both icon
  names as literal strings on the `iconName:` line (the test scans for
  them). Update the header comment's list ("…, the time, Full screen,
  Mute and the volume slider").

- [ ] **Step 4: Run the test, then check by hand on Linux**

  Run: `cargo test --test control_bar_icons` → PASS.
  Run: `scripts/run.sh <a video file>` and check, in order: the button sits
  left of Mute with the `view-fullscreen` icon and tooltip `Full screen`;
  a click enters full screen and the full-screen controls show the restore
  icon with `Exit full screen`; a click there leaves full screen to the
  previous (normal or maximised) state, with no leftover controls or
  tooltip; Space after each click still pauses/plays; at the minimum window
  width nothing overlaps; with no file, the button still works. Repeat once
  with `QT_QPA_PLATFORMTHEME=` unset/empty or in the AppImage to see the
  bundled icons. Note for the owner: the Windows check (Segoe glyphs
  `FullScreen`/`BackToWindow`) is theirs to run.

- [ ] **Step 5: PR checks and commit**

```bash
git add qml/Controls.qml tests/control_bar_icons.rs
git commit -m "feat(ui): Full screen button in the control bar"
```
