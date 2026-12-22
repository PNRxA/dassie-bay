"""Fossils, relics, eggs and quest items."""
import math
from px import Px
from reg import I, S, fin, it, put
from ui import spiral

BONE = "sand"
FLAT = """sauropod_skull sauropod_spine sauropod_tail rex_skull rex_ribs rex_tail trike_skull trike_body trike_tail ptero_skull
ptero_wing plesio_skull plesio_flipper plesio_body giant_hyrax_skull giant_hyrax_body ancient_seal_skull ancient_seal_body""".split()


def slab(ramp="stone", over=None, oramp=None):
    p = Px().s("""
        ..333333333
        .33333333333
        3333333333333
        3333333333333
        3333333333333
        3333333333333
        3333333333333
        3333333333333
        3333333333333
        3333333333332
        .33333333333
        ...33333333
        """, ramp, 1, 2).light(-1).bevel()
    if over:
        p.s(over, oramp or ramp, 1, 2)
    return p


def fossils():
    p = Px().ell(7.5, 7.5, 6, 6, "wood", 2, 4)
    fin("ammonite", p.dots(spiral(), "wood", 1).dots([(13, 9), (12, 11), (10, 13), (3, 11), (2, 8), (3, 4), (6, 2), (10, 2), (13, 5)], "wood", 1))
    it("trilobite", """
        ....2222
        ..22222222
        .2222222222
        22xx2222xx22
        2222222222222
        .00011110000
        22233332222
        .0011110000
        22233332222
        .0011110000
        .2223333222
        ..00111100
        ...222222
        ....2222
        """.replace("2222222222222", "222222222222").replace("22233332222", "222233332222").replace(".0011110000", ".0000110000").replace(".00011110000", ".0000110000").replace(".2223333222", ".2222332222"), "stone", bevel=False)
    fin("fern_imprint", slab("stone", """
        .
        .........2
        ........2
        ....2..2.2
        .....22.2
        ..2...22
        ...2.2..2
        ....22.2
        ...2..2
        ..2.22
        """.replace("2", "b"), "stone jungle"))
    p = Px().ell(7.5, 8, 5, 5.8, "orange", 1, 3)
    p.s("..0...0\n0..0.0..0\n.0..0..0\n..00000\n...000\n..0.0.0\n.0..0..0\n0...0", "red", 3, 4)
    fin("amber_mosquito", p.dots([(5, 3), (6, 3), (4, 5)], "yellow", 3))
    it("shark_tooth", """
        .111.111
        1111111111
        1111111111
        .33333333
        .33333332
        .33333332
        ..333332
        ..333322
        ..333322
        ...3332
        ...3322
        ....32
        ....3
        """, "sand", bevel=False).light(-1, lambda x, y: x > 9 and y > 5)
    it("raptor_claw", """
        ....1111
        ..11111111
        .1111111111
        .11333333311
        ..3333333333
        ...333..33333
        ..........3333
        ...........333
        ...........332
        ...........32
        ..........33
        ..........3
        .........3
        """, "sand", bevel=False).tint({"sand": "brown"}).light(1)
    p = Px().ell(7.5, 8, 4.8, 5.8, "sand", 1, 3)
    p.s(".....0\n....0\n...000\n0.0...0.0\n.0.....0", "wood", 4, 5).dots([(5, 4), (10, 10), (6, 12), (9, 12)], "sand", 0)
    fin("dino_egg_fossil", p)
    fin("footprint_slab", slab("sand", """
        .
        ......0
        ..0..000..0
        ..00.000.00
        ...0.000.0
        ...0000000
        ....00000
        ....00000
        .....000
        .....000
        """))
    fin("leaf_fossil", slab("basalt", """
        .
        ......d
        .....ded
        ....ddedd
        ...ddddedd
        ...deddeded
        ...ddededdd
        ....ddeddd
        .....ded
        ......e
        ......e
        """, "basalt orange"))
    # skulls: side views facing right unless noted
    it("sauropod_skull", """
        ...3333
        ..333333
        .33333333
        .330033333
        3300003333333
        33300333333333
        .33333333003333
        ..3333333333333
        ...333333333333
        ...33.w.w.w.w
        ..333333333333
        ...33333333
        """, BONE)
    it("sauropod_spine", """
        ..3...3...3
        ..3...3...3
        .33..33..33
        .333.333.333
        3333333333333
        3333333333333
        .333.333.333
        ..2...2...2
        ..2...2...2
        ...2...2...2
        """, BONE)
    it("sauropod_tail", """
        .33
        3333.33
        3333333
        .333333333
        .22333333333
        ..2.2333333333
        ......2.233333
        .........2.2333
        ............2333
        """.replace("22", "33"), BONE)
    I["sauropod_tail"].dots([(4, 6), (7, 7), (10, 8), (12, 10), (4, 8), (7, 9)], "sand", 0)
    it("rex_skull", """
        .3333333333
        333333333333
        3333003333333
        33300003333003
        33300003333333
        33333333333333
        .3333333333333
        .333w0w0w0w0w
        .33300000000
        .3330w0w0w0w
        ..33333333333
        ...333333333
        """, BONE)
    it("rex_ribs", """
        .3.3.3.3.3.3
        3333333333333
        3333333333333
        .3..3..3..3
        33..3..3..33
        3..33..33..3
        3..3....3..3
        3..3....3..3
        33.33..33.33
        .3..3..3..3
        ..3......3
        """, BONE, bevel=False)
    it("rex_tail", """
        ............33
        ...........33
        .3.......333
        ..3.3..3333
        .333.33333
        3333333332
        333333332
        33333332.2
        .3333.2
        ..2.2
        ...2
        """, BONE)
    it("trike_skull", """
        ...........3
        3.........33
        33.......333
        .33..3...33
        .3333.333333
        33333333333333
        333333333003333
        333333333003333
        .33333333333333
        3.3333333333333
        333333333333.33
        .33333333333
        ...33333
        """, BONE)
    it("trike_body", """
        ....3.3.3.3
        ..33333333333
        .3333333333333
        333.3.3.3.3333
        33..3.3.3.3.33
        33..3.3.3.3.33
        33..3.3.3.3.33
        333..3.3.3..33
        .33.........33
        .33.........33
        .333........333
        """, BONE, bevel=False)
    it("trike_tail", """
        .......33
        ....33.333.33
        .....33333333
        ......33333
        ..33.33333
        ...333333.33
        ....33333333
        ....3333
        ...3333.3
        ...333333
        ..333
        ..33
        .33
        .3
        """, BONE).dots([(8, 5), (7, 8), (6, 10)], "sand", 0)
    it("ptero_skull", """
        33
        3333
        .33333
        ..3333333
        ...33300333
        ...333003333333
        ..3333333333333
        ..33333.
        ...33333333333
        ....333333333
        """, BONE)
    it("ptero_wing", """
        ............33
        ..........333
        ........333.3
        ......333..3
        ....333...3
        ..333....3
        .333....33
        333....33
        3.3...33
        33...33
        .3
        """, BONE, bevel=False)
    it("plesio_skull", """
        ...33333
        .333333333
        333003333333
        3300003333333
        33300333333333
        3333333333w0w0
        .33330w0w0w0.w
        .33300w0w0w0w
        ..33333333333
        ....3333333
        """, BONE)
    it("plesio_flipper", """
        .33
        3333
        3333
        .3333
        .33333
        ..33.33.33
        ..33.33.33.33
        ...33.33.33.3
        ....33.33.33
        ......3.33.33
        .........3..3
        """, BONE)
    it("plesio_body", """
        ...........33
        ..........33
        .........33
        .33333333333
        333333333333
        33.3.3.3.33
        .3.3.3.3.3
        .3.3.3.3.3
        ..3.3.3.33
        .33.....33
        33.......33
        """, BONE, bevel=False)
    it("giant_hyrax_skull", """
        ....33333
        ..333333333
        .33333333333
        3333333003333
        3333330000333
        33333330033333
        333333333333003
        .33333333333333
        ..3333333333333
        ...333330..www
        ..3333330..0ww
        ..33333333333w
        ...333333333
        """, BONE)
    it("giant_hyrax_body", """
        .33333333333
        3333333333333
        3333333333333
        3303030303333
        3303030303033
        3303030303033
        3303030303033
        3333030303333
        .33.......333
        .33........33
        333.......333
        """, BONE)
    it("ancient_seal_skull", """
        .....33333
        ...333333333
        ..33333333333
        ..3300333003
        ..3000333000
        ..3300333003
        ..33333033333
        ...333300333
        ...w3333333w
        ...w.3w3w3.w
        .....w.w.w
        """, "white", bevel=True).tint({"white": "sand"}).dots([(5, 7), (10, 7)], "ink", 0)
    it("ancient_seal_body", """
        .............3
        ............33
        .33.......333
        3333333333333
        .33333333333.3
        ..3.3.3.3.3..33
        ..3.3.3.3
        .33.3.3
        333
        3.3.3
        ...3
        """, BONE, bevel=False)
    it("coprolite", """
        ......2
        .....222
        ....2222
        ...222222
        ..00222222
        ..22222222
        .2222222200
        .0022222222
        222222222222
        222222222222
        .2222222222
        """, "brown").dots([(6, 10), (9, 12), (10, 8)], "brown", 3)


    for k in FLAT:
        I[k].under("sand")


