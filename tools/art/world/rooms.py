"""Six wallpapers and six floors for rooms of their own. Same rules as in terrain.py: 32x32, walls two tiles tall with a rail and a
skirting board, and calm enough that furniture stands out in front of them."""
import math

from lib import Cv, mix, rng


def h(s):
    return (int(s[1:3], 16), int(s[3:5], 16), int(s[5:7], 16), 255)


def wrap(t, x, y, rows, key, flip=False):
    """A stamp that goes on at the other edge."""
    for j, r in enumerate(rows):
        for i, ch in enumerate(r[::-1] if flip else r):
            if ch in key:
                t.px((x + i) % 32, (y + j) % 32, key[ch])


def trail(t, x, y, pts, colour):
    for a, b in pts:
        t.px((x + a) % 32, (y + b) % 32, colour)


# -- floors --------------------------------------------------------------------
def floor_reed():
    """Woven mats: bundles of four reeds, over and under."""
    t = Cv(32, 32, h("#dcbc82"))
    for j in range(4):
        for i in range(4):
            x, y = i * 8, j * 8
            a, lit, low = h("#dfc089"), h("#edd6a3"), h("#cfab70")
            across = (i + j) % 2 == 0
            t.rect(x, y, 8, 8, a)
            for k in range(4):
                if across:
                    t.rect(x, y + k * 2, 8, 1, lit if k % 2 == 0 else a); t.rect(x, y + k * 2 + 1, 8, 1, low)
                else:
                    t.rect(x + k * 2, y, 1, 8, lit if k % 2 == 0 else a); t.rect(x + k * 2 + 1, y, 1, 8, low)
            if across:
                t.rect(x, y, 1, 8, h("#bb955f")); t.rect(x + 7, y, 1, 8, h("#bb955f"))
            else:
                t.rect(x, y, 8, 1, h("#bb955f")); t.rect(x, y + 7, 8, 1, h("#bb955f"))
    return t


def floor_shellstone():
    """Pale slabs with something very old curled up in two of them."""
    line, lit = h("#b7ab9d"), h("#f3ece0")
    t = Cv(32, 32, line)
    for j in range(2):
        for i in range(2):
            x, y, a = i * 16, j * 16, h(["#e2d8c9", "#d9cebf"][(i + j) % 2])
            t.rect(x, y, 15, 15, a); t.rect(x, y, 15, 1, lit); t.rect(x, y, 1, 15, lit)
    d, l = h("#bfae9d"), h("#efe6d8")
    for cx, cy in ((7, 7), (23, 23)):
        for k in range(90):
            a = k * .15
            r = .4 + a * .45
            if r < 5.5:
                t.px(round(cx + r * math.cos(a)), round(cy + r * math.sin(a) * .95), d)
        for a in range(0, 360, 45):
            t.px(round(cx + 4 * math.cos(math.radians(a))), round(cy + 4 * math.sin(math.radians(a))), l)
    fan = [".ddd.", "dlldd", "dldld", ".dld.", "..d.."]
    wrap(t, 20, 3, fan, dict(d=d, l=l)); wrap(t, 3, 22, fan, dict(d=d, l=l), True)
    for x, y in ((28, 11), (12, 28), (4, 19), (19, 12), (11, 19)):
        t.px(x, y, d)
    return t


def floor_patchwork():
    """Offcuts from Veloria's floor, sewn together for everybody else's."""
    t = Cv(32, 32)
    cloth = ["#c97b6c", "#dfb679", "#7fa596", "#e4cfae", "#8a7ba6", "#d99a83", "#8db07c", "#7d9dbb"]
    order = [[0, 3, 2, 1], [4, 1, 5, 6], [3, 7, 0, 3], [6, 5, 1, 4]]
    for j in range(4):
        for i in range(4):
            x, y, a = i * 8, j * 8, mix(h(cloth[order[j][i]]), h("#d9bd98"), .22)
            lit, low = mix(a, h("#fffdf5"), .22), mix(a, h("#4d2f2e"), .22)
            t.rect(x, y, 8, 8, a)
            k = (i * 3 + j) % 4
            if k == 0:
                for q in range(1, 8, 2): t.rect(x, y + q, 8, 1, lit)
            elif k == 1:
                t.pts([(x + 2, y + 2), (x + 5, y + 2), (x + 2, y + 5), (x + 5, y + 5)], lit)
            elif k == 2:
                for q in range(1, 8, 3): t.rect(x + q, y, 1, 8, lit)
            t.rect(x, y, 8, 1, low); t.rect(x, y, 1, 8, low)
            for q in range(2, 8, 2):
                t.px(x + q, y, h("#f3e6cb")); t.px(x, y + q, h("#f3e6cb"))
    return t


