"""Dual-grid terrain sheets, decoration strips, cliffs and vines. Run through build.py."""
import math

import numpy as np

import rooms
from lib import Cv, c, cat, col, dark, mix, rng, save
from sizes import SEASONS

P = 8            # padding around a tile while computing edges
N = 16 + 2 * P
YY, XX = np.mgrid[0:N, 0:N] - P + 0.5   # pixel centres in tile space


def field(mask, square=False):
    """Signed distance (px) into the terrain for one dual-grid mask, on the padded grid."""
    return field_at(mask, XX, YY, square)


def field_at(mask, x, y, square=False):
    x, y = np.clip(x, 0, 16), np.clip(y, 0, 16)
    tl, tr, bl, br = [(mask >> i) & 1 for i in range(4)]
    n = tl + tr + bl + br
    big = np.full(np.shape(x), 99.0)
    if n == 0:
        return -big
    if n == 4:
        return big

    def corner(i):
        dx = x if i in (0, 2) else 16 - x
        dy = y if i in (0, 1) else 16 - y
        return np.minimum(8 - dx, 8 - dy) if square else 8 - np.hypot(dx, dy)
    on = [tl, tr, bl, br]
    if n == 1:
        return corner(on.index(1))
    if n == 3:
        return -corner(on.index(0))
    if tl and tr:
        return 8 - y
    if bl and br:
        return y - 8
    if tl and bl:
        return 8 - x
    if tr and br:
        return x - 8
    return np.maximum(corner(on.index(1)), corner(3 - on.index(1)))


def pts(name, step=4, jit=.9):
    """Jittered points, periodic in 16 px."""
    r = rng("pts", name)
    k = 16 // step
    return [((i + .5) * step + (r.random() * 2 - 1) * jit, (j + .5) * step + (r.random() * 2 - 1) * jit)
            for j in range(k) for i in range(k)]


def tufted(mask, name, rad=3.0, thr=1.0, step=4, jit=.9):
    """Edge built from overlapping round tufts, so it is chunky and joins across tiles."""
    d = field(mask)
    body = d > thr + rad
    for px, py in pts(name, step, jit):
        for ox in (-16, 0, 16):
            for oy in (-16, 0, 16):
                x, y = px + ox, py + oy
                if -P <= x <= 16 + P and -P <= y <= 16 + P and float(field_at(mask, np.float64(x), np.float64(y))) > thr:
                    body |= (XX - x) ** 2 + (YY - y) ** 2 <= rad * rad
    return body


def sh(m, dx, dy):
    """Shift a mask, clamping at the border."""
    o = np.roll(np.roll(m, dy, 0), dx, 1)
    if dy > 0: o[:dy] = m[:1]
    if dy < 0: o[dy:] = m[-1:]
    if dx > 0: o[:, :dx] = o[:, dx:dx + 1]
    if dx < 0: o[:, dx:] = o[:, dx - 1:dx]
    return o


def tileup(tex):
    a = tex.a if isinstance(tex, Cv) else tex
    return np.tile(a, (3, 3, 1))[16 - P:32 + P, 16 - P:32 + P].copy()


