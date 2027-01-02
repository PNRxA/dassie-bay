"""The `ui` atlas: cream paper, honey wood, rounded corners, plus every icon and the title logo."""
import math

from px import Px

U = {}  # key -> (frames, fps)


def put(key, p, fps=0):
    ps = p if isinstance(p, list) else [p]
    U[key] = ([q.img() for q in ps], fps)


# -- 9-slices ---------------------------------------------------------------
def inside(x, y, w, h, r):
    """Rounded rectangle with a pixel-art corner of radius r."""
    if not (0 <= x < w and 0 <= y < h):
        return False
    dx, dy = min(x, w - 1 - x), min(y, h - 1 - y)
    cut = {0: [], 1: [1], 2: [2, 1], 3: [3, 1, 1], 4: [4, 2, 1, 1], 5: [5, 3, 2, 1, 1]}[r]
    return not (dy < len(cut) and dx < cut[dy])


def box(w, h, r, layers):
    """layers: list of (top-left colour, bottom-right colour), outermost first; last fills."""
    p = Px(w, h)
    for y in range(h):
        for x in range(w):
            d = -1
            while d < len(layers) - 1 and inside(x - d - 1, y - d - 1, w - 2 * d - 2, h - 2 * d - 2, max(0, r - d - 1)):
                d += 1
            if d >= 0:
                tl, br = layers[d]
                p.dot(x, y, *(tl if x + y < w + h - 1 - (x > w - 1 - d - 1) - (y > h - 1 - d - 1) and not
                              (x == w - 1 - d or y == h - 1 - d) else br))
    return p


def two(ramp, a, b=None):
    return ((ramp, a), (ramp, a if b is None else b))


def panels():
    wood = [two("wood", 0), two("wood", 4, 3), two("wood", 3, 2), two("wood", 1)]
    p = box(24, 24, 4, wood + [(("sand", 2), ("sand", 3)), two("sand", 3)])
    for x, y in ((3, 3), (20, 3), (3, 20), (20, 20)):  # brass pegs in the corners
        p.dot(x, y, "yellow", 2).dot(x + (x < 9) * 1 - (x > 9) * 1, y, "wood", 1)
    put("panel", p)
    put("panel_dark", box(24, 24, 4, [two("wood", 0), two("wood", 2, 1), two("brown", 1), two("brown", 0), two("brown", 1, 1)]))
    put("panel_inset", box(24, 24, 3, [two("sand", 1, 2), two("sand", 2), two("sand", 2)]))
    put("panel_paper", box(24, 24, 2, [two("sand", 0), two("white", 3, 1), two("white", 2)]))
    put("button", box(24, 24, 4, [two("wood", 0), two("wood", 4, 2), two("wood", 3)]))
    put("button_hover", box(24, 24, 4, [two("wood", 0), two("yellow", 3, 1), two("yellow", 2)]))
    put("button_pressed", box(24, 24, 4, [two("wood", 0), two("wood", 1, 3), two("wood", 2)]))
    put("button_disabled", box(24, 24, 4, [two("brown", 2), two("sand", 2, 1), two("sand", 1)]))
    put("slot", box(24, 24, 3, [two("sand", 0), two("sand", 1, 3), two("sand", 2)]))
    put("slot_hover", box(24, 24, 3, [two("wood", 2), two("sand", 2, 3), two("sand", 3)]))
    put("slot_selected", box(24, 24, 4, [two("wood", 0), two("yellow", 2, 1), two("yellow", 3, 2), two("sand", 3)]))
    put("bubble", box(24, 24, 5, [two("wood", 1), two("white", 3, 1), two("white", 3, 2), two("white", 2)]))
    put("bubble_tail", Px(11, 7).s("""
        1ggggggggf1
        .1gggggge1.
        ..1gggge1..
        ...1gge1...
        ....111....
        """.replace("f", "h").replace("e", "h").replace("g", "i").replace("h", "g"), "wood wood white"))
    # Talk that is not for you: a smaller bubble, and only a point for a tail
    put("talk_bubble", box(16, 16, 4, [two("wood", 2), two("white", 3, 2), two("white", 3)]))
    put("talk_tail", Px(7, 5).s("1ggggg1\n.1ggg1\n..1g1\n...1".replace("1", "2").replace("g", "n"), "wood wood wood white"))
    put("song_bubble", box(24, 16, 5, [two("purple", 1), two("purple", 3, 2), two("white", 3)]))
    for i, (r, rows) in enumerate((("teal", "...33\n...3.3\n...3\n...3\n.333\n3332\n.32"), ("purple", "..33333\n..3...3\n..3...3\n..3...3\n333.333\n332.332"),
                                   ("orange", "...3\n...3\n...3\n...3\n.333\n3332\n.32"), ("pink", "...333\n...3\n...333\n...3\n.333\n3332\n.32"))):
        put(f"song_note_{i}", Px(9, 9).s(rows.replace("3", "2").replace("2", "2"), r, 1, 1))
    put("nameplate", box(24, 12, 3, [two("wood", 0), two("wood", 2, 1), two("wood", 1)]))
    put("tooltip", box(24, 24, 3, [two("ink", 0), two("brown", 1, 0), two("brown", 0)]))
    put("tab", box(24, 24, 4, [two("wood", 0), two("wood", 3, 2), two("wood", 2)]))
    put("tab_active", box(24, 24, 4, [two("wood", 0), two("white", 3, 2), two("sand", 3)]))
    put("input", box(24, 24, 3, [two("wood", 1), two("sand", 1, 3), two("white", 3)]))
    put("bar_bg", box(16, 8, 3, [two("wood", 0), two("brown", 0, 1), two("brown", 1)]))
    put("bar_fill", box(12, 4, 1, [(("grass", 4), ("grass", 2)), two("grass", 3)]))
    put("bar_fill_gold", box(12, 4, 1, [(("yellow", 3), ("yellow", 1)), two("yellow", 2)]))
    put("bar_fill_blue", box(12, 4, 1, [(("water", 4), ("water", 2)), two("water", 3)]))
    put("bar_fill_pink", box(12, 4, 1, [(("pink", 3), ("pink", 1)), two("pink", 2)]))
    put("knob", box(10, 12, 3, [two("wood", 0), two("yellow", 3, 1), two("yellow", 2)]))
    put("scroll_bg", box(8, 24, 3, [two("sand", 0), two("sand", 1)]))
    put("scroll_knob", box(8, 24, 3, [two("wood", 0), two("wood", 4, 2), two("wood", 3)]))
    put("check_off", box(14, 14, 3, [two("wood", 1), two("sand", 1, 3), two("white", 2)]))
    p = box(14, 14, 3, [two("wood", 1), two("sand", 1, 3), two("white", 2)])
    p.line(3, 6, 5, 9, "grass", 1, 2).line(5, 9, 10, 3, "grass", 1, 2)
    put("check_on", p)
    put("key", box(16, 16, 3, [two("wood", 1), two("white", 3, 1), two("white", 2)]).rect(3, 13, 10, 1, "white", 0))
    put("divider", Px(24, 3).rect(0, 0, 24, 1, "sand", 1).rect(0, 1, 24, 1, "white", 3))


