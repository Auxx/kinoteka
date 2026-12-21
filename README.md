# Kinoteka

A libmpv-based desktop video player with correct HDR output, for Windows and
for Linux (KDE Plasma on Wayland).

## Installing on Windows

Download `Kinoteka-<version>-x64-setup.exe` from the
[GitHub releases](https://github.com/Auxx/kinoteka/releases) and run it. It
asks for administrator rights and installs into `Program Files\Kinoteka`, with
a Start-menu entry. Kinoteka is offered in Explorer's **Open with** for video
files; the installer doesn't make it the default player.

The installer is not signed, so Windows SmartScreen stops it with "Windows
protected your PC". Click **More info**, check that the publisher reads
"Unknown publisher" and the file name is the one you downloaded, then click
**Run anyway**. Your browser may also warn about the download; keep it.

Installing a newer version over an older one replaces it. Uninstall from
**Settings → Apps**: the uninstaller removes the program, the Start-menu entry
and the **Open with** entries, and keeps your `mpv.conf` (`%APPDATA%\Kinoteka`)
and Kinoteka's state and log (`%LOCALAPPDATA%\Kinoteka`).

To build the installer yourself, with the build environment below and
[NSIS 3](https://nsis.sourceforge.io) installed:

```powershell
./scripts/package-windows.ps1 -Version 0.1.0 -Out out   # out\Kinoteka-0.1.0-x64-setup.exe
```

It makes a release build, assembles the installed files in `dist\kinoteka`
(`kinoteka.exe`, Qt from `windeployqt`, `libmpv-2.dll`, the MSVC runtime) and
runs `makensis` on `packaging/windows/kinoteka.nsi`. The release build
(`.github/workflows/release.yml`) runs the same script for every `v*` tag; run
it by hand from the Actions tab (**release → Run workflow**) to get the
installer as a workflow artifact without publishing a release.

### The Microsoft Store package (MSIX)

Kinoteka is also packaged for the
[Microsoft Store](https://apps.microsoft.com/detail/9P19XX4T7189). The
release build makes `Kinoteka-<version>-x64.msix` (artifact `msix`, and on
each GitHub release) from the same files as the installer. It is unsigned:
the Store signs it when the owner uploads it in Partner Center, so it doesn't
install as it is. Its identity in `packaging/windows/AppxManifest.xml` is the
Store's reservation of the name and must not change; its version is the
version in `Cargo.toml` with `.0` added.

An MSIX install keeps its files where Windows puts a packaged app's AppData
writes: `mpv.conf` in
`%LOCALAPPDATA%\Packages\62205hexmode.org.Kinoteka_3ry6maq71w39w\LocalCache\Roaming\Kinoteka`,
state and log in `…\LocalCache\Local\Kinoteka`. If `%APPDATA%\Kinoteka` or
`%LOCALAPPDATA%\Kinoteka` already exists (from the installer or an earlier
install), Windows uses that folder instead. **File → Edit mpv.conf** opens the
right file either way, and the log's first lines name the folders. Removing
the package removes its private folders; the real ones stay.

To build and try an MSIX locally (needs the Windows 10/11 SDK for `makeappx`
and `signtool`):

```powershell
./scripts/package-windows.ps1 -Version 0.1.0 -Out out -Msix   # also out\Kinoteka-0.1.0-x64.msix
./scripts/sign-msix-test.ps1 out\Kinoteka-0.1.0-x64.msix
```

The signing script makes, on its first run, a self-signed certificate whose
subject is the manifest's publisher, kept in your certificate store
(`Cert:\CurrentUser\My`), and signs the package with it. Trust the
certificate once from an administrator PowerShell (the script prints the
`Import-Certificate … Cert:\LocalMachine\TrustedPeople` command), then install
the package by double-clicking it or with `Add-AppxPackage`. A package can be signed
once: to sign again, rebuild it first. The script is for
testing only; CI never signs anything. Don't commit an exported `.pfx`
(`.gitignore` excludes them).

## Running the AppImage on Linux

Download `Kinoteka-<version>-x86_64.AppImage` from the
[GitHub releases](https://github.com/Auxx/kinoteka/releases), make it
executable and run it:

```sh
chmod +x Kinoteka-*-x86_64.AppImage
./Kinoteka-0.1.0-x86_64.AppImage /path/to/video.mkv
```

It needs nothing installed beyond a current desktop (it is built on Ubuntu
24.04 and runs there and on current Fedora). It carries the pinned libmpv,
FFmpeg and libplacebo, and its own Qt 6.12; it uses your system's GPU
drivers (Mesa, NVIDIA), VA-API (libva) and PipeWire. Without libva on the
system (a fresh Ubuntu desktop has none) it starts with a bundled copy and
decodes in software; install `libva2`, `libva-drm2`, `libva-wayland2`,
`libva-x11-2` and your GPU's VA driver for hardware decoding on AMD and
Intel. It runs on **Wayland only**: it doesn't fall back to X11.

At each start, the AppImage chooses which Qt to run on:

- **System Qt mode,** when your system has Qt 6.10 or newer with
  everything Kinoteka needs: the Qt libraries, all of one version, the
  Wayland platform plugin, the Qt Quick Controls, Dialogs and Layouts
  modules, KDE's `org.kde.desktop` style, and libwayland 1.23 or newer with
  `libwayland-egl`. Kinoteka then runs on your system's Qt, as
  an installed app does: it uses your KDE style, colours, fonts and file
  dialog, and your session's Qt variables.
- **Bundled Qt mode** otherwise, for example on GNOME or on Ubuntu 24.04
  (Qt 6.4). Kinoteka runs on the AppImage's own Qt, with Qt's **Fusion**
  style: the KDE styles (`org.kde.desktop`, and `org.kde.union` for the
  Union widget style) are built against the system's Qt and can't be loaded
  by the AppImage's. Set `QT_QUICK_CONTROLS_STYLE` to pick another of the Qt
  styles it carries (`Basic`, `Material`, `Universal`, `Imagine`). It
  ignores `QT_PLUGIN_PATH`, `QT_QPA_PLATFORM_PLUGIN_PATH`,
  `QML_IMPORT_PATH`, `QML2_IMPORT_PATH`, `QT_STYLE_OVERRIDE` and the
  platform theme of your session, so no plugin of the system's Qt is ever
  loaded into it. Its file dialog is still your desktop's: it asks for one
  through the XDG desktop portal.

The first line it writes to the terminal says which mode it chose, and in
bundled Qt mode why:

```
kinoteka: AppImage on the system's Qt 6.11.2
kinoteka: AppImage on the bundled Qt (Qt 6.4.2 is older than 6.10)
```

`KINOTEKA_APPIMAGE_QT=bundled` or `KINOTEKA_APPIMAGE_QT=system` forces a
mode. Forced system Qt mode on a system that doesn't pass the check may not
start; its line then ends with the reason. `mpv.conf`, the state and the log
are in the same folders as for any other Linux build (see "mpv.conf" below).

Kinoteka doesn't update itself. The AppImage carries update information that
points at the newest GitHub release, so
[AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) or
[Gear Lever](https://flathub.org/apps/it.mijorus.gearlever) update it in
place, downloading only the changed parts:

```sh
appimageupdatetool --check-for-update Kinoteka-*-x86_64.AppImage   # exit code 1: an update is available
appimageupdatetool --remove-old Kinoteka-*-x86_64.AppImage         # replace it with the newest release
```

To build the AppImage yourself, on Ubuntu 24.04 with Qt 6.10.3 and Qt 6.12.1
from the Qt installer and the pinned libraries below:

```sh
KINOTEKA_DEPS=~/kinoteka-deps QMAKE_BUILD=~/Qt/6.10.3/gcc_64/bin/qmake \
    QMAKE=~/Qt/6.12.1/gcc_64/bin/qmake \
    scripts/package-appimage.sh 0.1.0 out   # out/Kinoteka-0.1.0-x86_64.AppImage and .zsync
```

It makes a release build against `QMAKE_BUILD`'s Qt, the oldest the
AppImage accepts in system Qt mode, and bundles `QMAKE`'s. It assembles an
AppDir with the desktop entry, the metainfo, the icon, the launch hook
`packaging/linux/appimage-hook.sh` and its check of the system's Qt
`packaging/linux/appimage-qt-check.sh`, and runs `linuxdeploy` with its Qt
plugin. It then moves the bundled Qt and the Wayland client libraries apart,
into `usr/lib/qt`, where only bundled Qt mode finds them (decision D-4.7).
linuxdeploy and its plugins are pinned, with `appimageupdatetool`, in
[`third_party/linux-tools.toml`](third_party/linux-tools.toml) and
downloaded to `~/.cache/kinoteka-tools`. Build it on Ubuntu 24.04, not
Fedora: linuxdeploy's patchelf corrupts libraries with RELR relocations,
which Fedora's have, and that AppImage crashes at start. The release build
runs the same script.

## Installing the Flatpak on Linux

Download `Kinoteka-<version>-x86_64.flatpak` from the
[GitHub releases](https://github.com/Auxx/kinoteka/releases) and install it
for your user; Flatpak fetches the KDE runtime (`org.kde.Platform` 6.11) from
Flathub if it isn't installed yet:

```sh
flatpak install --user Kinoteka-0.1.0-x86_64.flatpak
flatpak run org.hexmode.Kinoteka /path/to/video.mkv
```

Kinoteka isn't on Flathub: to update, install the bundle of the newer
release the same way. It uses the KDE runtime's Qt and your desktop's KDE
style, and the pinned libmpv, FFmpeg and libplacebo built into the bundle.
On NVIDIA, hardware decoding (`nvdec`) needs the Flatpak NVIDIA driver
extension matching your driver (`flatpak list` shows
`org.freedesktop.Platform.GL.nvidia-…`); `flatpak update` installs it.

The Flatpak may use Wayland (no X11), the GPU, audio, the network (for
**File → Open URL…**), and **read the whole file system, read-only** (`--filesystem=host:ro`): Previous, Next and
auto-advance move through the other videos in the folder of the file you
open, and a sandbox that could read only the file you picked couldn't list
them. When the file dialog hands Kinoteka a document-portal path
(`/run/user/<uid>/doc/…`), Kinoteka asks the portal for the file's real path
and opens that. It can't write anywhere outside its own folders. It also reads your
`~/.config/kdeglobals`, read-only (`--filesystem=xdg-config/kdeglobals:ro`),
so it follows your KDE colours, fonts and widget style, Union included. A
change in System Settings applies when Kinoteka next starts. A Union style
of your own (in `~/.local/share/union/styles`) isn't found in the sandbox,
so Union draws its default style there, with your colours.

Inside the Flatpak, `mpv.conf` is in the sandbox's own configuration folder,
`~/.var/app/org.hexmode.Kinoteka/config/Kinoteka/mpv.conf`, and the state
and the log are in `~/.var/app/org.hexmode.Kinoteka/data/Kinoteka/`: Flatpak
sets `XDG_CONFIG_HOME` and `XDG_DATA_HOME` for the app. **File → Edit
mpv.conf** opens that file.

To build the Flatpak yourself (with `flatpak-builder` and Flathub as a
remote), keep flatpak-builder's folders outside the repository (here
`~/.cache/kinoteka-flatpak`): Cargo hangs when they are inside it, even
under `target/`.

```sh
flatpak-builder --user --install-deps-from=flathub --install --force-clean \
    --state-dir ~/.cache/kinoteka-flatpak/state ~/.cache/kinoteka-flatpak/build \
    packaging/flatpak/org.hexmode.Kinoteka.yml
# or a bundle:
flatpak-builder --user --install-deps-from=flathub --force-clean \
    --state-dir ~/.cache/kinoteka-flatpak/state --repo ~/.cache/kinoteka-flatpak/repo ~/.cache/kinoteka-flatpak/build \
    packaging/flatpak/org.hexmode.Kinoteka.yml
mkdir -p out
flatpak build-bundle --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo \
    ~/.cache/kinoteka-flatpak/repo out/Kinoteka-0.1.0-x86_64.flatpak org.hexmode.Kinoteka
```

The manifest [`packaging/flatpak/org.hexmode.Kinoteka.yml`](packaging/flatpak/org.hexmode.Kinoteka.yml)
builds the pinned libraries (below) with the same options as
`scripts/build-linux-deps.sh`, then Kinoteka with the SDK's `rust-stable`
extension. Cargo downloads the crates during the build, which Flathub
wouldn't allow. The release build builds the bundle in Flathub's KDE
container.

## Opening links

**File → Open URL…** (`Ctrl+U`) plays a direct `http` or `https` link to a
video file, such as `https://example.com/film.mkv`, in every package. A link
is a one-off: it isn't added to Recent files and doesn't resume where you
stopped.

Web pages (YouTube and the like) aren't supported. mpv's youtube-dl support
is on, though, so a page may play when [`yt-dlp`](https://github.com/yt-dlp/yt-dlp)
is on your `PATH`, or when `mpv.conf` points at it with
`script-opts=ytdl_hook-ytdl_path=<path to yt-dlp>`. This doesn't work in the
Flatpak, whose sandbox can't run a `yt-dlp` installed on your system.

As in mpv, HTTPS certificates aren't checked by default; add
`tls-verify=yes` to `mpv.conf` to check them.

## Linux (Fedora, KDE Plasma on Wayland)

### Prerequisites

```sh
sudo dnf install rustup \
  qt6-qtbase-devel qt6-qtbase-private-devel qt6-qtdeclarative-devel qt6-qtwayland-devel \
  mpv-devel wayland-protocols-devel wayland-utils vulkan-headers
rustup-init -y --default-toolchain none
```

`qt6-qtbase-private-devel` carries Qt's QPA headers, which the video surface
needs to find the main window's `wl_surface`; the video surface uses no
private Qt symbols.

Then add `~/.cargo/bin` to `PATH` (Fish: `fish_add_path ~/.cargo/bin`). The
Rust version pinned in `rust-toolchain.toml` is installed on the first build.
The build uses the system Qt (`qmake6`) and the system libmpv (`pkg-config mpv`),
which must be mpv 0.38 or newer (client API 2.3).

### Build and run

```sh
scripts/kwin-rule.sh install      # once, see below
scripts/run.sh                    # build and run
scripts/run.sh --release /path/to/video.mkv
```

Plain `cargo build` / `cargo test` work too, and so does `cargo xtask run`
(see "Running with cargo xtask" below).

### Patched qt-build-utils

The build uses a patched copy of qt-build-utils 0.10.0, the cxx-qt crate
that runs Qt's tools, in [`third_party/qt-build-utils`](third_party/qt-build-utils)
(the `[patch.crates-io]` table in `Cargo.toml`). The patch makes qmlcachegen
compile the QML to bytecode only (`--only-bytecode`, and
`--no-aot-validation` where qmlcachegen knows it). The C++ it writes
otherwise calls Qt's private symbols, which tie the binary to the Qt it was
built against, and the AppImage must run on the system's Qt too
(decision D-4.7). The patched lines are marked `Kinoteka:`. A cxx-qt
upgrade must carry the patch over to the new qt-build-utils, or drop it
once qt-build-utils can pass qmlcachegen's options itself.

### Pinned libraries

The packages and the Linux PR checks don't use the system libmpv: they build
libmpv, FFmpeg, libplacebo, libwayland, wayland-protocols and
nv-codec-headers from the sources pinned in [`third_party/linux-deps.toml`](third_party/linux-deps.toml)
(currently mpv **0.42.0**, FFmpeg **9.1**, libplacebo **7.387.0**) into a
prefix folder, and build Kinoteka against that prefix. To do the same in
development:

```sh
scripts/build-linux-deps.sh ~/kinoteka-deps     # once, and after each pin change
KINOTEKA_DEPS=~/kinoteka-deps cargo test
KINOTEKA_DEPS=~/kinoteka-deps scripts/run.sh --release /path/to/video.mkv
```

The script downloads each source, checks its SHA-256 (a mismatch stops it)
and builds it into the prefix; it installs nothing on the system.
`scripts/build-linux-deps.sh --list-packages` prints the Ubuntu 24.04
packages it needs (on Fedora, install their `-devel` counterparts, plus
`nasm`, `meson`, `ninja-build`, `luajit-devel`, `expat-devel` and
`libffi-devel`). With `KINOTEKA_DEPS` set, the build finds the libraries
through pkg-config in the prefix first and records the prefix as an rpath,
so the binary and the tests load them from there; the smoke test then checks
that libmpv and FFmpeg are the pinned versions. Without `KINOTEKA_DEPS`, the
system libraries are used as before. Changing `KINOTEKA_DEPS` or rebuilding
the prefix rebuilds the crate, and the build stops if the prefix was built
from other pins than `linux-deps.toml`.

To upgrade a library, change its `version`, `url` and `sha256` in
`linux-deps.toml` (`sha256sum` the downloaded tarball) and rebuild the
prefix; libraries of the old versions stay in it, so after an upgrade that
changes library versions, build into a fresh folder. libplacebo's git submodules (glad, jinja, markupsafe) are pinned next
to it, at the commits its `3rdparty/` folder names. Change the same `url`
and `sha256` in the Flatpak manifest
(`packaging/flatpak/org.hexmode.Kinoteka.yml`), in the same change:
`cargo xtask check-pins`, part of the PR checks, fails when a source of
`linux-deps.toml` isn't in the manifest with the same `url` and `sha256`.
The manifest also pins libass and LuaJIT, which the KDE SDK lacks (the
AppImage takes them from Ubuntu). Upgrade mpv on both
platforms together: here and in `third_party/libmpv.toml` (Windows, see
"libmpv" below), on the same release line.

### KWin rule for development

Wayland apps can't choose their own monitor, so a KWin window rule opens
Kinoteka on the secondary monitor during development. It applies only when the
window opens, so the window can still be moved to another monitor; an older
rule that forced the monitor is out of date. `scripts/run.sh` refuses
to start without it. The rule matches only windows whose app ID is exactly
`org.hexmode.Kinoteka`, and lives in `~/.config/kwinrulesrc` as the group
`[kinoteka-dev]`. A rule installed before the app ID changed from `kinoteka`
matches nothing, and `scripts/run.sh` asks for it again: run
`scripts/kwin-rule.sh install` once more.

```sh
scripts/kwin-rule.sh install [SCREEN]   # KWin screen index, default 1 (DP-3 on the owner's machine)
scripts/kwin-rule.sh remove             # removes it again
```

It's also visible (and removable) in System Settings → Window Management →
Window Rules.

## Prerequisites (Windows)

| Item          | Version / location                                                       |
| ------------- | ------------------------------------------------------------------------ |
| Rust          | 1.100.1, `x86_64-pc-windows-msvc` (pinned in `rust-toolchain.toml`)      |
| C++ toolchain | Visual Studio 2022 or newer (Build Tools or any edition) with the x64 C++ tools and a Windows SDK |
| Qt            | 6.12.1, **MSVC 2022 64-bit** kit at `C:\Qt\6.12.1\msvc2022_64`           |
| libmpv        | fetched by `scripts/fetch-libmpv.ps1`, see below                         |

### libmpv

Run this once after cloning, and again whenever `third_party/libmpv.toml`
changes:

```powershell
./scripts/fetch-libmpv.ps1
```

It downloads the libmpv build pinned in
[`third_party/libmpv.toml`](third_party/libmpv.toml) (currently
[shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake/releases)
release **`20261111`**, libmpv `v0.42.0-38-gbcde6b93c`), checks its SHA-256 and
unpacks it into the git-ignored `third_party/mpv/windows-x86_64/`
(`bin/libmpv-2.dll`, `include/mpv/`, `lib/libmpv.dll.a`). If that version is
already installed, it does nothing; `-Force` reinstalls it.

To change the libmpv version, edit `release`, `asset` and `sha256` in
`third_party/libmpv.toml` (the release page lists each asset's SHA-256 digest)
and run the script again. Upgrade the Linux mpv in the same change (see
"Pinned libraries" above).

The build generates an MSVC import library (`mpv.lib`) from the DLL itself,
and regenerates it when the DLL changes.

## Build and run

From PowerShell in the repository root:

```powershell
./scripts/fetch-libmpv.ps1              # once, see "libmpv" above
./scripts/run.ps1                       # opens on monitor 1 (the secondary one)
./scripts/run.ps1 -File D:\video\hdr.mkv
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

`dev-env.ps1` loads the newest Visual Studio that has the x64 C++ tools, as
the PR checks do, because a newer Visual Studio install without them (for
example one with only the UWP workload) would otherwise be picked, and the
build fails with `cannot open include file` or `LNK1104: cannot open file
'msvcrt.lib'`. It also sets `QMAKE` to the MSVC build of Qt. If every Visual
Studio you have includes the x64 C++ tools and `QMAKE` is set in your user
environment, plain `cargo` works without it.

## Running with cargo xtask

`cargo xtask run` builds and runs Kinoteka the same way on Windows and Linux,
doing what `scripts/run.ps1` and `scripts/run.sh` do. The scripts stay for
now, until one of the two ways is chosen.

```sh
cargo xtask run [--release] [--screen=N] [--fullscreen] [--quit-after=SECS] [--mpv-dll=PATH] [FILE]
```

| Option              | What it does                                                                    |
| ------------------- | ------------------------------------------------------------------------------- |
| `--release`         | Builds and runs the release profile                                             |
| `--screen=N`        | Opens on monitor `N`; on Windows the default is 1 (the secondary monitor), on Linux the KWin rule places the window |
| `--fullscreen`      | Starts in full screen                                                           |
| `--quit-after=SECS` | Quits after `SECS` seconds                                                      |
| `--mpv-dll=PATH`    | Windows only: runs with another `libmpv-2.dll`, e.g. to compare builds          |
| `FILE`              | The video to open                                                               |

On Linux it refuses to run without the KWin rule, like `run.sh`. On Windows it
loads the same Visual Studio environment as `dev-env.ps1` for Kinoteka's build (unless
`dev-env.ps1` already did), runs `windeployqt` when the binary changed and
copies libmpv next to it. `xtask` itself is compiled before that, with the
Visual Studio rustc finds on its own: on a machine with a newer, incomplete
Visual Studio, load `. ./scripts/dev-env.ps1` before the first `cargo xtask`
(and after `cargo clean`). Kinoteka's exit code becomes the command's; an
unknown option exits with 2.

## Checks

Every pull request and every push to `master` runs the PR checks
(`.github/workflows/checks.yml`) on a Windows and a Linux runner. Run the same
five commands locally before pushing (on Windows, after
`. ./scripts/dev-env.ps1`):

```sh
cargo xtask check-version
cargo xtask check-pins
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The version check (`cargo xtask check-version`) fails when a file that carries
Kinoteka's version disagrees with `Cargo.toml`: `Cargo.lock`, the MSIX
manifest (`X.Y.Z.0`) and the newest release in the AppStream metainfo. The
list is `CARRIERS` in `xtask/src/version.rs`; the release build runs the check
too, before it builds anything.

## Releasing

A release starts with the release tool, run on Windows or Linux from an
up-to-date `master` with a clean working tree, signed in to the GitHub CLI
(`gh auth login`):

```sh
cargo xtask release <major | minor | patch>
```

It fetches from `origin` and refuses, changing nothing, unless the current
branch is `master`, the working tree is clean (untracked files included),
local `master` is identical to `origin/master`, the version check passes, and
neither the tag `vX.Y.Z` nor the branch `release/vX.Y.Z` exists yet for the
next version. Then it:

1. bumps the given part of the version in `Cargo.toml` (`patch` turns `1.4.2`
   into `1.4.3`, `minor` into `1.5.0`, `major` into `2.0.0`);
2. writes it to every file the version check reads, on a new branch
   `release/vX.Y.Z`, and runs the check again;
3. commits it as "Release vX.Y.Z", pushes the branch and opens the release
   pull request to `master`, printing its URL;
4. switches back to `master`.

It never pushes to `master`, tags or deletes anything. If a step after the
branch was created fails, it prints what it had done and the commands that
undo it; if only opening the pull request failed, it also prints the `gh`
command that opens it by hand. `--no-pr` stops after the push, without `gh`.

Review the release pull request and merge it once the PR checks pass, as a
merge commit or a squash. Nothing else is needed: on every push to `master`
the `tag-release` workflow runs `cargo xtask release-tag`, which prints
`vX.Y.Z` when the push changed the version in `Cargo.toml` (compared with the
commit `master` was at before the push, so the bump needn't be the push's last
commit) and no tag `vX.Y.Z` exists on `origin` yet. Only then must the files
carrying the version agree; other pushes aren't failed by them. Then the
workflow pushes the annotated tag `vX.Y.Z` on the merge commit and runs the
release build for it, which publishes the GitHub release with the four
packages. A push that leaves the version alone, or whose tag already exists,
tags nothing. The workflow writes nothing else to the repository.

If the release build fails after the tag was pushed, use **Re-run failed
jobs** on that `tag-release` run: it keeps the tag and builds again. **Re-run
all jobs** finds the tag already on `origin` and skips the release build.

A tag pushed by the workflow doesn't start other workflows, so the workflow
calls the release build itself. A `v*` tag pushed by hand starts the release
build on its own: use that to release a commit the workflow didn't tag. Both
routes share one concurrency group per tag, so two builds of the same release
never run at once.

## mpv.conf

Kinoteka has no settings window: its configuration is an ordinary mpv
`mpv.conf`, with mpv's own syntax, including `[profile]` sections. It lives in
Kinoteka's configuration folder:

| Platform | `mpv.conf`                                                   |
| -------- | ------------------------------------------------------------ |
| Windows  | `%APPDATA%\Kinoteka\mpv.conf`                                |
| MSIX     | `%LOCALAPPDATA%\Packages\62205hexmode.org.Kinoteka_3ry6maq71w39w\LocalCache\Roaming\Kinoteka\mpv.conf` |
| Linux    | `$XDG_CONFIG_HOME/Kinoteka/mpv.conf` (normally `~/.config/Kinoteka/mpv.conf`) |
| Flatpak  | `~/.var/app/org.hexmode.Kinoteka/config/Kinoteka/mpv.conf`   |

When there is no `mpv.conf`, Kinoteka creates one with its defaults:
`profile=high-quality`, `hwdec` (`nvdec` on Linux when every display GPU is
NVIDIA, otherwise `auto-safe`), `video-sync=display-resample`,
`interpolation=yes` and `tscale=oversample`. After that the file is yours:
Kinoteka never changes it. Delete it to get the defaults back. Changes apply
the next time Kinoteka starts. These defaults are the playback options the
prototypes had built in; Kinoteka itself only sets the options listed below.

The volume and mute are the exception: Kinoteka saves them in `state.json`
in its data folder and restores them at the next start, so `volume=` and
`mute=` in `mpv.conf` only apply on the first start, until Kinoteka has
saved its own. To make `mpv.conf` decide again, delete
`state.json` (this also clears Recent files).

`target-contrast` is the default for **Play → Contrast ratio**: every file plays
with it unless a different contrast ratio was chosen for that file in the menu,
which Kinoteka saves in `state.json`. On Windows with the display in HDR
mode, `target-contrast=inf` shows SDR black as black.

This is the only file Kinoteka loads: mpv's own configuration
(`~/.config/mpv`, `%APPDATA%\mpv`, `portable_config`), with its
`input.conf`, scripts and `watch_later`, has no effect. At each start Kinoteka
writes a filtered copy, with the ignored options commented out, to
`mpv/mpv.conf` in its data folder, and gives that to libmpv. If libmpv refuses
to start with it, Kinoteka logs why and plays without it.

Kinoteka ignores the options that would break it or that it sets itself,
whatever their value, in every form (`--vo=gpu`, `no-osc`) and inside
profiles too. `*` marks a prefix: `autofit*` also covers `autofit-larger`.

| Option(s)                                                                                          | Why Kinoteka ignores it                                |
| -------------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| `vo`, `wid`, `gpu-api`, `gpu-context`                                                              | Kinoteka chooses the video output and its window.      |
| `fullscreen`, `fs`, `border`, `geometry`, `autofit*`, `ontop`, `force-window`                      | Kinoteka manages its own window.                       |
| `target-colorspace-hint`, `target-trc`, `target-prim`, `target-peak`                               | Kinoteka sets the output colour space for each file.   |
| `input-default-bindings`, `input-vo-keyboard`, `input-conf`, `osc`, `cursor-autohide`              | Kinoteka handles input and its own controls.           |
| `drag-and-drop`                                                                                    | Kinoteka opens dropped files itself.                   |
| `keep-open`, `idle`                                                                                | Kinoteka needs mpv to stay open to play the next file. |
| `loop`, `loop-file`, `loop-playlist`                                                               | Kinoteka plays the next file when one ends.            |
| `pause`                                                                                            | Kinoteka starts every file it opens playing.           |
| `save-position-on-quit`, `resume-playback`, `watch-later*`, `write-filename-in-watch-later-config`, `ignore-path-in-watch-later-config`, `start` | Kinoteka remembers positions itself. |
| `include`, `config`, `config-dir`                                                                  | Kinoteka loads `mpv.conf` itself.                      |

mpv's built-in profiles can't change these either: after loading the file,
Kinoteka sets its own options again, and puts back mpv's default for any
other listed option that `profile=pseudo-gui`, `profile=encoding` and the
like set.

Each ignored option is named in `kinoteka.log` (see [Debugging](#debugging))
with its line number in `mpv.conf`.

## Debugging

Kinoteka logs to `kinoteka.log` in its data folder (`%LOCALAPPDATA%\Kinoteka`
on Windows, `%LOCALAPPDATA%\Packages\62205hexmode.org.Kinoteka_3ry6maq71w39w\LocalCache\Local\Kinoteka` for the
MSIX unless `%LOCALAPPDATA%\Kinoteka` already existed, `$XDG_DATA_HOME/Kinoteka` on Linux) and to stderr. The file holds
the current run only: the version, the folders, the libmpv and FFmpeg
builds, the hardware decoder in use, and mpv's own warnings and errors, such
as a line in `mpv.conf` it could not use.

Set `KINOTEKA_DEBUG=1` to also log every mpv command and event:

```powershell
$env:KINOTEKA_DEBUG = '1'; ./scripts/run.ps1
```

On Linux, set `KINOTEKA_SURFACE=qpa` to show the video on a Qt child
window's surface instead of Kinoteka's own subsurface, to check the fallback
used where the compositor lacks `wl_subcompositor` or `wp_viewporter`. The
log says which one is in use (`video surface: own` or `video surface: qpa`).

Set `KINOTEKA_CONFIG_DIR` and `KINOTEKA_DATA_DIR` to point Kinoteka at other
configuration and data folders (used as given, for tests and development).

Set `KINOTEKA_MPV_LOG=<file>` to write mpv's own log (verbose, with input tracing).

## Licences

Kinoteka is under the MIT licence (`LICENSE`). It ships eleven icons from KDE's
Breeze icon theme, in `qml/icons/`, as the fallback for the control bar's
buttons when the platform's icon theme lacks them. They are under the GNU
Lesser General Public License, version 3 or later, as their licence file
`qml/icons/COPYING-ICONS` says; `qml/icons/README.md` names the release they
come from.

bump
