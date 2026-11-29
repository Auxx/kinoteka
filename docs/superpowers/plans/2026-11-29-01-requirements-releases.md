# Requirements: CI and Releases Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 01 of [the MVP index](2026-11-29-00-mvp-roadmap.md): write
`docs/requirements/releases.md`, the requirement file for MVP area 5 (CI and
releases), and set the format every later requirement file follows.

**Architecture:** Docs only. The MVP's area 5 points become numbered
requirements with testable acceptance criteria. No new decisions: a point that
the MVP marks _(My call.)_ keeps that mark.

**Tech Stack:** Markdown.

**Spec:** `docs/product/mvp.md`, "In scope" § 5 "CI and releases", "Exit
criteria" 3 and 4; `CLAUDE.md` (ID formats).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- IDs: requirements `REQ-REL-NNN`, criteria `AC-REL-NNN.N` (CLAUDE.md).
- Wording follows the glossary (`docs/product/glossary.md`); a new term the
  file needs goes into the glossary in the same task.
- Every MVP point of area 5 lands in exactly one requirement. Nothing is added
  that the MVP doesn't say.

## Review Focus

- **No direct pushes to `master`**, from the tool or from CI, other than the
  tag → REQ-REL-003 and 004 criteria say so in words a reviewer can check.
- **A tag that doesn't match `Cargo.toml`** stops the release build →
  AC-REL-002.1.
- **A release PR merged twice, or a tag that already exists** creates nothing
  → AC-REL-004.2.
- **The tool on a stale or dirty `master`** refuses → AC-REL-003.1.
- **The version check covers every file** that carries a version, including
  ones later plans add → REQ-REL-005 names the list as "every file listed in
  the tool", not a fixed list.

---

### Task 1: The requirement file

**Files:**

- Create: `docs/requirements/README.md`, `docs/requirements/releases.md`
- Modify: `docs/product/glossary.md`, `docs/product/mvp.md`

**Interfaces:**

- Produces: the IDs below, which plans 02, 25, 28, 30 and 31 cite.

| ID          | Title                  | MVP points it covers (area 5)                                           |
| ----------- | ---------------------- | ----------------------------------------------------------------------- |
| REQ-REL-001 | PR checks              | "PR checks": triggers, both runners, the four checks                    |
| REQ-REL-002 | Release build          | "Release build": the tag check, four packages, a published release      |
| REQ-REL-003 | Preparing a release    | "Release tool → Prepare": refusals, the bump, the files, the release PR  |
| REQ-REL-004 | Tagging a release      | "Release tool → Tag": the tag on merge, the release build, a manual tag |
| REQ-REL-005 | Version check          | "Version check", and that the PR checks and release build run it        |

- [ ] **Step 1: Write `docs/requirements/README.md`**: one paragraph saying
      the requirement files are the source of truth for behaviour, the ID
      formats, the rule that _(My call.)_ marks carry over from the MVP, and a
      table of files (`releases.md`, area "CI and releases", range `REQ-REL`),
      to which plans 03, 08, 16 and 22 add their rows.
- [ ] **Step 2: Write `docs/requirements/releases.md`** in this shape, which
      every later requirement file copies:
  - title, `> Status: **Draft**`, one paragraph on scope with a link to the
    MVP area;
  - per requirement: `## REQ-REL-NNN: <Title>`, a short statement of the
    behaviour, then `**Acceptance criteria**` as a list of
    `- **AC-REL-NNN.N** <one checkable sentence>`;
  - `## Open questions` at the end ("None at the moment." when empty).
- [ ] **Step 3: Add glossary terms** the file uses: **release pull request**,
      **release build**, **version check**, **PR checks**. Replace the
      template's `<Area>` placeholder group.
- [ ] **Step 4: Self-check.** Each MVP area 5 bullet maps to a criterion;
      each criterion can be checked by running something or reading a
      workflow; no criterion uses a word the glossary marks _Avoid_.
- [ ] **Step 5: Update the status**: in `docs/product/mvp.md` "In scope" § 5,
      replace "(REQ-REL, to be written)" with a link to the file; set the
      "5. CI and releases" row to **In progress** with the note "Requirements
      written".
- [ ] **Step 6: Commit** — `docs: requirements for CI and releases`; set this
      plan's row to **Done** in the same commit. The owner reviews the pull
      request before plan 02 starts.
