# Release Tool Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 30 of [the MVP index](2026-11-29-00-mvp-roadmap.md): `cargo
xtask release <major|minor|patch>`, run on an up-to-date `master`, bumps the
version in every carrier and opens a release pull request. Nothing is pushed
to `master`.

**Architecture:** A subcommand of `xtask` (plan 28). The decisions (the bump,
the preconditions) are pure functions over facts that a thin `git`/`gh` layer
collects, so they are unit-tested; the flow itself is tested end to end
against a temporary repository with a bare "origin". It shells out to `git`
and `gh` with argument lists, never through a shell.

**Tech Stack:** `xtask`; `semver`; `git`; GitHub CLI `gh`.

**Spec:** `docs/requirements/releases.md` REQ-REL-003.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Preconditions, checked in this order, each failing with its own message
  and exit code 1 before anything changes:
  1. the current branch is `master`;
  2. the working tree is clean (`git status --porcelain` empty, untracked
     files included);
  3. after `git fetch origin`, `HEAD` equals `origin/master`;
  4. `cargo xtask check-version` passes (the carriers agree);
  5. no tag `vX.Y.Z` exists on `origin`, and no branch `release/vX.Y.Z` exists
     locally or on `origin`, for the next version;
  6. `gh auth status` succeeds (skipped with `--no-pr`).
- Bump: `major` → `(X+1).0.0`, `minor` → `X.(Y+1).0`, `patch` → `X.Y.(Z+1)`;
  pre-release and build metadata are dropped.
- Then: `git switch -c release/vX.Y.Z`; `write_all` (plan 28) with today's
  UTC date; `check-version` again; `git commit -am "Release vX.Y.Z"`;
  `git push -u origin release/vX.Y.Z`; `gh pr create --base master --head
  release/vX.Y.Z --title "Release vX.Y.Z" --body <text>`; print the pull
  request's URL; `git switch master`.
- PR body: one line saying merging it tags `vX.Y.Z` and starts the release
  build (plan 31), and the list of files changed.
- A failure after the branch exists prints what was done and the commands to
  undo it (`git switch master`, `git branch -D …`, `git push origin --delete
  …`); the tool never deletes anything itself. _(Plan's call.)_
- `--no-pr` stops after the push (for tests, and for when `gh` isn't
  available).

## Review Focus

- **A dirty tree with only untracked files** is refused → Task 1 test
  `untracked_files_are_dirty`.
- **Local `master` ahead of or behind `origin/master`** is refused → Task 2
  test `ac_rel_003_1_stale_master_is_refused` covers both.
- **The next version's tag already exists** (someone tagged by hand) →
  refused before any change → Task 2 test `existing_tag_is_refused`.
- **The release PR's checks** run like any PR's (the version job included) →
  Task 2 step 4 on the real repository.
- **Windows and Linux** both run the tool → Task 2's tests run in both CI
  jobs (`cargo test --workspace`).

---

### Task 1: The decisions

**Files:**

- Create: `xtask/src/release.rs`
- Modify: `xtask/src/main.rs`

**Interfaces:**

- Produces: `pub enum Part { Major, Minor, Patch }` (parsed from the
  argument); `release::bump(v: &Version, part: Part) -> Version`; `pub struct
  Facts { pub branch: String, pub dirty: bool, pub head: String, pub
  origin_master: String, pub versions_agree: bool, pub tag_exists: bool, pub
  branch_exists: bool }`; `release::preconditions(f: &Facts) -> Result<(),
  String>` (the first failing check's message).

- [ ] **Step 1: Write the failing tests**: `bump_major`, `bump_minor`,
      `bump_patch` (from `1.4.2`), `bump_drops_pre_release`; one test per
      precondition — `ac_rel_003_1_not_on_master`, `untracked_files_are_dirty`
      (via `dirty: true`), `ac_rel_003_1_behind_origin`,
      `versions_must_agree`, `tag_or_branch_exists`; `all_good_passes`;
      `part_parses` (`major`/`minor`/`patch`, anything else is an error).
- [ ] **Step 2: Run them and see them fail** — `cargo test -p xtask release`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command.
- [ ] **Step 5: Commit** — `feat: release version bump rules`

---

### Task 2: The flow

**Files:**

- Create: `xtask/src/git.rs`, `xtask/tests/release_flow.rs`
- Modify: `xtask/src/release.rs`, `xtask/src/main.rs`, `README.md`,
  `docs/product/mvp.md`

**Interfaces:**

- Consumes: `version::check`, `version::write_all` (plan 28).
- Produces: `git::facts(root: &Path, next: &Version) -> io::Result<Facts>`
  (runs the git commands); `release::run(root: &Path, part: Part, no_pr:
  bool) -> Result<String, String>` (the PR URL, or the pushed branch with
  `--no-pr`); subcommand `release <part> [--no-pr]`.

- [ ] **Step 1: Write the failing integration tests** (temp folder: a bare
      `origin.git`, a clone with a commit of the real carrier files at
      `0.1.0`): `ac_rel_003_2_bumps_and_pushes_a_branch` (`minor --no-pr` →
      `origin` has `release/v0.2.0` with one commit "Release v0.2.0", all
      carriers at `0.2.0`, local back on `master`, `master` unchanged on
      `origin`); `ac_rel_003_1_stale_master_is_refused` (an extra local
      commit; then an extra `origin` commit) → error, nothing pushed;
      `existing_tag_is_refused`; `dirty_tree_is_refused`.
- [ ] **Step 2: Run them and see them fail** — `cargo test -p xtask --test
      release_flow`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them and see them pass** — same command. Then, on the
      real repository with a throwaway part only if the owner agrees: run
      `cargo xtask release patch`, see the pull request open with green
      checks, and close it and delete its branch without merging (plan 31
      doesn't exist yet, so merging would release nothing — but don't).
- [ ] **Step 5: Document** in the README: "Releasing" — run the tool on
      `master`, review and merge the pull request, the tag and build follow
      (plan 31).
- [ ] **Step 6: Check and commit** — as in the index's "Verifying"; MVP
      "5. CI and releases" note "Release tool built"; set this plan's row to
      **Done**; commit `feat: cargo xtask release`.
