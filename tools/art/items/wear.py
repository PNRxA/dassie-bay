"""Wearables, wallpaper rolls, floor samples and `unknown`. Colours match the worn sprites and the tiles."""
import math
import pathlib

from PIL import Image
from palette import c
from px import Px
from reg import I, S, fin, it, put

TILES = pathlib.Path(__file__).resolve().parents[3] / "game" / "assets" / "tiles"


def head():
    it("straw_hat", """
        ....333333
        ...33333333
        ...33333333
        ..3333333333
        ..aaaaaaaaaa
        3333333333333
        33333333333333
        .333333333333
        ...33333333
        """.replace("a", "c").replace("3333333333333\n        33333333333333\n        .333333333333", ".333333333333\n        33333333333333\n        .333333333333"), "sand red").dots([(6, 5), (9, 6), (4, 10), (8, 11), (12, 10), (7, 4)], "sand", 1)
    p = Px().ell(7.5, 6.5, 6, 5.4, "pink", 2, 3).ell(7.5, 9, 4, 4.4, "white", flat=2).ell(7.5, 10, 2.8, 4, "pink", flat=1)
    p.p = {k: v for k, v in p.p.items() if k[1] < 12}
    p.s("22.22\n22222\n22.22", "red", 5, 11).line(3, 11, 5, 12, "white", 2).line(12, 11, 10, 12, "white", 2)
    fin("sun_bonnet", p)
    p = Px().ell(7.5, 5.5, 6, 3, "white", 1, 3).s("22222222222\n22222222222\n.222222222", "water", 2, 8).line(4, 8, 11, 8, "water", 2)
    fin("sailor_cap", p.dots([(7, 9), (8, 9)], "yellow", 2).dots([(12, 10), (13, 11), (12, 12), (13, 12)], "water", 1))
    p = Px().ell(7.5, 5, 6.4, 3.2, "white", 1, 3).rect(2, 8, 12, 2, "water", 1).rect(2, 10, 12, 1, "yellow", 2)
    p.s("111111111111\n.1111111111\n...111111", "ink", 2, 11).s(".3.\n333\n222\n.2", "yellow", 6, 6)
    fin("captain_hat", p)
    p = Px().ell(4.5, 5, 3.4, 3.2, "white", 1, 3).ell(10.5, 5, 3.4, 3.2, "white", 1, 3).ell(7.5, 4, 3.4, 3, "white", 2, 3)
    p.rect(4, 8, 8, 5, "white", 2).rect(4, 8, 2, 5, "white", 3).rect(10, 8, 2, 5, "white", 1).line(4, 11, 11, 11, "white", 0)
    fin("chef_toque", p.dots([(6, 8), (9, 8), (6, 7), (9, 7)], "white", 0))
    p = Px().ell(7.5, 8, 5.6, 5, "yellow", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 10}
    p.rect(1, 10, 14, 2, "yellow", 1).line(1, 10, 14, 10, "yellow", 3).ell(7.5, 6, 2.2, 2.2, "stone", flat=1).ell(7.5, 6, 1.3, 1.3, "ice", 2, 3)
    fin("miner_helmet", p)
    p = Px()
    for i in range(24):
        a = i * math.pi / 12
        p.dots([(7.5 + 5.6 * math.cos(a), 7 + 3.4 * math.sin(a)), (7.5 + 5.6 * math.cos(a), 8 + 3.4 * math.sin(a))], "forest", 1 + i % 2)
    p.outline()
    for x, y, r in ((7.5, 4, "yellow"), (2.6, 8.4, "pink"), (12.4, 8.4, "purple"), (7.5, 11.6, "white")):
        p.blit(Px().ell(x, y, 1.6, 1.6, r, 1, 3).dot(int(x), int(y), "yellow" if r != "yellow" else "orange", 2).outline())
    put("flower_crown", p)
    p = Px()
    for y in range(3, 14):
        w = (y - 2) * .52
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, *(("yellow", 2) if (y * 2 + x) % 7 < 2 else ("teal", 2)))
    p.bevel(["teal"]).ell(7.5, 2, 1.7, 1.7, "pink", 1, 3).rect(1, 13, 14, 1, "teal", 1)
    fin("party_hat", p)
    p = Px().s("""
        ........3333
        ......33333
        .....3333
        ....33333
        ....333333
        ...3333333
        ...33333333
        ..333333333
        ..ccccddccc
        33333ccc333333
        33333333333333
        .333333333333
        """.replace("3", "2"), "purple yellow", 1, 2).bevel(["purple"])
    fin("wizard_hat", p.dots([(8, 7), (6, 9), (10, 8)], "yellow", 3))
    p = Px().ell(7.5, 9, 5.8, 6, "teal", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 9}
    p.rect(1, 9, 14, 3, "teal", 1).line(1, 9, 14, 9, "teal", 2).rect(10, 9, 2, 2, "orange", 2)
    for x in range(2, 14, 3):
        p.dots([(x, 10), (x, 11)], "teal", 2)
    fin("beanie", p)
    p = Px().ell(7.5, 10, 5.4, 6, "red", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 11}
    p.dots([(x, 8 + x % 2) for x in range(2, 14)], "white", 3).rect(1, 11, 14, 3, "white", 2).rect(1, 13, 14, 1, "white", 1).line(1, 11, 13, 11, "white", 3)
    fin("bobble_hat", p.ell(7.5, 2.6, 2.2, 2.2, "white", 1, 3))
    p = Px().rect(4, 2, 8, 9, "ink", 1).rect(4, 2, 2, 9, "ink", 2).rect(10, 2, 2, 9, "ink", 0).rect(4, 9, 8, 2, "red", 2).rect(1, 11, 14, 2, "ink", 1).line(1, 11, 12, 11, "ink", 2)
    fin("top_hat", p)
    p = Px().rect(1, 6, 11, 6, "yellow", 2).rect(2, 7, 4, 4, "ice", 2).rect(7, 7, 4, 4, "ice", 2).dots([(3, 7), (2, 8), (8, 7), (7, 8)], "ice", 3).dots([(6, 11), (6, 7)], "yellow", 1)
    p.line(13, 1, 13, 12, "orange", 2).line(14, 1, 14, 12, "orange", 1).line(11, 13, 13, 13, "orange", 1).dots([(13, 3), (14, 3)], "white", 3)
    fin("snorkel_mask", p)
    p = Px().s("""
        ....2222222
        ...222222222
        ...222222222
        ...222222222
        ...aaaaaaaaa
        .2222222222222
        222222222222222
        .22222222222222
        ....2222222
        """.replace("a", "0"), "wood", 0, 4).bevel()
    fin("explorer_hat", p.dots([(11, 6), (12, 5), (13, 4), (12, 4)], "teal", 3))

    def hood(key, ramp, extra):
        p = Px().ell(7.5, 8.5, 6.2, 6, ramp, 1, 3)
        extra(p)
        p.ell(7.5, 10.5, 3.8, 3.6, "ink", flat=0).ell(7.5, 11, 3, 3, "ink", flat=1)
        p.p = {k: v for k, v in p.p.items() if k[1] < 14}
        fin(key, p)

    def frog(p):
        for x in (4, 11):
            p.ell(x, 3, 2, 2, "grass", 2, 4).dots([(x, 3)], "ink", 0)

    def dino(p):
        for i, (x, y) in enumerate(((7, 0), (4, 1), (11, 1))):
            p.dots([(x, y), (x, y + 1), (x + 1, y + 1), (x + 1, y)][:4], "yellow", 2)
        p.dots([(4, 5), (11, 5)], "ink", 0)

    hood("frog_hood", "grass", frog)
    hood("dino_hood", "jungle", dino)
    I["dino_hood"].dots([(5, 8), (7, 8), (9, 8), (4, 9), (10, 8)], "white", 3)
    p = Px().ell(4.5, 9, 3.4, 4, "orange", 1, 3).ell(10.5, 9, 3.4, 4, "orange", 1, 2).ell(7.5, 9, 3, 4.4, "orange", 1, 3)
    p.s("cc..cc\nc....c\n......\nc.cc.c\n.cccc", "orange yellow", 5, 7)
    fin("pumpkin_hat", p.dots([(7, 4), (8, 4), (8, 3), (8, 2)], "forest", 1).dots([(9, 2), (10, 3), (11, 3)], "forest", 3))
    it("antler_band", """
        3...........3
        3.3.......3.3
        333.......333
        .33.3...3.33
        ..333...333
        ...33...33
        ...33...33
        ..ccccccccc
        .ccccccccccc
        cc.........cc
        cc.........cc
        c...........c
        """, "wood red")
    p = Px().ell(7.5, 9, 6.6, 5, "grass", 2, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 11}
    p.line(7, 5, 7, 10, "grass", 1).dots([(5, 7), (4, 8), (3, 9), (9, 7), (10, 8), (11, 9)], "grass", 1).dots([(8, 3), (9, 2), (8, 2)], "grass", 2)
    fin("leaf_hat", p.dots([(1, 11), (4, 11), (7, 11), (8, 11), (11, 11), (14, 11), (0, 10), (15, 10)], "grass", 1))
    p = Px().rect(2, 9, 12, 4, "yellow", 2).line(2, 9, 13, 9, "yellow", 3).rect(2, 12, 12, 1, "yellow", 1)
    for x, r in ((3.5, "pink"), (7.5, "orange"), (11.5, "pink")):
        p.blit(Px().s(".333\n32323\n32323\n.323\n..2", r, int(x - 2), 4 - (r == "orange")).outline())
    fin("crown_of_shells", p.dots([(4, 11), (11, 11)], "teal", 3).dots([(7, 11), (8, 11)], "white", 3))
    it("bow_red", """
        333.......333
        33333...33333
        333333.333333
        3333333333333
        2333331133333
        2333331133332
        2233333333322
        222333.333222
        22233...33222
        .22.33.33.22
        ....33.33
        ...33...33
        """.replace("3", "2").replace("1", "1"), "red")
    p = Px()
    for i in range(25):
        a = math.pi + i * math.pi / 24
        for r in (5.6, 6.4):
            p.dot(7.5 + r * math.cos(a), 8 + r * math.sin(a), "ink", 1 if r < 6 else 2)
    p.ell(2.4, 10, 1.8, 3, "purple", 1, 3).ell(12.6, 10, 1.8, 3, "purple", 1, 3)
    fin("headphones", p.dots([(4, 9), (4, 10), (4, 11), (11, 9), (11, 10), (11, 11)], "ink", 0))
    p = Px().ell(7, 8, 5.8, 5, "red", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 10}
    p.s("2222222222222\n.22222222222222\n...........222.2\n............2..22", "red", 1, 9).dots([(5, 5), (8, 6), (4, 8), (10, 7), (7, 9), (11, 9)], "white", 3)
    fin("pirate_bandana", p)
    p = Px().s("""
        ......3
        .....333
        ...3333333
        ....33333
        ....33.33
        ...3.....3
        3.33.....33.3
        .333.....333
        3333333333333
        2222222222222
        """, "yellow", 1, 3).dots([(8, 6), (7, 6)], "ice", 2)
    fin("star_tiara", p.dots([(4, 11), (11, 11)], "ice", 2))
    p = Px().ell(7.5, 8.5, 6.6, 5.8, "red", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 11}
    p.ell(7.5, 11, 5.4, 1.4, "sand", flat=2).dots([(6, 11), (8, 11), (10, 11), (4, 11)], "sand", 0)
    fin("mushroom_cap", p.dots([(4, 6), (5, 6), (4, 7), (5, 7), (9, 4), (10, 4), (9, 5), (10, 5), (11, 8), (12, 8), (7, 8)], "white", 3))
    p = Px().ell(7.5, 8.5, 4.8, 4.8, "stone", 1, 4)
    p.p = {k: v for k, v in p.p.items() if k[1] < 10}
    p.rect(2, 10, 12, 2, "wood", 2).rect(7, 4, 2, 9, "stone", 3).dots([(4, 10), (11, 10), (4, 11), (11, 11)], "yellow", 2)
    p.s("3\n33\n33\n332\n.33\n.332\n..33", "sand", 0, 2).blit(Px().s("3\n33\n33\n332\n.33\n.332\n..33", "sand", 0, 2).flip())
    fin("viking_helm", p)


