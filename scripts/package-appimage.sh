#!/usr/bin/env bash
# Builds the AppImage (REQ-PKG-004): a release build of Kinoteka against the
# pinned libraries, an AppDir with the desktop file and icon, and, through
# linuxdeploy and its Qt plugin, Kinoteka-<version>-x86_64.AppImage with its
# .zsync file next to it.
#
# The AppImage runs Kinoteka on the host's Qt when it is recent and complete
# (system Qt mode), and on the Qt it carries otherwise (bundled Qt mode); its
# launch hook chooses at each start (AC-PKG-004.3). The layout keeps the two
# apart (D-4.7):
#   usr/bin/kinoteka         built against the oldest Qt the AppImage accepts
#   usr/lib/                 libmpv, FFmpeg, libplacebo and the other
#                            libraries the binary needs besides Qt, in both
#                            modes
#   usr/lib/qt/lib/          the bundled Qt, the libraries only it needs, and
#                            libwayland-client, -cursor and -egl
#   usr/lib/qt/plugins, qml  the bundled Qt's plugins and QML modules
#   usr/share/kinoteka/      the check of the host's Qt, and qt-version, the
#                            Qt the binary was built against
# Nothing in usr/lib/qt is on the binary's library path: the hook puts it
# there in bundled Qt mode only. There is no qt.conf, which the host's Qt
# would read too.
#
#   scripts/package-appimage.sh <version> <out>
#   scripts/package-appimage.sh --list-packages   print the Ubuntu packages
#
# <version>  the version the AppImage's name carries, X.Y.Z (the release
#            build passes the tag's, which it has checked against Cargo.toml)
# <out>      folder for the AppImage and its .zsync (created if missing)
#
# Needs KINOTEKA_DEPS pointing at the prefix of scripts/build-linux-deps.sh,
# QMAKE_BUILD for the Qt Kinoteka is built against, the oldest one the
# AppImage accepts (Qt 6.10.3 in the release build), and QMAKE (or qmake6 on
# PATH) for the Qt to bundle (Qt 6.12.1), both from the Qt installer
# (D-4.1). The tools of
# third_party/linux-tools.toml are downloaded into
# ${KINOTEKA_TOOLS_CACHE:-~/.cache/kinoteka-tools} and checked by SHA-256.
# The host's GPU drivers (EGL, GL, CUDA, VA-API) are never bundled.
#
# Build it on Ubuntu 24.04, as the release build does. Libraries of newer
# distributions (Fedora) carry RELR relocations, which linuxdeploy's
# patchelf corrupts when it sets their rpath: such an AppImage crashes at
# start.

set -euo pipefail
shopt -s inherit_errexit

# Ubuntu 24.04 packages the packaging needs beyond the build's: the
# libraries of Qt's xcb platform plugin, which linuxdeploy-plugin-qt always
# deploys, and zsyncmake.
APT_PACKAGES=(
    libxcb-cursor0 libxcb-icccm4 libxcb-image0 libxcb-keysyms1 libxcb-randr0
    libxcb-render-util0 libxcb-shape0 libxcb-xinerama0 libxcb-xkb1 libxkbcommon-x11-0
    zsync
)

if [ "${1:-}" = "--list-packages" ]; then
    echo "${APT_PACKAGES[*]}"
    exit 0
