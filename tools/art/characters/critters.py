"""World sprites: bugs, ambient critters, companions, fish shadows, dig spot. Everything faces right."""
from kit import INK, WHITE, Canvas, Image, c, col, ell, limb, lines, ramp, rows, spans


OFF = 12     # room around the ASCII drawings for horns and dung


# ------------------------------------------------------------------------------- ascii creatures
def draw(art, cmap, line, legs=None):
    """ASCII art -> canvas. `line`: outline colour. Lower-case l / characters in `legs` stay thin."""
    cv = Canvas(56)
    own = [col(line)] * 5
    for j, r in enumerate(lines(art)):
        for i, ch in enumerate(r):
            if ch in " .":
                continue
            v = cmap[ch] if ch in cmap else {"k": "ink:0", "w": "white:3", "l": line}[ch]
            cv.px[i + OFF, j + OFF] = col(v) if isinstance(v, str) else v
            cv.own[i + OFF, j + OFF] = False if ch in "l" + (legs or "") else own
    return cv


def pack(cvs, fps=6, lift=0):
    """Common crop; anchored at the bottom centre (lift: hover height)."""
    ims = [cv.finish(False).image() for cv in cvs]
    boxes = [im.getbbox() for im in ims]
    x0, y0 = min(b[0] for b in boxes), min(b[1] for b in boxes)
    x1, y1 = max(b[2] for b in boxes), max(b[3] for b in boxes)
    ims = [im.crop((x0, y0, x1, y1)) for im in ims]
    return ims, (x1 - x0) // 2, y1 - y0 - 1 + lift, fps


FLY = ["""
.AA.....AA.
AaaA.k.AaaA
AaaaAkAaaaA
.AaaAkAaaA.
..AAAkAAA..
.BbbBkBbbB.
.BbB.k.BbB.
..B.....B..
""", """
...........
...A.k.A...
..AaAkAaA..
..AaAkAaA..
...AAkAA...
...BbkbB...
...BbkbB...
....B.B....
"""]
BIGFLY = ["""
.AAA.......AAA.
AaaaA.....AaaaA
AadaaA.k.AaadaA
AaaaaaAkAaaaaaA
.AAaaaAkAaaaAA.
...AAAAkAAAA...
..BbbbBkBbbbB..
.BbdbB.k.BbdbB.
.BbbB..k..BbbB.
..BB.......BB..
""", """
...............
...A.......A...
..AaA..k..AaA..
..AdaA.k.AadA..
..AaaaAkAaaaA..
...AAAAkAAAA...
...BbbBkBbbB...
...BdB.k.BdB...
...BbB.k.BbB...
....B.....B....
"""]
TAILS = ["""
.AAA.......AAA.
AaaaA..k..AaaaA
AadaaA.k.AaadaA
.AaaaaAkAaaaaA.
..AAAaAkAaAAA..
...BbbBkBbbB...
...BbB.k.BbB...
...BB.....BB...
..BB.......BB..
..B.........B..
""", """
...............
...A...k...A...
..AaA..k..AaA..
..AdaA.k.AadA..
...AAaAkAaAA...
...BbbBkBbbB...
....BB.k.BB....
....BB...BB....
....B.....B....
....B.....B....
"""]
BEETLE = ["""
...l...l...
...lHHHl...
l..HHhHH..l
.lAaAcAaAl.
..AaAcAAA..
llAaAcAAAll
..AAAcAAA..
.lAAAcAAAl.
l..AAcAA..l
""", """
..l.....l..
...lHHHl...
...HHhHH...
llAaAcAaAll
..AaAcAAA..
.lAaAcAAAl.
l.AAAcAAA.l
..AAAcAAA..
.l.AAcAA.l.
"""]
DRAGON = ["""
.vVv..k..vVv.
vVVVVvkvVVVVv
.vvVVVkVVVvv.
...vvvAvvv...
.vVVVvaBvVVVv
vVVvv.a..vvVV
.....vA......
......a......
......A......
......a......
......A......
""".replace("vaBv", "vav"), """
......k......
vVv...k...vVv
vVVVv.k.vVVVv
.vVVVvkvVVVv.
..vvVVAVVvv..
...vVVaVVv...
..vVVvAvVVv..
..vvv.a.vvv..
......A......
......a......
......A......
"""]
BEE = ["""
...vv.vv..
..vVVvVVv.
...vVVVv..
.AAkAAkAAk
lAakaakAkw
.AAkAAkAAk
...l..l...
""", """
..........
.vv...vv..
.vVVvVVv..
.AAkAAkAAk
lAakaakAkw
.AAkAAkAAk
..l..l....
"""]
HOPPER = ["""
...........l.l
.......A...lA.
......AAA..AkA
.AAAAAAaAAAAAA
AAaaaaAaAAaaA.
.AAAAAA.AAA...
.....AA..l.l..
......A...l.l.
""", """
..........l..l
.......A...lA.
......AaA..AkA
.AAAAAAaAAAAAA
AAaaaaAaAAaaA.
.AAAAAA.AAA...
....AA..l..l..
.....AA.l...l.
"""]
MANTIS = ["""
.......l..l
........AA.
.......AkAk
........AA.
.......AA..
......AA.aa
.....AAaa.a
..AAAAA.aa.
.AaaaAA....
AaaaAlAl...
AAAl..l.l..
...l..l..l.
""", """
........l.l
........AA.
.......AkAk
........AA.
.......AAaa
......AAa.a
.....AAAaa.
..AAAAA....
.AaaaAA....
AaaaAlAl...
AAA.l.l.l..
....l.l..l.
"""]


