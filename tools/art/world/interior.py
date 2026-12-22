"""Indoor fixtures: furniture of the shops, museum exhibits, homes and caves."""
import math

import numpy as np

from lib import Cv, c, col, dark, mix, rng
from nature import H, ROCK, finish, fol
from buildings import ROOF, T, WALL
from fixtures import crate, rounded

D = {}
W = T("wood0", "wood1", "wood2", "wood3", "wood4")


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


def cabinet(t, x, y, w, h, top=5, tn=W, panel=True):
    """Box with a visible top face."""
    t.rect(x, y, w, top, tn[3]); t.rect(x, y, w, 1, tn[4]); t.rect(x, y + top - 1, w, 1, tn[2])
    t.rect(x, y + top, w, h - top, tn[2]); t.rect(x, y + top, 1, h - top, tn[3]); t.rect(x + w - 1, y + top, 1, h - top, tn[1]); t.rect(x, y + h - 1, w, 1, tn[1])
    if panel:
        t.rect(x + 2, y + top + 2, w - 4, h - top - 4, tn[1]); t.rect(x + 3, y + top + 3, w - 6, h - top - 6, tn[2]); t.rect(x + 3, y + top + 3, w - 6, 1, tn[3])


def legs(t, x, y, w, h, tn=W, inset=1, lw=3):
    for a in (x + inset, x + w - inset - lw):
        t.rect(a, y, lw, h, tn[2]); t.rect(a, y, 1, h, tn[3]); t.rect(a + lw - 1, y, 1, h, tn[1])


BOOKS = ["red", "teal", "yellow", "purple", "orange", "pink", "grass", "water"]


def books(t, x, y, w, h, seed):
    r = rng("books", seed)
    i = x
    while i < x + w - 1:
        b = r.choice(BOOKS); k = r.choice([2, 2, 3]); hh = h - r.randrange(3)
        k = min(k, x + w - i)
        t.rect(i, y + h - hh, k, hh, f"{b}2"); t.rect(i, y + h - hh, 1, hh, f"{b}1"); t.px(i + k - 1, y + h - hh + 2, f"{b}3")
        i += k


def shelfcase(t, x, y, w, h, rows, fill):
    t.rect(x, y, w, h, W[2]); t.rect(x, y, w, 3, W[4]); t.rect(x, y + 2, w, 1, W[1]); t.rect(x, y, 1, h, W[3]); t.rect(x + w - 1, y, 1, h, W[1])
    sh = (h - 5) // rows
    for k in range(rows):
        yy = y + 4 + k * sh
        t.rect(x + 2, yy, w - 4, sh - 2, H("#4a3038")); fill(t, x + 2, yy, w - 4, sh - 2, k)
        t.rect(x + 2, yy + sh - 2, w - 4, 1, W[4]); t.rect(x + 2, yy + sh - 1, w - 4, 1, W[1])


@obj("bookshelf_obj")
def bookshelf(s, d):
    t = Cv(32, 40)

    def fill(t, x, y, w, h, k):
        if k == 1:
            books(t, x, y, 14, h, 1); t.ell(x + 20, y + h - 4, 3, 3, "water2"); t.px(x + 19, y + h - 5, "grass2"); t.rect(x + 19, y + h - 1, 3, 1, "yellow1")
        else:
            books(t, x, y, w - (4 if k == 2 else 0), h, k)
            if k == 2:
                t.rect(x + w - 4, y + h - 4, 4, 4, "sand2")
    shelfcase(t, 1, 2, 30, 36, 3, fill)
    return finish(t, (16, 38, 15, 1.8))


@obj("goods_shelf")
def goods_shelf(s, d):
    """Jars, baskets and folded cloth: stock for any shop."""
    t = Cv(32, 40)

    def fill(t, x, y, w, h, k):
        b = y + h
        if k == 0:
            for i, a in enumerate(("red", "yellow", "grass", "purple", "orange")):
                q = x + 1 + i * 5
                t.rect(q, b - 6, 4, 6, f"{a}2"); t.rect(q, b - 6, 1, 6, f"{a}3"); t.rect(q + 3, b - 6, 1, 6, f"{a}1"); t.rect(q, b - 7, 4, 2, "sand3"); t.px(q + 1, b - 4, "white3")
        elif k == 1:
            for q, a in ((x, "orange"), (x + 14, "pink")):
                t.rect(q + 1, b - 7, 10, 4, f"{a}2"); t.rect(q + 2, b - 8, 8, 1, f"{a}3")
                for i in range(3): t.px(q + 3 + i * 3, b - 7, f"{a}3")
                t.rect(q, b - 5, 12, 5, "brown2"); t.rect(q, b - 5, 12, 1, "brown3"); t.rect(q, b - 1, 12, 1, "brown1")
                for i in range(q + 1, q + 12, 2): t.px(i, b - 3, "brown3")
        else:
            for i, a in enumerate(("teal", "white", "water")):
                q = x + i * 9
                for j, c in enumerate((a, "sand" if a == "white" else "white")):
                    t.rect(q, b - 3 - j * 3, 8, 3, f"{c}3"); t.rect(q, b - 1 - j * 3, 8, 1, f"{c}2")
    shelfcase(t, 1, 2, 30, 36, 3, fill)
    return finish(t, (16, 38, 15, 1.8))


