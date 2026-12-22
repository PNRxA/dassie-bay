"""Furniture from the garden below, the ranch, the treasure hunts and the festivals' second years."""
import math

import numpy as np

from furniture import model, pic, rug
from px import Px


# -- the Sunken Garden ---------------------------------------------------------
def branch(p, pts, ramp, r=1.6):
    """A coral limb through these points, with a pale tip."""
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
            for a in range(math.ceil(x - r), math.floor(x + r) + 1):
                p.dot(a, y, ramp, 3 if a < x - r * .3 else 1 if a > x + r * .5 else 2)
    x, y = pts[-1]
    return p.dots([(round(x), round(y)), (round(x) - 1, round(y))], ramp, 4)


@pic
def reef_lamp():
    fr = []
    for k in range(4):
        p = Px(16, 27).ell(7.5, 23.6, 5, 2.2, "stone", 1, 3).dots([(5, 23), (9, 24), (11, 23)], "stone", 1)
        branch(p, [(7.5, 23), (7.5, 14)], "pink", 1.5)
        branch(p, [(7, 19), (3.5, 16.5), (3, 13.5)], "pink", 1.1)
        branch(p, [(8, 18), (11.5, 16), (12, 14)], "pink", 1.1)
        p.outline()
        q = Px(16, 27).ell(7.5, 7.6, 5.6, 5.6, "ice", 2, 3)
        q.ell(7.5, 8, 3, 3, "yellow", flat=2).ell(7.2, 7.6, 1.8, 1.8, "yellow", flat=3).dots([(4, 4), (3, 5), (5, 3)], "white", 3)
        for i, (x, y) in enumerate(((5, 11), (10, 10), (11, 6), (4, 9))):
            q.dot(x, y - (k + i) % 3, "white", 3)
        fr.append(p.blit(q.outline(("ice", 0))))
    return fr, 3


@model
def bubble_chair(v):
    X, Y, Z = v.X, v.Y, v.Z
    v.cyl(7.5, 7.5, 0, 5, 2, "pink", 1).cyl(7.5, 7.5, 2, 2, 3, "pink", 2)
    v.ball(7.5, 8, 13.4, 7, 6.6, 8.6, "ice", 2, 4)
    v.r[((X - 7.5) / 5.6) ** 2 + ((Z - 14) / 7) ** 2 + ((Y - 3) / 6.8) ** 2 <= 1] = -1
    m = (v.r >= 0) & (((X - 7.5) / 6.3) ** 2 + ((Z - 14) / 7.8) ** 2 + ((Y - 3) / 7.6) ** 2 <= 1)
    v.fill(m, "water", 2)
    v.rbox(3, 3, 7, 10, 7, 2, "pink", 2)
    v.ball(7.5, 9.5, 12, 4, 1.6, 3, "pink", 2)
    for x, z in ((3, 18), (4, 19), (3, 17)):        # a gleam on the glass
        col = np.nonzero(v.r[x, :, z] >= 0)[0]
        if len(col):
            v.fill((X == x) & (Y == col[0]) & (Z == z), "white", 3)


@pic
def kelp_curtain():
    p = Px(32, 26)
    for i in range(8):
        x0, n = 2.5 + i * 3.8, (23, 20, 22, 18, 19, 22, 20, 23)[i]
        r = "jungle" if i % 2 else "forest"
        for y in range(3, n):
            x = round(x0 + .9 * math.sin(y * .55 + i * 1.7))
            p.dot(x, y, r, 2).dot(x + 1, y, r, 1)
            if y % 4 == i % 4:
                p.dots([(x - 1, y), (x - 1, y + 1)], r, 3)
            if y % 4 == (i + 2) % 4:
                p.dots([(x + 2, y), (x + 2, y + 1)], r, 2)
    p.outline()
    q = Px(32, 26).rect(1, 1, 30, 2, "wood", 3).rect(1, 2, 30, 1, "wood", 2)
    p.blit(q.outline())
    for x, y in ((6, 9), (14, 14), (21, 8), (27, 15)):
        p.blit(Px(32, 26).s(".3.\n333\n3.3", "orange", x, y).outline())
    return p