def table():
    """id -> (frames, ox, oy, fps)"""
    o = {}

    def fly(k, A, a, B, b, line, art=FLY, d="white:3", lift=5):
        o["bug_" + k] = pack([draw(f, {"A": A, "a": a, "B": B, "b": b, "d": d}, line) for f in art], 6, lift)

    fly("cabbage_white", "white:1", "white:3", "white:1", "white:2", "ink:3")
    fly("monarch", "ink:0", "orange:2", "ink:0", "orange:3", "ink:0", BIGFLY)
    fly("blue_morpho", "water:0", "water:3", "water:0", "water:2", "ink:0", BIGFLY)
    fly("swallowtail", "ink:0", "yellow:2", "ink:0", "yellow:2", "ink:0", TAILS, "water:2")
    fly("luna_moth", "grass:3", "grass:4", "grass:3", "grass:4", "forest:1", TAILS, "pink:2")
    fly("atlas_moth", "wood:1", "orange:1", "wood:1", "orange:2", "wood:0", BIGFLY, "yellow:3")
    fly("ice_moth", "ice:0", "ice:2", "ice:1", "ice:3", "water:0", BIGFLY)
    fly("star_moth", "purple:0", "purple:1", "purple:0", "purple:2", "ink:0", BIGFLY, "yellow:2")

    def beetle(k, H, h, A, a, ck, line, fix=None, extra=None):
        fr = []
        for i, art in enumerate(BEETLE):
            cv = draw(art, {"H": H, "h": h, "A": A, "a": a, "c": ck}, line)
            if extra:
                extra(cv, i)
            fr.append(cv)
        o["bug_" + k] = pack(fr)

    def pts(cv, ps, colour, line=None):
        for x, y in ps:
            cv.px[x + OFF, y + OFF] = col(colour)
            cv.own[x + OFF, y + OFF] = [col(line)] * 5 if line else cv.own.get((x + OFF, y + OFF), False) or [INK] * 5

    beetle("ladybug", "ink:0", "ink:1", "red:2", "red:3", "red:1", "ink:0",
           extra=lambda cv, i: pts(cv, [(3, 5), (7, 4), (4, 7), (7, 7)], "ink:0"))
    beetle("jewel_beetle", "teal:1", "teal:2", "teal:2", "teal:3", "purple:1", "teal:0",
           extra=lambda cv, i: pts(cv, [(7, 4), (7, 5), (8, 5), (7, 6)], "pink:2"))
    beetle("scarab", "water:0", "water:1", "water:1", "water:2", "water:0", "ink:0")
    beetle("golden_scarab", "yellow:1", "yellow:3", "yellow:2", "yellow:3", "yellow:0", "wood:1")
    beetle("diving_beetle", "wood:0", "wood:1", "forest:1", "forest:3", "forest:0", "ink:0",
           extra=lambda cv, i: pts(cv, [(2, 4), (2, 5), (8, 4), (8, 5), (2, 6), (8, 6)], "yellow:1"))
    beetle("ember_beetle", "basalt:1", "basalt:2", "basalt:0", "basalt:2", "orange:2", "basalt:0",
           extra=lambda cv, i: pts(cv, [(3, 5), (4, 6), (7, 4), (8, 5), (4, 4), (7, 7)], "orange:2" if i else "yellow:2"))
    beetle("firefly", "red:1", "red:2", "ink:0", "ink:2", "ink:1", "ink:0",
           extra=lambda cv, i: pts(cv, [(x, y) for y in (7, 8) for x in range(4, 7)], "yellow:3" if i else "yellow:2"))
    o["bug_firefly"] = (*o["bug_firefly"][:2], o["bug_firefly"][2] + 4, 6)

    def stag(cv, i):
        pts(cv, [(3, 0), (2, -1), (2, -2), (3, -3), (7, 0), (8, -1), (8, -2), (7, -3)], "wood:1", "ink:0")

    def rhino(cv, i):
        pts(cv, [(5, 0), (5, -1), (5, -2), (4, -3), (6, -3), (5, -3)], "wood:0", "ink:0")

    beetle("stag_beetle", "wood:0", "wood:1", "wood:1", "wood:3", "wood:0", "ink:0", extra=stag)
    beetle("rhino_beetle", "red:0", "red:1", "red:1", "red:2", "red:0", "ink:0", extra=rhino)

    def dung(cv, i):
        for x, y in ell(5.5, -3.5, 4.2, 4):
            v = "wood:3" if x + y < 0 else "wood:2" if x + y < 5 else "wood:1"
            pts(cv, [(x, y)], v, "wood:0")
        pts(cv, [(4 + 2 * i, -4), (7 - 3 * i, -2)], "wood:1", "wood:0")

    beetle("dung_beetle", "ink:0", "ink:1", "ink:1", "ink:3", "ink:0", "ink:0", extra=dung)

    def dragon(k, A, a, V, v, art=DRAGON, big=False):
        fr = []
        for art_ in art:
            cv = draw(art_, {"A": A, "a": a, "V": V, "v": v, "B": a}, "ink:1", "vV")
            pts(cv, [(5, 0), (7, 0)], A, "ink:1")
            if big:
                for j in range(11, 14):
                    pts(cv, [(6, j)], A if j % 2 else a, "ink:1")
                pts(cv, [(5, 4), (7, 4), (5, 3), (7, 3), (5, 13), (7, 13)], A, "ink:1")
            fr.append(cv)
        o["bug_" + k] = pack(fr, 6, 5)

    dragon("dragonfly", "water:1", "water:3", "ice:3", "ice:1")
    dragon("red_dragonfly", "red:1", "red:3", "white:3", "pink:3")
    dragon("damselfly", "teal:1", "teal:3", "ink:2", "ink:1")
    dragon("giant_dragonfly", "forest:0", "grass:3", "yellow:3", "yellow:1", big=True)

    for k, A, a in (("honeybee", "yellow:2", "yellow:3"), ("bumblebee", "yellow:1", "yellow:2")):
        fr = []
        for art in BEE:
            cv = draw(art, {"A": A, "a": a, "V": "ice:3", "v": "ice:1"}, "ink:0", "vV")
            if k == "bumblebee":
                pts(cv, [(x, y) for y in (2, 6) for x in range(2, 8)] + [(0, 3), (0, 5)], A, "ink:0")
                pts(cv, [(3, 2), (3, 6), (6, 2), (6, 6)], "ink:0", "ink:0")
                pts(cv, [(0, 3), (0, 4), (0, 5), (1, 4)], "white:2", "ink:0")
            fr.append(cv)
        o["bug_" + k] = pack(fr, 6, 5)

    for k, A, a, ln in (("grasshopper", "grass:2", "grass:4", "grass:0"), ("cricket", "wood:1", "wood:3", "wood:0"),
                        ("cave_cricket", "sand:1", "sand:3", "wood:1")):
        o["bug_" + k] = pack([draw(f, {"A": A, "a": a}, ln) for f in HOPPER])
    o["bug_mantis"] = pack([draw(f, {"A": "grass:2", "a": "grass:4"}, "grass:0") for f in MANTIS])

    def orchid(f, i):
        cv = draw(f, {"A": "pink:3", "a": "white:3"}, "pink:1")
        pts(cv, [(0, 8), (0, 9), (1, 10), (4, 6)], "pink:2", "pink:1")
        return cv
    o["bug_orchid_mantis"] = pack([orchid(f, i) for i, f in enumerate(MANTIS)])

    two = lambda k, arts, cm, line, fps=6, lift=0, legs=None: o.__setitem__(k, pack([draw(a, cm, line, legs) for a in arts], fps, lift))  # noqa: E731

    two("bug_stick_insect", ["""
..l......l....l..
..l.......l..l...
...l......l.l....
AaAAaAAAaAAAaAAk.
....l.....l...l..
...l.......l...l.
..l........l...l.
""", """
.l........l..l...
..l.......l.l....
...l......l.l....
AaAAaAAAaAAAaAAk.
....l.....l..l...
....l....l....l..
...l.....l....l..
"""], {"A": "wood:2", "a": "wood:3"}, "wood:0")
    two("bug_leaf_insect", ["""
....AAAA.....
..AAaaaaAA.l.
.AaaaBaaaaAAA
AaBBBBBBBBAkA
.AaaaBaaaaAAA
..AAaaaaAA.l.
....AAAA.....
...l..l......
""", """
....AAAA.....
..AAaaaaAAl..
.AaaaBaaaaAAA
AaBBBBBBBBAkA
.AaaaBaaaaAAA
..AAaaaaAAl..
....AAAA.....
..l..l.......
"""], {"A": "grass:2", "a": "grass:3", "B": "grass:1"}, "grass:0")
    two("bug_cicada", ["""
...AAA...
.kAAaAAk.
.AAAAAAA.
.vAaAaAv.
.vVAAAVv.
vVVaAaVVv
vVVAAAVVv
vVV.a.VVv
.v.....v.
""", """
...AAA...
.kAAaAAk.
.AAAAAAA.
vvAaAaAvv
vVVAAAVVv
vVVaAaVVv
VVVAAAVVV
vV..a..Vv
.........
"""], {"A": "forest:1", "a": "forest:3", "V": "ice:3", "v": "ice:1"}, "forest:0", legs="V")
    two("bug_snail", ["""
..........l.l
...AAAA...l.l
..AaaaAA..ss.
.AaBBBaA..sks
.AaBaBaA.sss.
.AAaaBaAsss..
..AAAAAssss..
.sssssssss...
""", """
..............
...AAAA...l.l.
..AaaaAA..l.l.
.AaBBBaA..sss.
.AaBaBaA..sks.
.AAaaBaAssss..
..AAAAAssss...
sssssssssss...
"""], {"A": "orange:1", "a": "orange:2", "B": "red:1", "s": "sand:2"}, "wood:0")
    two("bug_caterpillar", ["""
.............l.l
.AA..AA..AA.AAAA
AaaAAaaAAaaAAaak
AaaABbbBAaaAAaaA
.ll..ll..ll..ll.
""", """
.....AA......l.l
....AaaA....AAAA
.AA.AaaA.AA.Aaak
AaaABbbBAaaAAaaA
.ll......ll..ll.
"""], {"A": "grass:2", "a": "grass:4", "B": "yellow:1", "b": "yellow:2"}, "grass:0")
    two("bug_pill_bug", ["""
...AAAAAA...
.AABaBaBaAA.
AaBaBaBaBaAk
AABABABABAAAl
.l.l.l.l.l..
""", """
...AAAAAA...
.AABaBaBaAA.
AaBaBaBaBaAk
AABABABABAAAl
..l.l.l.l.l.
"""], {"A": "stone:1", "a": "stone:3", "B": "stone:0"}, "ink:0")
    two("bug_hermit_crab", ["""
...AAA.......
..AaaAA.k.k..
.AaBaaAAs.s..
.ABaaBaAsssCC
.AaaBaaAssC.C
..AAAAAssssC.
...s.s.s.s...
""", """
...AAA.......
..AaaAA.k.k.C
.AaBaaAAs.sCC
.ABaaBaAsssC.
.AaaBaaAssss.
..AAAAAsss...
..s.s.s.s....
"""], {"A": "purple:2", "a": "purple:3", "B": "purple:1", "s": "orange:2", "C": "orange:2"}, "wood:0")
    for k, A, a, ln in (("sand_flea", "sand:1", "sand:3", "wood:1"), ("snow_flea", "ice:1", "ice:3", "ice:0")):
        two("bug_" + k, ["""
..........
...AAAA..l
.AAaaaaAl.
AaaaaaAAkA
.AAAAAAAA.
.ll.l.l...
""", """
...AAAA..l
.AAaaaaAl.
AaaaaaAAkA
.AAAAAAAA.
..ll.l.l..
..........
"""], {"A": A, "a": a}, ln)
    two("bug_water_strider", ["""
l.........l
.l...A...l.
..l.kAk.l..
...lAaAl...
....AaA....
...lAaAl...
..l..A..l..
.l.......l.
l.........l
""", """
.l.......l.
.l...A...l.
..l.kAk.l..
...lAaAl...
....AaA....
...lAaAl...
.l...A...l.
l.........l
...........
"""], {"A": "ink:1", "a": "ink:3"}, "ink:0")
    two("bug_scorpion", ["""
...AAAA.......
..Aa..AA......
..k....A...CC.
......Aa..C.C.
.....Aa..AC...
.AAAAaAAAAACC.
AaaaaaaaaAkC.C
.AAAAAAAAAACC.
..l.l.l.l.....
""", """
..AAAA........
.Aa..AA.......
.k....A....CC.
......Aa..CC..
.....Aa..AC...
.AAAAaAAAAACC.
AaaaaaaaaAkCC.
.AAAAAAAAAACC.
...l.l.l.l....
"""], {"A": "red:1", "a": "red:2", "C": "red:2"}, "red:0")
    two("bug_tarantula", ["""
l...........l
.l.l.....l.l.
..l.lAAAl.l..
...lAaaaAl...
llllAaBaAllll
...lAAAAAl...
..l.kwkwk.l..
.l..AAAAA..l.
l....l.l....l
""", """
.l.........l.
.l..l...l..l.
..l.lAAAl.l..
.l.lAaaaAl.l.
l.llAaBaAll.l
...lAAAAAl...
.ll.kwkwk.ll.
l...AAAAA...l
....l...l....
"""], {"A": "brown:1", "a": "brown:2", "B": "orange:2"}, "ink:0")
    two("bug_glow_worm", ["""
...........l.l
.GG..GG..AAAA.
GggGGggGAAaakA
GggGGggGAAaaAA
.GG..GG..AAAA.
""", """
...GG......l.l
..GggG...AAAA.
.GGggGGGAAaakA
GggGGggGAAaaAA
.GG..GG..AAAA.
"""], {"A": "wood:1", "a": "wood:3", "G": "teal:2", "g": "yellow:3"}, "teal:0")

    # ------------------------------------------------------------------ ambient critters
    gull = """
.........WWW....
........WWWWW...
........WwkWOOO.
........WWWWO...
..gg...WWWWW....
.ggggggWWWWW....
gGGGgggWWWWW....
kkGGGgWWWWW.....
.kkWWWWWWW......
"""
    legs = ["....W.O...O.....\n......O...O.....\n......OO..OO....", "................\n.....O....O.....\n.....OO...OO....",
            "....W..O.O......\n.......O.O......\n.......OOOO.....", "................\n......O..O......\n......OO.OO....."]
    two("seagull", [gull.rstrip("\n") + "\n" + g for g in legs], {"W": "white:2", "g": "stone:2", "G": "stone:3", "O": "orange:2"}, "stone:0", 5)
    crab = ["""
.C.C.......C.C.
.CCC.......CCC.
..C...k.k...C..
..CC..k.k..CC..
...CAAAAAAAC...
...AaaaaaaaA...
..AAaaaaaaAAA..
..AAAwwwwAAAA..
.A.AAAAAAAAA.A.
A..A.A...A.A..A
""", """
...............
CC...........CC
.CC...k.k...CC.
.CC...k.k...CC.
...CAAAAAAAC...
...AaaaaaaaA...
..AAaaaaaaAAA..
..AAAwwwwAAAA..
A..AAAAAAAAA..A
..A.A..A..A.A..
"""]
    two("crab_critter", [crab[0], crab[1]], {"A": "red:2", "a": "red:3", "C": "red:2"}, "red:0", 5)
    o["butterfly_critter"] = pack([draw(FLY[i], {"A": "pink:1", "a": "pink:3", "B": "purple:1", "b": "purple:3"}, "pink:0") for i in (0, 1)], 6, 6)
    frog = """
.......GG.GG.
......GkwGkwG
..GGGGGGGGGGG
.GgggGGGGGGGG
GggggGbbbbbkk
GgggGGbbbbbb.
GGGGGGbbbbb..
.GGGG.GG.GG..
"""
    frog2 = """
.......GG.GG.
......GkwGkwG
......GGGGGGG
..GGGGGGGGGGG
.GgggGbbbbbkk
GggGGGGbbbbb.
GGG.GGG.GGG..
GG...GG..GG..
"""
    up_ = "\n".join(lines(frog2))
    fr = [draw(frog, {"G": "grass:2", "g": "grass:3", "b": "grass:4"}, "grass:0") for _ in (0, 1)]
    fr.append(draw(up_ + "\n.............\n.............", {"G": "grass:2", "g": "grass:3", "b": "grass:4"}, "grass:0"))
    fr[0:2] = [draw("\n" + ".............\n.............\n" + "\n".join(lines(frog)), {"G": "grass:2", "g": "grass:3", "b": "grass:4"}, "grass:0") for _ in (0, 1)]
    for x, y in ((8, 3), (9, 3), (11, 3), (12, 3)):       # blink
        fr[1].px[x + OFF - 1, y + OFF] = col("grass:1")
    fr = [fr[0], fr[1], fr[0], fr[2]]
    o["frog"] = pack_safe(fr, 3)
    two("chick", ["""
....Yy......
...YyyYY....
...YYkYYO...
...YYYYYOO..
Y.YYYYYYY...
YYYyyyYYY...
.YyyyyYYY...
.YYYYYYYY...
..YYYYYY....
...O..O.....
...OO.OO....
""", """
............
....Yy......
...YyyYY....
...YYkYYO...
Y..YYYYYOO..
YYYYYYYYY...
.YyyyyYYY...
.YYyyyYYY...
..YYYYYY....
..O....O....
..OO...OO...
"""], {"Y": "yellow:2", "y": "yellow:3", "O": "orange:2"}, "yellow:0", 5)
    two("tiny_dino", ["""
.......GGGG...
.....OGGgGGG..
.....GGGkGGGG.
.....GGGkGGGG.
....OGGGGbbb..
G....GGGG.....
GG..OGgGbb....
.GGGGGgGbbG...
..GGGGGGbb....
....GGGGG.....
....G...G.....
....GG..GG....
""", """
..............
.......GGGG...
.....OGGgGGG..
.....GGGkGGGG.
.....GGGkGGGG.
G...OGGGGbbb..
GG...GGGG.....
.GGGOGgGbbG...
..GGGGgGbb....
....GGGGG.....
.....G.G......
.....GGGG.....
"""], {"G": "teal:2", "g": "teal:3", "b": "sand:3", "O": "orange:2"}, "teal:0", 6)
    two("sparrow", ["""
.....BBB....
....BBBBB...
....BskkBO..
....sswssO..
.B.BBsss....
BbbbBBss....
.BbbbbBs....
..BBBBss....
....l.l.....
""", """
............
.....BBB....
....BBBBB...
B...BskkB...
.b.BsswssO..
.bbbBBsssO..
.BbbbbBs....
..BBBBss....
....l.l.....
"""], {"B": "wood:1", "b": "wood:3", "s": "sand:3", "O": "yellow:1"}, "wood:0", 4)
    o["bee_critter"] = pack([draw(a, {"A": "yellow:2", "a": "yellow:3", "V": "ice:3", "v": "ice:1"}, "ink:0", "vV") for a in BEE], 8, 6)
    return o


