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
code=0
# A tenth of a second in game is a handful of frames here; software rendering needs the patience.
"${run[@]}" --rendering-driver opengl3 --audio-driver Dummy -- --solo --save smoke-test --name Smoke --species seal \
    --at plaza --hour 10 --weather sunny --after 6 --script run_left:1,run_right:1,use_tool,wait:2,state:end --shot "$shot" >"$log" 2>&1 &
pid=$!
for _ in $(seq 180); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 1
done
if kill "$pid" 2>/dev/null; then echo "the game was still running after three minutes" >&2; code=124; fi
wait "$pid" || code=$?
cat "$log"
[ "$code" -eq 0 ] || die "the game ended with code $code"
# gdext prints panics as `[panic file:line]` and carries on; the bay inside the game reports its own through the log.
if grep -qE '\[panic |panicked at|recovered from a panic|saving failed|SCRIPT ERROR|Failed to load|No loader found|GDExtension dynamic library not found' "$log"; then die "the game reported errors (see above)"; fi
grep -q '^state end: Playing' "$log" || die "the script never got into the bay"
# A blank window compresses to almost nothing; a real view of the bay is well over this.
[ "$(wc -c <"$shot")" -gt 20000 ] || die "the picture is blank"
say "Smoke run passed: $shot"
