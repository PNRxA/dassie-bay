"""Buildings. fn(season, depleted) -> Cv or frames. Walls fill the footprint; roofs overhang 6 px each side."""
import math

import numpy as np

from lib import Cv, c, col, dark, mix, rng
from nature import FLOW, H, ROCK, baobab_body, branches, crown, finish, fol

D = {}


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


def T(*a):
    return [col(v) if not v.startswith("#") else H(v) for v in a]


# The client lights window glass at night by looking for the exact colours water1..4 (crates/client/src/world/paint.rs), so only
# glass may end up with them. Glass is painted in marker colours G; `glazed` turns G into water1..4 and nudges other water pixels.
G = [None] + [(*c("water", i)[:2], c("water", i)[2] - 1, 255) for i in range(1, 5)]


def glazed(fn):
    def f(s, d):
        out = fn(s, d)
        for t in out if isinstance(out, list) else [out]:
            old = t.a.copy()
            for i in range(1, 5):
                w = np.array(c("water", i), np.uint8)
                t.a[(old == w).all(-1)] = (w[0], w[1] + 1, w[2], 255)
                t.a[(old == np.array(G[i], np.uint8)).all(-1)] = w
        return out
    return f


# roof / wall tone sets, dark -> light
ROOF = {
    "teal": T("teal0", "#2a6d72", "teal1", "#459a90", "teal2"),
    "red": T("#7d3440", "#a5424a", "#c25552", "#d96f5f", "#ec9179"),
    "terracotta": T("#8b4636", "#b0593e", "#cd7348", "#e28f58", "#f2b077"),
    "purple": T("purple0", "#5a4180", "purple1", "#8463a9", "purple2"),
    "slate": T("#434459", "#575a72", "#6b708a", "#858ba0", "#a5abba"),
    "blue": T("water0", "#2f5e8a", "water1", "#4288ae", "water2"),
    "green": T("#2d5a4d", "#3c7355", "#4f8d5e", "#6aa868", "#8cc276"),
    "straw": T("#94683a", "#b98740", "#d5a64f", "#e9c468", "#f8df90"),
    "wood": T("wood0", "#63382f", "wood1", "#8b563f", "wood2"),
    "pink": T("#8f4a70", "#b8607f", "#d57f93", "#e99eaa", "#f7bfc2"),
    "yellow": T("#a87332", "#c48c38", "yellow1", "#ecc154", "yellow2"),
    "drab": T("#4a4558", "#5d5868", "#726c78", "#8a838b", "#a49c9f"),
}
WALL = {
    "cream": T("#b99a7c", "#dcc4a0", "#f0dfbf", "#fbf1d9"),
    "white": T("#a9a6b8", "#cdcbd4", "#e9e6e4", "#fffdf5"),
    "pink": T("#bd8580", "#e0aca0", "#f3cdbd", "#fde5d6"),
    "blue": T("#6f97ac", "#9cc0cd", "#c2dfe2", "#e2f3ef"),
    "yellow": T("#b98a4c", "#dcb569", "#f1d592", "#fbeabd"),
    "lilac": T("#8c7ba3", "#b5a4c5", "#d6c9de", "#eee6ee"),
    "wood": T("wood0", "wood1", "wood2", "wood3"),
    "stone": T("#716c80", "#97909c", "#b5adb1", "#d2cac6"),
    "log": T("#5b3a36", "#8b563f", "#b07a55", "#cf9d6f"),
    "drab": T("#6f6872", "#8d858a", "#a79e9e", "#c0b7b2"),
}