def pack_safe(cvs, fps):
    """pack() for lists that repeat a canvas."""
    seen, ims = {}, []
    for cv in cvs:
        if id(cv) not in seen:
            seen[id(cv)] = cv.finish(False).image()
        ims.append(seen[id(cv)])
    boxes = [im.getbbox() for im in ims]
    b = (min(q[0] for q in boxes), min(q[1] for q in boxes), max(q[2] for q in boxes), max(q[3] for q in boxes))
    return [im.crop(b) for im in ims], (b[2] - b[0]) // 2, b[3] - b[1] - 1, fps


# ------------------------------------------------------------------------------------ companions
class Baby:
    """Tiny round friends, 24x24, feet at (12, 21). Head 12 wide, eyes 2x3, three-frame hop."""
    HEAD = [6, 10, 12, 12, 12, 12, 12, 10, 6]
    SIDE = [(9, 14), (7, 16), (6, 17), (6, 18), (6, 19), (6, 19), (6, 19), (7, 18), (9, 15)]
    BODY = [8, 10, 10, 10, 10, 8]
    SBODY = [(8, 14), (7, 15), (6, 16), (6, 16), (6, 16), (7, 15)]
    top = 5
    feet = True
    nod = 0         # the head, lower than it usually is
    eyes = "open"   # or shut, happy

    def __init__(self, fur, belly, accent):
        self.fur, self.belly, self.accent = fur, belly, accent

    def frames(self, d):
        out = []
        for f in range(4):
            cv = Canvas(24)
            self.f, self.bob, self.view = f, (0, -1, 0, -1)[f], d
            getattr(self, d)(cv, 12, self.top + self.bob)
            out.append(cv.finish().image())
        return out

    def eye(self, cv, x, y):
        if self.eyes != "open":
            x -= x > 13 and self.view == "down"     # both lids lean towards the middle
            y += 2 if self.eyes == "shut" else 1
            cv.flat({(x, y), (x + 1, y - (self.eyes == "happy")), (x + 2, y)}, INK)
            return
        cv.flat({(x + i, y + j) for i in (0, 1) for j in (0, 1, 2)}, INK)
        cv.dot(x, y, WHITE)

    def paws(self, cv, xs, near=True):
        if not self.feet:
            return
        for k, x in enumerate(xs):
            up = 1 if self.f == (0 if k == 0 else 2) else 0
            if self.bob:
                up = 0
            cv.part(rows(19 - up, [(x, x + 2), (x, x + 3)]), self.fur)

    def behind(self, cv, d, x, y): pass
    def over(self, cv, d, x, y): pass

    def down(self, cv, x, y):
        self.behind(cv, "down", x, y)
        self.paws(cv, (7, 13))
        b = cv.part(spans(x, y + 8, self.BODY), self.fur)
        cv.part(spans(x, y + 9, [4, 6, 6, 4]), self.belly, sep=False, clip=b)
        y += self.nod
        self.head(cv, "down", x, y)
        cv.part(spans(x, y, self.HEAD), self.fur)
        self.face(cv, x, y)
        self.over(cv, "down", x, y)

    def face(self, cv, x, y):
        cv.part(spans(x, y + 5, [6, 8, 6]), self.belly, sep=False, light=-9)
        self.eye(cv, x - 5, y + 3)
        self.eye(cv, x + 3, y + 3)
        cv.flat({(x - 6, y + 6), (x + 5, y + 6)}, "pink:2")
        cv.flat({(x - 1, y + 7), (x, y + 7)}, ramp(self.fur)[0])

    def head(self, cv, d, x, y): pass

    def up(self, cv, x, y):
        self.paws(cv, (7, 13))
        cv.part(spans(x, y + 8, self.BODY), self.fur)
        cv.part(spans(x, y, self.HEAD), self.fur)
        self.behind(cv, "up", x, y)
        self.head(cv, "up", x, y)
        self.over(cv, "up", x, y)

    def side(self, cv, x, y):
        self.behind(cv, "side", x, y)
        self.paws(cv, (7, 12))
        b = cv.part(rows(y + 8, self.SBODY), self.fur)
        cv.part(rows(y + 9, [(13, 16)] * 4), self.belly, sep=False, clip=b)
        y += self.nod
        self.head(cv, "side", x, y)
        cv.part(rows(y, self.SIDE), self.fur)
        self.face_side(cv, x, y)
        self.over(cv, "side", x, y)

    def face_side(self, cv, x, y):
        cv.part(rows(y + 5, [(16, 19), (15, 19), (14, 18)]), self.belly, sep=False, light=-9)
        self.eye(cv, 14, y + 3)
        cv.flat({(12, y + 6)}, "pink:2")
        cv.flat({(18, y + 4)}, ramp(self.fur)[0])
        cv.flat({(17, y + 7), (18, y + 7)}, ramp(self.fur)[0])

    def tail(self, cv, d, r=1.6):
        w = (0, 1, 0, -1)[self.f]
        if d == "side":
            cv.part(limb([(8, 17), (4, 17), (2, 14 + w)], r, .7), self.fur)
        elif d == "down":
            cv.part(limb([(14, 17), (19, 18), (21, 15 + w)], r, .7), self.fur)
        else:
            cv.part(limb([(12, 15), (11, 18), (7, 19 + w)], r, .7), self.fur)


