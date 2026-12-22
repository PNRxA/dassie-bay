"""The Sunken Garden: fish for the net, shells, relics and the bubble helm."""
import math

from life import fish
from px import Px
from reg import S, fin, it, put


def fishes():
    it("garden_eel", """
        .......2222
        ......2333322
        .....233xw332
        .....23333332
        .....2333222
        .....2332
        .....2332
        ......2332
        .......2332
        .......2332
        ......2332
        ..bb..2332.bb
        .bccc.2332cccb
        bccccccccccccc
        """.replace("2", "1"), "white sand", bevel=False).dots(
        [(8, 5), (7, 6), (8, 8), (9, 9), (9, 11), (8, 12), (7, 3), (10, 4)], "orange", 1)
    p = fish("parrotfish", "123444432", "123444321", "teal", "teal", "pink", tail="round", dorsal=(1, "111111"), anal=(2, "111"), finish=False)
    p.dots([(6, 5), (8, 5), (7, 6), (9, 6), (6, 7), (8, 7), (5, 6), (7, 8), (9, 9), (7, 10)], "teal", 3)
    p.dots([(10, 5), (10, 9), (11, 9), (10, 8)], "pink", 2).dots([(13, 7), (13, 8)], "yellow", 3).dots([(12, 8), (12, 9)], "yellow", 2)
    fin("parrotfish", p)
    p = Px().ell(7.5, 6.5, 6, 5, "ice", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] <= 8}
    for x, y in ((5, 5), (9, 5), (6, 7), (9, 7)):
        p.dots([(x, y), (x + 1, y)], "pink", 2)
    p.dots([(2, 9), (4, 9), (6, 9), (8, 9), (10, 9), (12, 9), (13, 8)], "ice", 1)
    for x, n, d in ((3, 4, 1), (6, 6, -1), (9, 6, 1), (12, 4, -1)):
        for i in range(n):
            p.dot(x + (d if i % 4 in (1, 2) else 0), 9 + i, "pink" if n > 5 else "ice", 3)
    fin("moon_jelly", p)
    it("sea_slug", """
        .........d..d
        .d...d...cd.cd
        cd.d.cd.dcc.cc
        .cdcdccdccc.33
        dccccccdcc333x
        cdccdccc333333
        33333333333333
        .3333333333332
        .222222222222
        c.cc.cc.cc.cc
        """, "purple orange", bevel=False).dots([(4, 9), (7, 10), (10, 9)], "yellow", 2)
    it("cuttlefish", """
        ...cccccc
        .cc333333cc
        c3323323333c
        c333233233333
        c32332333w333.3
        c332332333x33333
        c3233233333322.2
        c33233233322.2..2
        .cc333333c.2.2
        ...cccccc...2
        """.replace("33333\n        c3233", "3333\n        c3233").replace(".2..2", ".2.2"), "brown sand", bevel=False)
    p = S("""
        ......33
        .....3333
        ....333333
        ...33333333
        ..3333333333
        .33.333333.33
        .3..333333..3
        ....333333
        ....333333
        ....3w33w3
        ....333333
        ...3.3..3.3
        ..3..3..3..3
        ..3.3....3.3
        """, "ink", bevel=True)
    p.tint({"ink": "purple"}).light(-1)
    fin("lamp_squid", p.dots([(7, 3), (8, 6), (6, 5), (7, 8), (2, 13), (13, 13), (5, 14), (11, 14)], "yellow", 3).dots([(8, 3), (7, 5), (9, 8), (6, 7)], "yellow", 2))
    it("leafy_dragon", """
        ..c.c..333
        .cdcc.33x33
        ..c..333333333
        ...3333..c.333
        .c.333..cdc
        cdc333...c
        .cc2333.c
        ....2333dc
        .c...2333c
        cdc...333.c
        .cc..2333cdc
        ....2333..c
        .cc233.c
        cdc33.cdc
        """, "yellow grass", bevel=False).dots([(7, 7), (8, 9), (9, 11), (8, 13)], "orange", 2)
    p = Px().ell(7.5, 5, 4.6, 4.6, "ice", 1, 3).ell(7.5, 5.6, 2.2, 2, "pink", flat=3)
    p.dots([(5, 6), (10, 6)], "ink", 0).dots([(5, 5), (10, 5)], "white", 3).dots([(7, 5), (8, 6)], "pink", 2)
    for x, pts in enumerate((((4, 9), (3, 10), (2, 11), (1, 11), (0, 10)), ((5, 10), (5, 11), (4, 12), (3, 13), (3, 14), (4, 15)),
                             ((7, 10), (7, 11), (7, 12), (6, 13), (6, 14)), ((8, 10), (8, 11), (9, 12), (9, 13), (10, 14)),
                             ((10, 10), (10, 11), (11, 12), (12, 13), (12, 14), (11, 15)), ((11, 9), (12, 10), (13, 11), (14, 11), (15, 10)))):
        p.dots(pts, "ice", 2).dots(pts[1:2], "ice", 3).dots(pts[-1:], "pink", 2)
    fin("glass_octopus", p)
    p = it("lullaby_ray", """
        .......33
        ......3333
        ....33w33w33
        ..333333333333
        33333333333333.33
        .33333333333333
        ...3333333333
        .....333333
        ......3333
        .......33
        .......2
        .......2
        ........2
        ........2
        .......2
        """.replace("33333333333333.33", "3333333333333333"), "purple", bevel=True)
    p.dots([(3, 5), (12, 5), (5, 6), (10, 7), (2, 4), (13, 4)], "yellow", 3).dots([(7, 6), (8, 7), (7, 5), (8, 8), (7, 7)], "yellow", 2)
    it("dawn_oarfish", """
        ..........h.h
        ..........bhb.
        .........bb333
        ..bb....bb3x33
        .bbbbb..b33333
        bb333bb.b332
        b33.33bbb33
        b32..3bb333
        332..33333
        32....3332
        33
        .3
        """, "ice red yellow", bevel=False).dots([(3, 9), (7, 9), (11, 8)], "water", 2)