fi
if [ $# -ne 2 ]; then
    echo "usage: $0 <version> <out> | --list-packages" >&2
    exit 2
fi
version=$1
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "error: the version must be X.Y.Z, got '$version'" >&2
    exit 2
fi
if [ -z "${KINOTEKA_DEPS:-}" ] || [ ! -d "$KINOTEKA_DEPS/lib" ]; then
    echo "error: KINOTEKA_DEPS must point at the prefix of scripts/build-linux-deps.sh" >&2
    exit 1
fi
if [ -z "${QMAKE_BUILD:-}" ] || [ ! -x "$QMAKE_BUILD" ]; then
    echo "error: QMAKE_BUILD must name the qmake of the Qt Kinoteka is built against" >&2
    exit 1
fi

root=$(cd "$(dirname "$0")/.." && pwd)
pins="$root/third_party/linux-tools.toml"
mkdir -p "$2"
out=$(cd "$2" && pwd)
deps=$(cd "$KINOTEKA_DEPS" && pwd)
export QMAKE="${QMAKE:-qmake6}"

# qt_query <qmake> <property>: qmake -query, with qmake on its own Qt's
# libraries. Qt's tools use Qt's private API, so another Qt's libraries
# break them, and LD_LIBRARY_PATH (which the release build's Qt install sets
# to the bundled Qt) would come before their own RUNPATH.
qt_query() {
    env -u LD_LIBRARY_PATH "$1" -query "$2"
}

qt_libs=$(qt_query "$QMAKE" QT_INSTALL_LIBS)
# The build's Qt tools (qmake, moc, rcc, qmlcachegen) need their own Qt's
# libraries first, for the same reason.
build_env=(env "QMAKE=$QMAKE_BUILD"
    "LD_LIBRARY_PATH=$(qt_query "$QMAKE_BUILD" QT_INSTALL_LIBS)${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}")
cache="${KINOTEKA_TOOLS_CACHE:-$HOME/.cache/kinoteka-tools}"
mkdir -p "$cache"

# pin <section> <key>: a value from linux-tools.toml (flat `key = "value"`).
pin() {
    local value
    value=$(awk -v section="[$1]" -v key="$2" '
        /^\[/ { inside = ($0 == section); next }
        inside && $1 == key && $2 == "=" { gsub(/"/, "", $3); print $3; exit }
    ' "$pins")
    if [ -z "$value" ]; then
        echo "error: no $2 for [$1] in $pins" >&2
        exit 1
    fi
    echo "$value"
}

# tool <section>: downloads the tool into the cache (once per version),
# checks its SHA-256 and prints its path.
tool() {
    local url sha dir file
    url=$(pin "$1" url)
    sha=$(pin "$1" sha256)
    dir="$cache/$1-$(pin "$1" version)"
    file="$dir/$(basename "$url")"
    mkdir -p "$dir"
    if [ ! -f "$file" ] || ! echo "$sha  $file" | sha256sum -c --quiet - >/dev/null 2>&1; then
        echo "==> downloading $1 from $url" >&2
        curl -fL --retry 3 -o "$file.part" "$url"
        mv "$file.part" "$file"
    fi
    if ! echo "$sha  $file" | sha256sum -c --quiet - >&2; then
        echo "error: SHA-256 of $file does not match third_party/linux-tools.toml" >&2
        rm -f "$file"
        exit 1
    fi
    chmod +x "$file"
    echo "$file"
}

linuxdeploy=$(tool linuxdeploy)
plugin_qt=$(tool linuxdeploy-plugin-qt)
# linuxdeploy finds its plugins on PATH, by name.
ln -sf "$plugin_qt" "$(dirname "$linuxdeploy")/linuxdeploy-plugin-qt-x86_64.AppImage"
export PATH="$(dirname "$linuxdeploy"):$PATH"
# Without FUSE (CI runners, containers) the tools extract themselves instead.
export APPIMAGE_EXTRACT_AND_RUN=1
# linuxdeploy's own strip is older than current binutils and fails on newer
# sections (.relr.dyn); the libraries come stripped from their packages.
export NO_STRIP=1

cd "$root"
"${build_env[@]}" cargo build --release

target="${CARGO_TARGET_DIR:-$root/target}"
appdir="$target/appimage/AppDir"
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/apprun-hooks"
install -m 755 "$target/release/kinoteka" "$appdir/usr/bin/kinoteka"
install -Dm 644 packaging/linux/org.hexmode.Kinoteka.metainfo.xml \
    "$appdir/usr/share/metainfo/org.hexmode.Kinoteka.metainfo.xml"
# Sourced by AppRun after linuxdeploy-plugin-qt's hook (hooks run in name
# order), so its settings win.
install -m 644 packaging/linux/appimage-hook.sh "$appdir/apprun-hooks/zz-kinoteka.sh"
# The hook's check of the host's Qt, and the Qt version Kinoteka was built
# against, whose minor version the host's Qt must have at least.
install -Dm 644 packaging/linux/appimage-qt-check.sh "$appdir/usr/share/kinoteka/appimage-qt-check.sh"
qt_query "$QMAKE_BUILD" QT_VERSION > "$appdir/usr/share/kinoteka/qt-version"

# The Qt plugin: the QML modules Kinoteka's QML imports, and the Wayland
# platform plugins next to the default xcb one (AC-PKG-004.4: Wayland only,
# forced by the hook).
export QML_SOURCES_PATHS="$root/qml"
# Qt 6.10 merged libqwayland-egl.so and libqwayland-generic.so into
# libqwayland.so. The plugin's "waylandcompositor" module is what deploys the
# client-side Wayland plugins (shell, decoration and graphics integration).
qt_plugins=$(qt_query "$QMAKE" QT_INSTALL_PLUGINS)
if [ -f "$qt_plugins/platforms/libqwayland.so" ]; then
    export EXTRA_PLATFORM_PLUGINS="libqwayland.so"
else
    export EXTRA_PLATFORM_PLUGINS="libqwayland-egl.so;libqwayland-generic.so"
fi
export EXTRA_QT_MODULES="waylandcompositor"
# libmpv, FFmpeg and libplacebo from the prefix, Qt from QMAKE's install.
export LD_LIBRARY_PATH="$deps/lib:$qt_libs${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The AppImage plugin embeds the update information and writes the .zsync
# (AC-PKG-004.6, D-4.6).
appimage="Kinoteka-$version-x86_64.AppImage"
export LDAI_UPDATE_INFORMATION="gh-releases-zsync|Auxx|kinoteka|latest|Kinoteka-*-x86_64.AppImage.zsync"
export LDAI_OUTPUT="$appimage"
export LINUXDEPLOY_OUTPUT_VERSION="$version"

# The host's VA-API, VDPAU and PipeWire are used, not bundled copies: each
# loads plugins (VA and VDPAU drivers, SPA modules) from the host's own
# folders, built for the host's version of the library (AC-PKG-004.5): a
# VA driver exports only the init function of the libva it was built
# against (__vaDriverInit_1_24 on Fedora 45), which Ubuntu 24.04's libva
# 2.20 doesn't look for. libwayland-client is on linuxdeploy's exclude list,
# but mpv 0.42 needs 1.23 or newer and Ubuntu 24.04 has 1.22: the pinned one
# is deployed by name (--library overrides the list); it is backward
# compatible with the host's EGL.
va_libs=(libva.so.2 libva-drm.so.2 libva-wayland.so.2 libva-x11.so.2)
exclude=()
for lib in "${va_libs[@]}" libvdpau.so.1 libpipewire-0.3.so.0; do
    exclude+=(--exclude-library "$lib")
done

# A fresh Ubuntu 24.04 desktop has no libva at all, and FFmpeg and libmpv
# need it to load. The build host's copies go into a folder off the
# libraries' rpath; the AppRun hook adds it to LD_LIBRARY_PATH only when
# the host lacks one of them (no VA drivers then either: software decoding).
va_dir=$(pkg-config --variable=libdir libva)
mkdir -p "$appdir/usr/lib/libva-fallback"
for lib in "${va_libs[@]}"; do
    cp -L "$va_dir/$lib" "$appdir/usr/lib/libva-fallback/$lib"
done

work="$target/appimage"

# needed_closure <AppDir> <soname>...: the sonames in usr/lib that the given
# ones need, followed through NEEDED, the given ones included.
needed_closure() {
    local lib="$1/usr/lib" name dep
    shift
    local -A seen=()
    local todo=("$@")
    while [ ${#todo[@]} -gt 0 ]; do
        name=${todo[0]}
        todo=("${todo[@]:1}")
        if [ -n "${seen[$name]:-}" ] || [ ! -f "$lib/$name" ]; then
            continue
        fi
        seen[$name]=1
        echo "$name"
        while read -r dep; do
            todo+=("$dep")
        done < <(readelf -d "$lib/$name" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p')
    done
}

# qt_apart <AppDir>: moves the bundled Qt and every library only it needs
# from usr/lib to usr/lib/qt/lib, and its plugins, QML modules and
# translations to usr/lib/qt (D-4.7). What the binary needs besides Qt, and
# libmpv with FFmpeg and libplacebo, stay in usr/lib, in both modes, except
# the Wayland client libraries: in system Qt mode they must be the host's,
# which its Qt loads. qt.conf goes: next to the binary, the host's Qt would
# read it too; in bundled Qt mode the hook sets QT_PLUGIN_PATH and
# QML_IMPORT_PATH instead. linuxdeploy-plugin-qt's own hook (the GTK theme
# on GNOME) is emptied: it is for the bundled Qt, and Kinoteka's hook sets
# the theme itself.
qt_apart() {
    local appdir="$1" qt="$1/usr/lib/qt" bin_needs keep f name
    mkdir -p "$qt/lib"
    for f in plugins qml translations; do
        if [ -d "$appdir/usr/$f" ]; then
            mv "$appdir/usr/$f" "$qt/$f"
        fi
    done
    rm -f "$appdir/usr/bin/qt.conf"
    bin_needs=$(readelf -d "$appdir/usr/bin/kinoteka" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' | grep -v '^libQt6')
    # shellcheck disable=SC2086 # one soname per word
    keep=$(needed_closure "$appdir" $bin_needs |
        grep -vxE 'libwayland-(client\.so\.0|cursor\.so\.0|egl\.so\.1)' || true)
    for f in "$appdir"/usr/lib/*.so*; do
        name=${f##*/}
        if ! printf '%s\n' "$keep" | grep -qxF "$name"; then
            mv "$f" "$qt/lib/$name"
        fi
    done
    # The moved libraries find each other through $ORIGIN, and what stayed
    # in usr/lib through the hook's LD_LIBRARY_PATH in bundled Qt mode.
    echo "==> kept in usr/lib: $(printf '%s\n' "$keep" | sort | tr '\n' ' ')" >&2
    echo "==> moved to usr/lib/qt/lib: $(find "$qt/lib" -maxdepth 1 -name '*.so*' | wc -l) libraries" >&2
    printf '# Emptied by scripts/package-appimage.sh (D-4.7).\n' \
        > "$appdir/apprun-hooks/linuxdeploy-plugin-qt-hook.sh"

    # The layout's rules, checked: a mistake here would load the bundled Qt
    # in system Qt mode.
    local wrong
    wrong=$(find "$appdir/usr/lib" -maxdepth 1 \( -name 'libQt6*' -o -name 'libwayland-*' \) -printf '%f ')
    if [ -n "$wrong" ]; then
        echo "error: usr/lib holds $wrong; they belong in usr/lib/qt/lib" >&2
        exit 1
    fi
    if [ -e "$appdir/usr/bin/qt.conf" ]; then
        echo "error: usr/bin/qt.conf exists; the host's Qt would read it" >&2
        exit 1
    fi
}

rm -f "$work/$appimage" "$work/$appimage.zsync"
(
    cd "$work"
    "$linuxdeploy" --appdir "$appdir" \
        --desktop-file "$root/packaging/linux/org.hexmode.Kinoteka.desktop" \
        --icon-file "$root/packaging/icons/kinoteka-256.png" \
        --icon-filename org.hexmode.Kinoteka \
        "${exclude[@]}" \
        --library "$deps/lib/libwayland-client.so.0" \
        --plugin qt
)

# The bundled Qt apart, in usr/lib/qt, so that the binary and libmpv don't
# find it and the hook chooses it at start.
qt_apart "$appdir"

# The AppImage from the AppDir as it is now. A second linuxdeploy run would
# deploy the binary's Qt libraries into usr/lib again, so its AppImage
# plugin runs alone (it reads the same LDAI_* variables).
ld_extracted="$cache/linuxdeploy-$(pin linuxdeploy version)/extracted"
if [ ! -x "$ld_extracted/plugins/linuxdeploy-plugin-appimage/usr/bin/linuxdeploy-plugin-appimage" ]; then
    ld_dir=$(dirname "$linuxdeploy")
    rm -rf "$ld_extracted" "$ld_dir/squashfs-root"
    (cd "$ld_dir" && "$linuxdeploy" --appimage-extract >/dev/null && mv squashfs-root extracted)
fi
(
    cd "$work"
    "$ld_extracted/plugins/linuxdeploy-plugin-appimage/usr/bin/linuxdeploy-plugin-appimage" --appdir "$appdir"
)

if [ ! -f "$work/$appimage.zsync" ]; then
    echo "==> the AppImage plugin wrote no .zsync; running zsyncmake" >&2
    (cd "$work" && zsyncmake -u "$appimage" -o "$appimage.zsync" "$appimage")
fi
mv -f "$work/$appimage" "$work/$appimage.zsync" "$out/"
echo "Built $out/$appimage ($(du -h "$out/$appimage" | cut -f1)) and its .zsync"