# -- icons --------------------------------------------------------------------
def ic(key, rows, ramps, mirror=0, bevel=False, only=None, fps=0, x=None, y=None):
    p = Px().s(rows, ramps, 0, 0, mirror)
    if x is None:
        p.centre()
    else:
        p.shift(x, y)
    if bevel:
        p.bevel(only)
    p.outline()
    U[key] = ([p.img()], fps)
    return p


def widgets():
    h = ".33...22.\n3443.3322\n3433333222\n333333221\n.3333222\n..32221\n...221\n....1"
    for k, r in (("heart_full", "red"), ("heart_empty", "sand")):
        p = Px(13, 12).s(h, r, 2, 2)
        if k == "heart_empty":
            p.p = {q: ("sand", 1 + (v[1] > 2), 255) for q, v in p.p.items()}
        put(k, p.outline(("wood", 1) if k == "heart_empty" else None))
    p = Px(13, 12).s(h, "sand", 2, 2)
    p.p = {q: ("sand", 1 + (v[1] > 2), 255) for q, v in p.p.items()}
    q = Px(13, 12).s(h, "red", 2, 2)
    p.p.update({k: v for k, v in q.p.items() if k[0] <= 6})
    p.outline(("wood", 1))
    q.outline()
    p.p.update({k: v for k, v in q.p.items() if k[0] <= 6})
    put("heart_half", p)
    star = """
    .....3.....
    ....333....
    ....332....
    33333322221
    .333322221.
    ..3332221..
    ..3322221..
    .333222221.
    .332...221.
    .3.......1.
    """
    put("star", Px(13, 12).s(star, "yellow", 1, 1).outline())
    put("star_empty", Px(13, 12).s(star.replace("3", "2").replace("1", "2"), "sand", 1, 1)
        .tint({"sand": "sand"}).light(-1).outline(("wood", 1)))
    put("cursor", Px(16, 16).s("""
        2
        33
        343
        3443
        34443
        344443
        3444443
        344333
        33.443
        ....33
        """, "sand", 1, 1).outline(("wood", 0)))
    put("cursor_grab", Px().s("""
        ..33.33
        .344344333
        .344344344
        3344444444
        3444444443
        .344444443
        ..34444433
        ...333333
        """, "sand", 2, 3).outline(("wood", 0)))
    arrow = "...33\n..333\n.33333332\n333333332\n.32222222\n..222\n...22"
    a = Px(12, 11).s(arrow, "wood", 1, 2).outline()
    put("arrow_left", a.copy())
    put("arrow_right", a.copy().flip())
    put("arrow_down", Px(11, 12).s("...333\n...332\n...332\n33333222\n.333222\n..3322\n...32", "wood", 1, 2).outline())
    put("arrow_up", Px(11, 12).s("...33\n..3332\n.333322\n33333222\n...332\n...332\n...322", "wood", 1, 2).outline())


