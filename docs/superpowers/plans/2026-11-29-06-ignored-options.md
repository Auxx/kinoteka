# Ignored Options Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 06 of [the MVP index](2026-11-29-00-mvp-roadmap.md): the list of
`mpv.conf` options Kinoteka ignores, a filter that turns the user's file into
a copy without them, and the README section that lists them.

**Architecture:** `conf::filter` is pure text processing. It reads the file
line by line, recognises an option line by mpv's config syntax, and replaces
an ignored option's line with a comment, so the copy keeps the user's line
numbers (mpv's own error messages then point at the right line). It doesn't
parse values. Profiles need no special case: an option line inside a
`[profile]` section is filtered like any other, which also covers profiles mpv
applies later through `profile-cond`.

**Tech Stack:** Rust std only.

**Spec:** `docs/requirements/configuration.md` REQ-CONF-004.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- An **option line**, after trimming whitespace: not empty, not starting with
  `#`, not a `[section]` header. Its **name** is the text before the first
  `=` (or the whole line), trimmed, with one leading `--` removed. A name
  `no-X` counts as `X` when `X` is in the list.
- The list `IGNORED` (exact names unless marked _prefix_), the same on both
  platforms _(plan's call: nothing on it is safe on either platform, so there
  is no per-platform column)_:

  | Option(s)                                                                  | Reason (README text)                                  |
  | -------------------------------------------------------------------------- | ----------------------------------------------------- |
  | `vo`, `wid`, `gpu-api`, `gpu-context`                                      | Kinoteka chooses the video output and its window.     |
  | `fullscreen`, `fs`, `border`, `geometry`, `autofit` _prefix_, `ontop`, `force-window` | Kinoteka manages its own window.             |
  | `target-colorspace-hint`, `target-trc`, `target-prim`, `target-peak`       | Kinoteka sets the output colour space for each file.  |
  | `input-default-bindings`, `input-vo-keyboard`, `input-conf`, `osc`, `cursor-autohide` | Kinoteka handles input and its own controls. |
  | `keep-open`, `idle`                                                        | Kinoteka needs mpv to stay open to play the next file.|
  | `save-position-on-quit`, `resume-playback`, `watch-later` _prefix_, `write-filename-in-watch-later-config`, `ignore-path-in-watch-later-config` | Kinoteka remembers positions itself. |
  | `include`, `config`, `config-dir`                                          | Kinoteka loads `mpv.conf` itself.                     |

  `idle` and `force-window` are added to the MVP's starting list: `idle=no`
  makes mpv quit when a file fails, and `force-window` opens mpv's own window.
  _(Plan's call.)_
- An ignored line becomes `# ignored by Kinoteka: <the original line>`.
- Line numbers in `Ignored` start at 1.

## Review Focus

- **`no-osc`, `--vo=gpu`, `fs`** → Task 1 tests `ac_conf_004_2_no_prefix`,
  `ac_conf_004_2_dash_prefix`, `ac_conf_004_2_alias`.
- **An option inside a profile** → Task 1 test
  `ac_conf_004_3_inside_a_profile`.
- **A name that only starts like an ignored one** (`vo-something` is not
  `vo`; `osc-layout` stays) → Task 1 test `similar_names_stay`.
- **Spaces around `=`** (`vo = gpu`) and Windows line endings → Task 1 tests
  `spaces_around_equals`, `crlf_lines`.
- **The README drifts from the list** → Task 2 test
  `readme_lists_every_ignored_option`.

---

### Task 1: The filter

**Files:**

- Create: `src/conf/filter.rs`
- Modify: `src/conf/mod.rs`

**Interfaces:**

- Produces: `pub struct IgnoredOption { pub name: &'static str, pub prefix:
  bool, pub reason: &'static str }`; `pub const IGNORED: &[IgnoredOption]`;
  `pub struct Ignored { pub line: usize, pub option: String }` (the name as
  written, e.g. `no-osc`); `conf::filter::filter_conf(text: &str) -> (String,
  Vec<Ignored>)`, whose output has exactly as many lines as its input and ends
  with a newline when the input does.

- [ ] **Step 1: Write the failing tests**: `keeps_other_options`
      (`profile=high-quality` and `hwdec=nvdec` unchanged, nothing ignored);
      `ac_conf_004_1_ignores_listed_options` (`vo=gpu-next` on line 2 →
      line 2 is `# ignored by Kinoteka: vo=gpu-next`, `Ignored { line: 2,
      option: "vo" }`); `ac_conf_004_2_no_prefix` (`no-osc`);
      `ac_conf_004_2_dash_prefix` (`--keep-open=no`); `ac_conf_004_2_alias`
      (`fs`); `prefix_entries` (`autofit-larger=90%`, `watch-later-dir=x`);
      `ac_conf_004_3_inside_a_profile` (`[hdr]` then `target-peak=1000`);
      `similar_names_stay` (`osc-layout=x`, `vo-something=1`, `no-border-x`);
      `spaces_around_equals`; `crlf_lines` (keeps `\r\n`); `comments_and_blank_lines_stay`;
      `line_count_is_unchanged`.
- [ ] **Step 2: Run them and see them fail** — `cargo test conf::filter`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: filter ignored mpv.conf options`

---

### Task 2: The README section

**Files:**

- Modify: `README.md`, `src/conf/filter.rs`, `docs/product/mvp.md`

**Interfaces:**

- Consumes: `IGNORED`.

- [ ] **Step 1: Write the failing test** `readme_lists_every_ignored_option`:
      `include_str!("../../README.md")`, take the text from the `## mpv.conf`
      heading to the next `## ` heading, and assert each `IGNORED` name
      appears in it as `` `name` `` (with `*` after it for a prefix entry).
- [ ] **Step 2: Run it and see it fail** — `cargo test readme_lists`.
- [ ] **Step 3: Write the section** `## mpv.conf` (GitHub anchor `#mpvconf`,
      which the default file's header links to): where the file lives on
      Windows, Linux and in the Flatpak (REQ-CONF-001); that Kinoteka creates
      it once with the defaults and never changes it; that changes apply on
      the next start; the table above, with prefix entries written as
      `` `autofit*` `` and `` `watch-later*` ``; and that an ignored option is
      named in `kinoteka.log` with its line number.
- [ ] **Step 4: Run it and see it pass** — same command.
- [ ] **Step 5: Check and commit** — as in the index's "Verifying"; MVP
      "1. Configuration" note "Ignored options built"; set this plan's row to
      **Done**; commit `docs: list the ignored mpv.conf options`.
