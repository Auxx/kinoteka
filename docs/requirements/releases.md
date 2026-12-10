# CI and releases

> Status: **Approved** (owner, 2026-11-29)

This file covers how changes are checked and how a release is cut and built:
the PR checks, the release build, the release tool's two steps (prepare and
tag) and the version check. It is MVP area 5,
[CI and releases](../product/mvp.md#5-ci-and-releases-req-rel);
the packages that the release build produces are specified by area 4
(packages). Points marked _(My call.)_ come from the MVP with that mark.

Throughout, nothing is committed or pushed to `master` directly: every change,
the version bump included, goes through a pull request, and `master` will be
protected (a repository setting, made in plan 32; no criterion here checks it). The only thing CI writes to the repository is a release tag.
(Owner decision, 2026-11-29.)

## REQ-REL-001: PR checks

GitHub Actions runs the PR checks on every pull request and on every push to
`master`, on a Windows runner and on a Linux runner. The checks are
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test` (including the libmpv smoke test) and the version check
(REQ-REL-005). _(My call for the list.)_ Before them, on a pull request, a
title check fails if the title is in the _Conventional Commits_ style, since
titles become the commits on `master` that the changelog is made from. (Owner
decision, 2026-12-10.)

**Acceptance criteria**

- **AC-REL-001.1** Opening or updating a pull request, and pushing to
  `master`, each start the PR checks on both a Windows and a Linux runner.
- **AC-REL-001.2** On each runner the PR checks run `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test` and the version
  check, and fail if any one of them fails.
- **AC-REL-001.3** `cargo test` on each runner includes the libmpv smoke test,
  which loads the libmpv that the runner provides; it is not skipped.
- **AC-REL-001.4** The PR checks pass on `master`.
- **AC-REL-001.5** On a pull request, the title check runs first; if the title
  starts with a lowercase type, an optional scope in brackets, an optional `!`
  and `: ` (such as `fix:` or `feat(ui):`), it fails and the other checks do
  not run. A push to `master` has no title check.

## REQ-REL-002: Release build

GitHub Actions runs the release build when a tag matching `v*` is pushed. It
first checks the tag against the version, then builds the four packages of
area 4 (NSIS installer, MSIX, AppImage, Flatpak) and publishes a GitHub
release for the tag with the four packages attached, and the AppImage's
`.zsync` file (REQ-PKG-004). _(My call: a published,
non-draft release.)_

**Acceptance criteria**

- **AC-REL-002.1** If the tag is not exactly `v` followed by the version in
  `Cargo.toml`, or the version check fails, the release build stops before
  building any package and creates no release.
- **AC-REL-002.2** When both checks pass, the release build builds the NSIS
  installer, the MSIX package, the AppImage and the Flatpak bundle.
- **AC-REL-002.3** The release build creates a published (not draft) GitHub
  release named after the tag, with all four packages attached and the
  AppImage's `.zsync` file next to the AppImage (AC-PKG-004.6).
- **AC-REL-002.4** If any package fails to build, no release is created.
  _(My call: the MVP's release always has all four packages attached.)_

## REQ-REL-003: Preparing a release

The release tool's first step is run by the owner, with one argument:
`major`, `minor` or `patch`. It works on Windows and on Linux; the suggested
form is `cargo xtask release <part>`. _(My call.)_ It bumps the version in
every file that carries one and opens the release pull request; it never
commits or pushes to `master`.

**Acceptance criteria**

- **AC-REL-003.1** The tool fetches from `origin` and refuses, changing
  nothing, unless the current branch is `master`, the working tree is clean
  (no staged, unstaged or untracked changes), and local `master` is identical
  to `origin/master`.
- **AC-REL-003.2** The tool refuses an argument other than `major`, `minor`
  or `patch`, changing nothing.
- **AC-REL-003.3** The new version is the next SemVer version of the one in
  `Cargo.toml` for the given part: `major` turns `1.4.2` into `2.0.0`,
  `minor` into `1.5.0`, `patch` into `1.4.3`.
- **AC-REL-003.4** The tool writes the new version to every file listed in
  the tool as carrying a version: at least `Cargo.toml`, `Cargo.lock`, the
  MSIX manifest (as `X.Y.Z.0`) and the AppStream metainfo (as a new release
  entry), and any other file that area 4 adds. Then it runs the version
  check, and stops without committing if the check fails.
- **AC-REL-003.5** The tool commits the change as "Release vX.Y.Z" on a new
  branch `release/vX.Y.Z`, pushes that branch and opens a pull request from
  it to `master` with `gh`. _(My call.)_
- **AC-REL-003.6** The tool pushes no commit to `master` and creates no tag.
- **AC-REL-003.7** The README describes how to cut a release with the tool.
- **AC-REL-003.8** The tool runs on Windows and on Linux. _(My call.)_

## REQ-REL-004: Tagging a release

The release tool's second step runs in GitHub Actions on its own. When a
release pull request is merged, a workflow creates the release tag on the
merge commit and starts the release build. Because a tag pushed with the
default `GITHUB_TOKEN` doesn't start other workflows, the workflow either
calls the release build directly (as a reusable workflow) or pushes the tag
with a token that does; the builder chooses. A `v*` tag pushed by hand also
starts the release build. _(My call.)_

**Acceptance criteria**

- **AC-REL-004.1** When a push to `master` changes the version in
  `Cargo.toml` to `X.Y.Z` and no tag `vX.Y.Z` exists, the workflow creates
  the annotated tag `vX.Y.Z` on that commit and the release build runs for
  it.
- **AC-REL-004.2** When the tag `vX.Y.Z` already exists, or the push does not
  change the version in `Cargo.toml`, the workflow creates no tag and starts
  no release build.
- **AC-REL-004.3** The workflow writes nothing to the repository except the
  tag: no commit, no branch.
- **AC-REL-004.4** Pushing a `v*` tag by hand starts the release build.
- **AC-REL-004.5** Running the release tool on an up-to-date `master` and
  merging the release pull request it opens produces a GitHub release with
  all four packages attached, with no other manual step. _(My call.)_

## REQ-REL-005: Version check

The version check is a command of the release tool (suggested form:
`cargo xtask check-version`) that compares the version in every file listed
in the tool as carrying one. The PR checks and the release build run it.
_(My call.)_

**Acceptance criteria**

- **AC-REL-005.1** The version check succeeds when every file listed in the
  tool carries the same version as `Cargo.toml`, in that file's form
  (`X.Y.Z.0` in the MSIX manifest, the newest release entry in the AppStream
  metainfo).
- **AC-REL-005.2** The version check fails when any listed file disagrees
  with `Cargo.toml` or carries no version.
- **AC-REL-005.3** The list the check reads is the same list the tool writes
  in AC-REL-003.4, so a file added to it is both bumped and checked.
- **AC-REL-005.4** The version check runs in the PR checks (AC-REL-001.2) and
  in the release build (AC-REL-002.1).

## Open questions

None at the moment.