class BabyRaptor(Baby):
    def behind(self, cv, d, x, y):
        self.tail(cv, d)

    def head(self, cv, d, x, y):
        cx = x if d != "side" else x - 3
        for a in (-2, 0, 2):
            cv.part(limb([(cx - .5 + a * .5, y + 1), (cx - .5 + a, y - 2 - (a == 0))], .8), self.accent)


class BabyTrike(Baby):
    top = 6

    def behind(self, cv, d, x, y):
        self.tail(cv, d)

    def head(self, cv, d, x, y):
        if d == "side":
            cv.part(ell(8.5, y + 3, 4.4, 5.6), self.accent)
            cv.part(ell(9.5, y + 3.5, 3, 4), self.belly, sep=False)
        elif d == "down":
            cv.part(spans(x, y - 3, [8, 12, 16, 18, 18, 18, 18, 18, 16, 14]), self.accent)
            cv.part(spans(x, y - 1, [10, 14, 14, 14, 14]), self.belly, sep=False)
        else:
            for a, b in ((-9, 2), (-7, -2), (-3, -4), (3, -4), (7, -2), (9, 2), (-8, 6), (8, 6)):
                cv.part(ell(x - .5 + a, y + b, 1.4, 1.4), self.accent)
            cv.part(spans(x, y - 4, [8, 14, 16, 18, 18, 18, 18, 18, 18, 18, 16, 14, 10]), self.fur)
            for a, b in ((-5, 0), (0, -2), (5, 0), (-5, 5), (5, 5), (0, 3)):
                cv.part(spans(x + a, y + b, [2, 2]), self.accent, sep=False)

    def over(self, cv, d, x, y):
        h = "sand:0 sand:2 sand:3 white:2 white:3"
        if d == "down":
            cv.part(rows(y - 2, [(7, 7), (7, 8), (7, 8)]) | rows(y - 2, [(16, 16), (15, 16), (15, 16)]), h)
            cv.part(spans(x, y + 5, [2]), h)
        elif d == "side":
            cv.part(rows(y - 2, [(17, 18), (16, 17), (15, 16)]), h)
            cv.part({(19, y + 3), (19, y + 4)}, h)


