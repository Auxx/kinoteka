# AppImage on the system's Qt: checklist and results

> Status: **The switch works** (owner, 2026-12-12): A1–A8 passed. A9
> failed: the full-screen controls' tooltips are broken, as on `master`
> (#78, plan 06 not merged yet).

The owner's checklist for the
[AppImage startup switch prototype](../superpowers/plans/2026-12-12-0.5.0-02-appimage-system-qt-prototype.md)
(issue #82), branch `prototype/appimage-system-qt`, never merged.

The question is whether one AppImage can run Kinoteka on the host's Qt when
the host has a recent, complete Qt (it then looks native: KDE's style,
colours and fonts), and on its bundled Qt otherwise, as 0.4.0 does. Plan 03
turns the findings below into requirements (AC-PKG-004.3, D-4.2, D-1.3's
AppImage sentence), and plan 04 builds them into the product.

## Build and run

The AppImage comes from the temporary workflow
`.github/workflows/prototype-appimage.yml`, which runs the release build's
`appimage` job on Ubuntu 24.04 for each push to the branch. It builds
Kinoteka against Qt 6.10 and bundles Qt 6.12.1:

```sh
gh run download -R Auxx/kinoteka -n appimage \
    $(gh run list -R Auxx/kinoteka -w prototype-appimage -b prototype/appimage-system-qt -L 1 --json databaseId -q '.[0].databaseId')
chmod +x Kinoteka-0.0.0-x86_64.AppImage
./Kinoteka-0.0.0-x86_64.AppImage <file>                                # the hook decides
KINOTEKA_APPIMAGE_QT=system  ./Kinoteka-0.0.0-x86_64.AppImage <file>   # host mode
KINOTEKA_APPIMAGE_QT=bundled ./Kinoteka-0.0.0-x86_64.AppImage <file>   # bundled mode
```

The first line on stderr names the mode:
`kinoteka: AppImage on the system's Qt <version>` or
`kinoteka: AppImage on the bundled Qt (<reason>)`.

To see which copy of each library a mode loads:

```sh
LD_DEBUG=libs ./Kinoteka-0.0.0-x86_64.AppImage --quit-after=3 <file> 2>&1 |
    grep -E 'calling init: .*(libQt6Core|libglib|libicu|libstdc|libwayland-client|libxkbcommon)'
```

The variables:

| Variable | Values | Effect |
|---|---|---|
| `KINOTEKA_APPIMAGE_QT` | unset, `system`, `bundled` | Unset: the hook checks the host's Qt and picks the mode. `system` forces host mode even if the check fails (the log line then gives the check's reason); `bundled` forces bundled mode |
| `LD_DEBUG` | `libs` | glibc's loader prints where it finds each library |
| `KINOTEKA_DEBUG` | set | Kinoteka's debug log, with timestamps |

## Checkpoints

Fill in each cell with pass, fail or a note.

| # | Checkpoint | Expected | Host mode | Bundled mode | Notes |
|---|---|---|---|---|---|
| A1 | Fedora KDE, unset: log line | `on the system's Qt 6.11.x` | OK | — | |
| A2 | Fedora KDE, host mode: look | `org.kde.desktop` (or `org.kde.union` with Union), the user's colours and fonts, like the development build | OK | — | |
| A3 | Fedora KDE, `KINOTEKA_APPIMAGE_QT=bundled` | Fusion, as the 0.4.0 AppImage | — | OK | |
| A4 | Both modes: an HDR10 and an SDR file | As mpv shows them (AC-PKG-004.1) | OK | OK| |
| A5 | Both modes: **File → Open file…** | The desktop's own dialog; the file opens with its real path (AC-PKG-004.9) | OK | OK| |
| A6 | Both modes: `LD_DEBUG=libs <AppImage> 2>&1 \| grep -E 'libQt6Core\|libglib\|libicu\|libstdc'` | Host mode: all from `/usr`; bundled mode: Qt and its libraries from the AppImage | OK | OK| |
| A7 | Ubuntu 24.04 LTS (VM), unset | `on the bundled Qt (Qt 6.4.2 is older than …)`, plays an SDR file (AC-PKG-004.2) | — | OK | |
| A8 | Fedora, `qt6-qtwayland` removed in a toolbox or VM | `on the bundled Qt (… libqwayland.so is missing)` | — | OK | |
| A9 | Both modes: the full-screen controls' tooltips | As plan 06 fixed them (if 06 is merged; else note it) | fail | fail | Broken in full screen: #78, which plan 06 fixes, isn't merged yet. Plan 04 needs 06 for this reason |

**Verdict:** the switch works: **yes** (owner, 2026-12-12).

The rules for plan 03 to write, from the findings below:

- **The check:** host mode when the host's Qt is at least the Qt Kinoteka
  is built against (6.10), its eight libraries are all there at the same
  version, and its `wayland` platform plugin and `QtQuick/Controls` are
  next to them; bundled mode otherwise, with the reason in the log line.
  No version cap (plan 03 may revisit this, see "Version cap").
- **The library rule:** the bundled Qt and what only it needs live apart
  (`usr/lib/qt`) and are on the library path in bundled mode only; libmpv,
  FFmpeg, libplacebo and what they need stay in `usr/lib` in both modes.
- **The settings:** host mode keeps the session's Qt variables and
  Kinoteka's own style choice (D-1.3); bundled mode keeps 0.4.0's
  (Fusion, the portal theme, only the AppImage's plugins and QML modules).
- **The binary:** no private Qt symbol (QML as bytecode without AOT
  validation, or as plain resources) and no `QNativeInterface`.

## Findings

### The check

`packaging/linux/appimage-qt-check.sh`, sourced by the hook, defines
`kinoteka_host_qt`. It looks at files only and never starts Qt:

- It finds `libQt6Core.so.6` through `ldconfig -p`, as the hook finds libva.
  The host's Qt version is the name of the file the link points to
  (`libQt6Core.so.6.11.2` → `6.11.2`). The library folder is that file's
  real folder: Fedora's `ldconfig` says `/lib64`, a link to `/usr/lib64`.
- The host's Qt must be at least the Qt Kinoteka was built against. The
  packaging writes that version to `usr/share/kinoteka/qt-version` from
  `qmake -query QT_VERSION` of the build's Qt.
- `libQt6Core`, `Gui`, `Qml`, `Quick`, `QuickControls2`, `Widgets`, `DBus`
  and `WaylandClient` must all be there and all of the same version. The
  binary needs the first seven, and the `wayland` platform plugin needs
  `WaylandClient`.
- `qt6/plugins/platforms/libqwayland.so` (or `libqwayland-egl.so`
  before Qt 6.10) and `qt6/qml/QtQuick/Controls/qmldir` must be next to the
  libraries. That is Fedora's `/usr/lib64/qt6`, Debian's and Ubuntu's
  `/usr/lib/x86_64-linux-gnu/qt6` and Arch's `/usr/lib/qt6`.

Reasons it gives: `no Qt 6 on the system`, `Qt <found> is older than
<built>`, `<library or plugin> is missing`, and one the plan didn't list:
`libQt6<X>.so.6 is <a>, not <b>` for a half-upgraded Qt.

**Version cap: none, for now.** There are two places where a newer Qt
could still break the binary. Neither is a private symbol:

- **Native interfaces are matched by revision, not by version range.**
  Qt hands out a `QNativeInterface` only to a binary built against the
  same revision of it. `QWaylandApplication` is revision 1 in Qt 6.10 and 2
  in 6.11. The first AppImage, built on 6.10.3, logged `Native interface
  revision mismatch (requested 1 / available 2) for interface
  QWaylandApplication` on 6.11.2 and 6.12.1, found no Wayland, and showed
  no video in either mode. The video surface now gets the `wl_display` and
  the `wl_compositor` through the QPA native interface
  (`nativeResourceForIntegration("wl_display")` and `("compositor")`), as it
  already did the window's `wl_surface`. The new test
  `video_surface_uses_no_native_interface` keeps `QNativeInterface` out of
  `cpp/`. **Plan 04 must keep this change** (commit "Prototype: the video
  surface finds Wayland through QPA on any Qt").
- **The QPA header** `qpa/qplatformnativeinterface.h` has no compatibility
  promise. Kinoteka calls two virtual functions of
  `QPlatformNativeInterface` through it, so a change to that class's
  virtual table would break them without any loader error. It hasn't
  changed from 6.10 to 6.12 (both modes play on 6.11.2 and 6.12.1). A cap
  would turn a future break into bundled mode instead of a crash, but it
  would also send every newer Qt to bundled mode until a release raises
  the cap. Plan 03 decides. The builder's suggestion is no cap, plus a
  check of each new Qt minor release before Fedora ships it.

**The minimum Qt to build against: 6.10.** Qt 6.10.3 (the newest 6.10 from
the Qt installer) builds Kinoteka with no source change beyond the one
above, and the AppImage built on it runs on Fedora's 6.11.2 and on the
bundled 6.12.1. Every host Qt from 6.10.0 on passes the check. Ubuntu 24.04
(6.4.2) and Debian 13 (6.8) get bundled mode. Which other distributions get
host mode depends on their Qt version, which was not surveyed.

### The library rule

The 0.4.0 AppImage bundles 129 libraries in `usr/lib`. The table below
lists, for each one, which parts need it, following NEEDED
(`readelf -d`) through bundled libraries only. "binary" is what
`usr/bin/kinoteka` needs besides Qt and libmpv. "Qt only" means no part
needs it except Qt, so it moves to `usr/lib/qt/lib`.

| Library | binary | libmpv | Qt libs | Qt plugins | QML | Qt only |
|---|---|---|---|---|---|---|
| `libapparmor.so.1` |  | x |  |  |  |  |
| `libass.so.9` |  | x |  |  |  |  |
| `libasyncns.so.0` |  | x |  |  |  |  |
| `libavcodec.so.63` |  | x |  |  |  |  |
| `libavdevice.so.63` |  | x |  |  |  |  |
| `libavfilter.so.12` |  | x |  |  |  |  |
| `libavformat.so.63` |  | x |  |  |  |  |
| `libavutil.so.61` |  | x |  |  |  |  |
| `libbrotlicommon.so.1` |  |  | x | x | x | yes |
| `libbrotlidec.so.1` |  |  | x | x | x | yes |
| `libbsd.so.0` |  |  |  |  |  |  |
| `libbz2.so.1.0` |  | x |  |  |  |  |
| `libcap.so.2` |  | x | x | x | x |  |
| `libdav1d.so.7` |  | x |  |  |  |  |
| `libdbus-1.so.3` |  | x | x | x | x |  |
| `libffi.so.8` | x | x | x | x |  |  |
| `libFLAC.so.12` |  | x |  |  |  |  |
| `libgcrypt.so.20` |  | x | x | x | x |  |
| `libglib-2.0.so.0` |  |  | x | x | x | yes |
| `libgnutls.so.30` |  | x |  |  |  |  |
| `libgraphite2.so.3` |  |  |  |  |  |  |
| `libgssapi_krb5.so.2` |  |  | x | x | x | yes |
| `libgthread-2.0.so.0` |  |  | x | x | x | yes |
| `libhogweed.so.6` |  | x |  |  |  |  |
| `libicudata.so.73` |  |  | x | x | x | yes |
| `libicui18n.so.73` |  |  | x | x | x | yes |
| `libicuuc.so.73` |  |  | x | x | x | yes |
| `libidn2.so.0` |  | x |  |  |  |  |
| `libk5crypto.so.3` |  |  | x | x | x | yes |
| `libkeyutils.so.1` |  |  | x | x | x | yes |
| `libkrb5.so.3` |  |  | x | x | x | yes |
| `libkrb5support.so.0` |  |  | x | x | x | yes |
| `libluajit-5.1.so.2` |  | x |  |  |  |  |
| `liblz4.so.1` |  | x | x | x | x |  |
| `liblzma.so.5` |  | x | x | x | x |  |
| `libmd.so.0` |  |  |  |  |  |  |
| `libmp3lame.so.0` |  | x |  |  |  |  |
| `libmpg123.so.0` |  | x |  |  |  |  |
| `libmpv.so.2` |  | x |  |  |  |  |
| `libnettle.so.8` |  | x |  |  |  |  |
| `libogg.so.0` |  | x |  |  |  |  |
| `libopus.so.0` |  | x |  |  |  |  |
| `libp11-kit.so.0` |  | x |  |  |  |  |
| `libpcre2-8.so.0` |  |  | x | x | x | yes |
| `libplacebo.so.387` |  | x |  |  |  |  |
| `libpng16.so.16` |  |  |  |  |  |  |
| `libpulse.so.0` |  | x |  |  |  |  |
| `libpulsecommon-16.1.so` |  | x |  |  |  |  |
| `libQt6Core.so.6` |  |  | x | x | x | yes |
| `libQt6DBus.so.6` |  |  | x | x | x | yes |
| `libQt6Gui.so.6` |  |  | x | x | x | yes |
| `libQt6LabsFolderListModel.so.6` |  |  | x |  | x | yes |
| `libQt6Network.so.6` |  |  | x | x | x | yes |
| `libQt6OpenGL.so.6` |  |  | x | x | x | yes |
| `libQt6Qml.so.6` |  |  | x |  | x | yes |
| `libQt6QmlDesignSupport.so.6` |  |  | x |  | x | yes |
| `libQt6QmlLocalStorage.so.6` |  |  | x |  | x | yes |
| `libQt6QmlMeta.so.6` |  |  | x |  | x | yes |
| `libQt6QmlModels.so.6` |  |  | x |  | x | yes |
| `libQt6QmlWorkerScript.so.6` |  |  | x |  | x | yes |
| `libQt6QmlXmlListModel.so.6` |  |  | x |  | x | yes |
| `libQt6Quick.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Basic.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2BasicStyleImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2FluentWinUI3.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2FluentWinUI3StyleImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Fusion.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2FusionStyleImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Imagine.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2ImagineStyleImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Impl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Material.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2MaterialStyleImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Native.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2Universal.so.6` |  |  | x |  | x | yes |
| `libQt6QuickControls2UniversalStyleImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickDialogs2.so.6` |  |  | x |  | x | yes |
| `libQt6QuickDialogs2QuickImpl.so.6` |  |  | x |  | x | yes |
| `libQt6QuickDialogs2Utils.so.6` |  |  | x |  | x | yes |
| `libQt6QuickEffects.so.6` |  |  | x |  | x | yes |
| `libQt6QuickLayouts.so.6` |  |  | x |  | x | yes |
| `libQt6QuickParticles.so.6` |  |  | x |  | x | yes |
| `libQt6QuickShapes.so.6` |  |  | x |  | x | yes |
| `libQt6QuickShapesDesignHelpers.so.6` |  |  | x |  | x | yes |
| `libQt6QuickTemplates2.so.6` |  |  | x |  | x | yes |
| `libQt6QuickVectorImage.so.6` |  |  | x |  | x | yes |
| `libQt6QuickVectorImageGenerator.so.6` |  |  | x |  | x | yes |
| `libQt6QuickVectorImageHelpers.so.6` |  |  | x |  | x | yes |
| `libQt6Sql.so.6` |  |  | x |  | x | yes |
| `libQt6Svg.so.6` |  |  | x | x | x | yes |
| `libQt6WaylandClient.so.6` |  |  | x | x |  | yes |
| `libQt6Widgets.so.6` |  |  | x |  |  | yes |
| `libQt6WlShellIntegration.so.6` |  |  | x | x |  | yes |
| `libQt6XcbQpa.so.6` |  |  | x | x |  | yes |
| `libsndfile.so.1` |  | x |  |  |  |  |
| `libswresample.so.7` |  | x |  |  |  |  |
| `libswscale.so.10` |  | x |  |  |  |  |
| `libsystemd.so.0` |  | x | x | x | x |  |
| `libtasn1.so.6` |  | x |  |  |  |  |
| `libunibreak.so.5` |  | x |  |  |  |  |
| `libunistring.so.5` |  | x |  |  |  |  |
| `libvorbis.so.0` |  | x |  |  |  |  |
| `libvorbisenc.so.2` |  | x |  |  |  |  |
| `libwayland-client.so.0` | x | x | x | x |  |  |
| `libwayland-cursor.so.0` |  | x | x | x |  |  |
| `libwayland-egl.so.1` | x | x |  | x |  |  |
| `libXau.so.6` |  |  |  |  |  |  |
| `libxcb-cursor.so.0` |  |  | x | x |  | yes |
| `libxcb-glx.so.0` |  |  |  | x |  | yes |
| `libxcb-icccm.so.4` |  |  | x | x |  | yes |
| `libxcb-image.so.0` |  |  | x | x |  | yes |
| `libxcb-keysyms.so.1` |  |  | x | x |  | yes |
| `libxcb-randr.so.0` |  |  | x | x |  | yes |
| `libxcb-render-util.so.0` |  |  | x | x |  | yes |
| `libxcb-render.so.0` |  |  | x | x |  | yes |
| `libxcb-shape.so.0` |  |  | x | x |  | yes |
| `libxcb-shm.so.0` |  |  | x | x |  | yes |
| `libxcb-sync.so.1` |  |  | x | x |  | yes |
| `libxcb-util.so.1` |  |  | x | x |  | yes |
| `libxcb-xfixes.so.0` |  |  | x | x |  | yes |
| `libxcb-xkb.so.1` |  |  | x | x |  | yes |
| `libXdmcp.so.6` |  |  |  |  |  |  |
| `libXext.so.6` |  |  |  |  |  |  |
| `libXfixes.so.3` |  |  |  |  |  |  |
| `libxkbcommon-x11.so.0` |  |  | x | x |  | yes |
| `libxkbcommon.so.0` |  | x | x | x | x |  |
| `libzstd.so.1` |  | x | x | x | x |  |

The rule `qt_apart` in `scripts/package-appimage.sh` applies, after
linuxdeploy has run:

- **These stay in `usr/lib`, in both modes:** the closure of what the
  binary needs besides Qt, libmpv included. That is 45 libraries: libmpv,
  FFmpeg, libplacebo and their codecs, plus libraries libmpv shares with Qt
  (`libdbus-1`, `libsystemd`, `libzstd`, `liblz4`, `liblzma`,
  `libxkbcommon`, `libwayland-client`, `-cursor`, `-egl`, `libffi`,
  `libgcrypt`, `libcap`).
- **These move to `usr/lib/qt/lib`:** everything else. That is 83
  libraries: Qt, plus glib, pcre2, ICU 73, krb5, brotli, the xcb
  libraries and `libxkbcommon-x11`. Eight libraries that nothing bundled
  needs move too (`libbsd`, `libmd`, `libgraphite2`, `libpng16`, `libXau`,
  `libXdmcp`, `libXext`, `libXfixes`). linuxdeploy deploys them for host
  libraries it doesn't bundle. Plugins, QML modules and translations go to
  `usr/lib/qt/{plugins,qml,translations}`.
- harfbuzz, freetype, fontconfig and libstdc++ were never bundled
  (linuxdeploy's exclude list), so they are the host's in both modes.
  Review Focus 2 doesn't reach them.

**In host mode the host's Qt gets the host's libraries.** The binary lists
the Qt libraries before libmpv in NEEDED. The loader works breadth-first,
so Qt's own dependencies (`libxkbcommon`, `libzstd`, `libdbus-1`, glib, ICU)
are found through the host's cache before libmpv's RUNPATH (`$ORIGIN`)
could load the bundled copy. libmpv then reuses them, and as they are newer
than Ubuntu 24.04's, they satisfy it. The exception is the binary's own
direct needs, `libwayland-client` and `libwayland-egl`. They come from the
bundle and the host's Qt uses them too. Fedora's libwayland-client is
1.26.0, the same as the pinned one. A host with a newer libwayland whose
Qt uses newer symbols would fail to start. **Plan 03 should note this
dependence on the NEEDED order and on libwayland.** One way out for plan 04
is to keep the bundled `libwayland-*` in a folder that is on the library
path in bundled mode only, as the libva fallback is.

### How the binary finds Qt

The RUNPATHs did not need to change. linuxdeploy sets `$ORIGIN/../lib` on
the binary and `$ORIGIN` on the libraries, and neither names the Qt folder
after the move. The plugins (`$ORIGIN/../../lib`) and QML modules keep
their depth below `usr/lib/qt`, so they still find `usr/lib/qt/lib`.

- **Host mode:** the hook adds nothing for Qt. `libQt6*.so.6` aren't in
  `usr/lib`, so the loader finds the host's.
- **Bundled mode:** the hook puts `usr/lib/qt/lib:usr/lib` first on
  `LD_LIBRARY_PATH`.
- **`qt.conf` is gone** (kept as `usr/lib/qt/qt.conf.unused`). Next to the
  binary, the host's Qt would read it too and load the bundled plugins. In
  bundled mode the hook sets `QT_PLUGIN_PATH` and `QML_IMPORT_PATH` to the
  moved folders instead. `QLibraryInfo`'s paths then point at the build
  machine, but Kinoteka reads only `QmlImportsPath`, and it checks
  `QML_IMPORT_PATH` first.
- **Making the AppImage:** linuxdeploy's AppImage plugin, extracted from
  the pinned linuxdeploy, runs on its own after the move. A second
  linuxdeploy run would deploy the binary's Qt libraries into `usr/lib`
  again. The plugin reads the same `LDAI_*` variables and writes the
  `.zsync`.
- **The build:** `QMAKE_BUILD` (Qt 6.10.3) builds Kinoteka and `QMAKE`
  (6.12.1) is deployed. Each Qt's tools (qmake, moc) use Qt's private API,
  so each must find its own Qt's libraries first: the build's Qt is
  installed without changing the environment, and the build runs with its
  library folder first on `LD_LIBRARY_PATH`.

### The settings per mode

| Setting | Host mode | Bundled mode |
|---|---|---|
| `QT_QPA_PLATFORM=wayland` | set | set |
| Qt Quick style | Kinoteka's own choice (D-1.3): `org.kde.desktop`, or `org.kde.union` with Union | `Fusion`, unless the user set another (AC-PKG-004.3) |
| `QT_PLUGIN_PATH`, `QML_IMPORT_PATH` | the session's, untouched | the moved folders |
| `QT_QPA_PLATFORM_PLUGIN_PATH`, `QML2_IMPORT_PATH`, `QT_STYLE_OVERRIDE` | the session's, untouched | unset |
| `QT_QPA_PLATFORMTHEME` | the session's, untouched (KDE's theme on Plasma) | `xdgdesktopportal` (AC-PKG-004.9) |
| `LD_LIBRARY_PATH` | the libva fallback only, if the host lacks libva | `usr/lib/qt/lib:usr/lib`, and the libva fallback if needed |

linuxdeploy-plugin-qt's own hook sets `QT_QPA_PLATFORMTHEME=gtk2` on GNOME
and XFCE before Kinoteka's hook runs. It is emptied, so host mode sees the
user's own value.

### QML without private symbols

The first option worked: qmlcachegen with `--only-bytecode`, through a
`[patch.crates-io]` copy of qt-build-utils 0.10.0 in
`third_party/qt-build-utils`. The patch adds about 25 lines to
`src/tool/qmlcachegen.rs` (the commit before it is the unchanged copy) and
3 to `Cargo.toml`. On Qt 6.12, `--only-bytecode` is not enough: qmlcachegen
still writes a lookup validation function that calls the private
`QQmlPrivate::AOTLookupValidation::validateLookupSignature` (the PR checks'
build against 6.12.1 failed `binary_needs_no_private_qt_symbols` on it).
`--no-aot-validation` turns it off. Qt 6.11's qmlcachegen doesn't know that
option, so the patch passes it only when `qmlcachegen --help` lists it. The other two options were not tried. `objdump -T`
shows no `PRIVATE_API` symbol (`master`: 2, `AOTCompiledContext::mark`).
The bytecode applies to Windows too, which plays QML the same way.

Time from start to the QML loaded (the `target-contrast` log line), 5 runs
each, builder's Fedora, release build against Fedora's Qt 6.11.2:

| Build | Runs (s) |
|---|---|
| `master` (AOT C++) | 0.203, 0.205, 0.198, 0.204, 0.204 |
| `--only-bytecode` | 0.197, 0.200, 0.212, 0.204, 0.197 |

**Bytecode from another Qt is thrown away.** QML bytecode carries Qt's V4
data structure version, which changes between minor releases. Built on
6.10.3, every file logs `V4 data structure version mismatch. Found 48
expected 4a` on 6.11.2 (with `QT_LOGGING_RULES=qt.qml.diskcache.debug=true`),
and the engine compiles the QML from source. The sources are in the
resources next to the bytecode. Start time is the same: the AppImage's
host mode reached the QML in 0.155–0.162 s, and bundled mode in
0.189–0.195 s (the first run, from a cold page cache, took 0.526 s). So in
the AppImage the bytecode only helps a host Qt of the build's own minor
version. Plan 04 could ship the QML as plain resources instead (option 3)
with no loss.


## Builder's check

This is a check by the builder, not a checkpoint. It ran on 2026-12-12 on
Fedora KDE (Wayland), with Fedora's Qt 6.11.2 on an SDR desktop. The
AppImage came from workflow run 48994962939, built on Qt 6.10.3 with Qt
6.12.1 bundled. The file was an SDR file (Big Buck Bunny, 2160p60), with
throwaway configuration and data folders. Screenshots were not taken: the
screenshot tool caught the window that had focus, which wasn't Kinoteka.
Playback was checked from the log (`TimePos` events) instead.

- **A1:** unset, the first line is `kinoteka: AppImage on the system's Qt
  6.11.2`, and the style is `org.kde.union` (this desktop uses Union).
- **A3:** `KINOTEKA_APPIMAGE_QT=bundled` logs `kinoteka: AppImage on the
  bundled Qt (KINOTEKA_APPIMAGE_QT=bundled)` with style `Fusion`.
- **A4 (SDR only):** both modes play: about 365 position updates in 6 s,
  `video surface: own`, and the colour tag set (`tagged tf=2 primaries=1
  … ok`). The 0.4.0 AppImage plays the same file the same way.
- **A6:** `LD_DEBUG=libs` (`calling init:` lines):
  - Host mode: `libQt6Core`, glib, ICU 78, `libxkbcommon`, `libstdc++` from
    `/lib64`, and the `wayland` plugin from `/usr/lib64/qt6/plugins`.
    `libmpv` and `libwayland-client` come from the AppImage's `usr/lib`.
  - Bundled mode: `libQt6Core`, glib, ICU 73 and the `wayland` plugin from
    `usr/lib/qt`; `libmpv`, `libwayland-client` and `libxkbcommon` from
    `usr/lib`; `libstdc++` from `/lib64`.
- Forcing `system` while the check fails logs `on the system's Qt
  (KINOTEKA_APPIMAGE_QT=system, though: <reason>)`. Checked with the hook
  in a test folder whose `qt-version` was 6.12.1.
- The check on a fake library folder named each missing part: the
  `wayland` plugin, `QtQuick/Controls`, `libQt6WaylandClient`, mixed
  versions, and no Qt at all.

Not checked by the builder: A2 (the look, beyond the style's name), A4
HDR, A5, A7, A8, A9, and Review Focus 5 (GNOME).

