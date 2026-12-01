# AppRun hook of the AppImage (REQ-PKG-004, D-4.2), sourced by AppRun before
# Kinoteka starts. The AppImage's Qt is its own: nothing built against the
# host's Qt may be loaded into it, whatever the session's environment says
# (AC-PKG-004.3). KDE sessions set some of these variables for system Qt
# apps.

# Wayland only, no X11 fallback (AC-PKG-004.4).
export QT_QPA_PLATFORM=wayland

# Fusion, unless the user picked another style (AC-PKG-004.3).
# org.kde.desktop is part of KDE Frameworks, built against the host's Qt, so
# the bundled Qt can't load it: Fusion replaces it too.
case "${QT_QUICK_CONTROLS_STYLE:-}" in
    "" | org.kde.desktop) export QT_QUICK_CONTROLS_STYLE=Fusion ;;
esac

# Plugins and QML modules come from the AppImage only (its qt.conf).
unset QT_PLUGIN_PATH QML_IMPORT_PATH QML2_IMPORT_PATH QT_QPA_PLATFORMTHEME QT_STYLE_OVERRIDE
