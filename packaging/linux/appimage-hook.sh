# AppRun hook of the AppImage (REQ-PKG-004, D-4.2), sourced by AppRun before
# Kinoteka starts. AppRun is bash with `set -e`.
#
# Prototype (plan 0.5.0-02): the AppImage runs Kinoteka on the host's Qt
# when it is new enough and complete (host mode), and on its bundled Qt
# otherwise (bundled mode). KINOTEKA_APPIMAGE_QT=system|bundled forces a
# mode. The bundled Qt lives in usr/lib/qt, off the binary's library path.

kinoteka_appdir="${APPDIR:-$this_dir}"
kinoteka_qt="$kinoteka_appdir/usr/lib/qt"
# shellcheck source=appimage-qt-check.sh
. "$kinoteka_appdir/usr/share/kinoteka/appimage-qt-check.sh"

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
    # variables are kept.
else
    echo "kinoteka: AppImage on the bundled Qt ($kinoteka_found)" >&2
    # The bundled Qt, and what it needs that stayed in usr/lib, first.
    export LD_LIBRARY_PATH="$kinoteka_qt/lib:$kinoteka_appdir/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

    # Fusion, unless the user picked another style (AC-PKG-004.3).
    # KDE's styles (org.kde.desktop, and org.kde.union for the Union widget
    # style, D-1.3) are built against the host's Qt, so the bundled Qt can't
    # load them: Fusion replaces them too.
    case "${QT_QUICK_CONTROLS_STYLE:-}" in
        "" | org.kde.desktop | org.kde.union) export QT_QUICK_CONTROLS_STYLE=Fusion ;;
    esac

    # Plugins and QML modules come from the AppImage only. Nothing built
    # against the host's Qt may be loaded into the bundled one, whatever the
    # session's environment says (AC-PKG-004.3). KDE sessions set some of
    # these variables for system Qt apps.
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
unset kinoteka_host_libs kinoteka_lib kinoteka_appdir kinoteka_qt kinoteka_mode kinoteka_found
