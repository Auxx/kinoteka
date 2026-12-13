# Packages

> Status: **Draft**

This file covers the four packages Kinoteka ships in: the NSIS installer and
the MSIX package on Windows, the AppImage and the Flatpak on Linux. It says
what every package contains, how it installs, what it registers with the
desktop and how its libmpv is pinned. It is MVP area 4,
[Packages](../product/mvp.md#4-packages-req-pkg). How the packages are built
and published (the release build) is in [CI and releases](releases.md); this
file says what comes out. Points marked _(My call.)_ come from the MVP with
that mark, or were decided while writing this file; the packaging choices
behind them are decisions D-4.1 to D-4.6 in
[decisions.md](../architecture/decisions.md#d-4-packages).

Every package is built by the release build for x86-64 only, and bundles its
own Qt and its own libmpv: none uses the system's libmpv (vision goal 4).
_(My call.)_ The packages are unsigned except where a store signs them;
code signing is out of scope for the MVP.

## REQ-PKG-001: Every package

Each of the four packages carries Kinoteka's version and app ID, bundles
everything Kinoteka needs besides the GPU drivers and the desktop itself,
and registers Kinoteka as an "Open with" choice for video files without
making it the default.

The app ID is `org.hexmode.Kinoteka` (owner decision, 2026-11-29). It is the
Flatpak ID, the name of the `.desktop` file and of the AppStream metainfo,
the Wayland app ID and the icon name. The MSIX has the Store's own
identity instead (REQ-PKG-003). The development KWin rule
(`scripts/kwin-rule.sh`) matches it too.

**Acceptance criteria**

- **AC-PKG-001.1** Each package is built for x86-64 and contains no build for
  another architecture. _(My call.)_
- **AC-PKG-001.2** Each package bundles Qt and libmpv (with its FFmpeg and
  libplacebo, on Linux). Installed on a machine with no Qt and no libmpv
  installed, Kinoteka starts and plays a file from it. The Flatpak gets Qt
  from its runtime (REQ-PKG-005), which is the same thing for a Flatpak.
- **AC-PKG-001.3** On Linux, the running app's Wayland app ID, its `.desktop`
  file name and its AppStream metainfo ID are `org.hexmode.Kinoteka`; the
  Flatpak's ID is the same.
- **AC-PKG-001.4** After installing any package, Kinoteka appears in the
  desktop's "Open with" list for each extension in the folder list's
  video file extensions (REQ-PLAY-001), and choosing it opens the file as a
  file on the command line does (REQ-UI-005). Installing a package does not
  change which app opens those files by default. _(My call.)_ The AppImage
  has no installer: it registers once Gear Lever or AppImageLauncher
  integrates it, which installs its `.desktop` file. _(My call.)_
- **AC-PKG-001.5** Each package carries the version in `Cargo.toml`: in its
  file name (`Kinoteka-<x.y.z>-…`), in what the system shows for the
  installed app, and in **Help → About Kinoteka** (REQ-UI-004). The version
  check (REQ-REL-005) covers every file in the repository that states it.
- **AC-PKG-001.6** Each package has Kinoteka's icon: in the Start menu or the
  application launcher, on the window and in the "Open with" list.
- **AC-PKG-001.7** Each package plays `http` and `https` links (REQ-UI-008):
  on Linux, FFmpeg is built with GnuTLS. Certificates are checked only when
  `mpv.conf` sets `tls-verify=yes`, as in mpv. (Owner request, 2026-12-03.)

## REQ-PKG-002: NSIS installer

An ordinary per-machine Windows installer (`Kinoteka-<x.y.z>-x64-setup.exe`),
built with NSIS. It bundles the Qt runtime (`windeployqt`), the libmpv
pinned in `third_party/libmpv.toml` and the MSVC runtime, and it is not
signed. _(My call.)_

**Acceptance criteria**

- **AC-PKG-002.1** The installer asks for administrator rights, installs to
  `Program Files\Kinoteka` by default, adds a Start-menu entry and registers
  an uninstaller in **Settings → Apps** with Kinoteka's name, version and
  icon.
- **AC-PKG-002.2** Kinoteka starts on a clean Windows 10 or 11 machine with
  nothing else installed: the Qt files, `libmpv-2.dll` and the MSVC runtime
  DLLs are next to `kinoteka.exe`. _(My call: the MSVC runtime is
  app-local, so no redistributable installer runs.)_
- **AC-PKG-002.3** The installer is unsigned; SmartScreen's warning when it
  is run is accepted. _(My call.)_
- **AC-PKG-002.4** Installing over an existing installation replaces it: no
  file of the old version stays behind, and the Start-menu entry and the
  uninstaller appear once.
- **AC-PKG-002.5** The uninstaller removes the installed files, the
  Start-menu entry and the "Open with" registration. It leaves the
  configuration folder and the data folder (REQ-CONF-001) alone.
  _(My call.)_

## REQ-PKG-003: MSIX package

A Windows package (`Kinoteka-<x.y.z>-x64.msix`) for upload to the Microsoft
Store, which signs it. The release build produces it unsigned; uploading it
is a manual step for the owner. It contains the same files as the NSIS
installer.

The Store identity comes from the owner's reservation of the name
"Kinoteka" in Microsoft Partner Center (owner, 2026-11-30). These values are
public (every Store package carries them), so they are committed in the
manifest:

| Value                                    | Reserved value                              |
| ---------------------------------------- | ------------------------------------------- |
| `Package/Identity/Name`                  | `62205hexmode.org.Kinoteka`                 |
| `Package/Identity/Publisher`             | `CN=A139D0AB-B22F-434F-A983-4845D29D550E`   |
| `Package/Properties/PublisherDisplayName`| `hexmode.org`                               |
| `Package/Properties/DisplayName`         | `Kinoteka` (the reserved name)              |
| Package family name                      | `62205hexmode.org.Kinoteka_3ry6maq71w39w`   |
| Store ID                                 | `9P19XX4T7189`                              |

No signing key or Partner Center credential is ever committed.

**Acceptance criteria**

- **AC-PKG-003.1** The release build's `.msix` is unsigned and has the
  version in `Cargo.toml` as `X.Y.Z.0`.
- **AC-PKG-003.2** The manifest's identity name, publisher, publisher
  display name and display name are the reserved values in the table above,
  so that Partner Center accepts the package. Installed, the package's
  family name is `62205hexmode.org.Kinoteka_3ry6maq71w39w`. The README links
  to the Store listing by its Store ID.
- **AC-PKG-003.3** For local testing, a script in the repository signs the
  package with a self-signed test certificate whose subject matches the
  manifest's publisher, so that it installs on the owner's machine. CI never
  uses it. The certificate and its private key stay in the owner's
  certificate store or outside the repository; `.gitignore` excludes
  `*.pfx`.
- **AC-PKG-003.4** The MSIX keeps file-system write virtualisation and
  declares no `unvirtualizedResources` capability. Installed from it on a
  machine without the real `Kinoteka` folders, Kinoteka's files are in the
  package's private folders under
  `%LOCALAPPDATA%\Packages\<package family name>\LocalCache` (`Roaming\Kinoteka`
  for the configuration folder, `Local\Kinoteka` for the data folder); a
  real folder that already exists is used instead (D-4.4). In both cases
  **Edit mpv.conf** opens the file Kinoteka loads by its physical path
  (AC-CONF-001.4, AC-CONF-005.5, D-4.4).
- **AC-PKG-003.5** Removing the MSIX package removes its private folders; a
  real `%APPDATA%\Kinoteka` or `%LOCALAPPDATA%\Kinoteka`, and what the MSIX
  wrote into it, stays. _(Follows from AC-PKG-003.4.)_

## REQ-PKG-004: AppImage

A single-file Linux package (`Kinoteka-<x.y.z>-x86_64.AppImage`) that bundles
Qt 6.12, the Qt Wayland platform plugin, and the libmpv, FFmpeg and
libplacebo built from pinned sources (REQ-PKG-006). It uses the host's GPU
drivers. _(My call.)_ It runs Kinoteka on the host's own Qt when that is
recent and complete, so it looks like any other app on the desktop (system
Qt mode), and on the Qt it bundles otherwise (bundled Qt mode). (AppImage
prototype, 2026-12-12.)

The AppImage updates itself with the **zsync** method (owner decision,
2026-11-30): it carries AppImage update information that points at the
newest GitHub release, and every release has the AppImage's `.zsync` file
next to it, so AppImageUpdate-compatible tools (AppImageUpdate,
`appimageupdatetool`, Gear Lever, AppImageLauncher) download only the
changed blocks. Kinoteka itself has no update UI in the MVP (D-4.6).

**Acceptance criteria**

- **AC-PKG-004.1** The AppImage runs on current Fedora with KDE Plasma
  without installing anything, and plays HDR on an HDR display as the
  development build does (D-2.2), in both modes.
- **AC-PKG-004.2** The AppImage starts in bundled Qt mode and plays an SDR
  file on Ubuntu 24.04 LTS (Qt 6.4.2). HDR is checked on Fedora with KDE
  Plasma only. _(My call.)_
- **AC-PKG-004.3** At each start, the AppImage's launch hook chooses the
  mode from the host's files, without starting Qt. It chooses **system Qt
  mode** when the host has all of the following: Qt 6 of at least the minor
  version Kinoteka is built against (6.10, D-4.1); `libQt6Core`, `Gui`,
  `Qml`, `Quick`, `QuickControls2`, `Widgets`, `DBus` and `WaylandClient`,
  all of one version; the `wayland` platform plugin and the
  `QtQuick.Controls`, `QtQuick.Dialogs`, `QtQuick.Layouts` and
  `org.kde.desktop` QML modules next to them; `libwayland-client` 1.23 or
  newer; and `libwayland-egl`. Otherwise it chooses **bundled Qt
  mode**. The first line Kinoteka writes to stderr names the mode:
  `kinoteka: AppImage on the system's Qt <version>`, or
  `kinoteka: AppImage on the bundled Qt (<reason>)`, where the reason names
  the first part that is missing or too old (for example
  `Qt 6.4.2 is older than 6.10`). (AppImage prototype, 2026-12-12;
  `org.kde.desktop`, `QtQuick.Dialogs`, `QtQuick.Layouts` and libwayland:
  _(My call.)_)
- **AC-PKG-004.4** The AppImage runs on Wayland only; it does not fall back
  to X11. _(My call: the MVP is Wayland-only on Linux.)_
- **AC-PKG-004.5** The AppImage's GPU decoding works with the host's drivers
  on AMD and Intel (VA-API) and on NVIDIA (NVDEC) where the host has the
  driver; where it doesn't, playback falls back to software decoding.
- **AC-PKG-004.6** The AppImage embeds the update information
  `gh-releases-zsync|Auxx|kinoteka|latest|Kinoteka-*-x86_64.AppImage.zsync`
  (`appimageupdatetool --check-for-update` reads it), and the release build
  attaches `Kinoteka-<x.y.z>-x86_64.AppImage.zsync`, made from the same
  AppImage, to the release next to it.
- **AC-PKG-004.7** With an older Kinoteka AppImage and a newer published
  release, `appimageupdatetool <AppImage>` replaces it with the newer
  AppImage, which starts and shows the newer version in the About window;
  with no newer release, the tool reports it up to date and changes nothing.
- **AC-PKG-004.8** Kinoteka does not check for updates or download anything
  by itself. _(My call: D-4.6.)_
- **AC-PKG-004.9** **File → Open file…** in the AppImage shows the desktop's own
  file dialog: in bundled Qt mode through the XDG desktop portal (KDE's on
  Plasma, GNOME's on GNOME), through the bundled Qt's `xdgdesktopportal`
  platform theme; in system Qt mode through the host's platform theme
  (KDE's own on Plasma). The chosen file opens with its real path, so its
  folder list works. Without a running portal, bundled Qt mode shows Qt's
  own dialog instead.
- **AC-PKG-004.10** In system Qt mode, Qt, its plugins, QML modules, styles
  and platform theme are the host's, and the session's Qt variables are left
  as they are. Kinoteka chooses its style as a development build does
  (`org.kde.desktop`, or `org.kde.union` with Union, D-1.3), so it follows
  the user's KDE style, colours and fonts. From the AppImage it loads only
  libmpv, FFmpeg, libplacebo and the libraries they need that the host's Qt
  hasn't already loaded (D-4.7). (AppImage prototype, 2026-12-12.)
- **AC-PKG-004.11** In bundled Qt mode, Kinoteka runs on the AppImage's
  Qt 6.12 with Qt's **Fusion** style, not `org.kde.desktop`, which the
  bundled Qt can't load (D-4.2). `QT_QUICK_CONTROLS_STYLE` still overrides
  it. Plugins and QML modules from the host's Qt are never loaded, whatever
  the session's environment says.
- **AC-PKG-004.12** `KINOTEKA_APPIMAGE_QT=system` or `=bundled` forces a
  mode. Forced system Qt mode on a host that fails the check may not start;
  its log line then ends with the check's reason:
  `on the system's Qt (KINOTEKA_APPIMAGE_QT=system, though: <reason>)`.
  _(My call.)_

## REQ-PKG-005: Flatpak

A Flatpak (`Kinoteka-<x.y.z>-x86_64.flatpak`, a single-file bundle attached
to the GitHub release) built on the KDE runtime, with libmpv, FFmpeg and
libplacebo built from the same pinned sources as the AppImage (REQ-PKG-006).
Publishing on Flathub is out of scope. _(My call.)_

**Acceptance criteria**

- **AC-PKG-005.1** The Flatpak uses `org.kde.Platform` as its runtime, at
  the newest version whose Qt is 6.11 or newer, and the `org.kde.desktop`
  style, or `org.kde.union` with KDE's Union widget style (D-1.3).
- **AC-PKG-005.2** Its permissions are Wayland (no X11 socket and no X11
  fallback), the GPU (`--device=dri`), audio (PulseAudio, which PipeWire
  serves), read-only access to the whole file system (D-4.5), read-only
  access to the user's `kdeglobals`, for their KDE colours, fonts and widget
  style (D-1.3), and the network, for Open URL (REQ-UI-008); nothing else. _(My call.)_
- **AC-PKG-005.3** A file opened from anywhere the user can read, by any
  route, plays, and Previous and Next move through its folder list
  (REQ-PLAY-001, REQ-PLAY-002) A file the document portal hands over as
  `/run/user/<uid>/doc/<id>/<name>` (the file dialog may, since the sandbox
  can't write the file) is opened by its real path, which the portal's
  `GetHostPaths` gives, when the sandbox can read it: the folder list,
  Recent files and the saved position all use the real path. When the
  portal can't say or the real path can't be read (it is in `/tmp`), the
  file plays alone, with Previous and Next disabled. _(My call.)_
- **AC-PKG-005.4** Installed with `flatpak install` from the bundle,
  Kinoteka runs on current Fedora with KDE Plasma and plays HDR on an HDR
  display as the development build does (D-2.2).
- **AC-PKG-005.5** Inside the Flatpak the configuration folder and the data
  folder are the sandbox's own (`~/.var/app/org.hexmode.Kinoteka/config/Kinoteka`
  and `~/.var/app/org.hexmode.Kinoteka/data/Kinoteka`), because Flatpak sets
  `XDG_CONFIG_HOME` and `XDG_DATA_HOME` (REQ-CONF-001). **Edit mpv.conf**
  opens that file, and the README gives that path for Flatpak users.
  _(My call.)_
- **AC-PKG-005.6** The Flatpak build may download Rust crates during the
  build (D-4.3); the bundle is built in CI by the release build, not on
  Flathub.

## REQ-PKG-006: Pinned libmpv

The libmpv every package ships is pinned in the repository, so that an
upgrade is a reviewed change: `third_party/libmpv.toml` for Windows (as
now), and a file in `third_party/` for the Linux sources (mpv, FFmpeg,
libplacebo and the headers they need), each by version, URL and SHA-256.
_(My call.)_

**Acceptance criteria**

- **AC-PKG-006.1** Every library source a package builds or downloads (the
  Windows libmpv archive, and the Linux mpv, FFmpeg, libplacebo, their
  headers and the AppImage tools) is pinned in `third_party/` by URL and
  SHA-256, and the build fails if a download's SHA-256 does not match.
- **AC-PKG-006.2** The AppImage and the Flatpak build the same mpv, FFmpeg
  and libplacebo versions from the same sources. A check in the PR checks
  fails when the Flatpak manifest's sources differ from the pins in
  `third_party/`. _(My call.)_
- **AC-PKG-006.3** The Linux mpv is 0.42 or newer, from the same release
  line as the Windows build.
- **AC-PKG-006.4** Upgrading libmpv on one platform is one change to the
  pins (and, for the Flatpak, the manifest); the README says how to do it
  for each platform, and that both platforms are upgraded together.
  _(My call.)_
- **AC-PKG-006.5** Kinoteka started from any package writes the startup
  facts of NF-1.2 (libmpv's `mpv-version` and `ffmpeg-version`) and NF-1.3
  (`hwdec-current`) to its log, so that a package with a broken libmpv
  shows why. _(From the MVP's risk "HDR inside the packages".)_

## Open questions

None at the moment.
