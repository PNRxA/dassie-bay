"""Fish and bugs."""
from px import Px
from reg import I, S, fin, it, put

TAILS = {  # drawn leftwards from the tail root; the root is the right-most column, middle row
    "fork": "33\n.33\n..33\n..33\n.33\n33", "fan": ".33\n333\n.333\n.333\n333\n.33", "sharp": "3\n33\n.33\n..3\n..3\n.33\n33\n3",
    "round": ".33\n3333\n3333\n.33", "small": "3\n33\n.3\n.3\n33\n3", "veil": ".333\n3333\n.3333\n..333\n..333\n.3333\n3333\n.333",
    "none": "", "lobe": ".33.\n3333\n.333\n3333\n3333\n.333\n3333\n.33.",
}


def fish(key, up, dn, back, belly, fins=None, tail="fork", dorsal=None, anal=None, pect=True, eye=2, over=None,
         ramps="ink", cy=7, split=.55, finish=True):
    """up/dn: body half-heights per column from tail to nose. dorsal/anal: (start column, heights)."""
    p, fins = Px(), fins or back
    t = [r for r in TAILS[tail].split("\n")] if TAILS[tail] else []
    tw = max([len(r) for r in t] or [0])
    x0 = max(0, (16 - len(up) - tw) // 2) + tw
    if t:
        p.s(TAILS[tail].replace("3", "2"), fins, x0 - tw, cy - len(t) // 2 + 1).bevel()
    for spec, sign in ((dorsal, -1), (anal, 1)):
        if spec:
            for i, h in enumerate(spec[1]):
                c = spec[0] + i
                edge = cy - int(up[c]) if sign < 0 else cy + int(dn[c])
                for k in range(1, int(h) + 1):
                    p.dot(x0 + c, edge + sign * k, fins, 3 if k == int(h) and sign < 0 else 2 if sign < 0 else 1)
    n = len(up)
    for i in range(n):
        a, b = cy - int(up[i]), cy + int(dn[i])
        for y in range(a, b + 1):
            f = (y - a + .5) / (b - a + 1)
            if f < split:
                p.dot(x0 + i, y, back, 3 if (y == a + 1 or b - a < 3) and 1 < i < n - 1 else 2 if y > a or b - a < 3 else 2)
            else:
                p.dot(x0 + i, y, belly, 3 if y < b else 1)
    if pect:
        p.dots([(x0 + n - 6, cy + 1), (x0 + n - 7, cy + 2), (x0 + n - 7, cy + 1)], fins, 1)
    ex = x0 + n - 1 - eye
    p.dot(ex, cy - 1, "ink", 0).dot(ex - 1, cy - 1, "white", 3)
    p.dot(x0 + n - 5, cy, back, 1).dot(x0 + n - 5, cy - 1, back, 1)  # gill
    if over:
        q = Px().s(over, ramps, 0, 0)
        p.p.update({k: v for k, v in q.p.items()})
    return fin(key, p) if finish else p


def fishes():
    fish("sardine", "0112222110", "1112222110", "water", "white", over=".\n.\n.\n.\n.\n.\n......0.0.0", ramps="water", tail="small")
    fish("anchovy", "00111111110", "11111111110", "forest", "white", tail="small", eye=1, pect=False, split=.4)
    fish("mackerel", "01122222210", "1122222210", "teal", "white", over=".\n.\n.\n.\n.\n.....0.0.0.0\n......0.0.0", ramps="teal", cy=7, tail="fork") if False else \
        fish("mackerel", "01122222210", "11222222110", "teal", "white", over=".\n.\n.\n.\n.\n....0.0.0.0\n.....0.0.0\n....0.0.0", ramps="teal")
    fish("sea_bream", "1234444321", "1233443210", "stone", "white", dorsal=(2, "1222211"), over=".\n.\n.\n.\n.........22\n..........2", ramps="yellow")
    p = Px()
    for (x, y), v in Px().ell(8.5, 8, 5, 4.4, "brown", 1, 3).p.items():
        p.dot(x, y, *v[:2])
    q = Px().ell(8.5, 8, 6.4, 5.8, "wood", flat=3)
    q.dots([(3, 7), (2, 7), (1, 6), (1, 7), (1, 8), (1, 9), (2, 8), (0, 6), (0, 9)], "wood", 3).blit(p)
    q.dots([(7, 6), (9, 9), (6, 9), (8, 11), (10, 6)], "brown", 4).dots([(12, 6), (11, 8)], "white", 3).dots([(13, 6), (12, 8)], "ink", 0)
    fin("flounder", q)
    fish("snapper", "123444432", "123333321", "red", "pink", dorsal=(1, "122221"), anal=(2, "11"))
    it("garfish", """
        ............33
        ...........33
        ..........33
        ........333
        .......xw3
        ......333b
        .....333bb
        ....333bb
        .3.333bb
        .3333bb3
        ..33bb3
        3333b
        .33
        3
        """, "teal white", bevel=False)
    it("squid", """
        ......2
        .....222
        ....22222
        ...2222222
        ..222222222
        ..222222222
        .222222222222
        ...2222222
        ...2wx2wx2
        ...2222222
        ....22222
        ...0.0.0.0
        ..0..0.0..0
        ...0.0..0.0
        ..0..0.0.0
        """, "pink")
    it("octopus", """
        ....22222
        ...2222222
        ..222222222
        ..222222222
        ..2wx222wx2
        ..222222222
        ...2222222
        ...2222222
        ..222222222
        .222.222.222
        22...2.2...22
        2...22.22...2
        22..2...2..22
        """, "red")
    it("crab", """
        .22.........22
        22.22...22.22
        2.2..0...0..2.2
        22...w...w...22
        .22..x...x..22
        ..22222222222
        ...222222222
        ..22222222222
        0.22222222222.0
        .0222222222220
        0..222222222..0
        .0.0.......0.0
        0..0.......0..0
        """, "red")
    it("lobster", """
        .22.0....0.22
        2222.0..0.2222
        22.2.0..0.2.22
        22...2222...22
        .22.x2222x.22
        ..2.222222.2
        ...22222222
        .0..222222..0
        ..0.111111.0
        .0..222222..0
        ....111111
        ....222222
        .....1111
        ...22222222
        ..222.22.222
        """, "red")
    it("shrimp", """
        0...0
        .0...0
        ..0333333
        ..33x33323
        33333332332
        ...333233232
        ....0.03.323
        ...0.0...2322
        ..........323
        .........2322
        ........2323
        .....333222
        ......33.33
        """, "pink", bevel=False)
    it("seahorse", """
        ....3.3
        ...33333
        .333x333
        33333333
        3...3333
        ....33332
        ...3bb3332
        ...3bb33322
        ...3bb3332
        ....3b332
        .....3332
        ......332
        ...3..332
        ...33332
        """, "orange yellow", bevel=True)
    fish("clownfish", "122333332", "122333321", "orange", "orange", tail="round", dorsal=(2, "11111"),
         over=".\n.\n.\n.\n......dd..dd\n......dd..dd\n......dd..dd\n......dd..dd\n......dd..dd\n......dd..dd\n......dd..dd\n", ramps="orange white")
    fish("blue_tang", "123444432", "123444321", "water", "water", "yellow", tail="fork", dorsal=(1, "111111"),
         over=".\n.\n.\n.\n.\n.....xxxxxx\n....xx...xx\n.....x...x\n.....xxxx", ramps="ink")
    p = Px().ell(8, 8, 5, 4.8, "yellow", 1, 3)
    for (x, y), v in list(p.p.items()):
        if y > 8:
            p.dot(x, y, "white", 3 if y < 12 else 1)
    p.dots([(8, 2), (4, 3), (12, 3), (1 + 1, 6), (3, 13), (13, 13), (8, 14), (2, 10), (14, 9)], "yellow", 1)
    p.dots([(1, 7), (1, 8), (2, 8), (2, 7), (0, 6), (0, 9), (1, 9), (1, 6)], "yellow", 2)
    p.dots([(6, 5), (8, 6), (5, 7), (10, 4)], "wood", 2).dots([(11, 7)], "ink", 0).dots([(10, 7)], "white", 3).dots([(13, 8), (13, 9)], "pink", 1)
    fin("pufferfish", p.dots([(7, 9), (6, 10), (6, 9)], "yellow", 1))
    fish("lionfish", "112333332", "112333221", "red", "red", tail="fan",
         over="....d..d..d\n....b..b..b.d\n.....d.d.dd\n.....b.b.b\n.......d..d\n.....d.d..d\n.....d.d..d\n.....d.d\n.....d.d..d\n.....d.d..d\n.......d\n....d..b.d\n...d..d...b\n......b....d", ramps="red white")
    fish("tuna", "01233443321", "01233433210", "water", "white", tail="sharp", dorsal=(4, "0210"), over=".\n.\n...\n......2\n.\n.\n.\n.\n.\n.\n.....2.2", ramps="yellow", split=.5).light(-1, lambda x, y: y < 8)
    I["tuna"].dots([(12, 6)], "white", 3).dots([(13, 6)], "ink", 0)
    p = fish("swordfish", "012333221", "012222110", "purple", "white", tail="sharp", dorsal=(2, "00332"), finish=False, eye=1)
    p.shift(-1, 0).dots([(11, 7), (12, 7), (13, 7), (14, 7), (15, 7)], "stone", 3)
    fin("swordfish", p.tint({"purple": "water"}))
    it("manta_ray", """
        .....3...3
        .....33333
        ...3x333x33
        ..3333333333
        .333333333333
        3333333333333
        333.33333.333
        33...333...33
        .....333
        ......3
        ......3
        .......2
        .......2
        ......2
        """.replace("3", "2"), "basalt").dots([(6, 6), (9, 6), (7, 8), (4, 7), (11, 7)], "basalt", 3)
    fish("sunfish", "23444444332", "23444444321", "stone", "white", tail="none", dorsal=(1, "3320"), anal=(1, "3320"), cy=7)
    p = fish("moonfish", "234555432", "234555321", "ice", "pink", "red", tail="small", dorsal=(3, "210"), anal=(3, "11"), finish=False)
    fin("moonfish", p.dots([(6, 5), (8, 4), (7, 8), (9, 7), (5, 7), (8, 10), (6, 10)], "white", 3))
    p = fish("coelacanth", "2223333332", "2223333321", "water", "water", tail="lobe", dorsal=(2, "2102200"), anal=(1, "2202200"), finish=False)
    p.light(-1).dots([(5, 6), (7, 5), (9, 7), (6, 8), (10, 9), (8, 9), (8, 7), (11, 5)], "ice", 3)
    fin("coelacanth", p)
    fish("minnow", "01111110", "01111100", "grass", "white", tail="small", eye=1, pect=False)
    fish("perch", "123333321", "123333210", "grass", "sand", "orange", dorsal=(1, "133210"), anal=(2, "11"),
         over=".\n.\n.\n.\n.....0.0\n.....0.0.0\n.....0.0.0\n.....0.0.0\n.......0", ramps="grass")
    fish("trout", "11222222210", "11222222110", "brown", "sand", tail="fan", dorsal=(4, "11"),
         over=".\n.\n.\n.\n.\n.....0.0.0\n......0.0\n...cccccccc", ramps="brown pink")
    p = fish("salmon", "11233333221", "11233332210", "red", "pink", tail="fan", dorsal=(4, "110"), finish=False)
    for (x, y), v in list(p.p.items()):
        if x > 10 and v[0] in ("red", "pink"):
            p.dot(x, y, "forest", v[1])
    fin("salmon", p.dots([(14, 8), (14, 9)], "forest", 1))
    p = fish("catfish", "01122222332", "11222233332", "basalt", "stone", tail="fan", dorsal=(5, "210"), finish=False)
    fin("catfish", p.dots([(13, 11), (12, 12), (11, 13), (14, 11), (15, 12), (14, 5), (15, 4)], "basalt", 3))
    it("eel", """
        ........3333
        .......33xw33
        .......333333
        .......3322
        .......332
        ....333332
        ..33333332
        .33322222
        3332
        332......3
        3322...333
        .33333333
        ..3333332
        ...2222
        """, "jungle", bevel=False)
    p = fish("carp", "12333333321", "12333333210", "wood", "sand", tail="fan", dorsal=(3, "22111"), anal=(3, "11"), finish=False)
    p.dots([(x, y) for x in range(5, 11) for y in range(5, 9) if (x + y) % 2], "wood", 2).dots([(14, 9), (13, 10)], "wood", 1)
    fin("carp", p)
    koi = ".\n.\n.\n.\n.....22\n.....222..22\n......22..22\n....2......2\n....22.22"
    fish("koi", "11222222221", "11222222210", "white", "white", "white", tail="fan", dorsal=(4, "110"), over=koi, ramps="orange")
    fish("goldfish", "123444321", "123443321", "orange", "yellow", "orange", tail="veil", dorsal=(2, "2210"), anal=(1, "21"))
    p = Px().ell(8, 9, 5, 4.4, "yellow", 1, 3).ell(3.5, 9, 2, 2.6, "yellow", 1, 2)
    p.dots([(7, 3), (6, 4), (8, 4), (5, 13), (6, 14), (9, 13), (10, 14), (12, 13), (4, 5)], "yellow", 1)
    p.line(11, 5, 13, 2, "wood", 2).dots([(14, 2), (13, 1), (14, 1)], "pink", 2)
    p.dots([(6, 8), (8, 10), (5, 10), (9, 6), (7, 12)], "orange", 1).dots([(11, 7)], "white", 3).dots([(12, 7)], "ink", 0).line(10, 10, 13, 10, "orange", 0)
    fin("frogfish", p)
    fish("tilapia", "123444332", "123333321", "forest", "stone", "forest", tail="round", dorsal=(0, "2212121"), anal=(1, "210"),
         over=".\n.\n.\n.\n.\n......1..1\n......1..1\n......1..1\n......1..1", ramps="forest")
    fish("arapaima", "112222222221", "112222222110", "forest", "red", tail="round", dorsal=(0, "2221"), anal=(0, "2221"), pect=False, split=.6,
         over=".\n.\n.\n.\n.\n.....2.2\n....2.2.2\n...2.2.2", ramps="red")
    it("crayfish", """
        ..0.......0
        ...0.....0
        22..0...0..22
        222.x222x.222
        2.2.22222.2.2
        .22.22222.22
        ..222222222
        0..2222222..0
        .0..11111..0
        0..2222222..0
        .0..11111..0
        ....22222
        ...2221222
        ..222.2.222
        """, "wood")
    it("pond_turtle", """
        .....3333
        ...33133133.
        ..3133333133
        ..3331133333.bb
        .33133331331bxbb
        .33333333333bbbb
        a11111111111bbb
        .bbbbbbbbbbbb
        .bbb.....bbb
        .bb......bb
        """.replace("a", "b").replace("b", "h"), "forest wood grass", bevel=True)
    p = fish("icefish", "0112222333", "0112222221", "ice", "white", "ice", tail="fan", dorsal=(2, "11111"), anal=(2, "1111"), finish=False)
    fin("icefish", p.dots([(6, 7), (8, 7), (7, 8), (9, 8), (5, 7)], "ice", 1))
    fish("arctic_char", "11222222210", "11222222110", "forest", "orange", "red", tail="fork", dorsal=(4, "11"),
         over=".\n.\n.\n.\n.\n.....2.2.2\n....2.2.2", ramps="pink")
    it("snow_crab", """
        .0...........0
        0.0..0...0..0.0
        0..0.x...x.0..0
        0...0ccccc0...0
        .00.ccccccc.00
        ...ccccccccc
        000ccccccccc000
        ...ccccccccc
        000ccccccccc000
        0...ccccccc...0
        0.00.ccccc.00.0
        .0..0.....0..0
        .0.0.......0.0
        """, "water ice")
    p = fish("narwhal_minnow", "11233332", "11233321", "ice", "white", tail="small", finish=False, eye=1)
    p.shift(-2, 1).dots([(11, 6), (12, 5), (13, 4), (14, 3)], "yellow", 2).dots([(10, 7)], "yellow", 1)
    fin("narwhal_minnow", p.dots([(5, 7), (7, 6)], "water", 2))
    p = fish("cave_tetra", "112333321", "112333210", "pink", "white", tail="fork", dorsal=(3, "21"), anal=(2, "11"), finish=False)
    p.dots([(12, 6), (11, 6)], "pink", 2).dots([(12, 7), (12, 6)], "pink", 1)
    fin("cave_tetra", p)
    it("blind_eel", """
        ..333
        .33333
        .332333
        .333..33
        ..3....33
        .......33
        ......332
        ....3333
        ..33332
        .3332
        .332....333
        .33333333.3
        ..3333332
        """, "pink", bevel=True).tint({"pink": "white"}).dots([(4, 3), (4, 2)], "pink", 2)
    p = fish("crystal_carp", "12344443321", "12333333210", "purple", "ice", "ice", tail="sharp", dorsal=(3, "23210"), anal=(3, "121"), finish=False)
    p.dots([(6, 5), (7, 6), (8, 5), (9, 6), (6, 7), (10, 5), (8, 7)], "white", 3).dots([(7, 5), (9, 5), (5, 6), (8, 8)], "purple", 1)
    fin("crystal_carp", p)
    p = fish("lantern_fish", "112334443", "112333443", "ink", "ink", tail="small", cy=9, finish=False, pect=False)
    p.light(-1, lambda x, y: y > 6).dots([(11, 8), (12, 8)], "yellow", 3).dot(12, 8, "ink", 0).dots([(6, 11), (8, 11), (10, 12), (7, 9), (5, 9)], "teal", 3)
    p.line(9, 5, 10, 2, "ink", 2).line(10, 2, 12, 2, "ink", 2).ell(13, 3, 1.3, 1.3, "yellow", 2, 3)
    fin("lantern_fish", p.dots([(12, 10), (13, 11), (14, 10)], "white", 3))
    p = fish("magma_guppy", "1123332", "1123321", "basalt", "basalt", "orange", tail="veil", dorsal=(2, "2210"), finish=False)
    p.light(-1, lambda x, y: x > 6).dots([(8, 7), (9, 6), (9, 8), (10, 7), (11, 8), (10, 9)], "orange", 2).dots([(1 + 1, 6), (2, 9), (3, 7)], "yellow", 2)
    fin("magma_guppy", p)
    it("ember_eel", """
        .........c
        ......c.cc.c
        ......ccdccc
        .....3333333
        ....33333wx33
        ....333.33333
        ....333
        .....3333
        ..c...3333
        .cc....333
        .cdc...333
        ..33333333
        ...333333
        """.replace("3", "1").replace("c", "c"), "basalt orange", bevel=True).dots([(7, 6), (8, 10), (9, 12), (6, 13), (6, 8)], "red", 2)
    p = fish("steam_snapper", "123444432", "123333321", "red", "white", "orange", tail="fork", dorsal=(2, "1111"), cy=9, finish=False)
    p.outline()
    put("steam_snapper", p.dots([(4, 2), (5, 1), (5, 3), (4, 0), (8, 1), (9, 2), (8, 0), (9, 3), (12, 2), (13, 1), (12, 3)], "white", 0))
    p = fish("ghost_koi", "11222222221", "11222222210", "ice", "white", "purple", tail="veil", dorsal=(3, "2210"), anal=(4, "21"), finish=False)
    fin("ghost_koi", p.dots([(6, 6), (7, 6), (7, 5), (10, 6), (6, 7), (11, 5)], "purple", 3))
    p = S("""
        ......3
        .....333
        ....33333
        ...3x333x3
        ..333333333
        .33333333333
        3333333333333
        .33333333333
        ..333333333
        ...3333333
        .....333
        ......3
        .......3
        ........33
        """.replace("3", "1"), "purple")
    p.dots([(4, 7), (11, 7), (8, 9), (7, 9), (8, 5), (5, 9), (10, 10), (7, 3), (13, 8), (2, 8), (12, 13)], "yellow", 3)
    put("star_ray", p)
    p = fish("trilobite_fish", "22333333332", "22333333221", "teal", "teal", "wood", tail="round", finish=False, pect=False, anal=(1, "1010101"))
    for x in (5, 7, 9):
        p.line(x, 4, x, 10, "teal", 0)
    p.dots([(6, 7), (8, 7), (4, 7)], "yellow", 2).line(11, 4, 11, 10, "teal", 0)
    fin("trilobite_fish", p)
    it("plesio_pup", """
        .........333
        ........33x33
        ........33333
        ........33.
        .......333
        .......333
        .....33333
        ...33333333
        3333333333332
        .3.333333332
        ..33.bbbb.33
        .33.......33
        .3.........3
        """.replace("3", "2").replace("b", "e").replace("332", "222"), "water grass").tint({"water": "teal"})


def wings(key, rows, ramps, over=None, oramps=None, **k):
    """Mirrored top view; the last column of the string is the body."""
    p = S(rows, ramps, 2, **k)
    if over:
        p.s(over, oramps or ramps, 0, 0, 2)
    return put(key, p)


def bugs():
    A = "..x....\n...x..."
    wings("monarch", """
        x....x.
        000...x
        0hh00.x
        0hhhh0x
        0hh0hhx
        .0h0hhx
        ..0hhhx
        ..0h0hx
        .0hh0hx
        .0hh0hx
        ..0000.
        """, "ink orange orange", bevel=False)
    wings("blue_morpho", """
        x....x.
        033...x
        03333.x
        033333x
        033333x
        .03332x
        ..0222x
        .03222x
        .03222x
        .00220x
        ..000..
        """.replace("0", "f"), "water ink ink", bevel=False)
    wings("cabbage_white", """
        ..x..x.
        .xx...x
        xwww..x
        wwwwwzx
        wwxwwzx
        wwwwwzx
        .wwwwzx
        ..zzzzx
        .wwwwzx
        .wwwwzx
        ..wwz..
        """, "white", bevel=False)
    wings("swallowtail", """
        .x...x.
        x22...x
        x2222.x
        x22x22x
        .x2222x
        ..x222x
        ..x222x
        ..x222x
        ..x3h2x
        ..xx2x.
        ..x....
        .xx....
        """.replace("3", "c"), "yellow water water", bevel=False)
    wings("luna_moth", """
        ....c.c
        333.ccc
        333333d
        .33d33d
        .33333d
        ..3333d
        ..333.d
        ..332..
        ..33...
        ..33...
        ..3....
        .33....
        .3.....
        """.replace("c", "h").replace("3", "4"), "grass yellow white".replace("yellow", "sand"), bevel=False).dots([(3, 5), (12, 5)], "purple", 2)
    wings("atlas_moth", """
        b....c.
        bbb..cc
        2222.cc
        22d222c
        222dd2c
        2d2222c
        .22d22c
        .2ddd2c
        .22d22.
        .bbbbb.
        ..bbb..
        """.replace("b", "h"), "red sand orange", bevel=True)
    wings("ice_moth", """
        ..c...c
        ...c.c.
        ....333
        ...3333
        ..33333
        ..32323
        .333333
        .323233
        3333333
        3232323
        .333333
        """.replace("c", "b"), "ice water", bevel=False).dots([(6, 5), (9, 5)], "ink", 0)
    wings("star_moth", """
        ..2..2.
        11...22
        1111.23
        1111112
        .111112
        .111112
        ..11112
        .11111.
        .1111..
        ..11...
        """, "purple", bevel=True).dots([(3, 5), (12, 5), (5, 7), (10, 7), (4, 9), (11, 10), (2, 4), (13, 4)], "yellow", 3)

    def dfly(key, body, wing="ice", big=0):
        p = Px()
        w = 6 + big
        for x in range(w):
            for s in (-1, 1):
                X = 7 + s * (x + 1) if s < 0 else 8 + x + 0
                X = 7 - (x + 1) if s < 0 else 7 + x + 1
                p.dot(X, 5 - (x > 1) - (x > 3), wing, 3).dot(X, 6 - (x > 3), wing, 2)
                if x < w - 1:
                    p.dot(X, 8 + (x > 1), wing, 3).dot(X, 9 + (x > 1) - 0, wing, 2)
        for y in range(4, 15):
            p.dot(7, y, body, 2 if y % 2 else 1)
        p.dots([(6, 3), (8, 3), (7, 2), (7, 3)], body, 3).dots([(6, 5), (8, 5), (6, 6), (8, 6), (7, 5)], body, 2)
        p.dots([(6, 2), (8, 2)], "ink", 0)
        if big:
            p.dots([(6, 7), (8, 7), (6, 4), (8, 4)], body, 2).dots([(1, 3), (13, 3), (2, 10), (12, 10)], "yellow", 2)
            p.dots([(7, 9), (7, 12), (6, 14), (8, 14)], "yellow", 2)
        fin(key, p)

    dfly("dragonfly", "grass")
    dfly("red_dragonfly", "red", "white")
    dfly("giant_dragonfly", "teal", "orange", 1)
    it("damselfly", """
        .......bbb
        .....bbbbbb
        ...bbbbbbb
        22.bbbbbb
        x223bb
        223333222
        .1.3..322222
        ..1.1....22222
        .1..1.......22
        """, "water ice", bevel=False)
    it("firefly", """
        ...x....x
        ....x..x
        ....2222
        ..xx2xx2xx
        .xxxxx1xxxx
        .x1xxx1xxxx
        .x1xxx1xxxx
        .xxxxx1xxxx
        ..xxxx1xxx
        ..bbbbbbbb
        ..bbbccbbb
        ...bbbbbb
        ....bbbb
        """.replace("b", "d").replace("c", "d"), "red yellow", bevel=False)
    for (x, y), v in list(I["firefly"].p.items()):
        if v[0] == "yellow" and v[1] == 3 and (x < 5 or y > 12):
            I["firefly"].dot(x, y, "yellow", 2)
    # beetles and friends, from above
    it("ladybug", """
        ....x.x
        ...xxxxx
        ..xwxxxwx
        ..2222222
        .222212222
        .2xx212xx2
        22xx212xx22
        22222122222
        2222212222
        .2xx212xx2
        .222212222
        ..2221222
        """.replace("2222212222\n        .2xx212xx2\n        .222", "22222122222\n        .2xx212xx2\n        .222").replace(".222212222", ".222212222"), "red")
    it("honeybee", """
        ........bb.bb
        .......bbbbbb
        .......bbbbb
        ...3333xbbb
        ..x333xx33x
        .xx33xx33xx3
        xwx33xx33xx3x
        .xx33xx33xx3
        ..x333x33xx
        ...x.x..x
        """.replace("3", "2").replace("b", "d"), "orange ice", bevel=False).tint({"orange": "yellow"})
    it("bumblebee", """
        ....bb..bbb
        ...bbbbbbbb
        ....bbbbbb
        ...22xxx2w
        ..222xxx2ww
        .x222xxx2wwx
        xx222xxx2wwx
        wx222xxx2wwx
        xx222xxx2wwx
        .x222xxx2ww
        ..222xxx2w
        ...x..x.x
        """.replace("b", "c"), "yellow ice", bevel=False)
    it("grasshopper", """
        0............
        .0.........0
        ..0.......020
        ..2222...02.0
        .22x222222..0
        .2222222333.2.0
        ..22222233333.0
        ...0.0.2222..0.0
        ..0..0......0
        .0...0.....00
        """, "grass")
    it("cricket", """
        0..........0
        .0........020
        ..0......02.0
        ..2222..02..0
        .22x2222223.0
        .2222233332..0.0
        ..222222222..00
        ...0..0..0...0
        ..0...0..0....0
        """, "brown")
    it("cave_cricket", """
        .000......000
        0...0....0...0
        .....0..0
        ....ccccc
        .ccccccccc.0
        .cxcccdddc0.0
        .cccccccccc..0
        ..ccccccccc..0
        ...0..0..0.0..0
        ..0..0..0..0..0
        .0..0...0..0..0
        """, "brown sand")
    it("mantis", """
        ..0...0
        ...0.0
        ..22222
        ..x222x
        ...222
        .22.22.22
        .2.0220.2
        .20222.02
        ..0222
        ....222
        ...02222
        ..0..2222
        .0..0.2222
        0..0...222
        """, "grass")
    it("orchid_mantis", """
        ...0...0
        ....0.0
        ...22222
        ...x222x
        ....222
        .22.222.22
        .222222222
        ..2222222
        .00.222.00
        222.222.222
        .222222222
        .22.222.22
        .0..222..0
        .....2
        """, "pink")
    it("stick_insect", """
        ...........0.0
        ............2
        ...0.......22.0
        ....0.....22.0
        .....0...22.0
        ......0.22
        .00....22
        ...0..22.00
        ....022....0
        ....22.0...0
        ...22...0
        ..22.0..0
        .22...0
        .2....0
        """, "wood")
    p = it("leaf_insect", """
        ....0.0
        .....2
        ....222
        .22.222.22
        ..2222222
        0.2222222.0
        .022222220
        .222222222
        22222222222
        .222222222
        0.2222222.0
        0..22222..0
        ....222
        .....2
        """, "grass")
    p.line(7, 5, 7, 12, "grass", 1).dots([(6, 8), (8, 8), (5, 7), (9, 7), (6, 11), (8, 11)], "grass", 1)
    it("cicada", """
        ...33333
        ..x33333x
        ..3333333
        ..2222222
        .b33333b
        bbb333bbb
        bbb222bbb
        bbb333bbb
        bbb222bbb
        bb.333.bb
        bb.222.bb
        .b..3..b
        """.replace(".b33333b", ".bb333bb").replace("b", "c"), "forest ice", bevel=False)
    it("stag_beetle", """
        ..2.....2
        .22.2.2.22
        .2.22.22.2
        .22.....22
        ..22...22
        ....222
        0..22222..0
        .0.22222.0
        ...11111
        .022222220
        0.2221222.0
        ..2221222
        .022212220
        0..22122..0
        ....222
        """, "brown")
    it("rhino_beetle", """
        .....2.2
        .....222
        ......2
        ......2
        ....22222
        0..2222222..0
        .0.2222222.0
        ...1111111
        ..222212222
        .02222122220
        0.222212222.0
        ..222212222
        .0.2221222.0
        0...22122...0
        """, "wood")
    it("scarab", """
        ..2.2.2.2
        ..2222222
        0..22222..0
        .0.22222.0
        ..2222222
        .222222222
        .111111111
        02222122220
        .222212222
        .222212222
        02222122220
        0.2221222.0
        ...22122
        """, "teal")
    p = Px().ell(7.5, 9, 4.6, 5, "teal", 1, 3)
    for (x, y), v in list(p.p.items()):
        r = "purple" if y > 11 else "teal" if y > 8 else "grass" if y > 6 else "yellow"
        p.dot(x, y, r, min(v[1], 3))
    p.line(8, 6, 8, 13, "ink", 0).ell(7.5, 4, 2.6, 1.6, "purple", 1, 2).dots([(5, 1), (10, 1), (6, 2), (9, 2)], "ink", 0)
    fin("jewel_beetle", p.dots([(2, 7), (2, 10), (3, 13), (13, 7), (13, 10), (12, 13)], "ink", 0))
    p = Px().ell(10, 9, 4.6, 4.6, "wood", 1, 3).dots([(9, 7), (12, 8), (10, 11), (8, 10), (12, 11)], "wood", 0).outline()
    q = Px().ell(4, 10, 2.6, 3, "ink", 0, 1).dots([(3, 8), (4, 8)], "ink", 3)
    q.line(5, 8, 7, 6, "ink", 0).line(5, 12, 7, 13, "ink", 0).line(3, 13, 2, 14, "ink", 0).dots([(2, 6), (3, 7)], "ink", 0)
    put("dung_beetle", p.blit(q.outline()))
    p = Px().ell(6.5, 7, 4.6, 4.6, "orange", 1, 3).dots([(6, 7), (7, 7), (7, 6), (5, 6), (5, 8), (6, 9), (8, 9), (9, 8), (9, 6), (8, 4), (6, 4), (4, 5)], "orange", 1)
    p.outline().s("..........3.3\n..........x.x\n..........3.3\n..........333\n1........3333\n3333333333333\n.33333333332", "sand", 1, 7)
    fin("snail", p)
    it("caterpillar", """
        .............x.x
        ............x.x
        ...........3333
        ..333......3wx3
        .33333....33333
        333.333..33333
        333..3333333
        33....33333
        1......1.1
        """.replace(".............x.x", "...........x..x"), "grass", bevel=True).dots([(3, 6), (7, 10), (10, 9)], "yellow", 2)
    it("pill_bug", """
        .....33333
        ...332332332
        ..33233233233
        .332332332332
        3323323323323
        3323323323323x
        33233233233233
        .1.1.1.1.1.1
        """, "basalt", bevel=True)
    p = Px().ell(9, 6.4, 4.8, 4.8, "pink", 1, 3).line(5, 4, 12, 4, "pink", 1).line(5, 7, 13, 8, "pink", 1).outline()
    p.s("""
        ..x.x
        ..3.3
        .33333
        3333333
        33.3333.33
        3.33.3.3.3
        ..3..3.3..3
        """, "orange", 1, 8)
    fin("hermit_crab", p)
    it("sand_flea", """
        .0..0
        ..0222222
        .22322322
        0x2322322
        .22322322
        2223223222
        .2232232222
        ..0.0.0..222
        .0.0.0....2
        """, "stone")
    it("water_strider", """
        0............0
        .0..........0
        ..0........0
        ...0..22..0
        ....022220
        .....2222
        ..000.22.000
        00...2222...00
        ....022220
        ...0..22..0
        ..0...22...0
        .0....22....0
        0............0
        """, "brown")
    p = Px().ell(7.5, 8, 4, 5.6, "ink", 1, 2).line(8, 5, 8, 13, "ink", 0)
    p.line(4, 7, 4, 10, "yellow", 1).line(11, 7, 11, 10, "yellow", 1).dots([(5, 5), (10, 5), (5, 11), (10, 11), (5, 12), (9, 12)], "yellow", 1)
    p.dots([(2, 6), (1, 5), (13, 6), (14, 5), (2, 10), (1, 11), (1, 12), (0, 13), (13, 10), (14, 11), (14, 12), (15, 13)], "ink", 1)
    fin("diving_beetle", p)
    it("scorpion", """
        .......2222
        ......2...22
        ......0....2
        ...........22
        22..22.....22
        2.2.2.2....22
        22..22....22
        .2..2..2222
        .22.2222222
        ..222222222
        ..2x2x22222
        ...2222220.0
        ..0.0.0.0.0.0
        .0.0.0.0.0
        """, "red")
    it("tarantula", """
        ..0.......0
        .0.0.....0.0
        0...0...0...0
        0.0.x222x.0.0
        .0.0222220.0
        0..2222222..0
        .002222222000
        0..2222222..0
        .00222222200
        0.022222220.0
        0.0.22222.0.0
        .0...222...0
        """, "brown").dots([(7, 9), (9, 9), (8, 11), (8, 7)], "orange", 2)
    it("snow_flea", """
        ..0...0
        ...0.0
        ..22222
        .2x222x2
        .2222222
        022222220
        .2222222
        022222220
        0.22222.0
        .0.0.0.0
        """, "ice")
    p = Px()
    for i, (x, y) in enumerate(((3, 4), (5, 5), (6, 7), (7, 9), (9, 10), (11, 10), (13, 8))):
        p.blit(Px().ell(x, y, 1.6, 1.6, "teal" if i < 5 else "yellow", 2, 3))
    p.outline()
    fin("glow_worm", p.dots([(2, 3)], "ink", 0).dots([(14, 5), (15, 8), (14, 11), (11, 13)], "yellow", 2))
    p = Px().ell(7.5, 9, 4.8, 5, "basalt", 0, 1).ell(7.5, 4, 2.6, 1.6, "basalt", 0, 1)
    p.line(8, 6, 8, 13, "orange", 2).dots([(5, 7), (6, 8), (5, 9), (4, 10), (6, 11), (10, 7), (9, 8), (11, 9), (10, 10), (10, 12)], "orange", 2)
    p.dots([(6, 9), (10, 11), (5, 12), (10, 8)], "yellow", 2).dots([(5, 1), (10, 1), (2, 7), (2, 11), (13, 7), (13, 11)], "ink", 0)
    fin("ember_beetle", p)
    p = I["scarab"].copy().tint({"teal": "yellow"}).light(-0)
    q = Px().blit(p)
    for (x, y), v in list(q.p.items()):
        if v[0] == "yellow" and v[1] == 0:
            q.dot(x, y, "wood", 1)
    put("golden_scarab", q.dots([(1, 2), (14, 2), (14, 3), (13, 2), (15, 2), (14, 1), (1, 13)], "yellow", 3).dots([(8, 4), (7, 4)], "red", 2))


def build():
    fishes(), bugs()