def relics():
    it("clay_pot", """
        ....222222
        ....111111
        .....2222
        ...22222222
        ..2222222222
        .222222222222
        .a.aa.aa.aa.a
        .222222222222
        .222222222222
        ..2222222222
        ...22222222
        ....222222
        """.replace(".a.aa.aa.aa.a", ".a2aa2aa2aa2a").replace("a2aa2aa2aa2a", "a2aa2aa2aa2"), "orange brown")
    it("bronze_bell", """
        .....22
        ....2..2
        .....22
        ....2222
        ...222222
        ...222222
        ..22222222
        ..22222222
        ..22222222
        .1111111111
        222222222222
        .....00
        .....11
        """, "yellow").tint({"yellow": "yellow"}).dots([(4, 9), (11, 11), (5, 7), (10, 8)], "teal", 2)
    p = Px().ell(7.5, 8, 6, 6, "yellow", 0, 2).ell(7.5, 8, 4.4, 4.4, "sand", 3, 3)
    p.line(8, 8, 10, 5, "red", 2).line(7, 8, 5, 11, "water", 1).dots([(10, 4), (7, 7), (8, 8)], "red", 1)
    p.dots([(7, 4), (8, 4), (7, 12), (8, 12), (4, 8), (11, 8)], "wood", 1).dots([(7, 1), (8, 1), (7, 0), (8, 0)], "yellow", 1)
    fin("old_compass", p)
    p = Px()
    for a in range(0, 360, 6):
        for r in (3.6, 4.4):
            p.dot(8 + r * math.cos(math.radians(a)), 8 + r * math.sin(math.radians(a)), "wood", 3 if a > 150 else 2)
    for a in range(0, 360, 45):
        for r in (1, 2, 3, 5, 6):
            p.dot(8 + r * 1.05 * math.cos(math.radians(a)), 8 + r * 1.05 * math.sin(math.radians(a)), "wood", 4 if r > 4 else 1)
    fin("ship_wheel", p.ell(8, 8, 1, 1, "yellow", 1, 2))
    it("stone_tablet", """
        ...333333
        ..33333333
        .3333333333
        .3aa3a3aa33
        .3333333333
        .33a3aa3a33
        .3333333333
        .3aa3a33a33
        .3333333333
        .33aaa3aa33
        .333333333
        .33333333
        .333.333
        """.replace("a", "0"), "stone")
    it("golden_mask", """
        2.........2
        22.2222222.22
        .22222222222
        .22222222222
        .2x0x222x0x2
        .22xx222xx22
        .22222222222
        .222220222222
        ..222000222
        ..222222222
        ..22x000x22
        ...22xxx22
        ....22222
        .....222
        """.replace(".222220222222", ".22222022222"), "yellow").dots([(8, 3), (7, 3)], "red", 2)
    p = Px()
    for i in range(13):
        a = math.radians(-20 + i * 220 / 12)
        x, y = 7.5 + 5.4 * math.cos(a), 5.5 + 6 * math.sin(a)
        p.ell(round(x), round(y), .9, .9, "white", 0, 3).dot(round(x), round(y), "white", 3)
    p.ell(7.5, 12, 1.8, 1.8, "ice", 1, 3)
    fin("pearl_necklace_old", p)
    it("music_box", """
        .....333333333
        ....3bbbbbbb33
        ....3bbccbb33
        ...3bbbcbbb3
        ...333333333
        3333333333333
        3333333333333
        22c222c222c22.dd
        2222222222222dd
        22c222c222c22
        2222222222222
        1111111111111
        """.replace("c", "h").replace("b", "a").replace("d", "h"), "wood red yellow", bevel=False)
    p = Px().s("""
        2..............
        3333333333333
        3333333333333
        aaaaaaaaaaaaa
        aabaaaaacaaaa
        abdbaaaaaaaba
        aabaaacaaabdb
        aaaaacdcaaaba
        acaaaacaaaaaa
        aaaaaaaaacaaa
        3333333333333
        3333333333333
        """.replace("2..............\n", ".\n").replace("b", "k").replace("c", "k").replace("d", "n"), "sand water ice yellow", 1, 1)
    p.line(3, 6, 7, 9, "ice", 1).line(7, 9, 12, 7, "ice", 1).dots([(3, 6), (7, 9), (12, 7)], "yellow", 3)
    fin("star_chart", p)
    it("ancient_whistle", """
        ...........33
        .........3333
        .......33333
        ..33333333
        .333333x3
        33333333
        333x3333
        33333333
        .333333
        ..3333
        """, "teal").dots([(13, 3), (14, 2), (14, 4)], "yellow", 2)
    it("porcelain_seal", """
        ...333
        ..33333
        .3x33x33
        .333x333
        ..aaaaa
        ..333333
        ..3333333
        .333aa33333
        .33a33a33333..3
        3.33aa3333333333
        ..33333333333..3
        """.replace("a", "b"), "white water")
    it("sunken_crown", """
        ......2
        2....222....2
        2.....2.....2
        22..22222..22
        2222222222222
        2222222222222
        2222222222222
        1c111d111c111
        1111111111111
        2222222222222
        """.replace("c", "c").replace("d", "h"), "yellow red teal").dots([(3, 12), (4, 12), (4, 11), (12, 6), (12, 5)], "teal", 2)