class BabyPtero(Baby):
    BEAK = "orange:0 orange:1 orange:2 orange:3 yellow:3"
    BODY = [6, 8, 8, 8, 8, 6]

    def head(self, cv, d, x, y):
        if d == "side":
            cv.part(limb([(9, y + 2), (4, y - 2)], 1.8, .7), self.accent)
        elif d == "down":
            cv.part(spans(x, y - 3, [2, 2, 4, 4]), self.accent)
        else:
            cv.part(limb([(11.5, y + 4), (11.5, y - 2)], 1.6, .8), self.accent)

    def face(self, cv, x, y):
        self.eye(cv, x - 5, y + 3)
        self.eye(cv, x + 3, y + 3)
        cv.flat({(x - 6, y + 6), (x + 5, y + 6)}, "pink:2")
        cv.part(spans(x, y + 4, [2, 4, 4, 2, 2]), self.BEAK)

    def face_side(self, cv, x, y):
        self.eye(cv, 14, y + 3)
        cv.flat({(12, y + 6)}, "pink:2")
        cv.part(rows(y + 4, [(17, 19), (17, 22), (17, 20)]), self.BEAK)

    def over(self, cv, d, x, y):
        flap = (0, -4, -2, 3)[self.f] if self.f else 0
        if d == "side":
            cv.part(limb([(10, y + 9), (4, y + 9 + flap)], 1.8, 1), "ice")
            return
        for s in (-1, 1):
            a = x + s * 5 - (s < 0)
            cv.part(limb([(a, y + 9), (a + s * 4, y + 9 + flap)], 1.8, 1), "ice")


