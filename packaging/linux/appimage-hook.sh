# AppRun hook of the AppImage (REQ-PKG-004, D-4.2), sourced by AppRun before
# Kinoteka starts. The AppImage's Qt is its own: nothing built against the
# host's Qt may be loaded into it, whatever the session's environment says
# (AC-PKG-004.3). KDE sessions set some of these variables for system Qt
# apps.

# Wayland only, no X11 fallback (AC-PKG-004.4).
export QT_QPA_PLATFORM=wayland

# Fusion, unless the user picked another style (AC-PKG-004.3).
# KDE's styles (org.kde.desktop, and org.kde.union for the Union widget
# style, D-1.3) are built against the host's Qt, so the bundled Qt can't load
# them: Fusion replaces them too.
case "${QT_QUICK_CONTROLS_STYLE:-}" in
    "" | org.kde.desktop | org.kde.union) export QT_QUICK_CONTROLS_STYLE=Fusion ;;
esac

# Plugins and QML modules come from the AppImage only (its qt.conf).
unset QT_PLUGIN_PATH QT_QPA_PLATFORM_PLUGIN_PATH QML_IMPORT_PATH QML2_IMPORT_PATH \
    QT_QPA_PLATFORMTHEME QT_STYLE_OVERRIDE

# The bundled Qt's portal theme, so that the file dialog is the desktop's own
# through the XDG desktop portal (AC-PKG-004.9). Qt picks it by itself only
# inside Flatpak and Snap; without a running portal, Qt's own dialog is shown.
export QT_QPA_PLATFORMTHEME=xdgdesktopportal

# libva is the host's, so that its VA drivers load (they export only the
# init function of the libva they were built for). A host without all of
# libva (a fresh Ubuntu desktop has none) gets the bundled copies instead,
# and decodes in software.
kinoteka_host_libs=$( { command -v ldconfig >/dev/null && ldconfig -p || /sbin/ldconfig -p; } 2>/dev/null | awk '/x86-64/ { print $1 }' || true)
for kinoteka_lib in libva.so.2 libva-drm.so.2 libva-wayland.so.2 libva-x11.so.2; do
    if ! printf '%s\n' "$kinoteka_host_libs" | grep -qxF "$kinoteka_lib"; then
        export LD_LIBRARY_PATH="${APPDIR:-$this_dir}/usr/lib/libva-fallback${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        break
    fi
done
unset kinoteka_host_libs kinoteka_lib
