"""Resources, minerals, forage, fruit and shells."""
import math
from px import Px
from reg import I, S, fin, it, put


def ball(rx, ry, ramp, cy=None, cx=7.5, lo=1, hi=None):
    return Px().ell(cx, 8 if cy is None else cy, rx, ry, ramp, lo, hi)


def log(ramp, end):
    p = Px()
    for i in range(9):  # body, going up and right
        for j in range(5):
            p.dot(5 + i, 9 - i // 2 + j, ramp, [3, 3, 2, 2, 1][j])
    p.dots([(8, 9), (9, 9), (11, 10), (12, 8), (7, 11), (13, 7)], ramp, 1)
    p.ell(4, 10.5, 2.3, 3, end, flat=3).dots([(4, 10), (4, 11)], end, 2)
    p.dots([(3, 9), (4, 8), (5, 9), (5, 10), (5, 11), (5, 12), (4, 13), (3, 12)], end, 2)
    p.dots([(4, 10)], end, 1)
    return p


def ore(ramp, tone=2):
    p = Px().s("""
        ....3333
        ..33333322
        .3333322222
        333332222222
        333322222222
        3333222222211
        3322222222111
        .222222222111
        ..2222111111
        """, "stone", 1, 4)
    p.bevel()
    for x, y in ((4, 7), (8, 6), (6, 10), (10, 9), (11, 11), (3, 10)):
        p.dot(x, y, ramp, tone + 1).dot(x + 1, y, ramp, tone).dot(x, y + 1, ramp, tone - 1).dot(x + 1, y + 1, ramp, tone - 1)
    return p


def bar(ramp, lo=0):
    return Px().s("""
        ....444444444
        ...4333333332
        ..43333333322
        .433333333222
        4444444443222
        3333333333221
        3322222233221
        3322222233211
        3333333333211
        22222222221
        """, ramp, 1, 3).light(lo)


def resources():
    fin("wood", log("wood", "sand"))
    p = Px().blit(log("brown", "orange").shift(1, -3).outline()).blit(log("brown", "orange").shift(-1, 2).outline())
    put("hardwood", p)
    it("palm_wood", """
        .....bbbb
        ....bccccb
        ....bcaacb
        ....2bbbb1
        ....333322
        ...22222211
        ....333322
        ....333322
        ...22222211
        ....333322
        ....333322
        ...22222211
        ....33322
        """, "sand sand", bevel=False)
    p = Px().s("""
        ......2
        .....33
        .....332
        ....3322
        ...333222
        ..33322222
        .3332222221
        .3322222221
        .3322222211
        .3222222211
        ..32222211
        ...222111
        """, "orange", 1, 2)
    p.dots([(4, 9), (4, 10), (5, 8)], "yellow", 3).dots([(12, 5), (13, 6)], "orange", 2)
    fin("sticky_sap", p)
    it("stone", """
        ....33333
        ..333333322
        .33333333222
        3333333322222
        3333333222222
        3333332222222
        .333222222222
        ..22222222211
        ...22221111
        """, "stone").dots([(6, 10), (7, 11), (10, 6)], "stone", 1)
    it("basalt_chunk", """
        ...33333
        ..3333333
        .333333331
        22333333112
        22222112112
        22222112112
        22222112112
        22222112112
        .2222112112
        ..222112112
        ....2112111
        ......1111
        """.replace("1", "1"), "basalt", bevel=False)
    p = Px().ell(7.5, 10, 6, 3.6, "orange", 0, 2).ell(6.5, 7, 4, 2.8, "orange", 1, 2)
    p.tint({"orange": "wood"}).dots([(5, 6), (6, 6), (4, 9), (5, 9)], "wood", 4).line(9, 8, 11, 9, "wood", 1)
    fin("clay", p)
    p = Px()
    for x, y, r in ((5, 10, 3.6), (10.5, 10.5, 3.2), (7.5, 6, 3.4)):
        q = Px().ell(x, y, r, r * .9, "ink", 0, 1).outline(("ink", 0))
        q.dots([(int(x) - 1, int(y) - 2), (int(x), int(y) - 2)], "ink", 3).dot(x - 2, y - 1, "ink", 2).dot(x + 1, y + 1, "ink", 2)
        p.blit(q)
    put("coal", p)
    fin("copper_ore", ore("orange"))
    fin("iron_ore", ore("brown", 2)).tint({"brown": "red"}).tint({"red": "pink"})
    fin("gold_ore", ore("yellow"))
    fin("copper_bar", bar("orange", -1))
    fin("iron_bar", bar("stone"))
    fin("gold_bar", bar("yellow", -1))
    it("glass", """
        333333333333
        3aaaaaawwaa2
        3aaaaawwaaa2
        3aaaawwaaab2
        3aaawwaaabb2
        3aawwaaabbw2
        3awwaaabbww2
        3wwaaabbwwa2
        3waaabbwwaa2
        3aaabbwwaaa2
        222222222222
        """.replace("a", "d").replace("b", "c"), "ice ice".replace("ice ice", "stone water"), bevel=False)
    p = Px()
    for x, y, r, rx in ((5, 6, "teal", 3.4), (10.5, 8, "ice", 3), (6, 11.5, "grass", 3.2)):
        p.blit(Px().ell(x, y, rx, 2.5, r, 1 + (r == "grass"), 3 + (r == "grass")).outline())
    put("sea_glass", p)
    it("driftwood", """
        ...........33
        ..33......333
        ...33....333
        ....333.333
        .....33333
        3.3333333
        333333333333
        .333333..3333
        3333.......3
        33
        """, "brown").tint({}).light(1)
    p = Px()
    for x0, ph in ((3, 0), (7, 1.5), (11, 3)):
        for y in range(2 + (x0 != 7) * 2, 14):
            x = x0 + round(1.3 * math.sin(y * .8 + ph))
            p.dot(x, y, "jungle", 3).dot(x + 1, y, "jungle", 2)
    fin("seaweed", p)
    it("kelp", """
        .......3
        ......33
        .33...34
        .333.b43.33
        ..333b43333
        ...33.4b33
        .....34b
        .33.b43.333
        .3333b433333
        ..333.43333
        .....34b33
        ..33.b43
        ..333343
        ...33343
        """.replace("4", "1"), "forest yellow", bevel=False)
    p = Px()
    for i in range(11):
        x, y = 3 + i * .8, 13 - i
        p.dot(x, y, "jungle", 1)
        ln = [3, 4, 4, 4, 4, 3, 3, 2, 2, 1, 0][i]
        if i % 2 == 0:
            for k in range(1, ln + 1):
                p.dot(x - k, y - k // 2, "grass", 3).dot(x + k, y - k // 2 + (k > 1), "grass", 2)
    fin("fern_frond", p)
    p = Px().ell(7.5, 8, 5.6, 5.4, "grass", flat=2).ell(7.5, 8, 2.2, 2, None, flat=0)
    for (x, y) in list(p.p):
        d = math.hypot(x - 7.5, y - 8)
        p.dot(x, y, "grass", 1 if 3.4 < d < 4.1 else 3 if (x + y) % 3 else 2)
    p.line(11, 12, 14, 14, "grass", 2).line(3, 10, 11, 12, "wood", 2).line(3, 11, 11, 13, "wood", 1)
    leaf_at = [(2, 2), (3, 2), (3, 3), (13, 4), (14, 4), (13, 5)]
    fin("vine_rope", p.dots(leaf_at, "jungle", 3))
    it("bamboo", """
        ..33....
        ..33.bb.33
        ..33bbb.33
        ..22..b.33
        ..33....22
        ..33.33.33
        ..33.33.33
        ..33.22.33
        ..22.33.33
        ..33.33.22
        ..33.33.33
        ..33.33.33
        ..22.22.22
        """.replace("3", "4").replace("2", "2").replace("b", "c"), "grass jungle", bevel=False).p.update({})
    for (x, y), (r, t, a) in list(I["bamboo"].p.items()):
        if r == "grass" and t == 4 and I["bamboo"].p.get((x - 1, y), ("", 0))[:2] == ("grass", 4):
            I["bamboo"].dot(x, y, "grass", 3)
    p = Px().s("""
        .........c.c
        ..c.c....d.d
        ..d.d....a.a
        ..b.a.c..a.a
        ....a.d.ddd
        ..ddddaddcdd
        .dcddcddcddcb
        dcddcddbdccbcb
        cdccdcccbdcbbb
        .bcbbcbbbbbba
        """.replace("c.c", "e.e"), "wood grass", 1, 3)
    fin("moss", p)
    it("feather", """
        ...........33
        .........3332
        .......333322
        ......3334222
        .....3334222
        ....3334222
        ...3334222
        ...334222
        ..33422.
        ..34222
        ..4222
        .4
        4
        """, "ice", bevel=False)
    p = Px()
    for x, y, r in ((5, 9, 3), (10, 9.5, 3), (7.5, 6, 3.2), (4.5, 6.5, 2.2), (11, 6.5, 2.2), (7.5, 10.5, 3)):
        p.ell(x, y, r, r * .9, "white", 0 if y > 8 else 1, 3)
    p.dots([(5, 8), (6, 9), (9, 7), (10, 8), (7, 5)], "white", 0)
    fin("wool_tuft", p)
    it("fabric", """
        ...3333333333
        ..33333333333
        .333333333332
        3bb333333332
        b33b22222222
        b3bb33333333
        b33b33333332
        3bb333333332
        .22222222222
        .33333333332
        .33333333332
        ..222222222
        """, "red sand", bevel=False).tint({"red": "teal"})
    it("plank", """
        ........3333
        ......333332
        ....3333333
        ..333313333
        3333333333.3
        23333333.333
        .223333333333
        ...3333133333
        .33333333332
        3333333333
        2233333
        ..223
        """, "wood")
    it("brick", """
        ...333333333
        ..3333333332
        .33333333322
        222222222222
        222222222221
        222222222221
        222222222211
        22222222221
        """, "red", bevel=False).tint({"red": "orange"}).light(-1, lambda x, y: y > 8)
    I["brick"].dots([(4, 9), (8, 10), (10, 8), (6, 11)], "orange", 2)
    it("ice_shard", """
        .......3
        ......332
        ......3322
        .....333221
        .3...333221
        .32..333221
        3332.333221
        3332133322.
        33321332213
        .33213322133
        ..32133221332
        ...2133213321
        ....23321321
        """, "ice", bevel=False)
    p = Px().s("""
        .....2
        .
        ..3.....2
        ......
        ....333
        ...32233..
        ..3222233
        .322112223
        3221111222233
        2110011112222
        .11111111111
        """, "orange", 1, 2)
    p.tint({}).dots([(6, 9), (9, 10), (5, 11), (10, 11)], "red", 1).dots([(7, 7), (4, 9), (8, 11)], "yellow", 3)
    fin("ember_dust", p)
    p = Px().s("""
        ......b
        .....bbb
        ..b...b....b
        .bbb......bbb
        ..b..333...b
        ....33322
        ...3332222.b
        .33333222221
        3333222222221
        .22222222211
        """.replace("b", "c"), "purple yellow", 1, 3)
    p.dots([(6, 9), (9, 10), (4, 11), (8, 8), (11, 11)], "yellow", 3)
    fin("stardust", p)
    it("coral_piece", """
        .33....33
        .33.33.33.33
        ..33.3.3..33
        3..3333..33
        33..333.33
        .333333333
        ...33333.33
        .....33..33
        33...333333
        .33333333
        ..33333
        ....33
        ...3333
        """.replace("3", "2"), "pink").tint({"pink": "red"})
    p = Px().ell(7.5, 9, 4.6, 5, "orange", 1, 3).s("..3\n.33\n.332", "orange", 6, 1)
    p.dots([(8, 9), (7, 9), (9, 10), (8, 10)], "red", 0).dots([(7, 8), (10, 9), (6, 11), (10, 11)], "red", 0)
    p.dots([(5, 7), (5, 8), (6, 6)], "yellow", 3)
    fin("amber_drop", p)
    it("paper", """
        3333333322
        33333333232
        3333333322222
        3311113333332
        3333333333332
        3311111111332
        3333333333332
        3311111113332
        3333333333332
        3311111333332
        3333333333332
        2222222222222
        """.replace("1", "1"), "white", bevel=False)
    it("beeswax", """
        ...333.333
        ..32223222
        ..32a23222
        ..32223222
        333.333.333
        2223222322212
        2223aa23222
        2223222322212
        ..333.333.
        ..32223222
        ..3222322a
        ..32223222
        ...222.222
        """.replace("333.333.333", "3333333333").replace("22212", "222"), "yellow orange", bevel=False)
    it("message_bottle", """
        ..........aaa
        .........aab
        ........3a2
        .......332
        ....333332
        ...3klkl322
        ..3klklk32
        .3klmlkl32
        .3llmlk32
        .3klkl322
        .332k322
        ..33322
        """.replace("k", "m").replace("l", "n").replace("m", "m"), "teal wood teal sand", bevel=False)


def minerals():
    def cluster(key, ramp):
        """Three upright crystals."""
        it(key, """
            ......3
            .....332
            .....3322
            ..3..3322
            .332.3322.3
            .332.3322332
            .332233223322
            .332233223322
            2332133221322
            3322133221321
            3221.32211221
            .21..221..21
            """.replace("2332133", ".332133").replace("3322133", ".322133"), ramp, bevel=False)

    def gem(key, ramp, rows):
        it(key, rows, ramp, bevel=False)

    cluster("quartz", "white")
    cluster("amethyst", "purple")
    gem("sunstone_shard", "orange", """
        .......33
        ......3332
        .....33322
        ....333222
        ...3333222
        ..33332221
        .33332222
        .3332222
        33322221
        3322211
        221111
        """)
    I["sunstone_shard"].dots([(6, 9), (8, 6), (9, 8), (5, 11)], "yellow", 3)
    p = Px().ell(7.5, 8, 5.4, 5.4, "ice", 1, 3)
    p.ell(9.5, 9, 4, 4.4, "purple", flat=3)
    p.ell(8.8, 8.2, 4.2, 4.2, "ice", 2, 3)
    fin("moonstone", p)
    p = Px().ell(7.5, 8.5, 6, 4.4, "white", 1, 3)
    p.dots([(4, 8), (5, 9), (9, 7), (10, 7)], "pink", 2).dots([(6, 7), (7, 8), (11, 9)], "teal", 3)
    p.dots([(8, 10), (9, 10), (6, 10)], "water", 3).dots([(7, 6), (10, 9), (5, 7)], "yellow", 2).dots([(9, 9), (4, 10)], "purple", 3)
    fin("opal", p)
    gem("jade", "teal", """
        ...33333
        ..3333322
        .333222222
        .332...222
        333.....222
        332.....221
        332.....221
        332.....221
        .222...221
        .222222211
        ..2222111
        ...21111
        """)
    gem("garnet", "red", """
        ....3333
        ..33333322
        .3322222211
        332333321211
        332333221211
        332332221211
        332322221211
        332222211211
        .3211111110
        ..21111110
        ...211110
        ....1100
        """)
    gem("aquamarine", "water", """
        ..44444443
        ..43333332
        ..43444322
        ..43433322
        ..43433322
        ..43433322
        ..43433322
        ..43433322
        ..43433322
        ..43333322
        ..33333222
        ..22222211
        """)
    gem("obsidian", "ink", """
        .......2
        ......23
        .....2301
        ....23001
        ....2000113
        ...23000113
        ..230001101
        ..20000110
        .230001101
        2300011010
        200111101
        .1111
        """)
    gem("topaz", "yellow", """
        ..33333332
        .3322222321
        332222222321
        333333333211
        .3222232211
        .322223221
        ..32223211
        ..3222321
        ...322321
        ...32321
        ....3221
        .....21
        """)
    p = Px().s("""
        ......3
        .....33
        ....333
        ...3333.3
        ...33333332
        ..333333322
        ..333333322
        .3333333222
        .3333332222
        .3333322222
        ..33322221
        ...222211
        """, "red", 2, 1)
    p.dots([(7, 7), (7, 8), (8, 9), (6, 9), (7, 10), (8, 10), (7, 11)], "orange", 3).dots([(7, 9), (7, 12), (8, 11)], "yellow", 3)
    fin("fire_opal", p)
    p = Px().ell(7.5, 8, 5.6, 5, "water", 0, 2)
    p.s("...4\n...4\n.4.4.4\n..444\n4444444\n..444\n.4.4.4\n...4\n...4", "water", 5, 4)
    fin("star_sapphire", p)


def flower(petals, cx=7.5, cy=5, r=1.9, k=3.1, ramp="pink", n=5, core="yellow", lo=1, hi=3, rot=-math.pi / 2):
    for i in range(n):
        a = rot + i * 2 * math.pi / n
        petals.ell(cx + k * math.cos(a), cy + k * math.sin(a), r, r, ramp, lo, hi)
    petals.ell(cx, cy, 1.3, 1.3, core, 1, 3)
    return petals


def stem(p, x=8, y0=8, y1=14, ramp="grass", leaves=((-1, 11), (1, 12))):
    p.line(x, y0, x, y1, ramp, 1)
    for d, y in leaves:
        p.dots([(x + d, y), (x + 2 * d, y - 1), (x + 3 * d, y - 1)], ramp, 2).dots([(x + 2 * d, y), (x + 3 * d, y - 2)], ramp, 3)
    return p


def forage():
    fin("daisy", flower(stem(Px()), 7.5, 5, 1.5, 3, "white", 7, lo=1))
    p = stem(Px(), 7, 8, 14)
    for x, y in ((7, 3), (4, 5), (10, 5), (6, 6), (8, 6)):
        p.ell(x, y, 1.7, 1.7, "pink", 1, 3)
    p.dots([(7, 2), (4, 4), (10, 4), (6, 6), (9, 6)], "white", 3)
    p.ell(3.5, 11, 1.4, 1.4, "grass", 2, 4).ell(11, 11, 1.4, 1.4, "grass", 2, 4)
    fin("clover_flower", p)
    it("bluebell", """
        ....cccc
        ...c....c
        ..c.....333
        ..c....33332
        .333...33332
        33332..3.3.2
        33332
        3.3.2..c
        .c....c..c
        .c.c..c.cc
        .cc..c.cc
        ..c.cccc
        ...cccc
        """.replace("c", "c"), "purple grass").tint({"purple": "water"})
    p = Px().s("""
        ....3..3..3
        ..3.33.33.33.3
        ..33.3333333.33
        ...3333aa333333
        .33.33aabb3333
        ..333aabbbb333
        ...33abbbbb33
        ....3aabbb33
        .....33333
        ....cc3cc
        ..ccc.c.ccc
        .cc...c...cc
        ......c
        """.replace("a", "f").replace("b", "g").replace("c", "c"), "pink grass white", 0, 1)
    fin("protea", p)
    it("aloe_flower", """
        ......3
        .....333
        .....333
        ....33333
        ....33333
        ....3333
        .....333
        ......d
        d.....d.....d
        dd...ddd...dd
        .ddd.ddd.ddd
        ..ddddddddd
        ....ddddd
        """.replace("3", "2"), "red forest").tint({"red": "orange"})
    p = Px()
    for x, y0 in ((4, 4), (8, 2), (12, 4)):
        p.line(x, y0 + 5, 8, 14, "grass", 2)
        for j in range(6):
            p.dot(x, y0 + j, "purple", 3).dot(x + (1 if j % 2 else -1), y0 + j, "purple", 2)
    fin("sea_lavender", p)
    it("snowdrop", """
        .....ddd
        ....d...d
        ...d....d
        ..d.....d
        ..d....333
        ..d...33332
        ..d..333332
        ..d..33.332
        d.d..3.c.2
        dd.d
        .d.d..d
        .dd.dd
        ..ddd
        """, "white grass")
    p = Px().ell(7.5, 6, 6, 5, "ice", 1, 3)
    p = flower(stem(Px(), 7, 9, 14, "forest"), 7.5, 5.5, 2.3, 3, "ice", 5)
    p.dots([(7, 2), (3, 5), (12, 5)], "purple", 3)
    fin("moonflower", p)
    it("ember_lily", """
        .3...3...3
        .33..3..33
        ..33.3.33
        3.3333333.3
        3333aaa3333
        .333abb333
        ..33aab33
        ...33333
        ....333
        .....f
        ..f..f..f
        ..ff.f.ff
        ...fffff
        """.replace("3", "2").replace("a", "c").replace("b", "d").replace("f", "g"), "red yellow jungle")
    p = Px().line(1, 13, 13, 5, "wood", 2).line(6, 10, 5, 5, "wood", 2).line(9, 8, 9, 3, "wood", 2).outline()
    for x, y in ((5, 4), (10, 3), (12, 8), (7, 12)):
        p.blit(Px().ell(x, y, 2.2, 2.2, "yellow", 1, 3).outline())
    p.dots([(2, 10), (3, 9), (2, 9), (13, 3), (12, 3)], "forest", 3)
    put("acacia_blossom", p)
    p = Px()
    for x, y in ((5, 4.5), (10, 4.5), (5, 9.5), (10, 9.5)):
        p.ell(x, y, 2.5, 2.5, "grass", 2, 4)
        p.line(x, y, 7.5, 7, "grass", 1)
    p.line(8, 9, 9, 14, "grass", 1)
    fin("four_leaf_clover", p)

    def shroom(key, cap, spots, stalk="sand", shape=0, spot=("white", 3)):
        rows = ["""
            ....aaaaaa
            ..aaaaaaaaaa
            .aaaaaaaaaaaa
            .aaaaaaaaaaaa
            aaaaaaaaaaaaaa
            aaaaaaaaaaaaaa
            .1111111111111
            .....3332
            .....3332
            .....3332
            ....333322
            ....33322
            """, """
            .....aaaa
            ....aaaaaa
            ...aaaaaaaa
            ..aaaaaaaaaa
            ..aaaaaaaaaa
            ..1111111111
            .....3322
            .....3322
            .....3322
            .....3322
            ....333322
            ....333322
            """][shape].replace("a", "c")
        p = Px().s(rows.replace(".1111111111111", ".111111111111"), [stalk, cap]).centre().bevel([cap])
        return fin(key, p.dots(spots, *spot))

    shroom("red_mushroom", "red", [(5, 4), (6, 4), (5, 5), (10, 5), (11, 5), (7, 7), (8, 7), (12, 7), (3, 7)])
    shroom("brown_mushroom", "wood", [(6, 4), (7, 3)], shape=1, spot=("wood", 4))
    p = Px()
    for x, y, h, r in ((10, 7, 13, 2.6), (5, 4, 13, 3.4), (2, 10, 14, 1.6)):
        q = Px().line(x, y, x + (x > 8) * -1, h, "ice", 3).line(x + 1, y, x + 1 + (x > 8) * -1, h, "ice", 2)
        q.ell(x + .5, y, r, r * .8, "teal", 1, 3)
        q.p = {k: v for k, v in q.p.items() if v[0] == "ice" or k[1] <= y}
        q.dots([(x - 1, y - 1), (x + 1, y - 2)], "yellow", 3)
        p.blit(q.outline())
    put("glow_mushroom", p)
    shroom("frost_mushroom", "ice", [(5, 6), (6, 4), (9, 5), (10, 7), (12, 8), (4, 9), (8, 9), (11, 9)], "white", 0, ("water", 2)).p.update({})
    I["frost_mushroom"].dots([(4, 10), (4, 11), (8, 10), (11, 10), (11, 11)], "ice", 3)
    it("wild_onion", """
        d......d
        d..d..d
        .d.d.d..d
        .d.d.d.d
        ..dddd
        ...dd
        ..3333
        .333322
        33333222
        33333222
        33332222
        .333222
        ..1.1.1
        """, "white grass", bevel=False).tint({"white": "pink"}).light(1, lambda x, y: y > 7 and x < 8)
    it("wild_garlic", """
        ......3
        .....33
        ....332
        ...3332
        ..333322
        .33323322
        3332332322
        3332332322
        3332332322
        .33233222
        ..223222
        ...1.1
        """, "white", bevel=False)
    p = Px().ell(7.5, 8, 4.6, 5.8, "brown", 1, 3)
    for (x, y), (r, t, a) in list(p.p.items()):
        if (y + (x % 4 in (1, 2))) % 3 == 0:
            p.dot(x, y, "brown", max(0, t - 1))
        elif (y + (x % 4 in (1, 2))) % 3 == 1:
            p.dot(x, y, "brown", t + 1)
    fin("pinecone", p.dots([(7, 1), (8, 1), (8, 0)], "wood", 1))
    it("acorn", """
        .....a
        .....a
        ..bbbbbbb
        .bcbcbcbbb
        bcbcbcbcbbb
        bbbbbbbbbbb
        .333333322
        .333333322
        .343333322
        .333333222
        ..3333222
        ...33222
        .....2
        """, "wood brown", bevel=False)
    p = Px().s("""
        ......3
        .....333
        ...3333332
        ..333333332
        .33333333322
        3333333333222
        3333333332222
        3333333332222
        .bbbbbbbbbbb
        .bbbbbbbbbbb
        ..bbbbbbbbb
        """.replace("b", "c"), "red wood", 1, 3).bevel().tint({"red": "brown"})
    fin("chestnut", p.dots([(5, 7), (4, 8), (5, 8)], "brown", 4))

    def drupe(key, ramp, lo=0):
        p = Px()
        for x, y in ((5, 5), (8, 5), (11, 5), (4, 7), (7, 7), (10, 7), (12, 8), (5, 9), (8, 9), (11, 10), (6, 11), (9, 11), (8, 13)):
            p.dots([(x, y), (x + 1, y + 1)], ramp, lo + 1).dots([(x + 1, y), (x, y + 1)], ramp, lo + 1).dot(x, y, ramp, lo + 2)
            p.dot(x + 1, y + 1, ramp, lo)
        p.s("c.cc.c\n.cccc", "wood grass", 5, 2).dot(8, 1, "grass", 1)
        fin(key, p)

    drupe("blackberry", "purple", 0)
    drupe("raspberry", "red", 1)
    p = Px()
    for x, y in ((8, 5), (4.5, 10), (11, 10)):
        q = Px().ell(x, y, 3.2, 3.2, "water", 1, 2).outline()
        cx, cy = int(x), int(y) - 1
        q.dots([(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)], "water", 0).dots([(cx - 2, cy)], "water", 4)
        q.dots([(cx - 1, cy), (cx, cy - 1), (cx + 2, cy + 1), (cx + 1, cy - 1)], "water", 3)
        p.blit(q)
    p.dots([(2, 4), (3, 4), (3, 5), (1, 3)], "grass", 3).dots([(2, 5), (4, 5)], "grass", 1)
    put("blueberry", p)
    p = Px().line(8, 1, 8, 6, "grass", 1).line(3, 4, 8, 6, "grass", 1).line(13, 4, 8, 6, "grass", 1)
    for x, y in ((3.5, 6), (12.5, 6), (6, 10), (10, 10), (8, 7)):
        p.blit(Px().ell(x, y, 1.9, 1.9, "ice", 1, 3).dots([(round(x), round(y) + 1)], "pink", 2))
    fin("salt_berry", p)
    p = Px().ell(7.5, 8.5, 4.6, 5, "grass", 2, 4)
    for x in (5, 8, 11):
        for y in range(4, 14):
            if (x, y) in p.p:
                p.dot(x - (x == 5 and 5 < y < 12), y, "grass", 2)
    p.dots([(7, 3), (8, 2), (8, 1)], "wood", 1).dots([(7, 14), (8, 14)], "wood", 2)
    fin("gooseberry", p)
    it("wild_honey", """
        ..3333333
        .333333332
        .222222221
        ..ccccccc
        .ccccccccb
        ccwcccccccb
        ccwcccccccb
        cccccccccbb
        cccccccccbb
        .ccccccccb
        ..ccccbbb
        """, "wood yellow", bevel=False).tint({"yellow": "orange"}).dots([(12, 6), (13, 7), (13, 8)], "orange", 3)
    p = Px()
    for i in range(60):
        a, r = i / 60 * 3.6 * math.pi, .6 + i / 60 * 3.9
        x, y = 7 + r * math.cos(a), 6 + r * math.sin(a)
        p.dot(x, y, "grass", 3).dot(x + 1, y, "grass", 2)
    p.line(11, 6, 10, 14, "grass", 2, 2)
    fin("fern_fiddle", p.dots([(2, 4), (4, 1), (9, 1), (12, 4)], "wood", 2))
    p = Px().line(8, 1, 8, 5, "grass", 1).line(8, 2, 11, 1, "grass", 2)
    for x, y in ((5, 5), (8, 4.5), (11, 5), (4, 8), (7, 8), (10, 8), (6, 11), (9, 11), (7.5, 13.4)):
        p.blit(Px().ell(x, y, 1.6, 1.6, "grass", 1, 4))
    fin("sea_grapes", p.tint({"grass": "teal"}))
    it("snow_pea_wild", """
        ............b
        ..........33b
        ........3333
        ......34433
        .....34433
        ....33333
        ...34433
        ..344333
        .333333
        .34433
        333333
        333
        3
        """.replace("4", "4"), "grass wood").dots([(5, 11), (6, 8), (9, 6), (8, 7)], "grass", 4)
    p = Px().ell(7, 9, 5.6, 4.6, "brown", 0, 2).ell(10, 7, 3.6, 3.2, "brown", 0, 2)
    p.dots([(4, 7), (7, 6), (6, 10), (9, 11), (11, 9), (3, 10), (8, 8), (12, 7)], "brown", 0).dots([(5, 6), (10, 5), (4, 9), (7, 9)], "brown", 3)
    fin("truffle", p)


def fruit():
    def round_fruit(key, ramp, rx=5.4, ry=5.2, lo=1, cy=9, hi=3):
        p = Px().ell(7.5, cy, rx, ry, ramp, lo, hi)
        p.dots([(8, 3), (8, 2), (9, 1)], "wood", 1).dots([(10, 2), (11, 2), (11, 1), (12, 1)], "grass", 3).dots([(10, 3), (11, 3), (12, 2)], "grass", 2)
        return p

    p = round_fruit("apple", "red")
    p.dots([(7, 4), (8, 4)], "red", 0).dots([(5, 6), (4, 7), (5, 7)], "red", 3).dots([(7, 14), (8, 14)], "red", 0)
    fin("apple", p)
    p = round_fruit("orange", "orange")
    p.dots([(6, 10), (9, 8), (8, 11), (11, 10), (10, 12), (5, 12)], "orange", 1).dots([(7, 4), (8, 4), (9, 4)], "grass", 1)
    fin("orange", p)
    it("banana", """
        ..........aa
        ..........ab
        ..........33
        .........332
        ........3332
        .......33332
        .....333332
        33.33333322
        333333333221
        .33333322211
        ..222222111
        ....11111
        """.replace("3", "2").replace("1", "1").replace("22", "22"), "yellow wood")
    p = Px().ell(7.5, 8, 6, 5.8, "brown", 0, 2)
    p = Px().ell(7.5, 8.5, 6, 5.6, "brown", 1, 2).ell(8.5, 8, 4.4, 4, "white", 1, 3).ell(9, 8.5, 2.8, 2.4, "white", 0, 0)
    p.ell(8.4, 7.4, 2.2, 1.4, "ice", 2, 2).dots([(3, 6), (4, 11), (2, 9), (6, 13)], "brown", 3)
    fin("coconut", p)
    p = Px()
    for (x, y), v in Px().ell(7.5, 9, 6, 4.8, "orange", 1, 3).p.items():
        p.dot(x, y - round((x - 7) * .3), "orange" if x + y > 13 else "yellow", v[1])
    fin("mango", p.dots([(12, 3), (12, 2)], "wood", 1).dots([(10, 11), (11, 10), (9, 12), (11, 9)], "red", 2))
    p = Px().s("....33\n....32\n...3332\n...3322\n..333322\n.33333222\n3333332222\n3333332222\n3333322222\n.33322222\n..222222", "purple", 3, 2).light(-1).bevel()
    for x in (6, 8, 10):
        p.dot(x, 7, "purple", 0).dot(x, 9, "purple", 0)
    fin("fig", p)
    p = Px()
    for x, y in ((5, 6), (10.5, 8), (5.5, 11.5)):
        p.blit(Px().ell(x, y, 2.9, 2.7, "yellow", 1, 3).outline())
    p.dots([(6, 3), (7, 2), (8, 2), (9, 3)], "forest", 2).dots([(8, 1), (9, 2), (10, 2)], "forest", 3)
    put("marula", p)
    p = Px().line(4, 8, 8, 1, "grass", 1).line(11, 8, 8, 1, "grass", 1)
    p.dots([(9, 1), (10, 1), (11, 2), (12, 2)], "grass", 3).dots([(10, 2), (11, 3)], "grass", 2)
    p.ell(4.5, 11, 3, 3, "red", 1, 3).ell(11, 11, 3, 3, "red", 1, 3)
    fin("cherry", p.light(-0))
    p = round_fruit("peach", "orange")
    p.ell(9.5, 10, 3.4, 3.6, "red", 3, 3).line(7, 4, 6, 7, "orange", 1).line(6, 7, 6, 11, "orange", 1)
    fin("peach", p)
    p = Px().ell(7.5, 9, 4.4, 5, "pink", 1, 2).ell(7.5, 4.6, 2.6, 1.2, "pink", 0, 0)
    p.dots([(5, 8), (8, 7), (10, 9), (6, 11), (9, 12), (4, 10), (7, 9), (11, 11), (8, 14)], "yellow", 3)
    fin("prickly_pear", p.dots([(6, 3), (9, 3), (8, 2)], "yellow", 2))


def shells():

    p = Px().s("""
        ...33233
        .332332332
        33233233232
        332332332322
        323332332322
        32332332.322
        .3233233232
        .3323323322
        ..33233232
        ...323322
        ....3322
        ...333222
        """.replace(".322", "3322"), "orange", 2, 2).bevel()
    fin("scallop", p)
    p = Px().ell(7.5, 8, 4.2, 6, "sand", 1, 3)
    p.dots([(5, 5), (9, 4), (10, 7), (5, 10), (6, 7), (10, 11), (7, 3), (4, 8)], "wood", 2)
    p.line(8, 4, 8, 12, "wood", 0).dots([(7, 5), (9, 6), (7, 7), (9, 8), (7, 9), (9, 10), (7, 11)], "white", 3)
    fin("cowrie", p)
    it("conch", """
        ..3
        ..33
        .3322
        .33322
        3322222
        33332222222
        332222aaa2222
        3332aaaabb222
        .333aaabbb22
        ..33aabb222
        ...33ab222
        ....33222
        .....332
        ......3
        """.replace("a", "c").replace("b", "b"), "sand pink", bevel=False)
    p = Px().ell(7.5, 8, 6, 6, "white", 0, 2)
    for i in range(5):
        a = -math.pi / 2 + i * 2 * math.pi / 5
        for r in (1.5, 2.4, 3.3):
            p.dot(7.5 + r * math.cos(a), 8 + r * math.sin(a), "wood", 3)
    fin("sand_dollar", p.dot(7, 8, "wood", 2).dot(8, 8, "wood", 2))
    p = Px().ell(8, 7.5, 6, 5.6, "sand", 2, 3)
    p.dots([(12, 11), (13, 11), (12, 12), (13, 12)], None, 0)
    for a in range(-60, 200, 36):
        r = math.radians(a + 180)
        for k in range(2, 6):
            if k > 2:
                p.dot(8 + k * 1.05 * math.cos(r + k * .13), 7.5 + k * math.sin(r + k * .13), "red", 2)
    p.ell(8, 7.5, 1.5, 1.4, "red", 1, 1)
    p.s("..33\n.3332\n33x32\n.3322\n3.32\n.3.3", "pink", 8, 9)
    fin("nautilus", p)
    it("spiral_shell", """
        ......3
        .....332
        .....222
        ....33332
        ....2222
        ...333332
        ...222222
        ..33333332
        ..22222222
        .333333aa2
        .33333aab2
        ..3333abb2
        ...333bb2
        """.replace("a", "a"), "orange wood", bevel=False)
    p = Px().s("""
        .....333
        ...3333333
        .33333333333
        3333333333333
        2222222222222
        3333333333333
        .22222222222
        ..333333333
        ...3222233
        ....3333
        """, "pink", 1, 3)
    fin("pink_tellin", p)
    it("razor_clam", """
        ...........33
        ..........3322
        .........33322
        ........33222
        .......33322
        ......33222
        .....33322
        ....33222
        ...33322
        ..33222
        .33322
        .3222
        """, "wood", bevel=False)
    p = Px()
    for (x, y), v in Px().ell(7.5, 8, 6.2, 4.6, "teal", 1, 3).p.items():
        p.dot(x, y - round((x - 7) * .25), "teal", v[1])
    p.dots([(4, 9), (5, 10), (6, 11)], "pink", 2).dots([(9, 8), (10, 8), (9, 6)], "purple", 3).dots([(7, 6), (6, 7), (11, 5)], "white", 3)
    p.dots([(4, 11), (6, 12), (8, 12), (10, 11)], "teal", 0)
    fin("abalone", p)
    it("starfish_shell", """
        ......3
        .....333
        .....333
        .....333
        3333333333333
        3333333333333
        ..333333333
        ...3333333
        ...3333333
        ..333333333
        ..3333.3333
        .333.....333
        .33.......33
        """.replace("3", "2"), "orange").dots([(7, 4), (7, 6), (7, 8), (5, 7), (3, 6), (10, 7), (12, 6), (5, 11), (10, 11), (6, 9), (9, 9)], "orange", 3)
    p = Px().ell(7.5, 8.5, 6, 5.2, "white", 0, 2)
    from ui import spiral
    for x, y in spiral():
        if math.hypot(x - 7.5, y - 7.5) < 3.6:
            p.dot(x - 2, y, "ice", 0)
    p.ell(10.5, 10.5, 2, 2.6, "brown", 1, 1)
    fin("moon_snail", p)
    it("cone_shell", """
        .....33
        ....3332
        ..33333222
        .3333332222
        3333333322222
        33a3a3a3a3a22
        .3a3a3a3a3a2
        .3333333322
        ..a3a3a3a2
        ..3a3a3a2
        ...333322
        ...a3a32
        ....332
        .....3
        """, "white wood", bevel=False)
    p = Px().ell(7.5, 8.5, 4.4, 5, "yellow", 1, 3)
    p.line(8, 5, 8, 12, "wood", 1).dots([(7, 6), (9, 7), (7, 8), (9, 9), (7, 10), (9, 11)], "white", 3)
    fin("golden_cowrie", p.dots([(2, 3), (13, 3), (13, 12)], "yellow", 3))
    it("ghost_murex", """
        ......3
        ..3..33..3
        ...3333.3
        3..33332
        .33333322.3
        ..33333323
        3333bb3322
        ..33bb33223
        .3.33b3222
        3...332..2
        ....332
        .....32
        .....32
        ......3
        """, "ice purple")
    p = Px()
    cols = ["pink", "orange", "yellow", "grass", "teal", "purple"]
    for (x, y), v in Px().ell(7.5, 8, 6.2, 5, "teal", 1, 3).p.items():
        p.dot(x, y - round((x - 7) * .25), cols[min(5, max(0, int(math.hypot(x - 2, y - 11) / 2)))], v[1])
    fin("rainbow_abalone", p.dots([(4, 11), (6, 12), (8, 12), (10, 11)], "ink", 0))


def build():
    resources(), minerals(), forage(), fruit(), shells()