def floor_fern():
    """The floor of the woods in autumn, without the damp."""
    t = Cv(32, 32, h("#8f8a5a"))
    r = rng("floor_fern")
    for i in range(16):
        x, y = r.randrange(32), r.randrange(32)
        for ox in (-32, 0, 32):
            for oy in (-32, 0, 32):
                t.ell(x + ox, y + oy, 3.6, 2.6, h(["#98945f", "#868253", "#9c8f5c"][i % 3]))
    frond = ["......l", ".l.l.ll", "..lmlm.", ".lmmm..", "lmmdl..", ".mdmml.", "md.mm..", "d...m.."]
    k = dict(l=h("#7fa761"), m=h("#5f8c54"), d=h("#4b7049"))
    for x, y, f in ((3, 3, 0), (20, 9, 1), (8, 19, 1), (25, 24, 0)):
        wrap(t, x, y, frond, k, f)
    leaf = [".aa", "abb", "cb."]
    for x, y, a, b, f in ((14, 4, "#d99a55", "#c07f43", 0), (28, 2, "#c9705a", "#a85a4c", 1), (2, 14, "#c9705a", "#a85a4c", 0), (17, 21, "#e0b860", "#c79a49", 1), (3, 28, "#d99a55", "#c07f43", 1), (30, 17, "#e0b860", "#c79a49", 0)):
        wrap(t, x, y, leaf, dict(a=h(a), b=h(b), c=h("#6f5b41")), f)
    return t


def floor_ember():
    """Dark slabs, and a glow between them that is only warm."""
    t = Cv(32, 32, h("#c9653c"))
    glow = h("#eb9350")
    for x, y, w in ((0, 7, 6), (12, 7, 5), (22, 15, 7), (4, 23, 8), (18, 31, 6), (26, 23, 4)):
        t.rect(x, y, w, 1, glow)
    slabs = [(0, 0, 11, 8), (11, 0, 12, 8), (23, 0, 9, 8), (0, 8, 7, 8), (7, 8, 13, 8), (20, 8, 12, 8), (0, 16, 14, 8), (14, 16, 9, 8), (23, 16, 9, 8), (0, 24, 9, 8), (9, 24, 11, 8), (20, 24, 12, 8)]
    for i, (x, y, w, hh) in enumerate(slabs):
        a = h(["#57536b", "#615d75", "#5b5770"][i * 5 % 3])
        t.rect(x, y, w - 1, hh - 1, a); t.rect(x, y, w - 1, 1, h("#77738a")); t.rect(x, y + hh - 2, w - 1, 1, h("#49455c"))
        t.px(x, y, h("#8d4a3c")); t.px(x + w - 2, y, h("#8d4a3c")); t.px(x, y + hh - 2, h("#8d4a3c")); t.px(x + w - 2, y + hh - 2, h("#8d4a3c"))
        t.rect(x + 2 + i % 3, y + 3 + i % 2, 3, 1, h("#6d6980"))
    return t


def floor_ice():
    """Lake ice, cut square and polished; a skate has been over it."""
    line = h("#9cc3dc")
    t = Cv(32, 32, line)
    for j in range(2):
        for i in range(2):
            x, y, a = i * 16, j * 16, h(["#cfe8f1", "#c3e0ed"][(i + j) % 2])
            t.rect(x, y, 15, 15, a); t.rect(x, y, 15, 1, h("#e9f7f9")); t.rect(x, y, 1, 15, h("#e9f7f9")); t.rect(x + 14, y + 1, 1, 14, h("#b1d3e4"))
    w, d = h("#f2fbfa"), h("#b1d3e4")
    for x, y, n in ((3, 9, 5), (5, 10, 4), (21, 7, 4), (24, 27, 4), (22, 26, 5)):
        for k in range(n):
            t.px(x + k, y - k, w)
    for pts in ([(4, 20), (5, 21), (6, 21), (7, 22), (8, 24), (9, 25), (7, 23), (9, 22), (10, 21)], [(25, 4), (26, 5), (26, 6), (27, 7), (28, 7), (25, 7)]):
        t.pts(pts, d)
    t.pts([(18, 12), (12, 4), (11, 27), (20, 20), (29, 21)], w)
    return t


