"""Trees, bushes, rocks and wild decoration. Every entry of D is fn(season, depleted) -> Cv or list of Cv."""
import math

from lib import Cv, c, col, dark, mix, rng

D = {}


def H(s):
    return (int(s[1:3], 16), int(s[3:5], 16), int(s[5:7], 16), 255)


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


def finish(t, shadow=None, a=70, outline=True):
    """Tinted outline, then a soft contact shadow underneath."""
    if outline:
        t.outline()
    if shadow:
        cx, cy, rx, ry = shadow
        m = t.m_ell(cx, cy, rx, ry)
        m[m.sum(1) < rx * .7] = False
        m &= t.a[..., 3] == 0
        t.a[m] = c("ink", 0, a)
    return t


# ---------------------------------------------------------------- trees

GREEN = ["grass0", "grass1", "grass2", "grass3"]
FOL = {  # foliage tones per season, dark -> light
    "oak": dict(spring=[H("#35705a"), H("#4f9a5c"), H("#7cc068"), H("#a9db78")], summer=[H("#336656"), H("#4a8d5a"), H("#6db060"), H("#9dd06f")],
                autumn=[H("#7a3b34"), H("#b5573a"), H("#dd8443"), H("#f3b260")]),
    "birch": dict(spring=[H("#4c8154"), H("#7db45c"), H("#a9d56e"), H("#d5ec96")], summer=[H("#417a56"), H("#66a35c"), H("#90c468"), H("#bcdf80")],
                  autumn=[H("#97622f"), H("#cf9438"), H("#eec254"), H("#fbe48c")]),
    "pine": dict(spring=["forest0", H("#36705c"), H("#4f9168"), H("#76b078")], summer=["forest0", H("#33645a"), H("#477f62"), H("#699e70")],
                 autumn=["forest0", H("#3a645a"), H("#50795e"), H("#77986a")], winter=["forest0", H("#36635e"), H("#4c7d6c"), H("#729c84")]),
    "tropic": dict(spring=["jungle0", H("#2f7a59"), H("#4fa560"), H("#8fce6e")], summer=["jungle0", H("#2c7356"), H("#48995c"), H("#82c067")],
                   autumn=["jungle0", H("#44714f"), H("#76964f"), H("#b3b95c")], winter=["jungle0", H("#33705f"), H("#549072"), H("#8cb898")]),
    "acacia": dict(spring=[H("#3d6b4c"), H("#64944f"), H("#94b957"), H("#c9da72")], summer=[H("#40664a"), H("#66894c"), H("#90a954"), H("#bcc969")],
                   autumn=[H("#6f4a34"), H("#a8743c"), H("#d3a24b"), H("#edca6e")], winter=[H("#465f55"), H("#6b8268"), H("#93a583"), H("#bac7a5")]),
    "cherry": dict(spring=[H("#a34e79"), H("#d980a0"), H("#f2abba"), H("#fdd5d6")], summer=[H("#336656"), H("#4a8d5a"), H("#6db060"), H("#9dd06f")],
                   autumn=[H("#702f3e"), H("#a8424a"), H("#d6655a"), H("#ef9479")]),
    "peach": dict(spring=[H("#b0586a"), H("#e58d86"), H("#f8bba6"), H("#fee0cc")], summer=[H("#3d7a55"), H("#5c9e58"), H("#85bd64"), H("#b1d87a")],
                  autumn=[H("#8d4a33"), H("#cb7a3e"), H("#eba654"), H("#fbd07e")]),
    "apple": dict(spring=[H("#8d83a5"), H("#c9c0d2"), H("#ece6e6"), H("#fffdf5")], summer=[H("#336656"), H("#4a8d5a"), H("#6db060"), H("#9dd06f")],
                  autumn=[H("#8a4a33"), H("#c4713b"), H("#e6a04c"), H("#f8ca74")]),
}


def fol(kind, season):
    f = FOL[kind]
    return [col(v) for v in f.get(season, f["summer"])]


