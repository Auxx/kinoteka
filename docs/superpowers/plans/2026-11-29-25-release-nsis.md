# Release Build and NSIS Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 25 of [the MVP index](2026-11-29-00-mvp-roadmap.md): a release
workflow that, for a `v*` tag, builds the Windows NSIS installer and publishes
a GitHub release with it. Plans 26, 27 and 29 add their packages as more jobs.

**Architecture:** `release.yml` has a `check` job (the tag matches
`Cargo.toml`), one job per package, and a `publish` job that needs them all.
The Windows job builds the release binary, assembles a self-contained folder
(`dist/kinoteka`: the exe, Qt from `windeployqt`, `libmpv-2.dll`, the MSVC
runtime DLLs) and runs `makensis` on it; plan 26 packs the same folder as an
MSIX. A manual run (`workflow_dispatch`) builds everything and keeps the
packages as workflow artifacts without publishing, for testing.

**Tech Stack:** GitHub Actions; NSIS 3 (`makensis`, Modern UI 2); `gh`.

**Spec:** `docs/requirements/releases.md` REQ-REL-002;
`docs/requirements/packages.md` REQ-PKG-001, REQ-PKG-002.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Triggers: `push: tags: ['v*']`; `workflow_call` with input `tag` (plan 31);
  `workflow_dispatch` with an optional input `tag` (never publishes). The tag
  is `inputs.tag || github.ref_name`; a manual run without one uses
  `v` + the `Cargo.toml` version.
- `check` fails unless the tag is exactly `v` + `Cargo.toml`'s version.
- Release builds are GUI programs on Windows:
  `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in
  `src/main.rs` (the log file, plan 04, replaces the console).
- `dist/kinoteka`: `kinoteka.exe`; `windeployqt --release --no-translations
  --qmldir qml`; `libmpv-2.dll`; `vcruntime140.dll`, `vcruntime140_1.dll`,
  `msvcp140.dll` from `$VCToolsRedistDir\x64\Microsoft.VC143.CRT`
  (app-local, so no redistributable installer). _(Plan's call.)_
- Installer `packaging/windows/kinoteka.nsi`, built with
  `makensis /DVERSION=<x.y.z> /DSRC=<dist folder> /DOUTFILE=<path>`:
  - output `Kinoteka-<x.y.z>-x64-setup.exe`; per-machine
    (`RequestExecutionLevel admin`), `$PROGRAMFILES64\Kinoteka`;
  - pages: welcome, directory, install, finish (with "Run Kinoteka");
  - Start menu shortcut; uninstaller registered under
    `HKLM\…\Uninstall\Kinoteka` with `DisplayName`, `DisplayVersion`,
    `Publisher` (`hexmode.org`), `DisplayIcon`, `UninstallString`;
  - an existing installation is uninstalled silently first, so an upgrade
    leaves no stale Qt files;
  - Open with: ProgID `Kinoteka.Video` (`shell\open\command` =
    `"$INSTDIR\kinoteka.exe" "%1"`, icon from the exe), listed under
    `HKLM\Software\Classes\<.ext>\OpenWithProgids` for each extension of
    `VIDEO_EXTENSIONS`, and `Applications\kinoteka.exe\SupportedTypes`. No
    default association is set. The uninstaller removes all of it.
- `publish`: `gh release create <tag> --title "Kinoteka <x.y.z>"
  --generate-notes <files>`; if the release exists, `gh release upload <tag>
  <files> --clobber`. `permissions: contents: write` on that job only.

## Review Focus

- **A tag that doesn't match `Cargo.toml`** builds and publishes nothing →
  Task 2 step 3, a manual run with `tag: v9.9.9`.
- **The installed app on a clean Windows** (no Qt, no VC++ redistributable)
  starts → Task 2 step 4 in Windows Sandbox.
- **Upgrade over an older installation** → Task 2 step 4 installs twice with
  different versions.
- **Uninstall** removes files, shortcut, registry, Open with; leaves
  `%APPDATA%\Kinoteka` and `%LOCALAPPDATA%\Kinoteka` (the user's
  configuration) → Task 2 step 4.
- **The release GUI build** logs to `kinoteka.log` with no console window →
  Task 2 step 4.

---

### Task 1: The installer script

**Files:**

- Create: `packaging/windows/kinoteka.nsi`, `scripts/package-windows.ps1`
- Modify: `src/main.rs`

**Interfaces:**

- Produces: `scripts/package-windows.ps1 -Version <x.y.z> -Out <folder>`
  (builds release, assembles `dist/kinoteka`, runs `makensis`), used by CI and
  by hand. Plan 26 extends it with `-Msix`.

- [ ] **Step 1: Write the script and `kinoteka.nsi`** to the rules above;
      add the `windows_subsystem` attribute.
- [ ] **Step 2: Build locally** — `./scripts/package-windows.ps1 -Version
      0.1.0 -Out out`. Expected: `out/Kinoteka-0.1.0-x64-setup.exe`.
- [ ] **Step 3: Commit** — `build: NSIS installer`

---

### Task 2: The workflow

**Files:**

- Create: `.github/workflows/release.yml`
- Modify: `README.md`, `docs/product/mvp.md`

**Interfaces:**

- Produces: `release.yml` with jobs `check`, `windows`, `publish`; artifact
  `windows` (the installer). Plans 26, 27 and 29 add jobs and artifacts, and
  add them to `publish.needs`; plan 28 adds the version check to `check`.

- [ ] **Step 1: Write `release.yml`**: the Windows job copies the setup of
      `checks.yml`'s Windows job, then runs `package-windows.ps1` and uploads
      the artifact.
- [ ] **Step 2: Run it manually** (`workflow_dispatch` on the branch) —
      expected: green, the installer as an artifact, no release.
- [ ] **Step 3: Prove the tag check**: a manual run with `tag: v9.9.9` fails
      in `check` and no other job runs.
- [ ] **Step 4: Test the installer** in Windows Sandbox (clean Windows):
      install — Start menu entry works, an HDR file plays with correct colours
      on the owner's machine, Explorer's "Open with" lists Kinoteka for `.mkv`
      and `.mp4` without becoming the default, no console window,
      `kinoteka.log` is written; install a second build with version 0.1.1 —
      one entry in Apps, the new version; uninstall — files, shortcut and
      registry gone, `%APPDATA%\Kinoteka` kept.
- [ ] **Step 5: Document** in the README: installing on Windows (the
      SmartScreen warning of an unsigned installer and how to get past it).
- [ ] **Step 6: Check and commit** — as in the index's "Verifying"; MVP
      "4. Packages" note "NSIS built"; "5. CI and releases" note "Release
      build built"; set this plan's row to **Done**; commit `ci: release build
      with the NSIS installer`.
