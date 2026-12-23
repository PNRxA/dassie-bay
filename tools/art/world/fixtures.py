"""Outdoor fixtures, doors, boards, flags and landmarks."""
import math

import numpy as np

from lib import Cv, c, col, dark, mix, rng
from nature import FLOW, H, ROCK, boulder, bone, finish, fol
from buildings import ROOF, T, WALL, awning, bush_at, bunting, ivy, lantern, puff, shingles, snow_on

D = {}


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


def crate(t, x, y, w, h, ramp="wood"):
    t.rect(x, y, w, h, f"{ramp}2"); t.rect(x, y, w, 1, f"{ramp}3"); t.rect(x, y + h - 1, w, 1, f"{ramp}1"); t.rect(x + w - 1, y, 1, h, f"{ramp}1")
    for k in range(3, h - 1, 3):
        t.rect(x + 1, y + k, w - 2, 1, f"{ramp}1")


def rounded(t, x, y, w, h, tn):
    """Rounded slab: tn dark -> light (4)."""
    t.rect(x + 1, y, w - 2, h, tn[2]); t.rect(x, y + 1, w, h - 2, tn[2]); t.rect(x + 1, y, w - 2, 1, tn[3]); t.rect(x, y + 1, 1, h - 2, tn[3]); t.rect(x + 1, y + h - 1, w - 2, 1, tn[0]); t.rect(x + w - 1, y + 1, 1, h - 2, tn[1])


# ---------------------------------------------------------------- cave mouths and mats

def cave(rocks, inside, deco):
    def f(s, d):
        t = Cv(48, 48)
        boulder(t, [(1, 46), (1, 26), (6, 13), (15, 4), (28, 2), (39, 8), (46, 22), (47, 46)], rocks, [([(15, 4), (28, 2), (34, 10), (18, 12)], 4), ([(34, 10), (46, 22), (46, 34), (38, 28)], 2)])
        for x, y in ((5, 24), (10, 13), (38, 15), (42, 30), (6, 36)):
            t.pts([(x, y), (x + 1, y + 1), (x + 1, y + 2), (x + 2, y + 3)], rocks[1])
        for k, i in enumerate(inside):
            t.put(t.m_ell(23.5, 47, 14.5 - k * 2.6, 32 - k * 5) & t.m_rect(0, 0, 48, 47), i)
        t.outline()
        deco(t)
        return t
    return f


