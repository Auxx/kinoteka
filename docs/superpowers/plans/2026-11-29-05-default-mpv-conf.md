# Default mpv.conf Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 05 of [the MVP index](2026-11-29-00-mvp-roadmap.md): on start,
if `mpv.conf` is missing from the configuration folder, Kinoteka creates it
with the HDR defaults and an `hwdec` chosen from the GPU.

**Architecture:** A new `conf` module. `conf::gpu` finds whether the machine's
display GPUs are NVIDIA (Linux only; Windows always gets `auto-safe`).
`conf::defaults` builds the file's text and writes it only when no file
exists. `main` calls it once at startup, after the logger. Loading the file
into mpv is plan 07.

**Tech Stack:** Rust std only.

**Spec:** `docs/requirements/configuration.md` REQ-CONF-002.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- The file's exact text, with `{hwdec}` replaced and a final newline:

  ```
  # Kinoteka's mpv configuration. Kinoteka created this file once and never
  # changes it: it is yours to edit. Options that Kinoteka sets itself are
  # ignored; see https://github.com/Auxx/kinoteka#mpvconf for the list.
  # Changes take effect the next time Kinoteka starts.

  profile=high-quality
  hwdec={hwdec}
  video-sync=display-resample
  interpolation=yes
  tscale=oversample
  ```

- `hwdec`: `nvdec` on Linux when every display GPU found is NVIDIA; otherwise,
  and always on Windows, `auto-safe`. A machine with an NVIDIA and another
  GPU gets `auto-safe` _(plan's call: `nvdec` only works when the NVIDIA GPU
  also renders, which Kinoteka can't tell)_.
- Linux detection reads `/sys/class/drm/card*/device/vendor` (`card0`,
  `card1`, …, not `card0-DP-1` connectors); NVIDIA is `0x10de`. No cards found
  means `Other`.
- An existing file is never opened for writing, whatever it contains, even
  if empty (REQ-CONF-002).
- The file is created with `create_new`, so two instances starting at once
  can't both write it.

## Review Focus

- **An empty `mpv.conf`** the user left on purpose stays empty → Task 2 test
  `ac_conf_002_3_leaves_an_existing_file_alone` writes `""` first.
- **The configuration folder doesn't exist yet** (first start ever) → Task 2
  test `creates_the_folder_and_the_file`.
- **A connector entry** (`card1-DP-3`) in `/sys/class/drm` is not a GPU →
  Task 1 test `ignores_connectors`.
- **Can't write the folder** → Kinoteka logs an error and starts anyway with
  no `mpv.conf` → Task 2 test `reports_a_write_failure`.
- **The file was deleted** → created again on the next start, the same test
  as the first start.

---

### Task 1: GPU detection

**Files:**

- Create: `src/conf/mod.rs`, `src/conf/gpu.rs`
- Modify: `src/lib.rs`

**Interfaces:**

- Produces: `pub enum Gpu { Nvidia, Other }` (`Debug, Clone, Copy, PartialEq,
  Eq`); `conf::gpu::detect() -> Gpu`; on Linux
  `conf::gpu::detect_in(drm: &Path) -> Gpu`, which `detect()` calls with
  `/sys/class/drm`.

- [ ] **Step 1: Write the failing tests** (Linux only, each on a temp folder
      laid out like `/sys/class/drm`): `one_nvidia_card_is_nvidia`
      (`card0/device/vendor` = `"0x10de\n"`); `amd_is_other` (`0x1002`);
      `nvidia_plus_intel_is_other` (`0x10de` + `0x8086`); `ignores_connectors`
      (`card0` NVIDIA plus `card0-DP-1/` without a vendor file → `Nvidia`);
      `no_cards_is_other`; `missing_folder_is_other`. On Windows:
      `windows_is_always_other`.
- [ ] **Step 2: Run them and see them fail** — `cargo test conf::gpu`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: detect NVIDIA GPUs on Linux`

---

### Task 2: Creating the file

**Files:**

- Create: `src/conf/defaults.rs`
- Modify: `src/conf/mod.rs`, `src/main.rs`

**Interfaces:**

- Consumes: `Gpu`, `detect()`, `app_dirs::config_dir()` (plan 04).
- Produces: `pub const MPV_CONF: &str = "mpv.conf"`;
  `conf::defaults::default_hwdec(gpu: Gpu) -> &'static str`;
  `conf::defaults::default_mpv_conf(hwdec: &str) -> String`;
  `conf::defaults::ensure_mpv_conf(config_dir: &Path, gpu: impl FnOnce() ->
  Gpu) -> io::Result<bool>` — `Ok(true)` when it created the file; the GPU is
  only detected when a file is created.

- [ ] **Step 1: Write the failing tests**: `ac_conf_002_2_default_text`
      (`default_mpv_conf("nvdec")` equals the text above exactly);
      `hwdec_on_nvidia` (`Nvidia` → `nvdec` on Linux, `auto-safe` on Windows);
      `hwdec_otherwise` (`Other` → `auto-safe`);
      `creates_the_folder_and_the_file` (missing folder → `Ok(true)`, file has
      the default text); `ac_conf_002_3_leaves_an_existing_file_alone` (an
      empty file stays empty, `Ok(false)`, and the GPU closure is never
      called); `reports_a_write_failure` (config path under a regular file →
      `Err`).
- [ ] **Step 2: Run them and see them fail** — `cargo test conf::defaults`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Call it at startup**: in `main`, after `logging::init`,
      `ensure_mpv_conf(&config_dir(), detect)`; log `info` "created
      {path} (hwdec={value})" when created, `error` with the reason on `Err`,
      and carry on either way.
- [ ] **Step 5: Run the tests and the app** — `cargo test`; then start
      Kinoteka with `KINOTEKA_CONFIG_DIR` pointing at an empty temp folder.
      Expected: the folder now has `mpv.conf` with the default text and the
      log says it was created; start again — expected: no "created" line.
- [ ] **Step 6: Check and commit** — as in the index's "Verifying"; MVP
      "1. Configuration" note "Default mpv.conf built"; set this plan's row to
      **Done**; commit `feat: create a default mpv.conf`.
