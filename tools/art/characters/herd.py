"""The herd: knee-high wild little dinosaurs in six coats. Three drawings by hand per kind and age, recoloured.

They are animals, not neighbours: small heads, dot eyes, no clothes. Frames are 24x24 with the feet at (12, 21), as for companions:
column 0 stands, 0-3 walk (the client also shows column 1 now and then while they stand).
"""
from kit import INK, WHITE, Canvas, lines, mix, ramp

DIRS = ("down", "up", "side")
KINDS = ("tuftback", "quillhen", "dapplebill")
COATS = ("cream", "russet", "slate", "moss", "dawn", "dusk")

# coat -> fur ramp (outline, dark, mid, light, highlight), pale parts (shade, light), markings (dark, light), skin of legs and bills (dark, light)
FUR = {
    "cream": ("wood:1 sand:0.6 sand:1.4 sand:2.3 sand:3", "sand:3 white:3", "wood:2 wood:3", "brown:2 brown:3"),
    "russet": ("wood:0 orange:0 orange:1 orange:1.6 orange:2.4", "orange:3 sand:3", "wood:0.6 orange:0.3", "brown:1 brown:2"),
    "slate": ("ink:0 stone:0.4 stone:1 stone:1.7 stone:2.7", "stone:3 stone:4", "stone:0 ink:1", "ink:1 ink:2"),
    "moss": ("forest:0 forest:0.5 forest:1.3 forest:2.2 forest:3", "sand:2 sand:3", "forest:0 forest:0.4", "wood:1 wood:2"),
    "dawn": ("pink:0 pink:1.3 pink:2 pink:2.7 yellow:3", "yellow:2.6 yellow:3", "orange:2 orange:3", "orange:1 orange:2"),
    "dusk": ("ink:0 purple:0.3 purple:1 purple:1.8 purple:2.8", "pink:2 pink:3", "purple:0 ink:0.6", "ink:1 ink:2"),
}

# Letters: 1-4 fur dark to highlight; m n pale parts light and shade; w horn; a b markings dark and light; o p skin light and dark; k eye (side) and nose;
# e big front eyes, whose top left pixel shines; 0 the line round a head in front of its body.
# Each entry: body drawing, its top left corner, then the feet as (x, which) pairs; `which` 0 and 1 step in turn.
ART = {
    ("tuftback", "side"): ("""
.......4..4...........
.....443.434..........
...4433343334..44.4...
..43333433333244444...
.4332333323314434444..
4.332333233324343434..
342332333323143434344.
3432333233331434343434
.42332333323234343434w
..3323332333143m43m4mm
..232332332322m4mmm4mk
..23223323322.nmmmmmmm
..12.2221.232..nnnnnn.
...1..21..1.2...nnn...
""", (1, 6), ((5, 0), (8, 1), (12, 1), (15, 0))),
    ("tuftback", "down"): ("""
.....4.
...443.
..44333
.433334
.334343
4343434
3344343
334ee33
333eemm
23meemm
23mmmmk
233mmnk
.2322nn
.12.2nn
.1..1..
""", (5, 5), ((7, 0), (15, 1))),
    ("tuftback", "up"): ("""
.....4.
...4433
..43343
.433333
.334332
4333323
3332333
3323332
3233323
2332344
2323433
.223433
.232343
.12.134
.1..2.1
""", (5, 5), ((7, 0), (15, 1))),
    ("quillhen", "side"): ("""
...b..b.............
.b.4.b4.b...........
.4b34343.4....b.....
b.34343434...bb.b...
43b343433434..444...
.434343b4333.34mm4..
..b43433b3433.4kmoo.
...434343333333mmooo
....b34334333334.o..
.....2333343333mm...
......223333333mm...
.......222333nmm....
.........222222.....
""", (2, 5), ((11, 0), (14, 1))),
    ("quillhen", "down"): ("""
....b...b
.b..4.b.4
.4b.3.4.3
b.3b3b3b3
4b3b00000
.43044433
b30433333
b303ee333
.303eemmo
.203eemoo
..0mmmmop
..200mmmo
...230000
....23mmm
""", (4, 4), ((10, 0), (14, 1))),
    ("quillhen", "up"): ("""
.......bb
......344
..b.b.333
..4.4.b.b
b.3.3.4.4
433333333
.34b4b434
.b3343433
..3434343
..4b3b4b3
...343434
...233333
....23232
.....2222
""", (4, 4), ((10, 0), (14, 1))),
    ("dapplebill", "side"): ("""
............3443....
...........344333...
...........343k33...
43.........333333oo.
.334...444.33333oooo
.23344443333333oooo.
..334333333bb333.p..
..33bb33333bb33mm...
.43bbbb33333333mm...
.333bb333bb3333mm...
.3333333bbbb333mm...
..2333333bb333nm....
...222222223nnn.....
""", (2, 5), ((7, 0), (9, 1), (13, 1), (15, 0))),
    ("dapplebill", "down"): ("""
...3444
..34433
.343333
.3ee333
.3eemoo
.3eemoo
.mmoooo
.0mpppp
4300000
3bb3mmm
333bmmm
2333nmm
.223nnn
""", (5, 5), ((7, 0), (15, 1))),
    ("dapplebill", "up"): ("""
...344443...
..34433333..
..33333bb3..
..33bb3bb3..
..33bb3333..
..23333332..
.4444333333.
4333444333b3
4bb344433bbb
bbbb344333b3
3bb323443333
233332333332
.2222233222.
""", (6, 5), ((7, 0), (15, 1))),
}
ART |= {
    ("tuftback", "side", "baby"): ("""
...4.4......
..43.344.4..
.4333324444.
.33233143434
233233243434
23332314m4mw
.22322.mmmmk
..12.2..nnn.
""", (6, 10), ((8, 0), (13, 1))),
    ("tuftback", "down", "baby"): ("""
..4.4
.4344
.3334
43433
3ee33
3eemm
3eemk
3mmmm
.2mnn
""", (7, 9), ((9, 0), (14, 1))),
    ("tuftback", "up", "baby"): ("""
..4.4
.4344
.4334
43433
33323
33233
32332
23334
.2222
""", (7, 9), ((9, 0), (14, 1))),
    ("quillhen", "side", "baby"): ("""
......b..
.....344.
4....34k.
34..3333o
.33343333
.2334333.
..22333m.
...22nm..
""", (7, 10), ((10, 0), (12, 1))),
    ("quillhen", "down", "baby"): ("""
....b.
..b.44
..4443
.44333
.3ee33
.3eemm
33eemo
.3mmoo
333mmp
..2mmm
""", (7, 8), ((10, 0), (14, 1))),
    ("quillhen", "up", "baby"): ("""
....b.
..b.44
..4443
.44333
.33333
.33333
333323
.33244
333b4b
..2222
""", (7, 8), ((10, 0), (14, 1))),
    ("dapplebill", "side", "baby"): ("""
......344..
......34k3.
4.....3333oo
.34444333oo.
.23bb33333..
..3333333m..
..33bb333m..
..222222nn..
""", (6, 10), ((9, 0), (12, 1))),
    ("dapplebill", "down", "baby"): ("""
..344
.3443
33333
3ee33
3eemo
3eemo
mmooo
3mppp
.2bmm
""", (7, 9), ((9, 0), (14, 1))),
    ("dapplebill", "up", "baby"): ("""
..344
.3443
.3333
33333
33333
3bb33
3bb3b
333bb
.2222
""", (7, 9), ((9, 0), (14, 1))),
}


