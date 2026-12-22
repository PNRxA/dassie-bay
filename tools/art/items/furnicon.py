"""Inventory icons for furniture: scaled down from the placed sprites, or drawn by hand where that turns to mush."""
from furniture import beast, sprites
from havenicon import HAND as MORE
from px import Px
from reg import put

HAND = {
    # id: (rows, ramps, x, y)
    "wooden_dresser": ("""
        33333333333333
        22222222222222
        21111111111111
        21333311333311
        2122c2112c2211
        21222211222211
        21111111111111
        21333311333311
        2122c2112c2211
        21222211222211
        22222222222222
        .11........11
        """, "wood yellow", 1, 2),
    "wooden_shelf": ("""
        333333333333
        2cc0hh0mm0c1
        2cc0hh0mm0c1
        2cc0hh0mm0c1
        333333333333
        20hhh000mm01
        2hhhhh0cmm01
        20ccc00cmm01
        333333333333
        2mmmm0cc0hh1
        2mmmm0cc0hh1
        222222222222
        """, "wood red teal yellow", 2, 2),
    "wooden_bench": ("""
        33333333333333
        22222222222222
        .1..........1
        33333333333333
        22222222222222
        .1..........1
        33333333333333
        33333333333333
        11111111111111
        .22........22
        .22........22
        """, "wood", 1, 3),
    "ice_sofa": ("""
        ..3333333333
        .322222222222
        .322222222221
        .322222222221
        33322222222333
        32cccccccccc21
        32dddddddddd21
        32cccccccccc21
        32222222222221
        32222222222221
        .11........11
        """, "ice water", 1, 3),
    "piano": ("""
        33333333333333
        22222222222222
        11111111111111
        111dddddddd111
        111dadaadad111
        11111111111111
        33333333333333
        2daddadaddadd2
        2dddddddddddd2
        22222222222222
        .1..........1
        .1..........1
        """, "wood white", 1, 2),
    "telescope": ("""
        ...........33
        .........cc333
        .......cccc332
        .....33ccbbb2
        ...cc332bbb
        .33cc322b
        .332b22
        ..22.h
        ....hhh
        ....hgg
        ...hh.gg
        ...h...g
        ..hh...gg
        ..h.....g
        """, "yellow water wood", 1, 1),
    "guitar_stand": ("""
        ..........cc
        .........cccc
        .........bbc
        ........bb
        .......bb
        ...33.bb
        ..3333b22
        ..333b222
        .3332aa22
        33333aa22
        333323322
        33322222
        .322221
        ..2221
        """, "orange brown", 1, 1),
    "grandfather_clock": ("""
        ..3333
        .333333
        32222221
        3dddddd1
        3ddxddd1
        3ddxxdd1
        3dddddd1
        22222221
        .200001
        .200h01
        .200h01
        .20hhh1
        .200h01
        22222221
        """, "wood sand yellow", 4, 1),
    "writing_desk": ("""
        ..hh
        .hhhh
        .gggg......d
        ..gg.dddd..d
        ..gg.dddd.xx
        33333333333333
        22222222222222
        2222........1
        2mm2........1
        1111........1
        2222........1
        2mm2........1
        1111........1
        """, "wood white teal yellow", 1, 1),
    "loom": ("""
        33333333333333
        2.d.d.d.d.d..1
        2.d.d.d.d.d..1
        2.d.d.d.d.d..1
        33333333333333
        2.hhhhhhhhh..1
        2.ddddddddd..1
        2.mmmmmmmmm..1
        2.ddddddddd..1
        2.hhhhhhhhh..1
        22222222222222
        2............1
        22..........11
        """, "wood white teal red", 1, 1),
    "wooden_chair": ("""
        33333333
        22222222
        3......2
        33333333
        3......2
        3dddddd2
        3cccccc2
        2bbbbbb1
        33333333
        22222222
        2......1
        2......1
        2......1
        """, "wood red", 4, 1),
    "dino_chair": ("""
        ...hhh
        ..333333
        .33333332
        .3x3333x2
        .33333332
        .33222222
        .3cccccc2
        .3cccccc2
        3332222222
        3dddddddd2
        3cccccccc2
        3222222221
        .22....11
        """, "grass sand orange", 3, 1),
    "dino_bed": ("""
        ..hh..hh..hh
        ..3333333333
        ..3x333333x2
        ..3333333332
        ..3222222222
        .3sssss.sssss2
        .3ssssssssssr2
        .3mmmmmmmmmmm2
        .3mmmmmmmmmmm2
        .3llllllllllk2
        .3llllllllllk2
        .3333333333332
        .2222222222221
        """, "grass sand yellow orange white", 0, 1),
    "shell_bed": ("""
        ....33333
        ..331323133
        .33132323133
        .31323132313
        .33132323133
        ..313232313
        issssssssssssh
        irrrrrsrrrrrrh
        innnnnnnnnnnnh
        icccccccccccch
        icccccccccccch
        iiiiiiiiiiiiih
        hhhhhhhhhhhhhg
        """, "pink ice sand water white", 1, 1),
    "shell_table": ("""
        ....333333
        ..3331331333
        .333133331333
        .333313313333
        .11133cc33111
        .33331cc13333
        .333133331332
        ..3313333133
        ....222222
        .....ih
        .....ih
        ....iihh
        ...hhhhgg
        """, "white pink sand", 1, 1),
    "kitchen_stove": ("""
        .cb
        .cb..ii
        .cb.iiih
        .cb.ihhhii
        dddddhhhddd
        aaadddaaadd
        33333333333
        2r2r2r2r2r1
        2ccccccccc1
        2c00m00m0c1
        2cmmrmmrmc1
        2ccccccccc1
        11111111111
        .aa.....aa
        """, "red stone teal orange yellow", 2, 1),
    "drum_kit": ("""
        nnn........nnn
        .r..........r
        .r.dd....dd.r
        .r3333..3333r
        .r3222..3222r
        ddd3nnnnnn3ddd
        333nddddddn333
        32ndhhddhhdn22
        32ndhhhhhhdn22
        .rnddhhhhddnr
        .r.nddhhddn.r
        .r..nddddn..r
        .....nnnn
        """, "red white teal yellow stone", 1, 1),
    "bookcase": ("""
        33333333333333
        2c0hh0mc0hm0c1
        2c0hh0mc0hm0c1
        2c0hh0mc0hm0c1
        33333333333333
        2hh0cm0h0cc0m1
        2hh0cm0h0cc0m1
        2hh0cm0h0cc0m1
        33333333333333
        2mc0h0cc0m0hh1
        2mc0h0cc0m0hh1
        2mc0h0cc0m0hh1
        22222222222222
        """, "wood red teal yellow", 1, 1),
    "scarecrow": ("""
        .....333
        .....222
        ...2211111
        ....iiihh
        ....ixixh
        ....2iih2
        2ccccmcmcccc2
        2bbccmcmccbb2
        ....cmcmb
        ....mmmml
        ....mmmll
        ....2.r.2
        ......r
        ......q
        """, "yellow red sand water wood", 1, 1),
    "beach_umbrella": ("""
        ......22
        ....i2222i
        ..iii2222iii
        .3iiii222iiii1
        33iiii222iiii1
        33iiii222iiii1
        2..h..11..h..1
        ......cb
        ......cb
        ......cb
        ......cb
        ......cb
        ....nnnnnn
        ...mmmmmmmm
        """, "red wood white sand", 1, 1),
    "workbench": ("""
        11111111111111
        1h11h1h1hhh1c1
        1h11hhh1h1h1c1
        1c111c11111111
        1c111c11111111
        33333333333333
        22222222222222
        33333333333333
        11111111111111
        .22........22
        .2111111111122
        .22........22
        .22........22
        """, "wood red stone", 1, 1),
    "toy_box": ("""
        ..333333333
        ..222222222
        ..222hh2222
        ...ccchhhnnn
        ..ccccchhnxnx
        ..bccccgg.nnn
        33333333333333
        22222222222222
        222222ii222221
        22222iiii22221
        222222ii222221
        22222i22i22221
        11111111111111
        """, "water red yellow brown", 1, 1),
    "kopje_seat": ("""
        ...33333
        ..3333332
        .333333221
        .333332221
        .332222211
        .32ddddcb1
        .32ccccbb1
        33333333322211
        33333333222211
        33332222222111
        ii322222221hh1
        iih2222211hhhh
        .hh2222111.gg
        """, "orange yellow stone", 1, 1),
    "sun_lounger": ("""
        .ii
        3iih
        .3cc
        ..3dd
        ..3ccc
        ...3ddd
        ...3cccddcc
        ....3ddccddcc
        33333333333333
        22222222222222
        ..22......22
        ..11......11
        """, "wood white yellow", 1, 2),
    "anchor_decor": ("""
        .....333
        ....3..32
        ....3..32
        .....332
        ..3333333322
        ..1111321111
        .....33c
        .....3cb
        3....cb2....3
        33...332...33
        32...332...32
        .32..332..32
        ..3333322222
        ....222211
        """, "stone sand", 1, 1),
    "paper_lantern": ("""
        2222222222
        32.....x
        32...dddd
        32..iihhhg
        32.iiihhhhg
        32.gggggggg
        32.innniihh
        32.innniihh
        32.gggggggg
        32.iiihhhhg
        32..iihhhg
        32...dddd
        32....dc
        32.....c
        """, "wood yellow red orange", 3, 1),
    "plush_pile": ("""
        .....3333
        ....333333
        ....3x33x3
        ....333332
        c..c.332ii.i
        cccc3322iiiiii
        cxcxc332ixiixi
        cccccc22iiiiii
        dccccccciiiiih
        dccddcccijjiih
        dccddcccijjiih
        .cc..cc..ii.ii
        """, "grass brown ice", 1, 2),
}
FACES = {"dino": ("sand", 2, "grass"), "seal": ("water", 2, "ice"), "hyrax": ("yellow", 2, "brown")}


