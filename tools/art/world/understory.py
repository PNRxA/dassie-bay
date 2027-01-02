"""The Understory: the founders' first house, and seven years of spring in it. Stone, moss, and a hedge that keeps the door."""
import math

import numpy as np

from fixtures import daylight
from lib import Cv, c, col, mix, rng
from nature import D as NATURE, ROCK, boulder, finish, fol, frond

D = {}
HEDGE = [col(v) for v in ("jungle0", "jungle1", "jungle2", "jungle3", "grass3")]
MOSS = [col(v) for v in ("grass0", "grass1", "grass2", "grass3", "grass4")]
STONE = ROCK
ROOT = [col(v) for v in ("brown0", "brown1", "brown2", "brown3", "brown4")]
NIGHT = [col("teal0"), mix(col("teal0"), col("ink0"), .45), mix(col("teal0"), col("ink0"), .8)]


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


def courses(t, x, y, w, h, tones=STONE, seed=0, size=(10, 6)):
    """Dressed stone in rows; no two blocks quite alike."""
    r = rng("courses", seed, x, y)
    t.rect(x, y, w, h, tones[1])
    j, yy = 0, y
    while yy < y + h:
        bh = min(size[1], y + h - yy)
        xx = x - (size[0] // 2 if j % 2 else 0)
        while xx < x + w:
            bw = size[0] + r.randint(-2, 2)
            a, b = max(x, xx), min(x + w, xx + bw - 1)
            if b > a:
                k = 3 if r.random() < .3 else 2
                t.rect(a, yy, b - a, bh - 1, tones[k]); t.rect(a, yy, b - a, 1, tones[k + 1])
                if r.random() < .3 and b - a > 4:
                    t.px(a + r.randint(1, b - a - 2), yy + bh // 2, tones[k - 1])
            xx += bw
        yy += size[1]; j += 1


def moss(t, x, y, w, seed=0, drip=4):
    """A cushion along an upper edge, with runs hanging down."""
    r = rng("moss", seed, x, y)
    for i in range(w):
        h = 2 + round(1.2 * math.sin(i * .7 + seed)) + (r.randint(0, drip) if (i + seed) % 4 == 0 else 0)
        for j in range(-1, max(1, h)):
            t.px(x + i, y + j, MOSS[3] if j < 0 else MOSS[2] if j < h - 1 else MOSS[1])
        if r.random() < .22:
            t.px(x + i, y - 1, MOSS[4])


def vine(t, x, y, n, seed=0, flower=None):
    """A hanging strand, a leaf to each side in turn."""
    for j in range(n):
        xx = x + round(math.sin(j * .5 + seed) * 1.2)
        t.px(xx, y + j, MOSS[0])
        if j % 3 == 1:
            s = 1 if j % 2 else -1
            t.px(xx + s, y + j, MOSS[2]); t.px(xx + 2 * s, y + j, MOSS[3]); t.px(xx + s, y + j + 1, MOSS[1])
    if flower:
        t.pts([(x - 1, y + n), (x + 1, y + n), (x, y + n - 1), (x, y + n + 1)], flower); t.px(x, y + n, "yellow2")


def fernlet(t, x, y, r=9, seed=0, n=5):
    for k in range(n):
        a = -math.pi / 2 + (k - (n - 1) / 2) * (1.9 / n) * 1.3
        ex, ey = x + math.cos(a) * r, y + math.sin(a) * r * .9
        cx, cy = x + math.cos(a) * r * .6, y + math.sin(a) * r * 1.1 - 2
        frond(t, x, y, cx, cy, ex, ey + abs(math.cos(a)) * 3, [MOSS[3], MOSS[1], MOSS[0]], 3, 1)


@obj("door_hedge_hall")
def gate(s, d):
    """An arch in the old wall, and steps that go down into green light."""
    t = Cv(64, 64)
    m = (t.m_ell(31.5, 30, 29, 26) | t.m_rect(3, 30, 57, 32)) & t.m_rect(0, 0, 64, 62)
    b = Cv(64, 64); courses(b, 0, 0, 64, 62, seed=3)
    t.a[m] = b.a[m]
    hole = (t.m_ell(31.5, 31, 17, 17) | t.m_rect(15, 31, 34, 31)) & t.m_rect(0, 0, 64, 62)
    ring = (t.m_ell(31.5, 31, 23, 23) | t.m_rect(9, 31, 46, 31)) & t.m_rect(0, 0, 64, 62) & ~hole
    t.put(ring, STONE[3])
    for i in range(0, 12):                                                                   # wedge stones
        a = math.pi * i / 11
        t.line(31.5 - math.cos(a) * 17.5, 31 - math.sin(a) * 17.5, 31.5 - math.cos(a) * 23, 31 - math.sin(a) * 23, STONE[1])
    for y in range(37, 62, 7):
        t.rect(9, y, 6, 1, STONE[1]); t.rect(49, y, 6, 1, STONE[1])
    t.put(ring & ~t.m_ell(32.5, 32, 22.5, 22.5) & t.m_rect(0, 0, 64, 31), STONE[4]); t.rect(9, 31, 1, 31, STONE[4])
    for k, i in enumerate(NIGHT):
        t.put(hole & (t.m_ell(31.5, 31 + k, 17 - k * 3, 17 - k * 3) | t.m_rect(15 + k * 3, 31, 34 - k * 6, 31)), i)
    for k in range(5):                                                                       # the steps, darker the deeper
        y, w = 58 - k * 5, 32 - k * 4
        tone = [STONE[3], STONE[2], mix(STONE[2], STONE[1], .6), STONE[1], STONE[0]][k]
        t.rect(32 - w // 2, y, w, 3, tone); t.rect(32 - w // 2, y, w, 1, mix(tone, STONE[4], .5)); t.rect(32 - w // 2, y + 3, w, 2, NIGHT[1])
    for x, y in ((27, 34), (37, 30), (31, 26), (35, 38)):                                    # somebody down there is glowing
        t.px(x, y, "teal3"); t.px(x + 1, y, "teal2")
    t.outline()
    k = Cv(64, 64)                                                                           # keystone with a leaf on it
    k.poly([(26, 4), (37, 4), (35, 17), (28, 17)], STONE[3]); k.rect(26, 4, 11, 1, STONE[4]); k.rect(28, 15, 7, 2, STONE[2]); k.outline()
    k.art(29, 7, ["..g..", ".gGg.", "gGGGg", ".gGg.", "..g.."], dict(g=MOSS[2], G=MOSS[3])); t.blit(k, 0, 0)
    q = Cv(64, 64)
    moss(q, 5, 17, 11, 1); moss(q, 15, 8, 11, 2, 3); moss(q, 39, 7, 10, 5, 3); moss(q, 49, 16, 10, 4, 6)
    q.leaves(9, 50, 5.4, 5.6, HEDGE, "g1", 2, 2.4); q.leaves(9, 57, 5.6, 3.4, HEDGE, "g2", 2, 2.4); q.leaves(55, 55.5, 5.4, 4.6, HEDGE, "g3", 2, 2.4)
    q.outline(); t.blit(q, 0, 0)
    for x, y, n, f in ((18, 17, 13, None), (23, 13, 8, "white3"), (42, 14, 17, None), (47, 20, 9, "white3"), (38, 11, 6, None)):
        vine(t, x, y, n, x, f)
    for x, y in ((6, 47), (11, 53), (54, 54), (58, 57)):
        t.pts([(x, y), (x + 1, y), (x, y + 1)], "white3"); t.px(x + 1, y + 1, "yellow2")
    return finish(t, (32, 61, 30, 2.4), outline=False)


D["exit_hedge_hall"] = daylight(("grass", 4))


def clipped(t, m, seed, tones, box=None):
    """A solid cut out of hedge: leafy inside, but with the edge the shears gave it."""
    b = Cv(t.w, t.h)
    ys, xs = np.nonzero(m)
    x0, x1, y0, y1 = box or (xs.min(), xs.max(), ys.min(), ys.max())
    b.put(m, tones[1])
    b.leaves((x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) * .68 + 1, (y1 - y0) * .68 + 1, tones, seed, 1.7, 2.2)
    b.a[~m] = 0
    b.outline()
    t.blit(b, 0, 0)


@obj("sir_privet")
def privet(s, d):
    """A knight, clipped out of a hedge a very long time ago."""
    t = Cv(56, 76)
    G = [col(v) for v in ("jungle0", "jungle1", "jungle2", "grass2", "grass3")]
    for x, y, cx, cy, ex, ey in ((28, 14, 31, 2, 43, 6), (28, 14, 25, 1, 15, 3), (42, 32, 50, 22, 53, 30), (38, 56, 48, 52, 51, 60)):      # everything he didn't ask for
        b = Cv(56, 76)
        b.curve([(x, y), (cx, cy), (ex, ey)], G[1])
        for q in (.45, .7, .95):
            px = (1 - q) ** 2 * x + 2 * q * (1 - q) * cx + q * q * ex; py = (1 - q) ** 2 * y + 2 * q * (1 - q) * cy + q * q * ey
            b.ell(round(px), round(py) - 1, 2.2, 1.6, G[4]); b.ell(round(px) + 1, round(py) + 1, 1.6, 1.2, G[2])
        b.outline(); t.blit(b, 0, 0)
    legs = [t.m_poly([(x, 56), (x + 12, 56), (x + 13, 74), (x - 1, 74)]) for x in (15, 29)]
    for k, m in enumerate(legs):
        clipped(t, m, f"leg{k}", G[:4] + [G[3]])
    clipped(t, t.m_poly([(17, 48), (39, 48), (44, 62), (36, 59), (28, 63), (20, 59), (12, 62)]), "skirt", G)
    clipped(t, t.m_poly([(13, 34), (18, 30), (38, 30), (43, 34), (40, 51), (16, 51)]), "chest", G)
    t.rect(16, 50, 25, 2, "brown1"); t.rect(16, 50, 25, 1, "brown2")                          # a belt, for the shears
    for x, k in ((11, 0), (45, 1)):
        clipped(t, t.m_ell(x, 37, 7.2, 6.4) & ~t.m_rect(0, 41, 56, 20), f"pauldron{k}", G)
        clipped(t, t.m_poly([(x - 4, 41), (x + 4, 41), (x + (9 if k == 0 else -3), 50), (x + (3 if k == 0 else -9), 50)]), f"arm{k}", G)
    sw = Cv(56, 76)                                                                          # the sword of hedge he leans on
    sw.rect(26, 50, 5, 20, "grass3"); sw.rect(26, 50, 2, 20, "grass4"); sw.rect(30, 50, 1, 20, "grass2"); sw.poly([(26, 70), (31, 70), (28.5, 75)], "grass3")
    sw.rect(20, 48, 17, 3, "grass2"); sw.rect(20, 48, 17, 1, "grass4"); sw.rect(27, 40, 3, 8, "brown2"); sw.rect(27, 40, 1, 8, "brown3"); sw.ell(28, 38, 2.6, 2.4, "grass3"); sw.px(27, 37, "grass4")
    sw.outline(); t.blit(sw, 0, 0)
    for k, (x, y) in enumerate(((24, 43), (33, 46))):
        clipped(t, t.m_ell(x, y, 4.2, 3.2), f"hand{k}", G)
    clipped(t, t.m_poly([(17, 13), (22, 8), (34, 8), (39, 13), (39, 27), (33, 33), (28, 35), (23, 33), (17, 27)]), "helm", G)
    t.rect(19, 18, 18, 6, mix(G[0], c("ink", 0), .6)); t.rect(18, 17, 20, 1, G[4]); t.rect(18, 24, 20, 1, G[1])
    t.rect(27, 9, 2, 25, G[4]); t.rect(29, 9, 1, 25, G[1])                                    # the ridge down the middle
    for x in (22, 32):                                                                       # the light behind the visor
        t.rect(x, 19, 3, 4, "yellow2"); t.rect(x, 19, 2, 2, "yellow3")
    for x, y in ((21, 27), (24, 27), (31, 27), (34, 27), (22, 30), (25, 30), (30, 30), (33, 30)):
        t.px(x, y, G[0])
    nest = Cv(56, 76)                                                                        # let, at present
    nest.rect(4, 30, 14, 4, "wood2"); nest.rect(5, 34, 12, 1, "wood1"); nest.pts([(4, 30), (7, 29), (10, 30), (13, 29), (17, 30), (6, 32), (11, 32), (14, 33)], "wood3"); nest.pts([(5, 33), (9, 31), (13, 32)], "wood1")
    nest.ell(10.4, 26.6, 3.8, 3.2, "brown2"); nest.ell(10, 28, 2.4, 1.6, "sand2"); nest.rect(6, 24, 2, 1, "brown3"); nest.px(12, 25, "ink0"); nest.rect(14, 26, 2, 1, "yellow1"); nest.line(7, 26, 5, 21, "brown1")
    nest.outline(); t.blit(nest, 0, 0)
    for x, y, f in ((37, 66, "white3"), (19, 60, "pink3"), (20, 70, "white3"), (36, 11, "pink3"), (47, 35, "white3"), (37, 38, "white3")):
        t.pts([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], f); t.px(x, y, "yellow2")
    return finish(t, (28, 73, 22, 2.8), outline=False)


TONES = [["water1", "water2", "water3"], ["grass1", "grass2", "grass3"], ["orange1", "orange2", "yellow2"], ["purple1", "purple2", "pink2"]]


def panes(u, v):
    """number, mask and colours of every pane, for coordinates in a circle of 25: three on the rim of a quarter and two inside."""
    r, a = np.sqrt(u * u + v * v), (np.arctan2(v, u) - math.pi / 2) % math.tau               # from straight down, clockwise
    quarter, part = (a / (math.tau / 4)).astype(int), (a % (math.tau / 4)) / (math.tau / 4)
    for q in range(4):
        for k in range(5):
            m = (quarter == q) & ((r > 15.5) & (r <= 25) & (part * 3 >= k) & (part * 3 < k + 1) if k < 3 else (r > 5.5) & (r <= 14.5) & (part * 2 >= k - 3) & (part * 2 < k - 2))
            yield q * 5 + k, m, [col(c_) for c_ in TONES[(q + (k == 1) + (k == 4) * 2) % 4]]


PANES = 20


def window(lit):
    """The round window: five panes to a quarter, set from the lower left round. Three figures and a small tree, when it is done."""
    def f(s, d):
        t = Cv(64, 64)
        t.put(t.m_ell(31.5, 31.5, 31, 31), STONE[2]); t.put(t.m_ell(31.5, 31.5, 31, 31) & ~t.m_ell(32.6, 32.6, 30.4, 30.4), STONE[4]); t.put(t.m_ell(31.5, 31.5, 31, 31) & ~t.m_ell(30.4, 30.4, 30.4, 30.4), STONE[1])
        for i in range(16):
            a = i / 16 * math.tau + .1
            t.line(31.5 + math.cos(a) * 26.5, 31.5 + math.sin(a) * 26.5, 31.5 + math.cos(a) * 31, 31.5 + math.sin(a) * 31, STONE[1])
        x, y = t.grid()
        u, v = x - 31.5, y - 31.5
        r = np.sqrt(u * u + v * v)
        lead = mix(c("ink", 0), c("teal", 0), .25)
        t.put(r <= 26, lead)
        for n, m, (lo, mid, hi) in panes(u, v):
            edge = m & np.roll(m, 1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 0) & np.roll(m, -1, 1)
            if n < lit:
                t.put(edge, mid); t.put(edge & ((x + y) % 23 < 7), hi); t.put(edge & (u + v > 22), lo)
                t.put(edge & ~np.roll(edge, 1, 0), hi)
            else:
                t.put(edge, NIGHT[1]); t.put(edge & ((x - y) % 17 < 3), NIGHT[0])
        full = lit >= PANES
        t.put(r <= 5.5, "yellow2" if lit else NIGHT[0]); t.put(r <= 5.5, "yellow3" if full else "yellow1" if lit else NIGHT[0])
        t.put((r > 4.5) & (r <= 5.5), lead)
        t.art(28, 28, ["..g.g..", ".gGgGg.", "..gGg..", "...b...", "...b..."], dict(g=MOSS[1] if lit else NIGHT[2], G=MOSS[2] if lit else NIGHT[2], b=ROOT[1] if lit else NIGHT[2]))
        t.outline()
        g = Cv(64, 64)
        moss(g, 12, 6, 14, 3, 6); moss(g, 40, 5, 9, 6, 4); g.outline(); t.blit(g, 0, 0)
        for xx, yy, n in ((10, 10, 16), (52, 12, 20), (15, 7, 9)):
            vine(t, xx, yy, n, xx)
        return finish(t, outline=False)
    return f


def glow(lit):
    """What the window lays on the floor."""
    def f(s, d):
        t = Cv(80, 48)
        x, y = t.grid()
        u, v = (x - 39.5) / 38 * 25, (y - 23.5) / 22 * 25
        r = np.sqrt(u * u + v * v)
        t.a[r <= 25] = c("grass", 4, 26)
        for n, m, (lo, mid, hi) in panes(u, v):
            if n < lit:
                t.a[m] = mid[:3] + (95,); t.a[m & np.roll(m, 1, 0) & np.roll(m, -1, 0) & np.roll(m, 1, 1) & np.roll(m, -1, 1)] = hi[:3] + (130,)
        if lit:
            t.a[r <= 5] = c("yellow", 3, 130)
        return t
    return f


for _n in range(6):
    D[f"round_window_{_n}"], D[f"window_light_{_n}"] = window(_n), glow(_n)
D["round_window"], D["window_light"] = window(0), glow(0)


@obj("root_well")
def well(s, d):
    """The lift: a bucket big enough for two, a rope of vine and a bell."""
    t = Cv(48, 64)
    for x in (4, 40):                                                                       # two living posts and the beam they have grown into
        for j in range(44):
            xx = x + round(math.sin(j * .22 + x) * 1)
            t.rect(xx, 12 + j, 4, 1, ROOT[2]); t.px(xx, 12 + j, ROOT[3]); t.px(xx + 3, 12 + j, ROOT[1])
    t.curve([(5, 15), (24, 3), (42, 15)], ROOT[2], 5); t.curve([(5, 13), (24, 1), (42, 13)], ROOT[3], 1)
    t.outline()
    r = Cv(48, 64)
    r.put(r.m_ell(23.5, 50, 20, 11), STONE[2]); r.put(r.m_ell(23.5, 47, 20, 10.4), STONE[3]); r.put(r.m_ell(23.5, 47, 20, 10.4) & ~r.m_ell(24, 48, 19.6, 10.2), STONE[4])
    r.put(r.m_ell(23.5, 48, 15, 7), NIGHT[2]); r.put(r.m_ell(23.5, 50, 12, 4.6), NIGHT[1]); r.put(r.m_ell(23.5, 51, 7, 2.4), "teal1")
    for i in range(9):
        a = math.pi * i / 8
        r.line(23.5 - math.cos(a) * 19, 49 + math.sin(a) * 9, 23.5 - math.cos(a) * 19, 51 + math.sin(a) * 9, STONE[1])
    r.outline(); t.blit(r, 0, 0)
    b = Cv(48, 64)
    b.rect(23, 8, 1, 21, MOSS[1]); b.rect(24, 8, 1, 21, MOSS[3])
    for y in range(10, 28, 4):
        b.px(25, y, MOSS[3]); b.px(22, y + 2, MOSS[2])
    b.curve([(14, 34), (23.5, 24), (33, 34)], "wood3")
    b.poly([(12, 34), (36, 34), (33, 48), (15, 48)], "wood2"); b.rect(12, 34, 24, 2, "wood3"); b.rect(12, 34, 24, 1, "wood4")
    for x in (17, 22, 27, 31):
        b.rect(x, 36, 1, 12, "wood1")
    b.rect(13, 39, 22, 2, "yellow1"); b.rect(13, 39, 22, 1, "yellow2"); b.rect(33, 41, 1, 7, "wood1")
    b.outline(); t.blit(b, 0, 0)
    q = Cv(48, 64)
    q.ell(37.5, 20, 2.6, 2.6, "yellow1"); q.rect(35, 20, 6, 3, "yellow1"); q.rect(34, 23, 8, 1, "yellow2"); q.px(36, 19, "yellow3"); q.px(37, 24, "wood1"); q.rect(37, 15, 1, 3, MOSS[1])
    q.leaves(9, 9, 6, 4, HEDGE, "wa", 1.8, 2.3); q.leaves(38, 9, 5, 3.4, HEDGE, "wb", 1.8, 2.3); q.outline(); t.blit(q, 0, 0)
    moss(t, 4, 46, 7, 2, 5); moss(t, 37, 47, 6, 3, 4); vine(t, 12, 9, 10, 2); vine(t, 31, 6, 8, 5, "white3")
    return finish(t, (24, 60, 22, 2.6), outline=False)


def stairs(t, down=True):
    """Steps in a stone kerb, seen from the front: going down they get darker, going up lighter."""
    t.rect(6, 8, 36, 30, STONE[1]); t.rect(5, 7, 4, 32, STONE[3]); t.rect(39, 7, 4, 32, STONE[2]); t.rect(5, 7, 1, 32, STONE[4]); t.rect(5, 5, 38, 4, STONE[3]); t.rect(5, 5, 38, 1, STONE[4])
    for k in range(6):
        y = 9 + k * 5
        q = (5 - k) / 5 if down else k / 8
        tone = mix(STONE[3], NIGHT[1], (k / 5 if not down else (5 - k) / 5) * .0 + (q if down else .1 + k * .05))
        t.rect(9, y, 30, 3, tone); t.rect(9, y, 30, 1, mix(tone, STONE[4], .4)); t.rect(9, y + 3, 30, 2, mix(tone, NIGHT[2], .6))
    t.outline()


@obj("root_stairs_down")
def root_stairs(s, d):
    t = Cv(48, 44); stairs(t)
    for x, y, n in ((8, 8, 12), (37, 8, 9)):
        vine(t, x, y, n, x)
    moss(t, 8, 6, 9, 1, 3); moss(t, 30, 6, 10, 4, 3)
    fernlet(t, 4, 40, 7, 1); fernlet(t, 44, 40, 7, 2)
    for x, y in ((21, 15), (26, 11), (30, 17)):
        t.px(x, y, "teal3")
    return finish(t, outline=False)


@obj("root_stairs")
def root_stuck(s, d):
    """Something with no intention of moving lies across it. `_depleted`: it has let go, and one can go down."""
    if d:
        return root_stairs(s, d)
    t = Cv(48, 44); stairs(t)
    q = Cv(48, 44)
    for p, w in (([(0, 34), (16, 10), (47, 16)], 7), ([(3, 12), (26, 34), (46, 30)], 6), ([(20, 4), (16, 24), (30, 40)], 5)):
        q.curve(p, ROOT[1], w); q.curve([(a, b - 1) for a, b in p], ROOT[2], w - 2); q.curve([(a - 1, b - 2) for a, b in p], ROOT[3], 1)
        q.outline(); t.blit(q, 0, 0); q = Cv(48, 44)
    t.blit(q, 0, 0)
    for x, y, r in ((12, 20, 4), (33, 15, 4.4), (36, 32, 4), (20, 33, 3.4)):
        z = Cv(48, 44); z.leaves(x, y, r, r * .75, HEDGE, f"st{x}", 1.7, 2.2); z.outline(); t.blit(z, 0, 0)
    for x, y in ((33, 13), (12, 18), (37, 31)):
        t.pts([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "white3"); t.px(x, y, "yellow2")
    fernlet(t, 4, 40, 7, 1)
    return finish(t, outline=False)


@obj("root_stairs_up")
def stairs_up(s, d):
    t = Cv(48, 44); stairs(t, False)
    for k, a in enumerate((40, 60, 80)):                                                    # daylight from upstairs
        t.tint(t.m_poly([(12 + k * 2, 8), (34 - k * 2, 8), (38 - k * 2, 40), (8 + k * 3, 40)]), "yellow3", .12)
    moss(t, 8, 6, 9, 1, 3); moss(t, 30, 6, 10, 4, 3); fernlet(t, 44, 40, 7, 2)
    return finish(t, outline=False)


def pillar(t, x, top, bot, w=14):
    t.cyl(x, top, w, bot - top, [STONE[3], STONE[4], STONE[3], STONE[2], STONE[2], STONE[1]], 1)
    for k in (3, 7, 10):
        t.rect(x + k, top + 2, 1, bot - top - 2, mix(STONE[1], STONE[2], .5))
    for y in range(top + 13, bot - 4, 14):
        t.rect(x, y, w, 1, STONE[1])


def foot(t, x, y, w):
    t.rect(x, y, w, 5, STONE[2]); t.rect(x, y, w, 1, STONE[4]); t.rect(x + 1, y + 1, w - 2, 1, STONE[3]); t.rect(x, y + 4, w, 1, STONE[1]); t.rect(x + w - 2, y + 1, 2, 4, STONE[1])


@obj("cloister_pillar")
def whole_pillar(s, d):
    t = Cv(28, 64)
    pillar(t, 7, 10, 56); foot(t, 4, 55, 20); foot(t, 4, 5, 20); t.rect(6, 10, 16, 2, STONE[2])
    t.outline()
    q = Cv(28, 64); moss(q, 4, 5, 20, 2, 7); q.outline(); t.blit(q, 0, 0)
    for j in range(44):                                                                     # ivy going round it
        a = j * .2
        if math.cos(a) > -.25:
            x, y = 13.5 + math.sin(a) * 7, 54 - j
            t.px(x, y, MOSS[0])
            if j % 2:
                t.pts([(x - 1, y), (x, y - 1)], MOSS[2]); t.px(x - 1, y - 1, MOSS[3])
    fernlet(t, 23, 60, 6, 4); t.leaves(5, 58, 3.4, 2.6, HEDGE, "pf", 1.5, 2)
    return finish(t, (14, 60, 12, 2.4), outline=False)


@obj("cloister_pillar_broken")
def broken_pillar(s, d):
    t = Cv(36, 40)
    pillar(t, 7, 12, 32)
    t.a[t.m_poly([(6, 4), (22, 4), (22, 19), (18, 15), (14, 18), (11, 12), (6, 14)])] = 0
    t.pts([(7, 14), (8, 13), (9, 13), (10, 13), (11, 13), (15, 18), (16, 17), (17, 16), (18, 16)], STONE[4]); foot(t, 4, 31, 20); t.outline()
    q = Cv(36, 40); q.cyl(23, 27, 10, 8, [STONE[3], STONE[4], STONE[3], STONE[2], STONE[1]]); q.ell(23.6, 30.6, 2.4, 4, STONE[2]); q.outline(); t.blit(q, 0, 0)
    t.leaves(13, 12, 5, 3.6, HEDGE, "bp", 1.7, 2.2); t.pts([(11, 10), (13, 10), (12, 9), (12, 11)], "white3"); t.px(12, 10, "yellow2"); fernlet(t, 4, 36, 6, 1); moss(t, 24, 27, 7, 2, 3)
    return finish(t, (17, 36, 16, 2.4), outline=False)


@obj("cloister_arch")
def arch(s, d):
    """Walk through. Four tiles wide, for company."""
    t = Cv(80, 72)
    for x in (3, 64):
        courses(t, x, 30, 13, 36, seed=x, size=(8, 7)); t.rect(x, 30, 1, 36, STONE[4]); t.rect(x + 11, 30, 2, 36, STONE[1]); foot(t, x - 2, 63, 17)
    m = t.m_ell(39.5, 34, 37, 29) & ~t.m_ell(39.5, 35, 24, 18.5) & t.m_rect(0, 0, 80, 35)
    t.put(m, STONE[2]); t.put(m & ~t.m_ell(40.4, 35.4, 36.4, 29), STONE[4]); t.put(m & t.m_ell(39.5, 34.6, 26, 20), STONE[1])
    for i in range(1, 9):
        a = math.pi * i / 9
        t.line(39.5 - math.cos(a) * 25, 34 - math.sin(a) * 19.5, 39.5 - math.cos(a) * 36.4, 34 - math.sin(a) * 28.4, STONE[1])
    t.outline()
    q = Cv(80, 72); moss(q, 10, 17, 9, 1, 4); moss(q, 19, 10, 13, 2, 5); moss(q, 34, 5, 16, 5, 4); moss(q, 55, 11, 9, 4, 6); q.leaves(68, 22, 7, 5, HEDGE, "arch", 1.9, 2.4); q.outline(); t.blit(q, 0, 0)
    for x, y, n, f in ((12, 20, 15, None), (24, 16, 9, "white3"), (47, 14, 7, None), (57, 20, 14, "white3"), (70, 26, 18, None)):
        vine(t, x, y, n, x, f)
    fernlet(t, 4, 68, 7, 1); fernlet(t, 75, 68, 7, 5)
    return finish(t, outline=False)


D["cloister_fern"] = lambda s, d: NATURE["fern_tree"]("spring", False)


@obj("fern_urn")
def urn(s, d):
    t = Cv(32, 40)
    fernlet(t, 15, 20, 15, 3, 7); t.outline()
    q = Cv(32, 40)
    q.poly([(7, 20), (24, 20), (22, 30), (18, 33), (13, 33), (9, 30)], STONE[2]); q.rect(6, 18, 19, 3, STONE[3]); q.rect(6, 18, 19, 1, STONE[4]); q.rect(8, 21, 2, 8, STONE[3]); q.rect(21, 21, 2, 8, STONE[1]); foot(q, 9, 33, 13)
    q.rect(10, 25, 11, 1, STONE[1]); q.outline(); t.blit(q, 0, 0); moss(t, 7, 18, 8, 2, 5)
    return finish(t, (15.5, 37, 9, 2), outline=False)


@obj("light_shaft")
def shaft(s, d):
    """Falls in from somewhere up in the Vale."""
    fr = []
    for f in range(4):
        t = Cv(64, 96)
        for k, a in enumerate((22, 26, 30)):
            t.put(t.m_poly([(30 + k * 2, 0), (50 - k * 3, 0), (40 - k * 5, 88 - k * 2), (6 + k * 5, 88 - k * 2)]), c("yellow", 3, sum((22, 26, 30)[:k + 1])))
        t.put(t.m_ell(23, 88, 18, 6), c("yellow", 3, 80)); t.put(t.m_ell(23, 88, 12, 3.6), c("yellow", 3, 115))
        for i in range(7):
            y = (i * 29 + 12 - f * 4) % 84
            x = 40 - y * .2 + math.sin(i * 2.1 + f * .8) * 8
            t.px(x, y, c("white", 3, 200))
        fr.append(t)
    return fr


@obj("great_root")
def great_root(s, d):
    """Three tiles of somebody's root."""
    t = Cv(56, 32)
    for p, w in (([(2, 27), (14, 4), (34, 20)], 9), ([(26, 14), (44, 8), (53, 27)], 8), ([(16, 14), (24, 26), (38, 27)], 5)):
        q = Cv(56, 32); q.curve(p, ROOT[1], w); q.curve([(a - 1, b - 1) for a, b in p], ROOT[2], w - 3); q.curve([(a - 2, b - 3) for a, b in p], ROOT[3], 1); q.outline(); t.blit(q, 0, 0)
    moss(t, 12, 9, 12, 2, 5); moss(t, 37, 9, 9, 3, 4); fernlet(t, 30, 28, 7, 1); t.leaves(7, 27, 4, 2.6, HEDGE, "gr", 1.5, 2)
    t.pts([(18, 8), (20, 8), (19, 7), (19, 9)], "white3"); t.px(19, 8, "yellow2")
    return finish(t, (28, 29, 25, 2), outline=False)


def chest(open_):
    def f(s, d):
        """Left behind by the founders, and planted since."""
        t = Cv(32, 32)
        t.rect(4, 15, 24, 13, "wood2"); t.rect(4, 15, 24, 1, "wood3"); t.rect(4, 27, 24, 1, "wood1")
        for x in (10, 16, 22):
            t.rect(x, 16, 1, 11, "wood1")
        for x in (4, 25):
            t.rect(x, 15, 3, 13, "yellow1"); t.rect(x, 15, 1, 13, "yellow2"); t.rect(x + 2, 15, 1, 13, "yellow0")
        if open_:
            t.rect(4, 3, 24, 8, "wood1"); t.rect(5, 4, 22, 6, "brown1"); t.rect(4, 3, 24, 1, "wood3"); t.rect(4, 3, 3, 8, "yellow1"); t.rect(25, 3, 3, 8, "yellow1"); t.rect(4, 11, 24, 5, NIGHT[2]); t.rect(4, 15, 24, 1, "wood3")
        else:
            t.put(t.m_ell(15.5, 15, 12, 9) & t.m_rect(0, 0, 32, 15), "wood3"); t.put(t.m_ell(14.6, 14, 10.4, 7) & t.m_rect(0, 0, 32, 11), "wood4"); t.rect(4, 13, 24, 2, "wood2")
            for x in (5, 24):
                t.rect(x, 9, 3, 6, "yellow1"); t.rect(x, 9, 1, 6, "yellow2")
            t.rect(14, 12, 5, 6, "yellow2"); t.rect(14, 12, 5, 1, "yellow3"); t.rect(16, 14, 1, 2, "ink0")
        t.outline()
        if open_:
            t.pts([(12, 12), (19, 11)], "yellow3"); t.px(15, 13, "teal3")
        else:
            t.leaves(8, 8, 4.4, 2.8, MOSS, "ch", 1.5, 2); t.pts([(7, 5), (9, 5), (8, 4), (8, 6)], "white3"); t.px(8, 5, "yellow2")
        fernlet(t, 28, 29, 6, 2); moss(t, 5, 26, 6, 1, 1)
        return finish(t, (16, 29, 13, 2), outline=False)
    return f


D["cloister_chest"] = lambda s, d: chest(d)(s, d)


@obj("mossy_bench")
def bench(s, d):
    t = Cv(32, 24)
    for x in (4, 23):
        t.rect(x, 12, 5, 9, STONE[2]); t.rect(x, 12, 1, 9, STONE[3]); t.rect(x + 4, 12, 1, 9, STONE[1])
    t.rect(1, 8, 30, 5, STONE[3]); t.rect(1, 8, 30, 1, STONE[4]); t.rect(1, 12, 30, 1, STONE[1]); t.outline()
    moss(t, 3, 8, 12, 1, 3); moss(t, 21, 8, 7, 4, 4); t.pts([(6, 6), (8, 6), (7, 5), (7, 7)], "white3"); t.px(7, 6, "yellow2"); fernlet(t, 30, 21, 5, 1, 3)
    return finish(t, (16, 21, 14, 2), outline=False)


@obj("hedge_block")
def hedge_block(s, d):
    """A tile of hedge, as it was meant."""
    t = Cv(20, 30)
    t.rect(3, 8, 14, 18, HEDGE[1]); t.leaves(9.5, 11, 8, 7, HEDGE, "hb", 2, 2.4); t.leaves(9.5, 20, 8, 7, HEDGE[:4], "hc", 2, 2.4); t.outline()
    t.pts([(5, 9), (13, 16), (7, 21)], "white3")
    return finish(t, (10, 27, 9, 1.8), outline=False)


@obj("moss_patch")
def moss_patch(s, d):
    t = Cv(32, 20)
    for x, y, rx, ry in ((11, 11, 9, 6), (21, 9, 8, 5), (18, 14, 9, 4)):
        t.put(t.m_ell(x, y, rx, ry), MOSS[1])
    for x, y, rx, ry in ((10, 10, 7, 4.4), (21, 8, 6, 3.6), (17, 13, 7, 2.6)):
        t.put(t.m_ell(x, y, rx, ry), MOSS[2])
    for x, y in ((7, 8), (12, 7), (20, 6), (24, 8), (15, 12), (10, 12), (21, 13)):
        t.pts([(x, y), (x + 1, y)], MOSS[3]); t.px(x, y - 1, MOSS[4])
    for x, y in ((9, 9), (23, 10)):
        t.pts([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "white3"); t.px(x, y, "yellow2")
    return t


@obj("unmown_asleep")
def unmown_asleep(s, d):
    """The boss of the Cloister, afterwards: in the Hedge Hall, where one may sit on it."""
    import pathlib
    import sys
    sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "characters"))
    from foes_understory import Unmown
    from kit import Canvas
    fr = []
    for f in range(2):
        cv = Canvas(176, 136)
        Unmown(True).body_side(cv, 88, 116, head=(2, 9 - f), squash=11 - f, look="shut", mouth="smile", tail=60, n=3)
        im = cv.finish().image()
        x0, y0, x1, y1 = im.getbbox()
        t = Cv(72, 44)
        a = np.array(im.crop((88 - 38, 117 - 40, 88 + 34, 117 + 4)))
        assert x0 >= 50 and x1 <= 122 and y0 >= 77 and y1 <= 121, (x0, y0, x1, y1)
        t.a[:] = a
        fr.append(finish(t, (36, 39, 30, 3), outline=False))
    return fr
