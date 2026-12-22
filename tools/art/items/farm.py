"""Crops, seed packets, tools and traversal gear."""
import math
from px import Px
from reg import I, S, fin, it, put


def tuft(p, x, y, ramp="grass", kind=0):
    if kind == 0:
        p.dots([(x, y), (x - 1, y - 1), (x + 1, y - 1), (x - 2, y - 2), (x, y - 1)], ramp, 2)
        p.dots([(x, y - 2), (x + 2, y - 2), (x - 2, y - 3), (x + 2, y - 3), (x, y - 3)], ramp, 3)
    return p


def leafy(ramp, vein, frill=0):
    p = Px()
    for y in range(1, 15):
        w = [1.5, 2.5, 3.5, 4.5, 5.2, 5.6, 5.6, 5.2, 4.6, 3.8, 3, 2, 1.2, 1][y - 1]
        if frill:
            w += (y % 2) * frill
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, ramp, 2)
    p.bevel()
    p.line(7, 4, 7, 14, vein, 3).line(8, 5, 8, 14, vein, 2)
    for y in (6, 9):
        p.dots([(6, y - 1), (5, y - 2), (9, y - 1), (10, y - 2)], vein, 3)
    return p


def crops():
    p = Px().ell(7.5, 9, 4.8, 4, "white", 1, 3).dots([(7, 13), (8, 13), (7, 14)], "white", 1)
    for (x, y), v in list(p.p.items()):
        if y < 9:
            p.dot(x, y, "pink", v[1])
    fin("turnip", tuft(p, 7, 4))
    it("carrot", """
        ..........c.c
        ........c.cc
        .......ccccc
        ......333cc.c
        .....33332c
        ....333132
        ....333322
        ...313322
        ...333322
        ..333122
        ..33322
        .33322
        .3322
        332
        3
        """, "orange grass", bevel=False)
    p = Px().ell(6.5, 9, 5, 3.8, "wood", 2, 4).ell(9.5, 7.5, 4, 3.8, "wood", 2, 4)
    fin("potato", p.dots([(5, 8), (9, 6), (11, 9), (7, 11), (4, 10)], "wood", 1).dots([(8, 9)], "wood", 2))
    p = Px().s("""
        ..333333333
        .33333333333
        .33333333333
        .33333333333
        ..333333333
        ..333333333
        ...3333333
        ....33333
        .....333
        ......3
        """.replace("3", "2"), "red", 1, 4).bevel()
    p.dots([(4, 7), (7, 6), (10, 7), (6, 9), (9, 9), (7, 11), (5, 11 - 1)], "yellow", 3)
    fin("strawberry", p.s("..c..c\ncccccccc\n.cc.cc.c\n...cc", "wood grass", 4, 2).dot(7, 1, "grass", 1).dot(7, 2, "grass", 1))
    p = Px()
    for x1, y1 in ((3, 6), (7, 3), (12, 6)):
        p.line(8, 14, x1, y1, "grass", 1)
        for dx, dy in ((0, 0), (-1, 0), (1, 0), (0, -1), (-2, 1), (2, 1), (-1, -2), (1, -2), (0, 2), (-1, 2)):
            p.dot(x1 + dx, y1 + dy, "grass", 3 if dy < 0 or dx < 0 else 2)
    fin("parsley", p)
    p = Px().ell(7.5, 8, 6.2, 5.8, "grass", 1, 3)
    p.line(7, 3, 6, 8, "grass", 4).line(6, 8, 3, 10, "grass", 4).line(8, 7, 12, 5, "grass", 4).line(7, 9, 11, 12, "grass", 4)
    p.dots([(8, 4), (9, 8), (5, 11), (10, 9), (4, 6)], "grass", 1)
    fin("cabbage", p)
    p = Px().ell(7.5, 9, 5.8, 4.8, "red", 1, 3).dots([(5, 7), (4, 8)], "white", 3)
    fin("tomato", p.s("c...c\n.cccc\ncc.cc\n...", "red jungle", 5, 3).dots([(7, 2), (8, 1)], "jungle", 1))
    p = Px()
    for y in range(1, 12):
        w = [1.2, 2, 2.6, 2.6, 2.6, 2.6, 2.6, 2.6, 2.6, 2.2, 2][y - 1]
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, "yellow", 1 if (x + y) % 2 and y % 2 else 2 if x > 7 else 3)
    p.s("c\ncc\ncc.......c\nccc.....cc\n.ccc...ccc\n.cccc.cccc\n..ccccccc\n...ccccc\n....ccc", "yellow grass", 3, 6)
    fin("corn", p.bevel(["grass"]))
    p = Px().ell(5, 8.5, 3, 4.6, "yellow", 1, 3).ell(10.5, 8.5, 3, 4.6, "yellow", 1, 2).ell(7.5, 8.8, 1.8, 5, "yellow", 1, 3)
    fin("pepper", p.dots([(5, 4), (6, 4), (7, 5), (8, 5), (9, 4), (10, 4), (7, 4), (8, 4)], "grass", 2).dots([(8, 3), (8, 2), (9, 1)], "grass", 1))
    p = Px()
    for i in range(12):
        a = i * math.pi / 6
        p.ell(7.5 + 4.8 * math.cos(a), 7.5 + 4.8 * math.sin(a), 1.4, 1.4, "yellow", flat=2 if i % 2 else 3)
    p.ell(7.5, 7.5, 3.2, 3.2, "brown", 1, 3).dots([(6, 6), (8, 7), (7, 9), (9, 9), (9, 6)], "brown", 0)
    fin("sunflower", p)
    p = Px().s("""
        3............3
        23333333333332
        23333333333332
        .333333333333
        .233333333332
        ..3333333333
        ...33333333
        ....333333
        """, "red", 1, 3)
    p.p = {}
    for y in range(4, 14):
        for x in range(16):
            d = math.hypot(x - 7.5, (y - 4) * 1.0)
            if d <= 7.2:
                p.dot(x, y, *(("grass", 1) if d > 6.3 else ("grass", 4) if d > 5.4 else ("red", 2 if x > 7 or y > 7 else 3)))
    fin("watermelon", p.dots([(5, 6), (8, 6), (10, 7), (6, 9), (9, 9), (4, 7), (11, 5)], "ink", 0))
    p = Px().ell(4.5, 9, 3.4, 4.2, "orange", 1, 3).ell(10.5, 9, 3.4, 4.2, "orange", 1, 2).ell(7.5, 9, 3, 4.6, "orange", 1, 3)
    p.line(5, 6, 5, 12, "orange", 1).line(10, 6, 10, 12, "orange", 1)
    fin("pumpkin", p.dots([(7, 4), (8, 4), (8, 3), (8, 2), (9, 2)], "forest", 1).dots([(10, 3), (11, 3), (11, 4)], "forest", 2))
    p = Px()
    for (x, y), v in Px().ell(6.5, 9.5, 4.2, 4.2, "purple", 0, 2).ell(9.5, 6.5, 3, 3, "purple", 0, 2).p.items():
        p.dot(x, y, *v[:2])
    p.dots([(4, 8), (5, 7), (8, 5)], "purple", 3)
    fin("eggplant", p.s("...cc\n.ccc\ncccc\n.c.cc\n...c", "ink grass", 9, 2).dots([(13, 1), (14, 1)], "grass", 1))
    p = Px()
    for y, xs in ((5, (4, 7, 10)), (7, (3, 6, 9, 12)), (9, (4, 7, 10)), (11, (6, 9)), (13, (7,))):
        for x in xs:
            p.ell(x + .5, y, 1.5, 1.5, "purple", 1, 3)
    for (x, y), v in list(p.p.items()):
        if (x, y + 1) not in p.p:
            p.dot(x, y, "purple", 0)
    fin("grape", p.line(8, 1, 8, 3, "wood", 2).dots([(9, 2), (10, 2), (11, 2), (10, 3), (11, 3), (12, 3)], "grass", 3))
    p = Px()
    for i in range(13):
        r = [1, 1.7, 2.4, 2.9, 3.1, 3.2, 3.2, 3.1, 2.8, 2.3, 1.7, 1.1, .6][i]
        p.ell(2 + i * .92, 11.5 - i * .6, r, r, "orange", 0, 2)
    p.p = {k: (("pink" if False else "red"), v[1], 255) for k, v in p.p.items()}
    p.dots([(5, 9), (8, 10), (10, 6), (7, 7), (11, 8)], "red", 0)
    fin("yam", p.light(-0).tint({"red": "pink"}).tint({"pink": "purple"}).tint({"purple": "red"}))
    p = Px()
    for x0, top_ in ((4, 3), (8, 1), (12, 3)):
        p.line(8, 14, x0, top_ + 5, "yellow", 1)
        for k in range(3):
            p.dots([(x0 - 1, top_ + 2 * k), (x0 + 1, top_ + 2 * k)], "yellow", 3 if x0 < 9 else 2).dot(x0, top_ + 2 * k + 1, "yellow", 1).dot(x0, top_ + 2 * k, "yellow", 2)
            p.dots([(x0 - 1, top_ + 2 * k + 1), (x0 + 1, top_ + 2 * k + 1)], "yellow", 2)
        p.dot(x0, top_ - 1, "yellow", 3)
    fin("wheat", p.line(6, 11, 10, 11, "red", 2))
    p = Px().line(3, 3, 11, 5, "wood", 2)
    for x, y in ((4, 7), (9, 8), (6, 11.5), (12, 11)):
        p.blit(Px().ell(x, y, 2, 2, "red", 1, 3).outline())
    fin("cranberry", p.dots([(6, 2), (7, 2), (7, 1), (10, 3), (11, 3), (11, 2), (3, 2), (2, 2)], "forest", 2))
    p = Px().ell(7.5, 10, 5.4, 4.2, "forest", 1, 3).ell(7.5, 5, 2.8, 3.2, "forest", 1, 3)
    for x in (4, 7, 10):
        p.line(x + (x < 7) - (x > 9), 6, x, 13, "yellow", 1 if x > 9 else 2)
    fin("winter_squash", p.dots([(7, 1), (8, 1), (8, 0)], "wood", 2))
    p = Px().ell(7.5, 9.4, 3.2, 3.8, "ice", 1, 3).dots([(7, 13), (7, 14), (7, 15)], "ice", 1)
    p.dots([(6, 10), (9, 9), (7, 11)], "water", 2)
    fin("snow_radish", tuft(p, 7, 5, "teal").dots([(4, 3), (10, 3), (4, 4), (10, 4)], "teal", 3))
    p = leafy("water", "ice", 1.2)
    fin("frost_kale", p.dots([(4, 5), (10, 4), (3, 7), (11, 8), (5, 10)], "ice", 3))
    p = Px().ell(7.5, 9, 6, 5, "teal", 1, 3)
    for x, y, r in ((4, 5, 2.4), (11, 5, 2.4), (7.5, 4, 2.6), (3, 9, 2), (12, 9, 2)):
        p.ell(x, y, r, r, "teal", 2, 3)
    p.ell(7.5, 9, 3, 3.4, "ice", 1, 3).line(7, 7, 7, 13, "white", 3)
    fin("ice_lettuce", p)
    p = Px()
    for x1, y1 in ((3, 3), (6, 1), (10, 1), (13, 3), (4, 7), (12, 7)):
        p.line(8, 14, x1, y1, "red", 1)
    for x, y in ((3, 2), (2, 4), (4, 5), (6, 1), (5, 3), (7, 4), (10, 1), (9, 3), (11, 4), (13, 3), (14, 5), (12, 6), (3, 7), (5, 8), (10, 7), (13, 8), (7, 7)):
        p.dots([(x, y), (x + 1, y)], "red", 2).dot(x, y - 1, "orange", 2)
    fin("rooibos", p)
    p = leafy("jungle", "grass", 0)
    for y in (3, 6, 9):
        p.dots([(1 + (y == 3) * 2, y), (14 - (y == 3) * 2, y), (2, y + 1), (13, y + 1)], "jungle", 3)
    fin("dino_kale", p.dots([(5, 4), (10, 5), (4, 7), (11, 8), (6, 11), (9, 11)], "jungle", 1))
    p = Px()
    pts = []
    for i in range(10):
        a, r = -math.pi / 2 + i * math.pi / 5, 7.2 if i % 2 == 0 else 3.7
        pts.append((8 + r * math.cos(a), 8.6 + r * math.sin(a)))
    p.poly(pts, "yellow", 2).bevel()
    for i in range(5):
        a = -math.pi / 2 + i * 2 * math.pi / 5
        p.line(8, 8, 7.8 + 3 * math.cos(a), 8.4 + 3 * math.sin(a), "yellow", 3)
    fin("starfruit", p.dots([(7, 8), (8, 9), (9, 8)], "yellow", 1))


