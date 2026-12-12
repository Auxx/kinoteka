# Architecture decisions

> Status: **Draft**

This document records product and technical decisions that shape the
architecture but are not yet written up as requirements. Each decision will
later move into a requirement (or into the architecture itself); until then,
this document is the source of truth for it.

Decisions are numbered **D-x.y** so that requirements and the architecture can
cite them. Decisions marked _(My call.)_ were proposed during discussion and not
explicitly confirmed; they can be revisited cheaply.

## D-1: UI toolkit

- **D-1.1** The UI uses plain **Qt Quick / Qt Quick Controls**, not Kirigami,
  so that it looks native on Windows and on KDE. Kirigami forces the KDE visual
  style. (Owner decision, 2026-11-29.)
- **D-1.2** Any Qt surface that can overlap the video is its **own native
  window**: menus use `popupType: Popup.Window` (without open/close
  animations), and the full-screen controls are a separate frameless window.
  Qt content drawn inside the main window's scene ends up underneath the
  native video window (the "airspace" problem). (Found in the Windows
  prototype, 2026-11-29; see `docs/prototype/windows-prototype-report.md`.)
  **On Wayland** the rule is the same, but "own native window" means a
  surface the compositor stacks above the video: menus and popups become
  `xdg_popup`s (`Popup.Window`), and the full-screen controls are a **child
  window** of the main window (a `wl_subsurface` above the video subsurface).
  A separate top-level window doesn't work there, because Wayland clients
  can't position top-level windows. (Linux prototype, 2026-11-29; see
  `docs/prototype/linux-prototype-report.md`.)

