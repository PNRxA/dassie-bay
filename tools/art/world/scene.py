"""Compose mock scenes the way the client does (dual grid + deco + objects)."""
import json
import sys

import numpy as np
from PIL import Image

from lib import ROOT, TILES, Cv
from sizes import OBJ

ORDER = "deep water hot_spring lava sand dirt rock basalt cave_floor ice snow grass meadow forest jungle path floor plank".split()
LIQ = {"deep", "water", "hot_spring", "lava"}
SEAS = {"grass", "meadow", "forest", "jungle"}
CH = {"D": "deep", "w": "water", "h": "hot_spring", "s": "sand", "d": "dirt", "g": "grass", "m": "meadow", "j": "jungle", "f": "forest",
      "r": "rock", "b": "basalt", "n": "snow", "i": "ice", "p": "path", "k": "plank", "C": "cliff", "v": "vines", "F": "floor", "W": "wall", "c": "cave_floor", "L": "lava"}


def tile(name, season=None):
    p = TILES / (f"{name}_{season}.png" if season and name.split("_")[0] in SEAS else f"{name}.png")
    return Image.open(p).convert("RGBA")


def compose(rows, objs, season="summer", scale=3, frame=0, crop=None):
    H, W = len(rows), max(map(len, rows))
    g = [[CH.get(r[x] if x < len(r) else r[-1], "grass") for x in range(W)] for r in rows]
    at = lambda x, y: g[min(H - 1, max(0, y))][min(W - 1, max(0, x))]
    im = Image.new("RGBA", (W * 16, H * 16), (43, 74, 120, 255))
    under = {"cliff": "rock", "vines": "rock"}

    def dual(sheet, test, fr=0, need=None):
        for y in range(-1, H):
            for x in range(-1, W):
                m = sum(test(at(x + (i & 1), y + (i >> 1))) << i for i in range(4))
                if m and (need is None or any(need(at(x + (i & 1), y + (i >> 1))) for i in range(4))):
                    im.alpha_composite(sheet.crop(((m % 4) * 16, (m // 4) * 16 + fr * 64, (m % 4) * 16 + 16, (m // 4) * 16 + 16 + fr * 64)),
                                       (max(0, x * 16 + 8), max(0, y * 16 + 8)), (0 if x >= 0 else 8, 0 if y >= 0 else 8)) if x < W and y < H else None
    for li, n in enumerate(ORDER):
        later = set(ORDER[li:]) - (LIQ - {n} if n not in LIQ else set()) | {"cliff", "vines"}
        if not any(at(x, y) == n for x in range(W) for y in range(H)):
            continue
        dual(tile(n, season), lambda t: t in later, frame if n in LIQ else 0, need=lambda t: t == n)
        if n in ("water", "deep") :
            pass
        if n == ("water" if any(at(x, y) == "water" for x in range(W) for y in range(H)) else "deep"):
            dual(tile("foam"), lambda t: t not in LIQ, frame, need=lambda t: t in ("water", "deep"))
        if (TILES / f"{n}_deco.png").exists():
            d = tile(f"{n}_deco", season)
            for y in range(1, H - 1):
                for x in range(1, W - 1):
                    if all(at(x + i, y + j) == n for i in (-1, 0, 1) for j in (-1, 0, 1)):
                        hh = (x * 374761393 + y * 668265263) & 0xffffffff
                        hh = ((hh ^ (hh >> 13)) * 1274126177) & 0xffffffff
                        hh ^= hh >> 16
                        if hh % 3 == 0:
                            v = (hh // 3) % 8
                            fy = frame * 16 if n in LIQ else 0
                            im.alpha_composite(d.crop((v * 16, fy, v * 16 + 16, fy + 16)), (x * 16, y * 16))
    if any("C" in r or "v" in r for r in rows):
        dual(tile("cliff"), lambda t: t in ("cliff", "vines"))
        f, v = tile("cliff_face"), tile("vines")
        for y in range(H):
            for x in range(W):
                t = at(x, y)
                up = at(x, y) == "cliff" and at(x, y + 1) == "cliff" and at(x, y + 2) not in ("cliff", "vines")
                lo = t == "cliff" and at(x, y + 1) not in ("cliff", "vines")
                if up or lo:
                    cx = 0 if at(x - 1, y) not in ("cliff", "vines") else 2 if at(x + 1, y) not in ("cliff", "vines") else 1
                    im.alpha_composite(f.crop((cx * 16, 16 if lo else 0, cx * 16 + 16, 32 if lo else 16)), (x * 16, y * 16))
                if t == "vines":
                    im.alpha_composite(f.crop((16, 0, 32, 16)), (x * 16, y * 16)); im.alpha_composite(v, (x * 16, y * 16))
    if objs:
        base = ROOT / "game/assets/atlas/objects"
        A, J = Image.open(f"{base}.png").convert("RGBA"), json.load(open(f"{base}.json"))["frames"]

        def look(k):
            for q in (f"{k}_{season}", k):
                if q in J:
                    return J[q]
        def key(o):
            fl = OBJ.get(o[0].split("_depleted")[0], {}).get("flags", "")
            return (0 if "F" in fl else 1, o[2])
        for k, x, y in sorted(objs, key=key):
            f = look(k)
            if not f:
                continue
            fr = f["x"] + (frame % f["n"]) * f["w"]
            s = A.crop((fr, f["y"], fr + f["w"], f["y"] + f["h"]))
            px, py = int(x * 16) - f["ox"], int(y * 16) + 16 - f["oy"]
            tmp = Image.new("RGBA", im.size); tmp.paste(s, (px, py)); im.alpha_composite(tmp)
    if crop:
        im = im.crop(crop)
    return im.resize((im.width * scale, im.height * scale), 0).convert("RGB")