def packets():
    bag = """
        .33333333333
        .33333333333
        .22222222222
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .aaaaaaaaaaa
        .33333333333
        .33333333333
        """
    m = {  # crop: (packet colour, 9x8 motif, motif ramps)
        "turnip": ("pink", "...c.c.c\n....ccc\n..33333\n..33333\n..hhhhh\n..ghhhg\n....g", "pink grass white"),
        "carrot": ("orange", ".....a.a\n......a\n....22a\n...222\n...21\n..22\n..2", "orange grass"),
        "potato": ("brown", "\n.\n...333\n..33323\n.333332\n.323332\n..3322", "wood"),
        "strawberry": ("red", "....a\n..aaaaa\n..22222\n..23232\n..22222\n...222\n....2", "red grass"),
        "parsley": ("grass", "..a...a\n.aba.aba\n..a.b.a\n.aababaa\n...bbb\n....b\n....b", "wood grass"),
        "cabbage": ("forest", ".\n...ccc\n..cdccc\n.ccdcdcc\n.cdccdcb\n..cccdb\n...bbb", "wood grass"),
        "tomato": ("orange", ".\n....b\n..2bbb2\n.3322222\n.3222222\n.2222221\n..22211", "red grass"),
        "corn": ("yellow", "....3\n...323\n...232\n.b.323.b\n.bb232bb\n..bb2bb\n...bbb", "yellow grass"),
        "pepper": ("grass", ".....b\n....b\n..22222\n.3222221\n.3222221\n..22221\n..21.21", "yellow grass"),
        "sunflower": ("water", "...2.2\n..22222\n.22aaa22\n..2aba2\n.22aaa22\n..22222\n...2.2", "yellow brown"),
        "watermelon": ("red", ".\n.\naddddddda\nac22222ca\n.ac222ca\n..accca\n...aaa", "red grass"),
        "blueberry": ("water", ".....b\n..11b\n.1011.22\n.11112202\n..11.222\n...222\n...222", "water grass"),
        "pumpkin": ("orange", "....b\n....b\n..21212\n.2212122\n.2212122\n.2212121\n..11111", "orange forest"),
        "eggplant": ("purple", ".....bb\n....bb\n....11b\n...111\n..2111\n..1110\n...10", "purple grass"),
        "grape": ("purple", "....b\n..2.bb\n.232223\n..22222\n..2322\n...22\n...2", "purple grass"),
        "yam": ("wood", ".\n.....22\n...3322\n..33222\n.33222\n.3221\n.21", "red"),
        "wheat": ("yellow", "..2..2.2\n..222222\n..222222\n..212121\n...1.1.1\n....111\n....1", "yellow"),
        "cranberry": ("red", ".....b\n...bbb\n..22.b\n.3222.22\n.2221322\n..21.222\n.....21", "red forest"),
        "winter_squash": ("forest", "....2\n...bbb\n...bcb\n..bbcbb\n.bbcbcbb\n.bbcbcba\n..bbcba", "yellow forest"),
        "snow_radish": ("ice", "...b.b\n....b\n...333\n..33332\n..33322\n...322\n....2", "ice teal"),
        "frost_kale": ("water", "....2\n..22d22\n.222d222\n..2ddd2\n.222d222\n...2d2\n....d", "water ice"),
        "ice_lettuce": ("teal", ".\n..cc.cc\n.ccccccc\n.cbcccbc\n.ccbcbcc\n..cbcbc\n...ccc", "ice teal"),
        "rooibos": ("wood", "..2.a.2\n.2.2.2.2\n..2.2.2\n.2.212.2\n...111\n....1\n....1", "red orange"),
        "dino_kale": ("jungle", "...2.2\n..22322\n.0222220\n..22322\n.0222220\n...232\n....3", "jungle grass"),
        "starfruit": ("yellow", "....3\n....3\n.3332222\n..33222\n..32222\n..22.22\n.2.....2", "yellow"),
    }
    for k, (r, mo, rr) in m.items():
        p = Px().s(bag, ["white", "sand"], 0, 1)
        p.p = {(x + 1, y): v for (x, y), v in p.p.items()}
        for (x, y), v in list(p.p.items()):
            if v[0] == "white":
                p.dot(x, y, r, 2 if y < 3 else 1)
            elif v[0] == "sand":
                p.dot(x, y, "white" if r != "white" else "sand", 2)
        for (x, y), v in list(p.p.items()):  # side folds and light edge
            if x == 12:
                p.dot(x, y, v[0], v[1] - 1)
            elif x == 2:
                p.dot(x, y, v[0], v[1] + 1)
        q = Px().s("\n".join(l or "." for l in mo.split("\n")).replace("d", "d"), rr, 3, 4)
        p.blit(q)
        for x in range(2, 13, 2):
            p.dot(x, 0, r, 2)
        fin(k + "_seeds", p)


