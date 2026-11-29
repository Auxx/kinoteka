# Requirements: Configuration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 03 of [the MVP index](2026-11-29-00-mvp-roadmap.md): write
`docs/requirements/configuration.md` for MVP area 1 (`mpv.conf`), and NF-1
(Kinoteka's log) in `docs/architecture/non-functional.md`.

**Architecture:** Docs only, in the format plan 01 set. The MVP says ignored
options are "written to Kinoteka's log" and its risks ask for the libmpv
build, hwdec and colour tag to be logged, but no document says where the log
is: NF-1 does. _(Plan's call: the log is a quality attribute, not a user
feature, so it goes in non-functional.md.)_

**Tech Stack:** Markdown.

**Spec:** `docs/product/mvp.md` "In scope" § 1, "Risks" (HDR inside the
packages, MSIX virtualisation).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- The format of `docs/requirements/releases.md` (plan 01).
- Folders, as the plans build them _(plan's call, stated in REQ-CONF-001 and
  NF-1)_:
  - **configuration folder**: `%APPDATA%\Kinoteka` /
    `$XDG_CONFIG_HOME/Kinoteka` — holds `mpv.conf` only;
  - **data folder**: `%LOCALAPPDATA%\Kinoteka` /
    `$XDG_DATA_HOME/Kinoteka` (normally `~/.local/share/Kinoteka`) — holds
    `state.json`, `kinoteka.log` and mpv's filtered copy of `mpv.conf`
    (`mpv/mpv.conf`). The MVP lets the state live "in the same folder or the
    platform's data folder"; recent files and positions are per machine, so
    the local data folder.

## Review Focus

- **A broken `mpv.conf`** (bad syntax, unknown option, unreadable file) never
  stops Kinoteka → AC-CONF-003.2 and .3.
- **`no-osc`, `--vo=…`, `fs`** are the same options as `osc`, `vo`,
  `fullscreen`, and are ignored too → AC-CONF-004.2.
- **An ignored option inside a `[profile]`** is ignored → AC-CONF-004.3.
- **The user deletes `mpv.conf`** → it is created again on the next start,
  AC-CONF-002.4.
- **The log when there is no console** (the Windows GUI build) → NF-1.1
  puts it in a file.

---

### Task 1: The requirement file

**Files:**

- Create: `docs/requirements/configuration.md`
- Modify: `docs/requirements/README.md`, `docs/architecture/non-functional.md`,
  `docs/product/glossary.md`, `docs/product/mvp.md`

**Interfaces:**

- Produces the IDs plans 04 to 07 and 17 cite:

| ID           | Title                 | MVP points it covers (area 1)                                                    |
| ------------ | --------------------- | -------------------------------------------------------------------------------- |
| REQ-CONF-001 | Configuration folder  | "Location": the folders above, from a library call, Flatpak's own folder         |
| REQ-CONF-002 | Default `mpv.conf`    | "First start": created when missing, the content, `hwdec` choice, never rewritten |
| REQ-CONF-003 | Loading `mpv.conf`    | mpv's syntax with profiles; a bad line is logged and skipped; startup never fails |
| REQ-CONF-004 | Ignored options       | The list (with `no-`, `--` and alias forms), profiles, the log line, the README  |
| REQ-CONF-005 | Edit mpv.conf         | The menu action, the editor fallback, takes effect next start                    |

- NF-1 "Diagnostics" in `non-functional.md`:
  - **NF-1.1** Kinoteka writes its log to `kinoteka.log` in the data folder,
    replaced at each start, and to stderr.
  - **NF-1.2** At startup the log records the Kinoteka version, `mpv-version`,
    `ffmpeg-version`, the configuration and data folders, and every ignored
    `mpv.conf` option with its line number.
  - **NF-1.3** When a file's video starts, the log records `hwdec-current`;
    on Linux also the colour tag sent to the compositor and whether it was
    accepted.

- [ ] **Step 1: Write `docs/requirements/configuration.md`** with the five
      requirements. REQ-CONF-004 carries the MVP's starting list of ignored
      options and says the authoritative list is `IGNORED` in
      `src/conf/filter.rs` (plan 06), mirrored in the README.
- [ ] **Step 2: Write NF-1** in `non-functional.md`, replacing the template's
      `NF-1: <Area>` placeholder, and add its "Consequences for the
      architecture" bullet: "no `eprintln!` after plan 04; one logger".
- [ ] **Step 3: Add glossary terms**: **configuration folder**, **data
      folder**, **ignored option**, **filtered copy**.
- [ ] **Step 4: Add the row** to `docs/requirements/README.md`.
- [ ] **Step 5: Update the status**: MVP "In scope" § 1 links the file; the
      "1. Configuration" row is **In progress**, note "Requirements written".
- [ ] **Step 6: Commit** — `docs: requirements for configuration`; set this
      plan's row to **Done**. The owner reviews before plan 04 starts.
