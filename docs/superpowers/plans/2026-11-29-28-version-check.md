# Version Check Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 28 of [the MVP index](2026-11-29-00-mvp-roadmap.md): `cargo
xtask check-version` fails when any file that carries Kinoteka's version
disagrees with `Cargo.toml`, and the PR checks and the release build run it;
`cargo xtask run` builds and runs Kinoteka the same way on both platforms,
next to the existing `scripts/run.sh` and `scripts/run.ps1`.

**Architecture:** A second package, `xtask`, in a Cargo workspace with
`kinoteka`; `.cargo/config.toml` aliases `cargo xtask`. It doesn't depend on
Qt, so it builds in seconds anywhere. One table, `CARRIERS`, lists every
version carrier with how to read and write it; the check reads them, and the
release tool (plan 30) writes them, so the two can't drift. Plan 29 adds the
Flatpak's carrier, if any, and a pin check. `run` holds the common steps
(build, arguments, the file's path, the exit code) once, and the
platform-specific ones in `#[cfg(windows)]` / `#[cfg(target_os = "linux")]`
blocks.

**Tech Stack:** `toml_edit = "0.22"`, `semver = "1"`, `regex = "1"`,
`time = "0.3"` (today's date for the metainfo) — xtask only. `run` adds no
dependencies: its few flags are parsed by hand. _(Plan's call.)_

**Spec:** `docs/requirements/releases.md` REQ-REL-005, REQ-REL-001 (the PR
check runs it), REQ-REL-002 (the release build runs it). `cargo xtask run`
has no requirement: it is a development tool, specified by Task 2 and by
what `scripts/run.sh` and `scripts/run.ps1` do today.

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
- **Keep the scripts.** `cargo xtask run` is added next to `scripts/run.sh`,
  `scripts/run.ps1` and `scripts/dev-env.ps1`; this plan does not delete or
  change them. The owner tries both approaches by hand and decides later
  whether the scripts go. _(Owner's call.)_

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
- **The xtask build needs nothing from the app** (no Qt) → Task 3 step 2
  runs it in a job without Qt.
- **`run` on Windows without `dev-env.ps1` loaded**: `cargo xtask` itself is
  compiled before it can load vcvars, with whatever MSVC rustc finds (the
  scripts load VS 2022 first because a newer, incomplete Visual Studio is
  installed) → Task 2 step 6, the owner runs it from a fresh PowerShell.
- **Arguments differ per platform today** (`--release` vs `-Release`,
  `-Screen`, `-MpvDll`) → Task 2 test `parse_rejects_unknown_option` and the
  table below; `--mpv-dll` on Linux is an error, not ignored.
- **The scripts still work** after the workspace change → Task 2 step 6
  runs both scripts too.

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

### Task 2: `cargo xtask run`

**Files:**

- Create: `xtask/src/run.rs`
- Modify: `xtask/src/main.rs`, `README.md`
- Do not touch: `scripts/run.sh`, `scripts/run.ps1`, `scripts/dev-env.ps1`

**Interfaces:**

- Produces: subcommand `run`; `run::parse_args(args: &[String]) ->
  Result<RunArgs, String>`; `run::app_args(a: &RunArgs) -> Vec<OsString>`;
  `run::parse_env_dump(text: &str) -> Vec<(String, String)>` (the output of
  `set` in `cmd`); `run::needs_deploy(exe: SystemTime, stamp:
  Option<SystemTime>) -> bool`. These four are pure, so they are what the
  tests cover; the rest runs programs.

**The command.** `cargo xtask run [OPTIONS] [FILE]`:

| Option               | Platforms | Today                                    | Passes to Kinoteka            |
| -------------------- | --------- | ---------------------------------------- | ----------------------------- |
| `--release`          | both      | `run.sh --release`, `run.ps1 -Release`    | (builds and runs `release`)   |
| `--screen=N`         | both      | `run.ps1 -Screen N` (default 1)           | `--screen=N`                  |
| `--fullscreen`       | both      | `run.sh --fullscreen`                     | `--fullscreen`                |
| `--quit-after=SECS`  | both      | `run.sh --quit-after=SECS`                | `--quit-after=SECS`           |
| `--mpv-dll=PATH`     | Windows   | `run.ps1 -MpvDll PATH`                    | (copied next to the exe)      |
| `FILE`               | both      | `run.sh FILE`, `run.ps1 -File FILE`       | the file's absolute path      |

- `--screen` defaults to `1` on Windows, as `run.ps1` does, and is not passed
  on Linux unless given (KWin's rule places the window there).
- An unknown option, a second `FILE`, a missing `FILE`, or `--mpv-dll` on
  Linux: the error and the usage line on stderr, exit code 2.
- Kinoteka's exit code becomes `cargo xtask run`'s.

**Steps, in order, as the scripts do them:**

1. _Linux:_ `scripts/kwin-rule.sh status`; when it fails, the same message as
   `run.sh` and exit 1.
2. _Windows:_ unless `KINOTEKA_DEV_ENV` is set, find VS 2022 with `vswhere`
   (`-version [17.0,18.0)`, the VC x64 tools), run `cmd /c "<vcvars64.bat>
   >nul && set"` and apply `parse_env_dump`'s pairs to the `cargo build`
   child (not to this process's parents). Same error text as `dev-env.ps1`
   when VS 2022 is missing.
3. `QMAKE`: kept if set; else `qmake6` on Linux,
   `C:\Qt\6.12.1\msvc2022_64\bin\qmake.exe` on Windows, where it must exist.
4. `"$CARGO" build --package kinoteka [--release]` from the repository root
   (`CARGO` is set by `cargo run`; fall back to `cargo`).
5. The binary: `<target>/<profile>/kinoteka[.exe]`, `<target>` from
   `CARGO_TARGET_DIR` or `<root>/target`.
6. _Windows:_ windeployqt (next to `QMAKE`, `--release --no-translations
   --qmldir qml`) when `needs_deploy` says so, then touch
   `.windeployqt.stamp`; copy `--mpv-dll` or
   `third_party\mpv\windows-x86_64\bin\libmpv-2.dll` to `libmpv-2.dll`
   next to the exe and print `libmpv: <path>`.
7. Run Kinoteka with `app_args`, from the repository root; _Linux:_ with
   `QT_FORCE_STDERR_LOGGING=1`.

- [ ] **Step 1: Write the failing tests** in `run.rs`:
      `parse_defaults` (no arguments: debug, no file; `--screen=1` on
      Windows only); `parse_all_options`; `parse_rejects_unknown_option`;
      `parse_rejects_two_files`; `parse_mpv_dll_is_windows_only` (under
      `cfg`); `app_args_order` (`--screen`, `--fullscreen`, `--quit-after`,
      then the file, as the scripts pass them); `env_dump_pairs` (lines
      without `=` skipped, values with `=` kept whole, `Path=` kept as
      cmd prints it); `needs_deploy_without_stamp`,
      `needs_deploy_when_exe_is_newer`, `no_deploy_when_stamp_is_newer`.
- [ ] **Step 2: Run them and see them fail** — `cargo test -p xtask`.
- [ ] **Step 3: Implement** the subcommand and the steps above.
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Document** in the README, next to the scripts' sections:
      `cargo xtask run` and its options, and that the scripts stay for now.
- [ ] **Step 6: Run it** (Linux by the implementer, Windows by the owner) —
      `cargo xtask run --quit-after=5 <video>` and the script's equivalent.
      Expected: both build, open the window on the secondary monitor, play
      the file and quit after 5 s with exit code 0; `cargo xtask run
      --bogus` exits 2 with the usage line. Windows, from a fresh PowerShell
      without `dev-env.ps1`: `cargo xtask run` builds (if compiling xtask
      itself fails with the wrong Visual Studio, record it and document
      loading `dev-env.ps1` first); a second run skips windeployqt;
      `--mpv-dll=<other dll>` prints that path. Linux, with the KWin rule
      removed: the same refusal as `run.sh`.
- [ ] **Step 7: Commit** — `feat: cargo xtask run`

---

### Task 3: In CI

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
