"""Things for more than one pair of paws: the big pot, the very long plank, the big dig, the visitors' book; and the ranch."""
import math
import pathlib
import sys

import numpy as np

from buildings import lantern
from fixtures import pillow
from lib import Cv, c, col, rng
from nature import finish

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "characters"))      # last: only for the herd
import herd  # noqa: E402

D = {}


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


@obj("big_pot")
def big_pot(s, d):
    fr = []
    for k in range(4):
        t = Cv(40, 44)
        for x, w in ((4, 8), (13, 7), (21, 8), (29, 8)):                                 # ring of stones
            t.rect(x, 37, w - 1, 5, "stone2"); t.rect(x, 37, w - 2, 1, "stone4"); t.rect(x, 41, w - 1, 1, "stone1")
        t.outline()
        for i, x in enumerate((9, 14, 19, 24, 29)):                                      # low flames between them
            h = (6, 8, 5, 7)[(i + k) % 4]
            t.poly([(x - 3, 40), (x, 40 - h), (x + 3, 40)], "orange2"); t.poly([(x - 1.6, 40), (x, 42 - h), (x + 1.6, 40)], "yellow3")
        p = Cv(40, 44)
        for y in range(15, 38):
            v = (y - 15) / 22
            w = 16.4 * math.sqrt(max(0, 1 - max(0, (v - .3) / .74) ** 2)) if v > .3 else 15.2 + v * 4
            for x in range(round(19.5 - w), round(19.5 + w) + 1):
                u = (x - 19.5) / w
                p.px(x, y, "ink3" if -.76 < u < -.5 and .1 < v < .7 else "ink2" if u < .1 else "ink1")
        for x in (2, 35):
            p.rect(x, 20, 3, 5, "ink2"); p.px(x + 1, 22, "ink0")
        p.outline()
        p.ell(19.5, 14.5, 17, 5.4, "ink1"); p.ell(19.5, 13.8, 17, 5, "ink3"); p.ell(19.5, 14, 14.6, 3.9, "ink0")
        p.ell(19.5, 14.6, 14, 3.4, "orange1"); p.ell(18.5, 14.8, 11, 2.4, "orange2")
        for i, (x, y, r) in enumerate(((11, 14, "red2"), (17, 16, "grass2"), (24, 13, "yellow3"), (28, 15, "red2"), (14, 13, "yellow3"), (21, 15, "white2"))):
            yy = y + (1 if (i + k) % 4 == 0 else 0)
            p.rect(x, yy, 2, 1, r)
        x = (13, 25, 19, 29)[k]
        p.ell(x, 14, 1.6, 1, "orange3"); p.px(x, 13, "white3")                            # one fat bubble
        p.line(27, 14, 35, 2, "wood2", 2); p.line(27, 13, 35, 1, "wood3")                 # a ladle nobody can reach
        p.outline(only=p.m_rect(26, 0, 14, 12))
        t.blit(p, 0, 0)
        for i in range(3):                                                               # steam
            y = 11 - ((k * 2 + i * 4) % 11)
            t.rect(8 + i * 6 + round(math.sin(y * .8 + i)), y, 2, 2, c("white", 3, 150 - (11 - y) * 9))
        if s == "winter":
            pillow(t, 4, 36, 7, 2); pillow(t, 29, 36, 7, 2, 1)
        fr.append(finish(t, (19.5, 41, 18, 2.2), outline=False))
    return fr


