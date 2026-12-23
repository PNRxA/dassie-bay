#!/usr/bin/env bash
# Makes distributable clients in build/dist:
#   scripts/export.sh [--debug] [--no-build] [linux] [windows] [macos]     (default: linux windows)
# Linux builds the Linux client, and the Windows one with mingw-w64 (x86_64-w64-mingw32-gcc).
# macOS builds the macOS client, for both kinds of Mac.
# --no-build packs the libraries already in game/bin/<platform>, e.g. ones built on another computer.
# --debug makes an unoptimised build with Godot's debug template: quick to make, for testing the packaging.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

profile=release build=1 platforms=
for a in "$@"; do
    case "$a" in
        --debug) profile=debug ;;
        --no-build) build= ;;
        linux | windows | macos) platforms="$platforms $a" ;;
        *) die "unknown option $a (see the top of $0)" ;;
    esac
done
platforms=${platforms:- linux windows}
need unzip
find_godot
case "$("$GODOT" --version)" in
    "$GODOT_VERSION.stable"*) ;;
    *) die "exports need exactly Godot $GODOT_VERSION, to match its export templates; scripts/fetch-godot.sh gets it" ;;
esac
version=$(awk -F'"' '/^version = / { print $2; exit }' "$ROOT/Cargo.toml")
# Leaves out symbols nobody downstream needs.
export CARGO_PROFILE_RELEASE_STRIP=symbols

build_windows() {
    local flag='' target=x86_64-pc-windows-gnu
    [ "$OS" = linux ] || die "the Windows client is cross-compiled on Linux only; elsewhere use --no-build with a ready dassie_client.dll"
    need x86_64-w64-mingw32-gcc "package gcc-mingw-w64-x86-64 on Debian and Ubuntu"
    (cd "$ROOT" && rustup target add "$target")
    if [ "$profile" = release ]; then flag=--release; fi
    say "Building the Windows library ($profile)"
    # shellcheck disable=SC2086
    (cd "$ROOT" && cargo build -p dassie-client --target "$target" $flag)
    install_lib windows "$TARGET_DIR/$target/$profile/dassie_client.dll"
}

build_macos() {
    local flag='' t
    [ "$OS" = macos ] || die "the macOS library can only be built on a Mac; elsewhere use --no-build with a ready libdassie_client.dylib"
    if [ "$profile" = release ]; then flag=--release; fi
    mkdir -p "$ROOT/build"
    # As in export_presets.cfg and the release workflow.
    export MACOSX_DEPLOYMENT_TARGET=11.0
    for t in aarch64-apple-darwin x86_64-apple-darwin; do
        (cd "$ROOT" && rustup target add "$t")
        say "Building the macOS library ($t, $profile)"
        # shellcheck disable=SC2086
        (cd "$ROOT" && cargo build -p dassie-client --target "$t" $flag)
    done
    lipo -create -output "$ROOT/build/libdassie_client.dylib" \
        "$TARGET_DIR/aarch64-apple-darwin/$profile/libdassie_client.dylib" "$TARGET_DIR/x86_64-apple-darwin/$profile/libdassie_client.dylib"
    install_lib macos "$ROOT/build/libdassie_client.dylib"
}

# install_templates <file ...>: unpack the export templates that are still missing.
install_templates() {
    local dir f tpz missing=
    if [ "$OS" = macos ]; then dir="$HOME/Library/Application Support/Godot/export_templates"; else dir="${XDG_DATA_HOME:-$HOME/.local/share}/godot/export_templates"; fi
    dir="$dir/$GODOT_VERSION.stable"
    for f in "$@"; do [ -f "$dir/$f" ] || missing="$missing templates/$f"; done
    if [ -z "$missing" ]; then return; fi
    say "Installing Godot's export templates (a 1.3 GB download the first time)"
    tpz=$(fetch "Godot_v$GODOT_VERSION-stable_export_templates.tpz")
    mkdir -p "$dir"
    # shellcheck disable=SC2086
    unzip -ojq "$tpz" $missing -d "$dir"
}

wanted=
for p in $platforms; do
    case "$p" in
        linux) wanted="$wanted linux_$profile.x86_64" ;;
        windows) wanted="$wanted windows_${profile}_x86_64.exe" ;;
        macos) wanted="$wanted macos.zip" ;;
    esac
done

if [ -n "$build" ]; then
    # The editor itself loads the library of this computer, whatever it exports.
    case "$OS-$platforms" in macos-*macos*) ;; *) build_host_lib "$profile" ;; esac
    case "$platforms" in *windows*) build_windows ;; esac
    case "$platforms" in *macos*) build_macos ;; esac
fi
[ -f "$ROOT/game/bin/$(host_platform)/$(client_lib "$(host_platform)")" ] || die "Godot needs this computer's client library too; run without --no-build once"
for p in $platforms; do
    [ -f "$ROOT/game/bin/$p/$(client_lib "$p")" ] || die "game/bin/$p/$(client_lib "$p") is missing"
done
# shellcheck disable=SC2086
install_templates $wanted
import_assets

# What others made and we pass on: the engine's own list, and the crates'.
notices="$ROOT/build/THIRD_PARTY.txt"
rm -f "$notices"
need python3 "for the copyright notices"
"$GODOT" --headless --path "$ROOT/game" -- --godot-notices "$ROOT/build/godot-notices.txt"
python3 "$ROOT/scripts/notices.py" "$notices" --godot "$ROOT/build/godot-notices.txt" dassie-client

dist="$ROOT/build/dist"
mkdir -p "$dist"
for p in $platforms; do
    case "$p" in
        linux) preset=Linux out=dassie-bay.x86_64 ;;
        windows) preset=Windows out=dassie-bay.exe ;;
        macos) preset=macOS out=dassie-bay.zip ;;
    esac
    say "Exporting the $preset client"
    # A folder of its own, named the way it unpacks for players.
    name="dassie-bay-$version-$p"
    case "$p" in linux | windows) name="$name-x86_64" ;; esac
    if [ "$profile" = debug ]; then name="$name-debug"; fi
    dir="$ROOT/build/$p/$name"
    mkdir -p "$dir"
    "$GODOT" --headless --path "$ROOT/game" "--export-$profile" "$preset" "$dir/$out"
    [ -s "$dir/$out" ] || die "Godot did not write $out"
    cp "$notices" "$dir/"
    case "$p" in
        linux)
            [ -f "$dir/libdassie_client.so" ] || die "the client library was not exported"
            tar -C "$ROOT/build/$p" -czf "$dist/$name.tar.gz" "$name"
            say "build/dist/$name.tar.gz"
            ;;
        windows)
            [ -f "$dir/dassie_client.dll" ] || die "the client library was not exported"
            need zip
            (cd "$ROOT/build/$p" && zip -qr - "$name") >"$dist/$name.zip"
            say "build/dist/$name.zip"
            ;;
        macos)
            unzip -l "$dir/$out" | grep -q libdassie_client.dylib || die "the client library was not exported"
            need zip
            cp "$dir/$out" "$dist/$name.zip"
            # Beside the app: a file inside it would have to be signed with it.
            zip -qj "$dist/$name.zip" "$notices"
            say "build/dist/$name.zip"
            ;;
    esac
done
