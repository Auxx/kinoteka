#!/bin/sh
# Installs, removes or checks a KWin window rule that opens Kinoteka on the
# owner's secondary monitor during development. Wayland apps can't choose
# their own monitor, so KWin does it.
#
#   scripts/kwin-rule.sh install [SCREEN]   # SCREEN = KWin screen index (default 1 = DP-3 here)
#   scripts/kwin-rule.sh remove
#   scripts/kwin-rule.sh status             # exit 0 if installed for APP_ID
#
# The rule matches only windows whose app_id is exactly APP_ID. It is stored
# as the group [kinoteka-dev] in ~/.config/kwinrulesrc.
set -eu

FILE=kwinrulesrc
GROUP=kinoteka-dev
APP_ID=org.hexmode.Kinoteka

reconfigure() {
    dbus-send --session --type=method_call --dest=org.kde.KWin /KWin org.kde.KWin.reconfigure
}

# The rule list: [General] Order (Plasma 6; KWin rewrites older count/rules
# keys into it).
rules() {
    kreadconfig6 --file "$FILE" --group General --key Order
}

# Writes the rule list without our group, then appends it if $1 = add.
set_rules() {
    list=$(rules | tr ',' '\n' | grep -v -x "$GROUP" | grep -v '^$' || true)
    if [ "$1" = add ]; then
        list=$(printf '%s\n%s\n' "$list" "$GROUP" | grep -v '^$')
    fi
    kwriteconfig6 --file "$FILE" --group General --key Order "$(printf '%s\n' "$list" | grep -v '^$' | paste -s -d, -)"
}

w() {
    kwriteconfig6 --file "$FILE" --group "$GROUP" --key "$1" "$2"
}

case "${1:-}" in
install)
    screen=${2:-1}
    w Description "Kinoteka development: open on the secondary monitor"
    w wmclass "$APP_ID"
    w wmclassmatch 1        # exact match
    w wmclasscomplete false
    w screen "$screen"
    w screenrule 3          # apply initially: the window can still be moved
    set_rules add
    reconfigure
    echo "KWin rule installed (screen $screen)."
    ;;
remove)
    for key in wmclass wmclassmatch wmclasscomplete screen screenrule; do
        kwriteconfig6 --file "$FILE" --group "$GROUP" --key "$key" --delete
    done
    kwriteconfig6 --file "$FILE" --group "$GROUP" --key Description --delete
    set_rules remove
    reconfigure
    echo "KWin rule removed."
    ;;
status)
    # A rule from before the app ID changed doesn't count, nor one that
    # forces the screen (2), which pulled the window back to it after every move.
    rules | tr ',' '\n' | grep -q -x "$GROUP" &&
        [ "$(kreadconfig6 --file "$FILE" --group "$GROUP" --key wmclass)" = "$APP_ID" ] &&
        [ "$(kreadconfig6 --file "$FILE" --group "$GROUP" --key screenrule)" = 3 ]
    ;;
*)
    echo "usage: $0 install [SCREEN] | remove | status" >&2
    exit 2
    ;;
esac