- **D-1.3** On Linux, when KDE's widget style is **Union** (`widgetStyle`
  in the `[KDE]` group of `kdeglobals`) and its Qt Quick style
  **`org.kde.union`** is installed, Kinoteka uses that style instead of
  `org.kde.desktop`: `org.kde.desktop` draws Union's text fields with no
  background and no focus line. Any other widget style keeps
  `org.kde.desktop`, and `QT_QUICK_CONTROLS_STYLE` still wins (the AppImage
  sets Fusion through it in bundled Qt mode, D-4.2; in system Qt mode it
  follows this rule). The Flatpak reads the user's own `kdeglobals`
  (read-only), so it follows their colours, fonts and widget style; its KDE
  runtime has `org.kde.union`. (Issue #84, 2026-12-12.) If the chosen style
  fails to load, Kinoteka starts again with `org.kde.desktop`. (Owner
  decision, 2026-12-03.)

## D-2: Video output

- **D-2.1** On Linux, the video is a **child window (`wl_subsurface`) that
  Kinoteka owns**, and libmpv draws into it through the **OpenGL render
  API** (`vo=libmpv`); libmpv can't embed its own window on Wayland.
  Kinoteka creates the video's `wl_surface` and a desynchronised
  `wl_subsurface` of the main window itself, with a `wp_viewport` for the
  scale; only the main window's `wl_surface`, the `wl_display` and the
  `wl_compositor` come from Qt, through its QPA native interface. Where the compositor lacks `wl_subcompositor` or
  `wp_viewporter`, Kinoteka uses a Qt child window's surface instead.
  Neither uses Qt's private `QWaylandWindow` or a `QNativeInterface`
  (D-4.7), so the video surface doesn't
  tie the binary to one Qt version. (Video surface prototypes, 2026-12-12.) On Windows,
  libmpv keeps its own window and swapchain (`wid`). (Linux prototype,
  2026-11-29.)
- **D-2.2** On Linux, Kinoteka **tags the video surface with each file's own
  colour space and HDR metadata** (color-management-v1) and has mpv output
  that colour space untouched (`target-peak=10000` for PQ), so KWin does the
  tone mapping. This copies what `target-colorspace-hint=yes` does in
  standalone mpv; colours matched the owner's mpv. The Qt UI surface stays
  SDR and untagged. (Linux prototype, 2026-11-29.)
- **D-2.3** On Linux, the video surface drives **its own EGL** (FP16 float
  config, non-blocking swaps paced by its own frame callbacks, on a render
  thread) instead of a `QOpenGLContext`. NVIDIA's Wayland EGL has no 10-bit
  window configs, Qt can't select FP16 ones, and vsync-blocking swaps
  deadlock against Qt's own EGL use. (Linux prototype, 2026-11-29.)
- **D-2.4** **Shutdown order** with the render API: free mpv's render
  context (and the video surface) **before** `mpv_terminate_destroy`, which
  waits for it. On Windows (`wid`) the order is the reverse: mpv stops before
  its window goes away. (Linux prototype, 2026-11-29.)

## D-3: Input

- **D-3.1** On Linux, **Qt handles all input over the video**: the video
  surface ignores input, so double-click, cursor hiding and shortcuts are
  QML, and mpv only receives commands. Windows does the same: Kinoteka's
  video host window is transparent to the mouse and mpv's window stays
  disabled, so both platforms share one input path. _(My call.)_ (Linux
  prototype, 2026-11-29; Windows in plan 21a, 2026-11-30.)

## D-4: Packages

These are the packaging choices the MVP leaves to the builder; the
requirements are in [packages](../requirements/packages.md).

- **D-4.1** The Linux CI build and the AppImage use **Qt 6.12.1 from the Qt
  installer** (`aqtinstall`) on **Ubuntu 24.04**, and **libmpv 0.42** with
  FFmpeg and libplacebo **built from pinned sources**
  (`third_party/linux-deps.toml`). Ubuntu's own Qt (6.4), libmpv (0.37) and
  wayland-protocols (1.34, no colour management) are too old. _(My call.)_
  The AppImage is **built against Qt 6.10.3**, the lowest Qt its system Qt
  mode accepts (AC-PKG-004.3), and bundles 6.12.1. The PR checks build
  against both: 6.12.1 for the tests, 6.10.3 so that a use of newer Qt API
  fails there, not at release. (AppImage prototype, 2026-12-12; the PR
  checks: _(My call.)_)
- **D-4.2** In **bundled Qt mode** the AppImage uses Qt's **Fusion** style,
  not `org.kde.desktop`: that style is part of KDE Frameworks, built against
  the system's Qt, and can't be loaded by the AppImage's own Qt. In system
  Qt mode, as in the Flatpak on the KDE runtime, Kinoteka chooses
  `org.kde.desktop` or `org.kde.union` itself (D-1.3).
  `QT_QUICK_CONTROLS_STYLE` still overrides all of them. _(My call.)_
- **D-4.3** The Flatpak builds Rust with the SDK's **`rust-stable`
  extension** and lets the build **download crates** (`--share=network` in
  `build-args`), which Flathub would refuse; Flathub publishing is out of
  scope. _(My call.)_
- **D-4.4** The MSIX keeps Windows' **file-system write virtualisation**. Windows
  redirects by folder: when the real `%APPDATA%\Kinoteka` or
  `%LOCALAPPDATA%\Kinoteka` doesn't exist, Kinoteka's files go to the
  package's private folder,
  `%LOCALAPPDATA%\Packages\<package family name>\LocalCache\Roaming\Kinoteka`
  or `…\LocalCache\Local\Kinoteka`; when the real folder exists (left by the
  NSIS installer or an earlier install), files are read and written there,
  even new ones. A private copy of a file is read before a real one. (Owner's
  check on an installed package, 2026-12-10.) Kinoteka reads and writes through
  Windows' merged view as everywhere else; only **Edit mpv.conf** needs the
  physical path, and it opens the file where Windows keeps it (the private
  copy if it exists, else the real file, else the private folder). The
  startup log names the private folders. Uninstalling the package removes
  them. _(Owner decision, 2026-12-10: the Store refused the restricted
  capability `unvirtualizedResources` that turned virtualisation off, and the
  owner chose this over moving the configuration folder out of AppData.)_
- **D-4.5** The Flatpak reads the **whole file system**
  (`--filesystem=host:ro`): the folder list needs a played file's
  neighbours, which a portal-picked single file doesn't give. _(My call.)_
- **D-4.6** The AppImage is updated by **zsync** through its embedded update
  information and the `.zsync` file on each GitHub release (owner decision,
  2026-11-30). The updating is done by the AppImage tools the user already
  has (AppImageUpdate, Gear Lever, AppImageLauncher); Kinoteka has **no
  update check or update UI** of its own in the MVP, and the other packages
  update the way their platform does (the Store for the MSIX, `flatpak
  update` for a remote, a new installer for NSIS). _(My call for leaving
  in-app updating out.)_
- **D-4.7** The AppImage's switch between system Qt mode and bundled Qt
  mode (AC-PKG-004.3) rests on these rules (AppImage prototype,
  2026-12-12):
  - **The binary takes no private Qt symbol and no `QNativeInterface`.**
    Kinoteka's QML is compiled to bytecode only, without the C++ that
    qmlcachegen's AOT compiler and its lookup validation write: both call
    `QQmlPrivate` symbols that carry `Qt_6_PRIVATE_API` versions.
    qt-build-utils 0.10 can't pass qmlcachegen's `--only-bytecode` and
    `--no-aot-validation`, so a patched copy is in
    `third_party/qt-build-utils`. Qt hands out a `QNativeInterface` only to
    a binary built against the same revision of it (`QWaylandApplication`
    is 1 in Qt 6.10 and 2 in 6.11), so the video surface takes everything
    from Qt through the QPA native interface (D-2.1). Bytecode from another
    Qt minor version is thrown away, and the QML is compiled from its
    source at start, with no difference you'd notice in start time.
  - **No version cap.** Every Qt 6.M from the build's 6.N on passes. The
    QPA native interface's header has no compatibility promise. A change to
    it would break the binary on that Qt without a loader error, so each
    new Qt minor version is checked when Fedora ships it. _(My call.)_
  - **The library rule.** The bundled Qt, the libraries only it needs, and
    the Wayland client libraries (`libwayland-client`, `-cursor`, `-egl`)
    are in `usr/lib/qt/lib`, and Qt's plugins and QML modules are in
    `usr/lib/qt`. None of it is on the binary's library path, and the hook
    puts it there in bundled Qt mode only. libmpv, FFmpeg, libplacebo and
    the other libraries they need are in `usr/lib`, in both modes. The
    binary lists Qt's libraries before libmpv, so in system Qt mode the
    libraries both need (glib, `libxkbcommon`, `libzstd`, `libdbus-1`) are
    found as the host's before libmpv's path could load the bundled ones.
    The AppImage has no `qt.conf`: the host's Qt would read it too. In
    bundled Qt mode the hook sets `QT_PLUGIN_PATH` and `QML_IMPORT_PATH`
    instead. (The Wayland libraries: _(My call.)_)

## Consequences for the architecture

- The UI layer is Qt Quick with the platform's Qt Quick Controls style
  (FluentWinUI3 on Windows, `org.kde.desktop` on KDE, `org.kde.union` with
  KDE's Union widget style, D-1.3), selected through
  `QQuickStyle` before QML loads.
- Overlays over the video (full-screen controls, menus, future OSD-like UI)
  are designed as separate windows from the start (D-1.2): top-level owned
  windows on Windows, child windows (subsurfaces) on Wayland.
- The video output is platform-specific (D-2.1): a `VideoSurface` with a
  Windows implementation (child HWND, `wid`) and a Wayland one (child
  `QWindow`, render API, own EGL, colour tagging).
- The Qt Quick Controls style is chosen per package on Linux (D-4.2):
  `org.kde.desktop` in development builds and the Flatpak, or
  `org.kde.union` with KDE's Union widget style (D-1.3), chosen in code;
  in the AppImage, the same in system Qt mode and Fusion in bundled Qt
  mode, set by its launch hook (D-4.7).
- On Linux the build links against a prefix of pinned libraries (D-4.1)
  instead of the system's libmpv; `build.rs` takes that prefix from the
  environment, and the Flatpak manifest builds the same pins (REQ-PKG-006).
- Kinoteka finds its folders the same way in every package; only the
  platform decides where they are (the Flatpak sandbox's own folders,
  REQ-CONF-001; the package's private AppData folders in the MSIX, D-4.4).