def seesaw(tilt):
    def f(s, d):
        t = Cv(64, 32)
        t.poly([(24, 31), (30, 15), (34, 15), (40, 31)], "wood1"); t.poly([(24, 31), (30, 15), (32, 15), (32, 31)], "wood2")
        t.line(26, 30, 31, 16, "wood3"); t.rect(24, 29, 17, 2, "wood2"); t.rect(24, 29, 17, 1, "wood3")
        t.outline()
        p = Cv(64, 32)
        for x in range(1, 63):
            y = round(15 + tilt * (x - 31.5) / 31.5 * 7)
            p.rect(x, y, 1, 4, "wood2"); p.px(x, y, "wood4" if x % 9 else "wood3"); p.px(x, y + 3, "wood1")
            if 4 <= x < 13 or 51 <= x < 60:                                               # seats: a folded blanket on each end
                r = "red" if x < 30 else "teal"
                p.rect(x, y - 1, 1, 3, f"{r}2"); p.px(x, y - 1, f"{r}3"); p.px(x, y + 1, "white3" if x % 3 == 0 else f"{r}2")
            if x in (15, 48):                                                            # handles
                p.rect(x, y - 6, 1, 6, "stone2"); p.rect(x - 1, y - 6, 3, 1, "stone4")
        p.rect(30, 15, 4, 4, "yellow1"); p.rect(30, 15, 4, 1, "yellow3"); p.px(31, 17, "wood0")
        p.outline()
        t.blit(p, 0, 0)
        return t
    return f


D["seesaw"], D["seesaw_left"], D["seesaw_right"] = seesaw(0), seesaw(-1), seesaw(1)


def big_dig(stage):
    """A roped-off patch, and a long neighbour of long ago coming out of it. Lies flat: people work on it."""
    def f(s, d):
        t = Cv(64, 48)
        r = rng("bigdig")
        E = ["brown0", "brown1", "brown2", "brown3"]
        x, y = t.grid()
        wob = 1.4 * np.sin(x * .5) + np.cos(y * .7 + x * .2)
        rim = ((x - 31.5) / 28) ** 2 + ((y - 25) / 18.5) ** 2
        grow = (0, .55, .82, 1)[stage]
        if not stage:
            t.put(rim + wob * .02 < .8, c("brown", 2, 150))
            for px, py in ((16, 18), (28, 30), (42, 17), (47, 31), (22, 27), (34, 14), (37, 24)):
                t.rect(px, py, 4, 2, "brown1"); t.rect(px, py - 1, 3, 1, "brown3")
            t.line(27, 21, 37, 27, "white2"); t.line(27, 27, 37, 21, "white2")              # chalk cross
            t.curve([(44, 25), (47, 21), (50, 23)], "sand3", 2)                            # the first hint
        else:
            t.put(rim + wob * .02 < .95, E[3]); t.put(rim + wob * .02 < .86, E[1])
            pit = ((x - 31.5) / 27) ** 2 + ((y - 27) / 17) ** 2 + wob * .02 < .84
            t.put(pit, E[2])
            for _ in range(34):
                a, b = r.randrange(8, 56), r.randrange(12, 41)
                if pit[b, a]:
                    t.rect(a, b, r.choice((1, 2)), 1, r.choice((E[1], E[3])))
            b = Cv(64, 48)
            bones = lambda k: stage >= k  # noqa: E731
            if bones(1):                                                                 # skull
                b.ell(13, 21, 5, 3.8, "sand2"); b.ell(12.6, 20.4, 4.6, 3.2, "sand3"); b.rect(5, 21, 7, 3, "sand3"); b.rect(5, 24, 8, 1, "sand2")
                b.ell(13, 20.4, 1.2, 1.2, "brown0"); b.pts([(6, 25), (8, 25), (10, 25)], "white3")
            path = [(18, 21), (22, 18), (27, 18), (31, 21), (35, 24), (40, 25), (45, 24), (50, 21), (54, 17), (55, 12)]
            n = (0, 4, 7, 10)[stage]
            for i, (a, q) in enumerate(path[:n]):                                         # spine
                b.rect(a - 1, q - 1, 4, 3, "sand2"); b.rect(a - 1, q - 1, 3, 2, "sand3"); b.px(a, q - 1, "white3")
            if bones(2):
                for i, (a, q) in enumerate(((26, 21), (30, 24), (34, 27), (38, 28))):
                    b.curve([(a, q), (a - 4, q + 6), (a + 1, q + 11 - abs(i - 1.5) * 1.4)], "sand2", 2); b.curve([(a - 1, q), (a - 5, q + 6), (a, q + 10 - abs(i - 1.5) * 1.4)], "sand3")
            if bones(3):
                for (a, q), (e, g) in (((43, 27), (46, 35)), ((46, 35), (51, 36)), ((24, 17), (22, 11)), ((22, 11), (27, 9))):
                    b.line(a, q, e, g, "sand2", 2); b.line(a - 1, q, e - 1, g, "sand3")
                    b.rect(e - 1, g - 1, 3, 3, "sand3")
            b.outline(color="brown0")
            t.blit(b, 2, 0)
            for a, q in ((52, 38), (9, 37), (12, 11))[:stage]:                            # spoil heaps
                h = Cv(64, 48)
                h.ell(a, q, 6, 3, E[1]); h.ell(a - .6, q - 1, 5, 2.4, E[3]); h.pts([(a - 2, q - 2), (a + 1, q - 1)], "sand2"); h.outline(); t.blit(h, 0, 0)
        p = Cv(64, 48)                                                                    # stakes, rope and rags
        for (a, q), (e, g) in (((3, 6), (32, 3)), ((32, 3), (60, 6)), ((3, 6), (3, 42)), ((60, 6), (60, 42)), ((3, 42), (22, 44)), ((42, 44), (60, 42))):
            m = ((a + e) / 2 + (0 if a != e else 0), (q + g) / 2 + (3 if a != e else 0))
            p.curve([(a, q), m, (e, g)], "sand3")
        for a, q in ((3, 6), (32, 3), (60, 6), (3, 24), (60, 24), (3, 42), (22, 44), (42, 44), (60, 42)):
            p.rect(a - 1, q - 2, 2, 5, "wood2"); p.rect(a - 1, q - 2, 1, 5, "wood3"); p.px(a - 1, q - 3, "red2"); p.px(a, q - 3, "red2")
        for a, q, r2 in ((17, 6, "red2"), (46, 6, "yellow2"), (12, 44, "yellow2"), (51, 44, "red2")):
            p.rect(a, q, 2, 2, r2); p.px(a, q + 2, r2)
        p.outline(); t.blit(p, 0, 0)
        return t
    return f


