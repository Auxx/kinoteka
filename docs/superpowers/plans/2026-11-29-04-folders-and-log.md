# Folders and the Log Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 04 of [the MVP index](2026-11-29-00-mvp-roadmap.md): Kinoteka
knows its configuration and data folders, and logs to `kinoteka.log` and
stderr instead of `eprintln!`.

**Architecture:** `app_dirs` resolves the two folders from the `dirs` crate,
with environment overrides for tests and development. `logging` is a small
`log::Log` implementation (no logging framework) that writes each line to
stderr and to the log file. Every `eprintln!("kinoteka: …")` becomes a `log`
macro; the `KINOTEKA_DEBUG` checks become `log::debug!`.

**Tech Stack:** `dirs = "6"`, `log = "0.4"`; dev-dependency `tempfile = "3"`.

**Spec:** `docs/requirements/configuration.md` REQ-CONF-001;
`docs/architecture/non-functional.md` NF-1.1, NF-1.2 (except ignored
options, plan 07), NF-1.3.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Folder name `Kinoteka` under `dirs::config_dir()` and
  `dirs::data_local_dir()`.
- Overrides: `KINOTEKA_CONFIG_DIR` and `KINOTEKA_DATA_DIR`, used as given
  (no `Kinoteka` appended).
- Log file `kinoteka.log` in the data folder, truncated at each start.
- Line format: `[{seconds since start:>9.3}] {LEVEL:<5} {message}`, e.g.
  `[    0.012] INFO  mpv-version = mpv v0.42.0`. The stderr copy is the same
  line prefixed with `kinoteka: `. _(Plan's call.)_
- Level: `Info`, or `Debug` when `KINOTEKA_DEBUG` is set (as now).
- The module is `logging`, not `log`, so it doesn't shadow the `log` crate.

## Review Focus

- **The data folder can't be created** (read-only home, odd permissions) →
  Kinoteka still starts and logs to stderr, with a warning there → Task 2
  test `falls_back_to_stderr_when_the_file_cannot_open`.
- **Two Kinoteka instances** truncate each other's log → accepted for the
  MVP; noted in NF-1.1 by plan 03 _(plan's call)_.
- **Non-ASCII paths** in the folders (a Cyrillic user name) are logged
  intact → Task 2 test `writes_non_ascii_lines`.
- **An empty override** (`KINOTEKA_DATA_DIR=`) is treated as unset → Task 1
  test `empty_override_is_ignored`.
- **Logging from mpv's event thread** is safe: the logger locks its file →
  `Logger` holds `Mutex<Option<File>>`.

---

### Task 1: Kinoteka's folders

**Files:**

- Create: `src/app_dirs.rs`
- Modify: `src/lib.rs`, `Cargo.toml`

**Interfaces:**

- Produces: `app_dirs::config_dir() -> PathBuf`, `app_dirs::data_dir() ->
  PathBuf`; both pure wrappers around
  `app_dirs::resolve(override_var: Option<OsString>, base: Option<PathBuf>) ->
  PathBuf`, which returns the override if non-empty, else `base/Kinoteka`,
  else `./Kinoteka` as a last resort. Neither creates the folder.

- [ ] **Step 1: Write the failing tests**: `override_wins`,
      `empty_override_is_ignored`, `base_gets_kinoteka_appended`,
      `no_base_falls_back_to_relative`.
- [ ] **Step 2: Run them and see them fail** — `cargo test app_dirs`.
- [ ] **Step 3: Implement**; add `dirs`, `log` to `[dependencies]` and
      `tempfile` to `[dev-dependencies]`.
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: configuration and data folders`

---

### Task 2: The logger

**Files:**

- Create: `src/logging.rs`
- Modify: `src/lib.rs`, `src/main.rs`, `src/bridge/player.rs`, `src/cli.rs`
  (if it prints), any other `eprintln!` under `src/`

**Interfaces:**

- Consumes: `app_dirs::data_dir()`.
- Produces: `logging::init(data_dir: &Path)` — creates the folder, opens the
  file, installs the logger once (later calls do nothing);
  `logging::format_line(elapsed: Duration, level: log::Level, msg: &str) ->
  String`; `logging::open_log_file(data_dir: &Path) -> Option<File>` (creates
  the folder, truncates the file; `None` with a stderr warning on failure);
  `pub struct Logger` implementing `log::Log`, constructible in tests
  with `Logger::new(file: Option<File>, level: LevelFilter)`.

- [ ] **Step 1: Write the failing tests**: `formats_a_line` (asserts the
      exact example above for 0.012 s); `writes_to_the_file` (a `Logger` on a
      temp file, `log` two records, the file has both lines in order);
      `writes_non_ascii_lines`; `drops_debug_at_info_level`;
      `falls_back_to_stderr_when_the_file_cannot_open` (`open_log_file` on a
      path whose parent is a regular file returns `None` and doesn't panic).
- [ ] **Step 2: Run them and see them fail** — `cargo test logging`.
- [ ] **Step 3: Implement**; call `logging::init(&app_dirs::data_dir())`
      first thing in `main`, before argument parsing errors are reported
      (those still go to stderr through the logger).
- [ ] **Step 4: Replace output**: every `eprintln!` in `src/` becomes
      `log::info!`, `log::warn!` or `log::error!` (failures are `error!`),
      without the `kinoteka: ` prefix; `fn debug()` and its `if debug()` blocks
      become `log::debug!`; the `hwdec-current` line on video reconfig becomes
      `log::info!` (NF-1.3), and on Linux the colour tag and whether it was
      accepted are logged at `info` (they were `debug` / a warning).
- [ ] **Step 5: Log the startup facts** (NF-1.2): after mpv starts, one
      `info` line each for the Kinoteka version (`env!("CARGO_PKG_VERSION")`),
      the two folders, `mpv-version` and `ffmpeg-version` (already printed).
- [ ] **Step 6: Run the tests and the app** — `cargo test`, then start
      Kinoteka (`scripts/run.ps1` or `scripts/run.sh`), open a file, quit.
      Expected: `kinoteka.log` in the data folder has the startup facts and
      `hwdec-current`; stderr has the same lines with `kinoteka: `.
- [ ] **Step 7: Check and commit** — as in the index's "Verifying"; MVP
      "1. Configuration" note "Folders and log built"; set this plan's row to
      **Done**; commit `feat: log to kinoteka.log`.
