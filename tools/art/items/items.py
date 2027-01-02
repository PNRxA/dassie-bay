"""The `items` atlas: a 16x16 icon for every id in docs/IDS.md."""
import importlib
import json
import pathlib
import math
import re

import planned
from reg import I
from palette import RAMPS, c
from px import OUT, Px

DOC = pathlib.Path(__file__).resolve().parents[3] / "docs" / "IDS.md"
PARTS = ["nature", "life", "dig", "farm", "food", "wear", "sunken", "ranch", "below", "understory", "furnicon"]


def ids():
    t = DOC.read_text().split("## Items by kind")[1].split("\n## ")[0]
    out = {}
    for kind, body in re.findall(r"^\*\*(.+?)\*\*(.*)$", t, re.M):
        kind = kind.split(" (")[0]
        if kind == "crops":
            crops = re.findall(r"\b([a-z_]+)\b", body.split("): ")[1].replace("uses produce blueberry (seed blueberry_seeds)", ""))
            out["crops"] = [c for c in crops if c != "blueberry_bush"]
            out["seeds"] = [("blueberry" if c == "blueberry_bush" else c) + "_seeds" for c in crops]
        elif kind == "recipe_card":
            cards = json.loads((DOC.parents[1] / "content" / "items" / "recipe_card.json").read_text())
            out[kind] = [c["id"] for c in cards]
        elif kind == "tool":
            out["tool"] = [f"{a}_{i}" for a, n in re.findall(r"(\w+?)_1\.\.(?:\w+_)?(\d)", body) for i in range(1, int(n) + 1)]
        else:
            body = re.sub(r"\(.*?\)", "", body)
            out[kind] = re.findall(r"[a-z][a-z_0-9]*", body.lstrip(": "))
    return out


def from_img(im):
    """Nearest palette colours, for the few icons cut from tile textures."""
    pal = [(r, t, c(r, t)) for r in RAMPS for t in range(len(RAMPS[r]))]
    p = Px(*im.size)
    for y in range(im.height):
        for x in range(im.width):
            q = im.getpixel((x, y))
            if q[3]:
                p.dot(x, y, *min(pal, key=lambda e: sum((a - b) ** 2 for a, b in zip(e[2][:3], q)))[:2])
    return p


def shrink(src, w, h):
    """Scale a Px down by majority vote, without its outline (add a fresh one afterwards)."""
    body = {k: v for k, v in src.p.items()
            if v[2] < 255 or all((k[0] + a, k[1] + b) in src.p for a, b in ((0, 1), (1, 0), (-1, 0), (0, -1))) or v[:2] != OUT[v[0]]}
    if not body:
        body = src.p
    x0, x1 = min(k[0] for k in body), max(k[0] for k in body) + 1
    y0, y1 = min(k[1] for k in body), max(k[1] for k in body) + 1
    f = max((x1 - x0) / w, (y1 - y0) / h, 1)
    nw, nh = max(1, round((x1 - x0) / f)), max(1, round((y1 - y0) / f))
    out = Px(w, h)
    for j in range(nh):
        for i in range(nw):
            votes, cover, n = {}, 0, 0
            for sy in range(int(y0 + j * f), max(int(y0 + j * f) + 1, math.ceil(y0 + (j + 1) * f - .01))):
                for sx in range(int(x0 + i * f), max(int(x0 + i * f) + 1, math.ceil(x0 + (i + 1) * f - .01))):
                    n += 1
                    v = body.get((sx, sy))
                    if v:
                        cover += 1
                        votes[v] = votes.get(v, 0) + (1 if v[:2] != OUT[v[0]] else .6) + (.3 if v[1] >= 3 else 0)
            if cover * 2 >= n:
                out.p[i + (w - nw) // 2, j + (h - nh + 1) // 2] = max(votes, key=lambda k: (votes[k], k))
    return out


def card(target):
    """A recipe card: ribboned parchment with a small picture of the dish or object."""
    p = Px().rect(1, 1, 13, 13, "sand", 3).rect(1, 13, 13, 1, "sand", 1).rect(13, 1, 1, 13, "sand", 1).rect(1, 1, 13, 2, "red", 2)
    p.line(1, 1, 12, 1, "red", 3).dots([(3, 2), (6, 2), (9, 2), (11, 2)], "yellow", 3)
    pic = Px(11, 10).blit(shrink(target, 9, 8), 1, 1).outline()
    return p.outline().blit(pic, 2, 4)


def build(add):
    I.clear()
    for m in PARTS:
        importlib.import_module(m).build()
    for k in ids()["recipe_card"]:
        t = I[k.removeprefix("recipe_")]
        I[k] = card(t if isinstance(t, Px) else from_img(t))
    want = [i for v in ids().values() for i in v] + ["unknown"]
    want += [i for i in planned.ITEMS if i not in want]
    want += [i for i in planned.COMING if i in I and i not in want]
    assert len(want) == len(set(want)), sorted(x for x in want if want.count(x) > 1)
    miss, extra = [i for i in want if i not in I], [i for i in I if i not in want]
    assert not miss and not extra, f"IDS.md and the icons disagree: missing {miss}, extra {extra}"
    seen = {}
    for k in want:
        im = I[k].img() if isinstance(I[k], Px) else I[k]
        assert im.size == (16, 16), k
        assert im.tobytes() not in seen, (k, seen.get(im.tobytes()))
        seen[im.tobytes()] = k
        add(k, im)