def whole(kind, art, d):
    """Left half -> whole drawing for the front and back views (quillhens have a middle column).
    Wide ones are drawn whole."""
    ls = lines(art)
    w = max(map(len, ls))
    if d == "side" or w > 9:
        return ls
    ls = [r.ljust(w, ".") for r in ls]
    return [r + r[::-1] if kind != "quillhen" else r + r[-2::-1] for r in ls]


def frame(kind, coat, d, baby, f):
    art, (x0, y0), feet = ART[(kind, d, "baby") if baby else (kind, d)]
    fur, pale, mark, skin = FUR[coat]
    r = ramp(fur)
    own = {"m": pale, "n": pale, "a": mark, "b": mark, "o": skin, "p": skin}
    cmap = {**{str(i): r[i] for i in range(1, 5)}, "n": pale.split()[0], "m": pale.split()[1], "a": mark.split()[0], "b": mark.split()[1],
            "p": skin.split()[0], "o": skin.split()[1], "k": "ink:0", "w": "white:3", "e": INK, "0": mix(r[0], r[1], .3)}
    bob = -(f % 2)
    cv = Canvas(24)
    lo, hi = skin.split()
    sk = ramp(" ".join([fur.split()[0], lo, lo, hi, hi]))
    for x, w in feet:       # legs first, so that the coat hangs over them
        lift = 1 if f == (1 if w else 3) else 0
        step = 0 if d != "side" else {0: 0, 1: 1, 2: 0, 3: -1}[f] * (1 if w else -1)
        n = 1 if kind == "quillhen" else 2
        for y in range(15, 21 - lift):
            for i in range(n):
                cv.px[x + step + i, y] = sk[3 if i == 0 else 1]
                cv.own[x + step + i, y] = sk
        toe = 20 - lift
        if kind == "quillhen":
            for i in ((0, 1) if d == "side" else (0,) if baby else (-1, 0, 1)):
                cv.px[x + step + i, toe], cv.own[x + step + i, toe] = sk[3], sk
    rows = whole(kind, art, d)
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if ch in " .":
                continue
            p = (x0 + i, y0 + j + bob)
            v = WHITE if ch == "e" and row[i - 1] != "e" and rows[j - 1][i] != "e" else cmap[ch]
            cv.flat({p}, v)
            cv.own[p] = r
    return cv.finish().image()


def sprites():
    """key -> four frames"""
    out = {}
    for k in KINDS:
        for c, coat in enumerate(COATS):
            for baby in (False, True):
                for d in DIRS:
                    out[f"herd_{k}_{c}_{'baby_' if baby else ''}{d}"] = [frame(k, coat, d, baby, f) for f in range(4)]
    return out