class PupSeal(Baby):
    feet = False
    top = 8
    HEAD = [6, 10, 12, 14, 14, 14, 14, 12, 8]
    BODY = [12, 14, 14, 14, 10]
    SIDE = [(9, 15), (7, 17), (6, 18), (6, 19), (6, 19), (6, 19), (6, 19), (7, 18), (9, 15)]
    SBODY = [(6, 14), (5, 15), (4, 16), (3, 16), (4, 15)]

    def behind(self, cv, d, x, y):
        w = (0, 1, 0, -1)[self.f]
        if d == "side":
            cv.part(limb([(6, 19), (3, 16 + w)], 1.2, 1.3), self.fur)
        for s in ((-1, 1) if d != "side" else ()):
            cv.part(limb([(x + s * 6 - (s < 0), 17), (x + s * 9 - (s < 0), 19 - (s * w > 0))], 1.2, 1.2), self.fur)

    def face(self, cv, x, y):
        self.eye(cv, x - 6, y + 3)
        self.eye(cv, x + 4, y + 3)
        cv.part(spans(x, y + 5, [4, 6, 6]), self.belly, sep=False, light=-9)
        cv.flat(spans(x, y + 5, [2]), INK)
        cv.flat({(x - 2, y + 6), (x + 1, y + 6), (x - 1, y + 7), (x, y + 7)}, ramp(self.fur)[0])
        cv.flat({(x - 7, y + 6), (x + 6, y + 6)}, "pink:2")

    def face_side(self, cv, x, y):
        cv.part(rows(y + 5, [(16, 19), (15, 19), (15, 18)]), self.belly, sep=False, light=-9)
        self.eye(cv, 13, y + 3)
        cv.flat({(19, y + 4), (19, y + 5)}, INK)
        cv.flat({(11, y + 6)}, "pink:2")
        cv.flat({(17, y + 7), (18, y + 7)}, ramp(self.fur)[0])

    def over(self, cv, d, x, y):
        if d == "side":
            cv.part(limb([(11, y + 9), (13, 19 - (self.f % 2))], 1.2, 1.3), self.fur)
        if self.fur == "ice":
            return