def portrait(kind):
    back, tone, ramp = FACES[kind]
    p = Px(16, 16).rect(1, 1, 14, 14, "wood", 2).rect(1, 1, 14, 1, "wood", 3).rect(1, 1, 1, 14, "wood", 3)
    p.rect(3, 3, 10, 10, back, tone)
    if kind == "hyrax":
        return p.s("""
            .22....22
            .2333333
            .23333332
            23x3333x32
            2333333332
            2333xx3332
            2333ww3332
            .22333322
            .222222222
            2222222222
            """, ramp, 3, 3).outline()
    a = beast(kind, ramp, 0)
    for (x, y), v in a.p.items():
        if 3 <= x <= 12 and y <= 8:
            p.p[x, y + 4] = v
    return p.outline()


def figure(kind, ramp, base, eyes, tone):
    """The animal itself at full size on a sliver of its plinth."""
    a = beast(kind, ramp, 0, eyes, tone)
    p = Px(16, 16)
    p.rect(1, 13, 14, 2, base, 1).rect(1, 13, 14, 1, base, 3)
    p.outline()
    drop = max(0, a.h - 14)
    return squash(p, a.p, a.h, drop)


def squash(p, cells, h, drop):
    """Leave out a few body rows so the figure stands on row 13."""
    cut = set(range(h - 4 - drop, h - 4))
    rows = [y for y in range(h) if y not in cut]
    for (x, y), v in cells.items():
        if y in cut:
            continue
        ny = 13 - (len(rows) - 1 - rows.index(y))
        if ny >= 0:
            p.p[x, ny] = v
    return p


def build():
    from items import shrink
    for k, rots in sprites().items():
        src = rots[0][0][0]
        kind = k.split("_")[-1]
        if k.startswith("painting_") and kind in FACES:
            put(k, portrait(kind))
        elif k.startswith("golden_"):
            put(k, figure(kind, "yellow", "purple", ("wood", 0), 0))
        elif k.endswith("_statue"):
            put(k, figure(k[:-7], "stone", "stone", ("stone", 0), 1))
        elif HAND.get(k) or k in MORE:
            rows, ramps, x, y = HAND.get(k) or MORE[k]
            put(k, Px(16, 16).s(rows, ramps, x, y).outline())
        else:
            xs, ys = [c[0] for c in src.p], [c[1] for c in src.p]
            q = Px(16, 16)
            if max(xs) - min(xs) < 16 and max(ys) - min(ys) < 16:
                q.p = dict(src.p)
                put(k, q.centre())
            else:
                put(k, q.blit(shrink(src, 14, 14), 1, 1).outline())