@obj("post_shelf")
def post_shelf(s, d):
    t = Cv(32, 40)
    t.rect(1, 2, 30, 36, W[2]); t.rect(1, 2, 30, 3, W[4]); t.rect(1, 4, 30, 1, W[1]); t.rect(30, 2, 1, 36, W[1]); t.rect(1, 2, 1, 36, W[3])
    r = rng("post")
    for j in range(4):
        for i in range(4):
            x, y = 3 + i * 7, 6 + j * 8
            t.rect(x, y, 6, 7, H("#4a3038"))
            k = (i * 5 + j * 3) % 6
            if k == 0:
                t.rect(x + 1, y + 3, 4, 4, "wood4"); t.rect(x + 2, y + 3, 1, 4, "red2"); t.rect(x + 1, y + 4, 4, 1, "red2")
            elif k in (1, 4):
                t.rect(x + 1, y + 2, 4, 5, "white3"); t.rect(x + 1, y + 2, 1, 5, "white1"); t.px(x + 4, y + 3, "red2")
            elif k == 2:
                t.rect(x, y + 5, 6, 2, "sand3"); t.rect(x + 1, y + 4, 4, 1, "white3"); t.px(x + 2, y + 5, "water2")
            elif k == 3:
                t.rect(x + 1, y + 1, 2, 6, "teal2"); t.rect(x + 3, y + 3, 2, 4, "pink2")
            t.rect(x, y + 7, 6, 1, W[3])
    return finish(t, (16, 38, 15, 1.8))


@obj("counter_obj")
def counter(s, d):
    t = Cv(16, 24)
    t.rect(0, 3, 16, 6, W[4]); t.rect(0, 3, 16, 1, "sand3"); t.rect(0, 8, 16, 2, W[1])
    t.rect(0, 10, 16, 12, W[2]); t.rect(2, 12, 12, 8, W[1]); t.rect(3, 13, 10, 6, W[2]); t.rect(3, 13, 10, 1, W[3]); t.rect(0, 10, 1, 12, W[3]); t.rect(15, 10, 1, 12, W[1]); t.rect(0, 21, 16, 1, W[1])
    t.rect(0, 2, 16, 1, mix(W[0], c("ink", 0), .3)); t.rect(0, 22, 16, 1, mix(W[0], c("ink", 0), .3))
    return t


@obj("museum_desk")
def museum_desk(s, d):
    t = Cv(48, 34)
    cabinet(t, 1, 12, 46, 20, 6, T("#3f2b34", "brown1", "#7d5548", "brown2", "brown3"), False)
    for x in (4, 17, 30):
        t.rect(x, 21, 12, 8, "brown1"); t.rect(x + 1, 22, 10, 6, H("#7d5548")); t.rect(x + 1, 22, 10, 1, "brown2")
    t.art(20, 22, [".sss..", "s...s.", "s.s.s.", "s.sss.", ".s...."], dict(s="yellow2"))
    # magnifier, open ledger, little bell, a fossil awaiting a label
    t.poly([(17, 12), (24, 13), (31, 12), (31, 16), (24, 17), (17, 16)], "white3"); t.rect(24, 13, 1, 4, "white0"); t.rect(19, 14, 4, 1, "ink3"); t.rect(26, 14, 4, 1, "ink3")
    t.ell(9, 11, 4, 4, "yellow1"); t.ell(9, 11, 2.8, 2.8, "water4"); t.line(11, 14, 14, 16, "wood0", 2)
    t.ball(39, 12, 4, 4, "sand"); t.pts([(39, 12), (40, 11), (40, 13), (38, 14), (37, 11), (39, 9)], "sand0")
    t.rect(33, 14, 3, 2, "yellow2"); t.px(34, 13, "yellow3")
    return finish(t, (24, 32, 23, 1.6))


@obj("display_case")
def display(s, d):
    t = Cv(16, 28)
    cabinet(t, 1, 14, 14, 12, 4)
    t.rect(2, 3, 12, 13, "water4"); t.rect(2, 3, 12, 1, "white3"); t.rect(12, 4, 2, 12, "water3"); t.rect(2, 13, 12, 3, "purple1"); t.rect(2, 13, 12, 1, "purple2")
    t.ball(7.5, 10, 3, 3, "yellow", T("yellow1", "yellow2", "yellow3")); t.rect(6, 13, 4, 1, "yellow0")
    t.line(4, 10, 8, 5, "white3"); t.rect(6, 21, 4, 2, "yellow2")
    return finish(t, (8, 26, 7, 1.6))