@model
def coral_arch(v):
    X, Y, Z = v.X, v.Y, v.Z
    for x in (4, 27):
        v.ball(x, 8, 1, 4, 5, 3.4, "stone", 2, 0).cyl(x, 7.5, 2, 2.6, 22, "pink", 2, ry=2.4)
    r = np.hypot(X - 15.5, (Z - 23) * 1.3)
    a = np.arctan2(Z - 23, X - 15.5)
    v.fill((r <= 14.4) & (r >= 9.6) & (Z >= 23) & (np.abs(Y - 7.5) <= 2.4), "pink", 2, ((r - 12) * np.cos(a), Y - 7.5, (r - 12) * np.sin(a) + .4))
    for i, (x, z, ramp) in enumerate(((1, 8, "orange"), (29, 12, "purple"), (2, 18, "purple"), (30, 21, "orange"), (4, 29, "orange"),
                                      (10, 35, "purple"), (16, 36, "orange"), (22, 34, "purple"), (27, 29, "orange"))):
        x = min(max(x, 2), 29)
        v.ball(x, 6 + i % 3, z, 1.8, 1.8, 2.2, ramp, 2)
        v.ball(x, 6 + i % 3, z + 2, 1, 1, 1, ramp, 3)
    for x, z in ((4, 6), (5, 14), (27, 5), (26, 17), (8, 30), (19, 33)):
        v.ball(x, 4.6, z, 1, 1, 1, "white", 2)


@pic
def tide_bell():
    p = Px(16, 27).rect(1, 3, 14, 2, "wood", 3).rect(1, 4, 14, 1, "wood", 2).rect(2, 5, 2, 19, "wood", 2).rect(12, 5, 2, 19, "wood", 1)
    p.rect(1, 24, 14, 2, "wood", 2).rect(1, 24, 14, 1, "wood", 3).dots([(2, 1), (2, 2), (13, 1), (13, 2)], "wood", 3)
    p.outline()
    q = Px(16, 27).rect(7, 5, 2, 2, "sand", 1)
    for y, w in ((7, 1.6), (8, 2.6), (9, 3), (10, 3), (11, 3), (12, 3), (13, 3.2), (14, 3.6), (15, 4.4), (16, 4.4)):
        for x in range(16):
            if abs(x - 7.5) <= w:
                q.dot(x, y, "yellow", 3 if x < 7 and y < 15 else 1 if x > 9 or y == 16 else 2)
    q.rect(5, 12, 6, 1, "teal", 2).dots([(6, 9), (6, 10)], "white", 3).rect(7, 17, 2, 2, "ink", 2)
    return p.blit(q.outline()).blit(Px(16, 27).line(7, 19, 7, 21, "sand", 3).dots([(8, 21), (8, 22), (7, 22)], "red", 2))


# -- the ranch -----------------------------------------------------------------
@pic
def fleece_rug():
    p = Px(32, 32)
    for i in range(16):
        a = i * math.pi / 8
        p.ell(15.5 + 11.6 * math.cos(a), 15.5 + 11.4 * math.sin(a), 3.4, 3.4, "sand", flat=2 if math.sin(a) + math.cos(a) < .5 else 1)
    p.ell(15.5, 15.5, 11.4, 11, "sand", flat=3)
    for i, (x, y) in enumerate(((9, 9), (16, 7), (22, 10), (7, 16), (14, 14), (20, 17), (25, 17), (10, 22), (17, 23), (23, 23), (13, 19), (18, 12))):
        p.s("..22.\n.2..2\n2..2.\n.22.." if i % 2 else ".22..\n2..2.\n.2..2\n..22.", "sand", x - 2, y - 2)
        p.dot(x, y, "white", 3)
    return p.outline()


@pic
def quill_mobile():
    fr = []
    for k in (0, 1, 2, 1):
        s = k - 1
        p = Px(16, 26).line(7, 0, 7, 4, "sand", 1).rect(1, 4, 14, 2, "wood", 3).rect(1, 5, 14, 1, "wood", 1).outline()
        for x, y, ramp, d in ((1, 8, "teal", s), (6, 11, "sand", -s), (11, 8, "orange", s)):
            q = Px(16, 26).s("""
                .23.
                .33.
                2331
                2331
                2312
                2331
                3312
                2331
                .31.
                ..1.
                """, ramp, x + d, y).dots([(x + 1 + d, y + 7), (x + 2 + d, y + 6), (x + 2 + d, y + 8)], "white", 3)
            p.line(x + 2, 6, x + 2 + d, y - 1, "sand", 2).blit(q.outline())
        fr.append(p)
    return fr, 2


