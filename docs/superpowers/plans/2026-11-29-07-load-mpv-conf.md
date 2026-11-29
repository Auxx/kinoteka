# Loading mpv.conf Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 07 of [the MVP index](2026-11-29-00-mvp-roadmap.md): mpv plays
with the user's `mpv.conf`, minus the ignored options, and the prototypes'
hard-coded playback options are gone from the code.

**Architecture:** At startup Kinoteka filters the user's file (plan 06) and
writes the result to a private folder, `<data folder>/mpv/mpv.conf`. mpv gets
`config=yes` and `config-dir=<that folder>`, so it loads that file, with its
own syntax and profiles, during `mpv_initialize`, and never looks at
`~/.config/mpv` or `portable_config`. Kinoteka's own options are set before
initialisation as now. The filtered copy can't contain any of them, but a
built-in profile it names can still set them (`profile=pseudo-gui`), so after
`mpv_initialize` Kinoteka sets them again (REQ-CONF-004, AC-CONF-004.6).

**Tech Stack:** Rust std; libmpv's `config` / `config-dir` options.

**Spec:** `docs/requirements/configuration.md` REQ-CONF-003, REQ-CONF-004
(the log line, AC-CONF-004.6); NF-1.2 (ignored options in the log).

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- The private folder holds only `mpv.conf`, rewritten at every start, so mpv
  finds no `input.conf`, `scripts/` or `watch_later/` there.
- Kinoteka's options after this plan (`src/mpv/config.rs`), nothing else:
  - Windows: `vo=gpu-next`, `target-colorspace-hint=yes`, `keep-open=yes`,
    `input-default-bindings=no`, `input-vo-keyboard=yes`,
    `cursor-autohide=no`, `osc=no`, `wid` (set by the player);
  - Linux: `vo=libmpv`, `keep-open=yes`, `input-default-bindings=no`,
    `osc=no`;
  - both: `config=yes`, `config-dir=<private folder>`.
  `profile`, `hwdec`, `video-sync`, `interpolation` and `tscale` move to the
  default `mpv.conf` (plan 05) and leave the code.
- A missing or unreadable user file gives an empty copy; a file that isn't
  UTF-8 is read lossily. Either way Kinoteka starts (REQ-CONF-003).