def tools():
    # three tiers: copper, iron, gold; each head has its own silhouette tweaks
    T = {1: "stone", 2: "ice", 3: "yellow"}
    H = {1: "wood", 2: "brown", 3: "red"}

    def shaft(p, tier, x0=3, y0=13, n=9):
        for i in range(n):
            p.dot(x0 + i, y0 - i, H[tier], 3).dot(x0 + i + 1, y0 - i, H[tier], 1 if tier != 1 else 2)
        if tier > 1:
            p.dots([(x0 + 1, y0 - 1), (x0 + 2, y0 - 1), (x0 + 2, y0 - 2), (x0 + 3, y0 - 2)], "sand", 3 if tier == 3 else 2)
        return p

    for t in (1, 2, 3):
        p = shaft(Px(), t, 2, 14, 10)
        p.s(["..33\n.3332\n3333322\n33333322\n.33333222\n...33222\n....322",
             "..333\n.33332\n3333322\n333333222\n.333333222\n..3333222\n....33222\n......22",
             "...3333\n.333332\n33333322\n3333333222\n.3333333222\n..333333222\n...33.3322\n.......322"][t - 1], T[t], [6, 5, 5][t - 1], 1)
        if t == 3:
            p.dots([(9, 4), (10, 5)], "red", 2)
        fin(f"axe_{t}", p)
        p = shaft(Px(), t, 2, 14, 10)
        p.s([".33333\n..333333\n......3332\n.......3332\n........332\n.........32\n.........32",
             "33333\n.3333333\n....333332\n.......3332\n........3332\n.........332\n..........32\n..........32",
             "3333333\n.33333333\n...3333332\n......33332\n.......3332\n........332\n........332\n.........32\n.........2"][t - 1], T[t], 4 if t < 3 else 4, 1)
        fin(f"pickaxe_{t}", p)
    for t in (1, 2):
        p = shaft(Px(), t, 6, 9, 6)
        p.dots([(11, 3), (12, 2), (13, 3), (14, 4), (13, 5), (12, 4)], H[t], 2).dots([(12, 3), (13, 4)], None, 0)
        p.s(["...3\n..333\n.33333\n333332\n33332\n3322", "...33\n..3333\n.333333\n3333332\n3333322\n333322\n33322"][t - 1], T[t], 1, 8 if t == 1 else 7).bevel([T[t]])
        fin(f"shovel_{t}", p)
        p = shaft(Px(), t, 2, 14, 10)
        p.s(["33333\n333332\n....33\n.....3", "333333\n3333333\n333..332\n......32"][t - 1], T[t], 7 if t == 1 else 6, 2)
        fin(f"hoe_{t}", p)
    for t, r in ((1, "stone"), (2, "teal"), (3, "yellow")):
        p = Px().s("""
            .....222
            ....2...2
            ....2...2
            33...333332
            .33.33333322.22
            ..3333333332...2
            ...333333322...2
            ....33333322...2
            .....3333322.22
            .....33333222
            .....2222222
            """, r, 0, 3).tint({})
        if t == 1:
            p.dots([(8, 9), (9, 9), (7, 9)], r, 1)
        elif t == 2:
            p.s("3.3\n333\n.3", "white", 7, 8)
        else:
            p.s(".3\n333\n.3", "red", 7, 8)
        p.dots([(0, 2 + 4 * 0 + 3), (0, 4), (1, 4)], r, 3)
        fin(f"watering_can_{t}", p)
        p = Px()
        rod = {1: ("wood", 3), 2: ("teal", 2), 3: ("red", 2)}[t]
        p.line(1, 14, 12, 2, *rod).line(1, 13, 3, 11, "brown", 1).line(2, 14, 4, 12, "brown", 1)
        p.outline()
        p.ell(6, 11, 1.5, 1.5, T[t], 1, 3) if t > 1 else p.dots([(6, 10), (6, 11), (7, 10)], "stone", 3)
        p.line(13, 2, 13, 9, "white", 1)
        p.s(["22\n22\nww", ".2.\n222\nwww\n.w", "2.2\n222\n.2\n333\n.3"][t - 1], ["red", "orange", "yellow"][t - 1], 12, 9)
        if t == 3:
            p.dots([(4, 8), (9, 7)], "yellow", 3)
        fin(f"fishing_rod_{t}", p)
    for t in (1, 2):
        p = shaft(Px(), t, 1, 14, 7)
        q = Px().ell(10.5, 5, 4.6, 4.2, "white", flat=2)
        for x, y in list(q.p):
            q.dot(x, y, "ice" if t == 1 else "teal", 3 if (x + y) % 2 else 2)
        for x, y in list(q.p):
            if not all((x + a, y + b) in q.p for a, b in ((0, 1), (1, 0), (-1, 0), (0, -1))):
                p.dot(x, y, "wood" if t == 1 else "yellow", 2)
            else:
                p.dot(x, y, *q.p[x, y][:2])
        fin(f"net_{t}", p)


