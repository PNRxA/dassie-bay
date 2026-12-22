# Shared by the other scripts; source it, don't run it. Works with the bash 3.2 that macOS ships.
# shellcheck shell=bash
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
GODOT_VERSION=4.7.1
TARGET_DIR=${CARGO_TARGET_DIR:-$ROOT/target}

say() { printf '\033[1m%s\033[0m\n' "$*" >&2; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "$1 is needed for this${2:+ ($2)}"; }

case "$(uname -s)" in
    Linux) OS=linux ;;
    Darwin) OS=macos ;;
    *) die "this script runs on Linux and macOS; on Windows use scripts/play.ps1, or WSL" ;;
esac
case "$(uname -m)" in x86_64 | amd64) ARCH=x86_64 ;; arm64 | aarch64) ARCH=arm64 ;; *) ARCH=$(uname -m) ;; esac

# What must not appear in the output of a run. gdext prints panics as `[panic file:line]` and carries on; the bay
# inside the game reports its own through the log.
# shellcheck disable=SC2034
TROUBLE='\[panic |panicked at|recovered from a panic|saving failed|SCRIPT ERROR|Failed to load|No loader found|GDExtension dynamic library not found'

godot_help() {
    cat >&2 <<EOF
Dassie Bay needs Godot $GODOT_VERSION, the standard build (not .NET).
  - run scripts/fetch-godot.sh to download it into build/tools, or
  - get it from https://godotengine.org/download and put it on PATH as "godot", or
  - point to it: GODOT=/path/to/godot $0
EOF
    exit 1
}

# Sets GODOT to an editor that is new enough.
find_godot() {
    local g v
    if [ -n "${GODOT:-}" ]; then
        command -v "$GODOT" >/dev/null 2>&1 || { echo "GODOT=$GODOT is not a program." >&2; godot_help; }
    else
        for g in "$ROOT/build/tools/godot" "$ROOT/build/tools/Godot.app/Contents/MacOS/Godot" godot godot4 /Applications/Godot.app/Contents/MacOS/Godot; do
            if command -v "$g" >/dev/null 2>&1; then GODOT=$g; break; fi
        done
        [ -n "${GODOT:-}" ] || { echo "Godot was not found." >&2; godot_help; }
    fi
    v=$("$GODOT" --version 2>/dev/null | tail -n 1) || true
    case "$v" in
        4.[7-9].* | 4.[1-9][0-9].*) ;;
        *) echo "$GODOT is version ${v:-unknown}, which is too old or not Godot 4." >&2; godot_help ;;
    esac
}

# client_lib <linux|linux_arm64|windows|macos>: file name of the library inside game/bin/<platform>/
client_lib() {
    case "$1" in
        linux | linux_arm64) echo libdassie_client.so ;;
        windows) echo dassie_client.dll ;;
        macos) echo libdassie_client.dylib ;;
        *) die "unknown platform $1" ;;
    esac
}

host_platform() {
    case "$OS-$ARCH" in
        linux-x86_64) echo linux ;;
        linux-arm64) echo linux_arm64 ;;
        macos-*) echo macos ;;
        *) die "no Godot library is configured for $OS on $ARCH" ;;
    esac
}

# install_lib <platform> <built file>: replaced in one step, because a running game may have the old one open.
install_lib() {
    local dir name
    name=$(client_lib "$1")
    dir="$ROOT/game/bin/$1"
    mkdir -p "$dir"
    if cmp -s "$2" "$dir/$name"; then return; fi
    cp "$2" "$dir/$name.new"
    mv -f "$dir/$name.new" "$dir/$name"
}

# build_host_lib <debug|release>
build_host_lib() {
    local p flag=''
    need cargo "install Rust from https://rustup.rs"
    p=$(host_platform)
    if [ "$1" = release ]; then flag=--release; fi
    say "Building the client library ($1)"
    # shellcheck disable=SC2086
    (cd "$ROOT" && cargo build -p dassie-client $flag)
    install_lib "$p" "$TARGET_DIR/$1/$(client_lib "$p")"
}

# Godot keeps converted copies of the assets in game/.godot; refresh them when a source file is newer.
import_assets() {
    local stamp="$ROOT/game/.godot/imported-by-scripts" log
    if [ -f "$stamp" ] && [ -z "$(find "$ROOT/game" \( -path "$ROOT/game/.godot" -o -path "$ROOT/game/bin" \) -prune -o -type f ! -name '*.import' ! -name '*.uid' -newer "$stamp" -print | head -n 1)" ]; then
        return
    fi
    say "Importing assets (the first time takes a minute)"
    mkdir -p "$ROOT/game/.godot"
    log="$ROOT/game/.godot/import.log"
    touch "$stamp.new"
    # Godot now and then fails while closing after a first import that did finish, so one repeat is allowed.
    local try code
    for try in 1 2; do
        code=0
        "$GODOT" --headless --path "$ROOT/game" --import >"$log" 2>&1 || code=$?
        if [ "$code" -eq 0 ]; then break; fi
        echo "Godot's import ended with code $code (attempt $try of 2)" >&2
    done
    if [ "$code" -ne 0 ]; then
        tail -n 30 "$log" >&2
        die "the asset import failed (full log: $log)"
    fi
    mv "$stamp.new" "$stamp"
}

matches_sum() {
    local got
    if command -v sha512sum >/dev/null 2>&1; then got=$(sha512sum "$1"); else got=$(shasum -a 512 "$1"); fi
    [ "${got%% *}" = "$2" ]
}

# fetch <file name>: a file of the official Godot release, kept in build/downloads once it matches
# its checksum in scripts/godot.sums. Prints its path.
fetch() {
    local want dir="$ROOT/build/downloads"
    want=$(awk -v f="$1" '$2 == f { print $1 }' "$ROOT/scripts/godot.sums")
    [ -n "$want" ] || die "no checksum on record for $1"
    mkdir -p "$dir"
    if [ ! -f "$dir/$1" ] || ! matches_sum "$dir/$1" "$want"; then
        need curl
        say "Downloading $1"
        curl -fL --retry 3 --progress-bar -o "$dir/$1.part" "https://github.com/godotengine/godot/releases/download/$GODOT_VERSION-stable/$1" >&2 || die "the download failed"
        matches_sum "$dir/$1.part" "$want" || die "$1 does not match its checksum, so it was not used"
        mv -f "$dir/$1.part" "$dir/$1"
    fi
    echo "$dir/$1"
}