def icons():
    ic("icon_bag", """
        ....eeee
        ...e....e
        ..33333322
        .3444333322
        .3433333322
        3222222222221
        3333aabb33222
        3333abbb33222
        .333abbc3222
        .3333333322
        ..22222221
        """, "wood yellow")
    ic("icon_quest", """
        .4333333332
        22433333322
        12433333322
        ..4aab33332
        ..433333332
        ..4aaaab332
        ..433333332
        ..4aab33332
        ..43333332333
        ..43333332322
        ...3333333221
        """.replace("4", "3"), "sand red")
    ic("icon_map", """
        333.....222
        3332333.222333
        3aa2333.222333
        3aaa332f222333
        33aa3322222k33
        3333ff22222333
        333233ff222333
        3332333fff2c33
        3k323332223ccc
        3332333222333c
        ...2333222333
        ....33....33
        """.replace(".", "."), "sand grass water red")
    ic("icon_craft", """
        ..ggggh
        .ghhhhhhi
        .ghhhhhh
        ..f.343
        ...343
        ..343
        .343.
        343..
        43...
        """, "wood wood stone")
    ic("icon_friends", """
        .333......
        34333.bbb.
        33333bdccb
        3x3x3ccccc
        33333cxcxc
        .333.ccccc
        3aa33.ccc
        333332fggg
        333332ggggh
        333332ggggh
        """, "orange pink ice")
    ic("icon_museum", """
        ......3
        ....33322
        ..333333222
        3333333332222
        .111111111111
        .43.43.32.32
        .43.43.32.32
        .43.43.32.32
        .43.43.32.32
        3333333222222
        3333333222222
        """, "stone")
    ic("icon_mail", """
        3333333333333
        2333333333332
        3233333333323
        3323333333233
        3332333332333
        3323aa3aa2333
        333abbabb3233
        323aabbba3323
        2333abba33332
        33333aa333333
        """.replace("333333333333", "333333333333"), "sand red")
    ic("icon_settings", """
        .....333
        .33.3333.33
        .3433333332
        ..33333322
        33333..3322
        3333....322
        3333....322
        33333..3222
        ..33333322
        .3333322222
        .32.2222.22
        .....222
        """, "stone")
    ic("icon_camera", """
        ...3333
        .aa3222.11
        3333333332222
        3444333332222
        111ghhhhg1111
        111hjihgg1111
        222hihggg2222
        222hhgggf2222
        222.ggff22222
        2222222222221
        """, "stone red water")
    ic("icon_chat", """
        .3333333333
        333333333333
        333333333332
        33aa3aa3aa32
        33aa3aa3aa32
        333333333332
        .3333333322
        ...3332
        ...332
        ...32
        """, "white wood")
    ic("icon_emote", """
        ...33333
        .333333322
        .333333322
        33x333x3322
        33x333x3222
        33333332222
        3a3333332a2
        33x222x2222
        .33xxx2222
        .333222221
        ...22222
        """, "yellow orange")
    ic("icon_home", """
        ......3
        .....333
        ....33322.3
        ...3332222f
        ..333322222
        .33332222222
        3333222222222
        ..ddddddddc
        ..ddffddhic
        ..ddfgdihic
        ..ddffdhhic
        ..ddffddddc
        """, "red sand wood")
    ic("icon_clock", """
        ...33333
        .33aaaaa22
        .3aaaxaaa2
        3aaaaxaaaa2
        3aaaaxaaaa2
        3aaaaxxxaa2
        3aaaaaaaaa2
        3aaaaaaaaa2
        .2aaaaaaa2
        .22aaaaa22
        ...22222
        """.replace("a", "d"), "wood sand")
    put("icon_pebble", Px().ell(7.5, 9, 6, 4.4, "stone", 1, 4).ell(6, 6.2, 3.6, 2.6, "stone", 2, 4)
        .dots([(9, 9), (10, 10), (5, 11)], "stone", 1).outline())
    p = Px()
    p.poly([(8, 2), (13, 7), (8, 14), (3, 7)], "yellow", 2)
    for (x, y) in list(p.p):
        p.dot(x, y, "yellow" if x + y < 15 else "orange", 3 if x + y < 11 and x < 8 else 2 if x + y < 15 else 2 if x < 11 else 1)
    p.line(3, 7, 12, 7, "yellow", 3).dots([(8, 7), (7, 8), (8, 9)], "white", 3).outline(("red", 0))
    p.dots([(1, 3), (14, 3), (1, 12), (14, 12), (2, 4), (13, 4), (2, 11), (13, 11)], "yellow", 1)
    put("icon_sunstone", p)
    ic("icon_fish", """
        .....33
        3...33333
        33.3333333
        3333333333x3
        223322222222
        2.1122222222
        1...11111
        .....1
        """.replace("3", "3"), "water")
    ic("icon_bug", """
        ..x......x
        ...x.xx.x
        ....xxxx
        ..32xxxx22
        .3332x2222
        .3x332x2x2
        .33332x2222
        .33x32xx222
        .33332x2221
        ..3x32x2x1
        ...332221
        ....3221
        """, "red")
    p = Px().ell(7.5, 7.5, 5.6, 5.6, "sand", 1, 3)
    p.dots(spiral(), "sand", 0).outline()
    put("icon_fossil", p)
    ic("icon_shell", """
        ...33333
        .333333322
        .323323322
        32332332232
        33233233232
        .3233233232
        .3323232322
        ..332323222
        ..33232322
        ...332322
        ....3332
        ...33222
        """, "pink")
    ic("icon_mineral", """
        .....3
        ....3322
        ...333221
        ...3332213
        .3.333221332
        333333221322
        3323332213221
        3323332213221
        .323332213221
        ..2333221221
        """, "purple")
    ic("icon_relic", """
        ..3333222
        ...32221
        ..3322221
        .333222221
        a3322222211b
        b.ababababa
        3332222221
        333222222.
        .33222221
        ..332221
        ...2221
        ..332221
        """, "orange teal")
    ic("icon_close", """
        22...22
        332.332
        .33332
        ..332
        .33332
        332.332
        22...22
        """, "red")
    ic("icon_lock", """
        ...aaa
        ..abbba
        .ab...ba
        .ab...ba
        333333332
        333333322
        3333x3322
        3333x3222
        333332222
        222222221
        """, "yellow stone")
    ic("icon_trash", """
        ....22
        3333333332
        2222222221
        .33333322
        .32323212
        .32323212
        .32323212
        .32323212
        .33333222
        """, "stone")
    ic("icon_recipe", """
        2333333333
        2333333332
        133aa33332
        233abb3332
        23bbbb3332
        13bbbb3332
        233bb33332
        2333333332
        1322222322
        2333333332
        2222222222
        """, "white orange")
    ic("icon_party", """
        ......3
        .....b.
        ....333
        ....fff
        ...33333
        ...bbbbb
        ..3333333
        ..fffffff
        .333333333
        .bbbbbbbbb
        """.replace("3", "2").replace("b", "c").replace("f", "h"), "yellow pink teal")
    ic("icon_travel", """
        ....3
        ....33
        ....3332
        ....33332
        ....333322
        .33.3.
        ..aaaaaaaaa
        ..bbbbbbbb
        ...aaaaaaa
        ff.ffff.fff
        """.replace("a", "c"), "white wood water")
    ic("icon_buy", """
        3a3aa3a3aa3
        33aa33aa33a
        33aa33aa33a
        .3.aa33.aa.
        .h.......h.
        .hggggggGh.
        .hhhhhhhhh.
        .hgggggggh.
        .hhhhhhhhh.
        """.replace("G", "g").replace("a", "d"), "red sand wood")
    ic("icon_play", "33\n3333\n333332\n33333222\n33322\n322\n2", "grass")
    ic("icon_wardrobe", """
        ..333...22
        .3333xx3222
        333333332222
        333333332222
        33.333322.22
        ...333322
        ...bbbbbb
        ...333322
        ...333322
        ...bbbbbb
        ...333222
        """, "teal white")
    ic("icon_sort", """
        ..33.....bbbbb
        .3333
        333333...bbbb
        ..33
        ..33.....bbb
        ..33
        ..33.....bb
        ..33
        ..33.....b
        """, "wood teal")


