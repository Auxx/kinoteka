# Kinoteka

A libmpv-based desktop video player with correct HDR output. This branch holds
the **Windows prototype** (see
`docs/superpowers/specs/2026-11-29-windows-prototype-design.md`).

## Prerequisites (Windows)

| Item          | Version / location                                                       |
| ------------- | ------------------------------------------------------------------------ |
| Rust          | 1.100.1, `x86_64-pc-windows-msvc` (pinned in `rust-toolchain.toml`)      |
| C++ toolchain | Visual Studio 2022 Build Tools with the x64 C++ tools and a Windows SDK |
| Qt            | 6.12.1, **MSVC 2022 64-bit** kit at `C:\Qt\6.12.1\msvc2022_64`           |
| libmpv        | see below                                                                |

### libmpv

`third_party/mpv/` is git-ignored. Get libmpv from
[shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake/releases),
release **`20261111`**, the `mpv-dev-x86_64-…` archive (libmpv `v0.42.0-38-gbcde6b93c`),
and unpack it so that the tree looks like this:

```
third_party/mpv/windows-x86_64/
  bin/libmpv-2.dll
  include/mpv/client.h …
  lib/libmpv.dll.a
```

The build generates an MSVC import library (`mpv.lib`) from the DLL itself.

## Build and run

From PowerShell in the repository root:

```powershell
./scripts/run.ps1                       # opens on monitor 1 (the secondary one)
./scripts/run.ps1 -File D:\video\hdr.mkv
./scripts/run.ps1 -FsControls osc       # mpv's OSC for full-screen controls
./scripts/run.ps1 -MpvDll C:\soft\mpv.net\libmpv-2.dll   # compare another libmpv
```

`run.ps1` loads the build environment, builds, deploys the Qt runtime next to
the binary (`windeployqt`) and starts the app.

To use `cargo` directly (e.g. `cargo test`), first load the environment into
your session:

```powershell
. ./scripts/dev-env.ps1
cargo test
```

`dev-env.ps1` selects the Visual Studio 2022 C++ toolchain explicitly, because
a newer Visual Studio install without the x64 C++ libraries would otherwise be
picked and linking fails with `LNK1104: cannot open file 'msvcrt.lib'`. It
also sets `QMAKE` to the MSVC build of Qt.

## Debugging

Set `KINOTEKA_DEBUG=1` to log every mpv command and event to stderr:

```powershell
$env:KINOTEKA_DEBUG = '1'; ./scripts/run.ps1
```

Set `KINOTEKA_MPV_LOG=<file>` to write mpv's own log (verbose, with input tracing).
