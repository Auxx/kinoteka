# Version Check Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 28 of [the MVP index](2026-11-29-00-mvp-roadmap.md): `cargo
xtask check-version` fails when any file that carries Kinoteka's version
disagrees with `Cargo.toml`, and the PR checks and the release build run it.

**Architecture:** A second package, `xtask`, in a Cargo workspace with
`kinoteka`; `.cargo/config.toml` aliases `cargo xtask`. It doesn't depend on
Qt, so it builds in seconds anywhere. One table, `CARRIERS`, lists every
version carrier with how to read and write it; the check reads them, and the
release tool (plan 30) writes them, so the two can't drift. Plan 29 adds the
Flatpak's carrier, if any, and a pin check.

**Tech Stack:** `toml_edit = "0.22"`, `semver = "1"`, `regex = "1"`,
`time = "0.3"` (today's date for the metainfo) — xtask only.

**Spec:** `docs/requirements/releases.md` REQ-REL-005, REQ-REL-001 (the PR
check runs it), REQ-REL-002 (the release build runs it).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Workspace: root `Cargo.toml` gets `[workspace] members = [".", "xtask"]`;
  `kinoteka` stays the root package. `.cargo/config.toml`: `[alias] xtask =
  "run --quiet --package xtask --"`.
- Carriers, with `X.Y.Z` the version in `Cargo.toml`:
  - `Cargo.toml` `package.version` — the source of truth;
  - `Cargo.lock`, the `kinoteka` package entry;
  - `packaging/windows/AppxManifest.xml`, `Identity/@Version` = `X.Y.Z.0`;
  - `packaging/linux/org.hexmode.Kinoteka.metainfo.xml`, the first
    (newest) `<release version="X.Y.Z" …>`.
- Output on failure, one line per disagreeing carrier: `<file>: found
  <value>, expected <value>`; exit code 1. On success: `version X.Y.Z: <n>
  files agree`.
- The XML carriers are read and written with anchored regular expressions on
  the one attribute, keeping every other byte of the file. _(Plan's call: no
  XML library, so a rewrite never reformats the file.)_ Writing the metainfo
  adds a new `<release version="X.Y.Z" date="YYYY-MM-DD"/>` (today, UTC)
  before the existing ones, so the release history grows; the MSIX and
  `Cargo.toml` are replaced in place.

## Review Focus

- **`Cargo.lock` not updated** after a manual `Cargo.toml` edit → Task 1 test
  `lock_mismatch_is_reported`.
- **The MSIX fourth part** must be `0` → Task 1 test
  `msix_fourth_part_must_be_zero`.
- **The metainfo with several releases** checks the newest (first) one only →
  Task 1 test `only_the_newest_release_counts`.
- **A pre-release version** (`1.0.0-rc.1`) can't go into the MSIX, which
  takes four numbers only → Task 1 test `pre_release_is_refused` (the check
  fails with a clear message; the MVP ships plain `X.Y.Z`).
- **The xtask build needs nothing from the app** (no Qt) → Task 2 step 2
  runs it in a job without Qt.

---

### Task 1: The carriers

**Files:**

- Create: `xtask/Cargo.toml`, `xtask/src/main.rs`, `xtask/src/version.rs`,
  `.cargo/config.toml`
- Modify: `Cargo.toml`, `Cargo.lock`

**Interfaces:**

- Produces: `pub struct Carrier { pub path: &'static str, pub read: fn(&str)
  -> Option<String>, pub write: fn(&str, &semver::Version, time::Date) ->
  String }` and `pub const CARRIERS: &[Carrier]` (excluding `Cargo.toml`,
  which `read_root` / `write_root` handle); `version::check(root: &Path) ->
  Result<Version, Vec<String>>`; `version::write_all(root: &Path, v: &Version,
  date: time::Date) -> io::Result<()>` for plan 30. Subcommand
  `check-version`.

- [ ] **Step 1: Write the failing tests** (on temp copies of the real
      files): `ac_rel_005_1_all_agree`; `lock_mismatch_is_reported`;
      `msix_mismatch_is_reported`; `msix_fourth_part_must_be_zero`;
      `metainfo_mismatch_is_reported`; `only_the_newest_release_counts`;
      `pre_release_is_refused`; `write_all_then_check_agrees` (write 1.2.3,
      check → `Ok(1.2.3)`); `write_keeps_other_bytes` (only the version
      attribute changes in the MSIX); `write_adds_a_metainfo_release` (the
      old `<release>` stays, the new one is first with the given date —
      `write` takes the date as a parameter so the test is fixed).
- [ ] **Step 2: Run them and see them fail** — `cargo test -p xtask`.
- [ ] **Step 3: Implement**; set up the workspace and alias.
- [ ] **Step 4: Run them and see them pass** — same command, then `cargo
      xtask check-version` on the repository — expected: `version 0.1.0: 3
      files agree`.
- [ ] **Step 5: Commit** — `feat: cargo xtask check-version`

---

### Task 2: In CI

**Files:**

- Modify: `.github/workflows/checks.yml`, `.github/workflows/release.yml`,
  `README.md`, `docs/product/mvp.md`

- [ ] **Step 1: PR checks**: a small `version` job on `ubuntu-24.04` (Rust
      only, no Qt) running `cargo xtask check-version`; the `windows` and
      `linux` jobs' `cargo clippy` / `cargo test` now cover the workspace
      (`--workspace`).
- [ ] **Step 2: Release build**: the `check` job runs it too, after the tag
      check. Push a branch with the MSIX version changed by hand — expected:
      the `version` job fails with the one line; revert.
- [ ] **Step 3: Document** in the README "Checks" section.
- [ ] **Step 4: Check and commit** — as in the index's "Verifying"; MVP
      "5. CI and releases" note "Version check built"; set this plan's row
      to **Done**; commit `ci: version check`.