def spiral():
    import math
    pts = []
    for i in range(90):
        a = i / 90 * 4.2 * math.pi
        r = 0.4 + i / 90 * 4.4
        pts.append((round(7.5 + r * math.cos(a) - 0.01), round(7.5 + r * math.sin(a))))
    return pts


def weather():
    def sun(p, cx, cy, r, rays=True):
        p.ell(cx, cy, r, r, "yellow", 1, 3)
        if rays:
            k = r + 2
            for dx, dy in ((0, -k), (0, k), (-k, 0), (k, 0)):
                p.dot(round(cx + dx + .1), round(cy + dy + .1), "orange", 2)
        return p

    def cloud(p, x, y, ramp="white", lo=0):
        for cx, cy, rx, ry in ((3, 5, 2.6, 2.4), (6.5, 3.4, 3.2, 3), (10, 5, 2.4, 2.2)):
            p.ell(x + cx, y + cy, rx, ry, ramp, lo + 1, lo + 3)
        p.rect(x + 1, y + 6, 11, 2, ramp, lo + 1)
        p.rect(x + 2, y + 5, 8, 1, ramp, lo + 2)
        return p

    p = Px().ell(7.5, 7.5, 3.6, 3.6, "yellow", 1, 3)
    p.outline(("orange", 0))
    p.s("""
        ......22
        ......22
        ..2.........2
        .
        .
        .
        22............22
        22............22
        .
        .
        .
        .
        ..2.........2
        ......22
        ......22
        """, "orange", 1 - 1, 0)
    p.dots([(13, 13), (2, 13), (2, 2), (13, 2), (12, 3), (3, 3), (12, 12), (3, 12)], "orange", 2)
    put("weather_sunny", p)
    p = sun(Px(), 10.5, 5.5, 3.6, False).outline(("orange", 0))
    q = cloud(Px(), 1, 5).outline()
    put("weather_cloudy", p.blit(q))
    drops = [(3, 12), (3, 13), (7, 13), (7, 14), (11, 12), (11, 13)]
    q = cloud(Px(), 1, 1, "stone", 1).outline()
    q.dots(drops, "water", 2).dots([(3, 11), (7, 12), (11, 11)], "water", 3)
    put("weather_rain", q)
    q = cloud(Px(), 1, 1, "basalt", 0).outline()
    q.s("..33\n.33\n3333\n..3\n.3\n3", "yellow", 5, 9)
    q.dots([(3, 12), (12, 12), (3, 13), (12, 13)], "water", 2)
    put("weather_storm", q)
    q = Px()
    for y, a, b in ((3, 4, 12), (6, 1, 10), (9, 3, 14), (12, 2, 11)):
        q.line(a, y, b, y, "white", 2).line(a + 1, y + 1, b - 1, y + 1, "stone", 3)
    put("weather_fog", q.outline(("stone", 1)))
    put("weather_snow", snowflake())
    q = Px().s("""
        .....333
        ....3...3
        ........3
        33333333.
        .
        2222222222.22
        ............2
        ..........22
        333333
        ......3
        ....33
        """, "ice", 1, 2)
    put("weather_windy", q.outline(("water", 1)).s("ab\nbc", "x grass", 11, 2))
    q = Px().line(1, 1, 7, 7, "yellow", 1).line(2, 1, 8, 7, "yellow", 2).line(4, 1, 9, 6, "yellow", 3).line(1, 4, 6, 9, "orange", 2)
    q.s("""
        ....3
        ....3
        ...333
        333333322
        .3333222
        ..333222
        .333.222
        .3.....2
        """, "yellow", 6, 6)
    put("weather_starfall", q.outline(("purple", 0)))

    # seasons
    p = Px()
    for x, y in ((7.5, 3.9), (11.3, 6.8), (9.9, 11.2), (5.1, 11.2), (3.7, 6.8)):
        p.ell(x, y, 2.4, 2.4, "pink", 1, 3)
    p.ell(7.5, 8, 1.6, 1.6, "yellow", 1, 3)
    put("season_spring", p.outline())
    put("season_summer", sunset())
    p = Px().s("""
        ......3
        ..3..333..2
        ..33.333.22
        3.33333222.2
        333333222222
        .3333322222
        3333133212221
        .3333132222
        ..33331222
        .333311222
        .....1....
        .....1....
        .....1....
        """, "orange", 2, 1)
    put("season_autumn", p.outline())
    put("season_winter", snowflake())


