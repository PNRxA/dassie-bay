#!/usr/bin/env bash
# Builds and runs a dedicated server: scripts/server.sh [--release] [server options, see --help]
# The bay is saved in dassie-bay.db at the root of the repository unless --db says otherwise.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
need cargo "install Rust from https://rustup.rs"
profile=debug flag=
if [ "${1:-}" = --release ]; then profile=release; flag=--release; shift; fi
# shellcheck disable=SC2086
(cd "$ROOT" && cargo build -p dassie-server $flag)
export DASSIE_DB=${DASSIE_DB:-$ROOT/dassie-bay.db}
exec "$TARGET_DIR/$profile/dassie-server" "$@"
