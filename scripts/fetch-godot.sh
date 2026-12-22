#!/usr/bin/env bash
# Downloads the Godot editor this project is made with into build/tools. The other scripts find it there.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
need unzip
tools="$ROOT/build/tools"
mkdir -p "$tools"
case "$OS" in
    linux)
        name="Godot_v$GODOT_VERSION-stable_linux.$ARCH"
        zip=$(fetch "$name.zip")
        unzip -oq "$zip" -d "$tools"
        mv -f "$tools/$name" "$tools/godot"
        chmod +x "$tools/godot"
        "$tools/godot" --version
        ;;
    macos)
        zip=$(fetch "Godot_v$GODOT_VERSION-stable_macos.universal.zip")
        unzip -oq "$zip" -d "$tools"
        "$tools/Godot.app/Contents/MacOS/Godot" --version
        ;;
esac