def shingles(t, m, tn, row=5, colw=6, style="round"):
    """Tile a roof mask with courses of shingles."""
    ys = np.nonzero(m.any(1))[0]
    if not len(ys):
        return
    y0, y1 = ys[0], ys[-1]
    t.put(m, tn[2])
    x, y = t.grid()
    if style == "thatch":
        t.put(m & (((x * 7 + (y // 6) * 3) % 5) < 1), tn[1]); t.put(m & (((x * 3 + (y // 5) * 4) % 7) < 2), tn[3])
        for k in range(y0 + 6, y1 + 1, 7):
            wav = np.round(np.sin(x * .8 + k) * .8)
            t.put(m & (y == k + wav), tn[1]); t.put(m & (y == k + 1 + wav), tn[4])
        return
    if style == "plank":
        t.put(m & (x % 7 == 0), tn[0]); t.put(m & (x % 7 == 1), tn[3])
        return
    if style == "wave":  # half-round tiles
        t.put(m & (x % 6 < 2), tn[3]); t.put(m & (x % 6 == 0), tn[4]); t.put(m & (x % 6 >= 4), tn[1]); t.put(m & (x % 6 == 5), tn[0])
        for k in range(y0 + 5, y1 + 1, 6):
            t.put(m & (y == k) & (x % 6 < 5), tn[1]); t.put(m & (y == k + 1) & (x % 6 < 4), tn[4])
        return
    r = 0
    for k in range(y0, y1 + 1, row):
        off = (r % 2) * (colw // 2)
        band = m & (y >= k) & (y < k + row)
        cell = ((x + off) // colw)
        inn = (x + off) % colw
        pick = (cell * 7 + r * 3) % 9
        t.put(band & (pick == 1), tn[3]); t.put(band & (pick == 5), mix(tn[2], tn[1], .6))
        t.put(band & (y == k), tn[3])
        t.put(band & (inn == colw - 1), tn[1])
        t.put(band & (y == k + row - 1), tn[1])
        if style == "round":
            t.put(band & (y == k + row - 1) & ((inn == 0) | (inn >= colw - 2)), tn[0]); t.put(band & (y == k + row - 2) & (inn == colw - 1), tn[0])
        r += 1


def snow_on(t, m, frac=.62, seed=0):
    """Blanket the upper part of a roof mask."""
    for x in range(t.w):
        ys = np.nonzero(m[:, x])[0]
        if len(ys) < 3:
            continue
        a, b = ys[0], ys[-1]
        k = (b - a + 1) * frac + math.sin(x * .33 + seed) * 1.3 + math.sin(x * .13 + seed * 2) * 1.4
        n = int(max(3, min(b - a + 1, k)))
        for y in range(a, a + n):
            if m[y, x]:
                t.a[y, x] = col("white3") if y < a + n - 2 else col("ice2") if y < a + n - 1 else col("ice1")


def eave(t, x0, x1, y, trim, season, shade=3, snow=True):
    """Fascia board under a roof edge plus the shadow it casts on the wall."""
    t.shade(t.m_rect(x0 + 5, y + 2, x1 - x0 - 10, shade) & t.on(), 1)
    t.rect(x0, y, x1 - x0, 2, trim[3]); t.rect(x0, y + 1, x1 - x0, 1, trim[1])
    if season == "winter" and snow:
        for x in range(x0 + 3, x1 - 3, 7):
            ln = 2 + (x * 5) % 4
            t.rect(x, y + 2, 1, ln, "ice2"); t.px(x + 1, y + 2, "ice3")


def hip(t, x0, x1, y0, y1, inset, tn, trim, season, style="round", ridge=True, seed=1):
    m = t.m_poly([(x0 + inset, y0), (x1 - inset, y0), (x1, y1), (x0, y1)])
    shingles(t, m, tn, style=style)
    x, y = t.grid()
    # dark right slope edge, lit left edge
    t.put(m & ~np.roll(m, 1, 1), tn[4]); t.put(m & ~np.roll(m, -1, 1), tn[0])
    if ridge:
        t.rect(x0 + inset, y0, x1 - x0 - 2 * inset, 3, tn[3]); t.rect(x0 + inset, y0, x1 - x0 - 2 * inset, 1, tn[4]); t.rect(x0 + inset, y0 + 3, x1 - x0 - 2 * inset, 1, tn[0])
    if season == "winter":
        snow_on(t, m, .6, seed)
    eave(t, x0, x1, y1, trim, season)
    return m


def gable(t, cx, half, y0, y1, tn, trim, season, wall=None, thick=6):
    """Front gable: triangular facade framed by two roof slopes."""
    if wall:
        t.put(t.m_poly([(cx, y0 + 4), (cx + half, y1 + 2), (cx - half, y1 + 2)]), wall[2])
    out = t.m_poly([(cx, y0), (cx + half, y1), (cx + half - 1, y1 + 3), (cx - half + 1, y1 + 3), (cx - half, y1)])
    inn = t.m_poly([(cx, y0 + thick + 2), (cx + half - thick - 1, y1 + 4), (cx - half + thick + 1, y1 + 4)])
    m = out & ~inn
    t.shade(inn & np.roll(np.roll(~inn, 3, 0), 0, 1) & t.on(), 1)
    x, y = t.grid()
    t.put(m & (x < cx), tn[3]); t.put(m & (x >= cx), tn[1])
    slope = (y1 - y0) / half
    d = np.where(x < cx, x - cx, cx - x)
    t.put(m & (np.floor(x) % 5 == 0), tn[2])
    edge_ = m & (np.roll(inn, 1, 0) | np.roll(inn, -1, 0) | np.roll(inn, 1, 1) | np.roll(inn, -1, 1))
    t.put(edge_, trim[3]); t.put(edge_ & (x > cx), trim[2])
    if season == "winter":
        top = m & (y < y0 + (np.abs(x - cx) * slope) + thick * .55 + np.sin(x * .7) * .8)
        t.put(top, "white3"); t.put(top & ~np.roll(top, -1, 0), "ice2")
    return m


def wall(t, x, y, w, h, tn, style="plaster", seed=0):
    t.rect(x, y, w, h, tn[2])
    r = rng("wall", seed, x, y)
    if style == "plaster":
        t.rect(x, y, 2, h, tn[3]); t.rect(x + w - 3, y, 3, h, tn[1])
        for i in range(w * h // 260):
            a, b = x + 4 + r.randrange(max(1, w - 10)), y + 3 + r.randrange(max(1, h - 6))
            t.rect(a, b, 4, 1, tn[1]); t.rect(a + 1, b + 1, 3, 1, tn[1])
    elif style == "plank":
        for i in range(0, h, 5):
            t.rect(x, y + i, w, 1, tn[3]); t.rect(x, y + i + 4, w, 1, tn[1])
            for k in range(3):
                a = x + (i * 13 + k * 31 + 9) % max(1, w - 3)
                t.rect(a, y + i, 1, 4, tn[1])
        t.rect(x + w - 3, y, 3, h, tn[1])
    elif style == "vplank":
        for i in range(0, w, 6):
            t.rect(x + i, y, 1, h, tn[1]); t.rect(x + i + 1, y, 1, h, tn[3])
        t.rect(x + w - 2, y, 2, h, tn[1])
    elif style == "log":
        for i in range(0, h, 6):
            t.rect(x, y + i, w, 1, tn[2]); t.rect(x, y + i + 1, w, 2, tn[3]); t.rect(x, y + i + 4, w, 1, tn[1]); t.rect(x, y + i + 5, w, 1, tn[0])
    elif style == "stone":
        t.rect(x, y, w, h, tn[1])
        j = 0
        for b in range(y, y + h, 6):
            a = x - (j % 2) * 5
            while a < x + w:
                bw = 8 + (a * 3 + j * 5) % 5
                l, rr = max(a, x), min(a + bw - 1, x + w)
                if rr > l:
                    hh = min(5, y + h - b)
                    t.rect(l, b, rr - l, hh, tn[2] if (a + j) % 4 else mix(tn[2], tn[1], .5)); t.rect(l, b, max(1, rr - l - 1), 1, tn[3])
                a += bw
            j += 1


def foundation(t, x, y, w, h=4, tn=None):
    tn = tn or WALL["stone"]
    t.rect(x, y, w, h, tn[1]); t.rect(x, y, w, 1, tn[3])
    for i in range(0, w, 7):
        t.rect(x + i, y + 1, 1, h - 1, tn[0])
        t.rect(x + i + 2, y + 1, 3, 1, tn[2])


def window(t, x, y, w, h, frame=None, glass="day", arch=False, cross=True, curtain=None, sill=True, box=None, season="summer", board=False):
    fr = frame or T("wood0", "wood1", "wood2", "wood3")
    m = t.m_rect(x, y, w, h)
    if arch:
        m = t.m_rect(x, y + w // 2, w, h - w // 2) | (t.m_ell(x + w / 2 - .5, y + w / 2 - .3, w / 2, w / 2 + .3) & t.m_rect(x, y, w, w))
    inner = m & np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1)
    t.put(m, fr[2]); t.put(m & ~np.roll(m, 1, 0), fr[3]); t.put(m & ~np.roll(m, -1, 1), fr[1])
    g = {"day": G[1:], "dark": T("#241f33", "ink0", "ink1", "ink2")}[glass]
    t.put(inner, g[2])
    X, Y = t.grid()
    t.put(inner & ((X - x) + (Y - y) < (w + h) * .38), g[3]); t.put(inner & ((X - x) + (Y - y) > (w + h) * .72), g[1])
    t.put(inner & (Y == y + 1 + (0 if not arch else 0)), g[1])
    if curtain and not board:
        cc = col(curtain)
        for i in range(1, h - 1):
            k = max(1, round((w * .3) * (1 - i / h * .8)))
            t.put(inner & (Y == y + i) & ((X < x + 1 + k)), cc); t.put(inner & (Y == y + i) & (X >= x + w - 1 - k), dark(cc))
    if cross:
        t.put(inner & (X == x + w // 2), fr[2])
        if h > 9:
            t.put(inner & (Y == y + h // 2), fr[2])
    if board:
        for k, (dy, sl) in enumerate(((h * .25, .25), (h * .62, -.2))):
            for i in range(-2, w + 2):
                yy = round(y + dy + (i - w / 2) * sl)
                t.rect(x + i, yy, 1, 3, "wood2"); t.px(x + i, yy, "wood3"); t.px(x + i, yy + 3, "wood0")
            t.px(x, round(y + dy - w / 2 * sl) + 1, "ink1"); t.px(x + w - 1, round(y + dy + w / 2 * sl) + 1, "ink1")
    if sill:
        t.rect(x - 1, y + h, w + 2, 2, fr[3]); t.rect(x - 1, y + h + 1, w + 2, 1, fr[1]); t.shade(t.m_rect(x, y + h + 2, w + 1, 1), 1)
    if season == "winter" and sill:
        t.rect(x - 1, y + h - 1, w + 2, 1, "white3"); t.px(x + w // 2, y + h - 2, "white3")
    if box:
        flowerbox(t, x - 1, y + h, w + 2, season, box)


def flowerbox(t, x, y, w, season="summer", ramp="wood"):
    t.rect(x, y + 1, w, 4, f"{ramp}2"); t.rect(x, y + 1, w, 1, f"{ramp}3"); t.rect(x, y + 4, w, 1, f"{ramp}1")
    f = fol("oak", season if season != "winter" else "summer")
    for i in range(w):
        t.px(x + i, y, f[2 if i % 3 else 1]); t.px(x + i, y - 1, f[3]) if i % 2 else None
    if season == "winter":
        for i in range(w):
            t.px(x + i, y - (i % 3 == 0), "white3")
        return
    for k, i in enumerate(range(1, w - 1, 3)):
        p, hh = FLOW[season][k % 3]
        t.rect(x + i, y - 2 + k % 2, 2, 2, p); t.px(x + i, y - 2 + k % 2, hh)


def door(t, cx, y1, w, h, tn, arch=True, glass=True, step=True, trim=None, knob="yellow2"):
    x, y = cx - w // 2, y1 - h
    trim = trim or T("wood0", "wood1", "wood2", "wood3")
    m = t.m_rect(x - 2, y - 2, w + 4, h + 2)
    d = t.m_rect(x, y, w, h)
    if arch:
        m = t.m_rect(x - 2, y + w // 2, w + 4, h - w // 2) | (t.m_ell(cx - .5, y + w / 2 - .5, w / 2 + 2, w / 2 + 2) & t.m_rect(0, 0, t.w, y + w // 2))
        d = t.m_rect(x, y + w // 2, w, h - w // 2) | (t.m_ell(cx - .5, y + w / 2 - .5, w / 2, w / 2) & t.m_rect(0, 0, t.w, y + w // 2))
    X, Y = t.grid()
    t.put(m, trim[2]); t.put(m & ~np.roll(m, 1, 0), trim[3]); t.put(m & (X < x - 1), trim[3]); t.put(m & (X > x + w), trim[1])
    t.put(d, tn[2]); t.put(d & ((X - x) % 5 == 4), tn[1]); t.put(d & (X == x), tn[3]); t.put(d & (X == x + w - 1), tn[1])
    t.put(d & ~np.roll(d, 1, 0), tn[0])
    if glass:
        gx, gy = cx - 4, y + round(h * .2)
        t.rect(gx, gy, 8, 7, tn[0]); t.rect(gx + 1, gy - 1, 6, 1, tn[0]); t.rect(gx + 1, gy + 1, 6, 5, G[2]); t.rect(gx + 2, gy, 4, 1, G[2])
        t.rect(gx + 1, gy + 1, 2, 2, G[4]); t.rect(gx + 2, gy, 1, 1, G[4]); t.rect(cx - 1, gy, 1, 6, tn[1]); t.rect(gx + 1, gy + 3, 6, 1, tn[1])
    t.rect(x + w - 4, y + int(h * .62), 2, 2, knob); t.px(x + w - 3, y + int(h * .62) + 1, dark(col(knob)))
    if step:
        t.rect(cx - w // 2 - 3, y1, w + 6, 3, WALL["stone"][2]); t.rect(cx - w // 2 - 3, y1, w + 6, 1, WALL["stone"][3]); t.rect(cx - w // 2 - 3, y1 + 2, w + 6, 1, WALL["stone"][1])


def awning(t, x, y, w, h, a, b, season="summer"):
    a, b = col(a), col(b)
    n = max(2, round(w / 7))
    for i in range(w):
        k = min(n - 1, i * n // w)
        cc = a if k % 2 == 0 else b
        first = i == 0 or (i - 1) * n // w != k
        last = i == w - 1 or (i + 1) * n // w != k
        flare = 0
        t.rect(x + i, y, 1, h, cc); t.rect(x + i, y + h - 3, 1, 1, dark(cc))
        t.rect(x + i, y + h - 2, 1, 2 if first or last else 3, cc); t.px(x + i, y + h - 1 + (0 if first or last else 1), dark(cc))
    t.rect(x, y, w, 1, mix(a, c("white", 3), .5))
    t.shade(t.m_rect(x + 1, y + h + 2, w - 1, 2) & t.on(), 1)
    if season == "winter":
        for i in range(w):
            t.rect(x + i, y - 1, 1, 3 + (1 if (i // 3) % 2 else 0), "white3"); t.px(x + i, y + 2 + (1 if (i // 3) % 2 else 0), "ice2")


def chimney(t, x, y, w, h, season, tn=None, smoke=True):
    tn = tn or T("#7a4a44", "#a3635a", "#bf7f6d", "#d9a187")
    wall(t, x, y, w, h, tn, "stone", 3)
    t.rect(x - 1, y - 1, w + 2, 3, tn[1]); t.rect(x - 1, y - 1, w + 2, 1, tn[3])
    t.rect(x + 1, y - 2, w - 2, 1, "ink0")
    if season == "winter":
        t.rect(x - 1, y - 2, w + 2, 2, "white3")


def puff(t, pts, alpha=170):
    """Steam/smoke puffs behind nothing: composited after outlining."""
    for x, y, r in pts:
        m = t.m_ell(x, y, r, r * .85) & (t.a[..., 3] == 0)
        t.a[m] = c("white", 3, alpha)
        m = t.m_ell(x + r * .3, y + r * .4, r * .7, r * .45) & (t.a[..., 3] == alpha)
        t.a[m] = c("white", 1, alpha)


def bunting(t, x0, x1, y, sag=4, cols=("red2", "yellow2", "teal2", "pink2")):
    for x in range(x0, x1):
        u = (x - x0) / (x1 - x0)
        yy = round(y + 4 * sag * u * (1 - u))
        t.px(x, yy, "white1")
        k = (x - x0) % 7
        if 1 <= k <= 5:
            hh = [2, 3, 5, 3, 2][k - 1]
            cc = col(cols[((x - x0) // 7) % len(cols)])
            t.rect(x, yy + 1, 1, hh, cc); t.px(x, yy + hh, dark(cc))


def lantern(t, x, y):
    t.px(x + 1, y - 1, "wood0"); t.rect(x, y, 3, 1, "wood1"); t.rect(x, y + 1, 3, 3, "yellow2"); t.px(x + 1, y + 1, "yellow3"); t.rect(x, y + 4, 3, 1, "wood1")


def ivy(t, pts, season):
    """Creeper hanging down from each point."""
    f = fol("oak", season if season != "winter" else "summer")
    for x, y, r in pts:
        for k in range(3):
            for i in range(r * 3 - abs(k - 1) * 4):
                xx = x - 3 + k * 3 + round(math.sin(i * .7 + k) * .8)
                t.px(xx, y - 3 + i, f[0])
                if i % 3 != 2:
                    t.rect(xx + (1 if i % 2 else -1), y - 3 + i, 2, 1, f[2] if (i + k) % 3 else f[3]); t.px(xx, y - 2 + i, f[1])


def bush_at(t, x, y, season, r=5, flowers=True):
    f = fol("oak", season if season != "winter" else "summer")
    t.leaves(x, y, r, r * .75, f, f"b{x}{y}", 1.6, 2.1, .2)
    if season == "winter":
        for i in range(-int(r * .7), int(r * .7) + 1):
            t.rect(x + i, round(y - r * .75 * math.sqrt(max(0, 1 - (i / r) ** 2)) - 1), 1, 2, "white3")
    elif flowers:
        for k, (a, b) in enumerate(((-2, -1), (2, 0), (0, 2))):
            t.px(x + a, y + b, FLOW[season][k][0]); t.px(x + a + 1, y + b, FLOW[season][k][0])


def crack(t, x, y, pts, colr="ink1"):
    for a, b in pts:
        t.px(x + a, y + b, colr)


def done(t, x0, x1, season, cap=None):
    """Outline, extra snow, and a wide contact shadow along the foot."""
    t.outline()
    h = t.h
    m = t.m_rect(x0 - 2, h - 3, x1 - x0 + 6, 2) & (t.a[..., 3] == 0)
    t.a[m] = c("ink", 0, 70)
    return t


# ------------------------------------------------------------------ village shops

@obj("house_general_store")
def store(s, d):
    t = Cv(108, 100)
    X0, X1 = 6, 102
    chimney(t, 84, 14, 11, 20, s)
    wall(t, X0 + 2, 50, 92, 45, WALL["cream"])
    foundation(t, X0 + 2, 92, 92, 5)
    hip(t, 1, 107, 20, 54, 14, ROOF["teal"], WALL["wood"], s)
    # corner posts
    for x in (X0 + 2, X1 - 6):
        t.rect(x, 56, 4, 37, "wood2"); t.rect(x, 56, 1, 37, "wood3"); t.rect(x + 3, 56, 1, 37, "wood1")
    # shop window full of goods
    t.rect(14, 67, 48, 22, "wood1"); t.rect(15, 68, 46, 20, "#" and H("#6b4a52")); t.rect(15, 78, 46, 1, "wood3"); t.rect(15, 87, 46, 1, "wood3")
    goods = [("red2", "red3"), ("orange2", "orange3"), ("teal2", "teal3"), ("yellow2", "yellow3"), ("purple2", "purple3"), ("pink2", "pink3")]
    for i in range(8):
        a, b = goods[i % 6]
        x = 17 + i * 5 + i // 2
        if i % 3 == 0:
            t.rect(x, 73, 4, 5, a); t.rect(x, 73, 1, 5, b); t.rect(x + 1, 72, 2, 1, "sand2")
        elif i % 3 == 1:
            t.ell(x + 1.5, 76, 2, 2, a); t.px(x + 1, 75, b)
        else:
            t.rect(x, 74, 4, 4, a); t.rect(x, 74, 4, 1, b)
        a, b = goods[(i + 3) % 6]
        if i % 2:
            t.rect(x, 82, 4, 5, a); t.rect(x, 82, 4, 1, b); t.px(x + 1, 84, b)
        else:
            t.ell(x + 1.5, 85, 2.2, 2.2, a); t.px(x + 1, 84, b)
    awning(t, 11, 57, 54, 11, "teal2", "white3", s)
    # produce crates in front
    for x, a, b in ((13, "orange2", "orange3"), (28, "red2", "red3"), (43, "grass2", "grass3")):
        t.rect(x, 90, 14, 7, "wood2"); t.rect(x, 90, 14, 1, "wood3"); t.rect(x, 93, 14, 1, "wood1"); t.rect(x + 13, 90, 1, 7, "wood1")
        for i in range(4):
            t.ell(x + 2 + i * 3, 89, 1.6, 1.6, a); t.px(x + 2 + i * 3, 88, b)
    door(t, 78, 94, 14, 24, ROOF["red"])
    lantern(t, 90, 73)
    # big hanging sign: a carrot and a shiny pebble
    t.rect(30, 26, 46, 22, "wood1"); t.rect(31, 27, 44, 20, "wood4"); t.rect(31, 27, 44, 2, "sand3"); t.rect(31, 45, 44, 2, "wood3")
    t.rect(29, 25, 3, 24, "wood2"); t.rect(74, 25, 3, 24, "wood1")
    t.art(34, 29, ["..............g..g.", ".............gg.gg.", ".........ooooGggg.g", ".....oolllooooGgggg", "..oolllooooodooGgg.", ".oolooodoooooooG...",
                   "ooooooooooodooo....", ".dooodooooooood....", "..dddoooodoodd.....", ".....ddddddd......."], dict(o="orange2", l="orange3", d="orange1", g="grass2", G="grass1"))
    t.ball(64, 38, 7.4, 6.4, "water", T("water1", "water2", "water3", "water4")); t.pts([(60, 35), (61, 34), (61, 35)], "white3")
    t.pts([(71, 31), (72, 31), (71, 30), (71, 32), (70, 31)], "yellow2")
    bush_at(t, 100, 92, s); 
    return done(t, 6, 102, s)


@obj("house_bakery")
def bakery(s, d):
    t = Cv(108, 104)
    chimney(t, 14, 12, 14, 26, s)
    wall(t, 8, 54, 92, 45, WALL["yellow"])
    for x in range(8, 100, 1):
        if 96 <= 0:
            pass
    foundation(t, 8, 96, 92, 5, WALL["log"])
    hip(t, 1, 107, 28, 58, 12, ROOF["terracotta"], WALL["cream"], s, "wave")
    # window with loaves
    t.rect(46, 69, 48, 24, "wood1"); t.rect(47, 70, 46, 22, H("#8a5a4a")); t.rect(47, 80, 46, 2, "wood3"); t.rect(47, 91, 46, 1, "wood3")
    for x, y in ((49, 75), (60, 75), (72, 75), (83, 75)):
        t.ell(x + 3.5, y + 2, 4.6, 3, "orange1"); t.ell(x + 3.2, y + 1.4, 4, 2.2, "orange2"); t.pts([(x + 1, y + 1), (x + 4, y + 1), (x + 6, y + 1), (x + 2, y), (x + 5, y)], "yellow3")
    for x, a, b in ((49, "pink2", "pink3"), (59, "brown1", "brown3"), (69, "red2", "white3"), (80, "yellow2", "white3")):
        t.rect(x, 86, 8, 5, a); t.rect(x, 85, 8, 2, b); t.px(x + 3, 84, "red2"); t.px(x + 4, 84, "red2"); t.rect(x, 90, 8, 1, dark(col(a)))
    awning(t, 43, 60, 54, 11, "pink2", "white3", s)
    door(t, 30, 98, 14, 24, ROOF["wood"], trim=WALL["cream"])
    lantern(t, 12, 78)
    # the bread: a loaf as long as a T. rex is dramatic
    tn = T("#8f4a2e", "#c2733a", "#e09a4c", "#f3bf6f", "#fde0a0")
    t.rect(38, 28, 4, 10, "wood1"); t.rect(82, 28, 4, 10, "wood1")
    b = Cv(108, 104)
    b.put(b.m_ell(62, 21, 35, 13), tn[0]); b.put(b.m_ell(62, 19.6, 34.5, 12), tn[1]); b.put(b.m_ell(60, 18, 32, 10), tn[2]); b.put(b.m_ell(57, 15, 27, 6.6), tn[3])
    for i, x in enumerate((38, 50, 62, 74)):
        b.curve([(x, 27 - (1 if i in (0, 3) else 0)), (x + 3, 17), (x + 11, 11 + (i == 3) * 2)], tn[4], 4); b.curve([(x + 2, 28), (x + 6, 18), (x + 13, 12 + (i == 3) * 2)], tn[1], 1)
    if s == "winter":
        b.snowcap(3, minrun=5)
    b.outline(); t.blit(b, 0, 0)
    bush_at(t, 101, 97, s); bush_at(t, 7, 97, s, 4)
    t = done(t, 6, 102, s)
    puff(t, [(22, 5, 4), (28, 2, 3), (18, 8, 2.4)])
    return t


@obj("house_tailor")
def tailor(s, d):
    t = Cv(92, 100)
    wall(t, 8, 50, 76, 45, WALL["lilac"])
    foundation(t, 8, 92, 76, 5)
    hip(t, 1, 91, 26, 56, 12, ROOF["purple"], WALL["white"], s)
    # front gable with a giant button
    wall(t, 26, 44, 40, 20, WALL["lilac"])
    gable(t, 46, 30, 12, 46, ROOF["purple"], WALL["white"], s, WALL["lilac"])
    b = Cv(92, 100)
    b.ball(46, 36, 9, 9, "pink", T("pink1", "#d57f93", "pink2", "pink3")); 
    b.put(b.m_ell(46, 36, 6.6, 6.6), "pink1"); b.put(b.m_ell(46.4, 36.6, 6, 6), "pink2")
    for x, y in ((42, 32), (47, 32), (42, 37), (47, 37)):
        b.rect(x, y, 3, 3, "pink0"); b.px(x + 2, y + 2, "pink3")
    b.outline(); t.blit(b, 0, 0)
    # needle and thread sweeping across the sign
    b = Cv(92, 100)
    b.line(60, 58, 68, 26, "white2", 2); b.line(60, 57, 67, 26, "white3"); b.px(67, 28, "ink1"); b.px(68, 27, "ink1")
    b.outline(color="ink1"); t.blit(b, 0, 0)
    t.curve([(68, 28), (84, 34), (74, 44)], "red2"); t.curve([(74, 44), (66, 52), (78, 52)], "red2")
    door(t, 46, 94, 14, 24, ROOF["teal"], trim=WALL["white"])
    # display windows: a dress form and rolls of cloth
    for x in (13, 63):
        t.rect(x, 66, 18, 22, WALL["white"][3]); t.rect(x + 1, 67, 16, 20, H("#7d6b98")); t.rect(x + 1, 67, 16, 2, H("#5e4d7d")); t.rect(x - 1, 88, 20, 2, WALL["white"][2])
    t.rect(21, 82, 2, 5, "wood1"); t.rect(18, 86, 8, 1, "wood1")
    t.poly([(19, 72), (25, 72), (24, 76), (28, 83), (16, 83), (20, 76)], "yellow2"); t.rect(20, 76, 4, 1, "red2"); t.line(19, 73, 18, 82, "yellow3"); t.rect(21, 70, 2, 2, "sand2")
    for i, a in enumerate(("red", "teal", "orange", "pink", "yellow")):
        t.rect(65 + i * 3, 72 + i % 2 * 2, 3, 15 - i % 2 * 2, f"{a}2"); t.rect(65 + i * 3, 72 + i % 2 * 2, 1, 15 - i % 2 * 2, f"{a}3" if a != "red" else "red3"); t.rect(65 + i * 3, 72 + i % 2 * 2, 3, 1, "sand3")
    awning(t, 10, 60, 24, 7, "purple2", "white3", s); awning(t, 60, 60, 24, 7, "purple2", "white3", s)
    bush_at(t, 6, 93, s, 4); bush_at(t, 86, 93, s, 4)
    return done(t, 6, 86, s)


@obj("house_workshop")
def workshop(s, d):
    t = Cv(124, 100)
    chimney(t, 95, 8, 15, 28, s, WALL["stone"])
    wall(t, 8, 52, 108, 43, WALL["stone"], "stone")
    foundation(t, 8, 92, 108, 5)
    # stegosaurus plates along the ridge
    p = Cv(124, 100)
    for i, x in enumerate((18, 30, 43, 57, 71, 84)):
        hh = [8, 11, 14, 14, 11, 8][i]
        p.poly([(x - 6, 26), (x - 4, 26 - hh * .6), (x, 26 - hh), (x + 5, 26 - hh * .55), (x + 6, 26)], ROOF["terracotta"][2])
        p.poly([(x - 6, 26), (x - 4, 26 - hh * .6), (x, 26 - hh), (x, 26)], ROOF["terracotta"][3]); p.line(x - 4, 26 - hh * .6, x, 26 - hh + 1, ROOF["terracotta"][4])
    if s == "winter":
        p.snowcap(2, minrun=3, wob=0)
    p.outline(); t.blit(p, 0, 0)
    hip(t, 1, 123, 24, 56, 10, ROOF["slate"], WALL["wood"], s)
    # timber frame on the left half
    wall(t, 11, 58, 54, 34, WALL["cream"])
    for x in (8, 34 - 1, 62):
        t.rect(x, 58, 4, 34, "wood1"); t.rect(x, 58, 1, 34, "wood2")
    t.rect(8, 58, 58, 3, "wood1"); t.rect(8, 58, 58, 1, "wood2")
    window(t, 16, 68, 13, 13, curtain="orange2", season=s)
    door(t, 46, 94, 14, 24, ROOF["wood"], arch=False, trim=WALL["stone"])
    t.rect(40, 76, 12, 1, "ink1"); t.rect(40, 87, 12, 1, "ink1")
    # open forge
    t.rect(70, 60, 43, 33, "wood0"); t.rect(73, 63, 37, 30, H("#38293a"))
    t.rect(70, 60, 43, 3, "wood2"); t.rect(70, 60, 43, 1, "wood3"); t.rect(70, 60, 3, 33, "wood2"); t.rect(110, 60, 3, 33, "wood1")
    t.rect(92, 74, 18, 19, WALL["stone"][1]); t.rect(92, 74, 18, 1, WALL["stone"][3]); t.put(t.m_ell(100.5, 88, 6.6, 8) & t.m_rect(0, 0, 124, 92), "red0"); t.put(t.m_ell(100.5, 89, 5.6, 6.6) & t.m_rect(0, 0, 124, 92), "orange1")
    t.put(t.m_ell(100.5, 91, 4.4, 5) & t.m_rect(0, 0, 124, 92), "orange2"); t.put(t.m_ell(100.5, 92, 2.6, 3.6) & t.m_rect(0, 0, 124, 92), "yellow3"); t.rect(94, 92, 14, 1, WALL["stone"][0])
    t.rect(77, 85, 12, 3, "ink3"); t.rect(75, 85, 4, 2, "ink3"); t.rect(77, 85, 12, 1, "white1"); t.rect(80, 88, 6, 2, "ink2"); t.rect(78, 90, 10, 3, "ink2"); t.rect(78, 90, 10, 1, "ink3")  # anvil
    for x, a in ((77, 6), (82, 8), (87, 5)):  # hanging tools
        t.rect(x, 65, 1, a, "wood3"); t.rect(x - 1, 65 + a, 3, 2, "ink3"); t.px(x - 1, 65 + a, "white1")
    # sign: crossed hammer and pick
    b = Cv(124, 100)
    b.ball(46, 40, 12, 11, "wood", T("wood1", "wood2", "wood3", "wood4")); b.put(b.m_ell(46, 40, 9.6, 8.8), "sand2"); b.put(b.m_ell(46.4, 40.7, 9, 8), "sand3")
    b.line(43, 46, 49, 37, "wood1", 2); b.poly([(44, 33), (47, 31), (55, 36), (53, 40)], "ink2"); b.line(44, 33, 53, 37, "ink3"); b.line(46, 32, 54, 36, "white1")
    b.rect(39, 44, 3, 1, "orange2"); b.rect(37, 37, 3, 1, "orange2"); b.pts([(40, 41), (41, 40), (39, 34), (40, 35)], "orange2")
    b.outline(); t.blit(b, 0, 0)
    t.rect(112, 88, 9, 8, "wood2"); t.rect(112, 88, 9, 1, "wood3"); t.rect(112, 92, 9, 1, "wood0")
    t = done(t, 6, 118, s)
    puff(t, [(102, 3, 3), (108, 1, 2.4)])
    return t


def dino_skull(t, x, y):
    """Tyrannosaur skull in profile, jaws open, looking right. (x, y) = centre."""
    a, b, d, e = T("#b89a72", "sand1", "sand2", "sand3")
    s = Cv(t.w, t.h)
    jaw = [(x - 17, y + 6), (x - 8, y + 9), (x + 6, y + 13), (x + 21, y + 11), (x + 23, y + 14), (x + 18, y + 18), (x + 2, y + 18), (x - 12, y + 14), (x - 19, y + 10)]
    s.poly(jaw, d); s.line(x - 12, y + 14, x + 2, y + 18, b); s.line(x + 2, y + 17, x + 18, y + 17, b)
    top = [(x - 24, y - 4), (x - 20, y - 12), (x - 9, y - 16), (x + 3, y - 14), (x + 16, y - 11), (x + 25, y - 5), (x + 26, y + 2), (x + 22, y + 5), (x + 4, y + 5), (x - 8, y + 4), (x - 14, y + 8), (x - 20, y + 9), (x - 25, y + 3)]
    m = s.m_poly(top)
    s.put(m, d); X, Y = s.grid()
    s.put(m & (Y < y - 7 + (X - x) * .22), e); s.put(m & ~np.roll(m, -2, 0), b)
    s.ell(x - 6, y - 5, 5, 5, a); s.ell(x - 5.6, y - 4.6, 4.2, 4.2, "ink0"); s.rect(x - 5, y - 6, 2, 2, "white3")
    s.poly([(x + 3, y - 6), (x + 10, y - 5), (x + 7, y + 1), (x + 2, y)], "brown0"); s.ell(x + 19, y - 4, 2.4, 1.8, "brown0"); s.ell(x - 17, y - 2, 3, 4, "brown0")
    for i in range(6):
        xx = x + 1 + i * 4
        s.poly([(xx, y + 4), (xx + 4, y + 4), (xx + 2, y + 9 - i % 2 * 2)], "white3")
    for i in range(4):
        s.poly([(x + 5 + i * 4, y + 13), (x + 8 + i * 4, y + 13), (x + 6.5 + i * 4, y + 9 + i % 2)], "white3")
    s.outline()
    t.blit(s, 0, 0)


@obj("house_museum")
def museum(s, d):
    t = Cv(156, 136)
    st = WALL["white"]
    # wings
    wall(t, 8, 70, 140, 58, st, "stone")
    foundation(t, 8, 125, 140, 7)
    hip(t, 1, 155, 48, 74, 14, ROOF["blue"], WALL["stone"], s)
    # central block with pediment
    wall(t, 42, 58, 72, 66, st)
    t.rect(38, 56, 80, 4, st[3]); t.rect(38, 59, 80, 2, st[1])
    ped = t.m_poly([(78, 26), (120, 56), (36, 56)])
    t.put(ped, st[2]); inn = t.m_poly([(78, 33), (110, 54), (46, 54)]); t.put(inn, WALL["blue"][1])
    X, Y = t.grid()
    t.put(ped & ~inn & (X < 78), st[3]); t.put(ped & ~inn & (Y > 53), st[3])
    if s == "winter":
        top = ped & (Y < 26 + np.abs(X - 78) * .714 + 4 + np.sin(X * .6)); t.put(top, "white3"); t.put(top & ~np.roll(top, -1, 0), "ice2")
    # ammonite medallion
    b = Cv(156, 136)
    b.ball(78, 45, 7.6, 7, "sand", T("sand0", "sand1", "sand2", "sand3"))
    for i in range(60):
        a = i / 60 * math.tau * 2.2
        r = 6.4 * (1 - i / 60 * .92)
        b.px(round(78 + math.cos(a) * r), round(45 + math.sin(a) * r), "sand0")
    b.outline(); t.blit(b, 0, 0)
    # flag of the museum on the peak
    t.rect(77, 10, 2, 17, "wood1"); t.rect(77, 9, 2, 1, "yellow2"); t.poly([(79, 11), (92, 13), (89, 16), (92, 20), (79, 20)], "purple2"); t.rect(79, 11, 9, 1, "purple3"); t.pts([(83, 15), (84, 15), (83, 16), (84, 16), (82, 14), (85, 14)], "white3")
    door(t, 78, 125, 18, 26, ROOF["wood"], trim=WALL["stone"], step=False)
    # ribs arch over the entrance, skull on top
    r = Cv(156, 136)
    for q in (-1, 1):
        for i in (1, 0):
            x = 78 + q * (17 + i * 9)
            for w, cc, o in ((5, "sand1", 0), (3, "sand3", -1)):
                r.curve([(x + o, 124), (x + q * 9 + o, 103 - i * 8), (78 + q * (9 + i * 8) + o, 93 - i * 5)], cc, lambda u, w=w: w * (1 - u * .45))
    r.outline(); t.blit(r, 0, 0)
    dino_skull(t, 76, 78)
    # steps
    for i, w in enumerate((40, 48, 56)):
        t.rect(78 - w // 2, 124 + i * 3, w, 3, st[2]); t.rect(78 - w // 2, 124 + i * 3, w, 1, st[3]); t.rect(78 - w // 2, 126 + i * 3, w, 1, st[1])
    for x in (15, 29, 116, 130):
        window(t, x, 84, 11, 24, st, arch=True, season=s, glass="day")
    # banners
    for x in (45, 105):
        pass
    bush_at(t, 12, 125, s, 6); bush_at(t, 26, 127, s, 5); bush_at(t, 144, 125, s, 6); bush_at(t, 130, 127, s, 5)
    return done(t, 6, 150, s)


@obj("house_post_office")
def post(s, d):
    t = Cv(92, 120)
    # perch tower
    t.rect(63, 14, 4, 40, "wood1"); t.rect(63, 14, 1, 40, "wood3"); t.rect(50, 16, 32, 3, "wood2"); t.rect(50, 16, 32, 1, "wood4"); t.rect(50, 18, 32, 1, "wood1")
    t.line(56, 19, 63, 27, "wood1", 2); t.line(74, 19, 67, 27, "wood1", 2)
    n = Cv(92, 120)  # nest on the perch
    n.put(n.m_ell(66, 12, 11, 5) & n.m_rect(0, 11, 92, 9), "wood2")
    for i in range(12):
        n.line(56 + i * 1.6, 12 + i % 3, 60 + i * 1.6, 14 - i % 2, ["wood3", "wood1", "wood4"][i % 3])
    n.ell(63, 9, 2.6, 3, "white2"); n.ell(69, 9.4, 2.4, 2.8, "water4"); n.px(62, 8, "white3"); n.px(68, 9, "white3")
    n.outline(); t.blit(n, 0, 0)
    wall(t, 8, 70, 76, 45, WALL["white"], "plank")
    foundation(t, 8, 112, 76, 5)
    hip(t, 1, 91, 48, 76, 12, ROOF["red"], WALL["white"], s)
    # letter: a huge envelope with a paw-print seal
    b = Cv(92, 120)
    b.rect(13, 34, 38, 25, "white3"); b.rect(13, 57, 38, 2, "white1"); b.rect(49, 34, 2, 25, "white1")
    b.line(14, 35, 32, 49, "white0"); b.line(50, 35, 32, 49, "white0"); b.line(14, 57, 26, 46, "white1"); b.line(50, 57, 38, 46, "white1")
    b.ball(32, 48, 5, 5, "red", T("red1", "red2", "red3")); b.rect(31, 48, 3, 2, "red1"); b.pts([(30, 46), (32, 45), (34, 46)], "red1")
    for i in range(0, 38, 4):
        b.rect(13 + i, 34, 2, 1, "red2" if i % 8 else "water2")
    b.rect(18, 59, 3, 4, "wood1"); b.rect(43, 59, 3, 4, "wood1")
    if s == "winter":
        b.snowcap(2, minrun=6, wob=0)
    b.outline(); t.blit(b, 0, 0)
    door(t, 46, 114, 14, 24, ROOF["blue"], trim=WALL["white"])
    window(t, 14, 88, 15, 14, WALL["white"], curtain="red2", box="wood", season=s)
    # parcel counter
    t.rect(61, 84, 19, 20, "wood1"); t.rect(62, 85, 17, 13, H("#5b4152")); t.rect(60, 98, 21, 3, "wood3"); t.rect(60, 100, 21, 1, "wood1")
    t.rect(64, 92, 6, 6, "wood4"); t.rect(66, 92, 1, 6, "red2"); t.rect(64, 94, 6, 1, "red2"); t.rect(71, 94, 5, 4, "sand2"); t.rect(73, 94, 1, 4, "teal2"); t.rect(71, 89, 7, 1, "wood3")
    awning(t, 59, 79, 23, 7, "water2", "white3", s)
    # post box
    t.rect(81, 101, 8, 14, "red2"); t.rect(81, 101, 1, 14, "red3"); t.rect(88, 101, 1, 14, "red1"); t.rect(82, 99, 6, 2, "red2"); t.rect(82, 99, 4, 1, "red3"); t.rect(83, 104, 4, 1, "ink0"); t.rect(83, 107, 4, 3, "white3")
    if s == "winter":
        t.rect(81, 98, 8, 2, "white3"); t.rect(50, 15, 5, 1, "white3"); t.rect(77, 15, 5, 1, "white3")
    bush_at(t, 7, 113, s, 4)
    return done(t, 6, 86, s)


@obj("house_town_hall")
def town_hall(s, d):
    t = Cv(124, 144)
    # clock tower
    wall(t, 46, 36, 32, 50, WALL["cream"])
    t.rect(46, 36, 3, 50, WALL["white"][3]); t.rect(75, 36, 3, 50, WALL["white"][1])
    m = t.m_poly([(62, 6), (66, 14), (84, 38), (40, 38), (58, 14)])
    shingles(t, m, ROOF["blue"]); t.put(m & ~np.roll(m, 1, 1), ROOF["blue"][4])
    if s == "winter":
        snow_on(t, m, .6, 3)
    eave(t, 40, 84, 38, WALL["white"], s)
    t.rect(61, 0, 2, 9, "yellow1"); t.ell(61.5, 3, 2, 2, "yellow2"); t.px(61, 2, "yellow3")
    # wings
    wall(t, 8, 86, 108, 52, WALL["cream"])
    foundation(t, 8, 134, 108, 6)
    hip(t, 1, 123, 64, 90, 12, ROOF["blue"], WALL["white"], s)
    wall(t, 44, 74, 36, 62, WALL["cream"]); t.rect(42, 72, 40, 3, WALL["white"][3]); t.rect(42, 74, 40, 1, WALL["white"][1])
    # clock
    b = Cv(124, 144)
    b.ell(61.5, 54, 11.4, 11.4, "yellow1"); b.put(b.m_ell(61.5, 54, 11.4, 11.4) & ~b.m_ell(62.4, 55, 11.4, 11.4), "yellow3"); b.ell(61.5, 54, 9, 9, "white3"); b.put(b.m_ell(61.5, 54, 9, 9) & ~b.m_ell(60.6, 53, 9, 9), "white1")
    for a in range(12):
        b.px(round(61.5 + math.cos(a * math.tau / 12) * 7.4), round(54 + math.sin(a * math.tau / 12) * 7.4), "ink1")
    b.line(61, 54, 61, 48, "ink0", 2); b.line(62, 54, 66, 56, "ink0", 1); b.px(61, 54, "red2"); b.px(62, 54, "red2")
    b.outline(); t.blit(b, 0, 0)
    # pilasters
    for x in (8, 38, 82, 112):
        t.rect(x, 93, 4, 42, WALL["white"][2]); t.rect(x, 93, 1, 42, WALL["white"][3]); t.rect(x + 3, 93, 1, 42, WALL["white"][1])
    for x in (16, 27, 90, 101):
        window(t, x - 1, 100, 10, 20, WALL["white"], arch=True, season=s, curtain="yellow2", box="wood")
    # heraldic shield with the three neighbours' tracks
    b = Cv(124, 144)
    b.poly([(53, 79), (71, 79), (71, 89), (62, 97), (53, 89)], "teal2"); b.rect(53, 79, 18, 1, "teal3"); b.rect(53, 79, 1, 10, "teal3")
    b.pts([(57, 83), (57, 84), (56, 82), (58, 82)], "white3"); b.rect(64, 82, 3, 2, "white3"); b.px(65, 84, "white3"); b.rect(61, 88, 2, 2, "white3"); b.pts([(60, 87), (62, 86), (63, 87)], "white3")
    b.outline(); t.blit(b, 0, 0)
    door(t, 62, 137, 20, 30, ROOF["red"], trim=WALL["white"], glass=False)
    t.rect(61, 112, 2, 25, ROOF["red"][0])
    for x in (54, 66):
        t.rect(x, 116, 4, 7, G[2]); t.rect(x, 116, 4, 1, G[4])
    # flags
    for x, q in ((12, "red"), (111, "teal")):
        t.rect(x, 50, 2, 22, "wood1"); t.rect(x, 49, 2, 1, "yellow2")
        t.poly([(x + (2 if x < 60 else -10), 51), (x + (12 if x < 60 else 0), 52), (x + (10 if x < 60 else 0), 60), (x + (2 if x < 60 else -9), 59)], f"{q}2"); t.line(x + (2 if x < 60 else -10), 51, x + (11 if x < 60 else -1), 52, f"{q}3")
    bush_at(t, 9, 136, s, 5); bush_at(t, 115, 136, s, 5); bush_at(t, 43, 137, s, 4); bush_at(t, 81, 137, s, 4)
    if s == "winter":
        t.rect(42, 71, 40, 2, "white3")
    return done(t, 6, 118, s)


# ------------------------------------------------------------------ lighthouse

def lighthouse(s, lit):
    t = Cv(64, 144)
    cx = 32
    R, W = (T("#8a3345", "red1", "red2", "red3") if lit else T("#54424f", "#77555e", "#936a6c", "#ab8683")), (WALL["white"] if lit else WALL["drab"])
    # tapered striped tower
    y0, y1 = 42, 134
    for y in range(y0, y1):
        k = (y - y0) / (y1 - y0)
        w = 24 + 16 * k ** 1.15
        a, b = round(cx - w / 2), round(cx + w / 2)
        stripe = R if ((y - y0) // 19) % 2 == 0 else W
        for x in range(a, b):
            u = (x - a) / max(1, b - a - 1)
            sag = round(2.4 * (1 - (2 * u - 1) ** 2))
            stripe = R if ((y - y0 - sag) // 19) % 2 == 0 else W
            t.px(x, y, stripe[3] if u < .2 else stripe[2] if u < .66 else stripe[1] if u < .9 else stripe[0])
    # rocky skirt
    for x, y, rx, ry in ((14, 137, 10, 6), (49, 137, 11, 6), (32, 138, 18, 5)):
        t.ball(x, y, rx, ry, "stone", ROCK[1:4])
    # gallery
    t.rect(14, 41, 36, 3, "wood1"); t.rect(14, 41, 36, 1, "wood3"); t.rect(17, 44, 30, 2, "wood0")
    # lantern room
    g = T("orange2", "yellow2", "yellow3", "white3") if lit else T("#3a3f5c", "#4b5570", "#64738c", "#8296a6")
    t.rect(22, 21, 20, 20, g[1]); t.rect(24, 21, 8, 20, g[2]); t.rect(38, 21, 4, 20, g[0])
    if lit:
        t.ell(31.5, 31, 5.5, 6.5, "yellow3"); t.ell(31, 30, 3.4, 4.4, "white3")
    else:
        t.line(26, 24, 33, 38, g[3]); t.pts([(34, 28), (35, 29), (34, 30), (36, 31), (35, 32), (37, 33)], "white1"); t.rect(29, 32, 5, 7, "ink1"); t.rect(29, 32, 5, 1, "ink2")
    for x in (21, 28, 35, 42):
        t.rect(x, 20, 1, 21, "ink1")
    t.rect(21, 30, 22, 1, "ink1")
    for x in range(14, 51, 5):
        t.rect(x, 34, 1, 7, "ink1")
    t.rect(14, 33, 37, 1, "ink2")
    # dome
    dm = t.m_ell(31.5, 20, 13.5, 13) & t.m_rect(0, 0, 64, 21)
    t.put(dm, R[2]); t.put(dm & t.m_ell(27, 15, 9, 9), R[3]); X, Y = t.grid(); t.put(dm & (X > 39), R[1])
    t.rect(17, 19, 30, 2, R[1]); t.rect(17, 19, 30, 1, R[3]); t.rect(30, 3, 3, 5, "yellow1" if lit else "ink2"); t.ell(31.4, 3, 2.4, 2.2, "yellow2" if lit else "ink3")
    if s == "winter":
        snow_on(t, dm, .5, 2); t.rect(14, 40, 7, 1, "white3"); t.rect(43, 40, 8, 1, "white3")
    # windows and door
    for x, y in ((29, 54), (25, 76), (34, 92)):
        b = Cv(64, 144)
        b.ell(x + 3, y + 3, 4.4, 4.4, W[3]); b.ell(x + 3, y + 3, 3, 3, G[3] if lit else "ink1"); b.px(x + 2, y + 2, G[4] if lit else "ink2"); b.rect(x + 3, y, 1, 7, "wood1")
        b.outline(); t.blit(b, 0, 0)
    door(t, 32, 138, 14, 22, ROOF["blue"] if lit else ROOF["drab"], trim=WALL["wood"] if lit else WALL["log"], glass=lit)
    if lit:
        t.rect(17, 122, 5, 1, "wood1"); lantern(t, 17, 123)
        b = Cv(64, 144); q = b.m_ell(46, 127, 4.6, 4.6) & ~b.m_ell(46, 127, 1.8, 1.8); X, Y = b.grid()  # life ring
        b.put(q, "white3"); b.put(q & ((abs(X - 46) < 1.5) | (abs(Y - 127) < 1.5)), "orange2"); b.outline(); t.blit(b, 0, 0)
        bush_at(t, 9, 137, s, 4)
    else:
        for y in (124, 131):
            for i in range(-9, 10):
                yy = y + round(i * (.2 if y < 128 else -.2))
                t.rect(32 + i, yy, 1, 3, "wood2"); t.px(32 + i, yy, "wood3"); t.px(32 + i, yy + 2, "wood0")
        crack(t, 18, 66, [(0, 0), (1, 1), (1, 2), (2, 3), (3, 4), (3, 5), (4, 6), (2, 5), (1, 6)], W[0]); crack(t, 40, 110, [(0, 0), (0, 1), (1, 2), (2, 3), (2, 4), (3, 5)], R[0])
        for x, y0_ in ((46, 100), (49, 112)):
            for i in range(14):
                t.px(x + round(math.sin(i * .8)), y0_ + i, "grass0"); t.rect(x + (1 if i % 4 < 2 else -2), y0_ + i, 2, 1, "grass1") if i % 2 else None
    t.outline()
    m = t.m_ell(32, 141, 29, 2.6) & (t.a[..., 3] == 0)
    t.a[m] = c("ink", 0, 70)
    return t


D["house_lighthouse"] = lambda s, d: lighthouse(s, True)
D["house_lighthouse_dark"] = lambda s, d: lighthouse(s, False)


# ------------------------------------------------------------------ choir hall and spa, restored and ruined

def note(t, x, y, colr, w=2):
    t.rect(x + 5, y, w, 11, colr); t.ell(x + 3, y + 11, 3.4, 2.7, colr); t.rect(x + 5, y, 6, 3, colr); t.rect(x + 9, y + 2, 2, 3, colr)


def holes(t, m, spots):
    """Broken roof: dark gaps with a few surviving rafters."""
    X, Y = t.grid()
    for x, y, rx, ry in spots:
        h = (t.m_ell(x, y, rx, ry) | t.m_ell(x + rx * .6, y + 2, rx * .6, ry * .8) | t.m_ell(x - rx * .5, y - 1, rx * .6, ry * .7)) & m
        t.put(h, H("#2f2838")); rim = h & ~np.roll(h, 1, 0); t.put(rim, "ink1")
        t.put(h & ((X - x) % 8 == 2), "wood1"); t.put(h & ((X - x) % 8 == 3), "wood0"); t.put(h & (Y == round(y + 1)), "wood1")


def choir(s, ruin):
    t = Cv(156, 128)
    rf, wl, tr = (ROOF["drab"], WALL["drab"], WALL["log"]) if ruin else (ROOF["yellow"], WALL["wood"], WALL["cream"])
    # organ pipes rising behind the hall
    p = Cv(156, 128)
    for i in range(13):
        k = abs(i - 6)
        hh = 42 - k * 5 + (0 if i % 2 else 3)
        x = 78 - 39 + i * 6
        if ruin and i in (2, 5, 9, 10):
            hh -= 12
        gt = T("#6f6872", "#8d858a", "#a79e9e", "#c0b7b2") if ruin else T("yellow0", "yellow1", "yellow2", "yellow3")
        p.rect(x, 56 - hh, 5, hh, gt[2]); p.rect(x, 56 - hh, 1, hh, gt[3]); p.rect(x + 3, 56 - hh, 2, hh, gt[1]); p.rect(x, 56 - hh, 5, 1, gt[0]); p.rect(x + 1, 56 - hh + 4, 3, 3, gt[0]); p.px(x + 1, 56 - hh + 6, gt[3])
        for yy in range(56 - hh, 56):
            p.px(x + 5, yy, gt[0]) if i < 12 else None
        if s == "winter":
            p.rect(x, 55 - hh, 5, 2, "white3")
    p.outline(); t.blit(p, 0, 0)
    wall(t, 8, 72, 140, 50, wl if ruin else WALL["cream"], "plaster")
    foundation(t, 8, 118, 140, 6)
    m = hip(t, 1, 155, 46, 76, 16, rf, tr, s)
    if ruin:
        holes(t, m, [(36, 60, 10, 6), (112, 64, 13, 6)])
    # central bell-shaped front, like the mouth of a horn
    f = Cv(156, 128)
    sil = [(78, 34), (90, 38), (99, 48), (104, 62), (107, 80), (110, 122), (46, 122), (49, 80), (52, 62), (57, 48), (66, 38)]
    fm = f.m_poly(sil)
    rt = ROOF["drab"] if ruin else ROOF["red"]
    f.put(fm, rt[2]); X, Y = f.grid(); f.put(fm & (X < 60), rt[3]); f.put(fm & (X > 98), rt[1])
    inn = f.m_poly([(78, 42), (87, 45), (94, 54), (98, 66), (100, 82), (102, 122), (54, 122), (56, 82), (58, 66), (62, 54), (69, 45)])
    f.put(inn, (WALL["drab"] if ruin else WALL["yellow"])[2]); f.put(inn & ~np.roll(inn, 3, 0), (WALL["drab"] if ruin else WALL["yellow"])[1]); f.put(inn & (X > 96), (WALL["drab"] if ruin else WALL["yellow"])[1])
    if s == "winter":
        q = fm & (Y < 34 + np.abs(X - 78) ** 1.55 * .17 + 5); f.put(q, "white3"); f.put(q & ~np.roll(q, -1, 0), "ice2")
    f.outline(); t.blit(f, 0, 0)
    # rose window with a note
    b = Cv(156, 128)
    b.ell(78, 64, 13.4, 13.4, tr[2]); b.put(b.m_ell(78, 64, 13.4, 13.4) & ~b.m_ell(79, 65, 13.4, 13.4), tr[3])
    if ruin:
        b.ell(78, 64, 11, 11, "ink1"); b.poly([(70, 58), (78, 64), (69, 68)], "water1"); b.poly([(84, 56), (78, 64), (87, 62)], "purple1")
    else:
        for i in range(8):
            a0, a1 = i * math.tau / 8, (i + 1) * math.tau / 8
            seg = b.m_ell(78, 64, 11, 11) & b.m_poly([(78, 64), (78 + 20 * math.cos(a0), 64 + 20 * math.sin(a0)), (78 + 20 * math.cos(a1), 64 + 20 * math.sin(a1))])
            b.put(seg, ["water3", "teal2", "pink2", "yellow2", "purple2", "orange2", "red3", "teal3"][i])
        b.ell(78, 64, 6.6, 6.6, "white3"); note(b, 73, 58, "purple1", 1)
    b.outline(); t.blit(b, 0, 0)
    door(t, 78, 121, 22, 32, ROOF["drab"] if ruin else ROOF["wood"], trim=tr, glass=False)
    t.rect(77, 92, 2, 29, "wood0" if not ruin else "ink1")
    if not ruin:
        for x in (69, 83):
            t.rect(x, 98, 5, 8, G[2]); t.rect(x, 98, 5, 1, G[4]); t.rect(x + 2, 98, 1, 8, "wood1")
    for x in (15, 32, 113, 130):
        window(t, x - 1, 84, 13, 24, tr, arch=True, season=s, glass="dark" if ruin else "day", board=ruin, box=None if ruin else "wood")
    if ruin:
        crack(t, 58, 100, [(0, 0), (1, 1), (1, 2), (2, 3), (1, 4), (2, 5), (3, 6), (3, 7)], "ink2"); crack(t, 28, 92, [(0, 0), (0, 1), (1, 2), (1, 3), (0, 4), (1, 5)], "ink2")
        ivy(t, [(12, 80, 5), (10, 90, 4), (13, 100, 4), (143, 84, 5), (145, 95, 4), (104, 60, 4), (107, 72, 4), (108, 84, 3)], s)
        for x, y, w in ((50, 122, 10), (100, 121, 13), (124, 122, 8)):  # fallen boards
            t.line(x, y, x + w, y - 4, "wood2", 2); t.line(x, y - 1, x + w, y - 5, "wood3")
        bush_at(t, 20, 119, s, 5, False); bush_at(t, 140, 119, s, 6, False)
    else:
        bunting(t, 10, 50, 80, 3); bunting(t, 107, 147, 80, 3)
        bush_at(t, 10, 119, s, 5); bush_at(t, 146, 119, s, 5); bush_at(t, 48, 120, s, 5); bush_at(t, 109, 120, s, 5)
    return done(t, 6, 150, s)


D["house_choir_hall"] = lambda s, d: choir(s, False)
D["ruin_choir_hall"] = lambda s, d: choir(s, True)


def spa(s, ruin):
    t = Cv(124, 100)
    rf, wl = (ROOF["drab"], WALL["drab"]) if ruin else (ROOF["teal"], WALL["log"])
    wall(t, 8, 48, 108, 47, wl, "vplank" if ruin else "vplank")
    wall(t, 14, 54, 96, 36, WALL["drab"] if ruin else WALL["white"])
    # river-stone base
    for i in range(9):
        t.ball(13 + i * 12.2, 92, 7, 5, "stone", ROCK[1:4] if i % 2 else ROCK[1:5])
    # curved two-tier roof with upturned eaves
    def tier(x0, x1, y0, y1, up):
        m = np.zeros((t.h, t.w), bool)
        for x in range(x0, x1):
            u = abs((x - (x0 + x1 - 1) / 2) / ((x1 - x0) / 2))
            top = y0 + (y1 - y0) * max(0, (u - .55) / .45) ** 1.4 * .92
            bot = y1 - up * u ** 5
            m[max(0, round(top - up * u ** 6)):round(bot) + 1, x] = True
        shingles(t, m, rf, style="wave")
        X, Y = t.grid()
        low = m & ~np.roll(m, -2, 0)
        t.put(low, rf[0]); t.put(m & ~np.roll(m, 1, 0), rf[4])
        if s == "winter":
            snow_on(t, m, .55, 4)
        t.shade(np.roll(m, 4, 0) & ~m & t.on(), 1)
        return m
    m = tier(0, 124, 34, 56, 6)
    wall(t, 40, 24, 44, 13, WALL["drab"] if ruin else WALL["white"]); 
    for x in range(42, 84, 7):
        t.rect(x, 24, 1, 13, "wood1")
    t.rect(40, 34, 44, 1, "wood1")
    m2 = tier(28, 96, 8, 28, 5)
    t.rect(52, 5, 20, 3, rf[1]); t.rect(52, 5, 20, 1, rf[4])
    if ruin:
        holes(t, m, [(26, 46, 9, 5), (98, 47, 8, 5)]); holes(t, m2, [(70, 18, 8, 4)])
    # timber posts
    for x in (10, 34, 86, 110):
        t.rect(x, 57, 4, 34, "wood1" if not ruin else "ink2"); t.rect(x, 57, 1, 34, "wood3" if not ruin else "ink3")
    # round windows
    for x in (24, 100):
        b = Cv(124, 100)
        b.ell(x - .5, 73, 8.4, 8.4, "wood2" if not ruin else "ink3"); b.ell(x - .5, 73, 6.6, 6.6, G[3] if not ruin else "ink1")
        if not ruin:
            b.ell(x - 2, 71, 3.6, 3.6, G[4])
        for k in (-3, 0, 3):
            b.rect(x + k - 1, 67, 1, 13, "wood2" if not ruin else "ink3")
        b.rect(x - 7, 73, 13, 1, "wood2" if not ruin else "ink3")
        b.outline(); t.blit(b, 0, 0)
    # entrance with split curtain
    t.rect(48, 60, 28, 34, "wood1"); t.rect(50, 62, 24, 32, H("#4a3345")); t.rect(48, 60, 28, 2, "wood3")
    door(t, 62, 94, 18, 26, ROOF["drab"] if ruin else ROOF["wood"], arch=False, glass=False)
    if not ruin:
        for i in range(4):
            x = 50 + i * 6
            t.rect(x, 62, 5, 14, "water1" if i % 2 else "water2"); t.rect(x, 62, 1, 14, "water3"); t.rect(x, 75, 5, 1, "water0")
        t.curve([(54, 71), (58, 64), (62, 70)], "white3", 1); t.curve([(62, 70), (66, 64), (70, 70)], "white3", 1); t.rect(54, 72, 16, 1, "white3")
        # sign: a warm bowl with three curls of steam
        b = Cv(124, 100)
        b.ell(61.5, 42, 13, 9, "wood2"); b.ell(61.5, 42, 11, 7.4, "sand3"); b.put(b.m_ell(61.5, 43, 7, 5) & b.m_rect(0, 43, 124, 9), "red2"); b.rect(55, 43, 14, 1, "red3")
        for x in (57, 61, 65):
            b.pts([(x, 41), (x + 1, 40), (x, 39), (x + 1, 38), (x, 37)], "teal1")
        b.outline(); t.blit(b, 0, 0)
        lantern(t, 41, 62); lantern(t, 80, 62)
        for x in (38, 82):  # bamboo pots
            t.rect(x, 86, 7, 8, "ink3"); t.rect(x, 86, 7, 1, "white0")
            for k in range(3):
                t.rect(x + 1 + k * 2, 74 + (k * 3) % 4, 1, 12, "grass2"); t.rect(x + 1 + k * 2 - 1, 75 + (k * 3) % 4, 3, 1, "grass3")
    else:
        for i in range(-12, 13):
            for y, sl in ((72, .3), (82, -.25)):
                yy = y + round(i * sl)
                t.rect(62 + i, yy, 1, 3, "wood2"); t.px(62 + i, yy, "wood3"); t.px(62 + i, yy + 3, "wood0")
        ivy(t, [(12, 62, 5), (11, 72, 4), (113, 60, 5), (113, 72, 4), (84, 34, 4), (38, 40, 4)], s)
        crack(t, 40, 66, [(0, 0), (1, 1), (0, 2), (1, 3), (2, 4), (2, 5)], "ink2")
    bush_at(t, 7, 92, s, 4, not ruin); bush_at(t, 117, 92, s, 4, not ruin)
    t = done(t, 6, 118, s)
    if not ruin:
        puff(t, [(24, 14, 5), (18, 7, 4), (26, 4, 3), (102, 12, 5), (109, 6, 4), (101, 3, 2.6)])
    return t


D["house_spa"] = lambda s, d: spa(s, False)
D["ruin_spa"] = lambda s, d: spa(s, True)


# ------------------------------------------------------------------ the Great Baobab

@obj("great_baobab")
def great_baobab(s, d):
    W = 176
    t = Cv(W, 176)
    cx = 88
    bark = "brown"
    # great limbs
    limbs = [((70, 78), (46, 66), (18, 56), 17), ((106, 78), (130, 66), (158, 56), 17), ((76, 74), (58, 48), (44, 28), 15), ((100, 74), (118, 48), (132, 28), 15), ((88, 74), (88, 44), (88, 20), 16),
             ((36, 60), (26, 50), (20, 40), 7), ((140, 60), (150, 50), (156, 40), 7)]
    for a, b, e, w in limbs:
        t.curve([a, b, e], f"{bark}1", lambda u, w=w: w * (1 - u * .62) + 2); t.curve([a, b, e], f"{bark}2", lambda u, w=w: w * (1 - u * .62))
        t.curve([(a[0] - 3, a[1] - 3), (b[0] - 3, b[1] - 3), (e[0] - 1, e[1] - 2)], f"{bark}3", lambda u, w=w: w * .4 * (1 - u * .7))
    baobab_body(t, cx, 66, 171, 82, 106, bark, 9)
    # root toes
    for x, w in ((34, 13), (48, 10), (128, 10), (142, 13), (62, 8), (114, 8)):
        t.put(t.m_ell(x, 171, w, 7) & t.m_rect(0, 160, W, 13), f"{bark}{2 if x < 88 else 1}"); t.put(t.m_ell(x - 2, 169, w * .6, 4) & t.m_rect(0, 160, W, 13), f"{bark}{3 if x < 88 else 2}")
    awake, s = s == "awake", "spring" if s == "awake" else s
    f = fol("acacia" if s in ("summer", "autumn") else "birch", s)
    if s == "summer":
        f = T("#3a6b50", "#5c9455", "#8cbc60", "#bfdc7c")
    if s == "spring":
        f = T("#4b8455", "#7cb85e", "#add970", "#dcf09a")
    if s != "winter":
        back = [(31, 50, 21, 11), (145, 50, 21, 11), (60, 58, 18, 8), (116, 58, 18, 8)]
        front = [(21, 40, 16, 10), (154, 40, 16, 10), (40, 34, 19, 11), (136, 34, 19, 11), (62, 24, 19, 11), (114, 24, 19, 11), (88, 17, 21, 12), (88, 36, 22, 10), (64, 42, 16, 8), (112, 42, 16, 8), (34, 22, 13, 7), (142, 22, 13, 7)]
        if awake:  # every season at once, from the left to the right
            year = [T("#4b8455", "#7cb85e", "#add970", "#dcf09a"), T("#2f6f62", "#469a6c", "#7cc47a", "#b8e39a"), T("#a8483a", "#dc7a3c", "#f2ac4c", "#fbdc82"), T("#5d74ac", "#8fb0d8", "#c4def0", "#f4fbff")]
            of = lambda b: min(3, int(b[0] / 44))
            for y, balls, seed in ((1, back, "gbb"), (0, front, "gbf")):
                for k, g in enumerate(year):
                    some = [b for b in balls if of(b) == k]
                    if some:
                        crown(t, some, [g[0], mix(g[0], g[1], .7), g[1], g[2]] if y else g, f"{seed}{k}", 2.8, 3.3)
        else:
            crown(t, back, [f[0], mix(f[0], f[1], .7), f[1], f[2]], "gbb", 2.8, 3.3)
            crown(t, front, f, "gbf", 2.8, 3.3)
        if s == "spring":  # big white baobab blossoms
            for x, y in ((24, 34), (44, 28), (70, 18), (96, 12), (122, 24), (148, 34), (88, 34), (58, 38), (132, 42), (16, 44), (110, 14))[:2 if awake else None]:
                t.art(x - 2, y - 2, [".ww.", "wwww", "wyyw", ".ww."], dict(w="white3", y="yellow2"))
    else:
        for x, y, a in ((18, 56, 2.7), (158, 56, .45), (44, 28, 2.1), (132, 28, 1.05), (88, 20, 1.57), (20, 40, 2.3), (156, 40, .85), (86, 42, 2.25), (90, 36, .85)):
            branches(t, x, y, a, 7 if x in (18, 158, 20, 156) else 11, 5, int(x), 2, bark, .6)
    t.outline()
    if s == "winter":
        t.snowcap(3, m=t.m_rect(0, 0, W, 100), minrun=4)
    # sleeping face in the bark: two closed eyes and a smile. Once she is awake, she looks at whoever is at the door.
    for x in (68, 100):
        if awake:
            t.ell(x + 1, 101, 4, 5, f"{bark}0"); t.rect(x - 1, 98, 2, 2, "white3"); t.rect(x + 2, 103, 1, 1, "white1")
            continue
        t.curve([(x - 5, 100), (x + 1, 105), (x + 7, 100)], f"{bark}0", 2); t.pts([(x - 6, 101), (x + 1, 105), (x + 8, 101)], f"{bark}0")
    t.curve([(83, 110), (89, 114), (95, 110)], f"{bark}0", 1)
    t.rect(59, 106, 6, 2, H("#b97a68")); t.rect(112, 106, 6, 2, H("#a56a60"))

    def hole(x, y, rx, ry, door_=False):
        b = Cv(W, 176)
        b.ell(x, y, rx + 3, ry + 3, "wood2"); b.put(b.m_ell(x, y, rx + 3, ry + 3) & ~b.m_ell(x + 1, y + 1, rx + 3, ry + 3), "wood4"); b.put(b.m_ell(x, y, rx + 3, ry + 3) & ~b.m_ell(x - 1, y - 1, rx + 3, ry + 3), "wood1")
        b.ell(x, y, rx, ry, G[2]); b.ell(x - .6, y - .6, rx * .8, ry * .8, G[3]); b.ell(x - 1, y - 1, rx * .45, ry * .45, G[4])
        b.put(b.m_ell(x, y, rx, ry) & (b.grid()[0] == round(x)), "wood1"); b.put(b.m_ell(x, y, rx, ry) & (b.grid()[1] == round(y)), "wood1")
        b.outline(); t.blit(b, 0, 0)
    for x, y, r in ((54, 84, 4), (90, 86, 4.4), (122, 85, 4), (46, 124, 5), (131, 124, 5), (50, 148, 4), (127, 149, 4)):
        hole(x, y, r, r)
    # little balconies, awnings and a rope ladder
    for x, y in ((46, 132), (131, 132)):
        t.rect(x - 9, y, 19, 3, "wood3"); t.rect(x - 9, y + 2, 19, 1, "wood1")
        for k in range(-8, 10, 4):
            t.rect(x + k, y - 5, 1, 5, "wood1")
        t.rect(x - 9, y - 6, 19, 1, "wood3")
        flowerbox(t, x - 5, y - 4, 10, s)
        t.line(x - 7, y + 3, x - 3, y + 7, "wood1"); t.line(x + 7, y + 3, x + 3, y + 7, "wood1")
    for y in range(92, 116, 3):
        t.rect(120, y, 7, 1, "wood4"); 
    t.rect(119, 90, 1, 27, "sand1"); t.rect(127, 90, 1, 27, "sand1")
    # round burrow door on tile 3: centre x = 32 + 3*16 + 8
    b = Cv(W, 176)
    b.ell(88, 156, 17, 17, "stone2"); b.put(b.m_ell(88, 156, 17, 17) & ~b.m_ell(89, 157, 17, 17), "stone4")
    for i in range(14):
        a = math.pi + i / 13 * math.pi
        b.rect(round(88 + math.cos(a) * 15), round(156 + math.sin(a) * 15), 1, 2, "stone1")
    b.ell(88, 157, 13, 13, ROOF["green"][2]); b.put(b.m_ell(88, 157, 13, 13) & b.m_ell(84, 153, 12, 12), ROOF["green"][3])
    X, Y = b.grid()
    dm = b.m_ell(88, 157, 13, 13)
    b.put(dm & ((X - 88) % 6 == 0), ROOF["green"][1]); b.put(dm & ~np.roll(dm, 2, 0), ROOF["green"][0])
    b.ell(88, 153, 5, 5, ROOF["green"][0]); b.ell(88, 153, 4, 4, G[2]); b.ell(87, 152, 2, 2, G[4]); b.rect(88, 149, 1, 9, ROOF["green"][0]); b.rect(84, 153, 9, 1, ROOF["green"][0])
    b.rect(96, 160, 2, 2, "yellow2")
    b.a[172:] = 0
    b.outline(); t.blit(b, 0, 0)
    t.rect(70, 170, 36, 3, "stone3"); t.rect(70, 170, 36, 1, "stone4"); t.rect(70, 172, 36, 1, "stone1")
    # lantern string across the brow of the door
    for i in range(54, 123):
        u = (i - 54) / 68
        yy = round(126 + 22 * u * (1 - u))
        t.px(i, yy, "wood1")
        if (i - 54) % 11 == 6:
            cc = ["yellow", "orange", "pink", "teal"][(i // 11) % 4]
            t.rect(i - 1, yy + 1, 3, 3, f"{cc}2"); t.px(i - 1, yy + 1, f"{cc}3"); t.px(i, yy + 4, "wood1")
    # door mailbox and garden
    t.rect(112, 162, 2, 10, "wood1"); t.rect(109, 157, 8, 6, "red2"); t.rect(109, 157, 8, 1, "red3"); t.rect(115, 154, 1, 3, "yellow2"); t.rect(109, 160, 3, 1, "ink0")
    for x, r in ((24, 6), (38, 5), (138, 5), (153, 6)):
        bush_at(t, x, 169, s, r)
    m = t.m_ell(88, 173, 74, 3.4) & (t.a[..., 3] == 0)
    t.a[m] = c("ink", 0, 70)
    return t


# ------------------------------------------------------------------ cottages

@obj("cottage_dino")
def cottage_dino(s, d):
    """A round green cottage with a frill of ridge plates and sleepy eyebrow dormers."""
    t = Cv(92, 88)
    g = ROOF["green"]
    p = Cv(92, 88)
    for i in range(7):
        x = 13 + i * 11
        hh = [6, 8, 9, 10, 9, 8, 6][i]
        y = 52 - round(36 * math.sqrt(1 - ((x - 46) / 45) ** 2))
        lean = (x - 46) * .12
        p.poly([(x - 6, y + 6), (x + lean, y - hh), (x + 6, y + 6)], ROOF["yellow"][2]); p.poly([(x - 6, y + 6), (x + lean, y - hh), (x, y + 6)], ROOF["yellow"][4])
    if s == "winter":
        p.snowcap(2, minrun=3, wob=0)
    p.outline(); t.blit(p, 0, 0)
    wall(t, 10, 48, 72, 36, WALL["cream"])
    foundation(t, 10, 81, 72, 4)
    m = (t.m_ell(46, 52, 45, 37) & t.m_rect(0, 0, 92, 52))
    shingles(t, m, g); X, Y = t.grid()
    t.put(m & ~np.roll(m, 1, 0), g[4]); t.put(m & (X > 78), g[1]); t.put(m & (X > 78) & (Y % 5 == 0), g[0])
    if s == "winter":
        snow_on(t, m, .5, 5)
    eave(t, 2, 91, 51, WALL["wood"], s)
    for x in (24, 68):  # eyebrow dormers
        b = Cv(92, 88)
        b.put(b.m_ell(x - .5, 42, 9, 9) & b.m_rect(0, 0, 92, 43), g[1]); b.put(b.m_ell(x - .5, 42, 6, 6) & b.m_rect(0, 0, 92, 43), "wood3"); b.put(b.m_ell(x - .5, 42, 5, 5) & b.m_rect(0, 0, 92, 43), G[3]); b.rect(x - 1, 37, 1, 6, "wood2"); b.px(x - 3, 40, G[4])
        b.outline(); t.blit(b, 0, 0)
    door(t, 46, 83, 14, 22, ROOF["terracotta"])
    window(t, 15, 61, 13, 12, curtain="yellow2", box="wood", season=s); window(t, 64, 61, 13, 12, curtain="yellow2", box="wood", season=s)
    # footprint plaque
    t.ell(46, 47, 6, 5, "wood3"); t.pts([(46, 48), (46, 49), (45, 47), (44, 45), (46, 44), (46, 45), (48, 45), (47, 47), (46, 47)], "wood0")
    bush_at(t, 7, 82, s, 4); bush_at(t, 85, 82, s, 4)
    return done(t, 8, 84, s)


@obj("cottage_seal")
def cottage_seal(s, d):
    """An upturned boat for a roof, whitewashed walls, portholes."""
    t = Cv(92, 88)
    wall(t, 9, 44, 74, 40, WALL["blue"], "plank")
    foundation(t, 9, 81, 74, 4)
    m = t.m_poly([(3, 50), (6, 40), (14, 28), (26, 19), (40, 15), (52, 15), (66, 19), (78, 28), (86, 40), (89, 50)])
    tn = T("water0", "#2f5e8a", "water1", "#4a93b5", "water3")
    X, Y = t.grid()
    t.put(m, tn[2])
    for k in range(5):  # hull strakes follow the curve
        e1 = t.m_ell(45.5, 52, 43 - k * 0, 37 - k * 8); 
        e2 = t.m_ell(45.5, 53, 43, 37 - k * 8)
        t.put(m & e1 & ~e2, tn[0]); t.put(m & np.roll(e1 & ~e2, 1, 0), tn[3])
    t.put(m & (X < 16), tn[3]); t.put(m & (X > 78), tn[1]); t.put(m & ~np.roll(m, 1, 0), tn[4])
    t.rect(30, 12, 32, 4, "white2"); t.rect(30, 12, 32, 1, "white3"); t.rect(30, 15, 32, 1, "white0")  # keel
    if s == "winter":
        snow_on(t, m, .45, 7); t.rect(30, 11, 32, 3, "white3")
    eave(t, 2, 90, 49, WALL["white"], s)
    b = Cv(92, 88)  # life ring over the door
    b.ell(45.5, 38, 8, 8, "white3"); X2, Y2 = b.grid(); q = b.m_ell(45.5, 38, 8, 8)
    b.put(q & ((np.abs(X2 - 45.5) < 2.6) | (np.abs(Y2 - 38) < 2.6)), "red2"); b.put(b.m_ell(45.5, 38, 4, 4), tn[1])
    b.outline(); t.blit(b, 0, 0)
    door(t, 46, 83, 14, 22, ROOF["red"], trim=WALL["white"])
    for x in (22, 70):
        b = Cv(92, 88)
        b.ell(x, 66, 7.4, 7.4, "yellow1"); b.put(b.m_ell(x, 66, 7.4, 7.4) & ~b.m_ell(x + 1, 67, 7.4, 7.4), "yellow3"); b.ell(x, 66, 5.4, 5.4, G[3]); b.ell(x - 1.4, 64.6, 3, 3, G[4]); b.pts([(x - 5, 66), (x + 5, 66), (x, 61), (x, 71)], "yellow0")
        b.outline(); t.blit(b, 0, 0)
    # net, floats and an anchor
    t.ell(83, 78, 4, 4, "orange2"); t.ell(82, 77, 2, 2, "orange3"); t.ell(8, 80, 3.4, 3.4, "teal2"); t.px(7, 79, "teal3"); t.ell(13, 81, 2.6, 2.6, "pink2")
    return done(t, 8, 84, s)


@obj("cottage_hyrax")
def cottage_hyrax(s, d):
    """A burrow under a turf roof, wedged between warm kopje boulders."""
    t = Cv(92, 88)
    rk = T("#6b5a5c", "#94796f", "#b99a84", "#d8bd9e", "#eedcbd")
    from nature import boulder
    f = fol("oak", s if s != "winter" else "summer")
    wall(t, 14, 44, 64, 40, WALL["log"], "log")
    # turf mound
    m = t.m_ell(46, 48, 38, 32) & t.m_rect(0, 0, 92, 49)
    t.put(m, f[2]); X, Y = t.grid(); t.put(m & t.m_ell(38, 36, 26, 18), f[3]); t.put(m & (X > 68), f[1])
    r = rng("turf")
    for i in range(26):
        x, y = 14 + r.randrange(62), 20 + r.randrange(26)
        if m[y, x] and m[min(87, y + 3), x]:
            t.pts([(x, y), (x + 2, y), (x + 1, y + 1)], f[1] if i % 2 else f[2])
    if s == "winter":
        snow_on(t, m, .7, 8)
    else:
        for i, (x, y) in enumerate(((24, 30), (36, 22), (50, 26), (62, 30), (44, 36), (30, 39), (70, 40))):
            p, hh = FLOW[s][i % 3]
            t.pts([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], p); t.px(x, y, hh)
    for x in range(9, 84):  # hanging turf fringe
        ln = 2 + (x * 7 % 5) // 2
        t.rect(x, 48, 1, ln, f[1] if x % 3 else f[0])
    t.shade(t.m_rect(14, 52, 64, 3), 1)
    b = Cv(92, 88)
    boulder(b, [(2, 85), (1, 66), (5, 52), (13, 46), (21, 52), (24, 66), (24, 85)], rk, [([(13, 46), (21, 52), (17, 62), (8, 58)], 4)])
    boulder(b, [(68, 85), (69, 64), (74, 54), (82, 50), (89, 58), (91, 72), (91, 85)], rk, [([(74, 54), (82, 50), (86, 60), (77, 64)], 4)])
    boulder(b, [(56, 34), (55, 24), (60, 15), (70, 13), (78, 20), (80, 32), (76, 38), (60, 39)], rk, [([(60, 15), (70, 13), (74, 21), (63, 24)], 4)])
    if s == "winter":
        b.snowcap(3, minrun=5)
    b.outline(); t.blit(b, 0, 0)
    t.rect(29, 12, 6, 14, "ink2"); t.rect(29, 12, 2, 14, "ink3"); t.rect(27, 10, 10, 3, "ink2"); t.rect(27, 10, 10, 1, "ink3")  # tin chimney
    b = Cv(92, 88)  # round door
    b.ell(45.5, 71, 14, 14, "wood3"); b.put(b.m_ell(45.5, 71, 14, 14) & ~b.m_ell(46.5, 72, 14, 14), "wood4"); b.ell(45.5, 71, 11, 11, ROOF["yellow"][2]); b.put(b.m_ell(45.5, 71, 11, 11) & b.m_ell(42, 67, 10, 10), ROOF["yellow"][3])
    q = b.m_ell(45.5, 71, 11, 11); X2, Y2 = b.grid(); b.put(q & (X2 % 5 == 0), ROOF["yellow"][1]); b.rect(52, 72, 2, 2, "red1")
    b.ell(45.5, 66, 3.4, 3.4, "wood1"); b.ell(45.5, 66, 2.4, 2.4, G[4])
    b.a[84:] = 0
    b.outline(); t.blit(b, 0, 0)
    t.rect(34, 83, 24, 3, rk[3]); t.rect(34, 83, 24, 1, rk[4]); t.rect(34, 85, 24, 1, rk[1])
    window(t, 61, 60, 8, 8, glass="day", season=s)
    t = done(t, 6, 88, s)
    puff(t, [(32, 6, 3), (37, 3, 2.4)])
    return t


@obj("farm_barn")
def barn(s, d):
    t = Cv(124, 104)
    R = T("#7d3440", "#a5424a", "#c25552", "#d9786a")
    wall(t, 8, 48, 108, 51, R, "vplank")
    foundation(t, 8, 96, 108, 5)
    hip(t, 1, 123, 30, 60, 8, ROOF["slate"], WALL["white"], s)
    # gambrel front
    b = Cv(124, 104)
    sil = [(62, 6), (84, 16), (94, 36), (94, 98), (30, 98), (30, 36), (40, 16)]
    m = b.m_poly(sil)
    b.put(m, R[2]); X, Y = b.grid(); b.put(m & (X % 6 == 2), R[1]); b.put(m & (X % 6 == 3), R[3])
    for (x1, y1), (x2, y2) in zip([(62, 6), (84, 16), (62, 6), (40, 16)], [(84, 16), (97, 38), (40, 16), (27, 38)]):
        b.line(x1, y1, x2, y2, ROOF["slate"][2], 5); b.line(x1, y1 - 2, x2, y2 - 2, ROOF["slate"][4], 1); b.line(x1, y1 + 3, x2, y2 + 3, WALL["white"][3], 1)
    if s == "winter":
        b.snowcap(4, minrun=6)
    # hay loft
    b.rect(52, 22, 20, 18, WALL["white"][3]); b.rect(54, 24, 16, 14, H("#4d2f2e")); b.put(b.m_ell(62, 38, 8, 7) & b.m_rect(54, 24, 16, 14), "yellow1"); b.put(b.m_ell(60, 38, 6, 5) & b.m_rect(54, 24, 16, 14), "yellow2"); b.pts([(57, 34), (60, 33), (64, 34), (66, 36), (58, 36)], "yellow3")
    b.rect(61, 14, 2, 6, "wood1"); b.rect(60, 19, 4, 2, "ink2")
    # big doors with white crosses
    b.rect(41, 56, 42, 42, WALL["white"][3])
    for x in (43, 63):
        b.rect(x, 58, 18, 40, R[1]); b.line(x, 58, x + 17, 97, WALL["white"][2], 2); b.line(x + 17, 58, x, 97, WALL["white"][2], 2); b.rect(x, 76, 18, 2, WALL["white"][2])
    b.outline(); t.blit(b, 0, 0)
    window(t, 13, 72, 12, 12, WALL["white"], season=s); window(t, 99, 72, 12, 12, WALL["white"], season=s)
    # triceratops horseshoe-ish plaque: three horns
    t.poly([(52, 52), (54, 44), (57, 52)], "white3"); t.poly([(59, 52), (62, 47), (65, 52)], "white3"); t.poly([(67, 52), (70, 44), (72, 52)], "white3"); t.rect(51, 51, 22, 2, "wood3")
    for x in (102, 110):
        t.rect(x, 89, 10, 9, "yellow1"); t.rect(x, 89, 10, 2, "yellow3"); t.rect(x + 3, 89, 1, 9, "orange1")
    bush_at(t, 8, 97, s, 4)
    return done(t, 6, 118, s)


@obj("igloo")
def igloo(s, d):
    t = Cv(68, 48)
    ic = T("ice0", "#7faad0", "ice1", "ice2", "ice3")
    m = t.m_ell(40, 43, 26, 38) & t.m_rect(0, 0, 68, 44)
    X, Y = t.grid()
    t.put(m, ic[3]); t.put(m & t.m_ell(34, 34, 20, 26), ic[4]); t.put(m & (X > 56), ic[2])
    for k, y in enumerate(range(12, 44, 7)):
        cv = np.round((X - 40) ** 2 / 180)
        t.put(m & (Y == y + cv), ic[2]); t.put(m & ((X + (k % 2) * 6) % 12 == 0) & (Y >= y + cv) & (Y < y + 7 + cv), ic[2])
    b = Cv(68, 48)  # tunnel
    q = b.m_ell(18, 44, 16, 22) & b.m_rect(0, 0, 68, 44)
    b.put(q, ic[3]); b.put(q & b.m_ell(14, 36, 12, 14), ic[4]); X, Y = b.grid()
    b.put(q & ((X * 1.0 - 18) ** 2 / 256 + (Y - 44.) ** 2 / 484 < .58), ic[1])
    e = b.m_ell(18, 44, 10.4, 15) & b.m_rect(0, 0, 68, 44)
    b.put(e, "water0"); b.put(e & b.m_ell(18, 46, 8, 11), "orange1"); b.put(e & b.m_ell(18, 48, 6, 9), "yellow1")
    for a in (.5, 1.05, 1.57, 2.1, 2.65):
        b.line(18 + math.cos(a) * 12, 44 - math.sin(a) * 17, 18 + math.cos(a) * 15, 44 - math.sin(a) * 21, ic[2])
    b.outline(); t.blit(b, 0, 0)
    t.rect(44, 1, 1, 7, "wood1"); t.poly([(45, 1), (54, 3), (45, 6)], "red2"); t.rect(45, 2, 6, 1, "red3")
    t.ell(50, 24, 4, 4, ic[1]); t.ell(50, 24, 3, 3, "yellow2"); t.rect(50, 21, 1, 7, ic[1])
    for x, w in ((2, 10), (28, 14), (50, 16)):
        t.put(t.m_ell(x + w / 2, 44, w / 2, 3) & t.m_rect(0, 0, 68, 46), "white3")
    return finish(t, (34, 45, 32, 2.4))


@obj("ferry_boat")
def ferry(s, d):
    t = Cv(136, 104)
    # hull, bow to the right with a proud nose
    hull = [(4, 66), (100, 66), (118, 60), (133, 56), (128, 72), (118, 90), (12, 90), (6, 80)]
    m = t.m_poly(hull)
    X, Y = t.grid()
    t.put(m, "white2"); t.put(m & (Y < 69) , "white3"); t.put(m & (Y > 77), "red2"); t.put(m & (Y == 78), "red3"); t.put(m & (Y > 84), "red1"); t.put(m & (Y == 74), "water1"); t.put(m & (Y == 75), "water1")
    t.put(m & (X > 112) & (Y <= 77), "white1")
    t.line(4, 65, 100, 65, "wood2", 2); t.line(100, 65, 133, 55, "wood2", 2); t.line(4, 64, 100, 64, "wood3")
    for x in (20, 36, 52, 68, 84):
        t.ell(x, 71, 0.1, .1, "white0")
    for x in (24, 42, 60, 78, 96):
        t.ball(x, 80, 3.6, 3.6, "ink", T("ink0", "ink1", "ink2")); t.px(x - 1, 78, "ink3"); t.rect(x, 71, 1, 6, "sand1")  # tyre fenders
    # deck house
    wall(t, 18, 40, 70, 25, WALL["white"], "plank")
    t.rect(14, 37, 78, 4, "red2"); t.rect(14, 37, 78, 1, "red3"); t.rect(14, 40, 78, 1, "red1")
    for x in (24, 38, 52, 66):
        window(t, x, 46, 10, 10, T("wood0", "water0", "water1", "water2"), sill=False, cross=False)
    # wheelhouse
    wall(t, 58, 18, 26, 20, WALL["white"], "plank"); t.rect(54, 14, 34, 4, "water1"); t.rect(54, 14, 34, 1, "water3"); t.rect(54, 17, 34, 1, "water0")
    window(t, 62, 22, 8, 9, T("wood0", "water0", "water1", "water2"), sill=False, cross=False); window(t, 73, 22, 8, 9, T("wood0", "water0", "water1", "water2"), sill=False, cross=False)
    # funnel with a seal stripe
    t.cyl(32, 14, 14, 24, ["red3", "red2", "red2", "red1"]); t.rect(32, 20, 14, 6, "white3"); t.rect(43, 20, 3, 6, "white1"); t.ell(38.5, 23, 2.4, 1.8, "ink1"); t.rect(31, 13, 16, 3, "ink1"); t.rect(31, 13, 16, 1, "ink2")
    # mast, flags
    t.rect(92, 6, 2, 60, "wood1"); t.rect(92, 6, 1, 60, "wood3"); t.poly([(94, 8), (106, 11), (94, 15)], "teal2"); t.rect(94, 9, 5, 1, "teal3")
    t.line(93, 7, 128, 54, "white1"); t.line(92, 7, 10, 62, "white1")
    for k in range(6):
        u = .15 + k * .13
        x, y = 93 + 35 * u, 7 + 47 * u
        t.poly([(x, y), (x + 1, y + 6), (x + 4, y + 5)], ["red2", "yellow2", "pink2", "teal2", "orange2", "purple2"][k])
    # railing, bench, crates on the foredeck
    for x in range(94, 128, 6):
        yy = 60 - max(0, x - 100) * .3
        t.rect(x, yy - 1, 1, 6, "wood1")
    t.line(94, 58, 100, 58, "wood3"); t.line(100, 58, 128, 49, "wood3")
    t.rect(98, 57, 9, 8, "wood3"); t.rect(98, 57, 9, 1, "wood4"); t.rect(98, 61, 9, 1, "wood1")
    # smiling seal figurehead
    t.ball(127, 52, 6, 5, "ink", T("ink2", "#837a93", "ink3", "white0")); t.px(129, 50, "ink0"); t.px(129, 51, "ink0"); t.rect(131, 52, 2, 2, "ink0"); t.pts([(128, 54), (129, 55), (130, 55)], "ink1")
    if s == "winter":
        t.snowcap(2, m=t.m_rect(0, 0, 136, 60), minrun=8, wob=0)
    t.outline()
    puff(t, [(38, 7, 4), (31, 4, 3), (26, 2, 2)])
    # waterline
    for y, x0, x1, a in ((90, 8, 121, 230), (91, 4, 126, 200), (93, 12, 112, 120), (95, 30, 90, 90)):
        for x in range(x0, x1):
            if (x // 5 + y) % 4 or a > 220:
                t.a[y, x] = c("water", 4, a)
    return t


@obj("windmill")
def windmill(s, d):
    out = []
    for fr in range(4):
        t = Cv(88, 112)
        # tapered stone tower
        for y in range(38, 107):
            k = (y - 38) / 69
            w = 26 + 20 * k
            a, b = round(44 - w / 2), round(44 + w / 2)
            for x in range(a, b):
                u = (x - a) / (b - a)
                tn = WALL["cream"]
                q = tn[3] if u < .18 else tn[2] if u < .7 else tn[1]
                if (y % 7 == 0 and (x + y) % 23 < 6) or ((x + (y // 7) * 5) % 13 == 0 and y % 7 < 4 and (y // 7 + x) % 5 == 0):
                    q = tn[1] if u < .7 else tn[0]
                t.px(x, y, q)
        foundation(t, 21, 103, 46, 5)
        cap = t.m_ell(44, 40, 19, 20) & t.m_rect(0, 0, 88, 41)
        shingles(t, cap, ROOF["red"]); t.put(cap & ~np.roll(cap, 1, 0), ROOF["red"][4])
        if s == "winter":
            snow_on(t, cap, .5, 3)
        eave(t, 24, 64, 40, WALL["white"], s, snow=False)
        door(t, 44, 106, 14, 21, ROOF["blue"])
        window(t, 39, 62, 10, 10, curtain="red2", box="wood", season=s)
        bush_at(t, 18, 105, s, 5); bush_at(t, 70, 105, s, 5)
        t.outline()
        # sails
        v = Cv(88, 112)
        hx, hy = 44, 33
        for k in range(4):
            a = math.radians(12 + fr * 22.5 + k * 90)
            dx, dy = math.cos(a), math.sin(a)
            nx, ny = -dy, dx
            L = 33
            q = lambda l, n: (hx + dx * l + nx * n, hy + dy * l + ny * n)
            v.poly([q(8, 1), q(L, 1), q(L, 9), q(8, 7)], "white2")
            for l in range(10, L, 5):
                p1, p2 = q(l, 1), q(l, 8)
                v.line(*p1, *p2, "wood3")
            v.line(*q(8, 7), *q(L, 9), "wood2"); v.line(*q(L, 1), *q(L, 9), "wood2")
            v.line(hx, hy, *q(L, 0), "wood1", 2)
        v.ball(hx, hy, 3.6, 3.6, "yellow", T("yellow0", "yellow1", "yellow2"))
        v.outline()
        t.blit(v, 0, 0)
        m = t.m_ell(44, 108, 30, 2.6) & (t.a[..., 3] == 0)
        t.a[m] = c("ink", 0, 70)
        out.append(t)
    return out


for _k in D:
    D[_k] = glazed(D[_k])


# ---------------------------------------------------------------- what the bay does for the Great Baobab, drawn over her

@obj("trunk_braces")
def trunk_braces(s, d):
    t = Cv(176, 176)
    for side in (-1, 1):
        x = lambda k: round(87.5 + side * k)
        # A prop under the big limb, on a stone, held to the trunk by two crosspieces.
        foot, top, y1, y0 = 53, 60, 170, 70
        t.line(x(foot) - 1, y1, x(top) - 1, y0, "wood4"); t.line(x(foot), y1, x(top), y0, "wood3"); t.line(x(foot) + 1, y1, x(top) + 1, y0, "wood2")
        t.rect(x(foot) - 4, y1 - 1, 9, 4, "stone2"); t.rect(x(foot) - 4, y1 - 1, 9, 1, "stone4")
        t.rect(x(top) - 5, y0 - 1, 11, 3, "wood3"); t.rect(x(top) - 5, y0 - 1, 11, 1, "wood4")
        for y, k in ((104, 59), (112, 58)):
            t.line(x(k), y, x(42), y + 4, "wood3"); t.line(x(k), y + 1, x(42), y + 5, "wood1"); t.px(x(k), y, "yellow3")
    # Rope round the trunk, over her door, and a patch on the bark.
    for k in range(-47, 48):
        yy = 135 + round((1 - (k / 47) ** 2) * 3)
        t.px(88 + k, yy, "yellow2" if k % 3 else "yellow1"); t.px(88 + k, yy + 1, "yellow1")
    t.rect(73, 118, 11, 7, "wood4"); t.rect(73, 124, 11, 1, "wood2")
    t.pts([(74, 119), (82, 119), (74, 123), (82, 123)], "wood1")
    t.outline()
    return t


BULBS = ("yellow3", "pink2", "purple3", "yellow3", "grass4")


def strings(ropes):
    def draw(s, d):
        t = Cv(176, 176)
        n = 0
        for x0, y0, x1, y1, sag in ropes:
            for x in range(x0, x1 + 1):
                u = (x - x0) / (x1 - x0)
                y = round(y0 + (y1 - y0) * u + math.sin(u * math.pi) * sag)
                t.px(x, y, "wood0")
                if (x - x0) % 7 == 3:
                    b = BULBS[n % len(BULBS)]; n += 1
                    t.rect(x - 1, y + 1, 3, 3, b); t.px(x - 1, y + 1, "white3"); t.px(x, y + 4, b)
        return t
    return draw


D["trunk_lights_low"] = strings([(48, 74, 88, 70, 9), (88, 70, 128, 74, 9), (22, 62, 48, 74, 7), (128, 74, 154, 62, 7)])
D["trunk_lights_high"] = strings([(8, 46, 40, 38, 8), (40, 38, 88, 26, 10), (88, 26, 136, 38, 10), (136, 38, 168, 46, 8), (52, 26, 88, 12, 6), (88, 12, 124, 26, 6)])