def sunset():
    p = Px().ell(8, 7, 5.6, 5.6, "yellow", 1, 3)
    p.p = {k: v for k, v in p.p.items() if k[1] < 11}
    p.outline(("orange", 1))
    p.rect(0, 11, 16, 1, "water", 3).rect(1, 12, 14, 1, "water", 2).rect(2, 13, 12, 1, "water", 2).rect(4, 14, 8, 1, "water", 1)
    p.dots([(4, 12), (5, 12), (6, 12), (9, 13), (10, 13), (11, 13)], "water", 4)
    return p


def snowflake():
    return Px().s("""
        ......2......
        ....2.3.2....
        .32..232..22.
        .232..3..231.
        ..223.3.322..
        ....23332....
        2.2..333..2.1
        2333333333321
        2.2..333..2.1
        ....23332....
        ..223.3.321..
        .232..3..231.
        .22..232..21.
        ....2.3.1....
        ......1......
        """.replace("3", "4").replace("2", "3").replace("1", "2").replace("4", "2"), "water", 1, 0)


def buffs():
    ic("buff_speed", """
        ......aaa
        ......bbbb
        .3....bbb
        ......bbbb
        33.3..bbbbb
        ....ccbbbbbbb
        .33.cbbbbbbbba
        ....aaaaaaaaaa
        .....dddddddd
        """.replace("a", "a"), "ice red")
    ic("buff_swim", """
        ....333
        ...33322
        ...3x322x
        ...333222
        ....3222
        ..a.322..a
        .aba...aabba
        abccaaabccccb
        bccccccccccca
        .bb.bbb.bbbb
        """.replace("c", "d").replace("b", "c"), "stone water")
    ic("buff_luck", """
        ..33...33
        .3443.3432
        .3444.4432
        ..34434322
        ....333
        ..33343322
        .344323332
        .343232232
        ..22.1.22
        .....1
        ......1
        """, "grass")
    ic("buff_fish_bite", """
        .........c
        ........c
        .......c
        ......33
        .....3333
        .....3333
        .....zwwz
        .....zwwz
        ......ww
        .ii.......ii
        iiiiihhiiiiii
        .hh.hhhh.hhh
        """, "red ink water")
    ic("buff_harvest", """
        .aa..3.aa
        .bcaa3abb
        ..bcbabb
        ...abb
        .3333332221
        .1111111110
        ..33332221
        ..33332221
        ..33332211
        ...3322111
        ...333211
        """, "orange grass")
    p = Px().s(".33.33\n3443332\n3433322\n.33322\n..322\n...2", "pink", 0, 0)
    q = Px().blit(p, 7, 1).blit(p, 1, 7)
    put("buff_friendship", q.outline())
    p = Px().ell(7.5, 5, 4.6, 4.2, "yellow", 1, 3).outline(("orange", 1))
    p.s("""
        ..3333322
        .333333322
        33x333x3322
        33333333222
        3a3xx33a2222
        33333332222
        """, "brown pink", 2, 8)
    p.tint({"brown": "wood"})
    put("buff_toasty", p.outline())


def skills():
    ic("skill_farming", """
        ....a.a.b
        ..aabbabb
        ...abbb
        ....3b22
        ...333222
        ...3133222
        ...3332222
        ...333122
        ....33222
        ....3122
        .....32
        .....2
        """.replace("a", "c"), "orange grass")
    ic("skill_fishing", """
        ...........33
        .........33f
        .......33..f
        .....33....f
        ...33......f
        .aa3......kfk
        bba.......kkk
        ab........www
        ...........w
        """, "wood stone stone red")
    ic("skill_foraging", """
        ...33333
        .333w33322
        333333ww322
        3w3333ww3222
        33333333222
        322222222222
        ..aabbbba
        ....bbba
        ....bbba
        ....bbaa
        """.replace("a", "c").replace("b", "d"), "red sand")
    ic("skill_mining", """
        ...3333333
        .333222223332
        33...bb....322
        2....bb.....2
        .....ba
        .....ba
        .....ba
        .....ba
        .....ba
        .....ba
        """.replace("b", "d").replace("a", "c"), "stone wood")
    ic("skill_bugs", """
        .33......333
        3443.x.x3442
        34443x.x34442
        34a433x344a42
        344443x344442
        .33333x332222
        ..3443x34422
        .34a43x34a42
        .34443x34442
        ..333.x.222
        """.replace("4", "3").replace("a", "d"), "purple yellow")
    ic("skill_cooking", """
        ..2..2..2
        ...2..2
        ..2..2..2
        .
        11333332222111
        .1333332222.1
        .1333332222.1
        ..333332222
        ..333332221
        ...3332221
        """.replace("1", "1"), "stone")
    ic("skill_crafting", """
        3333.....aa
        34333...aa
        .333h..aa
        ..h.h.aa
        .h..haa
        ....ah
        ...aa.h
        ..aa...h
        bba...332
        bb....3332
        b......322
        """.replace("h", "d").replace("a", "i").replace("b", "h"), "stone wood stone")
    p = Px().s("""
        ..33333..33333
        .3444333333332
        3344333333333322
        3443333333333222
        3433333333333222
        .33333333333322
        ..333333333322
        ...3333333222
        ....33333222
        .....332222
        ......3222
        .......22
        """, "red", 0, 2)
    p.dots([(5, 6), (10, 6)], "red", 0).dots([(6, 8), (7, 9), (8, 9), (9, 8)], "red", 0)
    put("skill_friendship", p)


