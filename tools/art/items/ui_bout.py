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


def bosses():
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
