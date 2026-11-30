# Requirements: Main Window Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 16 of [the MVP index](2026-11-29-00-mvp-roadmap.md): write
`docs/requirements/main-window.md` for MVP area 3.

**Architecture:** Docs only, in the format plan 01 set. The "Open with"
registration in MVP area 3 is packaging work and goes to REQ-PKG-001 (plan
22); the command line stays here.

**Tech Stack:** Markdown.

**Spec:** `docs/product/mvp.md` "In scope" § 3; `docs/architecture/decisions.md`
D-1.1, D-1.2, D-3.1.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- The format of `docs/requirements/releases.md` (plan 01).
- Decisions the later plans make, written in now for the owner's review
  _(plan's calls)_:
  - Icons come from the platform's icon theme by their freedesktop names
    (Segoe Fluent Icons on Windows, the user's theme on Linux), with
    Breeze's copies bundled as the fallback; tinted with the style's
    text colour. (Owner decision, 2026-11-30, replacing a bundled set drawn
    for Kinoteka.)
  - Shortcuts are bound twice: as Qt shortcuts, and as mpv key bindings on
    Windows for when mpv's video window has the focus (as F11 and Esc are
    now). Moving Windows input to Qt (D-3.1) stays deferred.
  - The menu entries' text: `&File` → `&Open…` `Ctrl+O`, `&Recent files`,
    `&Edit mpv.conf`, `E&xit`; `&Play` → `&Audio track`, `&Subtitle track`;
    `&Help` → `&About Kinoteka`. Recent files ends with `&Clear list`.
  - With no file loaded, the track submenus are disabled.
  - The About window shows two lines: `Kinoteka {version}` and
    `libmpv {mpv-version}` (mpv's own string, e.g. `mpv v0.42.0-38-gbcde6b93c`),
    and a Close button.

## Review Focus

- **Shortcuts while the video has the focus on Windows** → AC-UI-003.2
  names it.
- **Space while a menu is open** goes to the menu, not Play/Pause →
  AC-UI-003.3.
- **The Recent files menu with names that repeat** (two `S01E01.mkv` in
  different folders) → the tooltip has the full path, AC-UI-001.3.
- **The full-screen bar** has every control the windowed bar has →
  AC-UI-002.3.
- **About opened twice** → one window, brought forward, AC-UI-004.2.

---

### Task 1: The requirement file

**Files:**

- Create: `docs/requirements/main-window.md`
- Modify: `docs/requirements/README.md`, `docs/product/glossary.md`,
  `docs/product/mvp.md`

**Interfaces:**

- Produces the IDs plans 17 to 21 cite:

| ID         | Title              | MVP points it covers (area 3)                                                 |
| ---------- | ------------------ | ----------------------------------------------------------------------------- |
| REQ-UI-001 | Menu bar           | File, Play, Help and their entries; submenus; D-1.2 for every popup           |
| REQ-UI-002 | Control bar        | Seek bar, the buttons and their order, time, Mute, volume; icons; full screen |
| REQ-UI-003 | Keyboard and mouse | The shortcut table, where they work                                           |
| REQ-UI-004 | About window       | Non-modal, the versions, one window                                           |
| REQ-UI-005 | Command line       | A file on the command line opens it (through the same route as Open)          |

- [ ] **Step 1: Write `docs/requirements/main-window.md`** with the five
      requirements and the plan's calls above, each marked _(My call.)_.
- [ ] **Step 2: Add glossary terms**: **menu bar**, **control bar**,
      **full-screen controls**, **About window**.
- [ ] **Step 3: Add the row** to `docs/requirements/README.md`.
- [ ] **Step 4: Update the status**: MVP "In scope" § 3 links the file; row
      "3. Main window" **In progress**, note "Requirements written".
- [ ] **Step 5: Commit** — `docs: requirements for the main window`; set this
      plan's row to **Done**. The owner reviews before plans 17 to 21 start.
