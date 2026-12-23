#!/usr/bin/env bash
# Hosts a bay online and quits while the Lilypad server has gone silent, with its last requests on their way. The game must
# end in good order and in good time:
#   scripts/quit.sh [exported game]     (default: the project itself, in the editor build)
# Wrap it in `xvfb-run -a` on a computer without a screen. Not for Windows. On Linux an optimised library is only
# ever unloaded, which is what this is about, if it is built with CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
if [ -n "${1:-}" ]; then
    run=("$1")
else
    find_godot
    run=("$GODOT" --path "$ROOT/game")
fi
(cd "$ROOT" && cargo build --quiet -p dassie-server --example pond)
dir=$(mktemp -d)
pond=
game=
clean_up() {
    [ -z "$game" ] || kill "$game" 2>/dev/null || true
    [ -z "$pond" ] || { kill -CONT "$pond"; kill "$pond"; } 2>/dev/null || true
    rm -rf "$dir"
}
trap clean_up EXIT
# says <file> <words>: wait until they are in it.
says() {
    for _ in $(seq 600); do
        ! grep -qa "$2" "$1" || return 0
        sleep 0.1
    done
    cat "$1" >&2
    die "never said: $2"
}
"$TARGET_DIR/debug/examples/pond" >"$dir/pond" 2>&1 &
pond=$!
says "$dir/pond" '^LILYPAD_SERVER='
export "$(grep -a '^LILYPAD_SERVER=' "$dir/pond")"
XDG_DATA_HOME="$dir/data" "${run[@]}" --rendering-driver opengl3 --audio-driver Dummy -- --host-online --save quit-test --name Quinn \
    --script wait:6,state:end --shot "$dir/shot.png" >"$dir/game" 2>&1 &
game=$!
says "$dir/pond" 'is online'
kill -STOP "$pond"
says "$dir/game" '^state end: Playing'
start=$SECONDS
code=0
wait "$game" || code=$?
game=
[ "$code" -eq 0 ] || { tail -n 20 "$dir/game" >&2; die "the game ended with code $code"; }
[ $((SECONDS - start)) -le 5 ] || die "the game took $((SECONDS - start)) seconds to end"
say "The game ended in good order"
