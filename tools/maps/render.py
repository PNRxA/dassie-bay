"""Previews. `python3 render.py overworld out.png [x0 y0 x1 y1] [--season summer] [--scale n] [--blocks]`

Draws with the real tiles and atlas, following the client's dual-grid rules; `--blocks` is a quick colour-block view."""
import functools
import json
import os
import pathlib
import sys

import numpy as np
from PIL import Image, ImageDraw

from lib import ROOT, SIZES, load_solids

sys.path.insert(0, str(ROOT / "tools/art"))
from palette import c  # noqa: E402

ASSETS = pathlib.Path(os.environ.get("ASSETS", ROOT / "game/assets"))
NAMES = dict(zip(" DwhsdgmjfrbnipkCvFWcL", "void deep water hot_spring sand dirt grass meadow jungle forest rock basalt snow ice path plank cliff vines floor wall cave_floor lava".split()))
ORDER = "deep water hot_spring lava sand dirt rock basalt cave_floor ice snow grass meadow forest jungle path floor plank".split()
LIQUID = {"deep", "water", "hot_spring", "lava"}
SEASONAL = {"grass", "meadow", "forest", "jungle"}
COLOUR = {" ": c("ink", 0), "D": c("water", 1), "w": c("water", 3), "h": c("teal", 3), "s": c("sand", 2), "d": c("brown", 3), "g": c("grass", 2),
          "m": c("grass", 3), "j": c("jungle", 2), "f": c("forest", 1), "r": c("stone", 2), "b": c("basalt", 1), "n": c("ice", 3), "i": c("ice", 2),
          "p": c("sand", 1), "k": c("wood", 3), "C": c("stone", 0), "v": c("jungle", 3), "F": c("wood", 4), "W": c("purple", 1), "c": c("basalt", 2), "L": c("orange", 2)}


def load(id):
    d = json.loads((ROOT / f"content/maps/{id}.json").read_text())
    return d, np.array([list(r) for r in d["ground"]])


def blocks(id, box=None, scale=4):
    d, g = load(id)
    solids = load_solids()
    im = Image.new("RGB", (d["width"] * scale, d["height"] * scale))
    dr = ImageDraw.Draw(im)
    for y in range(d["height"]):
        for x in range(d["width"]):
            dr.rectangle([x * scale, y * scale, x * scale + scale - 1, y * scale + scale - 1], fill=COLOUR[g[y, x]][:3])
    for o in d["objects"]:
        k, (w, h) = o["kind"], solids[o["kind"]]
        col = (c("red", 2) if k.startswith(("house", "cottage", "great", "farm", "igloo", "windmill")) else c("yellow", 2) if k.startswith(("door", "project", "travel", "sign"))
               else c("jungle", 0) if "tree" in k or "palm" in k or "baobab" in k else c("ink", 1) if "rock" in k or "node" in k else c("pink", 2))[:3]
        x, y = o["x"] * scale, (o["y"] + 1) * scale
        dr.rectangle([x, y - max(1, h) * scale, x + max(1, w) * scale - 1, y - 1], fill=col) if w else dr.rectangle([x + 1, y - scale + 1, x + 2, y - 2], fill=col)
    if scale >= 6:
        for k, s in d["spots"].items():
            x, y = int(s["x"] * scale), int(s["y"] * scale)
            dr.ellipse([x - 2, y - 2, x + 2, y + 2], fill=(255, 255, 255))
            dr.text((x + 4, y - 5), k, fill=(255, 255, 255), stroke_width=1, stroke_fill=(20, 10, 30))
    if box: im = im.crop([v * scale for v in box])
    return im


@functools.lru_cache(None)
def sheet(name, season):
    for n in ((f"{name}_{season}",) if name in SEASONAL else ()) + (name,):
        p = ASSETS / f"tiles/{n}.png"
        if p.exists(): return Image.open(p).convert("RGBA")
    raise FileNotFoundError(name)


def have_art():
    return (ASSETS / "tiles/deep.png").exists()


@functools.lru_cache(None)
def atlas():
    return Image.open(ASSETS / "atlas/objects.png").convert("RGBA"), json.loads((ASSETS / "atlas/objects.json").read_text())["frames"]