def neck():
    def scarf(key, f):
        p = Px().ell(7.5, 6, 6, 3.4, "red", 1, 3).ell(7.5, 4.8, 3.6, 1.4, "red", flat=0)
        p.rect(9, 8, 4, 6, "red", 2).rect(9, 8, 1, 6, "red", 3).rect(12, 8, 1, 6, "red", 1).dots([(10, 14), (12, 14)], "red", 1)
        for (x, y), v in list(p.p.items()):
            n = f(x, y, v[1])
            if n:
                p.dot(x, y, *n)
        fin(key, p)

    scarf("red_scarf", lambda x, y, t: None)
    scarf("striped_scarf", lambda x, y, t: ("white", max(1, t)) if t and (x + y // 2) % 4 < 2 else ("teal", max(t - 0, 0)))
    rb = ["red", "orange", "yellow", "grass", "water", "purple"]
    scarf("rainbow_scarf", lambda x, y, t: (rb[(x if y < 9 else y + 3) // 2 % 6], t) if t else ("purple", 0))
    p = Px().s("""
        22222222222222
        22222222222222
        .222222222222
        .222222222222
        ..2222222222
        ...22222222
        ....222222
        .....2222
        ......22
        """, "water", 1, 4).bevel()
    fin("blue_bandana", p.dots([(4, 6), (7, 7), (10, 6), (6, 9), (9, 9), (8, 11)], "white", 3))
    p = Px()
    for i in range(12):
        a = math.radians(-30 + i * 240 / 11)
        p.blit(Px().ell(round(7.5 + 5.6 * math.cos(a)), round(5.5 + 6 * math.sin(a)), 1, 1, "white", 1, 3))
    fin("pearl_necklace", p)
    p = Px()
    for i in range(10):
        a = math.radians(-40 + i * 260 / 9)
        r = ("pink", "white", "orange", "red")[i % 4]
        p.blit(Px().ell(7.5 + 5.2 * math.cos(a), 6.5 + 5.6 * math.sin(a), 1.6, 1.6, r, 1, 3).dot(round(7.5 + 5.2 * math.cos(a)), round(6.5 + 5.6 * math.sin(a)), "yellow", 2))
    fin("flower_lei", p)
    it("bow_tie", """
        22........22
        2222....2222
        22222aa22222
        222222222222
        222222222222
        22222aa22222
        2222....2222
        22........22
        """.replace("a", "c"), "purple yellow").dots([(4, 8), (11, 8), (4, 6), (12, 10)], "yellow", 2)
    I["bow_tie"].rect(7, 7, 2, 3, "yellow", 2)
    p = Px()
    ring = [(7.5 + 6 * math.cos(math.radians(a)), 5.5 + 3.2 * math.sin(math.radians(a))) for a in range(0, 360, 8)]
    for x, y in ring:
        p.dots([(x, y), (x, y + 1)], "red", 2 if y > 5 else 1)
    p.outline()
    fin("bell_collar", p.blit(Px().ell(7.5, 11, 2.8, 2.8, "yellow", 1, 3).dots([(7, 12), (8, 12), (7, 13)], "wood", 1).outline()))

    def pendant(key, chain, f):
        p = Px()
        for a in range(0, 185, 8):
            p.dot(7.5 + 5.6 * math.cos(math.radians(a)), 1.5 + 6.6 * math.sin(math.radians(a)), *chain)
        fin(key, f(p.outline()))

    pendant("amber_pendant", ("wood", 2), lambda p: p.blit(Px().ell(7.5, 10.5, 2.8, 3.4, "orange", 1, 3).dot(8, 11, "red", 0).outline()))
    pendant("star_pendant", ("white", 1), lambda p: p.blit(Px().s("...3\n...3\n..333\n3333333\n.33333\n..333\n.33.33\n.3...3", "yellow", 4, 7).bevel().outline()))
    pendant("shell_choker", ("teal", 2), lambda p: p.blit(Px().s("..222\n.23232\n2323232\n2323232\n.23232\n..222", "pink", 4, 7).bevel().outline()))
    p = Px().ell(7.5, 8, 6.6, 4.4, "white", flat=2)
    for i in range(16):
        a = i * math.pi / 8
        p.ell(7.5 + 5.8 * math.cos(a), 8 + 3.8 * math.sin(a), 1.2, 1.2, "white", flat=3 if i % 2 else 1)
    fin("lace_ruff", p.ell(7.5, 7.4, 3, 1.6, "ink", flat=1))


def back():
    it("explorer_pack", """
        ...bbb.bbb
        ..aaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .22222222222
        .22222222222
        .22cc222cc22
        222cc222cc222
        2222222222222
        2223333333222
        2223333333222
        2223333333222
        .22222222222
        """.replace("aa", "ff").replace("a", "f").replace("b", "0").replace("f", "h"), "wood yellow red")
    def cape(key, ramp, f=None, trim=None, wave=0):
        p = Px()
        for y in range(2, 14):
            w = 3 + (y - 2) * .36
            for x in range(16):
                if abs(x - 7.5) <= w:
                    p.dot(x, y, ramp, 3 if x < 5 and y > 3 else 1 if x > 10 or (x == 7 and y > 5) else 2)
        p.line(4, 2, 11, 2, "yellow", 2).dots([(7, 3), (8, 3)], "yellow", 3)
        for (x, y) in list(p.p):
            if trim and y >= 12:
                p.dot(x, y, trim[0], trim[1] - (x % 3 == 0))
            if wave and y == 13 and x % 3 == 0:
                p.dot(x, y, None, 0)
        if f:
            f(p)
        fin(key, p)

    cape("red_cape", "red")
    cape("leaf_cape", "grass", lambda p: p.dots([(5, 5), (8, 6), (6, 9), (10, 8), (4, 11), (9, 11)], "grass", 4).dots([(5, 6), (8, 7), (6, 10), (10, 9), (9, 12)], "grass", 1), None, 1)
    cape("star_cloak", "purple", lambda p: p.light(-1, lambda x, y: 3 < y < 12).dots([(5, 6), (9, 5), (7, 9), (11, 10), (4, 10)], "yellow", 3), ("yellow", 2))
    cape("royal_cloak", "purple", lambda p: p.dots([(4, 12), (7, 13), (10, 12), (12, 13)], "ink", 0).rect(4, 2, 8, 2, "white", 3).dots([(5, 3), (9, 2)], "ink", 0), ("white", 3))
    p = S("""
        .2.....
        222...x
        2222..x
        22222.x
        222222x
        .22222x
        ..2222x
        ..cc22x
        .cccc2x
        .cccc.x
        ..cc..x
        """, "orange purple", 2)
    put("butterfly_wings", p.dots([(4, 5), (11, 5), (3, 4), (12, 4)], "yellow", 3))
    it("tiny_wings", """
        33.........33
        3333.....3333
        33333...33333
        333333.333333
        233333.333332
        .23333.33332
        ..2333.3332
        ...233.332
        """, "white")
    p = Px().ell(7.5, 8, 6, 5.6, "grass", 1, 3)
    for a, b, d, e in ((5, 5, 10, 5), (10, 5, 12, 8), (12, 8, 10, 11), (10, 11, 5, 11), (5, 11, 3, 8), (3, 8, 5, 5), (5, 5, 4, 3), (10, 5, 11, 3), (12, 8, 14, 8), (3, 8, 1, 8), (5, 11, 4, 13), (10, 11, 11, 13)):
        p.line(a, b, d, e, "grass", 0)
    fin("turtle_shell", p)
    p = Px().s("cdcdcdcdcdcd\ndcdcdcdcdcdc\ncdcdcdcdcdcd", "wood red", 2, 6)
    p.p = {k: (("red", 2, 255) if v[1] == 2 else ("white", 3, 255)) for k, v in p.p.items()}
    p.s("333333333333\n232323232323\n323232323232\n.2323232323\n.1111111111", "wood", 2, 9)
    for a in range(180, 361, 10):
        p.dot(7.5 + 4.4 * math.cos(math.radians(a)), 6 + 4.4 * math.sin(math.radians(a)), "wood", 2)
    fin("picnic_basket", p)
    p = Px().ell(7.5, 5.4, 4.6, 5, "red", 1, 3).dots([(5, 3), (5, 4)], "white", 3).dots([(7, 11), (8, 11)], "red", 1)
    p.outline()
    put("balloon", p.dots([(8, 12), (7, 13), (8, 14), (9, 15)], "ink", 2))
    p = Px()
    for y in range(16):
        for x in range(16):
            u, v = (x - y) * .707, (x + y - 15) * .707  # along and across the board
            if (u / 9) ** 2 + (v / 2.9) ** 2 <= 1:
                stripe = abs(v) < .6
                p.dot(x, y, *(("white", 3) if stripe else ("orange", 2) if 3 < abs(u) < 4.6 else ("teal", 3 if v < -1 else 1 if v > 1.7 else 2)))
    fin("surfboard", p)
    p = Px().ell(5, 10.5, 3.8, 3.6, "wood", 1, 3).ell(8, 7.6, 2.6, 2.4, "wood", 2, 3).ell(6, 9.6, 1.2, 1.2, "ink", flat=0)
    fin("guitar_back", p.line(9, 6, 13, 2, "brown", 1, 2).dots([(13, 1), (15, 2), (14, 4)], "yellow", 2).line(5, 11, 12, 3, "white", 1).dots([(4, 12), (3, 11), (5, 13)], "brown", 0))


def surfaces():
    src = {"floor": {}, "wall": {}}
    for f in sorted((TILES / "wallpaper").glob("wall_*.png")):
        src["wall"][f.stem] = Image.open(f).convert("RGBA")
    for f in sorted((TILES / "flooring").glob("floor_*.png")):
        src["floor"][f.stem] = Image.open(f).convert("RGBA")
    dark = c("wood", 0)

    def busiest(t, w, h, y0, y1):
        """Window whose middle shows the most pattern: distance from the commonest colour, weighted to the centre."""
        base = max(t.getcolors(9999))[1]
        d = {(x, y): sum(abs(a - b) for a, b in zip(t.getpixel((x, y)), base)) for x in range(32) for y in range(32)}

        def score(o):
            return sum(d[(o[0] + x) % 32, o[1] + y] * (1 if 2 <= x < w - 2 and 1 <= y < h - 1 else -1.2) for x in range(w) for y in range(h))
        return max(((x, y) for y in range(y0, y1 - h + 1) for x in range(32)), key=lambda o: (round(score(o)), -o[0], -o[1]))

    plain = {"wall_brick", "wall_stone", "wall_wood", "wall_plain", "wall_stripe"}
    for k, t in src["wall"].items():  # a sheet of paper hanging from its roll
        im = Image.new("RGBA", (16, 16))
        ox, oy = (4, 9) if k in plain else busiest(t, 12, 10, 4, 28)
        oy -= 5
        for y in range(4, 15):
            for x in range(2, 14):
                im.putpixel((x, y), t.getpixel(((x + ox) % 32, (y + oy) % 32)))
        for y in range(1, 4):  # the roll: same paper, lit and shaded
            for x in range(1, 15):
                q = t.getpixel(((x + ox) % 32, 14))
                f = (1.12, 1, .8)[y - 1]
                im.putpixel((x, y), tuple(min(255, round(v * f)) for v in q[:3]) + (255,))
        for y in (1, 2, 3):
            im.putpixel((1, y), c("sand", 3 if y < 3 else 1))
            im.putpixel((14, y), c("sand", 2 if y < 3 else 0))
        for x in range(2, 14):
            q = im.getpixel((x, 4))
            im.putpixel((x, 4), tuple(round(v * .82) for v in q[:3]) + (255,))
        I[k] = rim(im, dark)
    for k, t in src["floor"].items():  # a square sample seen at an angle, with a wooden edge
        im = Image.new("RGBA", (16, 16))
        ox, oy = busiest(t, 14, 9, 0, 32) if "carpet" in k else {"floor_fern": (22, 0), "floor_shellstone": (3, 8)}.get(k, (9, 0))
        sq = 1 if "carpet" in k else 16 / 9
        for y in range(9):
            for x in range(14):
                sx = 1 + x
                if y == 0 and x in (0, 13):
                    continue
                im.putpixel((sx, 3 + y), t.getpixel(((x + ox) % 32, int(y * sq + oy) % 32)))
        for x in range(1, 15):
            q = im.getpixel((x, 11))
            im.putpixel((x, 12), tuple(round(v * .72) for v in q[:3]) + (255,))
            im.putpixel((x, 13), tuple(round(v * .58) for v in q[:3]) + (255,))
        I[k] = rim(im, dark)


def rim(im, col):
    o = im.copy()
    for y in range(16):
        for x in range(16):
            if im.getpixel((x, y))[3] == 0 and any(0 <= x + a < 16 and 0 <= y + b < 16 and im.getpixel((x + a, y + b))[3]
                                                   for a, b in ((0, 1), (1, 0), (-1, 0), (0, -1))):
                o.putpixel((x, y), col)
    return o


def build():
    head(), neck(), back(), surfaces()
    p = Px().ell(7.5, 8, 6, 6, "ink", flat=2).ell(7, 7.4, 5, 5, "ink", flat=3)
    fin("unknown", p.s(".wwww\nww..ww\n....ww\n...ww\n..ww\n.\n..ww\n..ww", "ink", 5, 4))
