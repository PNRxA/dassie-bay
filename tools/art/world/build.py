"""Regenerates every terrain sheet, wallpaper, flooring and the `objects` atlas: python3 tools/art/world/build.py"""
import json
import re
import sys

import buildings
import fixtures
import garden
import interior
import muddle
import nature
import party
import sizes
import terrain
import together
import understory
from lib import ROOT, TILES
from atlas import OUT, AtlasBuilder
from sizes import OBJ, SEASONS

DRAW = {**nature.D, **buildings.D, **fixtures.D, **interior.D, **together.D, **garden.D, **party.D, **muddle.D, **understory.D}
FPS = {"plaza_fountain": 6, "campfire": 8, "furnace_obj": 8, "windmill": 5, "steam_vent": 5, "big_pot": 6, "bubble_vent": 5, "kelp_tall": 3, "anemone": 3, "path_candle_lit": 6, "lantern_afloat": 3, "lantern_far": 3, "old_wardrobe_obj": 1, "light_shaft": 2, "unmown_asleep": 1,
       **{f"pegg{n}": 3 for n in ("", "_6", "_12", "_18", "_24")}}


def objects():
    """Pack all sprites; identical images share one place in the sheet."""
    atlas = AtlasBuilder("objects", 1024)
    seen, alias = {}, {}

    def add(key, i, frames):
        d = OBJ[i]
        frames = [f.img() for f in (frames if isinstance(frames, list) else [frames])]
        assert frames[0].size == d["size"], f"{key}: {frames[0].size} != {d['size']}"
        assert frames[0].getbbox(), f"{key} is empty"
        h = (tuple(f.tobytes() for f in frames), d["size"], d["ox"])
        if h in seen:
            alias[key] = seen[h]
            return
        seen[h] = key
        atlas.add(key, frames, d["ox"], d["size"][1], FPS.get(i, 4) if len(frames) > 1 else 0)

    for i, d in OBJ.items():
        for dep in (False, True) if "D" in d["flags"] else (False,):
            base = i + ("_depleted" if dep else "")
            if "S" in d["flags"]:
                add(base, i, DRAW[i]("summer", dep))
                for s in SEASONS:
                    add(f"{base}_{s}", i, DRAW[i](s, dep))
                if i == "great_baobab":     # for whoever sang to her
                    add(f"{base}_awake", i, DRAW[i]("awake", dep))
            else:
                add(base, i, DRAW[i]("summer", dep))
                if "W" in d["flags"]:
                    add(f"{base}_winter", i, DRAW[i]("winter", dep))
    atlas.save()
    p = OUT / "objects.json"
    j = json.loads(p.read_text())
    for k, v in alias.items():
        j["frames"][k] = j["frames"][v]
    p.write_text(json.dumps({"frames": dict(sorted(j["frames"].items()))}, indent=0))
    return j["frames"]


def check(frames):
    """Every id of docs/IDS.md that needs art from here has it."""
    ids = (ROOT / "docs" / "IDS.md").read_text()
    missing = []
    part = ids[ids.index("## Map objects"):]
    plain = re.sub(r"\([^)]*\)", "", part)
    for w in set(re.findall(r"\b[a-z]+(?:_[a-z0-9]+)+\b", plain)) | {"igloo", "windmill", "signpost", "mailbox", "bench", "campfire", "stump", "shrine", "buoy", "rowboat", "shipwreck", "stalagmite", "beehive"}:
        if re.fullmatch(r"door_(general_store|bakery|tailor|workshop|museum|post_office|town_hall|lighthouse|choir_hall|spa|home)", w):
            continue
        if w not in frames:
            missing.append(w)
    projects = re.search(r"## Projects.*?\n(.*)", ids).group(1)
    missing += [f"project_{w}" for w in re.findall(r"\b[a-z]+(?:_[a-z]+)+\b", re.sub(r"\([^)]*\)", "", projects)) if f"project_{w}" not in frames]
    courses = re.search(r"## Courses\n(.*)", ids).group(1)
    missing += [f"flag_{w}" for w in courses.split(", ") if f"flag_{w}" not in frames]
    zones = re.search(r"## Zones.*?\n(.*)", ids).group(1).split(".")[0].split(", ")
    zones = [re.sub(r"^ranch_\d$", "ranch", z) for z in zones]     # one gate mat for every size of ranch
    missing += [f"exit_{z}" for z in zones if z != "overworld" and not z.startswith("home_") and f"exit_{z}" not in frames]
    for kind, folder in (("wall", "wallpaper"), ("floor", "flooring")):
        line = next(l for l in ids.splitlines() if l.startswith(f"**{folder}**"))
        for w in set(re.findall(rf"\b{kind}_[a-z_]+\b", line)):
            if not (TILES / folder / f"{w}.png").exists():
                missing.append(f"{folder}/{w}")
    for n in "deep water hot_spring lava sand dirt rock basalt cave_floor ice snow path plank floor cliff cliff_face vines foam".split():
        if not (TILES / f"{n}.png").exists():
            missing.append(n)
    if missing:
        sys.exit("missing art: " + ", ".join(sorted(set(missing))))


if __name__ == "__main__":
    terrain.build()
    sizes.write_doc()
    fr = objects()
    check(fr)
    print(f"{len(fr)} object keys, all ids covered")