for _k in range(4):
    D[f"big_dig_{_k}"] = big_dig(_k)
D["big_dig"] = D["big_dig_0"]


@obj("guestbook_obj")
def guestbook(s, d):
    t = Cv(20, 30)
    t.rect(8, 14, 4, 13, "wood2"); t.rect(8, 14, 1, 13, "wood3"); t.rect(11, 14, 1, 13, "wood1")
    t.rect(4, 26, 12, 3, "wood2"); t.rect(4, 26, 12, 1, "wood3"); t.rect(4, 28, 12, 1, "wood1")
    t.poly([(1, 15), (4, 6), (16, 6), (19, 15)], "wood2"); t.rect(1, 14, 18, 2, "wood3"); t.rect(1, 16, 18, 1, "wood1")
    t.outline()
    b = Cv(20, 30)
    b.poly([(3, 13), (5, 5), (15, 5), (17, 13)], "white2"); b.poly([(3, 13), (5, 5), (10, 5), (10, 13)], "white3"); b.rect(9, 5, 2, 8, "white1")
    b.outline(color="wood1")
    b.pts([(6, 8), (7, 8), (6, 9), (7, 9), (6, 11)], "red2"); b.pts([(13, 7), (14, 8), (13, 8), (12, 8), (13, 9)], "water2"); b.pts([(13, 11), (14, 11)], "grass2")
    t.blit(b, 0, 0)
    t.line(15, 8, 18, 1, "ice2"); t.line(16, 7, 18, 2, "white3"); t.px(15, 9, "ink0")         # quill
    t.rect(16, 11, 3, 3, "ink1"); t.px(16, 11, "ink3")
    if s == "winter":
        pillow(t, 5, 24, 10, 2)
    return finish(t, (10, 28, 8, 1.6), outline=False)


