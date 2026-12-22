"""Hand-drawn 16x16 icons for the pieces of havens.py: id -> (rows, ramps, x, y)."""
HAND = {
    "reef_lamp": ("""
        ...3332
        ..3w3332
        .3wbccb32
        .33bccb32
        .32bbbb32
        ..322222
        ...3222
        h...gg..h
        hh..hg.hg
        .hhhhghg
        ...hhgg
        ...hhg
        ..lmmlk
        .lmmmllk
        """, "ice yellow pink stone", 3, 1),
    "bubble_chair": ("""
        ...33332
        ..3w33322
        .3w3ccc322
        .33ccccc22
        .3cciihcc2
        .3ciiiihc2
        .3ciiiihc2
        .3iiiiiih2
        .2hhhhhhhh
        ..2222222
        ....hh
        ..iiihhg
        ..hhhggg
        """, "ice water pink", 3, 2),
    "kelp_curtain": ("""
        cccccccccccccc
        bbbbbbbbbbbbbb
        21l22l122l1l22
        32k21k232k2k21
        22l32hf12l3l22
        21khggh22k2k32
        32l2gg122l1l21
        22k3h2h32k2k12
        21l22k122h1l22
        .2k1.l2.hgh.21
        .1l2.k1..h2.2
        ..k..l...l..1
        """.replace("k", "l"), "jungle wood orange grass", 1, 2),
    "coral_arch": ("""
        ...h..c..h
        ..33233323h
        c33333333332
        .333222222332
        h332......32c
        .33........32
        c32........32
        .33........3h
        h32........32
        .33........32
        c32........3c
        k33l......k32l
        kmll......kmll
        """.replace("k", "m"), "pink orange purple stone", 1, 1),
    "tide_bell": ("""
        3.........3
        33333333333
        2222222222211
        22...bb...11
        22...cc...11
        22..ddcb..11
        22..dccb..11
        22..hhhh..11
        22.dcccbb.11
        22.dccccb.11
        22....x...11
        22....l...11
        33333333333
        22222222222
        """.replace("2222222222211", "22222222222"), "wood yellow teal red", 2, 1),
    "fleece_rug": ("""
        ....33333
        ..333333333
        .33w33233333
        .33323323w33
        3333333333332
        33233w3332332
        3w332333233w2
        3333333333322
        .33233w33322
        .22333333222
        ..222222222
        ....22222
        """, "sand", 1, 2),
    "quill_mobile": ("""
        ......2
        ......2
        33333333333333
        .2....2.....2
        cd....2.....hh
        dd...22....hhg
        cdb..32....hhg
        ddb.332....hgg
        cd..332....hhg
        .w..322.....w
        ....332
        .....w
        """, "sand teal orange", 1, 2),
    "map_rug": ("""
        33333333333333
        33bbb333333333
        3bccbb33f33333
        3bcccb3333f333
        3bccbll3333333
        33bcb33l33k3k3
        333b3333ll3k33
        33333f3333k3k3
        333f3333333333
        22222222222222
        """, "sand grass water red", 1, 3),
    "beetle_compass": ("""
        ...3....3
        ....3..3
        ....bccb
        ...bdccbb
        ....3322
        .3.322221.3
        ..32wwww21
        ..2wwwkww1
        33wwwkwwww13
        ..wwwkgwww
        ..2wwgwww1
        .322wgww213
        3..2wwww1..3
        ....2211
        """, "yellow teal water red", 2, 1),
    "picnic_quilt": ("""
        11111111111111
        1333ccchhh3331
        13w3ccchwh3331
        1333ccchhh3w31
        1mmm333ccchhh1
        1mlm3w3ccchwh1
        1mmm333ccchhh1
        1ccchhh333mmm1
        1ccchwh3w3mlm1
        1ccchhh333mmm1
        11111111111111
        """.replace("1", "2"), "red teal yellow pink", 1, 2),
    "painted_eggs": ("""
        ....2222
        ..22....22
        .2..cc....2
        .2.cddchh.2
        2.gccccmmh.2
        2ghdwdwhhm.2
        2hhhccccmmh2
        3333333333333
        2323232323232
        3232323232321
        .23232323231
        .21212121211
        """, "wood red purple teal", 1, 2),
    "sledge_trophy": ("""
        ...........33
        .hhch.......3
        .hhchh......3
        333333333333
        .2222222222
        ..1..1..1..1
        22222222222222
        .111111111111
        ..mmmmmmmmml
        ..llllllllkk
        ..ll3333llkk
        ..llllllllkk
        """, "yellow red ice wood", 1, 2),
    "lantern_string": ("""
        1............1
        .11........11
        .1.1111111..1
        .1....1.....1
        222..ccc..hhh
        3223ccccbhihhg
        32z3ccdcbhizhg
        22z2ccdcbhizhg
        322.ccccb.hhg
        .1..bccb...1
        .2...1.....h
        .....c
        """.replace("z", "d"), "red yellow teal", 1, 2),
    "corn_garland": ("""
        h...........h
        .hh.......hh
        .h.hhkkkhh.h
        gcg.kllkk.gcg
        gccg.klk.gccg
        2ccb.k.k.2ccb
        cbcg.gcg.gcbc
        ccbbgccg.ccbb
        .cc.gccb..cc
        .b..cbcb..b
        ....ccbb
        .....cb
        """.replace("g", "f").replace("f", "2").replace("k", "l").replace("h", "g"), "grass yellow wood red", 1, 2),
    "friendly_ghost": ("""
        ....3333
        ..333333332
        .33333333322
        .3wx3333wx22
        .3xx3333xx22
        333b3xx3b3222
        33333333333222
        .333c33c33222
        .3333cc333222
        .333c33c33222
        .33333333322
        .3322332233
        ..2..22..22
        """.replace("w", "x"), "white pink orange", 1, 1),
    "derby_plaque": ("""
        ..3333333333
        .333333333322
        33333333333222
        3c33cccc332222
        3ccccccxc22221
        33cccccccc2221
        3ccccccbb22221
        3b22bbb2222211
        .322222222211
        .322cccc22211
        ..32bbbb2211
        ...3222211
        .....211
        """, "wood yellow", 1, 1),
    "carol_book": ("""
        ........2
        ........22
        ........2.2
        ......222
        .wwwww222wwwww
        zwwwwwzzwwwwwz
        bwwwxxzzwwxwwb
        bw1wxwzzw1xx1b
        bwwxxwzzwwxwxb
        bw1xx1zzwxx1wb
        bwwwwwzzwxxwwb
        bwwwwwzzwwwwwb
        cccccccccccccc
        """.replace("1", "z"), "teal red", 1, 1),
    "tide_glass": ("""
        3333333333
        1111111111
        2.bbbbbb.1
        2.bwbbbb.1
        2.gggggg.1
        2..gggg..1
        2...gg...1
        2...gb...1
        2..bbgb..1
        2.bbbgbb.1
        2.ghghgh.1
        2.gglggg.1
        2.ffllff.1
        3333333333
        1111111111
        """.replace("b", "d").replace("g", "h"), "yellow ice water orange", 3, 0),
    "four_note_chimes": ("""
        33333333333333
        22222222222222
        .3xdxdxdxdx.2
        .3xdxdxdxdx.2
        .3xdxdxdxdx.2
        .3xdxdxdxdx.2
        .3xcxcxcxbx.2
        .3xcxcxcxxx.2
        .3xcxcxbx...2
        .3xcxcxxx...2
        .3xcxbx.....2
        .3xcxxx.....2
        .3xbx.......2
        333........332
        """, "wood yellow stone", 1, 1),
    "beetle_house": ("""
        ......dc
        .....dxxc
        ....dddccc
        ...dxxccxxb
        ..ddddccccbb
        .dddddcccccbb
        ...33333332
        ...33xx3332
        ...33xx3332
        ...3xx3ihg2
        ...3xx3hxh2
        ..2222222222
        ......21
        ....gh21hg
        """, "wood red teal", 1, 1),
}
