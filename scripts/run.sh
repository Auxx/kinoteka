#!/bin/sh
# Builds Kinoteka and runs it on Linux (KDE Plasma, Wayland).
#
#   scripts/run.sh [--release] [--fullscreen] [--quit-after=SECONDS] [FILE]
#
# The development KWin rule (scripts/kwin-rule.sh install) must be installed,
# so the window opens on the secondary monitor.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
profile=debug
build_args=
file=
quit_after=
fullscreen=

while [ $# -gt 0 ]; do
    case "$1" in
    --release) profile=release; build_args=--release ;;
    --file) shift; file=$1 ;;
    --quit-after=*) quit_after=$1 ;;
    --fullscreen) fullscreen=--fullscreen ;;
    -*) echo "unknown option: $1" >&2; exit 2 ;;
    *) file=$1 ;;
    esac
    shift
done

if ! "$root/scripts/kwin-rule.sh" status; then
    echo "The KWin development rule is missing or out of date; run scripts/kwin-rule.sh install first." >&2
    exit 1
fi

export QMAKE="${QMAKE:-qmake6}"
# Qt logs to the journal when stderr is not a terminal; keep it on stderr.
export QT_FORCE_STDERR_LOGGING=1
cd "$root"
# shellcheck disable=SC2086
cargo build $build_args

set --
[ -n "$fullscreen" ] && set -- "$fullscreen"
[ -n "$quit_after" ] && set -- "$@" "$quit_after"
[ -n "$file" ] && set -- "$@" "$file"
exec "$root/target/$profile/kinoteka" "$@"