def tide_deco(t):
    for x, h in ((13, 5), (18, 8), (24, 6), (30, 8), (34, 4)):
        t.poly([(x - 2, 20 + abs(x - 24) * .5), (x + 2, 20 + abs(x - 24) * .5), (x, 21 + h + abs(x - 24) * .5)], "#" and H("#5f7485"))
    for y, w in ((43, 17), (45, 23)):
        t.rect(24 - w // 2, y, w, 1, "water3"); t.rect(24 - w // 2 + 3, y - 1, 5, 1, "water4")
    t.art(4, 40, ["..o..", "ooooo", ".ooo.", ".o.o."], dict(o="orange2")); t.art(39, 41, [".pp.", "pppp", "PpPp"], dict(p="pink3", P="pink2"))
    for x in (8, 41):
        for i in range(9):
            t.px(x + round(math.sin(i * .9)), 14 + i + (6 if x > 9 else 0), "teal1"); t.px(x + 1 + round(math.sin(i * .9)), 14 + i + (6 if x > 9 else 0), "teal2")


def ember_deco(t):
    for pts in ([(6, 30), (8, 32), (7, 35), (10, 37), (9, 41)], [(40, 18), (42, 21), (41, 25), (44, 28)], [(20, 7), (22, 9), (26, 8), (28, 11)]):
        for (a, b), (e, f) in zip(pts, pts[1:]):
            t.line(a, b, e, f, "orange2")
        t.px(pts[1][0], pts[1][1], "yellow3")
    for x, y in ((20, 38), (28, 33), (25, 42), (22, 30)):
        t.px(x, y, "yellow2")


def grotto_deco(t):
    for x, y, h, r in ((5, 45, 14, "purple"), (10, 46, 9, "teal"), (42, 45, 16, "teal"), (37, 46, 8, "purple"), (14, 12, 7, "purple"), (33, 11, 8, "teal")):
        b = Cv(48, 48)
        b.poly([(x - 2, y), (x - 2, y - h * .6), (x, y - h), (x + 3, y - h * .6), (x + 3, y)], f"{r}2"); b.poly([(x - 2, y), (x - 2, y - h * .6), (x, y - h), (x, y)], f"{r}3")
        b.outline(); t.blit(b, 0, 0)
    for x, y in ((20, 36), (27, 30), (24, 40), (30, 38), (18, 28)):
        t.px(x, y, "purple3")


D["door_tide_caves"] = cave(T("#4d5a6e", "#6e7f8f", "#90a1a8", "#b5c1bf", "#dbe0d4"), T("#33465e", "#263550", "#1f2a44"), tide_deco)
D["door_ember_caves"] = cave(T("#2e2b3d", "#454257", "#5c5970", "#77748a", "#97949f"), T("#6e2f38", "#a34a35", "#d6733c", "#f0a354"), ember_deco)
D["door_crystal_grotto"] = cave(T("#4a4058", "#665c77", "#837a93", "#a49bb0", "#c6bfce"), T("#3a2f5c", "#4b3f7a", "#6a5a9e", "#8f7fc2"), grotto_deco)

MATS = dict(general_store=("teal", "white3"), bakery=("orange", "yellow3"), tailor=("purple", "pink3"), workshop=("brown", "sand2"), museum=("blue", "sand3"), post_office=("red", "white3"),
            town_hall=("red", "yellow2"), lighthouse=("blue", "white3"), choir_hall=("orange", "white3"), spa=("teal", "ice3"), home=("green", "yellow3"))


def mat(ramp, accent):
    r = {"blue": "water", "green": "grass"}.get(ramp, ramp)

    def f(s, d):
        t = Cv(32, 16)
        t.rect(2, 3, 28, 11, f"{r}1"); t.rect(3, 4, 26, 9, f"{r}2"); t.rect(3, 4, 26, 1, f"{r}3")
        t.rect(5, 6, 22, 1, accent); t.rect(5, 11, 22, 1, accent)
        for x in range(8, 26, 5):  # little arrows pointing out
            t.pts([(x - 1, 8), (x, 9), (x + 1, 8)], accent)
        for y in range(4, 14, 2):
            t.px(1, y, "sand2"); t.px(30, y, "sand2")
        return t.outline()
    return f


for k, v in MATS.items():
    D[f"exit_{k}"] = mat(*v)


def daylight(tint):
    def f(s, d):
        t = Cv(32, 32)
        for k, a in enumerate((60, 95, 135)):
            t.put(t.m_poly([(10 + k * 2, 0), (22 - k * 2, 0), (30 - k * 3, 28 - k * 2), (2 + k * 3, 28 - k * 2)]) | t.m_ell(15.5, 26 - k, 14 - k * 3, 5 - k), c(*tint, a))
        for x, y in ((9, 26), (16, 24), (22, 27), (13, 29)):
            t.rect(x, y, 3, 2, ROCK[3]); t.rect(x, y, 2, 1, ROCK[4]); t.rect(x + 1, y + 2, 2, 1, ROCK[1])
        for x, y in ((12, 9), (18, 14), (15, 19)):
            t.px(x, y, "white3")
        return t
    return f


D["exit_tide_caves"] = daylight(("water", 4))
D["exit_ember_caves"] = daylight(("yellow", 3))
D["exit_crystal_grotto"] = daylight(("purple", 3))


# ---------------------------------------------------------------- street furniture

@obj("travel_post")
def travel_post(s, d):
    t = Cv(24, 48)
    t.rect(10, 12, 4, 33, "wood2"); t.rect(10, 12, 1, 33, "wood3"); t.rect(13, 12, 1, 33, "wood1")
    for y, x0, x1, r, q in ((16, 5, 22, "teal", 1), (24, 2, 19, "orange", -1)):
        t.rect(x0, y, x1 - x0, 6, f"{r}2"); t.rect(x0, y, x1 - x0, 1, f"{r}3"); t.rect(x0, y + 5, x1 - x0, 1, f"{r}1")
        tip = x1 if q > 0 else x0 - 1
        t.pts([(tip, y + 1), (tip, y + 2), (tip, y + 3), (tip, y + 4), (tip + q, y + 2), (tip + q, y + 3)], f"{r}2")
        t.rect(x0 + 5, y + 2, 7, 1, "white3"); t.rect(x0 + 5, y + 4, 5, 1, "white3") if 0 else None
    t.ball(11.5, 7, 6, 6, "water", T("water1", "water2", "water3", "water4")); t.pts([(11, 4), (12, 5), (12, 6), (13, 7), (10, 8), (9, 9), (10, 9), (14, 9)], "grass3"); t.pts([(9, 4), (10, 4), (9, 5)], "white3")
    t.rect(8, 12, 8, 2, "yellow1"); t.rect(8, 12, 8, 1, "yellow3")
    for x in (7, 14):
        t.ell(x, 44, 3.4, 2.4, ROCK[2]); t.px(x - 1, 43, ROCK[4]); t.px(x, 42, ROCK[3])
    return finish(t, (12, 45, 9, 2.4))


@obj("notice_board")
def notice(s, d):
    t = Cv(32, 36)
    for x in (4, 25):
        t.rect(x, 10, 3, 23, "wood2"); t.rect(x, 10, 1, 23, "wood3"); t.rect(x + 2, 10, 1, 23, "wood1")
    t.rect(3, 9, 26, 17, "wood1"); t.rect(4, 10, 24, 15, "wood3"); t.rect(5, 11, 22, 13, H("#d6a878"))
    for x, y, w, h, a in ((6, 12, 6, 7, "white3"), (13, 12, 7, 5, "yellow3"), (21, 13, 5, 6, "pink3"), (8, 20, 5, 3, "water4"), (14, 18, 6, 5, "white3"), (21, 20, 5, 3, "grass4")):
        t.rect(x, y, w, h, a); t.rect(x, y + h - 1, w, 1, dark(col(a))); t.px(x + w // 2, y, "red2")
        if h > 4:
            t.rect(x + 1, y + 2, w - 2, 1, "ink3"); t.rect(x + 1, y + 4, w - 3, 1, "ink3") if h > 5 else None
    m = t.m_poly([(16, 0), (31, 8), (31, 11), (1, 11), (1, 8)])
    shingles(t, m, ROOF["red"], 4, 5); t.put(m & ~np.roll(m, 1, 0), ROOF["red"][4])
    return finish(t, (16, 33, 14, 2.2))


@obj("signpost")
def signpost(s, d):
    t = Cv(16, 26)
    t.rect(7, 8, 3, 16, "wood2"); t.rect(7, 8, 1, 16, "wood3"); t.rect(9, 8, 1, 16, "wood1")
    rounded(t, 1, 3, 14, 10, T("wood1", "wood2", "wood3", "wood4"))
    t.rect(3, 6, 9, 1, "wood1"); t.rect(3, 8, 7, 1, "wood1"); t.rect(3, 10, 8, 1, "wood1")
    t.pts([(4, 23), (5, 22), (11, 23), (12, 22), (12, 24), (4, 24)], "grass2")
    return finish(t, (8, 24, 7, 2))


@obj("mailbox")
def mailbox(s, d):
    t = Cv(16, 26)
    t.rect(7, 12, 3, 12, "wood2"); t.rect(7, 12, 1, 12, "wood3")
    t.rect(2, 6, 12, 8, "red2"); t.put(t.m_ell(7.5, 6, 6, 4) & t.m_rect(0, 0, 16, 7), "red2"); t.rect(3, 4, 8, 1, "red3"); t.rect(2, 6, 1, 7, "red3"); t.rect(13, 6, 1, 8, "red1"); t.rect(2, 13, 12, 1, "red1")
    t.rect(4, 7, 7, 5, "white3"); t.line(4, 7, 7, 10, "white0"); t.line(10, 7, 7, 10, "white0")
    t.rect(14, 3, 1, 6, "yellow2"); t.rect(12, 2, 3, 3, "yellow2"); t.rect(12, 2, 3, 1, "yellow3")
    return finish(t, (8, 24, 6, 2))


def fountain(broken):
    def one(f):
        t = Cv(56, 60)
        st = T("#97909c", "#beb5b6", "#ddd6d2", "#fffdf5") if not broken else T("#5d5868", "#7d7580", "#9d9599", "#b9b1ae")
        # basin
        t.put(t.m_ell(27.5, 46, 26, 11.6), st[1]); t.put(t.m_ell(27.5, 43, 26, 11), st[2]); t.put(t.m_ell(27.5, 43, 26, 11) & ~t.m_ell(28, 43.8, 25.5, 10.6), st[3])
        for x in range(4, 54, 7):
            t.rect(x, 48 + round(6 * math.sqrt(max(0, 1 - ((x - 27.5) / 26) ** 2))), 1, 4, st[0])
        if broken:
            t.put(t.m_ell(27.5, 42.5, 21.5, 8), H("#6b5f63")); t.put(t.m_ell(27.5, 44, 19, 6), H("#7d8a63"))
            t.ell(18, 45, 5, 2, "water2"); t.ell(36, 42, 4, 1.6, "water2")
        else:
            t.put(t.m_ell(27.5, 42.5, 21.5, 8), "water1"); t.put(t.m_ell(27.5, 43.6, 20.6, 7), "water2")
            for i in range(3):
                r = (f + i * 1.34) % 4
                e = t.m_ell(27.5, 43, 7 + r * 4, 2.6 + r * 1.4) & ~t.m_ell(27.5, 43, 6 + r * 4, 1.9 + r * 1.4) & t.m_ell(27.5, 43.6, 20.6, 7)
                t.put(e, "water3")
        # column and bowl
        top = 14 if not broken else 24
        for y in range(top + 6, 44):
            w = 6 + (3 if y > 40 else 0)
            t.rect(28 - w // 2, y, w, 1, st[2]); t.rect(28 - w // 2, y, 2, 1, st[3]); t.rect(28 + w // 2 - 2, y, 2, 1, st[0])
        if not broken:
            t.put(t.m_ell(27.5, 24, 12, 5) & t.m_rect(0, 24, 56, 8), st[1]); t.rect(16, 22, 24, 3, st[2]); t.rect(16, 22, 24, 1, st[3]); t.rect(18, 22, 20, 1, "water3")
            # three friends on top: a hyrax sits on a seal's nose
            t.ball(27, 15, 5, 5, "stone", st[0:4]); t.ball(29, 9, 4, 3.6, "stone", st[0:4]); t.px(31, 8, "ink0"); t.rect(26, 5, 2, 2, st[2]); t.rect(30, 5, 2, 2, st[2]); t.rect(33, 9, 1, 1, "ink1")
            t.poly([(22, 17), (17, 12), (20, 19)], st[2])
        else:
            t.rect(24, top + 4, 4, 3, st[2]); t.rect(27, top + 5, 3, 2, st[1]); t.px(25, top + 3, st[3])
        t.outline()
        if not broken:  # falling water, animated
            for q in (-1, 1):
                for i in range(16):
                    x = 27.5 + q * (12 + (i / 16) ** .5 * 3)
                    on = (i + f * 2) % 5
                    t.px(round(x), 24 + i, "white3" if on == 0 else "water4"); t.px(round(x) + 1, 24 + i, "water3")
                t.rect(round(27.5 + q * 15) - 2, 40 + (f % 2), 5, 1, "white3")
            for q in (-1, 1):
                for i in range(9):
                    x, y = 31 + q * i * .9 + 2, 5 + (i - 3) ** 2 * .35 - 3
                    if (i + f) % 3:
                        t.px(round(x), round(y) + 2, "water4")
        else:
            for x, y, w, h in ((40, 50, 9, 6), (6, 50, 8, 5), (33, 53, 5, 4)):
                boulder(t, [(x, y + h), (x, y + 2), (x + 3, y), (x + w - 2, y + 1), (x + w, y + h)], T("#5d5868", "#7d7580", "#9d9599", "#b9b1ae", "#d2cac6"))
            t.pts([(13, 36), (14, 37), (14, 38), (15, 39), (16, 40), (43, 38), (42, 39), (42, 40), (41, 41)], "ink1")
            ivy(t, [(10, 46, 4), (46, 44, 4), (28, 32, 3)], "summer")
            t.pts([(20, 40), (21, 39), (34, 45), (35, 44)], "grass2"); t.px(21, 38, "yellow2"); t.px(35, 43, "yellow2")
        return finish(t, (28, 55, 27, 3.6), outline=False)
    return lambda s, d: one(0) if broken else [one(i) for i in range(4)]


D["plaza_fountain"] = fountain(False)
D["fountain_broken"] = fountain(True)


@obj("bench")
def bench(s, d):
    t = Cv(32, 24)
    for x in (3, 26):
        t.rect(x, 9, 3, 13, "ink1"); t.rect(x, 9, 1, 13, "ink2")
    for y, a in ((5, 3), (9, 3), (14, 3), (17, 3)):
        t.rect(1, y, 30, a, "wood3"); t.rect(1, y, 30, 1, "wood4"); t.rect(1, y + a - 1, 30, 1, "wood1" if y != 14 else "wood2")
    return finish(t, (16, 21.4, 15, 2.2))


@obj("lamp_post")
def lamp(s, d):
    t = Cv(20, 48)
    t.rect(8, 15, 3, 29, "ink1"); t.rect(8, 15, 1, 29, "ink2"); t.rect(6, 42, 7, 3, "ink1"); t.rect(6, 42, 7, 1, "ink2"); t.rect(7, 34, 5, 2, "ink1")
    t.poly([(4, 5), (15, 5), (13, 15), (6, 15)], "yellow2"); t.poly([(4, 5), (9, 5), (9, 15), (6, 15)], "yellow3"); t.rect(9, 5, 1, 10, "ink1"); t.ell(9, 10, 1.6, 2.4, "white3")
    t.poly([(9, 0), (10, 0), (17, 6), (2, 6)], "ink1"); t.line(9, 1, 4, 5, "ink2"); t.rect(5, 15, 9, 2, "ink1"); t.rect(5, 15, 9, 1, "ink2")
    # flower basket
    t.rect(11, 22, 4, 1, "ink1"); t.leaves(14.5, 26, 3.4, 2.6, fol("oak", "summer"), "lamp", 1.4, 2); t.pts([(13, 25), (16, 26), (14, 27)], "pink2"); t.pts([(15, 24)], "yellow2")
    return finish(t, (9.5, 45, 7, 2.2))


@obj("crystal_lamp")
def crystal_lamp(s, d):
    """A lagoon crystal held in three curved prongs, for the stage by the water."""
    t = Cv(20, 48)
    t.rect(8, 21, 3, 23, "purple0"); t.rect(8, 21, 1, 23, "purple2"); t.rect(6, 42, 7, 3, "purple0"); t.rect(6, 42, 7, 1, "purple2"); t.rect(7, 32, 5, 2, "purple1"); t.rect(7, 32, 5, 1, "purple3")
    t.poly([(9, 1), (10, 1), (14, 7), (14, 13), (10, 19), (9, 19), (5, 13), (5, 7)], "teal2")
    t.poly([(9, 1), (9, 19), (5, 13), (5, 7)], "teal3"); t.poly([(10, 19), (14, 13), (14, 8), (11, 11)], "teal1")
    t.line(8, 5, 7, 8, "white3"); t.line(7, 8, 7, 11, "white3"); t.line(11, 5, 12, 8, "teal3")
    # prongs
    t.line(8, 21, 4, 18, "purple1"); t.line(4, 18, 3, 13, "purple2"); t.line(11, 21, 15, 18, "purple0"); t.line(15, 18, 16, 13, "purple1"); t.rect(7, 20, 5, 2, "purple1"); t.rect(7, 20, 5, 1, "purple3")
    return finish(t, (9.5, 45, 7, 2.2))


def stall(a, b, goods, posts="wood", board=None, night=False):
    def f(s, d):
        t = Cv(56, 52)
        r = {"wood": T("wood1", "wood2", "wood3", "wood4"), "drift": T("#75665f", "#9a8a7e", "#bfae9c", "#ddd0bb"), "night": T("purple0", "purple1", "purple2", "purple3")}[posts]
        for x in (6, 46):
            t.rect(x, 12, 4, 37, r[1]); t.rect(x, 12, 1, 37, r[2]); t.rect(x + 3, 12, 1, 37, r[0])
        t.rect(10, 16, 36, 18, H("#4c3a4c") if not night else H("#2d2549")); 
        # counter
        t.rect(4, 32, 48, 4, r[3]); t.rect(4, 35, 48, 1, r[0]); t.rect(5, 36, 46, 13, r[1])
        for x in range(5, 51, 6):
            t.rect(x, 36, 1, 13, r[0]); t.rect(x + 1, 36, 1, 13, r[2])
        goods(t)
        awning(t, 1, 6, 54, 12, a, b, s)
        t.rect(0, 5, 56, 2, r[2]); t.rect(0, 6, 56, 1, r[0])
        if board:
            q = Cv(56, 52); rounded(q, 19, 38, 18, 9, T("wood0", "wood2", "wood4", "sand3") if not night else T("purple0", "purple1", "ink3", "white1")); board(q); q.outline(); t.blit(q, 0, 0)
        return finish(t, (28, 48.6, 26, 2.6))
    return f


def g_market(t):
    for x, a, b in ((11, "orange2", "orange3"), (21, "red2", "red3"), (31, "grass3", "grass4"), (41, "yellow2", "yellow3")):
        t.rect(x - 1, 29, 9, 4, "wood1"); t.rect(x - 1, 29, 9, 1, "wood3")
        for k in range(3):
            t.ell(x + 1 + k * 2.6, 27, 1.7, 1.7, a); t.px(x + 1 + round(k * 2.6), 26, b)
        t.ell(x + 3, 25, 1.7, 1.7, a); t.px(x + 3, 24, b)


def g_seed(t):
    for i, (a, b) in enumerate((("orange2", "grass2"), ("red2", "grass2"), ("yellow2", "grass1"), ("purple2", "grass2"), ("pink2", "grass2"))):
        x = 11 + i * 7
        t.rect(x, 23, 6, 9, "sand3"); t.rect(x, 23, 6, 2, "sand1"); t.rect(x + 5, 24, 1, 8, "sand1"); t.rect(x + 2, 27, 2, 3, a); t.px(x + 2, 26, b); t.px(x + 3, 26, b)
    for x in (9, 40):
        t.rect(x - 3, 42, 8, 6, "red1" if x < 20 else "orange1"); t.rect(x - 3, 42, 8, 1, "red2" if x < 20 else "orange2"); t.leaves(x + 1, 40, 4, 2.6, fol("oak", "summer"), f"sd{x}", 1.4, 2)


def g_bait(t):
    t.line(13, 31, 20, 12, "wood3"); t.line(18, 31, 25, 12, "wood4"); t.line(23, 31, 30, 12, "wood3")
    t.rect(33, 25, 9, 7, "teal1"); t.rect(33, 25, 9, 1, "teal3"); t.rect(35, 23, 5, 2, "ink1"); t.art(26, 28, [".oo.o", "ooooo", ".oo.o"], dict(o="water3"))
    for x, r in ((11, "red2"), (16, "white3"), (21, "orange2")):
        t.ell(x + 1, 30, 1.6, 1.6, r)
    t.rect(8, 39, 9, 9, "stone2"); t.rect(8, 39, 9, 1, "stone4"); t.rect(16, 39, 1, 9, "stone1"); t.pts([(10, 38), (11, 37), (13, 38), (14, 37)], "pink2")


def g_ferry(t):
    t.ball(15, 27, 4, 5, "purple", T("purple1", "purple2", "purple3")); t.rect(13, 21, 4, 2, "yellow2")
    t.rect(22, 24, 5, 8, "teal2"); t.rect(22, 24, 1, 8, "teal3"); t.rect(23, 21, 3, 3, "teal1"); t.rect(30, 26, 8, 6, "brown2"); t.rect(30, 26, 8, 1, "brown4"); t.rect(33, 28, 2, 2, "yellow2")
    t.ell(43, 28, 2.6, 4, "orange2"); t.px(42, 26, "orange3"); t.rect(42, 23, 2, 2, "sand2")


def g_star(t):
    for x, y, r in ((14, 26, "yellow"), (23, 27, "orange"), (32, 26, "yellow"), (41, 27, "pink")):
        t.art(x - 3, y - 3, ["...l...", "..lml..", ".lmmmd.", "lmmmmmd", ".mmmmd.", "..mmd..", "...d..."], dict(l=f"{r}3", m=f"{r}2", d=f"{r}1"))
    for x, y in ((18, 20), (28, 19), (37, 21)):
        t.px(x, y, "white3")


def g_bell(t):
    """Dulse's locker, down on the seabed: helmets, a coil of rope, a lamp and bells."""
    for x in (14, 25):
        t.ell(x, 26.5, 4.4, 4.4, "water3"); t.ell(x + .6, 27, 3.4, 3.4, "water2"); t.px(x - 2, 24, "white3"); t.px(x - 1, 23, "white3"); t.rect(x - 4, 30, 9, 2, "yellow2"); t.rect(x - 4, 30, 9, 1, "yellow3")
    for y in (30, 28, 26):
        t.rect(32, y, 7, 2, "sand1"); t.rect(32, y, 7, 1, "sand3")
    t.poly([(41, 31), (47, 31), (46, 25), (42, 25)], "yellow1"); t.poly([(42, 30), (45, 30), (44, 24), (43, 24)], "yellow2"); t.px(43, 26, "yellow3"); t.px(44, 32, "ink1")
    for x, c in ((8, "pink"), (47, "purple")):
        t.ell(x, 45, 4.4, 3.6, f"{c}1"); t.ell(x - .4, 44.4, 3.4, 2.6, f"{c}2"); t.pts([(x - 2, 43), (x, 42)], f"{c}3")


D["market_stall"] = stall("red2", "white3", g_market)
D["seed_stall_obj"] = stall("grass3", "white3", g_seed, board=lambda q: (q.rect(27, 41, 2, 4, "grass1"), q.pts([(25, 40), (26, 41), (30, 40), (29, 41), (24, 40), (31, 40)], "grass2")))
D["bait_stall_obj"] = stall("water2", "white3", g_bait, "drift", lambda q: q.art(23, 40, ["...oo...o", ".oooooo.o", "oeooooooo", ".oooooo.o", "...oo...o"], dict(o="water1", e="white3")))
D["bell_stall_obj"] = stall("teal2", "sand3", g_bell, "drift", lambda q: q.art(24, 39, ["...yy...", "..yyyy..", "..ywyy..", ".yyyyyy.", ".yyyyyy.", "...oo..."], dict(y="yellow2", w="yellow3", o="ink1")))
D["ferry_stall_obj"] = stall("orange2", "sand3", g_ferry, "wood", lambda q: q.art(24, 39, ["....w...", "...ww.r.", "..www.r.", ".wwww.r.", "bbbbbbbb", ".bbbbbb."], dict(w="water2", r="red2", b="wood1")))
D["sunstone_stall_obj"] = stall("purple1", "purple3", g_star, "night", lambda q: q.art(25, 39, ["..yy..", ".yyyy.", "yywwyy", "yywwyy", ".yyyy.", "..yy.."], dict(y="yellow2", w="yellow3")), True)


@obj("sun_rock")
def sun_rock(s, d):
    t = Cv(48, 32)
    tn = T("#9a6a55", "#c58f6c", "#e2b88a", "#f3d6a6", "#fdecc6")
    t.put(t.m_ell(23.5, 18, 23, 12.6), tn[0]); t.put(t.m_ell(23.5, 15, 23, 12.4), tn[1]); t.put(t.m_ell(23, 14, 21.6, 11), tn[2]); t.put(t.m_ell(20, 12, 16, 7.6), tn[3]); t.put(t.m_ell(16, 10, 9, 3.8), tn[4])
    t.pts([(33, 16), (34, 17), (35, 17), (36, 18), (12, 20), (13, 21), (14, 21), (30, 22), (31, 22), (38, 11), (39, 12)], tn[1])
    # a sun carved by many naps
    q = t.m_ell(25, 14.6, 4, 2.8) & ~t.m_ell(25, 14.6, 2.8, 1.8); t.put(q, "orange2")
    for a in range(8):
        x, y = 25 + math.cos(a * math.tau / 8) * 6.4, 14.6 + math.sin(a * math.tau / 8) * 4.6
        t.px(round(x), round(y), "orange2")
    for x, y in ((4, 26), (7, 28), (40, 27), (43, 25)):
        t.pts([(x, y), (x + 1, y - 1), (x + 2, y)], "grass2")
    return finish(t)


@obj("choir_stage")
def stage(s, d):
    t = Cv(80, 48)
    t.rect(2, 34, 76, 11, "wood1"); t.rect(2, 43, 76, 2, "wood0")
    for x in range(2, 78, 8):
        t.rect(x, 34, 1, 10, "wood0"); t.rect(x + 1, 35, 1, 8, "wood2")
    t.rect(1, 3, 78, 31, "wood3")
    for y in range(3, 34, 5):
        t.rect(1, y, 78, 1, "wood4"); t.rect(1, y + 4, 78, 1, "wood2")
        for x in ((y * 7) % 23, (y * 7) % 23 + 27, (y * 7) % 23 + 53):
            t.rect(1 + x, y, 1, 4, "wood2")
    # red carpet and four singing spots
    t.rect(4, 13, 72, 13, "red1"); t.rect(5, 14, 70, 11, "red2"); t.rect(5, 14, 70, 1, "red3"); t.rect(6, 23, 68, 1, "yellow2")
    for x, r in ((14, "teal"), (31, "pink"), (48, "yellow"), (65, "purple")):
        t.ell(x, 19, 5, 3.4, f"{r}1"); t.ell(x, 18.6, 4.4, 2.8, f"{r}3"); t.rect(x - 1, 16, 1, 4, f"{r}0"); t.rect(x - 2, 19, 2, 2, f"{r}0"); t.px(x, 16, f"{r}0")
    t.rect(1, 33, 78, 2, "wood4"); t.rect(1, 35, 78, 1, "wood1")
    for i, x in enumerate(range(6, 78, 11)):  # footlights
        t.rect(x, 31, 4, 3, "ink1"); t.rect(x, 31, 4, 1, "yellow3")
    for x in range(3, 77, 10):  # swagged garland
        t.curve([(x, 37), (x + 5, 43), (x + 10, 37)], "grass2", 2); t.px(x, 37, "yellow2"); t.px(x + 5, 40, "pink2")
    return finish(t, (40, 45, 39, 2))


# ---------------------------------------------------------------- project boards and flags

EMB = {
    "fix_fountain": (["...w...", "..www..", ".w.w.w.", "w..w..w", "sssssss", ".sssss.", "..sss.."], dict(w="water3", s="ink3")),
    "repair_bridge": (["b.....b", "bb...bb", ".bbbbb.", ".b.b.b.", "wwwwwww", "w.www.w"], dict(b="wood2", w="water3")),
    "relight_lighthouse": (["y..r..y", ".yyyyy.", "y.yyy.y", "..www..", "..rrr..", "..www..", ".rrrrr."], dict(y="yellow2", r="red2", w="white1")),
    "rebuild_choir_hall": (["...pppp", "...p..p", "...p..p", "...p..p", ".ppp.pp", "pppp.pp", ".pp...."], dict(p="purple1")),
    "clear_mine": ([".kkkkk.", "k..w..k", "...w...", "...ww..", "....w..", "....ww.", ".....w."], dict(k="ink2", w="wood2")),
    "restore_springs": ([".t..t..", "..t..t.", ".t..t..", "..t..t.", "bbbbbbb", ".bbbbb.", "..bbb.."], dict(t="teal2", b="brown2")),
    "mend_ferry": (["...w...", "...ww..", "...www.", "...b...", "rrrrrrr", ".rrrrr.", "w.w.w.w"], dict(w="water2", b="wood1", r="red2")),
    "moon_gate": (["..yyy..", ".yyy...", "yyy....", "yyy...p", "yyy....", ".yyyp..", "..yyy.."], dict(y="yellow1", p="purple2")),
    "grand_baobab": (["..ggg..", ".ggggg.", "ggggggg", ".gbbbg.", "..bbb..", "..bbb..", ".bbbbb."], dict(g="grass2", b="brown2")),
    "diving_bell": (["...r...", "...r...", "..yyy..", ".yyyyy.", ".ybbby.", ".yyyyy.", "w.w.w.w"], dict(r="wood2", y="yellow1", b="water3", w="water2")),
    "kopje_terrace": (["....yy.", "....yy.", ".......", "..ooo..", ".ooooo.", "ooooooo", "bbbbbbb"], dict(y="yellow1", o="orange1", b="wood1")),
    "lantern_walk": ([".ii....", "i..i...", "yy.iyy.", "yy.iyy.", "...i...", "...i...", "w.www.w"], dict(i="ink2", y="yellow1", w="water2")),
    "lagoon_stage": (["..ppppp", "..p...p", "..p...p", ".pp..pp", ".pp..pp", ".......", "rrrrrrr", ".b...b."], dict(p="purple1", r="red2", b="wood2")),
}


def project(k):
    def f(s, d):
        t = Cv(32, 40)
        for x in (4, 25):
            t.rect(x, 9, 3, 28, "wood2"); t.rect(x, 9, 1, 28, "wood3"); t.rect(x + 2, 9, 1, 28, "wood1")
        t.rect(1, 6, 30, 22, "wood1"); t.rect(2, 7, 28, 20, "wood3"); t.rect(2, 7, 28, 1, "wood4")
        t.rect(4, 9, 24, 16, H("#e9dcc0")); t.rect(4, 9, 24, 1, "sand3"); t.rect(4, 24, 24, 1, "sand1")
        t.rect(5, 10, 13, 13, H("#f8f0dc"))
        rows, key = EMB[k]
        t.art(8, 13, rows, key)
        for y, w in ((11, 7), (14, 5), (17, 7)):  # checklist
            t.rect(20, y, 2, 2, "grass2" if y < 17 else "sand1"); t.rect(23, y, w - 3, 1, "ink3")
        t.rect(20, 21, 7, 2, "sand1"); t.rect(20, 21, 4, 2, "orange2")
        # hammer nailed on top with a ribbon
        t.rect(10, 2, 12, 5, "yellow2"); t.rect(10, 2, 12, 1, "yellow3"); t.rect(10, 6, 12, 1, "yellow1"); t.rect(13, 4, 5, 1, "wood1"); t.rect(17, 3, 2, 3, "ink2")
        t.rect(6, 28, 20, 3, "wood2"); t.rect(6, 28, 20, 1, "wood3"); t.rect(6, 30, 20, 1, "wood1")
        for x, w in ((8, 6), (15, 5)):
            t.rect(x, 33, w, 4, "wood3"); t.rect(x, 33, w, 1, "wood4"); t.rect(x, 36, w, 1, "wood1")
        return finish(t, (16, 37, 14, 2.2))
    return f


for k in EMB:
    D[f"project_{k}"] = project(k)

FLAG = {
    "belly_slide": ("water", ["......", ".kkkk.", "kkkkkk", "ww.www"], dict(k="ink1", w="white3")),
    "village_dash": ("red", ["w.w...", "www.w.", ".wwwww", "w...ww"], dict(w="white3")),
    "bay_swim": ("teal", ["......", "w..w..", ".ww.ww", "w..w.."], dict(w="white3")),
    "kopje_scramble": ("orange", ["...w..", "..www.", "w.www.", "wwwwww"], dict(w="white3")),
    "vale_run": ("grass", ["w..w..", ".w.w.w", "..www.", "...w.."], dict(w="white3")),
}


def race_flag(k):
    ramp, rows, key = FLAG[k]

    def f(s, d):
        fr = []
        for q in range(4):
            t = Cv(24, 40)
            t.rect(5, 4, 3, 33, "wood3"); t.rect(5, 4, 1, 33, "wood4"); t.rect(7, 4, 1, 33, "wood1"); t.ell(6, 3, 2, 2, "yellow2"); t.px(5, 2, "yellow3")
            for x in range(8, 22):
                dy = round(math.sin((x - 8) * .55 - q * math.tau / 4) * 1.5 * (x - 8) / 13)
                for y in range(13):
                    base = f"{ramp}2"
                    if x >= 18 and (x // 2 + y // 2) % 2:
                        base = "white3"
                    light = math.cos((x - 8) * .55 - q * math.tau / 4)
                    cc = col(base)
                    if light < -.5:
                        cc = dark(cc)
                    t.px(x, 6 + y + dy, cc)
            for j, r in enumerate(rows):
                for i, ch in enumerate(r):
                    if ch in key:
                        x = 11 + i
                        dy = round(math.sin((x - 8) * .55 - q * math.tau / 4) * 1.5 * (x - 8) / 13)
                        t.px(x, 10 + j + dy, key[ch])
            t.ell(6, 36, 4, 2.4, ROCK[2]); t.rect(4, 34, 4, 1, ROCK[4]); t.rect(3, 37, 7, 1, ROCK[1])
            fr.append(finish(t, (7, 37.4, 7, 2)))
        return fr
    return f


for k in FLAG:
    D[f"flag_{k}"] = race_flag(k)


@obj("campfire")
def campfire(s, d):
    fr = []
    for q in range(4):
        t = Cv(24, 30)
        for i in range(9):
            a = i / 9 * math.tau
            t.ell(11.5 + math.cos(a) * 9, 23 + math.sin(a) * 3.6, 2.4, 2, ROCK[1 + (i % 3)]); t.px(round(11 + math.cos(a) * 9), round(22 + math.sin(a) * 3.6), ROCK[4])
        t.line(6, 24, 17, 20, "wood1", 3); t.line(17, 24, 6, 20, "wood2", 3); t.rect(5, 23, 2, 2, "wood4"); t.rect(16, 23, 2, 2, "wood3")
        t.outline()
        sw = [0, 1, 0, -1][q]
        h = [17, 19, 18, 16][q]
        for cc, w, k in (("red2", 6.4, 1), ("orange2", 5, .82), ("yellow2", 3.4, .6), ("yellow3", 1.9, .36)):
            t.poly([(11.5 - w, 20), (11.5 - w * .8, 20 - h * k * .45), (11.5 - w * .2 - sw, 20 - h * k * .6), (11.5 + sw * 1.5, 20 - h * k), (11.5 + w * .45, 20 - h * k * .55), (11.5 + w * .8 + sw * .5, 20 - h * k * .66), (11.5 + w, 20)], cc)
            t.ell(11.5, 20, w, 2.4, cc)
        for i in range(3):
            y = 14 - ((q * 3 + i * 4) % 12)
            if y > 0:
                t.px(7 + i * 5 + sw, y, "yellow2")
        fr.append(finish(t, (12, 25, 11, 2.8), outline=False))
    return fr


# ---------------------------------------------------------------- project before/after pieces

@obj("bridge_broken")
def bridge_broken(s, d):
    t = Cv(48, 48)
    t.rect(0, 0, 48, 48, "wood1")
    r = rng("bridge")
    hole = np.zeros((48, 48), bool)
    for y in range(48):
        l = 9 + 4 * math.sin(y * .5) + (y // 8 * 5) % 7
        rr = 38 + 3 * math.sin(y * .6 + 2) - (y // 8 * 3) % 6
        hole[y, round(l):round(rr)] = True
    for y in range(0, 48, 8):
        t.rect(0, y, 48, 8, H("#a87b5b")); t.rect(0, y, 48, 1, H("#c19a74")); t.rect(0, y + 7, 48, 1, "wood0"); t.pts([(3, y + 3), (44, y + 3)], "wood0")
    t.put(hole, H("#4ba6c4")); t.put(hole & ~np.roll(hole, 3, 0), H("#2f6f95"))
    e = hole & ~(np.roll(hole, 1, 1) & np.roll(hole, -1, 1)); t.put(e, "wood0")
    t.put(np.roll(e, 1, 1) & ~hole, "wood4"); t.put(np.roll(e, -1, 1) & ~hole, "wood4")
    for x, y in ((20, 14), (27, 27), (19, 38)):
        t.rect(x, y, 6, 1, "water3"); t.rect(x + 1, y - 1, 3, 1, "water4")
    # loose plank bridging nothing, floating bits
    t.line(17, 32, 31, 24, "wood2", 3); t.line(17, 31, 31, 23, "wood4"); t.line(22, 8, 28, 10, "wood2", 2); t.line(22, 7, 28, 9, "wood3")
    # rope barriers with a red rag
    for x in (3, 42):
        for y in (0, 40):
            t.rect(x, y, 3, 8, "wood2"); t.rect(x, y, 1, 8, "wood4"); t.rect(x + 3, y + 1, 1, 8, "wood0")
        t.line(x + 1, 8, x + 1, 40, "sand2"); t.rect(x, 21, 4, 5, "red2"); t.rect(x, 21, 4, 1, "red3"); t.px(x + 1, 26, "red1")
    return t


@obj("mine_rubble")
def rubble(s, d):
    t = Cv(52, 36)
    b0 = [(3, 33, 14, 10), (34, 33, 15, 11), (18, 33, 17, 9), (9, 24, 15, 11), (27, 23, 16, 12), (18, 14, 14, 10)]
    for x, y, w, h in sorted(b0, key=lambda q: q[1]):
        b = Cv(52, 36)
        boulder(b, [(x, y), (x, y - h * .6), (x + w * .3, y - h), (x + w * .75, y - h + 1), (x + w, y - h * .45), (x + w, y)], ROCK, [([(x + w * .3, y - h), (x + w * .75, y - h + 1), (x + w * .6, y - h * .5)], 4)])
        b.outline(); t.blit(b, 0, 0)
    b = Cv(52, 36)
    b.line(4, 14, 47, 24, "wood2", 4); b.line(4, 13, 47, 23, "wood3"); b.line(4, 16, 47, 26, "wood1"); b.rect(14, 14, 2, 3, "ink2")
    b.outline(); t.blit(b, 0, 0)
    t.rect(22, 17, 12, 9, "yellow2"); t.rect(22, 17, 12, 1, "yellow3"); t.rect(22, 25, 12, 1, "yellow1"); t.rect(27, 19, 2, 3, "ink0"); t.rect(27, 23, 2, 1, "ink0")
    return finish(t, (26, 33.4, 25, 2.2), outline=False)


def moon_gate(opened, woken=0):
    """`woken`: how many quarters of the work are done. The ivy goes, moon after moon lights up, and light comes through the crack."""
    def one(f):
        t = Cv(56, 68)
        st = T("#4b4a6b", "#6a6a8f", "#8f90b0", "#b9bbd0", "#e2e3ec")
        X, Y = t.grid()
        ring = t.m_ell(27.5, 34, 27, 31) & ~t.m_ell(27.5, 36, 17.5, 23)
        ring &= Y < 64
        t.put(ring, st[2]); t.put(ring & (X + Y * .7 < 38), st[3]); t.put(ring & (X - Y * .3 > 34), st[1])
        t.put(ring & ~np.roll(ring, 1, 0) & (Y < 40), st[4])
        for a in range(0, 360, 24):
            r = math.radians(a)
            t.line(27.5 + math.cos(r) * 18.4, 35.5 + math.sin(r) * 24, 27.5 + math.cos(r) * 26, 34 + math.sin(r) * 30, st[0]) if 34 + math.sin(r) * 30 < 64 else None
        t.rect(2, 60, 14, 6, st[2]); t.rect(2, 60, 14, 1, st[4]); t.rect(2, 65, 14, 1, st[0]); t.rect(40, 60, 14, 6, st[1]); t.rect(40, 60, 14, 1, st[3]); t.rect(40, 65, 14, 1, st[0])
        inn = t.m_ell(27.5, 36, 17.5, 23) & (Y < 64)
        if opened:
            for k, cc in enumerate((c("purple", 1), c("purple", 2), c("purple", 3), c("white", 2))):
                t.put(t.m_ell(27.5 + math.sin(f * 1.57 + k) * .8, 38 + k * 2, 17.5 - k * 4, 23 - k * 5) & inn, cc[:3] + (225,))
            for i in range(9):
                a = i * 2.4 + f * .5
                t.px(round(27.5 + math.cos(a) * (4 + i * 1.3)), round(36 + math.sin(a) * (6 + i * 1.6)), "white3" if (i + f) % 3 else "yellow3")
        else:
            t.put(inn, st[1]); t.put(inn & (X < 28), mix(st[1], st[2], .5)); t.rect(27, 14, 2, 50, st[0])
            t.put(inn & (Y % 9 == 0), mix(st[0], st[1], .5))
            t.ell(27.5, 38, 8, 8, st[0]); t.ell(27.5, 38, 6.6, 6.6, H("#33304f"))
            for dx, dy in ((0, -5), (5, 0), (0, 5), (-5, 0)):
                t.ell(27.5 + dx * .8, 38 + dy * .8, 1.4, 1.4, st[0])
            if woken >= 2:      # a line of light down the middle, and in the hollows of the seal
                t.rect(27, 14, 2, 50, "purple3" if woken == 2 else "yellow3")
                for dx, dy in ((0, -5), (5, 0), (0, 5), (-5, 0))[:woken + 1]:
                    t.ell(27.5 + dx * .8, 38 + dy * .8, 1.2, 1.2, "yellow3")
            if woken == 3:      # ajar
                t.rect(26, 15, 4, 48, "purple3"); t.rect(27, 15, 2, 48, "white3")
                for k, w in ((62, 9), (63, 13)): t.put(t.m_rect(28 - w // 2, k, w, 1) & inn, "yellow3")
        # crescent crown and four moon phases
        g = ("yellow2", "yellow3") if opened else (st[3], st[4])
        t.put(t.m_ell(27.5, 6, 5.4, 5.4) & ~t.m_ell(30, 4.6, 4.6, 4.6), g[0]); t.put(t.m_ell(27.5, 6, 5.4, 5.4) & ~t.m_ell(28.6, 5.6, 5.4, 5.4) , g[1])
        for i, (x, y, k) in enumerate(((7, 22, 1.4), (5, 42, 0), (48, 22, -1.4), (50, 42, 9))):
            q = t.m_ell(x, y, 2.6, 2.6); t.put(q, H("#33304f")); t.put(q & ~t.m_ell(x + k * 1.2, y, 2.4, 2.4) if k != 9 else q, "yellow3" if i < woken else g[0])
            if i < woken: t.put(t.m_ell(x, y, 3.8, 3.8) & ~t.m_ell(x, y, 2.8, 2.8), "yellow2")
        t.outline()
        if not opened and not woken:
            ivy(t, [(8, 12, 4), (47, 14, 5), (20, 20, 3)], "summer")
        return finish(t, (27.5, 65, 27, 2.4), outline=False)
    return lambda s, d: [one(i) for i in range(4)] if opened else one(0)


D["moon_gate_closed"] = moon_gate(False)
D["moon_gate_open"] = moon_gate(True)
D["moon_gate_swept"] = moon_gate(False, 1)
D["moon_gate_stirring"] = moon_gate(False, 2)
D["moon_gate_ajar"] = moon_gate(False, 3)


# ---------------------------------------------------------------- farm and fences

@obj("log_pile")
def log_pile(s, d):
    t = Cv(32, 24)
    for x, y in ((6, 18), (15.5, 18), (25, 18), (10.5, 11), (20.5, 11), (15.5, 5)):
        b = Cv(32, 24)
        b.ell(x, y, 4.8, 4.2, "wood1"); b.ell(x - .3, y - .3, 3.8, 3.3, "wood4"); b.put(b.m_ell(x, y, 2.6, 2.2) & ~b.m_ell(x, y, 1.6, 1.3), "wood3"); b.px(round(x), round(y), "wood2")
        b.outline(); t.blit(b, 0, 0)
    return finish(t, (16, 21.6, 15, 2), outline=False)


@obj("hay_bale")
def hay(s, d):
    t = Cv(32, 24)
    t.rect(2, 7, 28, 14, "yellow1"); t.rect(2, 3, 28, 6, "yellow2"); t.rect(3, 3, 26, 1, "yellow3"); t.rect(2, 9, 28, 1, "yellow0")
    r = rng("hay")
    for i in range(26):
        x, y = 3 + r.randrange(23), 4 + r.randrange(16)
        t.rect(x, y, 3, 1, "yellow3" if y < 9 else "yellow2" if i % 2 else "yellow0")
    for x in (8, 22):
        t.rect(x, 3, 2, 18, "red2"); t.rect(x, 9, 2, 12, "red1")
    t.pts([(1, 12), (0, 11), (30, 15), (31, 14), (14, 2), (15, 1), (25, 2)], "yellow2")
    return finish(t, (16, 21, 15, 2.2))


@obj("wood_fence")
def fence(s, d):
    t = Cv(16, 20)
    for y in (7, 12):
        t.rect(0, y, 16, 3, "wood3"); t.rect(0, y, 16, 1, "wood4"); t.rect(0, y + 2, 16, 1, "wood1"); t.rect(0, y + 3, 16, 1, "wood0")
    p = Cv(16, 20)
    p.rect(6, 4, 4, 14, "wood2"); p.rect(6, 4, 1, 14, "wood4"); p.rect(9, 4, 1, 14, "wood1"); p.rect(6, 3, 4, 1, "wood4"); p.rect(7, 2, 2, 1, "wood4")
    p.outline(); t.blit(p, 0, 0)
    t.rect(0, 6, 5, 1, "wood0"); t.rect(11, 6, 5, 1, "wood0")
    t.pts([(4, 18), (5, 17), (11, 18), (11, 17)], "grass2")
    return t


@obj("wood_fence_v")
def fence_v(s, d):
    t = Cv(16, 28)
    for x in (6, 8):
        t.rect(x, 0, 2, 28, "wood3" if x == 6 else "wood2")
    t.rect(6, 0, 1, 28, "wood4"); t.rect(5, 0, 1, 28, "wood0"); t.rect(10, 0, 1, 28, "wood0")
    p = Cv(16, 28)
    p.rect(6, 12, 4, 14, "wood2"); p.rect(6, 12, 1, 14, "wood4"); p.rect(9, 12, 1, 14, "wood1"); p.rect(6, 11, 4, 1, "wood4"); p.rect(7, 10, 2, 1, "wood4")
    p.outline(); t.blit(p, 0, 0)
    return t


@obj("stone_wall")
def stone_wall(s, d):
    t = Cv(16, 22)
    t.rect(0, 5, 16, 16, ROCK[0])
    for x, y, w, h, k in ((0, 12, 7, 4, 2), (8, 12, 8, 4, 3), (0, 17, 4, 3, 2), (5, 17, 7, 3, 3), (13, 17, 3, 3, 2)):
        t.rect(x, y, w, h, ROCK[k]); t.rect(x, y, w - 1, 1, ROCK[k + 1]); t.rect(x, y + h - 1, w, 1, ROCK[k - 1])
    for x, w in ((0, 5), (6, 5), (12, 4)):
        t.rect(x, 5, w, 6, ROCK[3]); t.rect(x, 5, w, 3, ROCK[4]); t.rect(x, 10, w, 1, ROCK[2])
    t.rect(0, 4, 16, 1, mix(ROCK[0], c("ink", 0), .4)); t.rect(0, 21, 16, 1, mix(ROCK[0], c("ink", 0), .4))
    t.pts([(2, 5), (3, 5), (3, 6), (9, 20), (10, 20), (13, 16)], "grass2")
    return t


# ---------------------------------------------------------------- landmarks

@obj("statue_founders")
def founders(s, d):
    t = Cv(56, 68)
    st = T("#5f7a78", "#7f9c94", "#a3bfb0", "#c9ddcb")
    E = H("#2f4247")
    # plinth
    t.rect(4, 48, 48, 16, WALL["stone"][2]); t.rect(4, 48, 48, 2, WALL["stone"][3]); t.rect(49, 50, 3, 14, WALL["stone"][1]); t.rect(2, 62, 52, 4, WALL["stone"][1]); t.rect(2, 62, 52, 1, WALL["stone"][3])
    t.rect(18, 53, 20, 7, "yellow1"); t.rect(18, 53, 20, 1, "yellow3"); t.rect(21, 55, 14, 1, "yellow0"); t.rect(23, 57, 10, 1, "yellow0")
    B = lambda x, y, rx, ry: t.ball(x, y, rx, ry, "x", st)
    # dinosaur behind, looking kindly over its shoulder at the seal
    t.curve([(12, 36), (3, 37), (3, 46)], st[1], lambda u: 6 - u * 4)
    for x in (12, 25):
        t.rect(x, 40, 7, 9, st[1]); t.rect(x, 40, 2, 9, st[3]); t.rect(x, 48, 8, 1, st[0])
    B(21, 37, 13, 10)
    t.curve([(27, 36), (33, 30), (32, 17)], st[1], lambda u: 11 - u * 4); t.curve([(26, 34), (32, 29), (31, 17)], st[2], lambda u: 8 - u * 3); t.curve([(24, 31), (29, 28), (29, 18)], st[3], 2)
    t.poly([(28, 12), (31, 8), (37, 7), (41, 10), (47, 12), (49, 15), (47, 18), (38, 19), (31, 20), (28, 17)], st[2])
    t.poly([(28, 12), (31, 8), (37, 7), (41, 10), (46, 12), (36, 13), (30, 14)], st[3]); t.rect(38, 18, 9, 1, st[1])
    t.pts([(36, 11), (36, 12), (35, 11)], E); t.pts([(46, 13), (41, 16), (42, 16), (43, 16), (44, 16), (45, 15)], E)
    for x, y in ((27, 9), (25, 14), (26, 20), (25, 26)):
        t.poly([(x + 3, y), (x - 1, y + 1), (x + 2, y + 5)], st[1])
    t.outline()
    b = Cv(56, 68)  # seal, chest out
    t2 = lambda x, y, rx, ry: b.ball(x, y, rx, ry, "x", st)
    t2(42, 42, 8, 6); t2(42, 32, 5.4, 5.2); b.px(40, 31, E); b.px(44, 31, E); b.rect(41, 33, 3, 1, E); b.px(42, 34, E); b.pts([(37, 34), (36, 33), (48, 34), (49, 33)], st[3]); b.poly([(34, 44), (30, 48), (38, 47)], st[2]); b.poly([(48, 43), (53, 47), (46, 48)], st[1])
    b.rect(35, 46, 12, 2, st[1]); b.outline(); t.blit(b, 0, 0)
    b = Cv(56, 68)  # hyrax riding on the dinosaur's back
    t2(13, 27, 5.6, 5); t2(15, 20, 4.6, 4); b.rect(11, 16, 2, 2, st[2]); b.rect(18, 16, 2, 2, st[2]); b.px(14, 20, E); b.px(18, 20, E); b.px(16, 21, E); b.outline(); t.blit(b, 0, 0)
    if s == "winter":
        t.snowcap(2, minrun=5)
    for x, k in ((8, 0), (46, 1), (13, 2), (41, 0)):
        t.pts([(x, 63), (x + 1, 62), (x - 1, 62)], "grass2"); t.px(x, 61, ["red2", "yellow2", "pink2"][k])
    return finish(t, (28, 65, 27, 2.6), outline=False)


@obj("steam_vent")
def vent(s, d):
    fr = []
    for q in range(4):
        t = Cv(20, 36)
        t.ell(10, 31, 8.6, 3.4, ROCK[1]); t.ell(9.6, 30, 8, 2.9, ROCK[3]); t.ell(10, 30.4, 5, 1.7, "ink0"); t.rect(7, 30, 6, 1, "orange1")
        t.outline()
        for i in range(4):
            k = ((i + q / 4) % 4) / 4
            y = 28 - k * 26
            r = 2 + k * 4.4
            x = 10 + math.sin(k * 5 + q * .2) * 2.2
            al = int(200 * (1 - k * .75))
            m = t.m_ell(x, y, r, r * .85); t.a[m & (t.a[..., 3] < al)] = c("white", 3, al)
            m = t.m_ell(x + r * .3, y + r * .4, r * .6, r * .4) & (t.a[..., 3] == al); t.a[m] = c("white", 1, al)
        fr.append(t)
    return fr


@obj("tide_pool")
def tide_pool(s, d):
    fr = []
    for q in range(4):
        t = Cv(32, 32)
        t.put(t.m_ell(15.5, 17, 15, 12.6), ROCK[1]); t.put(t.m_ell(15.5, 15.6, 15, 12.4), ROCK[3]); t.put(t.m_ell(14.6, 14.8, 14, 11.4), ROCK[4]); t.put(t.m_ell(15.5, 16.6, 12, 9.4), ROCK[2])
        t.put(t.m_ell(15.5, 17, 11, 8.4), "water1"); t.put(t.m_ell(15.5, 18, 10.4, 7.4), "water2"); t.put(t.m_ell(14, 19, 6, 4), "water3")
        t.art(7, 14, ["..o..", "ooooo", ".ooo.", ".o.o."], dict(o="orange2")); t.art(20, 18, ["p.p.p", ".ppp.", ".PPP."], dict(p="pink3", P="pink1")); t.art(14, 21, [".gg.", "gGGg"], dict(g="purple2", G="purple1"))
        sw = [0, 1, 2, 1][q]
        t.rect(12 + sw, 12, 5, 1, "water4"); t.rect(19 - sw, 15, 3, 1, "water4"); t.rect(9 + sw, 22, 3, 1, "water4")
        fr.append(finish(t))
    return fr


@obj("shipwreck")
def wreck(s, d):
    t = Cv(112, 88)
    w = T("#4b3638", "#6e5049", "#93705d", "#b8957a")
    # mast, crow's nest and torn sail
    t.line(62, 60, 74, 4, w[1], 4); t.line(61, 60, 73, 4, w[2], 1); t.line(56, 24, 92, 32, w[1], 2)
    t.poly([(60, 26), (90, 33), (88, 50), (80, 44), (76, 56), (68, 46), (60, 52)], "white1"); t.poly([(60, 26), (76, 30), (68, 44), (60, 50)], "white2"); t.pts([(72, 38), (73, 39), (72, 40), (80, 36), (81, 37)], "white0"); t.rect(66, 34, 6, 5, "teal2"); t.rect(66, 34, 6, 1, "teal3")
    t.poly([(75, 4), (86, 7), (76, 11)], "red1")
    hull = [(4, 46), (18, 44), (30, 52), (76, 54), (96, 44), (108, 32), (104, 58), (92, 82), (16, 82), (8, 66)]
    m = t.m_poly(hull); X, Y = t.grid()
    t.put(m, w[2])
    for k in range(6):
        line = np.round(48 + k * 7 + ((X - 56) / 56) ** 2 * -10 * (1 - k * .12))
        t.put(m & (Y == line), w[0]); t.put(m & (Y == line + 1), w[3])
    for x in range(8, 106, 13):
        t.put(m & (X == x + (Y // 7) * 5 % 11), w[1])
    t.put(m & (X > 92), w[1])
    # broken ribs through a gash
    g = t.m_poly([(30, 60), (40, 56), (56, 58), (60, 66), (54, 78), (38, 80), (28, 72)]); t.put(g, "ink0"); t.put(g & ~np.roll(g, 2, 0), H("#1f1a2a"))
    for x in (34, 42, 50):
        t.curve([(x, 80), (x + 4, 68), (x + 1, 57)], w[2], 2)
    t.rect(40, 73, 8, 5, "yellow1"); t.rect(40, 72, 8, 2, "yellow3"); t.px(43, 75, "yellow3"); t.px(45, 70, "yellow3")
    for x in (72, 84):
        t.ell(x, 62, 3.6, 3.6, "wood0"); t.ell(x, 62, 2.4, 2.4, "ink0")
    for i, y in enumerate((44, 46, 50)):  # stern rail
        t.rect(6 + i * 7, y - 7, 2, 8, w[1])
    t.line(4, 38, 22, 42, w[2], 2)
    # seaweed and barnacles, sand drift
    for x, y in ((14, 50), (66, 56), (88, 52)):
        for i in range(11):
            t.rect(x + round(math.sin(i * .8)), y + i, 2, 1, "teal1" if i % 3 else "teal2")
    for x, y in ((20, 72), (23, 75), (66, 76), (70, 74), (86, 72), (80, 78), (18, 66)):
        t.rect(x, y, 2, 2, "white2"); t.px(x, y, "white3"); t.px(x + 1, y + 1, "ink2")
    t.outline()
    for x, rx in ((14, 14), (50, 26), (90, 20)):
        t.put(t.m_ell(x, 85, rx, 4.6) & t.m_rect(0, 0, 112, 87), H("#e6c994")); t.put(t.m_ell(x - 2, 84.4, rx - 2, 3.2), H("#f1d9a8"))
    return t


@obj("rowboat")
def rowboat(s, d):
    t = Cv(48, 28)
    t.poly([(2, 10), (45, 10), (42, 20), (35, 25), (12, 25), (5, 20)], "teal1"); t.poly([(2, 10), (45, 10), (43, 17), (4, 17)], "teal2"); t.rect(4, 15, 40, 2, "white3"); t.rect(4, 17, 39, 1, "teal0")
    t.put(t.m_ell(23.5, 9, 22, 5), "wood3"); t.put(t.m_ell(23.5, 9, 22, 5) & ~t.m_ell(23.5, 10, 22, 5), "wood4"); t.put(t.m_ell(23.5, 9.4, 19, 3.6), "wood0"); t.put(t.m_ell(23.5, 11, 18, 2.4), "wood1")
    for x in (13, 29):
        t.rect(x, 6, 5, 7, "wood3"); t.rect(x, 6, 5, 1, "wood4"); t.rect(x + 4, 7, 1, 6, "wood1")
    t.line(21, 12, 40, 2, "wood2", 2); t.line(21, 11, 40, 1, "wood4"); t.ell(41, 2, 3, 1.6, "red2")
    return finish(t, (24, 25, 20, 2))


@obj("buoy")
def buoy(s, d):
    fr = []
    for q in range(4):
        t = Cv(16, 30)
        dy = [0, 1, 2, 1][q]; dx = [0, 0, 1, 0][q]
        t.rect(7 + dx, 4 + dy, 2, 6, "ink1"); t.ell(7.5 + dx, 4 + dy, 2.4, 2.4, "yellow2"); t.px(7 + dx, 3 + dy, "white3")
        t.poly([(6 + dx, 9 + dy), (10 + dx, 9 + dy), (13, 24), (2, 24)], "red2"); t.poly([(6 + dx, 9 + dy), (7 + dx, 9 + dy), (6, 24), (2, 24)], "red3"); t.poly([(9 + dx, 9 + dy), (10 + dx, 9 + dy), (13, 24), (11, 24)], "red1")
        m = t.on() & t.m_rect(0, 15 + dy, 16, 4); t.put(m, "white3"); t.put(m & t.m_rect(10, 0, 6, 30), "white1")
        t.outline(); t.a[25:] = 0
        for y, x0, x1, a in ((24, 1, 15, 235), (25, 0, 16, 200), (27, 3, 13, 120)):
            for x in range(x0, x1):
                if (x + q) % 5:
                    t.a[y, x] = c("water", 4, a)
        fr.append(t)
    return fr


@obj("beach_umbrella_obj")
def umbrella(s, d):
    t = Cv(48, 46)
    t.line(26, 43, 22, 14, "white1", 2); t.line(25, 43, 21, 14, "white3")
    m = t.m_ell(22.5, 20, 22, 18) & t.m_rect(0, 0, 48, 21)
    X, Y = t.grid()
    ang = (X - 22.5) / np.maximum(1, 22 * np.sqrt(np.maximum(.02, 1 - ((Y - 20) / 18) ** 2)))
    k = np.floor((ang + 1) * 3.5).astype(int)
    t.put(m & (k % 2 == 0), "red2"); t.put(m & (k % 2 == 1), "white3")
    t.put(m & (k % 2 == 0) & (X < 15), "red3"); t.put(m & (k % 2 == 0) & (X > 34), "red1"); t.put(m & (k % 2 == 1) & (X > 32), "white1")
    for i in range(7):
        x = 22.5 + (i + .5) / 3.5 * 22 - 22
        t.put(t.m_ell(x, 21, 3.2, 2.4) & (Y >= 21), "red1" if i % 2 == 0 else "white1")
    t.rect(21, 0, 3, 3, "yellow2"); t.px(21, 0, "yellow3")
    t.ell(26, 43, 5, 1.6, H("#e6c994"))
    return finish(t, (26, 43, 14, 2.4))


@obj("towel_obj")
def towel(s, d):
    t = Cv(16, 32)
    for y in range(3, 29):
        cc = ["teal2", "teal2", "white3", "teal2", "teal2", "yellow2"][(y - 3) // 2 % 6]
        t.rect(2, y, 12, 1, cc); t.px(2, y, mix(col(cc), c("white", 3), .5)); t.px(13, y, dark(col(cc)))
    for x in range(2, 14, 2):
        t.px(x, 2, "white3"); t.px(x, 29, "white2")
    t.rect(4, 5, 8, 5, "pink3"); t.rect(4, 5, 8, 1, "white3"); t.rect(4, 9, 8, 1, "pink2")
    return finish(t)


@obj("shrine")
def shrine(s, d):
    t = Cv(36, 44)
    st = ROCK
    t.rect(4, 36, 28, 6, st[2]); t.rect(4, 36, 28, 1, st[4]); t.rect(4, 41, 28, 1, st[0]); t.rect(7, 32, 22, 4, st[3]); t.rect(7, 32, 22, 1, st[4])
    for x in (8, 24):
        t.rect(x, 15, 4, 17, st[3]); t.rect(x, 15, 1, 17, st[4]); t.rect(x + 3, 15, 1, 17, st[1])
    t.rect(12, 16, 12, 16, "ink0")
    m = t.m_poly([(18, 2), (34, 13), (34, 16), (2, 16), (2, 13)]); shingles(t, m, ROOF["green"], 4, 5); t.put(m & ~np.roll(m, 1, 0), ROOF["green"][4]); t.rect(2, 15, 32, 1, ROOF["green"][0])
    t.ball(17.5, 26, 4.4, 5, "x", T("#5f7a78", "#7f9c94", "#a3bfb0", "#c9ddcb")); t.rect(14, 19, 2, 3, "#" and H("#a3bfb0")); t.rect(19, 19, 2, 3, H("#a3bfb0")); t.pts([(16, 25), (19, 25)], "ink0"); t.rect(17, 27, 2, 1, "pink2")
    t.rect(17, 1, 2, 3, "yellow2")
    t.outline()
    for x in (5, 29):
        t.rect(x, 31, 3, 5, "white3"); t.px(x + 1, 30, "ink0"); t.rect(x + 1, 27, 1, 2, "yellow2"); t.px(x + 1, 28, "orange2")
    t.leaves(8, 13, 4, 2.4, fol("oak", "summer"), "shr", 1.4, 2); t.leaves(30, 40, 3.4, 2.4, fol("oak", "summer"), "shr2", 1.4, 2); t.pts([(14, 37), (20, 37)], "pink2"); t.pts([(15, 38), (17, 37)], "yellow2")
    return finish(t, (18, 42, 17, 2), outline=False)


@obj("cave_pool")
def cave_pool(s, d):
    fr = []
    for q in range(4):
        t = Cv(48, 32)
        rk = T("#4a4058", "#665c77", "#837a93", "#a49bb0", "#c6bfce")
        t.put(t.m_ell(23.5, 17, 23, 13.6), rk[1]); t.put(t.m_ell(23.5, 15.6, 23, 13.4), rk[3]); t.put(t.m_ell(23.5, 17, 20, 11), rk[0])
        t.put(t.m_ell(23.5, 17.6, 19.4, 10.4), "teal1"); t.put(t.m_ell(23, 18.6, 17, 8.6), "#" and H("#3d9a94")); t.put(t.m_ell(21, 19, 11, 5.4), "teal2")
        sw = [0, 1, 2, 1][q]
        t.rect(12 + sw, 14, 7, 1, "teal3"); t.rect(27 - sw, 19, 6, 1, "teal3"); t.rect(16 + sw, 23, 5, 1, "teal3")
        for x, y, k in ((30, 13, 0), (17, 18, 2), (35, 21, 1)):
            if (q + k) % 4 == 0:
                t.pts([(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "white3")
        for x, y in ((4, 9), (41, 8), (43, 23), (6, 25)):
            t.ell(x, y, 3, 2.4, rk[2]); t.rect(x - 1, y - 2, 3, 1, rk[4])
        fr.append(finish(t))
    return fr


# ---------------------------------------------------------------- winter looks

def pillow(t, x, y, w, h=3, seed=0):
    """A soft drift lying on something: its underside is at y + h, with a few drips."""
    q = Cv(t.w, t.h)
    for i in range(w):
        e = min(i, w - 1 - i)
        top = y + (2 if e == 0 and h > 2 else 1 if e < 3 else 0) + (1 if h > 2 and 4 <= (i + seed * 3) % 11 < 7 and e > 3 else 0)
        low = y + h + (1 if (i + seed) % 7 in (2, 3) else 0)
        q.rect(x + i, top, 1, low - top, "white3"); q.px(x + i, low - 1, "ice2")
    q.outline(color="ice1")
    q.a[y + h:][(q.a[y + h:] == col("ice1")).all(-1)] = 0  # only the top needs an edge
    t.blit(q, 0, 0)


def cap(depth, y0, y1, minrun=2, x0=0, x1=999):
    return lambda t: t.snowcap(depth, m=t.m_rect(x0, y0, min(x1, t.w) - x0, y1 - y0), minrun=minrun)


def drifts(*p):
    return lambda t: [pillow(t, *q) for q in p]


def feet(*p):
    def f(t):
        for x, y, w in p:
            t.rect(x + 1, y - 1, w - 2, 1, "white3"); t.rect(x, y, w, 1, "white3"); t.rect(x + 1, y + 1, w - 2, 1, "ice2")
    return f


def rim(t):
    Y = t.grid()[1]
    ring = t.m_ell(27.5, 43, 26, 11) & ~t.m_ell(27.5, 42, 22.4, 8.8) & (Y > 40)
    X = t.grid()[0]
    lump = ring & ((X * 5 + 3) % 23 < 19)
    t.put(lump, "white3"); t.put(lump & ~np.roll(lump, -1, 0), "ice2")


WINTER = {
    "bench": [drifts((1, 2, 30, 3), (2, 12, 28, 3, 2)), feet((1, 21, 6), (25, 21, 6))],
    "lamp_post": [cap(4, 0, 8), drifts((11, 22, 7, 2)), feet((5, 44, 9))],
    "crystal_lamp": [cap(6, 0, 7), feet((5, 44, 9))],
    "signpost": [drifts((1, 1, 14, 3)), feet((4, 23, 9))],
    "mailbox": [drifts((2, 1, 10, 3)), feet((5, 23, 7))],
    "notice_board": [cap(5, 0, 12, 3), feet((2, 32, 7), (23, 32, 7))],
    "travel_post": [cap(3, 0, 6), drifts((5, 14, 6, 3), (14, 14, 8, 3, 1), (2, 22, 8, 3), (14, 22, 5, 3)), feet((3, 44, 7), (13, 44, 7))],
    "plaza_fountain": [cap(3, 0, 30, 5), rim],
    "fountain_broken": [cap(3, 0, 40, 5), rim],
    **{f"project_{k}": [drifts((1, 4, 9, 3), (22, 4, 9, 3, 1), (10, 0, 12, 3, 2)), feet((3, 36, 6), (23, 36, 6))] for k in EMB},
    **{k: [drifts((0, 3, 56, 4)), feet((4, 48, 8), (44, 48, 8))] for k in ("market_stall", "seed_stall_obj", "bait_stall_obj", "ferry_stall_obj", "sunstone_stall_obj")},
}


def wintry(fn, steps):
    def f(s, d):
        r = fn(s, d)
        if s == "winter":
            for t in r if isinstance(r, list) else [r]:
                for q in steps:
                    q(t)
        return r
    return f


for k, v in WINTER.items():
    D[k] = wintry(D[k], v)
