# Linux Libraries Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Plan 24 of [the MVP index](2026-11-29-00-mvp-roadmap.md): libmpv,
FFmpeg, libplacebo and wayland-protocols are built from pinned sources into a
prefix that the Linux build can use instead of the system's, and the Linux PR
check runs on Ubuntu 24.04 with them and Qt 6.12.1.

**Architecture:** `third_party/linux-deps.toml` pins each source (URL,
version, SHA-256), as `third_party/libmpv.toml` does for Windows.
`scripts/build-linux-deps.sh <prefix>` downloads, verifies and builds them in
order. `build.rs` uses the prefix when `KINOTEKA_DEPS` points at it (pkg-config
path plus an rpath for development runs and tests); without it, the system
libraries are used as now. A local composite action restores the prefix from
the Actions cache, or builds it, for the PR check now and the AppImage (plan
27) later. Ubuntu 24.04 is the build base because its glibc (2.39) is old
enough for the AppImage to run on the current Ubuntu LTS and Fedora
(D-4.1).

**Tech Stack:** meson, ninja, nasm; FFmpeg, libplacebo, mpv, wayland-protocols,
nv-codec-headers sources; `jurplel/install-qt-action@v4` (Qt 6.12.1
`linux_gcc_64`); `actions/cache@v4`.

**Spec:** `docs/requirements/packages.md` REQ-PKG-004 (the libraries),
REQ-PKG-006; `docs/architecture/decisions.md` D-4.1.

## Global Constraints

- The shared constraints of [the index](2026-11-29-00-mvp-roadmap.md) apply.
- Pins, newest release at the time of the plan, each a release tarball with a
  SHA-256: `nv-codec-headers`, `ffmpeg`, `libplacebo`, `mpv` (≥ 0.42, the
  same release line as the Windows build), `wayland-protocols` (≥ 1.47, for
  `staging/color-management`). Format:

  ```toml
  [mpv]
  version = "0.42.0"
  url = "https://github.com/mpv-player/mpv/archive/refs/tags/v0.42.0.tar.gz"
  sha256 = "…"
  ```

- Build options _(plan's calls)_:
  - FFmpeg: shared, no programs or docs, LGPL (no `--enable-gpl`),
    `--enable-libdav1d --enable-vaapi --enable-ffnvcodec --enable-nvdec`.
  - libplacebo: `-Dvulkan=disabled -Dopengl=enabled -Ddemos=false
    -Dtests=false` (the Linux render path is OpenGL, D-2.1).
  - mpv: `-Dlibmpv=true -Dcplayer=false -Dlua=luajit -Dwayland=enabled
    -Dx11=disabled -Degl=enabled -Dvaapi=enabled -Dcuda-hwaccel=enabled
    -Dpipewire=enabled -Dpulse=enabled -Dalsa=enabled`. Lua stays because
    `profile-cond` needs it (plan 07).
- The script lists its Ubuntu 24.04 `apt` packages at the top and installs
  nothing itself; CI installs them.
- `KINOTEKA_DEPS=<prefix>` in `build.rs`: prepend `<prefix>/lib/pkgconfig`,
  `<prefix>/lib/x86_64-linux-gnu/pkgconfig` and `<prefix>/share/pkgconfig` to
  `PKG_CONFIG_PATH`; add `-Wl,-rpath,<prefix>/lib` (and the multiarch lib
  folder); rerun when the variable changes.
- Cache key: `linux-deps-ubuntu24.04-${{ hashFiles('third_party/linux-deps.toml', 'scripts/build-linux-deps.sh') }}`.

## Review Focus

- **The build silently falls back to the system libmpv** when the prefix is
  wrong → the smoke test checks the pinned version when `KINOTEKA_DEPS` is
  set → Task 2 test `mpv_version_matches_platform`.
- **NVIDIA decoding** needs `nvdec` in FFmpeg and mpv's CUDA interop → Task 1
  step 4 checks `hwdec-current = nvdec` on the owner's machine.
- **wayland-protocols' `color-management-v1.xml`** must come from the prefix,
  not Ubuntu's 1.34, which lacks it → `build.rs` finds `pkgdatadir` through
  the prefix's pkg-config; Task 2 step 3 checks CI builds.
- **A sources host down** → the build fails loudly on the checksum or the
  download, never builds something else → Task 1 step 2.
- **The owner's Fedora development setup** keeps working without the prefix →
  Task 1 step 4 builds both ways.

---

### Task 1: The pins and the build script

**Files:**

- Create: `third_party/linux-deps.toml`, `scripts/build-linux-deps.sh`
- Modify: `build.rs`, `tests/mpv_smoke.rs`, `README.md`

- [ ] **Step 1: Write `linux-deps.toml`** with the five pins.
- [ ] **Step 2: Write `build-linux-deps.sh <prefix>`**: `set -eu`; parse the
      TOML with a small `awk`/`sed` reader (keys are flat); for each source in
      order (nv-codec-headers, wayland-protocols, FFmpeg, libplacebo, mpv):
      download to `<prefix>/src`, `sha256sum -c`, build and install into the
      prefix with the options above. A checksum mismatch stops the script.
- [ ] **Step 3: Use the prefix in `build.rs`** as described, and update the
      smoke test: with `KINOTEKA_DEPS` set, it expects `mpv v<pinned
      version>` (read from `linux-deps.toml`); without it, any `mpv v0.4`.
- [ ] **Step 4: Build both ways** on Fedora: `cargo test` without
      `KINOTEKA_DEPS` (system libmpv, as before); then
      `scripts/build-linux-deps.sh ~/kinoteka-deps`, `KINOTEKA_DEPS=~/kinoteka-deps
      cargo test` and `scripts/run.sh --release` an HDR file. Expected: tests
      pass both ways; the log shows the pinned `mpv-version` and
      `hwdec-current = nvdec`; colours as in the prototype.
- [ ] **Step 5: Document** in the README: building the prefix, and
      `KINOTEKA_DEPS` for development and tests.
- [ ] **Step 6: Commit** — `build: pinned Linux libraries`

---

### Task 2: The Linux PR check on Ubuntu

**Files:**

- Create: `.github/actions/linux-deps/action.yml`
- Modify: `.github/workflows/checks.yml`, `docs/product/mvp.md`

**Interfaces:**

- Produces: the composite action `./.github/actions/linux-deps` with output
  `prefix`; after it runs, `KINOTEKA_DEPS` and `LD_LIBRARY_PATH` are set in
  `GITHUB_ENV`. Plan 27 uses it.

- [ ] **Step 1: Write the action**: install the script's `apt` packages;
      restore the cache; on a miss run the script; save the cache; export the
      variables.
- [ ] **Step 2: Move the Linux job** to `runs-on: ubuntu-24.04`: install Qt
      6.12.1 (`linux_gcc_64`; check that `plugins/platforms/libqwayland*.so`
      and Gui private headers are present, adding the Wayland module if
      `aqt` lists it separately), run the action, `QMAKE` to the installed
      `qmake6`, then the checks and plan 23's validators.
- [ ] **Step 3: Push and read the log** — expected: the first run builds the
      prefix (cache miss), a re-run restores it; all checks green; the smoke
      test reports the pinned version.
- [ ] **Step 4: Check and commit** — as in the index's "Verifying"; MVP
      "4. Packages" note "Linux libraries built"; set this plan's row to
      **Done**; commit `ci: Linux checks on Ubuntu 24.04 with pinned
      libraries`.