def true(id, box=None, season="summer", done=(), wallpaper="wall_plain", flooring="floor_plank"):
    d, g = load(id)
    x0, y0, x1, y1 = box or (0, 0, d["width"], d["height"])
    W, H = x1 - x0, y1 - y0
    pad = 5
    G = np.full((H + 2 * pad, W + 2 * pad), " ", "<U1")
    for y in range(H + 2 * pad):
        for x in range(W + 2 * pad):
            a, b = x0 + x - pad, y0 + y - pad
            if 0 <= a < d["width"] and 0 <= b < d["height"]: G[y, x] = g[b, a]
    im = Image.new("RGBA", (G.shape[1] * 16, G.shape[0] * 16), c("ink", 0))
    name = np.vectorize(NAMES.get)(G)
    wet = np.isin(G, list("DwhL"))
    rock = np.isin(G, ["C", "v"])
    rank = np.vectorize(lambda n: ORDER.index(n) if n in ORDER else -1)(name)
    for i, n in enumerate(ORDER):
        here = rank == i
        if not here.any(): continue
        if n == "floor":
            f = Image.open(ASSETS / f"tiles/flooring/{flooring}.png").convert("RGBA")
            for y, x in zip(*np.nonzero(here)): im.paste(f.crop(((x % 2) * 16, (y % 2) * 16, (x % 2) * 16 + 16, (y % 2) * 16 + 16)), (int(x) * 16, int(y) * 16))
            continue
        # Later dry terrains and cliffs count as inside, so only a layer's own upper edge shows.
        _dual(im, here | rock | ((rank > i) & ((~wet) | (n in LIQUID))), sheet(n, season), here)
        if n == ("water" if (G == "w").any() else "deep"):
            _dual(im, ~wet, sheet("foam", season), np.isin(G, ["D", "w"]))
        p = ASSETS / f"tiles/{n}_deco_{season}.png" if n in SEASONAL else ASSETS / f"tiles/{n}_deco.png"
        if p.exists():
            strip = Image.open(p).convert("RGBA")
            inside = here.copy()
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1): inside &= np.roll(here, (dy, dx), (0, 1))
            for y, x in zip(*np.nonzero(inside)):
                h = hash2(int(x) + x0, int(y) + y0)
                if h % 5 == 0: im.alpha_composite(strip.crop((h // 5 % 8 * 16, 0, h // 5 % 8 * 16 + 16, 16)), (int(x) * 16, int(y) * 16))
    if rock.any():
        _dual(im, rock, sheet("cliff", season), rock)
        face, v = Image.open(ASSETS / "tiles/cliff_face.png").convert("RGBA"), Image.open(ASSETS / "tiles/vines.png").convert("RGBA")
        for y, x in zip(*np.nonzero(rock[1:-2, 1:-1])):
            x, y = int(x) + 1, int(y) + 1
            low = G[y, x] == "C" and not rock[y + 1, x]
            high = G[y, x] == "C" and G[y + 1, x] == "C" and not rock[y + 2, x]
            if low or high:
                k = 0 if not rock[y, x - 1] else 2 if not rock[y, x + 1] else 1
                im.alpha_composite(face.crop((k * 16, 16 * low, k * 16 + 16, 16 * low + 16)), (x * 16, y * 16))
            if G[y, x] == "v":
                im.alpha_composite(face.crop((16, 0, 32, 16)), (x * 16, y * 16)); im.alpha_composite(v, (x * 16, y * 16))
    if (G == "W").any():
        w = Image.open(ASSETS / f"tiles/wallpaper/{wallpaper}.png").convert("RGBA")
        for y, x in zip(*np.nonzero(G == "W")):
            low = y + 1 < G.shape[0] and G[y + 1, x] != "W"
            im.paste(w.crop(((x % 2) * 16, 16 * low, (x % 2) * 16 + 16, 16 * low + 16)), (x * 16, y * 16))
    tex, frames = atlas() if (ASSETS / "atlas/objects.json").exists() else (None, {})
    if not frames:  # stand-ins until the atlas exists
        dr = ImageDraw.Draw(im)
        for o in d["objects"]:
            if o["kind"] not in SIZES: continue
            (w, h), l = SIZES[o["kind"]]["sprite"], SIZES[o["kind"]]["left"]
            px, py = (o["x"] - x0 + pad) * 16 - l, (o["y"] - y0 + pad + 1) * 16
            dr.rectangle([px, py - h, px + w, py], outline=c("ink", 1), fill=c("red", 1) if w > 60 and h > 60 else c("jungle", 1) if "tree" in o["kind"] else c("pink", 2))
    obs = [o for o in d["objects"] if ("if_project" not in o or o["if_project"] in done) and not ("unless_project" in o and o["unless_project"] in done)]
    flat = lambda o: "flat" in SIZES.get(o["kind"], {}).get("flags", ())
    for o in sorted(obs, key=lambda o: (not flat(o), o["y"], o["x"])):
        f = frames.get(f"{o['kind']}_{season}") or frames.get(o["kind"])
        if not f: continue
        px, py = (o["x"] - x0 + pad) * 16 - f.get("ox", 0), (o["y"] - y0 + pad + 1) * 16 - f.get("oy", 0)
        if px < -200 or py < -200 or px >= im.width or py >= im.height: continue
        s = tex.crop((f["x"], f["y"], f["x"] + f["w"], f["y"] + f["h"]))
        full = Image.new("RGBA", (max(1, f["w"]), max(1, f["h"])))
        full.paste(s)
        sx, sy = max(0, -px), max(0, -py)
        if sx < f["w"] and sy < f["h"]: im.alpha_composite(full, (max(0, px), max(0, py)), (sx, sy))
    return im.crop((pad * 16, pad * 16, (pad + W) * 16, (pad + H) * 16)).convert("RGB")


def hash2(x, y):
    h = (x * 374761393 + y * 668265263) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return h ^ (h >> 16)


def _dual(im, m, sh, need):
    corners = lambda a: a[:-1, :-1] + 2 * a[:-1, 1:] + 4 * a[1:, :-1] + 8 * a[1:, 1:]
    idx, want = corners(m.astype(int)), corners(need.astype(int))
    tiles = [sh.crop((i % 4 * 16, i // 4 * 16, i % 4 * 16 + 16, i // 4 * 16 + 16)) for i in range(16)]
    for y, x in zip(*np.nonzero(want)): im.alpha_composite(tiles[idx[y, x]], (int(x) * 16 + 8, int(y) * 16 + 8))


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda k, dflt: (lambda i: (a.pop(i), a.pop(i))[1])(a.index(k)) if k in a else dflt
    season, scale, done = opt("--season", "summer"), float(opt("--scale", 1)), opt("--done", "").split(",")
    block = "--blocks" in a and not a.remove("--blocks") or not have_art()
    box = tuple(int(v) for v in a[2:6]) or None
    out = blocks(a[0], box, int(scale) if scale > 1 else 4) if block else true(a[0], box, season, done)
    if not block and scale != 1: out = out.resize((int(out.width * scale), int(out.height * scale)), Image.LANCZOS if scale < 1 else Image.NEAREST)
    out.save(a[1])