class SnowPup(PupSeal):
    def over(self, cv, d, x, y):
        super().over(cv, d, x, y)
        cx = x if d != "side" else x + 1
        cv.part({(cx - 1, y - 1), (cx, y - 1), (cx, y - 2)}, self.fur, sep=False, light=9)
        # a snowflake on the brow
        if d == "down":
            cv.flat({(x - 1, y + 1), (x, y + 1), (x - 1, y + 2), (x, y + 2)}, "ice:1")


class PupHyrax(Baby):
    HEAD = [6, 10, 12, 14, 14, 14, 14, 12, 8]
    BODY = [10, 12, 12, 12, 12, 10]
    SBODY = [(6, 14), (5, 15), (4, 16), (4, 16), (4, 16), (5, 15)]
    top = 6

    def head(self, cv, d, x, y):
        for a in ((x - 6.5, x + 5.5) if d != "side" else ()):
            cv.part(ell(a, y + 1, 1.7, 1.7), self.fur)
            if d == "down":
                cv.dot(round(a), y + 1, "pink:1")

    def face(self, cv, x, y):
        self.eye(cv, x - 5, y + 3)
        self.eye(cv, x + 3, y + 3)
        cv.part(spans(x, y + 5, [4, 8, 6]), self.belly, sep=False, light=-9)
        cv.flat(spans(x, y + 5, [2]), INK)
        cv.flat({(x - 1, y + 7), (x, y + 7)}, WHITE)
        cv.flat({(x - 6, y + 6), (x + 5, y + 6)}, "pink:2")
        cv.flat({(x - 4, y + 1), (x + 3, y + 1)}, ramp(self.belly)[2])

    def face_side(self, cv, x, y):
        cv.part(ell(9, y + 2, 1.7, 1.7), self.fur)
        cv.dot(9, y + 2, "pink:1")
        cv.part(rows(y + 5, [(17, 19), (15, 19), (14, 18)]), self.belly, sep=False, light=-9)
        self.eye(cv, 14, y + 3)
        cv.flat({(19, y + 4), (19, y + 5)}, INK)
        cv.flat({(17, y + 7)}, WHITE)
        cv.flat({(12, y + 6)}, "pink:2")

    def over(self, cv, d, x, y):
        if d == "up":
            cv.flat(spans(x, y + 10, [2, 2]), "yellow:2")
        if d == "side":
            cv.flat({(6, y + 10), (7, y + 10)}, "yellow:2")


