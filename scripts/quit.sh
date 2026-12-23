#!/usr/bin/env bash
# Hosts a bay online and quits while the Lilypad server has gone silent, with its last requests on their way. The game must
# end in good order and in good time, and so does this: a minute after building at the latest.
#   scripts/quit.sh [exported game]     (default: the project itself, in the editor build)
# Wrap it in `xvfb-run -a` on a computer without a screen. Not for Windows. On Linux an optimised library is only
# ever unloaded, which is what this is about, if it is built with CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
if [ -n "${1:-}" ]; then
    run=("$1")
else
    find_godot
    run=("$GODOT" --path "$ROOT/game")
    # Whatever lay in game/bin may be from before the change this is to try.
    build_host_lib debug
    import_assets
fi
(cd "$ROOT" && cargo build --quiet -p dassie-server --example pond)
dir=$(mktemp -d)
pond=
game=
clean_up() {
    # One that hangs does not listen to anything milder, and one that is stopped not even to that before it goes on.
    [ -z "$game" ] || kill -KILL "$game" 2>/dev/null || true
    [ -z "$pond" ] || kill -KILL "$pond" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -rf "$dir"
}
trap clean_up EXIT
deadline=$((SECONDS + 45))
# says <process> <its output> <words>: wait until they are in it.
says() {
    while ! grep -qa "$3" "$2"; do
        if [ "$SECONDS" -ge "$deadline" ] || ! kill -0 "$1" 2>/dev/null; then
            grep -qa "$3" "$2" && return
            tail -n 40 "$2" >&2
            die "never said: $3"
        fi
        sleep 0.1
    done
}
"$TARGET_DIR/debug/examples/pond" >"$dir/pond" 2>&1 &
pond=$!
says "$pond" "$dir/pond" '^LILYPAD_SERVER='
export "$(grep -a '^LILYPAD_SERVER=' "$dir/pond")"
XDG_DATA_HOME="$dir/data" "${run[@]}" --rendering-driver opengl3 --audio-driver Dummy -- --host-online --no-port-mapping --save quit-test --name Quinn \
    --script wait:6,state:end --shot "$dir/shot.png" >"$dir/game" 2>&1 &
game=$!
says "$pond" "$dir/pond" 'is online'
kill -STOP "$pond"
says "$game" "$dir/game" '^state end: Playing'
start=$SECONDS
while kill -0 "$game" 2>/dev/null; do
    if [ $((SECONDS - start)) -ge 10 ]; then
        tail -n 20 "$dir/game" >&2
        die "the game did not end within 10 seconds"
    fi
    sleep 0.1
done
code=0
wait "$game" || code=$?
game=
[ "$code" -eq 0 ] || { tail -n 20 "$dir/game" >&2; die "the game ended with code $code"; }
# A panic on the way out is caught, and leaves the code as it is.
if grep -aE "$TROUBLE" "$dir/game" >&2; then die "the game reported errors (see above)"; fi
[ $((SECONDS - start)) -le 5 ] || die "the game took $((SECONDS - start)) seconds to end"
say "The game ended in good order"
