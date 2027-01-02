"""What the screen shows below: hearts that have been mended before, the bar of a boss, the ninth skill, a place on the lift's board."""
from px import Px
from ui import box, ic, put, two

H = "..333..222.\n.34433.3222\n34433333222\n34333333222\n33333333222\n.333333222.\n..3333222..\n...33222...\n....222....\n.....2....."


def heart(kind):
    p = Px(13, 12).s(H, "red", 1, 1)
    if kind == "empty":
        p.p = {q: ("ink", 1, 255) for q in p.p}
        p.outline(("ink", 0))
        p.dots([(3, 2), (2, 3), (4, 2)], "ink", 2)
        return p
    stitches = [(6, 3), (6, 5), (6, 7), (6, 9)]
    p.dots([(5, 3), (7, 3), (5, 5), (7, 5), (5, 7), (7, 7)], "red", 1).dots(stitches, "sand", 3)     # sewn up the middle
    if kind == "half":
        gone = heart("empty")
        p.outline()
        p.p.update({q: v for q, v in gone.p.items() if q[0] > 6})
        return p
    return p.outline()


def build():
    for k in ("full", "half", "empty"):
        put(f"pluck_{k}", heart(k))
    put("boss_bar", box(24, 13, 4, [two("wood", 0), two("yellow", 2, 1), two("wood", 1, 0), two("ink", 0)]))
    put("boss_fill", box(12, 5, 1, [(("red", 3), ("red", 1)), two("red", 2)]))
    put("foe_bar", box(8, 4, 1, [two("ink", 0), two("ink", 1)]))
    put("foe_fill", box(4, 2, 0, [(("red", 3), ("red", 2))]))
    # The ninth skill: a heart that has tied its headband
    p = Px().s("""
        ..333...222
        .34433.33222
        344333333322
        aabbbbbbbbaaa
        bbbbbbbbbbba.a
        330033300322.a
        .3330330322
        .3330330322
        ..33333322
        ...333322
        ....3322
        .....32
        """, "red teal", 1, 2)
    p.dots([(0, 5), (1, 5)], "teal", 3)
    put("skill_pluck", p.outline())
    # A hatch in the grass, and two eyes in the dark
    ic("icon_muddle", """
        ..dddddddd
        .dccccccccd
        .dcddddddcd
        ddcddddddcdd
        dbbbbbbbbbbd
        cb00000000bc
        cb03300330bc
        cb03x003x0bc
        cb00000000bc
        cbbbbbbbbbbc
        .cccccccccc
        """, "ink wood")
    # Steps down
    ic("icon_lift", """
        ....33
        ...3333
        ..333333
        ....33
        ....33
        .aaaaaaaa
        ....22
        ....22
        ..222222
        ...2222
        ....22
        """, "yellow wood")
    bosses()
    panes()


def bosses():
    # An arch in a wall, and something green looking out
    p = Px().ell(7.5, 7, 6, 6, "stone", flat=3).rect(2, 7, 12, 7, "stone", 3).rect(2, 7, 1, 7, "stone", 4).rect(13, 7, 1, 7, "stone", 2)
    p.ell(7.5, 7.5, 3.6, 3.8, "teal", flat=0).rect(4, 8, 8, 6, "teal", 0)
    p.dots([(4, 2), (11, 2), (2, 5), (13, 5), (2, 10), (13, 10)], "stone", 1)
    p.rect(5, 12, 6, 1, "stone", 2).rect(4, 13, 8, 1, "stone", 3).dots([(6, 8), (9, 8)], "yellow", 3)
    p.dots([(2, 3), (3, 2), (4, 1), (3, 3), (11, 1), (12, 2), (12, 3), (13, 4), (7, 0), (8, 0), (8, 1)], "grass", 3).dots([(2, 4), (3, 4), (12, 4), (12, 5), (8, 2), (5, 3)], "grass", 2)
    put("icon_understory", p.outline())
    # The Unmown, before anybody has found its eyes
    p = Px().ell(7.5, 8.4, 6.8, 5.8, "grass", flat=3)
    p.dots([(3, 2), (4, 1), (4, 2), (11, 2), (12, 1), (12, 2), (3, 3), (12, 3)], "grass", 3)
    for i, x in enumerate(range(1, 15)):
        p.line(x, 4 + (i + 1) % 2, x, 8 + (i * 2) % 3, "grass", 4 if i % 3 else 2)
        p.dot(x, 13 + i % 2, "grass", 2) if 3 < x < 12 else None
    p.ell(7.5, 10.4, 2.3, 1.4, "brown", flat=1).dot(6, 10, "brown", 4).line(6, 13, 9, 13, "jungle", 0)
    p.dots([(12, 6), (14, 6), (13, 5), (13, 7)], "white", 3).dot(13, 6, "yellow", 2)
    put("boss_unmown", p.outline())
    ic("boss_old_wardrobe", """
        .333333333333.
        33322222222222
        .111111111111.
        .2wxx2222wxx2.
        .2wxx2222wxx2.
        .222222222222.
        .111111111111.
        .333322333222.
        .322222322222.
        .3222aa322222.
        .322222322222.
        .322222322222.
        .111111111111.
        .11........11.
        """.replace("2aa3", "2a1a").replace("223", "213"), "wood yellow")


def panes():
    """Glass from the round window of the Hedge Hall, in the order in which it is found."""
    rim, rim2, rim3 = [(2, 4), (8, 1), (14, 4), (11, 14), (5, 14)], [(1, 6), (6, 1), (14, 9), (9, 14), (4, 12)], [(1, 3), (9, 1), (14, 7), (12, 13), (3, 14)]
    small = [(3, 3), (12, 2), (13, 12), (4, 14)]
    for n, (pts, ramp, sign) in enumerate(((rim, "water", None), (rim2, "grass", None), (rim3, "water", None), (small, "ice", "hand"), (rim, "orange", "leaf")), 1):
        p = Px().poly(pts, ramp, 2)
        for x, y in list(p.p):
            if (x, y - 1) not in p.p or (x - 1, y) not in p.p:
                p.dot(x, y, ramp, 4)
            elif (x, y + 1) not in p.p or (x + 1, y) not in p.p:
                p.dot(x, y, ramp, 1)
            elif (x + y) % 9 < 2:
                p.dot(x, y, ramp, 3)
        if sign == "hand":
            p.dots([(6, 6), (8, 5), (10, 6), (6, 7), (8, 6), (10, 7), (11, 9), (7, 8), (8, 7), (9, 8)], "sand", 3).rect(6, 8, 5, 3, "sand", 2).rect(7, 11, 3, 1, "sand", 1)
        elif sign == "leaf":
            p.ell(8, 7.6, 2.6, 3.2, "grass", flat=2).line(8, 5, 8, 12, "grass", 1).dots([(7, 6), (6, 7), (7, 8)], "grass", 3)
        put(f"pane_{n}", p.outline(("ink", 1)))
