"""The ranch and the torn maps: eggs, what the herd sheds, dishes, the poncho and two halves of a map."""
import math

from food import bowl, plate
from px import Px
from reg import I, fin, it, put


def produce():
    p = Px()
    for x, y, r in ((7.5, 4.6, 3.4), (4, 7.6, 3), (11, 7.6, 3), (5, 11, 3), (10, 11, 3), (7.5, 9, 3.6)):
        p.ell(x, y, r, r, "sand", 1, 3)
    for x, y in ((7, 4), (4, 8), (11, 8), (7, 11)):       # curls
        p.dots([(x - 1, y - 1), (x, y - 2), (x + 1, y - 1), (x + 1, y), (x, y + 1), (x - 1, y + 1), (x - 2, y)], "sand", 1).dots([(x, y), (x - 1, y)], "sand", 3)
    fin("tuft_fleece", p.dots([(6, 0), (9, 1), (1, 5), (14, 5), (1, 13), (13, 13), (0, 9), (15, 9)], "sand", 2))
    p = Px()
    for i in range(40):     # a plume: barbs hanging off a bent shaft
        u = i / 39
        x, y = 1.5 + 7 * u + 4 * u * u, 14.5 - 15 * u + 3.4 * u * u
        w = 4.6 * math.sin(min(1, u * 1.25 + .02) * math.pi * .62) if u > .22 else 0
        for s in (-1, 1):
            for k in range(1, round(w * (1.15 if s > 0 else .8)) + 1):
                e = k >= round(w * (1.15 if s > 0 else .8))
                p.dot(x + s * k * .8, y + k * .62, *(("teal", 2 if i % 4 < 2 else 1) if e else ("sand", 3 if i % 4 < 2 else 2)))
    for i in range(40):
        u = i / 39
        p.dot(1.5 + 7 * u + 4 * u * u, 14.5 - 15 * u + 3.4 * u * u, "wood", 3)
    fin("quill_plume", p)
    p = Px()
    for y, w in ((6, 5), (7, 5.6), (8, 6), (9, 6), (10, 6), (11, 5.4), (12, 4.6), (13, 3.4)):
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, "white", 3 if x < 5 and y < 11 else 1 if x > 11 or y > 11 else 2)
    for x, y in ((3, 9), (4, 9), (3, 10), (6, 11), (7, 11), (6, 12), (11, 10), (12, 10), (12, 9), (9, 12)):
        p.dot(x, y, "purple", 2)
    p.outline()
    q = Px().ell(7.5, 4.6, 5.6, 2, "yellow", 2, 3).rect(3, 6, 3, 2, "yellow", 2).rect(4, 8, 1, 2, "yellow", 2).rect(8, 6, 4, 3, "yellow", 2).rect(9, 9, 2, 2, "yellow", 2)
    q.dots([(9, 7), (9, 8), (4, 7), (5, 4), (6, 4), (4, 5)], "white", 3).dots([(10, 10), (11, 8), (5, 7)], "yellow", 1)
    q.outline(("yellow", 0))
    for k in [k for k, v in q.p.items() if k[1] > 5 and v[:2] == ("yellow", 0) and k not in p.p]:
        del q.p[k]
    put("dapple_cream", p.blit(q))


def eggs():
    def egg(ramp, lo=1, hi=None):
        p = Px()
        for y in range(1, 15):
            w = {1: 1.6, 2: 2.6, 3: 3.4, 4: 4, 5: 4.5, 6: 5, 7: 5.3, 8: 5.5, 9: 5.6, 10: 5.5, 11: 5.2, 12: 4.6, 13: 3.6, 14: 2}[y]
            for x in range(16):
                if abs(x - 7.5) <= w:
                    v = (x - 7.5) * .7 + (y - 7) * .75
                    p.dot(x, y, ramp, {0: lo, 1: lo + 1}.get(int(v < 3.4) + int(v < -3.2), hi if hi is not None else lo + 2))
        return p
    p = egg("wood", 2, 4)       # shaggy: strands of a fringe hanging over the top
    for x, y, n in ((4, 5, 4), (6, 2, 6), (8, 3, 7), (10, 4, 5), (12, 7, 3), (3, 8, 3)):
        p.line(x, y, x, y + n - 1, "sand", 3).dot(x, y + n, "sand", 1)
    fin("tuftback_egg", p.dots([(7, 1), (6, 0), (9, 0), (8, 1)], "sand", 3).dots([(5, 12), (9, 13), (11, 11)], "wood", 1))
    p = egg("teal", 1, 3)       # barred like a plume
    for y in (4, 7, 10, 13):
        for x in range(3, 13):
            if (x, y + (x % 4 in (1, 2))) in p.p:
                p.dot(x, y + (x % 4 in (1, 2)), "white" if y % 2 else "orange", 3 if y % 2 else 2)
    fin("quillhen_egg", p)
    p = egg("pink", 2, 3)
    for x, y, r in ((5, 5, 1.6), (10, 4.4, 1), (9.6, 8.6, 2), (4.6, 10.4, 1.4), (8, 12.6, 1), (12, 11.6, .8)):
        for q in Px().ell(x, y, r, r, "purple", flat=1).p:
            if q in p.p:
                p.dot(*q, "purple", 2 if q[0] + q[1] < 14 else 1)
    fin("dapplebill_egg", p)