def shells():
    p = Px()
    for i in range(9):
        a = math.radians(i * 40 - 90)
        for r in (3, 4, 5, 6, 6.6):
            p.dot(round(7.5 + r * math.cos(a)), round(7.5 + r * math.sin(a)), "orange", 2 if r > 4.5 else 1)
        for r in (2, 3, 4):
            p.dot(round(7.5 + r * math.cos(a + .2)), round(7.5 + r * math.sin(a + .2)), "orange", 1)
    p.outline().ell(7.5, 7.5, 2.6, 2.6, "red", 2, 3).ell(7.5, 7.5, 1.2, 1.2, "yellow", 2, 3)
    put("sun_star", p.dots([(6, 6), (9, 6), (7, 10)], "orange", 3))
    it("wentletrap", """
        ........3
        .......33
        ......331
        ......1331
        .....33113
        .....13331
        ....333113
        ....113331
        ...3333113
        ...11133331
        ..333331113
        ..133xx3331
        ...33xx311
        ....33333
        """.replace("x", "0"), "white", bevel=False).dots([(6, 5), (8, 7), (5, 9), (10, 9), (5, 11)], "pink", 3)
    p = Px().ell(7.5, 5, 6.4, 4.6, "stone", 1, 3).ell(7.5, 6, 5, 3.2, "purple", flat=3).ell(7, 5.6, 3.6, 1.8, "white", flat=3)
    p.outline()
    q = Px().ell(7.5, 10.4, 6.4, 3.8, "stone", 1, 3).ell(7.5, 9.6, 5.2, 2, "purple", flat=2).ell(7.5, 9.6, 4.4, 1.3, "pink", flat=3)
    p.blit(q.outline()).blit(Px().ell(7.5, 8.4, 1.8, 1.8, "white", 1, 3).outline(("purple", 1)))
    put("pearl_oyster", p.dots([(3, 12), (6, 13), (10, 13)], "stone", 1))