# -- treasure hunts ------------------------------------------------------------
@pic
def map_rug():
    p = rug(48, 32, lambda x, y, d: ("sand", 1) if d == 0 else ("sand", 2) if d == 1 else ("sand", 3))
    for x, y in ((0, 0), (47, 0), (0, 31), (47, 31), (1, 0), (46, 31), (0, 1), (47, 30)):
        p.p.pop((x, y), None)
    p.poly([(4, 24), (6, 12), (12, 7), (20, 9), (25, 6), (31, 10), (29, 17), (22, 20), (17, 26), (9, 27)], "grass", 2)
    p.poly([(7, 22), (9, 14), (14, 10), (20, 12), (25, 10), (27, 14), (20, 17), (15, 23), (10, 24)], "grass", 3)
    for (x, y) in list(p.p):        # a dark shore line round the island
        if p.p[x, y][0] == "grass" and any(p.p.get((x + a, y + b), ("", 0))[0] == "sand" for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            p.dot(x, y, "teal", 1)
    for x, y in ((34, 8), (39, 13), (35, 24), (24, 26), (41, 6)):
        p.dots([(x, y + 1), (x + 1, y), (x + 2, y), (x + 3, y + 1), (x + 4, y + 1)], "water", 2)
    for x, y in ((12, 15), (16, 13), (11, 19)):
        p.s(".1.\n111\n111\n.0.", "forest", x, y)
    p.dots([(9, 24), (10, 24), (13, 22), (14, 21), (16, 18), (17, 17), (19, 15), (20, 15)], "red", 1)
    p.s("22.22\n.222.\n.222.\n22.22", "red", 22, 11)
    return p.s("...1...\n...2...\n..121..\n1222221\n..121..\n...2...\n...1...", "wood", 39, 22)


@pic
def beetle_compass():
    p = Px(16, 18)
    for y0, d in ((8, -1), (11, 0), (14, 1)):       # six little legs
        p.line(1, y0 + d, 4, y0, "yellow", 1).line(14, y0 + d, 11, y0, "yellow", 1)
    p.outline()
    p.blit(Px(16, 18).line(6, 3, 4, 1, "yellow", 2).line(9, 3, 11, 1, "yellow", 2).ell(7.5, 4.4, 2.8, 2, "teal", 0, 2).outline())
    p.blit(Px(16, 18).ell(7.5, 11, 5.2, 5.4, "yellow", 1, 3).outline())
    p.ell(7.5, 11, 3.6, 3.8, "white", flat=3).dots([(7, 7), (8, 7), (7, 15), (8, 15), (4, 11), (11, 11)], "wood", 1)
    return p.line(7, 11, 9, 8, "red", 2).line(8, 11, 6, 14, "water", 1).dots([(6, 4), (9, 4)], "white", 3).dots([(5, 3)], "teal", 3)


# -- keepsakes of the festivals' second year -------------------------------------
@pic
def picnic_quilt():
    cloth = (("red", 3), ("yellow", 3), ("teal", 3), ("white", 2), ("pink", 3), ("grass", 3))

    def col(x, y, d):
        if d < 2:
            return ("orange", 1) if d == 0 else ("orange", 3)
        i, j = (x - 2) // 11, (y - 2) // 7
        u, w = (x - 2) % 11, (y - 2) % 7
        r, t = cloth[(i * 2 + j * 3 + i * j) % 6]
        if u == 0 or w == 0:
            return ("white", 3) if (x + y) % 2 else (r, t - 1)
        k = (i + j) % 3
        if k == 0 and u % 4 == 2 and w % 3 == 2:
            return ("white", 3) if r != "white" else ("red", 2)
        if k == 1 and w % 2 == 0:
            return r, t - 1
        if k == 2 and abs(u - 5.5) + abs(w - 3.5) < 2.6:
            return ("red", 2) if r != "red" else ("yellow", 3)
        return r, t
    return rug(48, 32, col)


@pic
def painted_eggs():
    p = Px(16, 20)
    for y in range(10):     # the handle
        w = round(6.4 * math.sin(math.pi * (y + 3) / 24))
        p.dots([(7 - w, 1 + y), (8 + w, 1 + y)], "wood", 2)
    p.outline()
    for x, y, r, o in ((4, 9, "teal", "yellow"), (11, 9, "purple", "pink"), (7.5, 8, "red", "white")):
        q = Px(16, 20).ell(x, y, 2.7, 3.6, r, 2, 3)
        for a in range(-3, 4):
            if (round(x) + a, round(y) + a % 2) in q.p:
                q.dot(round(x) + a, round(y) + a % 2, o, 3)
        p.blit(q.outline())
    q = Px(16, 20)
    for y, w in ((12, 6.6), (13, 6.6), (14, 6), (15, 5.8), (16, 5.4), (17, 4.8)):
        for x in range(16):
            if abs(x - 7.5) <= w:
                q.dot(x, y, "wood", 4 if y == 12 else 3 if (x // 2 + y) % 2 else 2)
    p.blit(q.outline())
    return p.blit(Px(16, 20).s("22.22\n23232\n2.1.2", "pink", 5, 13).outline())


@pic
def sledge_trophy():
    p = Px(16, 21).rect(2, 15, 12, 5, "wood", 2).rect(2, 15, 12, 1, "wood", 3).rect(13, 15, 1, 5, "wood", 1).rect(5, 17, 6, 2, "yellow", 3).outline()
    q = Px(16, 21).s("""
        ...........33.
        ............33
        .............3
        3333333333333.
        .222222222222.
        ..1..1...1..1.
        ..1..1...1..1.
        2222222222222.
        .1111111111111
        """, "yellow", 1, 5).dot(14, 11, "yellow", 2)
    p.blit(q.outline()).blit(Px(16, 21).rect(3, 5, 6, 3, "ice", 3).rect(3, 7, 6, 1, "ice", 2).rect(5, 5, 1, 3, "red", 2).outline())
    return p.dots([(4, 9), (6, 9)], "white", 3)


@pic
def lantern_string():
    fr = []
    for k in range(2):
        p = Px(32, 18)
        for x in range(32):
            p.dot(x, 1 + round(4 * (1 - ((x % 32) - 15.5) ** 2 / 240)), "wood", 1)
        for i, (x, y, r) in enumerate(((4, 4, "red"), (12, 6, "yellow"), (20, 6, "teal"), (27, 4, "pink"))):
            on = (i + k) % 2
            q = Px(32, 18).ell(x + .5, y + 4, 3.2, 3.2, r, 2 if on else 1, 3 if on else 2)
            q.rect(x - 1, y, 4, 1, "wood", 2).rect(x - 1, y + 8, 4, 1, "wood", 2).dots([(x, y + 4), (x + 1, y + 4), (x, y + 5), (x + 1, y + 5)], "yellow", 3)
            q.outline().dots([(x, y + 10), (x, y + 11), (x + 1, y + 10)], r, 2)
            p.blit(q)
        fr.append(p)
    return fr, 2


@pic
def corn_garland():
    p = Px(32, 20)
    for x in range(32):
        y = 2 + round(4 * (1 - ((x % 32) - 15.5) ** 2 / 240))
        p.dots([(x, y), (x, y + 1)], "sand", 2 if (x // 2) % 2 else 1)
        if x % 3 == 0:
            p.dots([(x, y - 1), (x + 1, y + 2)], "orange" if x % 2 else "red", 2)
    p.outline()
    for i, (x, y) in enumerate(((2, 4), (9, 7), (18, 7), (25, 4))):
        q = Px(32, 20).s("""
            .aa..
            a333a
            a333a
            33232
            32333
            33232
            32332
            .323.
            ..2..
            """.replace("a", "d"), ("yellow grass" if i % 3 else "orange grass"), x, y)
        p.blit(q.outline())
    return p.blit(Px(32, 20).s("33.33\n32223\n.222\n22.22", "red", 14, 5).outline())


@pic
def friendly_ghost():
    fr = []
    for k in range(4):
        d = (0, 1, 1, 0)[k]
        p = Px(16, 24).ell(7.5, 21.6, 4.6 - d * .8, 1.4, "purple", flat=1)
        q = Px(16, 24).ell(7.5, 8 - d, 5.4, 6, "white", 1, 3)
        for y in range(8 - d, 18 - d):
            for x in range(2, 14):
                q.dot(x, y, "white", 3 if x < 7 else 1 if x > 11 else 2)
        for x in range(2, 14):
            if (x + k) % 4 < 2:
                q.dot(x, 18 - d, "white", 1)
        q.dots([(1, 11 - d), (1, 10 - d), (14, 11 - d), (14, 10 - d), (0, 9 - d), (15, 9 - d)], "white", 2)
        q.outline(("purple", 1)).dots([(5, 8 - d), (5, 9 - d), (10, 8 - d), (10, 9 - d)], "ink", 0).dots([(4, 10 - d), (11, 10 - d)], "pink", 2)
        q.dots([(7, 10 - d), (8, 10 - d)], "ink", 0).dot(5, 8 - d, "white", 3).dot(10, 8 - d, "white", 3)
        q.s("3.3\n.2.\n3.3", "orange", 6, 13 - d)
        fr.append(p.blit(q))
    return fr, 3


@pic
def derby_plaque():
    p = Px(16, 18)
    for y, w in ((1, 5), (2, 6), (3, 6.6), (4, 6.6), (5, 6.6), (6, 6.6), (7, 6.6), (8, 6.6), (9, 6.6), (10, 6), (11, 5.6), (12, 4.6), (13, 3.6), (14, 2.4), (15, 1)):
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, "wood", 3 if x + y < 9 else 1 if x + y > 18 else 2)
    p.outline()
    p.blit(Px(16, 18).s("3..3333..\n33333333.\n.3333333x\n33333333.\n3..3333..".replace("x", "3"), "yellow", 3, 4).dots([(10, 5)], "ink", 0).dots([(5, 8), (7, 8), (8, 8), (9, 7)], "yellow", 1).outline(("wood", 0)))
    return p.rect(5, 11, 6, 2, "yellow", 2).rect(5, 11, 6, 1, "yellow", 3)


@pic
def carol_book():
    p = Px(16, 18).s("""
        .3333333333333
        33333333333333
        22222222222222
        """, "red", 1, 14).outline()
    q = Px(16, 18)
    for x in range(1, 15):
        y = 6 + (1 if x in (1, 2, 6, 9, 13, 14) else 2 if x in (7, 8) else 0)
        q.line(x, y, x, y + 8, "white", 1 if x in (7, 8) else 3 if x < 8 else 2)
    q.outline()
    for y in (9, 11, 13):
        q.line(2, y, 6, y, "stone", 3).line(9, y, 13, y, "stone", 3)
    q.dots([(3, 9), (5, 10), (10, 10), (12, 8), (4, 12), (11, 12), (3, 8), (5, 9), (10, 9), (12, 7), (4, 11), (11, 11)], "ink", 0)
    p.blit(q)
    return p.blit(Px(16, 18).s("..22\n..2.2\n..2\n222\n222", "teal", 5, 0).outline()).line(12, 14, 12, 17, "yellow", 2)


@pic
def tide_glass():
    fr = []
    for k in range(4):
        p = Px(16, 24).rect(2, 1, 12, 2, "yellow", 3).rect(2, 2, 12, 1, "yellow", 1).rect(2, 20, 12, 2, "yellow", 2).rect(2, 21, 12, 1, "yellow", 1)
        p.rect(2, 3, 1, 17, "yellow", 2).rect(13, 3, 1, 17, "yellow", 1).outline()
        q = Px(16, 24)
        for y in range(3, 20):
            w = max(1, 4.6 - max(0, 4.6 - abs(y - 11.5)) * .95) if abs(y - 11.5) < 6 else 4.6
            for x in range(16):
                if abs(x - 7.5) <= w:
                    q.dot(x, y, "ice", 3)
                    if 7 <= y < 11:
                        q.dot(x, y, "water", 3 if y == 7 else 2)
                    if y >= 15:
                        q.dot(x, y, "water", (4 if (x + k) % 4 < 2 else 3) if y == 15 else 2 if y < 18 else 1)
        q.outline(("ice", 0))
        for y in range(11, 15):
            q.dot(7 + (y + k) % 2, y, "water", 3 if (y + k) % 4 else 4)
        q.dots([(4, 4), (4, 5), (4, 17)], "white", 3).s(".2.\n222", "orange", 6, 17)
        fr.append(p.blit(q))
    return fr, 4
