#!/usr/bin/env bash
# Builds the client and starts the game: scripts/play.sh [--release] [game options]
# Game options are listed in docs/DEVELOPING.md, e.g. scripts/play.sh --solo --name Pebble
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
profile=debug
if [ "${1:-}" = --release ]; then profile=release; shift; fi
find_godot
build_host_lib "$profile"
import_assets
say "Starting Dassie Bay"
exec "$GODOT" --path "$ROOT/game" -- "$@"