# ---------------------------------------------------------------- the ranch
def animal(kind, coat, d):
    """A standing herd animal on a small canvas."""
    im = herd.frame(kind, coat, d, False, 0)
    t = Cv(*im.size)
    t.a = np.array(im)
    return t


@obj("door_ranch")
def gate(s, d):
    t = Cv(48, 48)
    for x in (2, 41):
        t.rect(x, 8, 5, 39, "wood2"); t.rect(x, 8, 2, 39, "wood3"); t.rect(x + 4, 8, 1, 39, "wood1"); t.rect(x - 1, 6, 7, 2, "wood3"); t.rect(x - 1, 8, 7, 1, "wood1")
        for y in (17, 30, 40):
            t.px(x + 2, y, "wood1")
    t.outline()
    for x0, hinge in ((8, 8), (30, 39)):                                                # two leaves folded back against the posts
        g = Cv(48, 48)
        for y in (26, 32, 39):
            g.rect(x0, y, 10, 3, "white2"); g.rect(x0, y, 10, 1, "white3")
        for x in (x0, x0 + 8):
            g.rect(x, 23, 2, 21, "white2"); g.rect(x, 23, 1, 21, "white3")
        g.rect(hinge, 27, 1, 2, "ink2"); g.rect(hinge, 40, 1, 2, "ink2")
        g.outline(); t.blit(g, 0, 0)
    b = Cv(48, 48)
    b.rect(4, 9, 40, 12, "wood2"); b.rect(4, 9, 40, 1, "wood4"); b.rect(4, 13, 40, 1, "wood1"); b.rect(4, 17, 40, 1, "wood1"); b.rect(4, 20, 40, 1, "wood1")
    b.outline(); t.blit(b, 0, 0)
    q = animal("tuftback", "cream", "down")                                              # a tuftback looks out of the sign
    q.a[18:] = 0
    t.blit(q, 12, 2)
    for x, r in ((9, "pink"), (37, "yellow")):
        t.ell(x, 15, 2, 2, f"{r}2"); t.px(x, 15, "white3")
    if s == "winter":
        pillow(t, 4, 7, 12, 3); pillow(t, 32, 7, 12, 3, 1)
    for x in (5, 43):
        for i in (-3, 0, 2):
            t.line(x + i, 47, x + i + (i > 0) - (i < 0), 43, "white2" if s == "winter" else "grass1")
    return t


@obj("exit_ranch")
def trodden(s, d):
    t = Cv(32, 16)
    x, y = t.grid()
    m = ((x - 15.5) / 15) ** 2 + ((y - 7.5) / 7) ** 2
    m = m + .1 * np.sin(x * 1.3 + y) + .06 * np.cos(y * 2 + x * .6)
    t.put(m < 1, "sand1"); t.put(m < .78, "sand2")
    for a, b in ((8, 5), (14, 9), (19, 5), (24, 9)):                                      # tracks, going out
        t.pts([(a, b), (a + 2, b), (a + 1, b + 1), (a, b + 1), (a + 2, b + 1), (a + 1, b + 2)], "wood3")
    t.pts([(5, 10), (27, 5), (12, 3), (20, 13)], "sand3")
    return t


