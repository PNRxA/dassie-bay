#!/usr/bin/env bash
# Opens every screen of the interface with made-up data, in both text sizes, and photographs it; fails if one panics, has no
# picture or does not fit:
#   scripts/gallery.sh <folder> [part of a name, ...]
# Needs a debug build of the client (scripts/play.sh makes one). Wrap it in `xvfb-run -a` on a computer without a screen.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
dir=${1:?"usage: $0 <folder> [part of a name, ...]"}
case "$dir" in /*) ;; *) dir="$PWD/$dir" ;; esac
mkdir -p "$dir"
find_godot
log=$(mktemp)
code=0
"$GODOT" --path "$ROOT/game" --rendering-driver opengl3 --audio-driver Dummy res://ui_gallery.tscn -- --ui-gallery "$dir" ${2:+"$2"} >"$log" 2>&1 &
pid=$!
for _ in $(seq 900); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 1
done
if kill "$pid" 2>/dev/null; then echo "the gallery was still open after fifteen minutes" >&2; code=124; fi
wait "$pid" || code=$?
cat "$log"
[ "$code" -eq 0 ] || die "the gallery ended with code $code"
if grep -qE "$TROUBLE" "$log"; then die "a screen reported errors (see above; each is named after its pictures are taken)"; fi
if grep -E '^  [a-z_]+: (past the edge|cut short|reaches past|a list only)' "$log" >&2; then die "something does not fit (see above)"; fi
grep -qE '^gallery: ([1-9][0-9]*) of \1 pictures$' "$log" || die "some pictures are missing"
say "Every screen opens: $dir"