- If `mpv_initialize` fails with the configuration, Kinoteka logs the error
  and starts mpv again with `config=no`, so playback still works
  _(plan's call)_.
- Each ignored option is logged at `warn`: `mpv.conf line {line}: {option}
  is ignored (Kinoteka sets it)`.
- **After `mpv_initialize`** Kinoteka sets, as properties, its own options
  again (all but `wid`, `config` and `config-dir`, which only take effect
  before initialisation), plus every other `IGNORED` option that a built-in
  profile in the pinned libmpv's `etc/builtin.conf` sets, back to mpv's
  default. The implementer lists those from `builtin.conf` in
  `src/mpv/config.rs` as `pinned_after_init()`, with each default as libmpv
  reports it with `config=no` _(plan's call)_. A property that can't be set
  is logged at `warn` and doesn't stop playback.

## Review Focus

- **The owner's own `~/.config/mpv/mpv.conf`** (`vo=gpu-next`,
  `gpu-api=vulkan`) must not be read → Task 2 step 6 checks mpv's log for
  the files it read.
- **An unknown option or a syntax error** in `mpv.conf` → Task 1 test
  `ac_conf_003_2_bad_lines_do_not_stop_mpv`.
- **Profiles** keep working → Task 1 test `profiles_load` (a `profile-cond`
  profile needs mpv's Lua and a playing file, so the owner checks one by hand
  in Task 2 step 6).
- **Behaviour on the owner's machines stays as in the prototypes**: the
  default file has the values the code had → Task 2 step 5.
- **The configuration folder path has spaces or non-ASCII** → Task 1 test
  `non_ascii_config_dir`.

---

### Task 1: Preparing the copy

**Files:**

- Modify: `src/conf/mod.rs`
- Create: `tests/mpv_conf.rs`

**Interfaces:**

- Consumes: `filter_conf`, `Ignored` (plan 06); `MPV_CONF` (plan 05).
- Produces: `pub struct PreparedConf { pub mpv_dir: PathBuf, pub ignored:
  Vec<Ignored> }`; `conf::prepare(config_dir: &Path, data_dir: &Path) ->
  io::Result<PreparedConf>` — reads `config_dir/mpv.conf`, writes the filtered
  text to `data_dir/mpv/mpv.conf` (creating the folder), `Err` only when the
  copy can't be written.

- [ ] **Step 1: Write the failing unit tests** in `src/conf/mod.rs`:
      `writes_the_filtered_copy` (`vo=gpu` + `interpolation=yes` → the copy
      has the comment line and `interpolation=yes`, `ignored` has `vo`);
      `missing_file_gives_an_empty_copy`; `non_utf8_is_read_lossily`;
      `non_ascii_config_dir`.
- [ ] **Step 2: Write the failing integration tests** in `tests/mpv_conf.rs`
      (real libmpv, `vo=null`, `ao=null`, `config=yes`, `config-dir` = a temp
      folder holding a test `mpv.conf`):
      `ac_conf_003_1_options_apply` (`interpolation=yes` → property
      `interpolation` is `yes`); `profiles_load` (`profile=p` at the top,
      then `[p]` with `volume=33` → property `volume` is `33`); `ac_conf_003_2_bad_lines_do_not_stop_mpv`
      (`no-such-option=1` and a line `=` before `interpolation=yes` →
      `Mpv::new` is `Ok` and `interpolation` is `yes`);
      `ac_conf_004_6_builtin_profiles_change_nothing` (`profile=pseudo-gui`
      and `profile=encoding` at the top, and once more inside `[p]` with
      `profile=p`; then the options of `pinned_after_init()` are set → each
      listed property has the value it has with `config=no`).
- [ ] **Step 3: Run them and see them fail** — `cargo test conf` and
      `cargo test --test mpv_conf`.
- [ ] **Step 4: Implement `prepare`.** If an integration test shows that a bad
      line does make `mpv_initialize` fail, keep the test, and make Task 2's
      `config=no` retry the documented behaviour in REQ-CONF-003 (update the
      requirement in this pull request).
- [ ] **Step 5: Run them and see them pass** — same commands.
- [ ] **Step 6: Commit** — `feat: prepare a filtered mpv.conf for mpv`

---

### Task 2: Starting mpv with it

**Files:**

- Modify: `src/mpv/config.rs`, `src/bridge/player.rs`, `README.md`,
  `docs/product/mvp.md`

**Interfaces:**

- Consumes: `conf::prepare`, `app_dirs::{config_dir, data_dir}`.
- Produces: `mpv::config::conf_options(mpv_dir: &Path) -> Vec<(&'static
  str, String)>` — `[("config", "yes"), ("config-dir", <dir>)]`.

- [ ] **Step 1: Update the tests in `src/mpv/config.rs`**:
      `windows_options` and `linux_options` assert the lists in Global
      Constraints and that `profile`, `hwdec`, `video-sync`, `interpolation`,
      `tscale` are absent; new `conf_options_point_at_the_folder`.
- [ ] **Step 2: Run them and see them fail** — `cargo test mpv::config`.
- [ ] **Step 3: Implement**: trim `mpv_options()`, add `conf_options`. In
      `attach_video`, call `prepare`, log each ignored option, add
      `conf_options` to the options; if `prepare` fails, log it and start with
      `config=no`. If `Mpv::new` fails with the configuration, log and retry
      once without it.
- [ ] **Step 4: Run them and see them pass** — `cargo test`.
- [ ] **Step 5: Run the app** with an empty `KINOTEKA_CONFIG_DIR`, play an HDR
      file. Expected: the default `mpv.conf` is created, the log shows
      `hwdec-current` as before (`nvdec` on the owner's Linux machine,
      `d3d11va` on Windows), and the picture is the same as before this plan.
- [ ] **Step 6: Prove the user's mpv folder is ignored** (Linux, with a
      `~/.config/mpv/mpv.conf` present): run with
      `KINOTEKA_MPV_LOG=/tmp/mpv.log`, then `grep -i "config file" /tmp/mpv.log`.
      Expected: only `<data folder>/mpv/mpv.conf`. Put `vo=gpu` and `no-osc`
      in Kinoteka's `mpv.conf` — expected: two `warn` lines in
      `kinoteka.log`, playback unchanged. Add a profile with
      `profile-cond=p["video-params/gamma"]=="pq"` and `deband=yes`, play an
      HDR file — expected: property `deband` is `yes` (check with
      `KINOTEKA_DEBUG`'s logged properties or the mpv log). Put
      `profile=pseudo-gui` in Kinoteka's `mpv.conf` — expected: no second
      (mpv) window opens, and playback is unchanged.
- [ ] **Step 7: Update the README**: the "mpv.conf" section says the
      prototype options now live in the default file; remove anything in the
      README that says options are hard-coded.
- [ ] **Step 8: Check and commit** — as in the index's "Verifying"; MVP
      "1. Configuration" row **Built** except REQ-CONF-005 (plan 17); set this
      plan's row to **Done**; commit `feat: play with the user's mpv.conf`.