def sheet(fn):
    """fn(mask) -> padded RGBA array. Returns the 64x64 sheet as Cv."""
    s = Cv(64, 64)
    for m in range(1, 16):
        s.a[(m // 4) * 16:(m // 4) * 16 + 16, (m % 4) * 16:(m % 4) * 16 + 16] = fn(m)[P:P + 16, P:P + 16]
    return s


def tex(base, marks):
    """Periodic 16x16 texture. marks: list of (x, y, rows, key)."""
    t = Cv(16, 16, base)
    for x, y, rows, key in marks:
        for j, r in enumerate(rows):
            for i, ch in enumerate(r):
                if ch in key:
                    t.px((x + i) % 16, (y + j) % 16, key[ch])
    return t


def layer(name, t, rim, side, low, lip=2, rad=3.0, thr=.6, foam=None, shadow=70, topline=None, step=4, jit=.9):
    """A raised soft terrain: lit rim, darker side, south lip and a soft contact shadow."""
    def fn(mask):
        out = np.zeros((N, N, 4), np.uint8)
        b = tufted(mask, name, rad, thr, step, jit)
        if foam is not None:
            for k, colr in foam:
                g = b.copy()
                for _ in range(k):
                    g |= sh(g, 1, 0) | sh(g, -1, 0) | sh(g, 0, 1) | sh(g, 0, -1)
                out[g & ~b] = colr
        if shadow:
            s = b.copy()
            for k in range(1, lip + 2):
                s |= sh(b, 0, k)
            out[s & ~b] = c("ink", 0, shadow)
        for k in range(lip, 0, -1):
            out[sh(b, 0, k) & ~b] = col(low if k == lip and lip > 1 else side)
        around = (sh(b, 1, 0) | sh(b, -1, 0) | sh(b, 0, -1)) & ~b
        free = out[..., 3] < 255
        out[around & free] = col(topline or side)
        tx = tileup(t)
        out[b] = tx[b]
        r1 = b & ~(sh(b, 0, 1) & sh(b, 1, 0))
        out[r1] = col(rim)
        return out
    return sheet(fn)


# ------------------------------------------------------------------ grassy terrains

GRASSY = {
    # name: season -> (base, dim, light, side, low)
    "grass": dict(spring=("#a5d672", "#93c96b", "#c3e58b", "grass2", "grass1"),
                  summer=("#97cb6c", "#86bf68", "#b5db7c", "grass2", "grass1"),
                  autumn=("#c6c46a", "#b6b35f", "#dcd980", "#97924f", "#6f6c46"),
                  winter=("#e3ecee", "#d0e0e8", "#fbfcf8", "#a9c6d6", "#7fa3bd")),
    "meadow": dict(spring=("#b9de78", "#a6d270", "#d6ee98", "#8cc068", "#6fae62"),
                   summer=("#b1d673", "#9fca6d", "#cfe78c", "#84b964", "#69a85f"),
                   autumn=("#dfbf6b", "#d0a95f", "#efd587", "#b0864a", "#85633f"),
                   winter=("#eaf0ef", "#d8e5ea", "#fffdf5", "#afcad8", "#86a9c0")),
    "forest": dict(spring=("#7fb56e", "#70a868", "#98c97c", "forest1", "forest0"),
                   summer=("#6fa568", "#619963", "#88b978", "forest1", "forest0"),
                   autumn=("#b98a55", "#a9794d", "#d0a263", "#7f5842", "#5a4038"),
                   winter=("#cfdde4", "#bcd0db", "#e8f0f0", "#8fadc2", "#6889a8")),
    "jungle": dict(spring=("#56a561", "#4a985d", "#75ba68", "jungle1", "jungle0"),
                   summer=("#4b9a5e", "#408c59", "#69b064", "jungle1", "jungle0"),
                   autumn=("#7fa257", "#719351", "#9ab765", "#46694a", "#314f45"),
                   winter=("#86b3a0", "#77a595", "#a9cdb6", "#45776f", "#2f5a5c")),
}

TUFT = ["d.d", ".d."]


def grassy(name, season):
    base, dim, light, side, low = [col(v) if not v.startswith("#") else (int(v[1:3], 16), int(v[3:5], 16), int(v[5:7], 16), 255)
                                   for v in GRASSY[name][season]]
    k = {"d": dim, "l": mix(base, light, .55)}
    if name == "forest":
        marks = [(2, 2, ["dd", ".dd"], k), (10, 5, ["ll"], k), (6, 9, [".dd", "dd"], k), (13, 12, ["d.", "dd"], k), (3, 14, ["ll"], k)]
    elif name == "jungle":
        marks = [(1, 3, ["d..d", ".dd."], k), (9, 1, ["ll", ".l"], k), (8, 8, ["d..d", ".dd."], k), (13, 13, ["dd"], k), (3, 11, ["l", "l"], k)]
    else:
        marks = [(2, 3, TUFT, k), (10, 8, TUFT, k), (6, 13, ["d"], k), (13, 1, ["l"], k), (5, 8, ["l"], k)]
    t = tex(base, marks)
    return layer(name, t, light, side, low, lip=2, rad=3.1 if name != "jungle" else 3.4, thr=.4), (base, dim, light, side, low)


def deco8(fns):
    s = Cv(128, 16)
    for i, f in enumerate(fns):
        t = Cv(16, 16)
        f(t)
        s.blit(t, i * 16, 0)
    return s


def blades(t, x, y, n, a, b, r):
    """A tuft of n curved blades rooted at (x, y)."""
    for i in range(n):
        dx = i - (n - 1) / 2
        h = 5 - abs(dx) * .9 + r.random()
        t.curve([(x + dx * .7, y), (x + dx * 1.1, y - h * .6), (x + dx * 1.9, y - h)], a if i % 2 else b)


def flower(t, x, y, petal, heart, stem, big=False):
    t.pts([(x, y + 1), (x, y + 2), (x, y + 3), (x + 1, y + 3)], stem)
    if big:
        t.art(x - 1, y - 1, [".p.", "php", ".p."], dict(p=petal, h=heart))
        t.px(x - 1, y - 1, petal); t.px(x + 1, y - 1, petal)
        t.px(x - 1, y + 1, dark(col(petal))); t.px(x + 1, y + 1, dark(col(petal)))
    else:
        t.pts([(x - 1, y), (x + 1, y), (x, y - 1)], petal)
        t.px(x, y, heart)
        t.px(x, y + 1, dark(col(petal)))


def leaf(t, x, y, a, b):
    t.art(x, y, [".aa", "aab", "ab."], dict(a=a, b=b))


def pebble(t, x, y, ramp, w=4):
    t.rect(x, y, w, 2, f"{ramp}2"); t.rect(x + 1, y - 1, w - 2, 1, f"{ramp}3"); t.px(x, y, f"{ramp}3")
    t.rect(x, y + 2, w, 1, f"{ramp}1")


def grass_deco(name, season, cols):
    base, dim, light, side, low = cols
    r = rng("deco", name, season)
    m1, m2 = mix(base, side, .55), mix(base, side, .9)
    pal = dict(spring=[("pink2", "yellow2"), ("white3", "yellow2"), ("purple2", "yellow3"), ("yellow2", "orange2")],
               summer=[("white3", "yellow2"), ("red2", "yellow3"), ("yellow2", "orange1"), ("water3", "white3")],
               autumn=[("orange2", "yellow3"), ("red2", "yellow2"), ("purple3", "yellow2"), ("yellow3", "orange1")],
               winter=[("ice1", "white3"), ("white3", "yellow2"), ("ice1", "white3"), ("white3", "yellow2")])[season]
    if name == "jungle":
        pal = [("pink2", "yellow3"), ("orange2", "yellow3"), ("purple2", "white3"), ("red2", "yellow2")]
    if name == "forest" and season == "summer":
        pal = [("purple2", "yellow3"), ("white3", "yellow2"), ("water3", "white3"), ("pink2", "yellow3")]
    fallen = dict(spring=("pink3", "pink2"), summer=(m1, m2), autumn=("orange2", "orange1"), winter=("white3", "ice1"))[season]

    def tuft(n, two=False):
        def f(t):
            blades(t, 6 + r.randrange(3), 12, n, m1, m2, r)
            if two:
                blades(t, 12, 7, 3, m1, mix(m1, light, .5), r)
        return f

    def scatter(t):
        if name in ("forest", "jungle") or season in ("autumn", "winter"):
            leaf(t, 3, 4, *fallen); leaf(t, 10, 9, *(fallen if season != "autumn" else ("red2", "red1")))
        else:
            for x, y in ((4, 5), (11, 9), (6, 12)):
                t.pts([(x, y), (x + 1, y - 1), (x + 2, y)], m1)

    def fl(i, cnt):
        def f(t):
            p, h = pal[i]
            for x, y in [(5, 5), (11, 8), (6, 11)][:cnt]:
                flower(t, x, y, p, h, m2, big=(cnt < 3 or x == 5))
        return f

    def special(t):
        if name == "forest":
            for x, y, cc in ((4, 6, "red"), (10, 9, "red")):
                t.rect(x + 1, y + 2, 2, 3, "sand3"); t.px(x + 2, y + 4, "sand2")
                t.rect(x, y, 4, 2, f"{cc}2"); t.rect(x + 1, y - 1, 2, 1, f"{cc}2"); t.rect(x, y + 1, 4, 1, f"{cc}1"); t.px(x + 1, y, "white3")
        elif name == "jungle":
            for s in (-1, 1):
                for i in range(3):
                    t.curve([(8, 12), (8 + s * (3 + i), 5 + i * 2), (8 + s * (6 + i * .5), 8 + i * 2)], [m1, m2, dark(m2)][i])
        elif season == "winter":
            t.ell(8, 9, 4.5, 2.6, "white3"); t.ell(8.6, 10.2, 3.6, 1.6, "ice2")
        else:
            pebble(t, 4, 6, "stone"); pebble(t, 9, 10, "stone", 3)

    return deco8([tuft(3), tuft(5), tuft(4, True), scatter, special, fl(0, 3), fl(1, 2), fl(2, 3)])


# ------------------------------------------------------------------ bare grounds

def h(s):
    return (int(s[1:3], 16), int(s[3:5], 16), int(s[5:7], 16), 255)


def bare():
    out = {}
    s = h("#f1d9a8")
    k = {"d": h("#e6c994"), "l": h("#f9e8c0")}
    foam = [(4, c("water", 4, 110)), (3, c("water", 4, 150)), (2, c("white", 3, 235)), (1, h("#d9b684"))]
    out["sand"] = layer("sand", tex(s, [(2, 4, ["dd", "..dd"], k), (10, 10, ["dd.", "..d"], k), (12, 3, ["l"], k), (5, 12, ["l"], k)]),
                        h("#f9e8c0"), h("#d9b684"), "sand0.5", lip=1, rad=4.2, thr=.6, foam=foam, shadow=0, step=8, jit=1.2)
    d = h("#c0946a")
    k = {"d": h("#b0845d"), "l": h("#cfa679")}
    out["dirt"] = layer("dirt", tex(d, [(3, 2, ["dd", "dd"], k), (11, 6, ["l"], k), (6, 9, ["dd."], k), (12, 12, ["dd"], k), (2, 13, ["l"], k)]),
                        h("#d6b084"), h("#94694c"), h("#74503f"), lip=1, rad=3.2, thr=.7, shadow=0)
    d = h("#b9ab9c")
    k = {"d": h("#a99a8e"), "l": h("#cabdab")}
    out["rock"] = layer("rock", tex(d, [(1, 5, ["ddd", "...dd"], k), (2, 6, ["ll"], k), (9, 11, [".dd", "d"], k), (11, 2, ["ll"], k), (12, 13, ["l"], k)]),
                        h("#ddd0bb"), h("#857a7c"), h("#655d68"), lip=3, rad=2.8, thr=1.0, jit=1.1)
    d = h("#6a6680")
    k = {"d": h("#5e5a74"), "l": h("#79758f")}
    out["basalt"] = layer("basalt", tex(d, [(2, 3, ["dddd", "d"], k), (9, 9, ["ddd", "..d"], k), (3, 4, [".ll"], k), (12, 14, ["l"], k), (13, 2, ["d"], k)]),
                          h("#918ea6"), "basalt1", "basalt0", lip=3, rad=2.8, thr=1.0, jit=1.1)
    d = h("#837a93")
    k = {"d": h("#776e88"), "l": h("#91889f")}
    out["cave_floor"] = layer("cave_floor", tex(d, [(3, 3, ["dd", ".d"], k), (10, 10, ["ddd"], k), (11, 4, ["l"], k), (5, 12, ["ll"], k)]),
                              h("#a49bb0"), "ink1.5", "ink1", lip=2, rad=3.4, thr=.7)
    d = h("#c9e6f0")
    k = {"d": h("#bbdcea"), "l": h("#dff3f7")}
    out["ice"] = layer("ice", tex(d, [(2, 2, ["...l", "..l", ".l", "l"], k), (10, 9, ["..l", ".l", "l"], k), (8, 4, ["dd"], k), (4, 12, ["ddd"], k)]),
                       "ice3", "ice1", "ice0", lip=3, rad=3.0, thr=.8, jit=.6)
    d = h("#f4f6f3")
    k = {"d": h("#e4edf0"), "l": h("#fffdf5")}
    out["snow"] = layer("snow", tex(d, [(3, 4, ["dd", ".dd"], k), (10, 11, ["ddd"], k), (12, 3, ["l"], k)]),
                        "white3", "ice1.5", "ice0.5", lip=2, rad=3.4, thr=.5, jit=1.0)
    return out


# ------------------------------------------------------------------ paths, planks, floors

def stones(name="path", colors=("#d6c3a0", "#dfcdac", "#eaddbf"), gap="#b89c79", side="#8e7355", n=7):
    """Rounded paving stones; whole stones are kept or dropped at the edge so it looks laid by hand."""
    r = rng("stones", name)
    best = None
    for _ in range(300):  # spread seeds evenly on the torus
        p = [(r.random() * 16, r.random() * 16) for _ in range(n)]
        dm = min(min(abs(a[0] - b[0]), 16 - abs(a[0] - b[0])) ** 2 + min(abs(a[1] - b[1]), 16 - abs(a[1] - b[1])) ** 2
                 for i, a in enumerate(p) for b in p[:i])
        if best is None or dm > best[0]:
            best = (dm, p)
    seeds = [(x + ox, y + oy, i) for i, (x, y) in enumerate(best[1]) for ox in (-16, 0, 16) for oy in (-16, 0, 16)]
    dist = np.stack([np.hypot((XX - x), (YY - y) * 1.15) for x, y, _ in seeds])
    order = np.sort(dist, 0)
    own = np.argmin(dist, 0)
    stone = ((order[1] - order[0]) > 1.4) & (order[0] < 3.9)
    cs = [h(v) for v in colors]

    def fn(mask):
        out = np.zeros((N, N, 4), np.uint8)
        keep = np.zeros((N, N), bool)
        for i, (x, y, _) in enumerate(seeds):
            if float(field_at(mask, np.float64(x), np.float64(y))) > 2.6:
                keep |= own == i
        body = (keep & stone)
        d = field(mask)
        ground = body.copy()
        for _ in range(1):
            ground |= sh(ground, 1, 0) | sh(ground, -1, 0) | sh(ground, 0, 1) | sh(ground, 0, -1)
        ground |= tufted(mask, name, 2.4, 1.6)
        # The stones happen to end in one straight column on the east side: some pebbles spill over it, one is missing.
        for x, y, rad, out_by in ((8.2, 3.6, 2.6, -1), (8.0, 13.4, 2.1, -1)):
            for ox in (-16, 0, 16):
                for oy in (-16, 0, 16):
                    if float(field_at(mask, np.float64(x + ox), np.float64(y + oy))) > out_by and -P <= x + ox <= 16 + P and -P <= y + oy <= 16 + P:
                        ground |= (XX - x - ox) ** 2 + (YY - y - oy) ** 2 <= rad * rad
        if abs(float(field_at(mask, np.float64(8), np.float64(8.4)))) < 1:
            gone = (XX - 8) ** 2 + (YY - 8.4) ** 2 <= 4
            ground &= ~gone; body &= ~gone
        out[ground] = h(gap)
        low = sh(ground, 0, 1) & ~ground
        out[low] = h(side)
        for i, (x, y, k) in enumerate(seeds):
            m = body & (own == i)
            if not m.any():
                continue
            out[m] = cs[k % 2]
            out[m & ~sh(m, 0, 1)] = cs[2]
            out[m & ~sh(m, 0, -1)] = h("#c4ad8a")
        return out
    return sheet(fn)


def plank_tex():
    t = Cv(16, 16, h("#c4956a"))
    for y in (0, 8):
        t.rect(0, y, 16, 1, h("#dbb083"))
        t.rect(0, y + 7, 16, 1, h("#8d5d47"))
        t.rect(0, y + 6, 16, 1, h("#b5855d"))
    for x, y in ((5, 0),):
        t.rect(x, y, 1, 7, h("#9b6a4e")); t.px(x - 2, y + 3, h("#8d5d47")); t.px(x + 2, y + 3, h("#8d5d47"))
        t.rect((x + 5) % 16, y + 2, 3, 1, h("#b5855d")); t.rect((x + 8) % 13, y + 4, 2, 1, h("#b5855d"))
    return t


def boards(t, side, low, lip=4, rim="#e8c497", frame="#8d5d47"):
    tx = tileup(t)

    def fn(mask):
        out = np.zeros((N, N, 4), np.uint8)
        b = field(mask, True) > 0
        for k in range(1, lip + 2):
            out[sh(b, 0, k) & ~b] = c("ink", 0, 80)
        for k in range(lip, 0, -1):
            m = sh(b, 0, k) & ~b
            out[m] = h(side) if k < lip else h(low)
            if lip > 2:
                post = (np.floor(XX).astype(int) % 16 >= 6) & (np.floor(XX).astype(int) % 16 <= 9)
                m2 = sh(b, 0, k + 2) & ~b & post
                out[m2] = h("#75463a") if k < lip else h(low)
        out[b] = tx[b]
        out[b & ~sh(b, 1, 0)] = h(frame)
        out[b & ~sh(b, -1, 0)] = h(frame)
        out[b & ~sh(b, 0, 1)] = h(rim)
        return out
    return sheet(fn)


# ------------------------------------------------------------------ liquids (4 frames)

def liquid(name, texf, rim, rim2, rad=4.4, edge_shadow=None):
    fr = []
    for f in range(4):
        tx = tileup(texf(f))

        def fn(mask):
            out = np.zeros((N, N, 4), np.uint8)
            b = tufted(mask, name, rad, .3, 8, 1.2)
            out[b] = tx[b]
            r1 = b & ~(sh(b, 1, 0) & sh(b, -1, 0) & sh(b, 0, 1) & sh(b, 0, -1))
            if rim is not None:
                out[r1] = col(rim)
            if rim2 is not None:
                i = b & ~r1
                r2 = i & ~(sh(i, 1, 0) & sh(i, -1, 0) & sh(i, 0, 1) & sh(i, 0, -1))
                out[r2] = col(rim2)
            return out
        fr.append(sheet(fn))
    s = Cv(64, 256)
    for i, f in enumerate(fr):
        s.a[i * 64:i * 64 + 64] = f.a
    return s


def wave(t, x, y, w, color):
    """A little rippled arc."""
    for i in range(w):
        t.px((x + i) % 16, (y - (1 if 0 < i < w - 1 else 0)) % 16, color)


def liquids():
    out = {}
    sway = [0, 1, 2, 1]
    b = h("#4ba6c4")

    def water(f):
        t = Cv(16, 16, b)
        s = sway[f]
        wave(t, 2 + s, 5, 5, h("#5cb3cc")); wave(t, 10 - s, 13, 5, h("#5cb3cc"))
        t.rect((9 + s) % 16, 3, 2, 1, h("#449cbc")); t.rect((3 - s) % 16, 11, 3, 1, h("#449cbc"))
        return t
    out["water"] = liquid("water", water, h("#69c1d2"), h("#54adc8"))

    def deep(f):
        t = Cv(16, 16, h("#37759f"))
        s = sway[f]
        wave(t, 3 - s, 6, 5, h("#417fa9")); wave(t, 9 + s, 14, 6, h("#417fa9"))
        t.rect((11 - s) % 16, 5, 3, 1, h("#316c97")); t.rect((2 + s) % 16, 11, 2, 1, h("#316c97"))
        return t
    out["deep"] = liquid("deep", deep, None, None)

    def spring(f):
        t = Cv(16, 16, h("#86d5cd"))
        s = sway[f]
        wave(t, 2 + s, 6, 6, h("#a5e4d8")); wave(t, 9 - s, 13, 5, h("#a5e4d8"))
        t.rect((10 + s) % 16, 3, 3, 1, h("#78c9c4"))
        return t
    out["hot_spring"] = liquid("hot_spring", spring, h("#c4f0e0"), h("#a5e4d8"))

    def lava(f):
        t = Cv(16, 16, h("#ef8a42"))
        s = sway[f]
        wave(t, 1 + s, 4, 6, h("#f7a95a")); wave(t, 9 - s, 12, 5, h("#f7a95a"))
        t.rect((9 + s) % 16, 6, 4, 1, h("#dd7a3e")); t.rect((2 - s) % 16, 10, 3, 1, h("#dd7a3e")); t.rect((3 - s) % 16, 11, 3, 1, h("#dd7a3e"))
        return t
    out["lava"] = liquid("lava", lava, "yellow2", "orange3")
    return out


def foam():
    """Animated surf drawn over water/deep along every shore. Mask bit = corner is not liquid."""
    s = Cv(64, 256)
    for f in range(4):
        reach = [2.0, 3.0, 4.0, 3.0][f]

        def fn(mask):
            out = np.zeros((N, N, 4), np.uint8)
            d = field(mask) + .8 * np.sin((XX + YY) * math.tau / 16 + f * .8) + .5 * np.sin((XX - YY) * math.tau / 8)
            out[(d > -reach - 3.2) & (d <= 0)] = c("water", 4, 90)
            out[(d > -reach - 1.2) & (d <= 0)] = c("water", 4, 150)
            line = (d > -reach - 1.2) & (d <= -reach)
            gaps = (np.floor(XX * 1.0 + YY * 1.0).astype(int) % 8) < 6
            out[line & gaps] = c("white", 3, 235)
            return out
        s.a[f * 64:f * 64 + 64] = sheet(fn).a
    return s


def liquid_deco(kind):
    s = Cv(128, 64)
    lt = {"water": h("#8fd9dc"), "deep": h("#5b98bd"), "hot_spring": c("white", 3), "lava": c("yellow", 3)}[kind]
    md = {"water": h("#69c1d2"), "deep": h("#4a88b0"), "hot_spring": h("#c4f0e0"), "lava": c("yellow", 2)}[kind]
    for f in range(4):
        sw = [0, 1, 2, 1][f]
        ts = [Cv(16, 16) for _ in range(8)]
        t = ts[0]; t.rect(3 + sw, 6, 6, 1, md); t.rect(5 + sw, 5, 3, 1, lt)
        t = ts[1]; t.rect(7 - sw + 2, 10, 5, 1, md); t.rect(3 + sw, 4, 3, 1, md)
        t = ts[2]; t.rect(3 + sw, 9, 8, 1, md); t.rect(5 + sw, 8, 4, 1, lt); t.rect(8 + sw, 11, 3, 1, md)
        t = ts[3]
        for x, y, p in ((4, 4, 0), (11, 9, 2)):  # sparkle
            q = (f + p) % 4
            if q == 1:
                t.px(x, y, lt)
            if q == 2:
                t.pts([(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], lt); t.px(x, y, "white3")
            if q == 3:
                t.px(x, y, md)
        t = ts[4]; t.rect(5 - sw + 2, 5, 4, 1, md); t.rect(6 - sw + 2, 12, 6, 1, md); t.rect(8 - sw + 2, 11, 2, 1, lt)
        t = ts[5]; rad = [1, 2.4, 4, 5.6][f]  # ring
        if kind == "lava":
            t.ell(8, 9, 1 + f * .8, 1 + f * .7, "orange3"); t.ell(8, 9, max(.5, f * .8), max(.5, f * .7), "yellow3" if f < 3 else "red1")
        else:
            m = t.m_ell(8, 8, rad, rad * .55); m2 = t.m_ell(8, 8, max(.1, rad - 1), max(.1, rad * .55 - 1))
            t.put(m & ~m2, lt if f < 2 else md)
        t = ts[6]
        if kind in ("water", "deep"):  # fish silhouette drifting
            fc = h("#3f92b2") if kind == "water" else h("#2d6590")
            t.ell(6 + sw, 8, 3.4, 1.6, fc); t.pts([(2 + sw, 7), (2 + sw, 9), (1 + sw, 6 + f % 2), (1 + sw, 10 - f % 2)], fc)
        else:
            for i, (x, y) in enumerate(((5, 11), (9, 9), (11, 12))):
                yy = y - (f + i) % 4 * 2
                t.px(x, yy, lt); t.px(x + 1, yy, md)
        t = ts[7]
        if kind == "water":  # sunken pebbles and weed
            t.ell(6, 10, 3, 1.6, h("#4397b8")); t.ell(11, 7, 2, 1.2, h("#4397b8")); t.curve([(9, 13), (9 + sw, 10), (10 + sw, 7)], h("#3f9aa6"))
        elif kind == "deep":
            t.rect(4 + sw, 7, 8, 1, md); t.rect(6 + sw, 6, 4, 1, md)
        else:
            t.rect(4 + sw, 7, 7, 1, md); t.rect(6 + sw, 6, 3, 1, lt)
        for i, q in enumerate(ts):
            s.blit(q, i * 16, f * 16)
    return s


def ground_deco():
    out = {}
    r = rng("ground")

    def ripple(cc):
        def f(t):
            wave(t, 3, 6, 5, h(cc)); wave(t, 7, 10, 6, h(cc))
        return f

    def specks(cc, l):
        def f(t):
            for x, y in ((4, 4), (11, 6), (6, 11), (12, 12)):
                t.px(x, y, h(cc)); t.px(x + 1, y, h(cc)); t.px(x, y - 1, h(l))
        return f

    def peb(ramp):
        def f(t):
            pebble(t, 4, 6, ramp); pebble(t, 10, 11, ramp, 3)
        return f

    def shell(t):
        t.art(5, 5, [".hhh.", "hplph", "plplp", ".ppp.", "..d.."], dict(h="pink3", p="pink2", l="white3", d="pink1"))

    def star(t):
        t.art(5, 5, ["...o...", "..olo..", "ooolooo", ".ooooo.", ".oo.oo.", ".d...d."], dict(o="orange2", l="orange3", d="orange1"))

    def drift(t):
        t.line(3, 10, 12, 7, "wood2", 2); t.line(3, 9, 11, 6, "wood4"); t.px(9, 5, "wood3"); t.px(10, 4, "wood3")

    def crack(cc, l):
        def f(t):
            t.pts([(3, 5), (4, 6), (5, 6), (6, 7), (7, 8), (7, 9), (8, 10), (9, 10), (10, 9), (11, 9), (6, 9), (5, 10)], h(cc))
            t.pts([(4, 7), (5, 7), (8, 11), (9, 11)], h(l))
        return f

    def twocol(cc):
        def f(t):
            t.ell(8, 8, 4.6, 3, h(cc))
        return f

    def sprig(a, b):
        def f(t):
            blades(t, 8, 12, 4, a, b, r)
        return f

    def crater(cc, l):
        def f(t):
            t.ell(8, 8, 3.6, 2.2, h(cc)); t.rect(5, 10, 7, 1, h(l))
        return f

    def cryst(a):
        def f(t):
            t.art(4, 4, ["...l....", "..lmd...", "..lmd.l.", "l.lmdlmd", "mdlmdlmd", ".dddddd."], dict(l=f"{a}3", m=f"{a}2", d=f"{a}1"))
        return f

    def prints(cc):
        def f(t):
            for x, y in ((3, 11), (7, 8), (10, 4)):
                t.pts([(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1), (x - 1, y - 1), (x + 1, y - 1)], h(cc))
        return f

    def shine(l):
        def f(t):
            for i in range(6):
                t.px(4 + i, 10 - i, l); t.px(6 + i, 11 - i, l)
        return f
    out["sand"] = [ripple("#e3c58f"), specks("#d9b684", "#f9e8c0"), ripple("#dfc08a"), peb("sand"), sprig("grass2", "grass3"), shell, star, drift]
    out["dirt"] = [specks("#a57c58", "#d6b084"), peb("sand"), crack("#a57c58", "#cfa679"), specks("#a57c58", "#d6b084"), twocol("#b68b62"), sprig("grass2", "grass3"), peb("stone"), prints("#a87f5a")]
    out["rock"] = [crack("#978a82", "#cabdab"), specks("#978a82", "#ddd0bb"), crack("#978a82", "#cabdab"), peb("stone"), twocol("#c4b7a6"), sprig("grass2", "grass3"), sprig("yellow1", "yellow2"), peb("sand")]
    out["basalt"] = [crack("#4f4b64", "#7f7b95"), specks("#4f4b64", "#8a8798"), crack("#4f4b64", "#7f7b95"), peb("basalt"), crater("#565270", "#8a8798"),
                     lambda t: (crack("#c96a3a", "#5e5a74")(t)), sprig("red1", "red2"), lambda t: (crater("#c96a3a", "#8a8798")(t), t.ell(8, 8, 2, 1, "yellow2"))]
    out["cave_floor"] = [crack("#6b627d", "#968da4"), specks("#6b627d", "#a49bb0"), peb("ink"), twocol("#8c839b"), crater("#746b86", "#988fa6"), cryst("purple"), cryst("teal"), sprig("teal2", "teal3")]
    out["ice"] = [shine("ice3"), crack("#a9cfe2", "#eefaf8"), shine("ice3"), twocol("#d6eef5"), crack("#a9cfe2", "#eefaf8"), specks("#a9cfe2", "#fffdf5"), cryst("ice"), prints("#b5d8e8")]
    out["snow"] = [ripple("#dbe7ed"), specks("#d3e2ea", "#fffdf5"), ripple("#dbe7ed"), twocol("#fffdf5"), prints("#d0e0e9"), cryst("ice"), sprig("forest2", "forest3"), peb("stone")]
    out["path"] = [sprig("grass1", "grass2"), specks("#a58a6b", "#ecdfc2"), sprig("grass2", "grass3"), lambda t: t.pts([(3, 7), (4, 8), (5, 8), (11, 4), (12, 5)], "grass2"), specks("#a58a6b", "#ecdfc2"),
                   lambda t: flower(t, 8, 7, "white3", "yellow2", "grass2"), lambda t: flower(t, 7, 6, "pink2", "yellow3", "grass2"), lambda t: leaf(t, 7, 7, "orange2", "orange1")]
    knot = lambda t: (t.rect(6, 3, 4, 2, h("#a97a58")), t.rect(7, 3, 2, 1, h("#8d5d47")))
    nail = lambda t: t.pts([(4, 4), (11, 4), (4, 12), (11, 12)], h("#7a4c3c"))
    grain = lambda t: (t.rect(3, 3, 7, 1, h("#b5855d")), t.rect(6, 12, 6, 1, h("#b5855d")))
    out["plank"] = [knot, nail, grain, grain, nail, knot, lambda t: (t.rect(4, 11, 5, 2, h("#8d5d47")), t.rect(5, 11, 3, 1, h("#a97a58"))), lambda t: t.pts([(3, 7), (4, 7), (5, 7), (4, 6)], "grass2")]
    return {k: deco8(v) for k, v in out.items()}


# ------------------------------------------------------------------ cliffs and vines

def rockwall(w, hh, seed, tones, base=False):
    """Stacked, rounded blocks of rock, periodic in x when w is a multiple of 16."""
    t = Cv(w, hh, tones[0])
    r = rng("rockwall", seed)
    y = -2
    row = 0
    while y < hh:
        bh = [7, 6, 8][row % 3]
        x = -r.randrange(6)
        x0 = x
        while x < w + x0:
            bw = min(r.choice([7, 9, 10, 12]), w + x0 - x)
            if w + x0 - (x + bw) < 5:
                bw = w + x0 - x
            for ox in (0, w):
                q = Cv(bw, bh)
                q.rect(0, 0, bw - 1, bh - 1, tones[1])
                q.rect(1, 0, bw - 3, 1, tones[3]); q.rect(0, 1, 1, bh - 3, tones[2]); q.rect(1, 1, bw // 2, max(1, bh // 2 - 1), tones[2])
                for cx, cy in ((0, 0), (bw - 2, 0), (0, bh - 2), (bw - 2, bh - 2)):
                    q.px(cx, cy, tones[0])
                t.blit(q, x + ox, y)
            x += bw
        y += bh
        row += 1
    return t


# suffix: (face tones dark -> light, flat top, its marks dark/light, lit rim, side, low, outline, foot tint)
CLIFF = {
    "": (["#665d69", "#8d8286", "#a79a95", "#c9bba9"], "#c2b5a3", "#b1a395", "#d2c6b2", "#e6dac3", "#857a7c", "#655d68", "#4f4757", "#7b8a62"),
    "_basalt": (["#37334a", "#514c64", "#69637a", "#8f88a0"], "#7d768c", "#6e677e", "#908aa0", "#ada6ba", "#4d4860", "#37334a", "#2a2639", "#9a5648"),
    "_snow": (["#5f7089", "#8597ac", "#a5b6c5", "#cfdde4"], "#eef3f3", "#d9e6eb", "#fffdf5", "#fffdf5", "#9db7c9", "#7089a3", "#495a75", "#e3ecee"),
}


def cliffs(kind=""):
    tn, flat, dk, lt, rim, side, low, line, foot = CLIFF[kind]
    tones = [h(q) for q in tn]
    top = tex(h(flat), [(2, 3, ["ddd", "...d"], {"d": h(dk)}), (9, 10, ["dd", ".dd"], {"d": h(dk)}), (11, 3, ["ll"], {"l": h(lt)}), (4, 13, ["l"], {"l": h(lt)})])
    cl = layer("cliff", top, h(rim), h(side), h(low), lip=2, rad=3.0, thr=.9, jit=1.1)
    # columns: left end, middle, right end, free-standing pillar
    face = Cv(64, 32)
    mid = rockwall(16, 32, "cliff7", tones)
    for i in range(4):
        face.blit(mid, i * 16, 0)
    # lit lip on top, damp moss and rubble at the foot
    for x in range(64):
        k = [2, 2, 3, 3, 2, 2, 1, 1, 2, 3, 4, 3, 2, 1, 1, 2][x % 16] + (2 if kind == "_snow" else 0)
        face.rect(x, 0, 1, k, h(flat)); face.px(x, k, h(rim) if kind != "_snow" else h(side)); face.px(x, k + 1, tones[0])
        b = [2, 3, 3, 2, 1, 1, 2, 3, 4, 3, 2, 2, 1, 1, 1, 2][x % 16]
        face.rect(x, 32 - b, 1, b, tones[0])
        if b > 2:
            face.px(x, 32 - b, h(foot))
    ed = [2, 1, 1, 0, 0, 1, 2, 2, 1, 1, 0, 1, 1, 2, 1, 1] * 2
    for y in range(32):
        e = ed[y]
        for x0, d in ((0, 1), (47, -1), (48, 1), (63, -1)):
            for i in range(e):
                face.a[y, x0 + d * i] = 0
            face.px(x0 + d * e, y, h(line))
            if d == 1:
                if y > 4:
                    face.px(x0 + 1 + e, y, tones[3])
            else:
                for i in range(1, 4):  # the side away from the light
                    if y > 4 and (i < 3 or y % 3):
                        face.px(x0 - e - i, y, tones[0] if i < 3 else tones[1])
    return cl, face


def ridge(kind=""):
    """Broken rock along vertical cliff edges: 6 columns of 24 px (left edge, right edge, both; then the same as the
    first tile of a run) x 4 rows, continuous downwards every 4 tiles. Cells overhang the tile by 4 px on each side."""
    tn, flat, dk, lt, rim, side, low, line, foot = CLIFF[kind]
    t0, t1, t2, t3 = [h(q) for q in tn]
    cap = h(rim)
    out = Cv(144, 64)
    H64 = 64
    for col_, (xa, xb) in enumerate(((2, 17), (7, 22), (2, 22))):
        r = rng("ridge", col_)
        chunks, y = [], 0
        while y < H64 - 4:
            step = min(r.choice([8, 10, 11, 13]), H64 - y)
            if H64 - y - step < 7:
                step = H64 - y
            w = xb - xa
            ja, jb = r.randrange(4), r.randrange(4)
            if col_ == 0: jb = r.randrange(6)
            if col_ == 1: ja = r.randrange(6)
            if col_ == 2 and r.random() < .6:  # two stones side by side
                k = xa + r.randrange(8, 13)
                pair = [(xa + ja, k + 1, y, step, r.uniform(.45, .65), r.random()), (k - 1, xb - jb, y + r.randrange(-3, 4), step, r.uniform(.4, .6), r.random())]
                chunks += pair if r.random() < .5 else pair[::-1]
            else:
                chunks.append((xa + ja, xb - jb, y, step, r.uniform(.42, .62), r.random()))
            y += step
        for capped in (False, True):
            for row in range(4):
                big = Cv(24, H64 + 48)
                oy = 24
                for lap in (-1, 0, 1):
                    for x0, x1, y0, step, crest, q in chunks:
                        yy = y0 + lap * H64
                        if capped and yy < row * 16:
                            continue
                        if yy > row * 16 + 20 or yy + step + 8 < row * 16 - 4:
                            continue
                        Y = yy - row * 16 + oy
                        hh = step + 5
                        g = Cv(24, H64 + 48)
                        xm = x0 + (x1 - x0) * crest
                        body = [(x0 + 2, Y + 2), (xm - 1, Y), (x1 - 3, Y + 1), (x1, Y + 5), (x1 - 1, Y + hh - 3), (x1 - 4, Y + hh), (x0 + 3, Y + hh), (x0, Y + hh - 4), (x0, Y + 5)]
                        g.poly(body, t1)
                        on = g.on()
                        X, YY = g.grid()
                        # lit left slope, crest, darker right slope split by a jagged line
                        jag = xm + ((YY + int(q * 7)) % 5 > 2) * 1.0 + (YY - Y) * .12
                        g.put(on & (X < jag), t2)
                        g.put(on & (X >= jag + 3 + (YY % 4 > 1)), t0)
                        g.put(on & (YY <= Y + 2 + ((X + int(q * 9)) % 5 > 2)) & (X < x1 - 3), cap if kind != "" else t3)
                        g.put(on & (YY == Y + 4) & (X > x0 + 1) & (X < xm - 2), t3)
                        if kind == "_snow":
                            g.put(on & (YY <= Y + 4 + ((X + int(q * 5)) % 6 > 3)) & (X < x1 - 2), h(flat))
                            g.put(on & (YY <= Y + 1) & (X < x1 - 3), cap)
                        g.put(on & (X <= x0 + 1) & (YY > Y + 4), t3)
                        cx = int(x0 + 4 + q * 3); cy = int(Y + 7)
                        if hh > 14:
                            g.pts([(cx, cy), (cx + 1, cy + 1), (cx + 1, cy + 2), (cx + 2, cy + 3)], t1); g.px(cx + 3, cy + 4, t0)
                        g.outline(color=h(line))
                        big.blit(g, 0, 0)
                if col_ != 0:  # shadow on the ground to the right
                    on = big.on()
                    sh_ = (np.roll(on, (1, 2), (0, 1)) | np.roll(on, (2, 1), (0, 1))) & ~on
                    sh_[:, :8] = False
                    big.a[sh_] = c("ink", 0, 80)
                cell = Cv(24, 16); cell.a[:] = big.a[oy:oy + 16]
                out.a[row * 16:row * 16 + 16, (col_ + 3 * capped) * 24:(col_ + 3 * capped) * 24 + 24] = cell.a
    return out


def vines():
    v = Cv(16, 16)
    for x, s in ((3, 0), (8, 2), (12, 5)):
        for y in range(16):
            xx = x + round(math.sin((y + s) * math.tau / 16) * 1.2)
            v.px(xx, y, "jungle0"); v.px(xx + 1, y, "jungle1")
        for y in (1 + s, 9 + s):
            side = 1 if (y // 4) % 2 else -1
            xx = x + round(math.sin((y + s) * math.tau / 16) * 1.2) + (2 if side > 0 else -3)
            for j, row in enumerate([".ll", "lmm", "md."] if side < 0 else ["ll.", "mml", ".dm"]):
                for i, ch in enumerate(row):
                    if ch != ".":
                        v.px((xx + i) % 16, (y + j) % 16, {"l": "jungle3", "m": "jungle2", "d": "jungle1"}[ch])
    return v


# ------------------------------------------------------------------ interiors

def floorings():
    out = {}

    def planks(a, b, d, l):
        t = Cv(32, 32, h(a))
        for j in range(4):
            y = j * 8
            if j % 2:
                t.rect(0, y, 32, 8, h(b))
            t.rect(0, y, 32, 1, h(l)); t.rect(0, y + 7, 32, 1, h(d))
            x = [7, 23, 14, 30][j]
            t.rect(x, y, 1, 7, h(d))
            t.rect((x + 5) % 28, y + 3, 5, 1, mix(h(a), h(d), .35)); t.rect((x + 14) % 26, y + 5, 4, 1, mix(h(a), h(d), .35))
        return t
    out["floor_plank"] = planks("#d2a273", "#c9986b", "#9d6c50", "#e3b98a")
    out["floor_dark_plank"] = planks("#8f5d49", "#865544", "#5c3836", "#a5715a")

    def tiles(cs, line, lt, s=16):
        t = Cv(32, 32, h(line))
        for j in range(32 // s):
            for i in range(32 // s):
                a = h(cs[(i + j) % len(cs)])
                t.rect(i * s, j * s, s - 1, s - 1, a); t.rect(i * s, j * s, s - 1, 1, mix(a, h(lt), .6)); t.rect(i * s, j * s, 1, s - 1, mix(a, h(lt), .6))
        return t
    out["floor_tile"] = tiles(["#e6d9c0", "#dccdb2"], "#b9a68c", "#fffdf5", 8)
    out["floor_checker"] = tiles(["#f5f2ea", "#7fbdbb"], "#8b9aa8", "#fffdf5")
    m = Cv(32, 32, h("#7fb06a"))
    r = rng("moss")
    for i in range(14):
        x, y = r.randrange(32), r.randrange(32)
        for ox in (-32, 0, 32):
            for oy in (-32, 0, 32):
                m.ell(x + ox, y + oy, 3.5, 2.6, h("#8cbd72") if i % 2 else h("#74a563"))
    for x, y in ((6, 6), (20, 11), (12, 22), (27, 27)):
        m.px(x, y, "white3"); m.px(x + 1, y, "yellow2")
    out["floor_moss"] = m
    s = Cv(32, 32, h("#f1d9a8"))
    for x, y, w in ((3, 5, 9), (18, 9, 10), (8, 16, 8), (22, 22, 7), (2, 27, 10)):
        for i in range(w):
            s.px((x + i) % 32, y - (1 if 1 < i < w - 2 else 0), h("#e3c58f"))
            s.px((x + i) % 32, y + 1 - (1 if 1 < i < w - 2 else 0), h("#f9e8c0"))
    s.art(14, 4, [".p.", "ppp", ".d."], dict(p="pink3", d="pink2"))
    out["floor_sand"] = s
    q = Cv(32, 32, h("#8a8799"))
    for i, (x, y, w, hh) in enumerate(((0, 0, 14, 10), (14, 0, 18, 10), (0, 10, 9, 12), (9, 10, 13, 12), (22, 10, 10, 12), (0, 22, 18, 10), (18, 22, 14, 10))):
        a = h(["#b4b1ba", "#bdbac1", "#aeabb6"][i % 3])
        q.rect(x, y, w - 1, hh - 1, a); q.rect(x + 1, y, w - 3, 1, h("#d2d0d5")); q.rect(x, y + 1, 1, hh - 3, h("#c7c4cb"))
        q.rect(x + 1, y + hh - 2, w - 2, 1, h("#a19eac"))
        for cx, cy in ((x, y), (x + w - 2, y), (x, y + hh - 2), (x + w - 2, y + hh - 2)):
            q.px(cx, cy, h("#8a8799"))
    out["floor_stone"] = q

    def carpet(b, d, l, g):
        t = Cv(32, 32, h(b))
        for i in range(2):
            for j in range(2):
                x, y = i * 16 + 8, j * 16 + 8
                cc = h(l) if (i + j) % 2 == 0 else h(d)
                t.poly([(x, y - 4), (x + 5, y), (x, y + 4), (x - 4, y)], cc); t.pts([(x, y), (x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)], h(g))
        for i in range(0, 32, 16):
            for k in range(16):
                t.px((i + k) % 32, k, h(d)) if k % 4 == 0 else None
                t.px((i - k) % 32, k + 16, h(d)) if k % 4 == 0 else None
        return t
    out["floor_carpet_red"] = carpet("#c25356", "#a83c4b", "#d97066", "#fbc878")
    out["floor_carpet_blue"] = carpet("#4a86ad", "#3a6d97", "#65a5c2", "#f5f2ea")
    cl = Cv(32, 32, h("#a9d3ea"))
    for x, y, w in ((6, 7, 1.1), (22, 14, 1.3), (9, 24, 1.2), (27, 29, .8)):
        for ox in (-32, 0, 32):
            for oy in (-32, 0, 32):
                for col_, dy in (("#d3e9f4", 1.5), ("#fffdf5", 0)):
                    for dx, ddy, rr in ((-4, 1, 2.6), (0, -.5, 3.8), (4, 1, 2.8)):
                        cl.ell(x + ox + dx * w, y + oy + ddy + dy, rr * w, rr * w * .8, h(col_))
    out["floor_cloud"] = cl
    return out | {k: f() for k, f in rooms.FLOORS.items()}


def wallpapers():
    out = {}

    def frame(t, rail="wood3", skirt="wood2", dado=None):
        """Picture rail, optional dado panelling and a skirting board."""
        if dado:
            a, b, l = dado
            t.rect(0, 20, 32, 9, h(a))
            for x in range(0, 32, 8):
                t.rect(x, 20, 1, 9, h(b)); t.rect(x + 1, 20, 1, 9, h(l))
            t.rect(0, 19, 32, 1, h(l)); t.rect(0, 20, 32, 1, h(b))
        t.rect(0, 0, 32, 2, rail); t.rect(0, 0, 32, 1, dark(col(rail))); t.rect(0, 2, 32, 1, dark(t.get(1, 6), 1) if t.get(1, 6)[:3] else skirt)
        t.rect(0, 28, 32, 4, skirt); t.rect(0, 28, 32, 1, dark(col(skirt), -1)); t.rect(0, 31, 32, 1, dark(col(skirt)))
        return t
    D = ("#d9b88c", "#bd9669", "#ecd2a8")
    out["wall_plain"] = frame(Cv(32, 32, h("#f3e6cb")), dado=D)
    t = Cv(32, 32, h("#f3e0cf"))
    for x in range(0, 32, 8):
        t.rect(x, 0, 4, 32, h("#e9b7ac")); t.rect(x, 0, 1, 32, h("#f0cbbf"))
    out["wall_stripe"] = frame(t)
    t = Cv(32, 32, h("#dfe8c4"))
    for x, y, f in ((3, 5, 0), (19, 5, 1), (11, 14, 1), (27, 14, 0), (3, 22, 0), (19, 22, 1)):
        rows = [".ll..", "lmm..", ".mdl.", "..dml", "..d.."] if not f else ["..ll.", "..mml", ".ldm.", "lmd..", "..d.."]
        t.art(x, y, rows, dict(l="grass3", m="grass2", d="grass1"))
    out["wall_leaf"] = frame(t)
    t = Cv(32, 32, h("#bfe0df"))
    for x, y, a in ((4, 6, "pink"), (20, 6, "orange"), (12, 14, "yellow"), (28, 14, "pink"), (4, 21, "orange"), (20, 21, "yellow")):
        for i, row in enumerate([".hhh.", "hphph", "hphph", ".ppp.", "..p.."]):
            for j, ch in enumerate(row):
                if ch != ".":
                    t.px((x + j) % 32, y + i, f"{a}3" if ch == "h" else f"{a}2")
    out["wall_shell"] = frame(t, "white2", "white1")
    t = rockwall(32, 32, "wallstone", [h("#74718a"), h("#9b98a8"), h("#b0adb8"), h("#cfccd2")])
    t.rect(0, 0, 32, 1, "stone0"); t.rect(0, 30, 32, 2, "stone0")
    out["wall_stone"] = t
    t = Cv(32, 32, h("#3d4a80"))
    for x, y, b in ((5, 6, 1), (21, 9, 1), (13, 16, 1), (28, 20, 1), (4, 23, 0), (14, 7, 0), (29, 5, 0), (22, 23, 0), (8, 13, 0)):
        if b:
            t.pts([(x, y - 2), (x, y - 1), (x - 1, y), (x - 2, y), (x + 1, y), (x + 2, y), (x, y + 1), (x, y + 2)], "yellow2"); t.px(x, y, "yellow3")
        else:
            t.px(x, y, "ice2")
    out["wall_star"] = frame(t, "purple2", "purple1")
    t = Cv(32, 32, h("#8f4b43"))
    for j in range(8):
        for i in range(-1, 3):
            x = i * 12 + (0 if j % 2 else 6)
            x = i * 16 + (0 if j % 2 else 8)
            a = h("#c06d56") if (i + j) % 3 else h("#b2604d")
            for ox in (0, 32):
                t.rect(x + ox, j * 4, 15, 3, a); t.rect(x + ox, j * 4, 15, 1, h("#d38769"))
    t.rect(0, 28, 32, 4, "brown1"); t.rect(0, 28, 32, 1, "brown2")
    out["wall_brick"] = t
    t = Cv(32, 32, h("#c08a5f"))
    for x in range(0, 32, 8):
        t.rect(x, 0, 1, 32, h("#8b5a45")); t.rect(x + 1, 0, 1, 32, h("#d8a878"))
        y = [6, 15, 10, 20][x // 8]
        t.rect(x + 4, y, 2, 3, h("#a06f4f")); t.px(x + 4, y + 1, h("#8b5a45")); t.rect(x + 3, (y + 9) % 26, 1, 5, h("#b27d56"))
    out["wall_wood"] = frame(t, "wood2", "wood1")
    t = Cv(32, 32, h("#f0dcb2"))
    dino = ["....kk..", "....kwk.", "....kkk.", "k..kk...", "kkkkkk..", ".kkkk...", ".k..k..."]
    for x, y, a, f in ((3, 5, "teal2", 0), (19, 5, "orange2", 1), (11, 13, "purple2", 1), (27, 13, "teal2", 0), (3, 20, "orange2", 0), (19, 20, "purple2", 1)):
        for i, row in enumerate(dino):
            for j, ch in enumerate(row[::-1] if f else row):
                if ch != ".":
                    t.px((x + j) % 32, y + i, a if ch == "k" else "white3")
    out["wall_dino"] = frame(t)
    t = Cv(32, 32, h("#8db9d8"))
    for x, y in ((8, 8), (24, 15), (8, 22)):
        t.pts([(x, y - 3), (x, y - 2), (x, y - 1), (x, y), (x, y + 1), (x, y + 2), (x, y + 3), (x - 3, y), (x - 2, y), (x - 1, y), (x + 1, y), (x + 2, y), (x + 3, y),
               (x - 2, y - 2), (x + 2, y - 2), (x - 2, y + 2), (x + 2, y + 2)], "ice3")
    for x, y in ((18, 6), (28, 24), (2, 14), (17, 23)):
        t.px(x, y, "white3")
    out["wall_snow"] = frame(t, "white2", "white1")
    return out | {k: f(frame) for k, f in rooms.WALLS.items()}


def build():
    for n in GRASSY:
        for s in SEASONS:
            sh_, cols = grassy(n, s)
            save(sh_.img(), f"{n}_{s}.png")
            save(grass_deco(n, s, cols).img(), f"{n}_deco_{s}.png")
            if s == "summer":
                save(sh_.img(), f"{n}.png")
                save(grass_deco(n, s, cols).img(), f"{n}_deco.png")
    for n, t in bare().items():
        save(t.img(), f"{n}.png")
    save(stones().img(), "path.png")
    save(boards(plank_tex(), "#8d5d47", "#5a3836").img(), "plank.png")
    fl = floorings()
    ft = Cv(16, 16)
    ft.blit(fl["floor_plank"], 0, 0)
    ft.rect(15, 0, 1, 7, h("#9d6c50"))
    save(boards(ft, "#5a3836", "#4d2f2e", lip=0, rim="#9d6c50", frame="#9d6c50").img(), "floor.png")
    wt = Cv(16, 16, h("#4b3b52"))
    save(boards(wt, "#3a2d45", "#3a2d45", lip=0, rim="#7a6378", frame="#7a6378").img(), "wall.png")
    for n, t in liquids().items():
        save(t.img(), f"{n}.png")
        save(liquid_deco(n).img(), f"{n}_deco.png")
    save(foam().img(), "foam.png")
    for n, t in ground_deco().items():
        save(t.img(), f"{n}_deco.png")
    for k in CLIFF:
        cl, face = cliffs(k)
        save(cl.img(), f"cliff{k}.png"); save(face.img(), f"cliff_face{k}.png"); save(ridge(k).img(), f"cliff_ridge{k}.png")
    save(vines().img(), "vines.png")
    for n, t in fl.items():
        save(t.img(), f"flooring/{n}.png")
    for n, t in wallpapers().items():
        save(t.img(), f"wallpaper/{n}.png")


if __name__ == "__main__":
    build()
