#!/usr/bin/env bash
# Plays a few seconds of a solo bay without a person and fails if anything goes wrong:
#   scripts/smoke.sh <picture.png> [exported game]     (default: the project itself, in the editor build)
# Wrap it in `xvfb-run -a` on a computer without a screen.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
shot=${1:?"usage: $0 <picture.png> [exported game]"}
case "$shot" in /*) ;; *) shot="$PWD/$shot" ;; esac
mkdir -p "$(dirname "$shot")"
if [ -n "${2:-}" ]; then
    run=("$2")
else
    find_godot
    run=("$GODOT" --path "$ROOT/game")
fi
log=$(mktemp)
loads=$(mktemp -d)
code=0
# A tenth of a second in game is a handful of frames here; software rendering needs the patience.
LD_DEBUG=files LD_DEBUG_OUTPUT="$loads/log" "${run[@]}" --verbose --rendering-driver opengl3 --audio-driver Dummy -- --solo --save smoke-test --name Smoke --species seal \
    --at plaza --hour 10 --weather sunny --after 6 --script run_left:1,run_right:1,use_tool,wait:2,state:end --shot "$shot" >"$log" 2>&1 &
pid=$!
for _ in $(seq 180); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 1
done
if kill "$pid" 2>/dev/null; then echo "the game was still running after three minutes" >&2; code=124; fi
wait "$pid" || code=$?
# Everything that --verbose says about loading is of no interest here.
grep -avE '^(Loading resource|Completed load)|^[[:space:]]*$' "$log" || true
[ "$code" -eq 0 ] || die "the game ended with code $code"
if grep -qE "$TROUBLE" "$log"; then die "the game reported errors (see above)"; fi
# What our library still holds when the engine goes is dropped after it, and that ends an optimised build with a crash.
# (Sounds that were playing belong to the engine, which lets go of them a moment too late.)
if grep -a '^Leaked instance: ' "$log" | grep -qvE ': (AudioStream|Ogg)'; then die "the game held on to things of the engine's after it closed (see above)"; fi
# Threads may still be at work when the game ends (crates/client/src/stay.rs). Linux tells when it lets go of a library.
if grep -rqa 'libdassie_client.*destroying link map' "$loads"; then die "the game's library was unloaded before the program ended"; fi
rm -r "$loads"
grep -q '^state end: Playing' "$log" || die "the script never got into the bay"
# A blank window compresses to almost nothing; a real view of the bay is well over this.
[ "$(wc -c <"$shot")" -gt 20000 ] || die "the picture is blank"
say "Smoke run passed: $shot"