def trunk(t, x, y0, y1, w, ramp="wood", flare=3, lean=0):
    """Round trunk with root flare; x is the centre at the foot."""
    for y in range(y0, y1 + 1):
        k = (y - y0) / max(1, y1 - y0)
        ww = w + (flare * max(0, (k - .72) / .28) ** 2)
        cx = x + lean * (1 - k)
        a, b = round(cx - ww / 2), round(cx + ww / 2)
        for i in range(a, b):
            u = (i - a) / max(1, b - a - 1)
            t.px(i, y, f"{ramp}2" if u < .3 else f"{ramp}1" if u < .72 else f"{ramp}0")
    for k in range(3):  # bark ticks
        yy = y0 + 4 + k * 7
        if yy < y1 - 3:
            t.rect(round(x + lean * (1 - (yy - y0) / (y1 - y0))) - w // 2 + 1 + (k * 2) % max(1, w - 2), yy, 1, 3, f"{ramp}0")


def branches(t, x, y, ang, ln, w, seed, depth, ramp="wood", spread=.62):
    """Bare winter crown."""
    r = rng("br", seed, depth, round(ang * 100))
    x2, y2 = x + math.cos(ang) * ln, y - math.sin(ang) * ln
    n = int(ln * 2) + 1
    for i in range(n + 1):
        k = i / n
        px, py = x + (x2 - x) * k, y + (y2 - y) * k
        ww = max(1, round(w * (1 - .35 * k)))
        t.rect(round(px - ww / 2), round(py), ww, 1, f"{ramp}1")
        t.px(round(px - ww / 2), round(py), f"{ramp}2")
    if depth:
        for s in (-1, 1):
            branches(t, x2, y2, ang + s * spread * (.7 + r.random() * .5) + (.05 * -s), ln * (.68 + r.random() * .14), w * .62, seed * 7 + s, depth - 1, ramp, spread)


def crown(t, balls, tones, seed, leaf=2.4, gap=2.7):
    """Clumps drawn low to high so upper tufts overlap lower ones; higher/left clumps are brighter."""
    ys = [b[1] for b in balls]
    lo, hi = min(ys), max(ys) + .01
    for i, (x, y, rx, ry) in enumerate(sorted(balls, key=lambda b: -b[1])):
        t.leaves(x, y, rx, ry, tones, f"{seed}{i}", leaf, gap, bias=.42 - .5 * (y - lo) / (hi - lo))


def fruit(t, x, y, kind):
    A = {
        "apple": (["..g..", ".rgr.", "rrrrr", "rrrrR", ".rRR."], dict(g="grass0", r="red2", R="red1"), [(1, 2, "red3"), (1, 1, "red3")]),
        "orange": (["..g..", ".oGo.", "ooooo", "ooood", ".odd."], dict(g="grass0", G="grass1", o="orange2", d="orange1"), [(1, 2, "orange3"), (1, 1, "orange3")]),
        "cherry": (["..g..", ".g.g.", "rr.rr", "rR.rR"], dict(g="grass0", r="red2", R="red1"), [(0, 2, "red3"), (3, 2, "red3")]),
        "peach": ([".gg..", ".ppo.", "ppooo", "pooor", ".orr."], dict(g="grass1", p="orange3", o=H("#f2917e"), r="red2"), []),
        "mango": (["..g..", ".yyo.", "yyyoo", "yyooR", ".ooRR", "..RR."], dict(g="grass0", y="yellow2", o="orange2", R="red2"), [(1, 2, "yellow3")]),
        "fig": (["..g..", "..p..", ".Ppp.", "Pppd.", "Pppdd", ".pdd."], dict(g="grass1", p="purple1", P="purple2", d="purple0"), []),
        "marula": (["..g..", ".yyo.", "yyyyo", "yyyoo", ".ooo."], dict(g="grass0", y="yellow2", o="yellow1"), [(1, 2, "yellow3")]),
    }[kind]
    rows, key, extra = A
    # dark halo keeps fruit readable on any foliage
    o = Cv(len(rows[0]) + 2, len(rows) + 2)
    o.art(1, 1, rows, key)
    o.outline(color=mix(col(key.get("R", key.get("d", key.get("o", key.get("p", key.get("y")))))), c("ink", 0), .55))
    t.blit(o, x - 1, y - 1)
    for ex, ey, k in extra:
        t.px(x + ex, y + ey, k)


OAK = [(13, 28, 8, 6), (35, 27, 8, 7), (25, 31, 9, 6), (11, 20, 7, 7), (37, 18, 7, 7), (17, 12, 8, 7), (31, 13, 8, 7), (23, 21, 10, 7), (25, 9, 8, 6)]
ROUND = [(13, 27, 8, 6), (35, 26, 8, 6), (25, 30, 9, 6), (11, 19, 7, 6), (37, 18, 7, 6), (17, 12, 8, 6), (30, 12, 8, 7), (23, 21, 9, 7)]


def leafy(w, h, kind, balls, season, dy=0, tw=6, ramp="wood", seed=1, bare=True, y0=26, sh=11, lean=0, fruits=None, blossoms=None):
    t = Cv(w, h)
    cx = w // 2
    if season == "winter" and bare:
        trunk(t, cx, y0 + dy + 6, h - 4, tw, ramp, 4)
        for a, l in ((1.57, 13), (2.5, 11), (.65, 11), (2.0, 13), (1.1, 12)):
            branches(t, cx, y0 + dy + 8, a, l, tw * .62, seed + int(a * 10), 2, ramp)
        t.outline()
        t.snowcap(2, minrun=3, wob=0)
    else:
        trunk(t, cx, y0 + dy, h - 4, tw, ramp, 4, lean)
        t.shade(t.m_rect(0, 0, w, y0 + dy + 12), 1)
        crown(t, [(x, y + dy, a, b) for x, y, a, b in balls], fol(kind, season), f"{kind}{seed}")
        if blossoms and season == "spring":
            for x, y in blossoms[1]:
                t.pts([(x, y + dy), (x + 1, y + dy), (x, y + 1 + dy)], blossoms[0]); t.px(x + 1, y + 1 + dy, dark(col(blossoms[0])))
        t.outline()
    if fruits:
        for x, y in fruits[1]:
            fruit(t, x, y + dy, fruits[0])
    return finish(t, (cx, h - 4, sh, 3.2), outline=False)


@obj("oak_tree")
def oak(s, d):
    return leafy(48, 60, "oak", OAK, s, dy=1, tw=7, seed=3)


@obj("birch_tree")
def birch(s, d):
    balls = [(16, 31, 8, 6), (33, 31, 8, 6), (24, 34, 8, 5), (14, 23, 7, 6), (34, 22, 7, 6), (24, 25, 9, 7), (18, 14, 7, 6), (30, 14, 7, 6), (24, 8, 6, 5)]
    t = leafy(48, 60, "birch", balls, s, tw=5, ramp="white", seed=5, y0=24)
    for y, x, w in ((40, 22, 2), (44, 24, 2), (48, 22, 2), (52, 24, 2), (36, 24, 1)) + (((30, 23, 2), (33, 22, 1)) if s == "winter" else ()):
        if t.get(x, y)[3] == 255:
            t.rect(x, y, w, 1, "ink1")
    return t


@obj("pine_tree")
def pine(s, d):
    t = Cv(48, 64)
    trunk(t, 24, 46, 60, 6, "wood", 3)
    f = fol("pine", s)
    r = rng("pine")
    for k, (y, w, hh) in enumerate(((52, 19, 15), (42, 16, 14), (32, 13, 13), (22, 10, 12), (13, 7, 11))):
        # one skirt of drooping boughs: a scalloped cone
        top = y - hh
        m = t.m_poly([(24, top), (24 + w, y - 3), (24 + w - 3, y), (24 - w + 3, y), (24 - w, y - 3)])
        for i in range(-w + 3, w - 1, 5):
            m |= t.m_ell(24 + i, y - 1 - abs(i) * .12, 2.9, 3)
        t.shade(t.m_ell(24, y + 1, w * .9, 4) & ~m & t.on(), 1)
        t.put(m, f[1])
        t.put(m & ~t.m_ell(22 - w * .1, y - hh * .5, w * .85, hh * .62), f[0])
        for i in range(int(w * 1.6)):  # needle tufts
            u = r.random()
            yy = top + 3 + u * (hh - 5)
            half = w * (yy - top) / hh * .8
            xx = 24 + (r.random() * 2 - 1) * half
            tone = f[3] if xx < 24 - half * .25 and u < .75 else f[2]
            if xx < 24 + half * .55:
                t.art(round(xx) - 1, round(yy), [".a", "aa", "a."] if xx < 24 else ["a.", "aa", ".a"], {"a": tone})
        if s == "winter":
            g = t.m_poly([(24, top - 1), (24 + w * .72, y - 6), (24 + w * .3, y - 7), (24, y - 5), (24 - w * .35, y - 7), (24 - w * .8, y - 5)])
            t.put(g & m, "white3"); t.put(g & m & ~t.m_ell(20, y - hh * .6, w * .75, hh * .6), "ice2")
    return finish(t, (24, 60, 12, 3.2))


def frond(t, x0, y0, cx, cy, x2, y2, tones, ln=7, width=1.6, back=False):
    """A palm frond: light rib with hanging leaflets."""
    n = int(abs(x2 - x0) + abs(y2 - y0)) + 4
    a, b, d = tones
    for layer in (0, 1):
        for i in range(n + 1):
            u = i / n
            x = (1 - u) ** 2 * x0 + 2 * u * (1 - u) * cx + u * u * x2
            y = (1 - u) ** 2 * y0 + 2 * u * (1 - u) * cy + u * u * y2
            L = ln * math.sin(math.pi * min(1, u * .82 + .16)) ** .8
            if layer == 0:
                q = round(x)
                cut = 0 if q % 4 != 3 else 2.4
                t.rect(q, round(y), 1, max(1, round(L - cut)), d if (q % 4 == 2 or back) else b)
            else:
                t.rect(round(x), round(y - 1), 1, round(width) + (1 if u < .5 else 0), a)


def palm(s, w=56, h=64, kind="tropic", nuts=None, tones=None):
    t = Cv(w, h)
    f = tones or fol(kind, s)
    bx, by, tx, ty = w // 2 + 1, h - 4, w // 2 - 3, 21
    n = by - ty
    for i in range(n + 1):  # curved, ringed trunk
        u = i / n
        x = (1 - u) ** 2 * bx + 2 * u * (1 - u) * (bx + 5) + u * u * tx
        y = by - i
        ww = 7 - 2.6 * u + (2.4 if u < .06 else 0)
        for k in range(round(ww)):
            v = k / ww
            t.px(round(x - ww / 2) + k, y, "brown3" if v < .3 else "brown2" if v < .7 else "brown1")
        if i % 5 == 2:
            t.rect(round(x - ww / 2), y, round(ww), 1, "brown1")
        if i % 5 == 1:
            t.rect(round(x - ww / 2), y, round(ww * .5), 1, "brown4")
    hx, hy = tx, ty
    back = (f[1], f[0], f[0])
    front = (f[3], f[2], f[1])
    mid = (f[2], f[1], f[0])
    for cx, cy, x2, y2, tn, ln in ((hx - 8, hy - 16, hx - 17, hy - 9, back, 6), (hx + 9, hy - 16, hx + 19, hy - 9, back, 6),
                                   (hx - 15, hy - 14, hx - 23, hy + 7, mid, 8), (hx + 16, hy - 14, hx + 26, hy + 7, mid, 8),
                                   (hx - 9, hy - 8, hx - 14, hy + 15, mid, 6), (hx + 10, hy - 8, hx + 17, hy + 15, mid, 6),
                                   (hx - 13, hy - 12, hx - 21, hy - 1, front, 8), (hx + 14, hy - 12, hx + 23, hy - 1, front, 8),
                                   (hx - 2, hy - 15, hx + 5, hy - 16, front, 5)):
        frond(t, hx, hy, cx, cy, x2, y2, tn, ln)
    if nuts == "coconut":
        for x, y in ((hx - 4, hy + 3), (hx + 3, hy + 4), (hx - 1, hy + 6)):
            t.ball(x, y, 3.2, 3.2, "brown", ["brown0", "brown1", "brown2", "brown3"])
    t.outline()
    if s == "winter":
        t.snowcap(2, m=t.m_rect(0, 0, w, 24), minrun=4, wob=0)
    return finish(t, (bx, by, 9, 3), outline=False)


@obj("palm_tree")
def palm_tree(s, d):
    return palm(s, tones=fol("acacia", s)[:1] + fol("tropic", s)[1:])


@obj("coconut_palm")
def coconut(s, d):
    return palm(s, nuts=None if d else "coconut")


@obj("acacia_tree")
def acacia(s, d):
    t = Cv(64, 56)
    for pts, w in (([(32, 49), (31, 40), (32, 34)], lambda u: 6 - u * 2), ([(32, 38), (28, 30), (16, 22)], lambda u: 4 - u * 2), ([(32, 37), (36, 30), (47, 21)], lambda u: 4 - u * 2), ([(32, 36), (33, 28), (30, 18)], 2)):
        t.curve(pts, "wood1", w)
        t.curve([(x - 1, y) for x, y in pts], "wood2", 1)
    t.rect(28, 50, 9, 2, "wood1"); t.rect(28, 50, 3, 1, "wood2")
    f = fol("acacia", s)
    crown(t, [(14, 20, 11, 5), (49, 19, 12, 5), (32, 19, 13, 5), (20, 13, 13, 5), (43, 12, 13, 5), (32, 9, 14, 5)], f, "aca", 2.1, 2.5)
    if s == "spring":
        for x, y in ((14, 17), (22, 10), (31, 6), (40, 10), (50, 16), (34, 16), (26, 18), (46, 9)):
            t.pts([(x, y), (x + 1, y)], "yellow3"); t.px(x, y + 1, "yellow2")
    t.outline()
    if s == "winter":
        t.snowcap(2, m=t.m_rect(0, 0, 64, 24), minrun=4)
    return finish(t, (32, 52, 10, 3), outline=False)


@obj("fern_tree")
def fern_tree(s, d):
    t = Cv(56, 56)
    for y in range(20, 53):
        w = 6 if y < 46 else 6 + (y - 45) * .5
        for k in range(round(w)):
            v = k / w
            t.px(round(28 - w / 2) + k, y, "brown2" if v < .3 else "brown1" if v < .7 else "brown0")
        if y % 4 == 1:
            t.pts([(26, y), (29, y - 1)], "brown3"); t.pts([(27, y), (30, y - 1)], "brown0")
    f = fol("tropic", s)

    def fern(cx, cy, x2, y2, a, b, ln):
        n = int(abs(x2 - 28) + abs(y2 - 18)) + 4
        for i in range(n + 1):
            u = i / n
            x = (1 - u) ** 2 * 28 + 2 * u * (1 - u) * cx + u * u * x2
            y = (1 - u) ** 2 * 18 + 2 * u * (1 - u) * cy + u * u * y2
            L = round(ln * (1 - u) ** .6 * min(1, u * 5 + .3))
            if i % 2 == 0:
                for k in range(1, L + 1):
                    t.px(round(x) + (k // 2 if x2 > 28 else -(k // 2)), round(y) + k, b)
                    if k < L * .7:
                        t.px(round(x) + (k // 2 if x2 > 28 else -(k // 2)), round(y) - k, b)
            t.px(round(x), round(y), a)
            if u < .6:
                t.px(round(x), round(y) + 1, a)
    for cx, cy, x2, y2, a, b, ln in ((20, 0, 10, 4, f[1], f[0], 5), (36, 0, 46, 4, f[1], f[0], 5), (14, 8, 5, 27, f[1], f[0], 6), (42, 8, 51, 27, f[1], f[0], 6),
                                     (19, 13, 14, 33, f[2], f[1], 5), (37, 13, 42, 33, f[2], f[1], 5),
                                     (14, 3, 3, 16, f[3], f[2], 6), (42, 3, 53, 16, f[3], f[2], 6), (28, 6, 25, 3, f[3], f[2], 5)):
        fern(cx, cy, x2, y2, a, b, ln)
    t.curve([(28, 18), (30, 10), (34, 10)], f[3], 2); t.ell(34, 11, 2, 2, f[3]); t.px(34, 11, f[1])
    t.outline()
    if s == "winter":
        t.snowcap(1, m=t.m_rect(0, 0, 56, 22), minrun=3, wob=0)
    return finish(t, (28, 52, 9, 3), outline=False)


def baobab_body(t, cx, y0, y1, w0, w1, ramp="brown", folds=5):
    """Fat, softly folded baobab trunk; w0 top width, w1 foot width."""
    for y in range(y0, y1 + 1):
        k = (y - y0) / (y1 - y0)
        ww = w0 + (w1 - w0) * (k ** 1.3) + (math.sin(k * math.pi) * w0 * .12)
        ww += max(0, y - y1 + 5) ** 1.5 * .7
        a, b = round(cx - ww / 2), round(cx + ww / 2)
        for i in range(a, b):
            u = (i - a) / max(1, b - a - 1)
            f = (u * folds + math.sin(k * 5) * .12) % 1
            tone = 3 if u < .3 else 2 if u < .72 else 1
            if f < .12:
                tone -= 1
            elif f < .34 and u < .6:
                tone += 1 if u < .3 else 0
            t.px(i, y, f"{ramp}{max(0, min(4, tone))}")


@obj("baobab_small")
def baobab_small(s, d):
    t = Cv(56, 64)
    for pts, w in (([(22, 24), (16, 18), (9, 17)], lambda u: 6 - u * 3), ([(34, 24), (40, 18), (47, 17)], lambda u: 6 - u * 3), ([(26, 24), (22, 12), (18, 8)], lambda u: 6 - u * 3),
                   ([(30, 24), (34, 12), (38, 8)], lambda u: 6 - u * 3), ([(28, 24), (28, 14), (28, 8)], lambda u: 5 - u * 2)):
        t.curve(pts, "brown2", w); t.curve([(x - 1, y) for x, y in pts], "brown3", 1)
    baobab_body(t, 28, 20, 59, 20, 27)
    f = fol("acacia" if s != "spring" else "birch", s)
    if s != "winter":
        crown(t, [(10, 16, 7, 5), (45, 16, 7, 5), (17, 9, 8, 5), (39, 9, 8, 5), (28, 7, 9, 5), (28, 14, 6, 4)], f, "bb", 2.1, 2.5)
        t.outline()
    else:
        for x, y, a in ((9, 17, 2.6), (47, 17, .55), (18, 8, 2.0), (38, 8, 1.1), (28, 8, 1.6)):
            branches(t, x, y, a, 5, 2, 3, 1, "brown", .7)
        t.outline(); t.snowcap(2, minrun=3, wob=0)
    return finish(t, (28, 59, 16, 3.5), outline=False)


SPOTS = [(8, 18), (17, 24), (28, 26), (35, 18), (15, 10), (29, 9), (25, 17)]


def fruit_tree(i, kind, foliage, seed, spots=SPOTS, blossom=None, balls=ROUND):
    @obj(i)
    def f(s, d):
        return leafy(48, 56, foliage, balls, s, tw=5, seed=seed, y0=24, bare=foliage != "tropic", fruits=None if d else (kind, spots[:7]), blossoms=blossom)
    return f


B1 = [(8, 16), (15, 9), (24, 12), (34, 8), (40, 18), (30, 21), (18, 21), (24, 30), (12, 26), (36, 27)]
fruit_tree("apple_tree", "apple", "apple", 1)
fruit_tree("orange_tree", "orange", "oak", 2, blossom=("white3", B1))
fruit_tree("cherry_tree", "cherry", "cherry", 3)
fruit_tree("peach_tree", "peach", "peach", 4)
WIDE = [(13, 28, 8, 5), (35, 27, 8, 5), (25, 30, 9, 5), (10, 21, 7, 5), (38, 20, 7, 5), (16, 14, 8, 6), (32, 14, 8, 6), (23, 21, 10, 6), (25, 9, 8, 5)]
fruit_tree("mango_tree", "mango", "tropic", 5, balls=WIDE)
fruit_tree("fig_tree", "fig", "birch", 6, balls=WIDE)
fruit_tree("marula_tree", "marula", "acacia", 7, balls=WIDE, blossom=("pink2", B1))


@obj("banana_tree")
def banana(s, d):
    t = Cv(48, 56)
    for y in range(20, 53):
        w = 6 + (2 if y > 48 else 0)
        for k in range(w):
            t.px(24 - w // 2 + k, y, ["grass3", "grass3", "grass2", "grass2", "grass1", "grass1", "grass0", "grass0"][int(k * 8 / w)])
        if y in (29, 38, 46):
            t.rect(24 - w // 2, y, w, 1, "brown2")
    f = fol("tropic", s)

    def big(cx, cy, x2, y2, tn, wd):
        n = int(abs(x2 - 24) + abs(y2 - 20)) * 2 + 4
        px = []
        for i in range(n + 1):
            u = i / n
            x = (1 - u) ** 2 * 24 + 2 * u * (1 - u) * cx + u * u * x2
            y = (1 - u) ** 2 * 20 + 2 * u * (1 - u) * cy + u * u * y2
            r = wd * math.sin(math.pi * min(1, u * .9 + .1)) ** .7
            px.append((x, y, r, u))
        for x, y, r, u in px:
            t.rect(round(x), round(y), 1, round(r) + 1, tn[1])
            t.rect(round(x), round(y - r * .8), 1, max(1, round(r * .8)), tn[2])
        for x, y, r, u in px:
            if round(x) % 5 == 0 and u > .25:
                t.rect(round(x), round(y + r * .5), 1, round(r * .5) + 1, tn[0])
            t.px(round(x), round(y), tn[3])
    big(16, 2, 7, 10, (f[0], f[0], f[1], f[2]), 4); big(33, 2, 41, 10, (f[0], f[0], f[1], f[2]), 4)
    big(12, 10, 5, 31, (f[0], f[1], f[2], f[3]), 5); big(36, 10, 43, 31, (f[0], f[1], f[2], f[3]), 5)
    big(24, 4, 22, 3, (f[1], f[2], f[3], f[3]), 4)
    big(14, 6, 3, 19, (f[1], f[2], f[3], "grass4"), 5); big(34, 6, 45, 19, (f[1], f[2], f[3], "grass4"), 5)
    t.outline()
    if not d:
        o = Cv(20, 24)
        o.rect(9, 0, 2, 5, "grass1")
        for j, (x, y) in enumerate(((3, 4), (9, 4), (2, 9), (6, 10), (11, 9), (5, 14), (9, 14))):
            o.art(x, y, ["y....", "yy...", "Yyy..", ".Yyyb", "..oo."] if x < 6 else ["....y", "...yy", "..yyY", "byyY.", ".oo.."], dict(y="yellow2", Y="yellow3", o="yellow1", b="brown1"))
        o.rect(9, 19, 2, 1, "grass1"); o.ell(9.5, 21, 1.6, 1.6, "purple1")
        o.outline(color=mix(c("yellow", 0), c("ink", 0), .5))
        t.blit(o, 15, 21)
    if s == "winter":
        t.snowcap(2, m=t.m_rect(0, 0, 48, 20), minrun=4, wob=0)
    return finish(t, (24, 52, 9, 3), outline=False)


@obj("stump")
def stump(s, d):
    t = Cv(20, 18)
    for y in range(5, 15):
        w = 11 + (3 if y > 12 else 1 if y > 11 else 0)
        for k in range(w):
            v = k / w
            t.px(10 - w // 2 + k, y, "wood2" if v < .25 else "wood1" if v < .75 else "wood0")
    t.pts([(7, 9), (7, 10), (11, 8), (11, 9), (13, 11)], "wood0")
    t.ell(9.5, 5, 5.6, 2.9, "wood3"); t.put(t.m_ell(9.5, 5, 3.6, 1.7) & ~t.m_ell(9.5, 5, 2.6, 1.0), "wood2"); t.rect(9, 5, 2, 1, "wood2")
    t.put(t.m_ell(9.5, 5, 5.6, 2.9) & ~t.m_ell(10, 5.7, 5.6, 2.9), "wood4")
    if s == "winter":
        t.ell(9.5, 4.6, 5.0, 2.4, "white3"); t.put(t.m_ell(9.5, 4.6, 5, 2.4) & ~t.m_ell(9, 4, 5, 2.4), "ice2")
    elif s in ("spring", "summer"):
        t.pts([(3, 14), (4, 13), (4, 14), (15, 13), (16, 14), (15, 14)], "grass2"); t.px(4, 12, "grass3")
    else:
        t.pts([(12, 4), (13, 4), (13, 3)], "orange2"); t.pts([(3, 14), (4, 14)], "orange2")
    return finish(t, (10, 14.5, 9, 2.4))


# ---------------------------------------------------------------- bushes

def bush(i, berry, tones=None):
    @obj(i)
    def f(s, d):
        t = Cv(24, 22)
        tn = [col(v) for v in tones[s]] if tones and s in tones else fol({"spring": "oak", "summer": "oak", "autumn": "oak", "winter": "pine"}[s], s)
        crown(t, [(6.5, 14.5, 5, 3.6), (17.5, 14.5, 5, 3.6), (12, 15.5, 6, 3.4), (7, 9.5, 5, 4), (17, 10, 5, 4), (12, 7, 6, 4.6)], tn, i, 1.9, 2.2)
        t.outline()
        if s == "winter":
            t.snowcap(2, minrun=4)
        if not d:
            a, b, l = berry
            for x, y in ((5, 9), (11, 6), (17, 9), (8, 14), (14, 13), (19, 14), (11, 10)):
                t.rect(x - 1, y - 1, 4, 4, mix(col(b), c("ink", 0), .5)); t.px(x - 1, y - 1, tn[1]); t.px(x + 2, y - 1, tn[1]); t.px(x - 1, y + 2, tn[1]); t.px(x + 2, y + 2, tn[1])
                t.rect(x, y, 2, 2, a); t.px(x, y, l); t.px(x + 1, y + 1, b)
        return finish(t, (12, 18, 10, 2.6), outline=False)
    return f


bush("berry_bush", ("purple1", "purple0", "purple3"))
bush("blueberry_wild", ("water1", "water0", "water3"), {"autumn": [H("#6e2f3e"), H("#a1444a"), H("#c9655a"), H("#e39478")]})
bush("raspberry_bush", ("red2", "red1", "pink3"), {"spring": [H("#3f7a56"), H("#66a65c"), H("#93c96c"), H("#c0e388")]})
bush("gooseberry_bush", ("grass4", "grass2", "white3"), {"summer": [H("#2f5f50"), H("#40805a"), H("#5a9b60"), H("#7fb768")], "autumn": [H("#7a5a34"), H("#a98440"), H("#cfae55"), H("#e8d27c")]})


@obj("prickly_pear_cactus")
def cactus(s, d):
    t = Cv(24, 30)
    tn = [H("#2f6b55"), H("#4a8f5e"), H("#72b56c"), H("#a5d684")]
    for x, y, rx, ry in ((12, 22, 5, 6), (6, 13, 4, 5), (18, 14, 4, 5), (12, 10, 4, 5.4), (4, 7, 2.6, 3), (19, 7, 2.6, 3.2)):
        t.put(t.m_ell(x + .6, y + 1, rx + .4, ry + .4), tn[0])
        t.ball(x, y, rx, ry, "grass", tn[1:])
        for a, b in ((-1, -2), (1, 0), (-1, 2)):
            if rx > 3:
                t.px(x + a * 1.6, y + b, "white2")
    if not d:
        for x, y in ((12, 3), (8, 7), (4, 3), (19, 3), (22, 10), (15, 4)):
            t.rect(x - 1, y - 1, 3, 3, "red2"); t.px(x - 1, y - 1, "pink3"); t.px(x + 1, y + 1, "red1"); t.px(x, y - 2, "yellow2")
    else:
        t.px(12, 4, "yellow2")
    t.outline()
    if s == "winter":
        t.snowcap(2, minrun=4, wob=0)
    return finish(t, (12, 27, 8, 2.2), outline=False)


@obj("beehive")
def beehive(s, d):
    t = Cv(20, 28)
    t.rect(4, 21, 2, 5, "wood1"); t.rect(14, 21, 2, 5, "wood0"); t.rect(3, 20, 14, 2, "wood3"); t.rect(3, 21, 14, 1, "wood1")
    for j, (y, w) in enumerate(((17, 13), (14, 14), (11, 13), (8, 11), (5, 7))):
        x = 10 - w // 2
        t.rect(x, y, w, 3, "yellow1"); t.rect(x + 1, y, w - 4, 2, "yellow2"); t.rect(x + 1, y, w // 2 - 1, 1, "yellow3"); t.rect(x, y + 2, w, 1, "yellow0")
    t.rect(9, 3, 3, 2, "yellow1")
    t.ell(10, 16, 2.4, 2.4, "brown0")
    if not d:
        t.rect(6, 18, 2, 2, "orange2"); t.px(6, 17, "yellow3"); t.px(7, 20, "orange2")
    t.outline()
    if not d:
        for x, y in ((3, 7), (16, 4)):
            t.pts([(x, y), (x + 1, y)], "yellow2"); t.px(x + 1, y, "ink0"); t.px(x, y - 1, "white3")
    return finish(t, (10, 25.4, 8, 2), outline=False)


@obj("bamboo_clump")
def bamboo(s, d):
    t = Cv(28, 48)
    f = fol("birch", s) if s != "winter" else fol("tropic", s)
    canes = ((8, 8, 2), (20, 6, 1), (14, 2, 0), (5, 18, 1), (23, 16, 2), (17, 10, 0), (11, 13, 0))
    for x, y0, k in canes:
        lean = (x - 14) * .12
        for y in range(y0 + (18 if d else 0), 45):
            xx = round(x + lean * (45 - y) / 10)
            t.rect(xx, y, 3, 1, f[2] if k != 2 else f[1]); t.px(xx, y, f[3] if k != 2 else f[2]); t.px(xx + 2, y, f[1] if k != 2 else f[0])
            if (y - y0) % 8 == 7:
                t.rect(xx, y, 3, 1, f[0])
        if d:
            t.rect(round(x + lean * (45 - y0 - 18) / 10), y0 + 18, 3, 1, "sand2")
    if not d:
        for x, y, q in ((4, 8, 0), (10, 4, 1), (17, 6, 0), (21, 10, 1), (2, 18, 0), (12, 16, 1), (22, 20, 1), (8, 24, 0), (17, 2, 1), (16, 22, 0)):
            rows = ["...ab", ".aab.", "abb..", "b...."] if q == 0 else ["ba...", ".baa.", "..bba", "....b"]
            t.art(x, y, rows, dict(a=f[3], b=f[1]))
    t.outline()
    if s == "winter":
        t.snowcap(1, minrun=2, wob=0)
    return finish(t, (14, 45, 12, 2.6), outline=False)


@obj("kelp_bed")
def kelp(s, d):
    fr = []
    for k in range(4):
        t = Cv(24, 24)
        sw = [0, 1, 0, -1][k]
        for x, top, tn in ((6, 8, 0), (17, 6, 0), (12, 3, 1), (9, 12, 1), (20, 12, 1)):
            if d:
                top = 15 + top // 4
            a, b, e = ("teal0", "jungle1", "jungle2") if not tn else ("jungle1", "jungle2", "jungle3")
            for y in range(top, 21):
                xx = x + round(math.sin(y * .55 + k * 1.57) * 1.1) + (sw if y < 10 else 0)
                t.rect(xx, y, 2, 1, b); t.px(xx, y, e)
                if y % 5 == top % 5 and y < 19 and not d:
                    q = 1 if (y // 5) % 2 else -1
                    t.rect(xx + (2 if q > 0 else -3), y - 1, 3, 1, e); t.rect(xx + (2 if q > 0 else -2), y, 2, 1, b)
            if not d:
                t.px(x + sw, top - 1, "yellow1")
        t.outline()
        t.put(t.m_ell(12, 21, 11, 2.2) & ~t.m_ell(12, 21.4, 9, 1.4), c("water", 4, 190))
        fr.append(t)
    return fr


@obj("reed_clump")
def reeds(s, d):
    t = Cv(20, 28)
    f = fol("birch", s) if s in ("autumn",) else fol("oak", s) if s != "winter" else [col("sand0"), col("wood3"), col("sand1"), col("sand2")]
    r = rng("reed")
    for i, x in enumerate((3, 6, 8, 10, 12, 14, 17)):
        top = 7 + (i * 5) % 7 + (9 if d else 0)
        t.curve([(9 + (x - 9) * .5, 25), (x, 18), (x + (x - 10) * .3, top)], f[1 + i % 3], lambda u: 2 if u < .6 else 1)
    if not d:
        for x, y in ((5, 3), (10, 1), (15, 4)):
            t.line(x + 1, y + 6, 10 + (x - 9) * .4, 24, f[1])
            t.rect(x, y + 1, 3, 6, "brown2"); t.rect(x, y + 1, 1, 6, "brown3"); t.rect(x + 2, y + 2, 1, 5, "brown1"); t.px(x + 1, y - 1, f[2]); t.px(x + 1, y, "brown2")
    t.outline()
    if s == "winter":
        t.snowcap(1, minrun=3, wob=0)
    return finish(t, (10, 25, 8, 2), outline=False)


# ---------------------------------------------------------------- rocks

ROCK = [H("#4e4a5f"), H("#716c80"), H("#97909c"), H("#beb5b6"), H("#e0d8cf")]


def boulder(t, pts, tones=ROCK, facets=()):
    """Faceted rock: silhouette polygon + big light planes (top-left) + dark foot."""
    m = t.m_poly(pts)
    t.put(m, tones[2])
    xs = [p[0] for p in pts]; ys = [p[1] for p in pts]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    w, h = x1 - x0, y1 - y0
    x, y = t.grid()
    t.put(m & ((x - x0) / w * .7 + (y - y0) / h > 1.12), tones[1])
    t.put(m & ((y - y0) / h > .84), tones[1])
    t.put(m & ((x - x0) / w * .9 + (y - y0) / h < .62), tones[3])
    for f, k in facets:
        t.put(m & t.m_poly(f), tones[k])
    # crisp rim on lit edges
    up = m & ~(__import__("numpy").roll(m, 1, 0))
    t.put(up & (x < x0 + w * .72), tones[4])
    return m


@obj("small_rock")
def small_rock(s, d):
    t = Cv(16, 14)
    if d:
        for x, y, w in ((2, 9, 4), (8, 10, 5), (6, 7, 3)):
            t.rect(x, y, w, 2, ROCK[2]); t.rect(x, y - 1, w - 1, 1, ROCK[3]); t.rect(x + 1, y + 1, w - 1, 1, ROCK[1])
        return finish(t, (8, 11.5, 7, 1.8))
    boulder(t, [(2, 10), (2, 7), (5, 3), (9, 2), (13, 5), (14, 9), (13, 12), (3, 12)], facets=[([(9, 2), (13, 5), (10, 8), (7, 5)], 2)])
    t.pts([(10, 8), (9, 9), (9, 10)], ROCK[1])
    return finish(t, (8, 11.6, 7.4, 2))


@obj("big_rock")
def big_rock(s, d):
    t = Cv(32, 28)
    if d:
        for x, y, w, h in ((3, 20, 7, 4), (12, 22, 6, 3), (21, 20, 8, 4), (9, 17, 5, 3), (17, 18, 4, 3)):
            boulder(t, [(x, y + h), (x, y + 2), (x + 2, y), (x + w - 1, y), (x + w, y + h)])
        return finish(t, (16, 24, 14, 2.4))
    boulder(t, [(18, 25), (17, 14), (22, 9), (27, 10), (30, 16), (30, 25)], facets=[([(22, 9), (27, 10), (26, 16), (21, 15)], 3)])
    t.shade(t.m_ell(17, 18, 5, 9) & t.on(), 1)
    boulder(t, [(2, 25), (1, 18), (3, 10), (9, 3), (15, 2), (20, 6), (22, 14), (22, 25)], facets=[([(9, 3), (15, 2), (20, 6), (14, 9)], 4), ([(14, 9), (20, 6), (22, 15), (16, 20)], 2)])
    t.pts([(13, 9), (13, 10), (12, 11), (12, 12), (13, 13), (13, 14), (12, 15), (6, 19), (7, 19), (8, 20)], ROCK[1])
    for x in (3, 4, 5, 9, 10, 24, 25):
        t.px(x, 24, "grass2"); t.px(x, 23, "grass1") if x % 2 else None
    return finish(t, (16, 24.5, 15, 2.8))


def ore(i, tones, gem, shape=0):
    """Rock with big readable ore lumps. gem: 4 tones dark -> light."""
    @obj(i)
    def f(s, d):
        t = Cv(20, 22)
        g = [col(v) for v in gem]
        if d:
            for x, y, w, h in ((3, 15, 6, 4), (11, 16, 6, 3), (8, 13, 4, 3)):
                boulder(t, [(x, y + h), (x, y + 2), (x + 2, y), (x + w - 1, y), (x + w, y + h)], tones)
            t.rect(9, 17, 2, 1, g[2]); t.px(6, 16, g[2])
            return finish(t, (10, 19, 9, 2.2))
        boulder(t, [(2, 19), (1, 13), (3, 7), (7, 3), (13, 2), (17, 6), (19, 12), (18, 19)], tones, [([(7, 3), (13, 2), (17, 6), (11, 7)], 4 if i != "coal_node" else 3)])
        for x, y, rows in ((4, 8, ["..ll.", ".llmm", "lmmmd", ".mdd."]), (11, 5, [".lm.", "lmmd", ".dd."]), (11, 12, [".ll..", "lmmm.", "mmmdd", ".ddd."]), (6, 15, [".lm", "mdd"])):
            for dx, dy in ((0, 1), (1, 0), (-1, 0), (0, -1)):
                t.art(x + dx, y + dy, rows, {k: g[0] for k in "lmd"})
            t.art(x, y, rows, dict(l=g[3], m=g[2], d=g[1]))
        return finish(t, (10, 18.8, 10, 2.4))
    return f


ore("copper_node", ROCK, [H("#6d3a35"), "orange1", H("#e08a55"), "orange3"])
ore("iron_node", ROCK, [H("#4c3f4d"), H("#a07a72"), H("#d3b1a0"), "white3"])
ore("gold_node", ROCK, ["yellow0", "yellow1", "yellow2", "yellow3"])
ore("coal_node", [H("#4e4a5f"), H("#716c80"), H("#97909c"), H("#beb5b6"), H("#e0d8cf")], [H("#221d2e"), "ink0", H("#3b3448"), "ink2"])
ore("amber_node", [H("#5a463e"), H("#7f6350"), H("#a78668"), H("#c9ab86"), H("#e6d0a8")], [H("#8f4230"), "orange1", "orange2", "yellow2"])
ore("basalt_node", [H("#2e2b3d"), H("#454257"), H("#5c5970"), H("#77748a"), H("#97949f")], [H("#2a2636"), H("#3a374b"), H("#4d495f"), H("#8a8798")])


def crystals(i, w, h, rocks, spikes, ramp, frames=None, dep=None):
    """Crystal cluster on a rock base. spikes: (foot x, foot y, tip dx, length, width)."""
    @obj(i)
    def f(s, d):
        t = Cv(w, h)
        if d:
            m = w // 2
            for x, y, ww, hh in ((m - 8, h - 7, 6, 4), (m + 2, h - 7, 6, 4), (m - 3, h - 6, 6, 3)):
                boulder(t, [(x, y + hh), (x, y + 2), (x + 2, y), (x + ww - 1, y), (x + ww, y + hh)], rocks)
            for x, hh in ((m - 5, 4), (m + 1, 5), (m + 5, 3)):
                t.rect(x, h - 6 - hh, 2, hh, f"{ramp}2"); t.rect(x, h - 6 - hh, 1, hh, f"{ramp}3"); t.px(x + 1, h - 6 - hh, (0, 0, 0, 0))
            return finish(t, (w / 2, h - 3.4, w / 2 - 1, 2.4))
        out = []
        for fr in range(frames or 1):
            t = Cv(w, h)
            for x, y, dx, ln, ww in spikes:
                base, t = t, Cv(w, h)
                tip = (x + dx, y - ln)
                a = ww / 2
                sh = (x + dx * .78, y - ln * .78)
                t.poly([(x - a, y), (sh[0] - a, sh[1]), tip, (sh[0] + a, sh[1] + 1), (x + a, y)], f"{ramp}1")
                t.poly([(x - a, y), (sh[0] - a, sh[1]), tip, (x + dx * .5 + a * .25, y - ln * .5), (x + a * .2, y)], f"{ramp}2")
                t.poly([(x - a, y), (sh[0] - a, sh[1]), tip, (sh[0] - a * .3, sh[1] + 1), (x - a * .5, y)], f"{ramp}3")
                t.line(tip[0], tip[1], round(sh[0] + a), sh[1], f"{ramp}2")
                base.blit(t.outline(), 0, 0)
                t = base
            base, t = t, Cv(w, h)
            boulder(t, [(1, h - 3), (2, h - 6), (6, h - 8), (10, h - 6), (w - 8, h - 7), (w - 3, h - 6), (w - 2, h - 3)], rocks)
            base.blit(t.outline(), 0, 0)
            t = base
            if frames:
                for k, (x, y) in enumerate(((5, 9), (w - 6, 6), (w // 2, 3), (w - 4, 16))):
                    q = (fr + k) % 4
                    if q == 0:
                        t.px(x, y, "white3")
                    if q == 1:
                        t.pts([(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "white3")
            out.append(finish(t, (w / 2, h - 3.4, w / 2 - 1, 2.4), outline=False))
        return out if frames else out[0]
    return f


crystals("crystal_node", 20, 22, ROCK, [(5, 17, -3, 9, 4), (15, 17, 3, 10, 4), (10, 17, 0, 15, 6), (7, 18, -1, 7, 4), (13, 18, 1, 6, 4)], "water")
crystals("amethyst_node", 20, 22, ROCK, [(5, 17, -3, 10, 4), (15, 17, 3, 8, 4), (9, 17, -1, 15, 6), (13, 18, 1, 8, 5), (6, 18, -1, 6, 4)], "purple")
crystals("ice_node", 20, 22, [H("#6b8fbd"), H("#8bb3d6"), H("#aed0e5"), H("#cfe8f1"), H("#fffdf5")], [(5, 17, -2, 11, 5), (15, 17, 2, 13, 5), (10, 17, 0, 9, 6), (7, 18, -1, 5, 4), (13, 18, 1, 5, 4)], "ice")
crystals("star_crystal", 24, 32, [H("#33294c"), H("#4b3f6b"), H("#6a5c8c"), H("#8f82ad"), H("#bdb2d3")],
         [(6, 26, -4, 14, 5), (18, 26, 4, 15, 5), (12, 26, 0, 24, 8), (8, 27, -2, 10, 5), (16, 27, 2, 9, 5)], "pink", frames=4)
crystals("crystal_cluster", 28, 32, [H("#4a4058"), H("#665c77"), H("#837a93"), H("#a49bb0"), H("#c6bfce")],
         [(6, 26, -4, 15, 5), (22, 26, 4, 13, 6), (14, 26, 1, 24, 8), (9, 27, -2, 11, 6), (18, 27, 2, 9, 5)], "teal")


@obj("geode_rock")
def geode(s, d):
    t = Cv(24, 24)
    if d:
        t.ell(7, 18, 5, 4, ROCK[2]); t.ell(17, 18, 5, 4, ROCK[1]); t.ell(7, 17, 3.4, 2.4, "purple2"); t.ell(17, 17, 3.4, 2.4, "purple1"); t.pts([(6, 16), (16, 16)], "purple3")
        return finish(t, (12, 21, 11, 2.2))
    t.ball(12, 12, 10, 9.6, "stone", ROCK[1:])
    for x, y in ((5, 8), (16, 4), (19, 14), (7, 17), (4, 13)):
        t.rect(x, y, 2, 2, ROCK[1]); t.px(x, y, ROCK[2])
    t.ell(13, 12.5, 6, 5.6, ROCK[4]); t.ell(13, 12.8, 5, 4.7, "purple0"); 
    for x, y, h in ((9, 14, 3), (11, 15, 5), (14, 15, 6), (16, 14, 4), (12, 11, 3)):
        t.rect(x, y - h + 1, 2, h, "purple2"); t.rect(x, y - h + 1, 1, h, "purple3"); t.px(x + 1, y, "purple1")
    t.px(12, 10, "white3")
    return finish(t, (12, 21, 11, 2.4))


@obj("clay_mound")
def clay(s, d):
    t = Cv(20, 16)
    tn = [H("#8a4f42"), H("#b56f55"), H("#d3916d"), H("#eab58c")]
    if d:
        t.ell(10, 11, 8, 3, tn[1]); t.ell(10, 11.4, 5.5, 1.8, tn[0]); t.rect(4, 9, 5, 1, tn[2])
        return finish(t)
    t.put(t.m_ell(10, 13, 9, 10) & t.m_rect(0, 0, 20, 14), tn[1])
    t.put(t.m_ell(8.5, 12, 7, 8) & t.m_rect(0, 0, 20, 12), tn[2])
    t.put(t.m_ell(7, 8, 3.4, 3), tn[3])
    t.pts([(12, 7), (13, 8), (13, 9), (5, 11), (6, 11), (7, 12), (15, 11), (16, 11)], tn[0])
    t.pts([(11, 5), (12, 5), (3, 12), (4, 12)], tn[3])
    return finish(t, (10, 13.4, 9.4, 2))


@obj("boulder_mossy")
def mossy(s, d):
    t = Cv(36, 32)
    boulder(t, [(3, 28), (1, 20), (4, 11), (11, 4), (21, 3), (30, 8), (34, 17), (34, 28)], facets=[([(11, 4), (21, 3), (30, 8), (20, 12)], 3), ([(20, 12), (30, 8), (34, 18), (26, 24)], 2)])
    t.pts([(20, 13), (20, 14), (21, 15), (21, 16), (22, 17), (10, 22), (11, 22), (12, 23)], ROCK[1])
    for x, y, rx, ry in ((13, 7, 8, 3.4), (24, 6, 7, 3), (7, 13, 4, 4), (30, 12, 3, 4)):
        t.leaves(x, y, rx, ry, ["grass0", "grass1", "grass2", "grass3"], f"moss{x}", 1.6, 2.2, .1)
    t.pts([(18, 5), (19, 5), (18, 4)], "white3")
    for x in range(4, 33, 3):
        t.rect(x, 27 - x % 2, 1, 2, "grass1")
    return finish(t, (18, 28, 17, 2.8))


@obj("ice_spike")
def ice_spike(s, d):
    t = Cv(20, 34)
    for x, w, h in ((5, 5, 14), (15, 5, 17), (10, 8, 28)):
        base, t = t, Cv(20, 34)
        y = 30
        t.poly([(x - w / 2, y), (x - .5, y - h), (x + .5, y - h), (x + w / 2, y)], "ice1")
        t.poly([(x - w / 2, y), (x - .5, y - h), (x + .5, y - h), (x + w * .1, y)], "ice2")
        t.poly([(x - w / 2 + 1, y), (x - .5, y - h), (x + .5, y - h), (x - w * .15, y)], "ice3")
        base.blit(t.outline(), 0, 0)
        t = base
    t.rect(1, 29, 18, 2, "white3"); t.rect(3, 28, 5, 1, "white3"); t.rect(12, 28, 5, 1, "white3"); t.rect(2, 31, 16, 1, "ice2")
    return finish(t, (10, 31, 9.4, 2))


@obj("stalagmite")
def stalag(s, d):
    t = Cv(20, 32)
    tn = [H("#4a4058"), H("#665c77"), H("#837a93"), H("#a49bb0"), H("#c6bfce")]
    for x, w, h in ((15, 7, 12), (5, 6, 9), (10, 11, 26)):
        base, t = t, Cv(20, 32)
        for y in range(h):
            k = y / h
            ww = max(1, w * (k ** .8) * (1 + .1 * math.sin(y * 1.3)))
            a, b = round(x - ww / 2), round(x + ww / 2)
            for i in range(a, max(b, a + 1)):
                u = (i - a) / max(1, b - a)
                t.px(i, 28 - h + y, tn[4] if u < .16 else tn[3] if u < .4 else tn[2] if u < .75 else tn[1])
            if y % 5 == 4:
                t.rect(a + 1, 28 - h + y, max(1, (b - a) // 2), 1, tn[2])
        base.blit(t.outline(), 0, 0)
        t = base
    return finish(t, (10, 28, 9.4, 2.2), outline=False)


@obj("glow_shroom")
def glow(s, d):
    t = Cv(20, 22)
    t.put(t.m_ell(10, 11, 9.8, 9.8), c("teal", 3, 38))
    for x, y, w in ((5, 12, 3), (15, 10, 4), (10, 5, 5)):
        t.rect(x - 1, y, 2, 19 - y, "white2"); t.px(x, y + 3, "white1"); t.rect(x, y + 1, 1, 18 - y, "ice2")
        t.put(t.m_ell(x, y, w, w * .85) & t.m_rect(0, 0, 20, y + 1), "teal2")
        t.put(t.m_ell(x - 1, y - 1, w * .6, w * .5) & t.m_rect(0, 0, 20, y), "teal3"); t.rect(x - w + 1, y + 1, 2 * w - 1, 1, "teal1")
        t.px(x + 1, y - 1, "white3"); t.px(x - 2, y - 1, "white3")
    on = t.a[..., 3] == 255
    t.outline(on)
    return t


# ---------------------------------------------------------------- small wild decor

FLOW = dict(spring=[("pink2", "yellow3"), ("white3", "yellow2"), ("purple2", "yellow3")], summer=[("red2", "yellow3"), ("yellow2", "orange1"), ("white3", "yellow2")],
            autumn=[("orange2", "yellow3"), ("purple2", "yellow2"), ("yellow2", "orange1")], winter=[("ice1", "white3"), ("white3", "yellow2"), ("pink3", "yellow2")])


@obj("flower_patch")
def flowers(s, d):
    t = Cv(16, 16)
    f = fol("oak", s) if s != "winter" else fol("pine", s)
    for x, y in ((3, 13), (8, 14), (12, 13), (6, 9), (11, 8)):
        t.pts([(x - 1, y), (x - 2, y - 1), (x + 1, y), (x + 2, y - 1), (x, y + 1)], f[1]); t.px(x - 1, y - 1, f[2])
    for (x, y), k in zip(((4, 9), (9, 11), (13, 9), (6, 4), (11, 4)), (0, 1, 2, 2, 0)):
        p, h = FLOW[s][k]
        t.line(x, y + 1, x, y + 4, f[1])
        t.art(x - 1, y - 1, ["ppp", "php", "dpd"], dict(p=p, h=h, d=dark(col(p))))
    return t.outline(color=mix(f[0], c("ink", 0), .35))


@obj("tall_grass")
def tall(s, d):
    t = Cv(18, 20)
    f = fol("birch", s) if s != "winter" else [H("#6889a8"), H("#8fb0c4"), H("#bcd3dd"), H("#e8f0f0")]
    for i, (x, top) in enumerate(((3, 9), (6, 5), (9, 3), (12, 6), (15, 9), (5, 11), (13, 11), (8, 8), (10, 10))):
        t.curve([(9 + (x - 9) * .6, 18), (x, 13), (x + (x - 9) * .35, top)], f[1 + (i * 2) % 3], lambda u: 2 if u < .55 else 1)
    if s == "autumn" or s == "summer":
        for x, y in ((9, 2), (4, 5), (15, 8)):
            t.rect(x, y, 1, 3, "sand2")
    return finish(t)


@obj("fern_clump")
def ferns(s, d):
    t = Cv(24, 20)
    f = fol("tropic", s)
    for x2, y2, cx, cy, a, b in ((12, 2, 12, 8, f[2], f[1]), (4, 5, 8, 4, f[2], f[1]), (20, 5, 16, 4, f[2], f[1]), (1, 13, 4, 6, f[3], f[2]), (22, 13, 20, 6, f[3], f[2]), (7, 16, 8, 10, f[3], f[2]), (17, 16, 16, 10, f[3], f[2])):
        for i in range(13):
            u = i / 12
            x = (1 - u) ** 2 * 12 + 2 * u * (1 - u) * cx + u * u * x2
            y = (1 - u) ** 2 * 17 + 2 * u * (1 - u) * cy + u * u * y2
            L = round(3.4 * (1 - u) * min(1, u * 4))
            if i % 2:
                for k in range(1, L + 1):
                    t.px(round(x) - k, round(y) + (0 if abs(x2 - 12) < 6 else k), b); t.px(round(x) + k, round(y) - (0 if abs(x2 - 12) < 6 else k), b)
            t.px(round(x), round(y), a)
    return finish(t, (12, 17, 8, 2))


@obj("mushroom_ring")
def ring(s, d):
    t = Cv(48, 32)
    t.put(t.m_ell(23.5, 16, 19, 11) & ~t.m_ell(23.5, 16, 14, 7.5), c("grass", 1, 90))
    out = Cv(48, 32)
    n = 11
    for i in sorted(range(n), key=lambda i: math.sin(i / n * math.tau)):
        a = i / n * math.tau
        x, y = round(23.5 + math.cos(a) * 18.5), round(16 + math.sin(a) * 10.5)
        big = i % 3 == 0
        w = 4 if big else 3
        o = Cv(12, 12)
        o.rect(5, 6, 2, 4, "sand3"); o.px(6, 7, "sand2"); o.px(6, 9, "sand2")
        ramp = "red" if i % 2 == 0 else "orange"
        o.put(o.m_ell(5.5, 6, w, w) & o.m_rect(0, 0, 12, 7), f"{ramp}2"); o.rect(6 - w + 0, 6, w * 2 - 1, 1, f"{ramp}1"); o.px(4, 4, "white3"); o.px(7, 5, "white3")
        if big:
            o.px(5, 3, f"{ramp}3")
        out.blit(finish(o, (5.5, 10, 3, 1.2)), x - 6, y - 7)
    t.blit(out, 0, 0)
    return t


@obj("lily_pads")
def lily(s, d):
    t = Cv(32, 16)
    f = fol("oak", s) if s != "winter" else fol("pine", s)
    for x, y, r in ((7, 9, 6), (19, 5, 5), (25, 11, 5.4), (15, 12, 3)):
        t.ell(x, y + 1, r, r * .62, f[0]); t.ell(x, y, r, r * .6, f[2]); t.put(t.m_ell(x - .5, y - .5, r * .7, r * .35), f[3])
        t.poly([(x, y), (x + r + 1, y - 2), (x + r + 1, y + 1)], (0, 0, 0, 0)); t.line(x, y, x - r * .6, y + 1, f[1])
    if s in ("spring", "summer"):
        t.art(4, 3, ["..p..", "ppPpp", ".PyP.", "ppppp"], dict(p="pink2", P="pink3", y="yellow2")); t.art(24, 7, [".p.", "PyP", "ppp"], dict(p="white2", P="white3", y="yellow2"))
    return t


@obj("seaweed_patch")
def seaweed(s, d):
    fr = []
    for k in range(4):
        t = Cv(16, 20)
        for x, top, r in ((4, 7, "teal"), (8, 3, "jungle"), (12, 8, "teal"), (6, 11, "jungle"), (10, 11, "jungle")):
            for y in range(top, 18):
                xx = x + round(math.sin(y * .7 + k * 1.57 + x) * (1.4 if y < 12 else .7))
                t.rect(xx, y, 2, 1, f"{r}2"); t.px(xx, y, f"{r}3" if y % 4 else f"{r}2")
        fr.append(finish(t))
    return fr


@obj("coral_patch")
def coral(s, d):
    t = Cv(24, 20)
    for x, y, r in ((6, 17, "pink"), (18, 17, "orange")):
        for a, l in ((2.3, 8), (1.57, 11), (.9, 8)):
            x2, y2 = x + math.cos(a) * l, y - math.sin(a) * l
            t.line(x, y, x2, y2, f"{r}2", 2); t.line(x - 1, y - 1, x2 - 1, y2, f"{r}3")
            t.rect(round(x2) - 1, round(y2) - 1, 3, 2, f"{r}3")
    t.ball(12, 15, 4.5, 3.6, "purple", ["purple1", "purple2", "purple3"]); t.pts([(10, 14), (12, 13), (14, 15), (12, 16)], "purple1")
    return finish(t)


def bone(t, x1, y1, x2, y2, w=2):
    t.line(x1, y1, x2, y2, "sand2" if w > 1 else "sand3", w)
    t.line(x1, y1 - (w > 1), x2, y2 - (w > 1), "sand3")
    for x, y in ((x1, y1), (x2, y2)):
        t.rect(x - 1, y - 1, 3, 3, "sand3"); t.px(x + 1, y + 1, "sand2")


@obj("bones_decor")
def bones(s, d):
    t = Cv(40, 20)
    for i in range(5):  # ribs rising from the sand
        x = 14 + i * 5
        t.curve([(x, 16), (x - 4, 9), (x + 1, 4 + abs(i - 2))], "sand2", 2); t.curve([(x - 1, 16), (x - 5, 9), (x, 4 + abs(i - 2))], "sand3")
    t.rect(11, 15, 25, 3, "sand2"); t.rect(11, 15, 24, 1, "sand3")
    t.ell(6, 13, 5, 4, "sand3"); t.ell(6.6, 14, 4.6, 3.4, "sand2"); t.ell(5.6, 12.6, 4, 2.8, "sand3"); t.ell(6, 13, 1.4, 1.4, "brown0"); t.rect(1, 15, 6, 2, "sand3"); t.pts([(2, 17), (4, 17)], "sand3")
    return finish(t, (20, 17.4, 18, 2))


@obj("dino_nest_decor")
def nest(s, d):
    t = Cv(32, 24)
    for x, y, r in ((11, 10, "teal"), (21, 10, "orange"), (16, 8, "purple")):
        t.ball(x, y, 4.4, 6, r, [f"{r}1", f"{r}2", f"{r}3"])
        t.rect(x - 1, y - 1, 2, 2, f"{r}1"); t.px(x + 2, y + 2, f"{r}1"); t.px(x - 2, y + 3, f"{r}1")
    t.outline()
    r = rng("nest")
    t.put(t.m_ell(16, 16.5, 14.4, 5.6) & ~t.m_ell(16, 12, 11, 3), "wood2")
    for i in range(34):
        x, y = 3 + r.random() * 24, 13 + r.random() * 8
        t.line(x, y, x + 4 + r.random() * 3, y + r.choice([-2, -1, 1, 2]), r.choice(["wood1", "wood3", "wood4", "wood2"])) if ((x + 2 - 16) / 13) ** 2 + ((y - 16.5) / 5) ** 2 < 1 and y > 14 - abs(x - 16) * .1 else None
    return finish(t, (16, 20.5, 15, 2.8))
