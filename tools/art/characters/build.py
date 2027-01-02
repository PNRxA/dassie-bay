#!/usr/bin/env python3
"""Regenerates every character sheet and the wear, portraits and critters atlases, then checks the ids.

    python3 tools/art/characters/build.py [--sheets DIR]   DIR also gets upscaled contact sheets
"""
import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import wear  # noqa: E402
import critters  # noqa: E402
import foes  # noqa: E402
import ghosts  # noqa: E402
import herd  # noqa: E402
import pegg  # noqa: E402
import privet  # noqa: E402
import planned  # noqa: E402
import swimmers  # noqa: E402
import tricks  # noqa: E402
from atlas import AtlasBuilder  # noqa: E402
from kit import GAME  # noqa: E402
from npcs import NPCS  # noqa: E402
from players import PLAYERS  # noqa: E402
from portraits import portraits  # noqa: E402
from sheets import contact  # noqa: E402

OUT = GAME / "characters"
KEEPERS = ["pegg", "sir_privet"]        # things one talks to: a portrait, and an object instead of a sheet


def crop(sheet, r, i):
    z = sheet.height // 3
    return sheet.crop((i * z, r * z, i * z + z, r * z + z))


def check(sheets):
    """Every id in docs/IDS.md that belongs to this generator has its sprite."""
    ids = (HERE.parents[2] / "docs" / "IDS.md").read_text()
    kind = lambda k: re.findall(r"[a-z_0-9]+", re.search(rf"^\*\*{k}\*\* (.*)$", ids, re.M)[1])  # noqa: E731
    section = lambda h: re.search(rf"^## {h}\n(.*?)(?=^## |\Z)", ids, re.M | re.S)[1]  # noqa: E731
    frames = lambda n: json.loads((GAME / "atlas" / f"{n}.json").read_text())["frames"]  # noqa: E731
    npcs = [i for i in re.findall(r"^\| ([a-z]+) \|", section("NPCs"), re.M) if i != "id"]
    npcs += [n for n in planned.NPCS if n not in npcs]
    pets = re.findall(r"([a-z_]+) \(", section("Companions"))
    ambient = re.findall(r"[a-z_]+", section(r"Critters \(ambient\)"))
    want = {f"wear/{w}_{d}" for k in ("head", "neck", "back") for w in kind(f"wearable {k}") for d in ("down", "up", "side")}
    want |= {f"portraits/{n}" for n in npcs + KEEPERS} | {f"critters/bug_{b}" for b in kind("bug")} | {f"critters/{x}" for x in ambient}
    want |= {f"wear/{w}_{d}" for w in planned.WEAR for d in ("down", "up", "side")} | {f"critters/bug_{b}" for b in planned.DIVES}
    want |= {f"critters/{k}" for k in herd.sprites()}
    want |= {f"critters/{p}_{d}" for p in pets for d in ("down", "up", "side")}
    want |= {f"critters/{p}_{k}" for p in pets for k in ("trick_1", "trick_2", "sleep")}
    want |= {f"critters/{g}" for g in ghosts.table()}
    want |= {"critters/fish_shadow_small", "critters/fish_shadow_big", "critters/dig_spot"}
    have = {f"{a}/{k}" for a in ("wear", "portraits", "critters") for k in frames(a)}
    names = {f"npc_{n}" for n in npcs} | {f"player_{s}_{i}" for s in ("dinosaur", "seal", "hyrax") for i in range(8)}
    missing = sorted(want - have) + sorted(names - set(sheets))
    extra = sorted(have - want) + sorted(set(sheets) - names)
    assert len(npcs) == 26 and len(pets) == 8, (npcs, pets)
    assert not missing and not extra, f"missing {missing}, unknown {extra}"
    for n, im in sheets.items():
        z = im.height // 3
        assert z in (32, 48) and im.width == 16 * z, n
        for r in range(3):
            for i in range(16):
                assert crop(im, r, i).getbbox(), f"{n} row {r} column {i} is empty"
    print(f"ok: {len(sheets)} character sheets, {len(have)} atlas sprites, every id covered")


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
    atlas, faces = AtlasBuilder("portraits"), {**portraits(), "pegg": pegg.portrait(), "sir_privet": privet.portrait()}
    for key, ims in faces.items():
        atlas.add(key, ims)
    atlas.save()
    atlas, world = AtlasBuilder("critters"), critters.table()
    for key, (ims, ox, oy, fps) in world.items():
        atlas.add(key, ims, ox, oy, fps)
    pets = {f"{n}_{d}": who.frames(d) for n, who in critters.COMPANIONS.items() for d in ("down", "up", "side")}
    for key, ims in pets.items():
        atlas.add(key, ims, 12, 21, 8)
    acts = {**tricks.table(), **ghosts.table()}
    for key, (ims, ox, oy, fps) in acts.items():
        atlas.add(key, ims, ox, oy, fps)
    for key, size in (("fish_shadow_small", (14, 6)), ("fish_shadow_big", (24, 10))):
        atlas.add(key, critters.shadow(*size), size[0] // 2, size[1] // 2, 3)
    ims, ox, oy, _ = critters.dig_spot()
    atlas.add("dig_spot", ims, ox, oy - 2)
    swim, animals = swimmers.table(), herd.sprites()
    for key, (ims, ox, oy, fps) in swim.items():
        atlas.add(key, ims, ox, oy, fps)
    for key, ims in animals.items():
        atlas.add(key, ims, 12, 21, 8)
    atlas.save()
    atlas, below = AtlasBuilder("foes", 1024), foes.table()
    for key, (ims, ox, oy, fps) in below.items():
        atlas.add(key, ims, ox, oy, fps)
    atlas.save()
    check(sheets)
    if shots:
        views = [(0, 0), (0, 15), (0, 11), (0, 13), (1, 0), (2, 0), (2, 2), (2, 4), (2, 11), (2, 7), (0, 7), (0, 14)]
        contact([crop(sheets[n], r, i) for n in PLAYERS for r, i in views], 24, 4).save(shots / "art_players.png")
        views = [(0, 0), (0, 15), (0, 11), (0, 13), (0, 14), (1, 0), (2, 0), (2, 2), (2, 4), (2, 7)]
        contact([crop(sheets[f"npc_{n}"], r, i) for n in NPCS for r, i in views], 20, 4, 0).save(shots / "art_npcs.png")
        contact([im for ims in faces.values() for im in ims], 12, 4, 3).save(shots / "art_portraits.png")
        small = [im for ims, *_ in world.values() for im in ims[:2]]
        contact([im for ims in animals.values() for im in ims[:2]], 24, 4, 2).save(shots / "art_herd.png")
        contact([im for ims, *_ in acts.values() for im in ims], 10, 4, 2).save(shots / "art_tricks.png")
        contact([im for ims, *_ in swim.values() for im in ims], 12, 4, 2).save(shots / "art_swimmers.png")
        contact([im for ims in pets.values() for im in ims] + small, 24, 4, 2).save(shots / "art_critters.png")

if __name__ == "__main__":
    main()
