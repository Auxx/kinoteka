#!/bin/sh
# Builds Kinoteka and runs it on Linux (KDE Plasma, Wayland).
#
#   scripts/run.sh [--release] [FILE]
#
# The development KWin rule (scripts/kwin-rule.sh install) must be installed,
# so the window opens on the secondary monitor.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
profile=debug
build_args=
file=

while [ $# -gt 0 ]; do
    case "$1" in
    --release) profile=release; build_args=--release ;;
    --file) shift; file=$1 ;;
    -*) echo "unknown option: $1" >&2; exit 2 ;;
    *) file=$1 ;;
    esac
    shift
done

if ! "$root/scripts/kwin-rule.sh" status; then
    echo "The KWin development rule is missing; run scripts/kwin-rule.sh install first." >&2
    exit 1
fi

export QMAKE="${QMAKE:-qmake6}"
# Qt logs to the journal when stderr is not a terminal; keep it on stderr.
export QT_FORCE_STDERR_LOGGING=1
cd "$root"
# shellcheck disable=SC2086
cargo build $build_args

if [ -n "$file" ]; then
    exec "$root/target/$profile/kinoteka" "$file"
else
    exec "$root/target/$profile/kinoteka"
fi