def gear():
    it("flippers", """
        ..222....222
        ..2x2....2x2
        ..222....222
        ..222....222
        .22222..22222
        .23232..23232
        .23232..23232
        2232322.2232322
        2323232.2323232
        2323232.2323232
        2323232.2323232
        2222222.2222222
        """, "teal", bevel=False).light(0)
    it("climbing_claws", """
        ..ccc....ccc
        .ccccc..ccccc
        .cdccc..cdccc
        .ccccc..ccccc
        .aaaaa..aaaaa
        .ccccc..ccccc
        .ccccc..ccccc
        .3.3.3..3.3.3
        .3.3.3..3.3.3
        .4.4.4..4.4.4
        4..4....4..4
        """.replace("4", "3"), "stone red", bevel=False)
    it("lantern", """
        .....22
        ....2..2
        ....2..2
        ...222222
        ..22222222
        ..2dddddd2
        ..2deeedd2
        ..2dewwed2
        ..2dewwed2
        ..2ddeedd2
        ..2dddddd2
        ..22222222
        .2222222222
        """.replace("d", "c").replace("e", "d"), "teal yellow", bevel=False)
    I["lantern"].tint({"teal": "basalt"}).light(1, lambda x, y: x < 5 and y != 0)
    it("big_satchel", """
        ....2222222
        ..222.....222
        ..2.........2
        .33333333333
        3333333333332
        3333333333332
        3333333333322
        .33333aa33322
        3233333a33232
        33222aaaa2233
        3333333aa3332
        3333333333332
        33dd33333dd32
        .33333333332
        """.replace("a", "c").replace("d", "b"), "wood yellow")
    I["big_satchel"].tint({"wood": "wood"})


def build():
    crops(), packets(), tools(), gear()
