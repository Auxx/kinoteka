#!/usr/bin/env bash
# Builds the pinned Linux libraries (third_party/linux-deps.toml) into a
# prefix: nv-codec-headers, libwayland, wayland-protocols, FFmpeg, libplacebo
# and libmpv (REQ-PKG-006, D-4.1). The Linux build uses the prefix when
# KINOTEKA_DEPS points at it (see README.md).
#
#   scripts/build-linux-deps.sh <prefix>        download, verify and build
#   scripts/build-linux-deps.sh --list-packages print the Ubuntu packages
#
# Each download is checked against its SHA-256; a mismatch or a failed
# download stops the script. The script installs nothing on the system: on
# Ubuntu 24.04 install the packages below first (CI does), on Fedora their
# -devel counterparts (libgnutls28-dev is gnutls-devel).

set -euo pipefail
# Command substitutions ($(fetch ...)) stop on errors too.
shopt -s inherit_errexit

# Ubuntu 24.04 packages the build needs. libexpat1-dev and libffi-dev build
# libwayland (mpv needs a newer one than Ubuntu's); libvulkan-dev:
# libplacebo compiles its Vulkan stubs even with Vulkan disabled.
APT_PACKAGES=(
    build-essential pkg-config meson ninja-build nasm python3 curl ca-certificates xz-utils
    libwayland-dev libwayland-bin libxkbcommon-dev libegl-dev libdrm-dev libva-dev
    libdav1d-dev libass-dev libluajit-5.1-dev zlib1g-dev libgnutls28-dev
    libvulkan-dev libexpat1-dev libffi-dev
    libpipewire-0.3-dev libpulse-dev libasound2-dev
)

if [ "${1:-}" = "--list-packages" ]; then
    echo "${APT_PACKAGES[*]}"
    exit 0
fi
if [ $# -ne 1 ]; then
    echo "usage: $0 <prefix> | --list-packages" >&2
    exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd)
pins="$root/third_party/linux-deps.toml"
mkdir -p "$1"
prefix=$(cd "$1" && pwd)
src="$prefix/src"
work="$src/build"
jobs=$(nproc)

# The prefix's libraries find each other through their own rpath (RUNPATH is
# not inherited from the program that loads libmpv).
export PKG_CONFIG_PATH="$prefix/lib/pkgconfig:$prefix/share/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export LDFLAGS="-Wl,-rpath,$prefix/lib${LDFLAGS:+ $LDFLAGS}"
export PATH="$prefix/bin:$PATH"

# pin <section> <key>: a value from linux-deps.toml (flat `key = "value"`).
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

# fetch <section>: downloads the source into $src, checks its SHA-256 and
# unpacks it into a fresh $work/<section>; prints that folder.
fetch() {
    local url sha file dir
    url=$(pin "$1" url)
    sha=$(pin "$1" sha256)
    file="$src/$1-$(pin "$1" version)-$(basename "$url")"
    if [ ! -f "$file" ] || ! echo "$sha  $file" | sha256sum -c --quiet - >/dev/null 2>&1; then
        echo "==> downloading $1 from $url" >&2
        curl -fL --retry 3 -o "$file.part" "$url"
        mv "$file.part" "$file"
    fi
    if ! echo "$sha  $file" | sha256sum -c --quiet - >&2; then
        echo "error: SHA-256 of $file does not match third_party/linux-deps.toml" >&2
        rm -f "$file"
        exit 1
    fi
    dir="$work/$1"
    rm -rf "$dir"
    mkdir -p "$dir"
    tar -xf "$file" -C "$dir" --strip-components=1
    echo "$dir"
}

meson_install() {
    local dir=$1
    shift
    meson setup "$dir/_build" "$dir" --prefix="$prefix" --libdir=lib --buildtype=release "$@"
    ninja -C "$dir/_build" -j "$jobs"
    ninja -C "$dir/_build" install
}

mkdir -p "$src"
rm -rf "$work"
rm -f "$prefix/linux-deps.toml"

echo "==> nv-codec-headers"
dir=$(fetch nv-codec-headers)
make -C "$dir" PREFIX="$prefix" install

echo "==> libwayland"
dir=$(fetch wayland)
meson_install "$dir" -Dtests=false -Ddocumentation=false -Ddtd_validation=false

echo "==> wayland-protocols"
dir=$(fetch wayland-protocols)
meson_install "$dir" -Dtests=false

echo "==> FFmpeg"
dir=$(fetch ffmpeg)
(
    cd "$dir"
    ./configure --prefix="$prefix" --libdir="$prefix/lib" \
        --enable-shared --disable-static --disable-programs --disable-doc \
        --enable-libdav1d --enable-vaapi --enable-ffnvcodec --enable-nvdec \
        --enable-gnutls \
        --extra-ldflags="$LDFLAGS"
    make -j "$jobs"
    make install
)

echo "==> libplacebo"
glad=$(fetch libplacebo-glad)
jinja=$(fetch libplacebo-jinja)
markupsafe=$(fetch libplacebo-markupsafe)
dir=$(fetch libplacebo)
for sub in glad jinja markupsafe; do
    rm -rf "${dir:?}/3rdparty/$sub"
done
mv "$glad" "$dir/3rdparty/glad"
mv "$jinja" "$dir/3rdparty/jinja"
mv "$markupsafe" "$dir/3rdparty/markupsafe"
# OpenGL only: Kinoteka's Linux render path (D-2.1).
meson_install "$dir" -Dvulkan=disabled -Dopengl=enabled -Ddemos=false -Dtests=false

echo "==> mpv"
dir=$(fetch mpv)
# Lua stays: mpv.conf's profile-cond needs it. The interop features are
# required, not auto, so a build that loses zero-copy NVDEC or VA-API fails.
meson_install "$dir" -Dlibmpv=true -Dcplayer=false -Dlua=luajit \
    -Dwayland=enabled -Dx11=disabled -Degl=enabled -Degl-wayland=enabled \
    -Dvaapi=enabled -Dvaapi-wayland=enabled -Dcuda-hwaccel=enabled -Dcuda-interop=enabled \
    -Dpipewire=enabled -Dpulse=enabled -Dalsa=enabled

rm -rf "$work"
# Marks a complete prefix and records which pins it was built from.
cp "$pins" "$prefix/linux-deps.toml"
echo "==> done: KINOTEKA_DEPS=$prefix"