def food():
    p = plate(12).outline()
    q = Px().rect(3, 7, 10, 5, "wood", 3).rect(3, 7, 2, 5, "wood", 4).rect(11, 8, 2, 4, "wood", 2).rect(4, 6, 8, 2, "wood", 4)
    q.line(3, 9, 12, 9, "white", 3).dots([(4, 10), (8, 10), (9, 10)], "white", 3).dots([(6, 11), (10, 11), (5, 7), (11, 7)], "wood", 2)
    p.blit(q.outline())
    q = Px().ell(7.5, 5, 3.8, 1.8, "white", 1, 3).ell(7.5, 3.4, 2.4, 1.6, "white", 2, 3).outline()
    p.blit(q).blit(Px().ell(7.5, 1.8, 1.4, 1.2, "red", 1, 3).outline())
    put("cream_scones", p.dots([(5, 5), (10, 6)], "red", 2))
    p = Px()
    for y, w, c in ((3, 4.6, ("white", 3)), (4, 4.6, ("pink", 3)), (5, 4.4, ("purple", 2)), (6, 4.2, ("pink", 3)), (7, 3.6, ("white", 3)), (8, 3, ("purple", 2)), (9, 2, ("purple", 1))):
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, *c)
    p.dots([(4, 4), (4, 5), (4, 6), (5, 7)], "white", 3).dots([(6, 5), (9, 6), (7, 4), (10, 4)], "white", 2)
    p.rect(7, 10, 2, 3, "ice", 2).rect(5, 13, 6, 1, "ice", 1).line(5, 13, 8, 13, "ice", 3)
    p.ell(6.5, 1.6, 1.6, 1.2, "white", 2, 3).ell(9, 1.8, 1.4, 1.3, "red", 1, 3)
    fin("berry_fool", p.dots([(11, 1), (12, 0)], "grass", 3))
    p = bowl("purple", 8, ("white", 3))
    p.dots([(4, 8), (5, 8), (8, 7), (9, 7)], "yellow", 3).dots([(6, 9), (10, 8), (7, 8)], "grass", 2).dots([(7, 7), (11, 8), (5, 7)], "yellow", 2)
    for x, y in ((5, 1), (6, 2), (6, 3), (5, 4), (9, 0), (10, 1), (10, 2), (9, 3)):
        p.dot(x, y, "white", 3, 200)
    fin("cream_chowder", p)


def poncho():
    it("fleece_poncho", """
        .....3333
        ....3b33b3
        ....33bb33
        ...33333333
        ..3333333333
        ..3333333333
        .h2h2h2h2h2h2
        .2h2h2h2h2h2h
        .333333333333
        33333333333333
        3c3c3c3c3c3c3c
        c3c3c3c3c3c3c3
        22222222222222
        3.3.3.3.3.3.3.
        """, "sand orange teal", bevel=False)


BEETLE = "h....h\n.h..h.\n.ffff.\nffxxff\nh2ff2h\nffxxff\n.ffff.\nh....h"


def halves():
    """One sheet torn down the middle: a beetle for a signature, half on each side."""
    whole = Px(28, 16).rect(1, 2, 26, 12, "sand", 3).rect(1, 13, 26, 1, "sand", 1).rect(1, 2, 26, 1, "white", 2)
    whole.dots([(3, 6), (4, 5), (5, 5), (6, 6), (7, 6), (8, 7), (9, 7)], "wood", 2)           # a shore
    whole.dots([(3, 11), (4, 11), (5, 10), (24, 5), (23, 4), (22, 5)], "grass", 1).dots([(3, 9), (5, 8), (4, 9), (7, 9)], "water", 2)
    whole.dots([(17, 11), (19, 11), (21, 10)], "red", 1).s("2.2\n.2.\n2.2", "red", 22, 8)      # dots to a cross
    whole.dots([(18, 5), (19, 4), (20, 5)], "wood", 2)
    whole.s("""
        2....2
        .2..2.
        .c33d.
        cc33dd
        2c33d2
        cc33dd
        .c33d.
        2....2
        """.replace("3", "0"), "ink teal", 11, 4)
    tear = {2: 0, 3: 1, 4: 0, 5: -1, 6: 0, 7: 1, 8: 1, 9: 0, 10: -1, 11: 0, 12: 1, 13: 0}
    left, right = Px(), Px()
    for (x, y), v in whole.p.items():
        if x < 14 + tear[y]:
            left.dot(x, y, *v[:2])
        else:
            right.dot(x - 12, y, *v[:2])
    for y, d in tear.items():
        left.dot(13 + d, y, "white", 3)
        right.dot(2 + d, y, "white", 3)
    for k, p in (("left", left), ("right", right)):
        fin(f"map_half_{k}", p)


def build():
    produce(), eggs(), food(), poncho(), halves()