def body(snow):
    t = Cv(92, 80)
    t.rect(8, 40, 76, 37, "wood2")
    for x in range(8, 84, 6):
        t.rect(x, 40, 1, 37, "wood1"); t.rect(x + 1, 40, 1, 37, "wood3")
    t.rect(8, 74, 76, 3, "stone2"); t.rect(8, 74, 76, 1, "stone4")
    t.rect(6, 38, 4, 39, "wood1"); t.rect(82, 38, 4, 39, "wood1"); t.rect(6, 38, 1, 39, "wood3"); t.rect(82, 38, 1, 39, "wood3")
    # door: two halves, the upper one ajar
    t.rect(20, 48, 20, 29, "white2"); t.rect(22, 50, 16, 27, "red1"); t.rect(22, 50, 16, 12, "ink1")
    t.rect(22, 63, 16, 14, "red2"); t.rect(22, 63, 16, 1, "white2"); t.line(23, 75, 36, 65, "white2", 2); t.line(23, 65, 36, 75, "white2", 2)
    t.rect(28, 55, 5, 7, "ink2")
    # feed room
    t.rect(48, 48, 32, 29, "wood1"); t.rect(50, 50, 28, 27, "brown0")
    t.rect(50, 60, 28, 1, "wood2"); t.rect(50, 61, 28, 1, "wood1")
    for x, r in ((52, "red"), (59, "yellow"), (66, "teal"), (72, "orange")):                # jars
        t.rect(x, 54, 5, 6, f"{r}2"); t.rect(x, 54, 1, 6, f"{r}3"); t.rect(x, 53, 5, 1, "white2")
    t.rect(51, 67, 15, 10, "yellow1"); t.rect(51, 67, 15, 2, "yellow2"); t.rect(51, 72, 15, 1, "orange1"); t.rect(57, 67, 2, 10, "wood2")
    t.ell(72, 72, 5, 5, "sand2"); t.ell(71, 71, 4, 4, "sand3"); t.rect(70, 66, 5, 2, "red2")
    t.outline()
    # roof
    r = Cv(92, 80)
    tn = ("white1", "white2", "white3") if snow else ("grass0", "grass1", "grass2", "grass3")
    m = r.m_poly([(1, 42), (14, 12), (78, 12), (91, 42)])
    r.put(m, col(tn[1] if not snow else "white2"))
    rr = rng("shedroof")
    for y in range(15, 42, 4):
        for x in range(0, 92, 5):
            xx = x + rr.randrange(3) + (y // 4 % 2) * 2
            if 0 < xx < 89 and m[y, xx] and m[y, min(91, xx + 2)]:
                r.rect(xx, y, 2, 1, tn[-1]); r.rect(xx + 1, y + 1, 2, 1, tn[0] if not snow else "white1")
    r.put(m & r.m_rect(0, 12, 92, 2), tn[-1])
    for x in range(0, 91, 3):                                                            # ragged eaves
        h = 2 + rr.randrange(3)
        r.rect(x + 1, 41, 3 if x < 88 else 2, h, tn[1]); r.rect(x + 1, 41, 1, h, tn[2])
    if not snow:
        for x, y, f in ((18, 24, "pink3"), (33, 18, "white3"), (52, 30, "yellow3"), (70, 21, "pink3"), (79, 35, "white3"), (12, 36, "yellow3"), (42, 36, "white3")):
            r.pts([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], f); r.px(x, y, "orange2")
    r.outline(); t.blit(r, 0, 0)
    lantern(t, 44, 50)
    if snow:
        pillow(t, 50, 65, 16, 2, 1)
    return t


@obj("ranch_shed")
def shed(s, d):
    """Low, wide, grass on the roof; a door on the left and an open feed room on the right."""
    snow = s == "winter"
    t = body(snow)
    o = Cv(92, 88)
    o.blit(t, 0, 8)
    t = o
    v = Cv(92, 88)                                                                       # weathervane: a quillhen
    v.rect(45, 12, 1, 9, "ink2"); v.rect(38, 17, 15, 1, "ink2"); v.outline()
    q = animal("quillhen", "dawn", "side")
    q.a[18:] = 0
    q.recolor(q.on(), lambda k: c("yellow", min(2, max(0, round((sum(k[:3]) / 3 - 90) / 60)))))
    v.blit(q, 33, -4); t.blit(v, 0, 0)
    return finish(t, (46, 85, 42, 2.4), outline=False)


@obj("ranch_nursery")
def nursery(s, d):
    """An open hutch with a warm lamp over a nest of straw."""
    t = Cv(40, 40)
    t.rect(4, 14, 32, 23, "wood1"); t.rect(6, 15, 28, 20, "brown0"); t.rect(6, 15, 28, 8, "brown1")
    t.poly([(12, 34), (18, 17), (22, 17), (28, 34)], c("orange", 2)); t.poly([(15, 34), (19, 18), (21, 18), (25, 34)], "orange3")
    t.rect(3, 13, 3, 24, "wood3"); t.rect(34, 13, 3, 24, "wood2"); t.rect(3, 13, 1, 24, "wood4")
    t.outline()
    q = Cv(40, 40)
    q.rect(19, 13, 2, 3, "ink2"); q.poly([(16, 20), (18, 15), (22, 15), (24, 20)], "red2"); q.line(16, 19, 18, 15, "red3"); q.rect(18, 20, 4, 1, "yellow3")
    q.outline(); t.blit(q, 0, 0)
    n = Cv(40, 40)
    n.ell(20, 32, 12, 4.6, "yellow0"); n.ell(20, 30.6, 12, 4, "yellow2"); n.ell(20, 30.4, 8.6, 2.6, "yellow0")
    r = rng("nursery")
    for i in range(26):
        a = r.random() * math.tau
        x, y = 20 + math.cos(a) * 10.4, 31.6 + math.sin(a) * 3.4
        n.line(x - 2, y, x + 2, y + r.choice((-1, 0, 1)), r.choice(("yellow3", "yellow1", "sand2")))
    n.outline(); t.blit(n, 0, 0)
    t.rect(4, 35, 32, 3, "wood2"); t.rect(4, 35, 32, 1, "wood4"); t.rect(4, 37, 32, 1, "wood1")
    f = Cv(40, 40)                                                                       # shingle roof with a paw-print board
    f.poly([(1, 14), (6, 4), (34, 4), (39, 14)], "teal2")
    for y in (4, 7, 10, 13):
        f.line(2 + (14 - y) // 2, y, 37 - (14 - y) // 2, y, "teal3" if y == 4 else "teal1")
        for x in range(4 + y % 2 * 2, 37, 5):
            if y < 13:
                f.px(x, y + 1, "teal1"); f.px(x, y + 2, "teal1")
    f.outline(); t.blit(f, 0, 0)
    b = Cv(40, 40)
    b.ell(20, 8, 5, 4.4, "white2"); b.ell(19.6, 7.6, 4.4, 3.8, "white3"); b.outline()
    b.art(17, 5, [".p.p..", "p...p.", ".ppp..", "ppppp.", ".p.p.."], dict(p="pink2"))
    t.blit(b, 0, 0)
    if s == "winter":
        pillow(t, 5, 2, 11, 3); pillow(t, 25, 2, 10, 3, 2)
    return finish(t, (20, 37.4, 18, 2), outline=False)


@obj("feed_trough")
def trough(s, d):
    t = Cv(32, 22)
    for x in (4, 24):
        t.rect(x, 12, 4, 9, "wood1"); t.rect(x, 12, 1, 9, "wood3")
    t.outline()
    b = Cv(32, 22)
    b.poly([(1, 8), (31, 8), (28, 18), (4, 18)], "wood2"); b.rect(1, 7, 30, 2, "wood3"); b.rect(1, 7, 30, 1, "wood4"); b.line(3, 13, 29, 13, "wood1"); b.rect(4, 17, 24, 1, "wood1")
    b.outline(); t.blit(b, 0, 0)
    q = Cv(32, 22)
    q.ell(15.5, 7, 13, 3, "yellow1"); q.ell(14.5, 6, 11, 2.6, "yellow2")
    for x, y, r in ((7, 5, "red2"), (13, 3, "grass2"), (19, 4, "orange2"), (24, 5, "red2"), (10, 6, "yellow3"), (17, 6, "yellow3"), (21, 6, "grass2")):
        q.rect(x, y, 3, 2, r); q.px(x, y, {"red2": "red3", "grass2": "grass3", "orange2": "orange3"}.get(r, "white3"))
    q.a[8:] = 0
    q.outline(); q.a[8:] = 0
    t.blit(q, 0, 0)
    if s == "winter":
        pillow(t, 9, 2, 13, 3)
    return finish(t, (16, 20, 14, 1.8), outline=False)