# -- walls ---------------------------------------------------------------------
def wall_reef(frame):
    t = Cv(32, 32, h("#8fd0d3"))
    for y in range(3, 28):
        t.rect(0, y, 32, 1, h("#a5dcd8") if y < 9 else h("#93d1d3") if y < 17 else h("#7cc0cb"))
    for x in range(0, 32, 2):       # the bands run into each other
        t.px(x, 9, h("#a5dcd8")); t.px(x + 1, 16, h("#7cc0cb"))
    fish = [".ff..f", "fffff.", "fkfff.", ".ff..f"]
    for x, y, a, b, f in ((3, 6, "orange2", "ink0", 0), (19, 11, "yellow2", "ink0", 1)):
        wrap(t, x, y, ["f..ff.", ".fffff", ".fffkf", "f..ff."], dict(f=a, k=b), f)
    for x, y in ((12, 6), (13, 12), (27, 6), (29, 9), (2, 15), (15, 16)):
        t.px(x, y, "white3"); t.px(x + 1, y, h("#cdeeea"))
    branch = ["..c...c.", "c.c.c.c.", "ccc.c.cc", "..c.ccc.", "..ccc...", "...cd...", "...cd...", "...cd...", "...cd..."]
    wrap(t, 1, 19, branch, dict(c="pink2", d="pink1"))
    wrap(t, 17, 19, branch, dict(c="orange2", d="orange1"), True)
    fan = [".aaaaa.", "aababaa", "abaabaa", "aabaaba", ".aabaa.", "..aba..", "...b..."]
    wrap(t, 9, 21, fan, dict(a="purple2", b="purple1"))
    weed = ["g..", ".g.", ".gg", "gg.", ".g.", ".gg", "gg.", ".g."]
    wrap(t, 26, 20, weed, dict(g="teal1")); wrap(t, 29, 22, weed[2:], dict(g="teal1"), True)
    return frame(t, "sand1", "sand0")


def wall_quilt(frame):
    t = Cv(32, 32)
    cloth = ["#efc9a8", "#e6a693", "#f3e2bd", "#b9cfae", "#eab9b4", "#c5cfdc"]
    order = [[0, 1, 2, 3], [4, 2, 5, 0], [2, 3, 4, 1]]
    for j in range(3):
        for i in range(4):
            x, y, a = i * 8, 3 + j * 8 + (j > 0), h(cloth[order[j][i]])
            low, lit = mix(a, h("#8f4230"), .22), mix(a, h("#fffdf5"), .5)
            t.rect(x, y, 8, 9, a)
            k = (i + j * 2) % 4
            if k == 0:
                t.pts([(x + 4, y + 2), (x + 3, y + 3), (x + 5, y + 3), (x + 2, y + 4), (x + 6, y + 4), (x + 3, y + 5), (x + 5, y + 5), (x + 4, y + 6)], low); t.px(x + 4, y + 4, "red2")
            elif k == 1:
                for q in range(2, 8, 2): t.rect(x + q, y + 1, 1, 7, lit)
            elif k == 2:
                t.pts([(x + 2, y + 2), (x + 5, y + 3), (x + 3, y + 5), (x + 6, y + 6)], "red2"); t.pts([(x + 3, y + 2), (x + 6, y + 3), (x + 4, y + 5), (x + 7, y + 6)], low)
            else:
                for q in range(8):
                    for u in range(1, 8):
                        if (q + u) % 4 == 0: t.px(x + q, y + u, lit)
            t.rect(x, y, 8, 1, low); t.rect(x, y, 1, 9, low)
            for q in range(1, 8, 2): t.px(x + q, y + 1, "white3")
            for q in range(2, 9, 2): t.px(x + 1, y + q, "white3")
    return frame(t, "wood3", "wood2")


def wall_night(frame):
    """Not stars but moths, round lights that nobody has put out."""
    t = Cv(32, 32, h("#4a3c6b"))
    for x, y in ((3, 12), (17, 5), (30, 15), (13, 22), (20, 25), (9, 5), (25, 21), (1, 24)):
        t.px(x, y, h("#6f5d96"))
    moth = ["a.....a", "aba.aba", "abbkbba", ".abkba.", "..aka..", ".aa.aa.", ".a...a."]
    for x, y, a, b in ((4, 5, "#cfe6b4", "#8fbf8e"), (20, 14, "#f0d79c", "#cf9f63"), (3, 20, "#cbaee0", "#9a78bd")):
        wrap(t, x, y, moth, dict(a=h(a), b=h(b), k="white3"))
    for x, y in ((23, 7), (13, 15), (27, 24)):
        for dx in range(-2, 3):
            for dy in range(-2, 3):
                if abs(dx) + abs(dy) <= 2: t.px((x + dx) % 32, y + dy, h("#665083"))
        t.pts([(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)], "yellow1"); t.px(x, y, "yellow3")
    return frame(t, "wood1", "brown1")