def relics():
    p = Px()
    pic = ["ttttwwtttt", "tttwyywttt", "ttwyooywtt", "ttwyooywtt", "tttwyywttt", "twttwwttwt", "wbwttttwbw", "bbbwwwwbbb", "bbwbbbbwbb", "wbbbwwbbbw"]
    key = dict(t=("teal", 2), w=("white", 2), y=("yellow", 2), o=("orange", 1), b=("water", 1))
    p.rect(2, 2, 12, 12, "stone", 3).rect(2, 13, 12, 1, "stone", 1).rect(13, 2, 1, 12, "stone", 1)
    for j, r in enumerate(pic):
        for i, ch in enumerate(r):
            v = key[ch]
            p.dot(3 + i, 3 + j, v[0], v[1] + (1 if (i * 7 + j * 5) % 6 == 0 else 0))
    for x, y in ((13, 2), (12, 2), (13, 3), (2, 13), (2, 12), (3, 13), (14, 2)):
        p.p.pop((x, y), None)
    fin("mosaic_tile", p)
    p = Px().s(".333.\n3...3\n3...3", "yellow", 5, 0).rect(5, 3, 6, 2, "yellow", 1).line(5, 3, 9, 3, "yellow", 3)
    p.ell(7.5, 8, 4.2, 3.8, "ice", 2, 3).ell(7.5, 8.4, 1.6, 2, "yellow", flat=3)
    for x in (4, 11):
        p.line(x, 5, x, 11, "yellow", 1)
    p.line(3, 8, 12, 8, "yellow", 1).rect(4, 12, 8, 2, "yellow", 1).line(4, 12, 9, 12, "yellow", 2)
    fin("old_dive_lamp", p.dots([(7, 8), (8, 8)], "orange", 2).dots([(5, 13), (10, 12), (4, 11), (10, 4)], "teal", 2).dots([(6, 6)], "white", 3))
    p = Px().rect(4, 2, 8, 6, "yellow", 2).rect(4, 2, 2, 6, "yellow", 3).rect(10, 2, 2, 6, "yellow", 1).rect(5, 8, 6, 1, "yellow", 1).rect(3, 1, 10, 1, "yellow", 3)
    p.rect(7, 9, 2, 3, "yellow", 1).rect(5, 12, 6, 1, "yellow", 2).rect(4, 13, 8, 1, "yellow", 1)
    p.dots([(2, 3), (1, 4), (1, 5), (2, 6), (3, 7), (13, 3), (14, 4), (14, 5), (13, 6), (12, 7)], "yellow", 1)
    p.dots([(6, 4), (6, 5), (7, 5)], "teal", 1).dots([(8, 4), (9, 5), (8, 5)], "water", 1).dots([(7, 3), (8, 3)], "orange", 0)
    fin("founders_cup", p.dots([(5, 7), (11, 3), (9, 12), (4, 13), (10, 7), (8, 10)], "teal", 2))


def helm():
    p = Px().ell(7.5, 6.4, 6, 5.8, "ice", flat=2)
    for (x, y), v in list(p.p.items()):
        p.dot(x, y, "ice", 3 if x + y < 9 else 1 if x + y > 19 else 2)
    p.ell(7.5, 7, 3.6, 3.8, "water", flat=3).dots([(4, 3), (3, 4), (3, 5), (5, 2)], "white", 3).dots([(6, 5), (7, 5), (6, 6)], "water", 4)
    p.rect(2, 11, 12, 2, "yellow", 2).line(2, 11, 9, 11, "yellow", 3).rect(3, 13, 10, 1, "yellow", 1)
    fin("bubble_helm", p.dots([(4, 12), (7, 12), (8, 12), (11, 12)], "wood", 1))


def build():
    fishes(), shells(), relics(), helm()