class Newt(Baby):
    """Long low ember salamander with a candle-flame tail."""
    HEAD = [8, 12, 14, 14, 14, 12, 8]
    SIDE = [(12, 17), (10, 19), (9, 20), (9, 21), (9, 21), (10, 21), (12, 18)]
    BODY = [8, 10, 10, 10, 8]
    SBODY = [(6, 14), (4, 15), (4, 15), (4, 15), (6, 14)]
    top = 9

    def flame(self, cv, x, y):
        h = (3, 4, 3, 5)[self.f]
        cv.part(limb([(x, y), (x + (self.f % 2), y - h)], 2, .6), "orange")
        cv.flat({(x, y), (x, y - 1)}, "yellow:3")

    def behind(self, cv, d, x, y):
        if d == "side":
            cv.part(limb([(6, 18), (3, 17), (3, 14)], 1.5, 1), self.fur)
            self.flame(cv, 3, 12)
        elif d == "down":
            cv.part(limb([(16, 18), (20, 17), (20, 14)], 1.5, 1), self.fur)
            self.flame(cv, 20, 12)
        else:
            cv.part(limb([(13, 17), (17, 19), (20, 17), (20, 14)], 1.6, 1), self.fur)
            self.flame(cv, 20, 12)

    def face(self, cv, x, y):
        cv.part(spans(x, y + 4, [10, 8, 6]), self.belly, sep=False, light=-9)
        self.eye(cv, x - 6, y + 2)
        self.eye(cv, x + 4, y + 2)
        cv.flat({(x - 2, y + 5), (x + 1, y + 5), (x - 1, y + 6), (x, y + 6)}, ramp(self.fur)[0])

    def face_side(self, cv, x, y):
        cv.part(rows(y + 4, [(16, 21), (15, 21), (14, 18)]), self.belly, sep=False, light=-9)
        self.eye(cv, 15, y + 2)
        cv.flat({(18, y + 5), (19, y + 5), (20, y + 5)}, ramp(self.fur)[0])

    def over(self, cv, d, x, y):
        pts = {"down": [(x - 3, y + 1), (x + 2, y)], "up": [(x - 3, y + 2), (x + 2, y + 1), (x, y + 4), (x - 2, y + 8), (x + 2, y + 9)],
               "side": [(12, y + 1), (8, y + 9), (11, y + 10)]}[d]
        cv.flat({(a + i, b) for a, b in pts for i in (0, 1)}, "yellow:2", clip=set(cv.px))


class Sprite(Baby):
    """A fallen star that decided to stay. Floats, twinkles, never lands."""

    def draw(self, cv, d):
        y = 3 + (0, -1, 0, 1)[self.f]
        gold = "yellow:0 yellow:1 yellow:2 yellow:3 white:3"
        m = rows(y, [(11, 12), (11, 12), (10, 13), (10, 13), (9, 14), (3, 20), (4, 19), (5, 18), (6, 17), (6, 17), (5, 18), (5, 18), (4, 19), (4, 8)])
        m |= rows(y + 13, [(15, 19)])
        m -= {(11, y + 12), (12, y + 12)}
        cv.part(m, gold)
        if d == "down":
            self.eye(cv, 8, y + 7)
            self.eye(cv, 14, y + 7)
            cv.flat({(7, y + 10), (16, y + 10)}, "pink:2")
            cv.flat({(11, y + 10), (12, y + 10)}, "wood:1")
        elif d == "side":
            self.eye(cv, 11, y + 7)
            self.eye(cv, 16, y + 7)
            cv.flat({(14, y + 10)}, "wood:1")
            cv.flat({(10, y + 10)}, "pink:2")
        tw = [(2, 2), (21, 4), (1, 15), (21, 16)]
        for k, (a, b) in enumerate(tw):
            if (k + self.f) % 4 == 0:
                cv.thin({(a, b), (a - 1, b), (a + 1, b), (a, b - 1), (a, b + 1)}, "yellow:3")
            elif (k + self.f) % 4 == 1:
                cv.thin({(a, b)}, "yellow:2")

    def down(self, cv, x, y): self.draw(cv, "down")
    def up(self, cv, x, y): self.draw(cv, "up")
    def side(self, cv, x, y): self.draw(cv, "side")


COMPANIONS = {
    "baby_raptor": BabyRaptor("jungle:0 jungle:1.5 jungle:2 jungle:2.6 jungle:3", "sand", "red"),
    "baby_trike": BabyTrike("water", "ice", "orange"),
    "baby_ptero": BabyPtero("purple", "white", "orange"),
    "seal_pup": PupSeal("stone", "white", "white"),
    "snow_pup": SnowPup("ice:0 ice:2 white:2 white:3 white:3", "white", "white"),
    "hyrax_pup": PupHyrax("yellow:0 yellow:1 yellow:1.5 yellow:2 yellow:3", "sand:0 sand:3 white:2 white:3 white:3", "yellow"),
    "ember_newt": Newt("red", "yellow", "orange"),
    "star_sprite": Sprite("yellow", "yellow", "yellow"),
}


def shadow(w, h):
    """Two-frame fish silhouette with a waving tail."""
    out = []
    ink = c("water", 0)[:3]
    for f in (0, 1):
        im = Image.new("RGBA", (w, h))
        cy = (h - 1) / 2
        L = w * .72
        m = ell(w - L / 2 - .5, cy, L / 2, h / 2 - .3)
        t = int(w - L)
        dy = 1 if f else -1
        for x in range(0, t + 2):
            k = (t + 2 - x) / (t + 2) * (h / 2 - .5)
            m |= {(x, round(cy + v + (dy if x < t else 0) * .6)) for v in [i * .5 for i in range(int(-k * 2), int(k * 2) + 1)] if abs(v) >= k * .35 or x > 1}
        for x, y in m:
            if 0 <= x < w and 0 <= y < h:
                im.putpixel((x, y), ink + (110,))
        out.append(im)
    return out


def dig_spot():
    """A little star-shaped crack in raised soil."""
    cv = draw("""
....DDDDDD....
..DDddddddDD..
.DdddkddkdddD.
.DddddkkddddD.
DddkkkkkkkkddD
.DddddkkddddD.
.DdddkddkdddD.
..DDDDDDDDDD..
""", {"D": "wood:2", "d": "wood:3", "k": "wood:0"}, "wood:1")
    return pack([cv], 0)
