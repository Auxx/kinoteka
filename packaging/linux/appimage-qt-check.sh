# Can the host's Qt run Kinoteka (AC-PKG-004.3, D-4.7)? Sourced by the
# AppImage's launch hook before Kinoteka starts, to choose between system Qt
# mode and bundled Qt mode. Looks at files only and never starts Qt, so a
# broken host Qt can't stop the AppImage from running on its bundled Qt.
#
# kinoteka_host_qt [<built version>]
#   On success prints the host Qt's version (6.11.2) and returns 0. Otherwise
#   prints the reason and returns 1: "no Qt 6 on the system", "Qt <found> is
#   older than <6.N>", "<library, plugin or QML module> is missing",
#   "libQt6<M>.so.6 is <v>, not <v>", "libwayland-client 1.<m> is older
#   than 1.23".
#   The built version defaults to $APPDIR/usr/share/kinoteka/qt-version,
#   written at packaging time from `qmake -query QT_VERSION`.
#
# The libraries are found through `ldconfig -p`, as the hook finds libva;
# kinoteka_qt_ldconfig can be redefined to point the check at another tree.

# The Qt libraries Kinoteka's binary needs (readelf -d NEEDED), and
# WaylandClient, which the wayland platform plugin needs.
kinoteka_qt_modules="Core Gui Qml Quick QuickControls2 Widgets DBus WaylandClient"

# `ldconfig -p`, x86-64 entries only, as "<soname> <path>" lines.
kinoteka_qt_ldconfig() {
    { command -v ldconfig >/dev/null && ldconfig -p || /sbin/ldconfig -p; } 2>/dev/null |
        awk '/x86-64/ { print $1, $NF }'
}

kinoteka_host_qt() {
    local built="${1:-}" libs core real version libdir module path found plugins qml wayland minor
    if [ -z "$built" ]; then
        built=$(cat "${APPDIR:-${this_dir:-.}}/usr/share/kinoteka/qt-version" 2>/dev/null) || built=""
    fi
    libs=$(kinoteka_qt_ldconfig)

    core=$(printf '%s\n' "$libs" | awk '$1 == "libQt6Core.so.6" { print $2; exit }')
    if [ -z "$core" ] || [ ! -e "$core" ]; then
        echo "no Qt 6 on the system"
        return 1
    fi
    # libQt6Core.so.6 -> libQt6Core.so.6.11.2: the version is the file's.
    real=$(readlink -f "$core")
    version=${real##*/libQt6Core.so.}
    if ! [[ $version =~ ^6\.[0-9]+\.[0-9]+$ ]]; then
        echo "no Qt 6 on the system"
        return 1
    fi
    # Qt keeps its public ABI from 6.N to every later 6.M, and patch releases
    # are compatible both ways: the host's Qt must be at least the minor
    # version Kinoteka was built against.
    built=${built%.*}
    if [ -n "$built" ] && [ "$(printf '%s\n%s\n' "$built" "${version%.*}" | sort -V | head -n1)" != "$built" ]; then
        echo "Qt $version is older than $built"
        return 1
    fi
    libdir=$(dirname "$real")

    # Every module from the same Qt: a half-upgraded system can't mix them.
    for module in $kinoteka_qt_modules; do
        path=$(printf '%s\n' "$libs" | awk -v so="libQt6$module.so.6" '$1 == so { print $2; exit }')
        found=$( [ -n "$path" ] && readlink -f "$path" 2>/dev/null || true)
        if [ -z "$found" ] || [ ! -e "$found" ]; then
            echo "libQt6$module.so.6 is missing"
            return 1
        fi
        if [ "${found##*/libQt6$module.so.}" != "$version" ]; then
            echo "libQt6$module.so.6 is ${found##*/libQt6$module.so.}, not $version"
            return 1
        fi
    done

    # The plugins and QML modules next to the libraries: Fedora's
    # /usr/lib64/qt6, Debian's /usr/lib/x86_64-linux-gnu/qt6, Arch's
    # /usr/lib/qt6. Kinoteka's style is org.kde.desktop (D-1.3), so a host
    # without it, such as GNOME's, runs on the bundled Qt with Fusion.
    plugins="$libdir/qt6/plugins"
    qml="$libdir/qt6/qml"
    if [ ! -e "$plugins/platforms/libqwayland.so" ]; then
        echo "$plugins/platforms/libqwayland.so is missing"
        return 1
    fi
    # Every QML module Kinoteka imports besides QtQuick: Debian and Ubuntu
    # ship each as its own package (tests/appimage_qt_check.rs keeps this
    # list in step with the QML).
    if [ ! -e "$qml/QtQuick/Controls/qmldir" ]; then
        echo "$qml/QtQuick/Controls is missing"
        return 1
    fi
    if [ ! -e "$qml/QtQuick/Dialogs/qmldir" ]; then
        echo "$qml/QtQuick/Dialogs is missing"
        return 1
    fi
    if [ ! -e "$qml/QtQuick/Layouts/qmldir" ]; then
        echo "$qml/QtQuick/Layouts is missing"
        return 1
    fi
    if [ ! -e "$qml/org/kde/desktop/qmldir" ]; then
        echo "$qml/org/kde/desktop is missing"
        return 1
    fi

    # The host's Qt loads the host's libwayland-client, which the AppImage's
    # libmpv then shares: it needs 1.23 (libwayland-client.so.0.23.x).
    path=$(printf '%s\n' "$libs" | awk '$1 == "libwayland-client.so.0" { print $2; exit }')
    found=$( [ -n "$path" ] && readlink -f "$path" 2>/dev/null || true)
    if [ -z "$found" ] || [ ! -e "$found" ]; then
        echo "libwayland-client.so.0 is missing"
        return 1
    fi
    # The binary needs libwayland-egl itself; the AppImage's copy is for
    # bundled Qt mode only (D-4.7). Some distributions package it apart.
    path=$(printf '%s\n' "$libs" | awk '$1 == "libwayland-egl.so.1" { print $2; exit }')
    if [ -z "$path" ] || [ ! -e "$path" ]; then
        echo "libwayland-egl.so.1 is missing"
        return 1
    fi
    wayland=${found##*/libwayland-client.so.0.}
    minor=${wayland%%.*}
    if ! [[ $minor =~ ^[0-9]+$ ]] || [ "$minor" -lt 23 ]; then
        echo "libwayland-client 1.$minor is older than 1.23"
        return 1
    fi
    echo "$version"
}