FACE = """
    ...33333
    .333333322
    .333333322
    33333333322
    33333333322
    33333333222
    33333333222
    33333332222
    .333333222
    .333222221
    ...22222
    """


def emotes():
    def face(key, over, ramps="yellow orange water red", base="yellow"):
        p = Px().s(FACE, base, 2, 2).outline()
        p.s(over, ramps, 2, 2)
        put("emote_" + key, p)

    p = Px().s("""
        ....3.3.3
        ..3.3.3.3
        ..3.3.3.3.3
        ..3.3.3.3.3
        ..333333333
        3.333333333
        33333333332
        .3333333332
        ..333333322
        ...3333322
        """, "sand", 3, 3).outline()
    p.dots([(1, 5), (1, 6), (2, 3), (15, 4), (15, 5), (0, 6)], "wood", 1)
    put("emote_wave", p)
    p = Px().s("""
        ......33333333
        ......32222223
        ......3......3
        ......3......3
        ......3......3
        ...3333...3333
        ..33333..33333
        ..33332..33332
        ...222....222
        """, "purple", 0, 2).outline()
    put("emote_dance", p.dots([(2, 3), (3, 2), (2, 5)], "yellow", 1))
    face("laugh", """
        .
        .
        .
        .xx...xx
        x..x.x..x
        .
        .xxxxxxx
        .xmmmmmx
        ..xnnnx
        ...xxx
        """)
    p = Px().s("""
        ..333...333
        .34433.33322
        3443333333222
        3433333333222
        3333333333222
        3333333332222
        .33333333222
        ..333333222
        ...3333222
        ....33222
        .....322
        ......2
        """, "red", 1, 2)
    put("emote_heart", p.outline())
    face("cry", """
        .
        .
        ..x.....x
        .x..x.x..x
        .hh.....hh
        .hh.....hh
        .ihh.xxx.hh
        .ihhx...xhh
        .hhh.....hh
        ..h
        """.replace("hh.....hh", "hh....hh.").replace(".xxx.hh", "xxx.hh").replace("x...xhh", ".x..hh"))
    p = Px().s("""
        .........333
        ...........3
        ..........3
        .....3333.333
        ........3
        .......3
        ......3
        33333.3333
        ....3
        ...3
        ..3
        .3
        33333
        """.replace("3", "2"), "water", 1, 1)
    p.s("..\n.........4444\n", "water")
    put("emote_sleepy", p)
    p = Px().s("""
        .......3
        .......33
        .......333
        .......3.33
        .......3..3
        .......3..3
        .......3
        ...33333
        ..344333
        ..343332
        ..333322
        ...3322
        """, "teal", 1, 2).outline()
    put("emote_sing", p.dots([(2, 3), (1, 4), (3, 4), (2, 5), (2, 4)], "yellow", 2))
    p = Px().s("""
        ....bb
        ....bb
        ..bbbbbb
        ...bbba
        ....ba
        .
        .ghhhhhhg
        hhhhhhhhgg
        gggggggggf
        .32....21
        .32....21
        .32....21
        """, "wood grass red", 3, 2)
    put("emote_sit", p.outline())
    p = Px()
    for a, b, r in ((4, 2, "yellow"), (12, 4, "pink"), (2, 9, "teal"), (13, 10, "orange"), (8, 1, "water"), (10, 13, "grass"), (5, 13, "purple")):
        p.rect(a, b, 2, 2, r, 2).dot(a, b, r, 3)
    p.s("""
        ....3....
        ...333...
        333333322
        .3333322.
        ..33322..
        .333.222.
        .3.....2.
        """, "yellow", 3, 5)
    put("emote_cheer", p.outline())
    p = Px().s("""
        33.33
        33.33
        33.33
        33.33
        32.32
        32.32
        32.32
        .
        .
        33.33
        22.22
        """, "red", 5, 2).outline()
    put("emote_surprise", p)
    p = Px().s("""
        ...3..3..3
        .3........3
        3..33333...3
        ..3xx3333
        .33333333333
        .33333333333332
        22.222222222222
        aabbaabbaabbaa
        .bbbbbbbbbbbb
        """.replace("a", "e").replace("b", "c"), "ice water", 1, 4)
    p.dots([(4, 4), (1, 6), (10, 4), (12, 6)], "water", 2)
    put("emote_bellyflop", p.outline())
    face("roar", """
        x.......x
        .xx...xx
        ..xx.xx
        ..x...x
        .
        .xxxxxxxxx
        .xwmwmwmwx
        .xmmnnmmmx
        .xwnwnwnwx
        ..xxxxxxx
        """.replace("xwmwmwmwx", "xwmwmwmx.").replace("xmmnnmmmx", "xmnnnnmx.").replace("xwnwnwnwx", "xwnwnwnx.")
         .replace(".xxxxxxxxx", ".xxxxxxxx").replace("m", "l").replace("n", "m"), base="grass")