def eggs():
    def egg(key, ramp, lo=1, hi=None):
        p, p2 = Px(), Px().ell(7.5, 8.4, 6, 7, ramp, lo, hi)
        for y in range(2, 15):
            w = [1.6, 2.6, 3.6, 3.6, 4.6, 4.6, 4.6, 4.6, 4.6, 4.6, 3.6, 2.6, 1.6][y - 2]
            for x in range(16):
                if abs(x - 7.5) <= w and (x, y) in p2.p:
                    p.p[x, y] = p2.p[x, y]
        return p

    fin("speckled_egg", egg("speckled_egg", "white").dots([(5, 5), (8, 4), (10, 7), (6, 8), (4, 10), (8, 11), (11, 10), (7, 13), (9, 8)], "wood", 2).dots([(6, 5), (9, 11), (10, 8)], "wood", 2))
    p = egg("m", "grass").dots([(4, 9), (5, 10), (6, 9), (7, 10), (8, 10), (9, 9), (10, 10), (11, 9)], "jungle", 1)
    for (x, y), v in list(p.p.items()):
        if y > 10:
            p.dot(x, y, "forest", v[1])
    fin("mossy_egg", p.dots([(6, 6), (9, 5)], "white", 3).dots([(8, 7)], "yellow", 2))
    p = egg("f", "ice")
    fin("frosty_egg", p.s("...3\n.3.3.3\n..333\n3333333\n..333\n.3.3.3\n...3", "white", 5, 5))
    p = egg("e", "basalt", 0, 2)
    p.line(7, 2, 5, 6, "orange", 2).line(5, 6, 8, 9, "orange", 3).line(8, 9, 6, 13, "orange", 2).line(8, 9, 11, 7, "orange", 2).line(5, 6, 3, 8, "orange", 1).line(10, 11, 9, 13, "orange", 1)
    fin("ember_egg", p)
    p = egg("s", "purple", 0, 2)
    fin("starry_egg", p.s("..3\n.333\n..3", "yellow", 6, 6).dots([(6, 4), (10, 5), (4, 9), (10, 10), (7, 12), (11, 8), (5, 11)], "yellow", 3))
    p = egg("d", "sand", 0, 3)
    for y in (5, 9, 12):
        for x in range(16):
            if (x, y + (x // 2) % 2) in p.p:
                p.dot(x, y + (x // 2) % 2, "wood", 3)
    fin("sandy_egg", p)
    p = egg("c", "red", 1, 3)
    for cx, cy in ((6, 5), (10, 8), (5, 10), (9, 12)):
        p.dots([(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)], "white", 3)
    fin("coral_egg", p)
    p = egg("g", "yellow", 1, 3).dots([(5, 9), (7, 9), (9, 9), (6, 10), (8, 10), (10, 10), (4, 10), (11, 9)], "orange", 1)
    fin("golden_egg", p.dots([(13, 2), (13, 3), (13, 4), (12, 3), (14, 3), (2, 12), (1, 12), (3, 12), (2, 11), (2, 13)], "yellow", 3))


def quest():
    p = Px().ell(7.5, 8, 6, 6, "ice", flat=1)
    for r, t in ((5.2, 2), (3.9, 1), (3.2, 3), (1.8, 2), (1.1, 3)):
        p.ell(7.5, 8, r, r, "ice", flat=t)
    p.ell(5, 5, 1, 1, "white", flat=3)
    q = Px().rect(1, 1, 2, 14, "yellow", 1).rect(13, 1, 2, 14, "yellow", 0).rect(1, 1, 14, 1, "yellow", 2).rect(1, 14, 14, 1, "yellow", 0)
    fin("old_lighthouse_lens", q.blit(p))
    p = I_paper()
    for y in (4, 8, 12):
        p.line(3, y, 12, y, "stone", 2)
    p.dots([(4, 5), (5, 5), (8, 4), (9, 4), (4, 9), (5, 9), (10, 8), (11, 8), (7, 12), (8, 12)], "ink", 0)
    p.dots([(5, 4), (5, 3), (9, 3), (9, 2), (5, 8), (5, 7), (11, 7), (11, 6), (8, 11), (8, 10)], "ink", 0)
    fin("choir_sheet_music", p)
    it("lost_teddy", """
        .22....22
        2222222222
        .22222222
        .2x2222x2
        .22333322
        .2233x322
        ..222222
        .2aaaaaa2
        222233222
        2222332222
        .222332222
        ..222222
        .222..222
        .222..222
        """.replace("222233222\n", "2222332222\n"), "wood red")
    p = Px().rect(1, 4, 14, 9, "white", 2).line(1, 4, 7, 9, "white", 0).line(14, 4, 8, 9, "white", 0).line(1, 12, 5, 8, "white", 1).line(14, 12, 10, 8, "white", 1)
    fin("sealed_letter", p.ell(7.5, 9, 2, 2, "red", 1, 3).dot(7, 9, "red", 0))
    it("expedition_map", """
        33333333333333
        33333333333333
        .33b333333ccc
        .33bb33333ccc
        .333bb33333h3
        .3f33b33333h3
        .33f33bb3333
        .333f333b333
        .3r3r3333333
        .33r33333333
        .3r3r3333333
        33333333333333
        22222222222222
        """, "sand water grass wood red")
    it("ancient_key", """
        ...2222
        ..22..22
        ..2.aa.2
        ..2.aa.2
        ..22..22
        ...2222
        ....22
        ....22
        ....22
        ....22222
        ....22.2
        ....22222
        ....2222
        """.replace("a", "c"), "yellow teal")
    it("pterry_goggles", """
        22..........22
        .2222222222222
        ..aaaa..aaaa
        .abbbba.abbbba
        .abwbbaaabwbba
        .awbbbaaawbbba
        .abbbca.abbbca
        ..aaaa..aaaa
        """.replace("a", "g").replace("b", "d").replace("c", "c"), "wood ice yellow", bevel=False)
    it("flop_medal", """
        .22aaa22
        .222aa22
        ..22a22
        ..222a2
        ...333
        ..kkkkk
        .kklllkk
        kkl3l3lkk
        kklllllkk
        kkl333lkk
        .kklllkk
        ..kkkkk
        """.replace("3l3", "xlx").replace("l333l", "lxxxl").replace("...333", "...kkk").replace("a", "e").replace("k", "l").replace("l", "l"), "red ice yellow yellow")
    p = Px().rect(2, 1, 12, 13, "wood", 3).rect(3, 2, 10, 11, "wood", 1).rect(4, 3, 8, 9, "sand", 2)
    p.ell(7.5, 8, 2.8, 2.6, "brown", 2, 3).dots([(5, 5), (6, 5), (9, 5), (10, 5)], "brown", 2).dots([(6, 8), (9, 8)], "ink", 0).dots([(7, 9), (8, 9)], "brown", 1).rect(5, 11, 6, 1, "purple", 2).dots([(6, 7), (9, 7)], "white", 1)
    fin("granny_photo", p.bevel(["wood"]))
    p = Px().rect(2, 1, 11, 13, "water", 1).rect(2, 1, 2, 13, "water", 0).rect(13, 2, 1, 12, "white", 1).rect(3, 14, 10, 1, "white", 1)
    p.rect(6, 3, 5, 3, "sand", 2).s("...3\n..3.3\n...3\n.33333\n3..3..3\n33.3.33\n.33333", "yellow", 5, 7)
    fin("bristle_logbook", p.light(-1, lambda x, y: y > 6))

    def pearl(key, ramp, extra):
        p = Px().ell(7.5, 7.5, 5, 5, ramp, 1, 3).dots([(5, 5), (6, 5), (5, 6)], "white", 3)
        p.outline()
        extra(p)
        put(key, p)

    pearl("tide_pearl", "teal", lambda p: p.s("44.........44\n34344.4.44343\n.33344444333\n...3333333", "water", 1, 11).dots([(6, 8), (7, 7), (8, 8), (9, 7), (10, 8)], "teal", 1))
    pearl("sun_pearl", "yellow", lambda p: p.dots([(7, 0), (8, 0), (7, 15), (8, 15), (0, 7), (0, 8), (15, 7), (15, 8), (2, 2), (13, 2), (2, 13), (13, 13), (7, 1), (8, 1), (1, 7), (1, 8), (14, 7), (14, 8), (7, 14), (8, 14)], "orange", 2))
    pearl("ember_pearl", "red", lambda p: p.s("......3\n..3...33\n..33..33..3\n.332.3223.33\n.32.......23\n32.........23\n32.........23", "orange", 1, 0).dots([(6, 9), (7, 8), (8, 9), (9, 8), (8, 7), (9, 10)], "orange", 3))
    pearl("frost_pearl", "ice", lambda p: p.dots([(7, 0), (7, 1), (6, 1), (8, 1), (1, 4), (2, 4), (1, 5), (14, 4), (13, 4), (14, 5), (1, 11), (2, 11), (1, 10), (14, 11), (13, 11), (14, 10), (7, 14), (7, 15), (6, 14), (8, 14)], "water", 3).s("..1..\n1.1.1\n.111.\n1.1.1\n..1..", "ice", 5, 6))


def I_paper():
    return Px().s("\n".join(["3333333333332"] * 13), "white", 1, 1)


def build():
    fossils(), relics(), eggs(), quest()
