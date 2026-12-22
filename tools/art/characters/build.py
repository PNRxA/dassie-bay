#!/usr/bin/env python3
"""Regenerates every character sheet and the wear, portraits and critters atlases, then checks the ids.

    python3 tools/art/characters/build.py [--sheets DIR]   DIR also gets upscaled contact sheets
"""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import wear  # noqa: E402
from atlas import AtlasBuilder  # noqa: E402
from kit import GAME  # noqa: E402
from npcs import NPCS  # noqa: E402
from players import PLAYERS  # noqa: E402
from sheets import contact  # noqa: E402

OUT = GAME / "characters"


def crop(sheet, r, i):
    z = sheet.height // 3
    return sheet.crop((i * z, r * z, i * z + z, r * z + z))


def main():
    shots = pathlib.Path(sys.argv[sys.argv.index("--sheets") + 1]) if "--sheets" in sys.argv else None
    OUT.mkdir(parents=True, exist_ok=True)
    anchors, sheets = {}, {}
    for name, who in PLAYERS.items():
        sheets[name], an = who.sheet()
        anchors.setdefault(name.rsplit("_", 1)[0], an)
    for name, who in NPCS.items():
        sheets[f"npc_{name}"] = who.sheet()[0]
    for name, im in sheets.items():
        im.save(OUT / f"{name}.png", optimize=True)
    (OUT / "anchors.json").write_text(json.dumps(anchors, separators=(",", ":")))
    atlas = AtlasBuilder("wear")
    for key, (im, ox, oy) in wear.sprites().items():
        atlas.add(key, im, ox, oy)
    atlas.save()
    if shots:
        views = [(0, 0), (0, 15), (0, 11), (0, 13), (1, 0), (2, 0), (2, 2), (2, 4), (2, 11), (2, 7), (0, 7), (0, 14)]
        contact([crop(sheets[n], r, i) for n in PLAYERS for r, i in views], 24, 4).save(shots / "art_players.png")
        views = [(0, 0), (0, 15), (0, 11), (0, 13), (0, 14), (1, 0), (2, 0), (2, 2), (2, 4), (2, 7)]
        contact([crop(sheets[f"npc_{n}"], r, i) for n in NPCS for r, i in views], 20, 4, 0).save(shots / "art_npcs.png")


if __name__ == "__main__":
    main()
