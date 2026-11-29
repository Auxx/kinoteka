# Requirements: Playback Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 08 of [the MVP index](2026-11-29-00-mvp-roadmap.md): write
`docs/requirements/playback.md` for MVP area 2.

**Architecture:** Docs only, in the format plan 01 set.

**Tech Stack:** Markdown.

**Spec:** `docs/product/mvp.md` "In scope" § 2, and § 3's "Command line"
(opening a file from the command line is one of the routes resume applies to).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- The format of `docs/requirements/releases.md` (plan 01).
- Values the requirements fix, from the MVP: 20 recent files; "finished" is
  the last 5% of the duration or the end; the video extensions list; volume
  0–100.
- Decisions the later plans make, written into the requirements now so the
  owner reviews them _(plan's calls)_:
  - Paths are compared after `std::path::absolute`, and case-insensitively on
    Windows, so `C:\Films\A.mkv` and `c:\films\a.mkv` are one recent entry.
  - "Shows an error" (a file that can't be played, a missing recent file) is a
    non-modal message window with the file name and mpv's reason; the
    prototypes only log it.
  - Positions are saved when a file stops (another file opened, the app
    closed, the end reached) and also every 30 seconds while playing, so a
    crash or a logout loses at most 30 seconds.
  - A file whose extension isn't on the list still plays when opened; its
    folder list position is where its name sorts.

## Review Focus

- **Folder order ties**: `Ep 1.mkv` vs `ep 1.mp4` → AC-PLAY-001.2 says how
  ties order (case-insensitive name, then extension).
- **Leading zeros**: `01` vs `1` → AC-PLAY-001.1 orders them by number, then
  by the shorter run first. _(Plan's call.)_
- **Auto-advance over a file that fails** → AC-PLAY-003.3 (stops, shows the
  error).
- **A seek to the very end** counts as reaching the end → AC-PLAY-003.1 and
  AC-PLAY-004.3.
- **Opening the same file again** while it plays → AC-PLAY-004.1 (restarts
  from its saved position, which is now).

---

### Task 1: The requirement file

**Files:**

- Create: `docs/requirements/playback.md`
- Modify: `docs/requirements/README.md`, `docs/product/glossary.md`,
  `docs/product/mvp.md`

**Interfaces:**

- Produces the IDs plans 09 to 15 cite:

| ID           | Title                     | MVP points it covers (area 2)                                         |
| ------------ | ------------------------- | --------------------------------------------------------------------- |
| REQ-PLAY-001 | Folder list               | The files, extensions, natural order, ties, re-read when needed       |
| REQ-PLAY-002 | Previous and Next         | The neighbours; disabled at the ends and with no file                 |
| REQ-PLAY-003 | Auto-advance              | The next file at the end; stopping after the last; a failing file     |
| REQ-PLAY-004 | Resume                    | When positions are saved, every route resumes, finished files, cleanup |
| REQ-PLAY-005 | Recent files              | 20, newest first, no duplicates, missing files, survives restarts     |
| REQ-PLAY-006 | Audio and subtitle tracks | The lists, No audio / No subtitles, labels, mpv's initial pick         |
| REQ-PLAY-007 | Volume and mute           | Mute disables the slider's effect; both restored on start              |
| REQ-PLAY-008 | Playback errors           | The message window, and no skipping on                                 |

- [ ] **Step 1: Write `docs/requirements/playback.md`** with the eight
      requirements and the plan's calls above, each marked _(My call.)_.
- [ ] **Step 2: Add glossary terms**: **folder list**, **natural order**,
      **saved position**, **finished file**, **recent files**, **track**.
- [ ] **Step 3: Add the row** to `docs/requirements/README.md`.
- [ ] **Step 4: Update the status**: MVP "In scope" § 2 links the file; row
      "2. Playback" **In progress**, note "Requirements written".
- [ ] **Step 5: Commit** — `docs: requirements for playback`; set this plan's
      row to **Done**. The owner reviews before plans 09 to 15 start.
