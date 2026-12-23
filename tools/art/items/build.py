#!/usr/bin/env python3
"""Regenerates every item, furniture, crop, ui and fx atlas plus the app icon, and checks IDS.md coverage.

    python3 tools/art/items/build.py [--sheets DIR] [atlas ...]
"""
import argparse
import importlib
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(HERE.parent)]
from atlas import AtlasBuilder  # noqa: E402
from px import sheet  # noqa: E402

COLS = {"ui": (14, 3), "items": (24, 3), "furniture": (16, 2), "furniture_paint": (24, 2), "crops": (15, 4), "fx": (12, 3)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sheets")
    ap.add_argument("atlases", nargs="*")
    a = ap.parse_args()
    for name in a.atlases or COLS:
        b = AtlasBuilder(name, 1024 if name == "fx" else 512)
        importlib.import_module(name).build(b.add)
        b.save()
        print(name, len(b.items))
        if a.sheets:
            cols, sc = COLS[name]
            ims = [(k, v[0][0]) for k, v in b.items.items() if k != "logo"]
            sheet(ims, f"{a.sheets}/art_{name}.png", cols, sc)
    from logo import app_icon
    app_icon().save(ROOT / "game" / "icon.png", optimize=True)


if __name__ == "__main__":
    main()