def misc():
    put("marker_quest", Px(9, 14).s("3332\n3332\n3332\n3322\n3322\n.32\n.\n3332\n3222".replace(".32", ".322"), "yellow", 2, 2).outline(("wood", 0)))
    p = Px(12, 14).s("""
        .3333
        333332
        33..332
        33..332
        ...332
        ..332
        ..332
        .
        ..333
        ..322
        """, "yellow", 2, 2)
    put("marker_done", p.outline(("wood", 0)))
    p = Px(14, 15).s("""
        ....2.
        ....3.
        ....c.
        ....b.
        .iiiiiiih
        iiiiiiihh
        nhnnhnnhn
        nnnnnnnnm
        ihhhhhhhg
        nnnnnnnnm
        nnnnnnnmm
        """, "orange teal pink sand", 2, 2)
    put("marker_birthday", p.outline(("pink", 0)))
    # choir lanes: shape and colour both differ
    specs = [("red", "...33\n..3333\n.333332\n33333322\n33333322\n.333222\n..3222\n...22"),
             ("yellow", ".3333332\n33333322\n33333322\n33333322\n33333222\n33333222\n33332222\n.3222222".replace("3222222", "222222")),
             ("teal", "...33\n...33\n..3332\n..3332\n.333322\n.333322\n33333222\n33333222"),
             ("purple", "..3333\n.333332\n33333322\n33333322\n33333322\n33333222\n.332222\n..2222")]
    for i, (r, s) in enumerate(specs):
        p = Px(20, 20).ell(9.5, 9.5, 8.4, 8.4, "white", flat=2)
        big = Px(20, 20).s(s, r, 6, 6).outline()
        p.outline((r, 1)).blit(big)
        for (x, y), v in list(p.p.items()):
            if v[0] == "white" and x + y > 24:
                p.dot(x, y, "white", 1)
        put(f"note_{i}", p)
    for k, ra, lo in (("gold", "yellow", 0), ("silver", "stone", 1), ("bronze", "orange", 0)):
        p = Px().s("bb...cc\nbbb.bcc\n.bbbbb\n..bbb", "x red", 4, 0).outline(("red", 0))
        q = Px().ell(7.5, 9.5, 4.6, 4.6, ra, lo + 1, lo + 3).outline()
        q.s("..3\n.333\n33333\n.333\n.3.3", ra, 5, 7)
        for (x, y) in [(7, 7), (6, 8), (7, 8), (8, 8), (5, 9), (6, 9), (7, 9), (8, 9), (9, 9), (6, 10), (7, 10), (8, 10), (6, 11), (8, 11)]:
            q.dot(x, y, ra, lo + 3 if y < 9 else lo)
        put("medal_" + k, p.blit(q))