def plinth(t, x, y, w, h):
    t.rect(x, y, w, h, WALL["stone"][2]); t.rect(x, y, w, 2, WALL["stone"][3]); t.rect(x, y + h - 1, w, 1, WALL["stone"][0]); t.rect(x + w - 2, y + 2, 2, h - 3, WALL["stone"][1])
    t.rect(x + w // 2 - 7, y + 3, 14, 4, "yellow1"); t.rect(x + w // 2 - 7, y + 3, 14, 1, "yellow3")


B2, B3, B1 = "sand2", "sand3", "sand1"


def vertebrae(t, pts, n, size):
    """Beaded spine along a quadratic."""
    (x0, y0), (x1, y1), (x2, y2) = pts
    for i in range(n):
        u = i / (n - 1)
        x = (1 - u) ** 2 * x0 + 2 * u * (1 - u) * x1 + u * u * x2; y = (1 - u) ** 2 * y0 + 2 * u * (1 - u) * y1 + u * u * y2
        r = size(u) if callable(size) else size
        t.ell(x, y, r, r * .9, B2); t.ell(x - .5, y - .6, r * .7, r * .55, B3)
        t.rect(round(x), round(y - r - 1), 1, 2, B3)


@obj("skeleton_rex")
def rex(s, d):
    t = Cv(72, 72)
    t.rect(34, 34, 2, 26, "ink2"); t.rect(20, 40, 2, 20, "ink2")
    vertebrae(t, [(4, 34), (18, 44), (32, 36)], 9, lambda u: 1.4 + u * 1.6)
    vertebrae(t, [(32, 36), (42, 32), (47, 18)], 7, 2.8)
    for i in range(5):  # ribs
        x = 33 + i * 3.2; y = 36 - i * 2.2
        t.curve([(x, y), (x + 5, y + 8), (x - 1, y + 13 - i)], B1, 2); t.curve([(x - 1, y), (x + 4, y + 8), (x - 2, y + 13 - i)], B3)
    # legs
    for dx, cc, l in ((8, B1, B2), (0, B2, B3)):
        x = 27 + dx
        t.ell(x, 40, 4, 3.4, cc)
        t.line(x, 41, x + 5, 49, cc, 3); t.line(x - 1, 41, x + 4, 49, l); t.line(x + 5, 49, x + 1, 57, cc, 2); t.line(x + 1, 57, x + 8, 60, cc, 2); t.line(x + 1, 58, x + 4, 60, l)
        t.ell(x + 5, 49, 2, 2, l)
    # the famously small arms
    t.line(46, 32, 50, 36, B2, 2); t.line(50, 36, 54, 34, B3); t.px(55, 33, B3); t.px(55, 35, B3)
    # skull
    m = [(42, 12), (44, 5), (52, 3), (60, 6), (69, 10), (69, 15), (60, 17), (50, 17), (44, 18)]
    t.poly(m, B2); t.poly([(42, 12), (44, 5), (52, 3), (60, 6), (67, 10), (52, 10), (45, 13)], B3)
    t.poly([(45, 17), (50, 20), (66, 20), (66, 23), (54, 25), (46, 22)], B2); t.line(47, 22, 54, 24, B1)
    t.ell(50, 9, 2.6, 2.6, "ink0"); t.ell(58, 10.4, 2.2, 1.6, "brown0"); t.px(66, 11, "brown0")
    for x in range(53, 69, 3):
        t.rect(x, 17, 2, 2, "white3"); t.px(x, 19, "white3"); t.px(x + 1, 19, "white3") if x % 2 else None
    t.outline()
    b = Cv(72, 72); plinth(b, 3, 60, 66, 9); b.outline(); t.blit(b, 0, 0)
    return finish(t, (36, 69, 35, 1.8), outline=False)


@obj("skeleton_sauropod")
def sauropod(s, d):
    t = Cv(112, 80)
    t.rect(46, 40, 2, 28, "ink2"); t.rect(66, 42, 2, 26, "ink2"); t.rect(86, 26, 1, 42, "ink2")
    vertebrae(t, [(4, 58), (16, 36), (40, 38)], 14, lambda u: 1.2 + u * 2.2)
    vertebrae(t, [(40, 38), (56, 32), (70, 40)], 8, 3.6)
    vertebrae(t, [(70, 40), (86, 40), (94, 12)], 14, lambda u: 3.2 - u * 1.2)
    for i in range(7):
        x = 44 + i * 4; y = 38 + abs(i - 3) * .5
        t.curve([(x, y), (x + 5, y + 10), (x - 1, y + 17 - abs(i - 3))], B1, 2); t.curve([(x - 1, y), (x + 4, y + 10), (x - 2, y + 17 - abs(i - 3))], B3)
    for x, dx in ((44, 6), (71, 6)):
        for o, cc, l in ((dx, B1, B2), (0, B2, B3)):
            t.ell(x + o, 42, 4, 4, cc); t.line(x + o, 43, x + o + 1, 55, cc, 4); t.line(x + o - 1, 43, x + o, 55, l); t.ell(x + o + 1, 55, 2.6, 2.2, l); t.line(x + o + 1, 56, x + o, 66, cc, 3); t.line(x + o, 56, x + o - 1, 66, l); t.rect(x + o - 3, 66, 7, 2, l)
    t.poly([(90, 10), (92, 4), (99, 3), (108, 8), (108, 12), (100, 14), (92, 14)], B2); t.poly([(90, 10), (92, 4), (99, 3), (106, 7), (96, 8)], B3); t.ell(97, 8, 2, 2, "ink0"); t.rect(100, 12, 8, 1, "brown0"); t.px(106, 8, "brown0"); t.rect(99, 14, 8, 2, B2)
    t.outline()
    b = Cv(112, 80); plinth(b, 5, 68, 102, 9); b.outline(); t.blit(b, 0, 0)
    return finish(t, (56, 77, 55, 1.8), outline=False)


@obj("aquarium_tank")
def aquarium(s, d):
    fr = []
    for q in range(4):
        t = Cv(48, 44)
        cabinet(t, 1, 32, 46, 10, 2, T("ink0", "ink1", "#575a72", "ink2", "ink3"), False)
        t.rect(1, 3, 46, 30, "water0"); t.rect(1, 3, 46, 2, "ink2"); t.rect(1, 3, 46, 1, "ink3")
        t.rect(3, 6, 42, 26, "water2"); t.rect(3, 6, 42, 4, "water3"); t.rect(3, 6, 42, 1, "water4"); t.rect(3, 22, 42, 10, H("#3f8db0"))
        t.rect(3, 28, 42, 4, "sand2"); t.rect(3, 28, 42, 1, "sand3")
        sw = [0, 1, 0, -1][q]
        for x, h, r in ((7, 13, "jungle"), (10, 8, "teal"), (39, 15, "jungle"), (42, 9, "teal")):
            for y in range(h):
                t.rect(x + round(math.sin(y * .7 + q * 1.57) * .9), 28 - y, 2, 1, f"{r}2" if y % 3 else f"{r}3")
        t.art(28, 23, [".p.p.", "ppppp", ".ppp.", "..p.."], dict(p="pink2")); t.ball(18, 27, 4, 3, "stone", ROCK[1:4])
        for x, y, a, b, f in ((13 + q, 12, "orange2", "white3", 1), (27 - q, 16, "yellow2", "purple2", -1), (22 + q, 21, "red2", "red3", 1)):
            rows = [".aa..", "aabac", "aaaa.", ".aa.c"] if f < 0 else ["..aa.", "cabaa", ".aaaa", "c.aa."]
            t.art(x, y, rows, dict(a=a, b="ink0", c=b))
        for i, (x, o) in enumerate(((35, 0), (36, 9), (16, 5))):
            y = 26 - (o + q * 4) % 17
            t.px(x, y, "white3"); t.px(x + 1, y, "water4")
        for i in range(9):
            t.px(6 + i, 16 - i, "water4") if i % 4 != 3 else None; t.px(8 + i, 17 - i, "water3")
        fr.append(finish(t, (24, 42, 23, 1.6)))
    return fr


@obj("bed_obj")
def bed(s, d):
    t = Cv(32, 42)
    t.rect(2, 3, 28, 14, W[2]); t.rect(3, 2, 26, 1, W[4]); t.rect(2, 3, 28, 1, W[4]); t.rect(2, 3, 1, 14, W[3]); t.rect(5, 6, 22, 7, W[1]); t.rect(6, 7, 20, 5, W[2])
    for x in (2, 27):
        t.rect(x, 1, 3, 38, W[2]); t.rect(x, 1, 1, 38, W[4]); t.rect(x + 2, 1, 1, 38, W[1])
    t.rect(4, 12, 24, 24, "white2")
    t.rect(4, 11, 24, 8, "white3"); rounded(t, 7, 10, 18, 8, T("white0", "white1", "white2", "white3"))
    t.rect(3, 19, 26, 17, "teal2"); t.rect(3, 18, 26, 3, "white3"); t.rect(3, 20, 26, 1, "white1"); t.rect(27, 21, 2, 15, "teal1"); t.rect(3, 21, 1, 15, "teal3")
    for j in range(3):
        for i in range(4):
            x, y = 7 + i * 6 - (j % 2) * 3, 23 + j * 5
            t.pts([(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)], "yellow2" if (i + j) % 2 else "teal3")
    t.rect(2, 35, 28, 5, W[2]); t.rect(2, 35, 28, 1, W[4]); t.rect(2, 39, 28, 1, W[1])
    return finish(t, (16, 40, 15, 1.6))


@obj("nest_obj")
def nest_obj(s, d):
    t = Cv(24, 20)
    t.ell(12, 13, 10.6, 5.4, W[1]); t.ell(12, 11.6, 10.6, 5, W[3]); t.ell(12, 11.4, 7.6, 3.2, W[0])
    r = rng("nestobj")
    for i in range(22):
        a = r.random() * math.tau
        x, y = 12 + math.cos(a) * 8.8, 12.6 + math.sin(a) * 4
        t.line(x - 2, y, x + 2, y + r.choice([-1, 0, 1]), r.choice([W[2], W[4], W[1], "yellow1"]))
    t.ell(12, 11, 6.4, 2.4, "sand2"); t.rect(8, 10, 7, 1, "sand3"); t.pts([(6, 8), (17, 13), (18, 9)], "white3")
    return finish(t, (12, 17, 11, 2))


@obj("wardrobe_obj")
def wardrobe(s, d):
    t = Cv(32, 44)
    t.rect(2, 4, 28, 36, W[2]); t.rect(1, 2, 30, 4, W[3]); t.rect(1, 2, 30, 1, W[4]); t.rect(1, 5, 30, 1, W[1]); t.rect(29, 6, 1, 34, W[1]); t.rect(2, 6, 1, 34, W[3])
    for x in (4, 17):
        t.rect(x, 8, 11, 28, W[1]); t.rect(x + 1, 9, 9, 26, W[3]); t.rect(x + 1, 9, 9, 1, W[4]); t.rect(x + 9, 9, 1, 26, W[2])
    t.rect(6, 11, 7, 20, "water4"); t.rect(6, 11, 7, 1, "white3"); t.line(7, 19, 11, 13, "white3"); t.line(7, 25, 12, 18, "water3")
    t.art(19, 14, ["..r.r..", ".rrrrr.", ".rrrrr.", "..rrr..", "...r..."], dict(r="pink2")); t.rect(19, 23, 7, 1, W[2]); t.rect(19, 26, 7, 1, W[2])
    t.rect(14, 21, 1, 4, "yellow2"); t.rect(18, 21, 1, 4, "yellow2")
    for x in (3, 25):
        t.rect(x, 40, 4, 2, W[1])
    return finish(t, (16, 42, 15, 1.6))


@obj("storage_chest")
def chest(s, d):
    t = Cv(20, 20)
    t.rect(2, 9, 16, 8, "wood2"); t.rect(2, 3, 16, 7, "wood3"); t.rect(3, 2, 14, 1, "wood4"); t.rect(2, 3, 16, 1, "wood4"); t.rect(2, 8, 16, 1, "wood1"); t.rect(2, 16, 16, 1, "wood1"); t.rect(2, 12, 16, 1, "wood1")
    for x in (3, 15):
        t.rect(x, 3, 2, 14, "yellow1"); t.rect(x, 3, 2, 2, "yellow3")
    t.rect(8, 7, 4, 5, "yellow2"); t.rect(8, 7, 4, 1, "yellow3"); t.rect(9, 9, 2, 2, "wood0")
    return finish(t, (10, 17, 9, 1.8))


@obj("home_upgrade_desk")
def upgrade(s, d):
    t = Cv(32, 32)
    legs(t, 1, 14, 30, 16)
    t.rect(1, 9, 30, 6, W[3]); t.rect(1, 9, 30, 1, W[4]); t.rect(1, 14, 30, 2, W[1])
    t.poly([(4, 8), (21, 7), (23, 14), (5, 14)], "water1"); t.rect(7, 9, 7, 1, "water4"); t.rect(7, 9, 1, 4, "water4"); t.rect(13, 9, 1, 4, "water4"); t.rect(7, 12, 7, 1, "water4"); t.pts([(16, 10), (17, 9), (18, 10), (16, 11), (18, 11), (16, 12), (17, 12), (18, 12)], "white3")
    # model of a cosy burrow, pencil pot
    t.rect(23, 5, 6, 6, "sand3"); t.poly([(22, 5), (26, 1), (30, 5)], "red2"); t.rect(25, 8, 2, 3, "wood1"); t.px(24, 6, "water3")
    t.rect(4, 4, 4, 5, "teal2"); t.rect(4, 4, 4, 1, "teal3"); t.pts([(4, 3), (4, 2), (6, 3), (6, 1), (6, 2), (7, 3)], "yellow2"); t.px(6, 1, "red2")
    t.rect(6, 22, 20, 2, W[1]); t.rect(9, 17, 5, 5, "sand2"); t.rect(16, 18, 7, 4, "wood4")
    return finish(t, (16, 30, 15, 1.6))


@obj("workbench_obj")
def workbench(s, d):
    t = Cv(32, 32)
    legs(t, 1, 15, 30, 15, lw=4)
    t.rect(1, 23, 30, 2, W[2]); t.rect(1, 24, 30, 1, W[1])
    t.rect(0, 10, 32, 7, W[3]); t.rect(0, 10, 32, 1, W[4]); t.rect(0, 15, 32, 2, W[1]); t.rect(4, 12, 9, 1, W[2]); t.rect(18, 13, 8, 1, W[2])
    t.rect(4, 7, 8, 3, W[2]); t.line(3, 6, 14, 3, "white1", 2); t.line(3, 7, 14, 4, "ink3"); t.rect(1, 5, 4, 4, "red2"); t.rect(1, 5, 4, 1, "red3")  # saw
    t.line(18, 11, 25, 7, W[1], 2); t.rect(24, 4, 4, 5, "ink2"); t.rect(24, 4, 4, 1, "ink3")  # hammer
    t.rect(28, 8, 3, 3, "yellow2"); t.rect(6, 19, 7, 4, "wood4"); t.rect(14, 18, 5, 5, "teal2"); t.rect(14, 18, 5, 1, "teal3"); t.rect(21, 20, 6, 3, "ink2")
    return finish(t, (16, 30, 15, 1.6))


@obj("stove_obj")
def stove(s, d):
    t = Cv(32, 44)
    t.rect(21, 0, 5, 18, "ink1"); t.rect(21, 0, 2, 18, "ink2"); t.rect(20, 14, 7, 2, "ink2")
    t.rect(1, 17, 30, 7, WALL["white"][2]); t.rect(1, 17, 30, 1, "white3"); t.rect(1, 23, 30, 1, WALL["white"][0])
    t.rect(1, 24, 30, 16, "red2"); t.rect(1, 24, 30, 1, "red3"); t.rect(1, 24, 1, 16, "red3"); t.rect(30, 24, 1, 16, "red1"); t.rect(1, 39, 30, 1, "red1")
    t.rect(4, 28, 14, 9, "ink1"); t.rect(5, 29, 12, 7, "ink0"); t.rect(6, 33, 10, 3, "orange1"); t.rect(7, 32, 3, 3, "orange2"); t.rect(12, 32, 2, 3, "yellow2"); t.rect(4, 26, 14, 1, "yellow2")
    for y in (27, 32):
        t.rect(21, y, 7, 4, "red1"); t.rect(22, y + 1, 5, 1, "yellow2")
    t.ell(8.5, 20, 5, 2, "ink1"); t.ell(23, 20, 4, 1.6, "ink1")
    t.rect(4, 11, 10, 8, "teal2"); t.rect(4, 11, 2, 8, "teal3"); t.rect(12, 11, 2, 8, "teal1"); t.rect(3, 10, 12, 2, "teal1"); t.rect(3, 10, 12, 1, "teal3"); t.rect(8, 8, 2, 2, "yellow2"); t.rect(2, 13, 2, 2, "teal1"); t.rect(14, 13, 2, 2, "teal1")
    for x in (2, 27):
        t.rect(x, 40, 3, 2, "ink1")
    t.outline()
    for x, y in ((7, 5), (8, 4), (7, 3), (11, 6), (12, 5), (11, 4), (12, 2)):
        t.a[y, x] = c("white", 3, 200)
    return finish(t, (16, 42, 15, 1.6), outline=False)


@obj("loom_obj")
def loom(s, d):
    t = Cv(32, 40)
    for x in (2, 26):
        t.rect(x, 2, 4, 36, W[2]); t.rect(x, 2, 1, 36, W[4]); t.rect(x + 3, 2, 1, 36, W[1])
    for y in (4, 31):
        t.rect(1, y, 30, 4, W[3]); t.rect(1, y, 30, 1, W[4]); t.rect(1, y + 3, 30, 1, W[1])
    t.rect(6, 8, 20, 23, H("#5b4048"))
    for x in range(7, 26, 2):
        t.rect(x, 8, 1, 23, "white2")
    pal = ["red2", "yellow2", "teal2", "white3", "purple2", "teal2", "yellow2"]
    for y in range(18, 31):
        k = pal[(y - 18) // 2 % 7]
        t.rect(6, y, 20, 1, k)
        if (y - 18) % 4 < 2:
            for x in range(8, 25, 4):
                t.px(x + (y % 2), y, "white3")
    t.rect(4, 15, 24, 2, W[4]); t.rect(4, 16, 24, 1, W[1]); t.rect(14, 12, 7, 2, "orange2"); t.rect(14, 12, 7, 1, "orange3")
    t.ell(6, 36, 3, 2.6, "pink2"); t.px(5, 35, "pink3"); t.ell(26, 36, 3, 2.6, "teal2"); t.px(25, 35, "teal3")
    return finish(t, (16, 38, 15, 1.6))


@obj("furnace_obj")
def furnace(s, d):
    fr = []
    for q in range(4):
        t = Cv(32, 46)
        t.rect(10, 2, 12, 14, ROCK[2]); t.rect(10, 2, 3, 14, ROCK[3]); t.rect(19, 2, 3, 14, ROCK[1]); t.rect(9, 1, 14, 3, ROCK[1]); t.rect(9, 1, 14, 1, ROCK[4])
        for y in (7, 12):
            t.rect(10, y, 12, 1, ROCK[1])
        t.poly([(2, 42), (2, 24), (8, 14), (24, 14), (30, 24), (30, 42)], ROCK[2]); t.poly([(2, 42), (2, 24), (8, 14), (13, 14), (6, 26), (6, 42)], ROCK[3]); t.rect(26, 22, 4, 21, ROCK[1])
        for x, y in ((9, 18), (18, 17), (23, 21), (4, 28), (25, 30), (4, 36), (26, 37), (13, 21)):
            t.rect(x, y, 4, 1, ROCK[1]); t.rect(x, y + 1, 3, 1, ROCK[4])
        t.put(t.m_ell(15.5, 37, 8.4, 10) & t.m_rect(0, 0, 32, 42), ROCK[0]); t.put(t.m_ell(15.5, 38, 7, 8.6) & t.m_rect(0, 0, 32, 42), "red0")
        h = [9, 11, 10, 8][q]
        for k, cc in enumerate(("red2", "orange2", "yellow2", "yellow3")):
            w = 6 - k * 1.5
            t.poly([(15.5 - w, 42), (15.5 - w * .7, 42 - h * .6 + k), (15.5 - 1 + (q % 2), 42 - h + k * 2.4), (15.5 + w * .6, 42 - h * .7 + k), (15.5 + w, 42)], cc)
        t.rect(8, 41, 15, 2, ROCK[1]); t.rect(2, 42, 28, 2, ROCK[1])
        t.rect(8, 26, 15, 1, "yellow1")
        fr.append(finish(t, (16, 44, 15, 1.6)))
    return fr


@obj("rug_obj")
def rug(s, d):
    t = Cv(48, 32)
    t.rect(3, 2, 42, 28, "red1"); t.rect(4, 3, 40, 26, "red2"); t.rect(6, 5, 36, 22, "sand3"); t.rect(7, 6, 34, 20, "red2"); t.rect(8, 7, 32, 18, H("#c25356"))
    t.poly([(24, 8), (38, 16), (24, 24), (10, 16)], "yellow2"); t.poly([(24, 10), (34, 16), (24, 22), (14, 16)], "teal1"); t.poly([(24, 12), (30, 16), (24, 20), (18, 16)], "sand3")
    t.pts([(23, 15), (24, 15), (23, 16), (24, 16), (22, 14), (25, 14)], "red1")
    for x, y in ((10, 9), (37, 9), (10, 22), (37, 22)):
        t.pts([(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)], "yellow2")
    for y in range(3, 30, 2):
        t.rect(1, y, 2, 1, "sand2"); t.rect(45, y, 2, 1, "sand2")
    return finish(t)


@obj("table_obj")
def table(s, d):
    t = Cv(32, 26)
    legs(t, 1, 12, 30, 12, inset=2)
    rounded(t, 1, 4, 30, 9, W[1:]); t.rect(2, 12, 28, 2, W[1]); t.rect(5, 7, 9, 1, W[2]); t.rect(18, 10, 8, 1, W[2])
    t.rect(11, 4, 10, 9, "white3"); t.rect(11, 12, 10, 2, "white1"); t.rect(12, 5, 8, 1, "red2"); t.rect(12, 11, 8, 1, "red2")
    t.rect(14, 3, 4, 5, "teal2"); t.rect(14, 3, 1, 5, "teal3"); t.pts([(14, 1), (15, 0), (16, 1), (17, 0), (15, 2), (17, 2)], "pink2"); t.pts([(16, 2), (14, 2)], "grass2"); t.px(16, 0, "yellow2")
    return finish(t, (16, 24, 14, 1.6))


@obj("chair_obj")
def chair(s, d):
    t = Cv(16, 24)
    legs(t, 2, 14, 12, 8, inset=0, lw=2)
    t.rect(2, 2, 12, 12, W[2]); t.rect(2, 2, 12, 1, W[4]); t.rect(2, 2, 2, 12, W[3]); t.rect(12, 2, 2, 12, W[1]); t.rect(5, 5, 2, 7, H("#5b3a36")); t.rect(9, 5, 2, 7, H("#5b3a36"))
    t.rect(1, 12, 14, 4, "teal2"); t.rect(1, 12, 14, 1, "teal3"); t.rect(1, 15, 14, 1, "teal1"); t.rect(2, 16, 12, 2, W[2]); t.rect(2, 17, 12, 1, W[1])
    return finish(t, (8, 22, 6.6, 1.6))


@obj("plant_pot_obj")
def plant(s, d):
    t = Cv(20, 32)
    f = fol("tropic", "summer")
    for x2, y2, cx, cy, k in ((3, 9, 6, 5, 1), (17, 9, 14, 5, 1), (6, 3, 8, 6, 2), (14, 3, 12, 6, 2), (1, 16, 4, 10, 2), (19, 16, 16, 10, 2), (10, 2, 10, 8, 3)):
        t.curve([(10, 21), (cx, cy + 4), (x2, y2)], f[k], lambda u: 1 + 3.4 * math.sin(math.pi * min(1, u * .85 + .1))); t.curve([(10, 21), (cx, cy + 4), (x2, y2)], f[min(3, k + 1)], 1)
    t.poly([(4, 21), (16, 21), (14, 30), (6, 30)], "orange1"); t.poly([(4, 21), (9, 21), (9, 30), (6, 30)], "orange2"); t.rect(3, 19, 14, 3, "orange2"); t.rect(3, 19, 14, 1, "orange3"); t.rect(3, 21, 14, 1, "orange0"); t.rect(6, 25, 8, 1, "white2")
    return finish(t, (10, 30, 7, 1.6))


@obj("lamp_obj")
def lamp_obj(s, d):
    t = Cv(16, 36)
    t.rect(7, 13, 2, 19, "yellow1"); t.rect(7, 13, 1, 19, "yellow2"); t.ell(7.5, 32, 5, 2, "yellow1"); t.rect(4, 31, 6, 1, "yellow3")
    t.poly([(5, 2), (11, 2), (15, 14), (1, 14)], "yellow2"); t.poly([(5, 2), (8, 2), (7, 14), (1, 14)], "yellow3"); t.poly([(10, 2), (11, 2), (15, 14), (12, 14)], "orange3"); t.rect(1, 13, 14, 1, "orange2"); t.rect(5, 2, 6, 1, "orange2")
    t.rect(11, 14, 1, 4, "yellow1"); t.px(11, 18, "red2")
    return finish(t, (8, 33, 6, 1.6))


@obj("crate_obj")
def crate_obj(s, d):
    t = Cv(16, 22)
    t.rect(1, 3, 14, 5, W[3]); t.rect(1, 3, 14, 1, W[4]); t.rect(3, 5, 10, 1, W[2])
    t.rect(1, 8, 14, 12, W[2]); t.rect(1, 8, 14, 2, W[3]); t.rect(1, 18, 14, 2, W[3]); t.rect(1, 19, 14, 1, W[1]); t.rect(1, 8, 2, 12, W[3]); t.rect(13, 8, 2, 12, W[1])
    t.line(3, 17, 12, 10, W[3], 2); t.line(3, 18, 12, 11, W[1])
    t.pts([(2, 9), (13, 9), (2, 18), (13, 18)], W[0])
    return finish(t, (8, 20, 7, 1.6))


@obj("barrel_obj")
def barrel(s, d):
    t = Cv(16, 22)
    for y in range(4, 20):
        w = 11 + round(2.4 * math.sin((y - 4) / 15 * math.pi))
        for i in range(w):
            u = i / w
            t.px(8 - w // 2 + i, y, W[3] if u < .25 else W[2] if u < .7 else W[1])
        if y in (7, 8, 15, 16):
            t.rect(8 - w // 2, y, w, 1, "ink2" if y % 2 == 0 else "ink3")
    t.ell(7.6, 4, 5.4, 2.2, W[4]); t.ell(7.6, 4.3, 4.2, 1.4, W[3]); t.rect(5, 4, 6, 1, W[2])
    return finish(t, (8, 20, 6.6, 1.6))


@obj("piano_obj")
def piano(s, d):
    t = Cv(32, 36)
    k = T("#3f2b34", "#5a3a40", "#7a4c48", "#9a6655", "#bd8468")
    t.rect(1, 3, 30, 15, k[2]); t.rect(1, 3, 30, 2, k[4]); t.rect(1, 5, 30, 1, k[1]); t.rect(3, 7, 26, 9, k[1]); t.rect(4, 8, 24, 7, k[2])
    t.rect(10, 7, 12, 8, "white3"); t.rect(16, 7, 1, 8, "white0"); t.rect(11, 9, 4, 1, "ink2"); t.rect(11, 11, 4, 1, "ink2"); t.rect(18, 9, 3, 1, "ink2"); t.rect(18, 12, 3, 1, "ink2")
    t.rect(0, 17, 32, 6, k[3]); t.rect(2, 18, 28, 4, "white3")
    for x in range(3, 30, 3):
        t.rect(x, 18, 1, 4, "white0")
        if x % 9 != 0:
            t.rect(x, 18, 2, 2, "ink0")
    t.rect(0, 22, 32, 2, k[2]); t.rect(0, 23, 32, 1, k[0])
    t.rect(3, 24, 26, 8, k[1]); t.rect(1, 24, 3, 10, k[2]); t.rect(28, 24, 3, 10, k[1]); t.rect(14, 31, 5, 2, "yellow2")
    t.rect(4, 0, 3, 3, "yellow2"); t.rect(5, -1, 1, 1, "yellow3"); t.rect(24, 1, 4, 2, "pink2"); t.px(25, 0, "grass2")
    return finish(t, (16, 34, 15, 1.6))
