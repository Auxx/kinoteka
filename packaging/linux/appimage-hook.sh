# AppRun hook of the AppImage (REQ-PKG-004, D-4.2, D-4.7), sourced by AppRun
# before Kinoteka starts. AppRun is bash with `set -e`, and it starts
# Kinoteka from the shell that sourced this file.
#
# The hook chooses the mode at each start (AC-PKG-004.3):
# - System Qt mode, when the host's Qt is recent and complete
#   (appimage-qt-check.sh): Kinoteka runs on the host's Qt, plugins, QML
#   modules, styles and platform theme, and the session's Qt variables are
#   kept (AC-PKG-004.10).
# - Bundled Qt mode otherwise: Kinoteka runs on the Qt the AppImage carries
#   in usr/lib/qt, with Fusion, and nothing from the host's Qt is loaded
#   (AC-PKG-004.11).
# KINOTEKA_APPIMAGE_QT=system or =bundled forces a mode (AC-PKG-004.12).
# The bundled Qt and the Wayland client libraries are in usr/lib/qt/lib, off
# the binary's library path; libmpv and what it needs are in usr/lib.

kinoteka_appdir="${APPDIR:-$this_dir}"
kinoteka_qt="$kinoteka_appdir/usr/lib/qt"
# shellcheck source=appimage-qt-check.sh
. "$kinoteka_appdir/usr/share/kinoteka/appimage-qt-check.sh"

# The check returns 1 for every bundled Qt case; each call is in a list or
# an `if`, so that `set -e` doesn't end the hook.
case "${KINOTEKA_APPIMAGE_QT:-}" in
    system)
        kinoteka_mode=system
        kinoteka_found=$(kinoteka_host_qt) ||
            kinoteka_found="(KINOTEKA_APPIMAGE_QT=system, though: $kinoteka_found)"
        ;;
    bundled)
        kinoteka_mode=bundled
        kinoteka_found="KINOTEKA_APPIMAGE_QT=bundled"
        ;;
    *)
        if kinoteka_found=$(kinoteka_host_qt); then
            kinoteka_mode=system
        else
            kinoteka_mode=bundled
        fi
        ;;
esac

# Wayland only, no X11 fallback (AC-PKG-004.4).
export QT_QPA_PLATFORM=wayland

if [ "$kinoteka_mode" = system ]; then
    echo "kinoteka: AppImage on the system's Qt $kinoteka_found" >&2
    # The host's Qt finds its own plugins, QML modules, styles and platform
    # theme, as for any app installed on the system: the session's Qt
    # variables are kept, and Kinoteka chooses its style as a development
    # build does (D-1.3).
else
    echo "kinoteka: AppImage on the bundled Qt ($kinoteka_found)" >&2
    # The bundled Qt and the Wayland client libraries first, then what
    # libmpv needs.
    export LD_LIBRARY_PATH="$kinoteka_qt/lib:$kinoteka_appdir/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

    # Fusion, unless the user picked another style (AC-PKG-004.11).
    # KDE's styles (org.kde.desktop, and org.kde.union for the Union widget
    # style, D-1.3) are built against the host's Qt, so the bundled Qt can't
    # load them: Fusion replaces them too.
    case "${QT_QUICK_CONTROLS_STYLE:-}" in
        "" | org.kde.desktop | org.kde.union) export QT_QUICK_CONTROLS_STYLE=Fusion ;;
    esac

    # Plugins and QML modules come from the AppImage only. Nothing built
    # against the host's Qt may be loaded into the bundled one, whatever the
    # session's environment says. KDE sessions set some of these variables
    # for the system's Qt apps. The AppImage has no qt.conf, which the host's
    # Qt would read too in system Qt mode (D-4.7).
    unset QT_QPA_PLATFORM_PLUGIN_PATH QML2_IMPORT_PATH QT_QPA_PLATFORMTHEME QT_STYLE_OVERRIDE
    export QT_PLUGIN_PATH="$kinoteka_qt/plugins"
    export QML_IMPORT_PATH="$kinoteka_qt/qml"

    # The bundled Qt's portal theme, so that the file dialog is the
    # desktop's own through the XDG desktop portal (AC-PKG-004.9). Qt picks
    # it by itself only inside Flatpak and Snap; without a running portal,
    # Qt's own dialog is shown.
    export QT_QPA_PLATFORMTHEME=xdgdesktopportal
fi

# libva is the host's, so that its VA drivers load (they export only the
# init function of the libva they were built for). A host without all of
# libva (a fresh Ubuntu desktop has none) gets the bundled copies instead,
# and decodes in software.
kinoteka_host_libs=$( { command -v ldconfig >/dev/null && ldconfig -p || /sbin/ldconfig -p; } 2>/dev/null | awk '/x86-64/ { print $1 }' || true)
for kinoteka_lib in libva.so.2 libva-drm.so.2 libva-wayland.so.2 libva-x11.so.2; do
    if ! printf '%s\n' "$kinoteka_host_libs" | grep -qxF "$kinoteka_lib"; then
        export LD_LIBRARY_PATH="$kinoteka_appdir/usr/lib/libva-fallback${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        break
    fi
done

# Nothing of the hook's own is left in the shell that starts Kinoteka.
unset kinoteka_host_libs kinoteka_lib kinoteka_appdir kinoteka_qt kinoteka_mode kinoteka_found \
    kinoteka_qt_modules
unset -f kinoteka_host_qt kinoteka_qt_ldconfig