def together():
    """Buttons for the ranch and the treasure map, and the eight stamps of the visitors' book."""
    ic("icon_ranch", """
        ......33
        ....333322
        ..3333332222
        33333333222222
        .1ffffffffff1
        .1fddddfffff1
        .1ddcdddddff1
        .1dddcddxddf1
        gggggggggggggg
        f.ddf.ddf.ddf
        gggggggggggggg
        f.x.f.x.f.x.f
        """, "red sand wood")
    ic("icon_treasure", """
        ..333333333333
        .33333333333332
        .3kk3333333333.
        .3kkk33a33a332
        .33kk333aa33.
        .33333333aa332
        .3333a33a33a32
        .333333333333.
        .33a3333333332
        .3333333333332
        ..222222222222
        """, "sand red teal grass")
    # A paw held up: somebody would like a hand
    ic("icon_favour", """
        ....33.33
        .33.33.33.33
        .33.33.33.33
        .33333333332
        33333333333.
        333bb3bb332
        33bcbbbb332
        33bbbbbb332
        .33bbbb332
        .333bb332
        ..333332
        """.replace("b", "h").replace("c", "i"), "sand wood red")
    # A pressed flower, a shell and a leaf on the pages of an album
    ic("icon_album", """
        .33333.33333
        3333332333332
        3cc3cc233s332
        3ccmcc23rsr32
        33mmm323rrr32
        3ccmcc2rrrr32
        3cc3cc2333332
        333h332333332
        3hhh332hhhh32
        333h332hffh32
        333h332hhhh32
        3333332333332
        2222221222222
        """, "sand pink grass yellow water")
    # The sun coming up on a page of the calendar
    ic("icon_today", """
        ..1......1
        .c1cccccc1cc
        cc1cccccc1ccc
        bbbbbbbbbbbbb
        3333333333332
        333333h333332
        33h33333h3332
        33333iii33332
        3h33iiiii33h2
        3333iiiii3332
        3gggggggggg32
        3333333333332
        .22222222222
        """, "white red orange")
    ic("icon_tea", """
        .....3
        ......3
        .....3
        .
        3333333333
        bbbbbbbbbb333
        3333333332.13
        3cc33cc332.13
        33cc33cc3233
        3333333332
        .33333332
        333333333333
        .2222222222
        """.replace("c", "h"), "white wood red")
    # A fat brush, just dipped
    ic("icon_paint", """
        ...........33
        ..........332
        .........332
        ........332
        .......b32
        ......bcb
        .....hhca
        ...iihhg
        ..iiihhg
        ..iihhg
        .iihhg
        .hhg
        hg
        """, "wood stone pink")
    # Two sets of prints, one beside the other
    q = Px()
    for x, y, r in ((0, 8, "wood"), (8, 0, "wood")):
        q.s("..2.2..\n2.2.2.2\n2.....2\n..222..\n.22222.\n.22222.\n..2.2..".replace("2", "1"), r, x + 1, y + 1)
        q.dots([(x + 3, y + 5), (x + 4, y + 5), (x + 3, y + 1), (x + 1, y + 2)], r, 2)
    put("icon_walk", q)
    # A log, a flame, and somebody's word going up from it
    ic("icon_tale", """
        ....g...www
        ...gg..wwwww
        ...ghg.wxwxw
        ..ghhg.wwwww
        ..ghhhg.www
        .ghhnhhgw
        .ghnnnhg
        .ghnnnhg
        ..ghnhg
        22.ggg.33
        12222333332
        .1112222211
        """, "wood white orange yellow")
    # Fat, green and open at today
    ic("icon_book", """
        .cccc..cccc
        cdddddddddcb
        bdccddddccdb
        bdddddddddddb
        bdcccdddcccdb
        bdddddddddddb
        bdccddddccddb
        bdddddddddddb
        bccccccccccbb
        3333333333332
        .22222h22222
        ......h
        ......g
        """.replace("d", "w").replace("c", "b"), "teal sand red")
    # Everybody's paw on the one job
    ic("icon_bay_task", """
        .....33..33
        ....3333333
        .bb.33a3a33.gg
        bbbb.33333.gggg
        babab.....gagag
        bbbbb.lll.ggggg
        .bbb.lmnml.ggg
        ....lmnmmml
        ....lnmmmml
        ....lmmmmll
        .....lmmll
        ......lll
        """.replace("a", "x").replace("j", "k"), "orange pink teal yellow")
    # Two hearts, the small one leaning on the big one
    ic("icon_bond", """
        .33.33
        344333.
        3433332
        3333332.cc.cc
        .33332.cccccc
        ..332..cdcccb
        ...2...cccccb
        ........cccb
        .........cb
        """, "red pink")
    # Ink on paper: one colour each, with worn patches where the pad was dry
    marks = [("red", "paw"), ("water", "wave"), ("grass", "leaf"), ("orange", "sun"), ("purple", "star"), ("teal", "fish"), ("pink", "shell"), ("wood", "acorn")]
    art = {
        "paw": "...33..33\n...33..33\n...33..33\n33........33\n33..3333..33\n33.333333.33\n..33333333\n.3333333333\n.3333333333\n..333..333",
        "wave": "......3333\n....333..33\n...33.....3\n..33...33.3\n..3....3.33\n.33....333\n.33\n333.....3\n3333333333333\n.3333.3333.3",
        "leaf": "........3333\n.....333333.\n...33333.333\n..3333.3333\n.3333.33333\n.333.33333\n.33.33333\n.3.33333\n..3333\n.3\n3",
        "sun": ".....33\n.3...33...3\n..3......3\n....3333\n...333333\n33.333333.33\n33.333333.33\n...333333\n....3333\n..3......3\n.3...33...3\n.....33",
        "star": ".....33\n.....33\n....3333\n....3333\n333333333333\n.3333333333\n..33333333\n...333333\n..33333333\n..333..333\n.33......33",
        "fish": "......333\n....33333\n3..3333333.\n33333333.333\n333333333333\n33333333333\n3..33333333\n....33333\n......33",
        "shell": "....3333\n..33.33.33\n.333.33.333\n.3.3.33.3.3\n33.3.33.3.33\n33.3.33.3.33\n.3.3.33.3.3\n..33.33.33\n...333333\n....3333\n...333333",
        "acorn": "......3\n.....3\n...333333\n..33333333\n.3333333333\n.3.33.33.33\n\n..33333333\n..33.33333\n..33.33333\n...333333\n....3333\n.....33",
    }
    for i, (ramp, k) in enumerate(marks):
        p = Px(24, 24)
        for a in range(0, 360, 2):
            t = math.radians(a)
            p.dot(round(11.5 + 10.6 * math.cos(t)), round(11.5 + 10.6 * math.sin(t)), ramp, 1)
            if (a // 12) % 2:
                p.dot(round(11.5 + 9.2 * math.cos(t)), round(11.5 + 9.2 * math.sin(t)), ramp, 1)
        q = Px().s(art[k].replace("3", "1"), ramp, 0, 0).centre()
        p.blit(q, 4, 4)
        for n, xy in enumerate(sorted(p.p)):
            if (xy[0] * 7 + xy[1] * 13 + i * 5 + (xy[0] * xy[1]) % 5) % 17 == 0:
                p.dot(*xy, ramp, 2)
            elif (xy[0] * 5 + xy[1] * 11 + i * 3) % 41 == 0:
                p.p[xy] = (ramp, 2, 120)
        put(f"stamp_{i}", p)


def build(add):
    U.clear()
    panels(), widgets(), icons(), weather(), buffs(), skills(), emotes(), misc(), together()
    import ui_bout
    ui_bout.build()
    from logo import logo
    U["logo"] = ([logo()], 0)
    for k, (fr, fps) in U.items():
        w, h = fr[0].size
        add(k, fr, w // 2 if k.startswith("marker") else 0, h - 1 if k.startswith("marker") else 0, fps)