def wall_fern(frame):
    t = Cv(32, 32, h("#cfdcae"))
    for x, y, n, f, tone in ((8, 27, 21, 0, 0), (24, 27, 17, 1, 0), (16, 27, 13, 0, 1), (0, 27, 12, 1, 1)):
        dark_, lit = ("#4d7f58", "#7fae6d") if tone == 0 else ("#8db483", "#a9c896")
        for k in range(n):
            u = k / n
            bend = round(6 * u * u) * (-1 if f else 1)
            t.px((x + bend) % 32, y - k, h(dark_))
            w = round(4.6 * math.sin(math.pi * min(1, .25 + u * .75)))
            if k % 2 == 0 and k > 2:
                for q in range(1, w + 1):
                    t.px((x + bend - q) % 32, y - k + q // 2, h(lit)); t.px((x + bend + q) % 32, y - k + q // 2, h(dark_ if q == w else lit))
    for x, y in ((4, 7), (18, 5), (29, 9)):
        t.pts([(x, y), (x + 1, y), (x, y + 1)], h("#a9c896")); t.px(x + 1, y + 1, h("#8db483"))
    return frame(t, "wood3", "wood2")


def wall_map(frame):
    """The bay as somebody remembers it: a coast, a way, and where the way goes."""
    sea, land, ink_, line = h("#efdcb0"), h("#d9c088"), h("#a5794f"), h("#8f5b41")
    t = Cv(32, 32, sea)
    for y in range(3, 28):
        for x in range(32):
            v = math.sin(x * math.tau / 32 + 1) * 3.4 + math.sin(x * math.tau / 16 + y * .5) * 1.6 + 16
            if y > v: t.px(x, y, land)
    for y in range(4, 28):
        for x in range(32):
            if t.get(x, y) == land and t.get(x, y - 1) == sea: t.px(x, y, ink_)
    for x, y in ((3, 6), (24, 5), (13, 9), (28, 11)):
        for dx, dy in ((0, 1), (1, 0), (2, 0), (3, 1)): t.px((x + dx) % 32, y + dy, h("#c9ad7d"))
    for x, y in ((3, 25), (5, 24), (7, 22), (10, 21), (13, 21), (16, 22), (19, 23), (22, 22), (24, 20)):
        t.px(x, y, "red1"); t.px(x + 1, y, "red1")
    t.art(26, 17, ["r.r", ".r.", "r.r"], dict(r="red2"))
    t.art(15, 24, ["..d..", ".ddd.", "ddddd"], dict(d=line)); t.art(9, 17, [".g.", "ggg", ".d."], dict(g=h("#8c9a62"), d=line)); t.art(1, 19, [".g.", "ggg", ".d."], dict(g=h("#8c9a62"), d=line))
    t.art(17, 4, ["...d...", "...r...", "..dr...", "ddd.ddd", "...dd..", "...d...", "...d..."], dict(d=line, r="red2"))
    return frame(t, "wood2", "wood1")


def wall_ember(frame):
    t = Cv(32, 32, h("#544f69"))
    r = rng("wall_ember")
    for i in range(20):
        x, y = r.randrange(32), r.randrange(4, 27)
        t.rect(x, y, 3, 1, h("#5f5a75") if i % 2 else h("#4a465e"))
    # Seams that meet: each polyline goes on at the other edge.
    seams = [[(0, 9), (5, 8), (9, 11), (15, 10), (20, 6), (26, 7), (32, 9)], [(9, 11), (8, 16), (11, 20), (9, 27)], [(20, 6), (21, 2)], [(11, 20), (18, 21), (23, 18), (28, 20), (32, 19)], [(0, 19), (4, 21), (3, 27)],
             [(23, 18), (22, 13), (26, 7)], [(18, 21), (19, 27)]]
    for wide in (1, 0):
        for s in seams:
            for (x0, y0), (x1, y1) in zip(s, s[1:]):
                n = max(abs(x1 - x0), abs(y1 - y0))
                for k in range(n + 1):
                    x, y = round(x0 + (x1 - x0) * k / n) % 32, round(y0 + (y1 - y0) * k / n)
                    if wide:
                        for dx, dy in ((0, 1), (0, -1), (1, 0), (-1, 0)): t.px((x + dx) % 32, y + dy, h("#793f47"))
                    else:
                        t.px(x, y, "orange2" if (x * 3 + y) % 7 > 2 else "yellow2" if (x + y) % 5 == 0 else "orange1")
    return frame(t, "basalt1", "basalt0")


FLOORS = {f.__name__: f for f in (floor_reed, floor_shellstone, floor_patchwork, floor_fern, floor_ember, floor_ice)}
WALLS = {f.__name__: f for f in (wall_reef, wall_quilt, wall_night, wall_fern, wall_map, wall_ember)}
