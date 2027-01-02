"""What one brings home from the Understory: beads, thorns, and three pieces of furniture with something growing on them."""
import math

from furniture import pic
from px import Px
from reg import fin

LEAF = ("jungle", "jungle", "grass", "grass", "grass")


def build():
    p = Px()                                    # a drop that has kept its shape, with a seed of light in it
    for y in range(1, 15):
        w = .6 + (y - 1) * .62 if y < 7 else 5 - ((y - 9.4) / 5) ** 2 * 3.4
        for x in range(16):
            if abs(x + .5 - 8) <= w:
                v = (x - 8) * .6 + (y - 8.5) * .6
                p.dot(x, y, "water", 2 if v > 2.6 else 3 if v > -1.6 else 4)
    p.dots([(5, 8), (5, 9), (6, 7), (4, 10)], "white", 3).ell(9, 11, 2.2, 1.6, "ice", flat=3).dots([(9, 11)], "yellow", 3)
    fin("dew_bead", p)
    p = Px()                                    # a length of briar with three hooks on it
    for i in range(40):
        u = i / 39
        x, y = 2.5 + 10 * u, 13 - 10.5 * u + 2.2 * math.sin(u * 3.1)
        for a, b, t in ((0, 0, 3), (1, 0, 2), (0, 1, 2), (1, 1, 1)):
            p.dot(x + a, y + b, "grass", t)
    for pts in (((4, 9), (3, 8), (3, 7), (2, 6)), ((8, 7), (7, 6), (7, 5), (6, 3)), ((9, 11), (10, 12), (11, 12), (13, 13))):
        for k, (x, y) in enumerate(pts):
            p.dot(x, y, "red", (1, 2, 2, 3)[k])
        x, y = pts[1]
        p.dot(x + 1, y, "red", 1).dot(pts[2][0], pts[2][1] + 1 if pts[2][1] < 9 else pts[2][1] - 1, "red", 2)
    p.dots([(13, 5), (14, 5), (13, 6), (14, 4)], "grass", 4).dots([(14, 6), (15, 5)], "grass", 2)
    fin("green_thorn", p)


def tuft(p, x, y, w, seed=0):
    """Moss over an edge."""
    for i in range(w):
        n = 1 + (i * 7 + seed) % 3
        for j in range(n):
            p.dot(x + i, y + j, "grass", 3 if j == 0 else 2 if j < n - 1 else 1)
        if (i * 5 + seed) % 4 == 0:
            p.dot(x + i, y - 1, "grass", 4)


def daisy(p, x, y):
    return p.dots([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "white", 3).dot(x, y, "yellow", 2)


@pic
def dew_lamp():
    """Three drops on a bent stem. They light up when it gets dark, out of politeness."""
    fr = []
    for k in range(4):
        p = Px(16, 30)
        p.ell(7.5, 26.4, 5.4, 2.4, "stone", 1, 3)
        tuft(p, 3, 25, 9, 1)
        for i in range(70):                 # up, over, and down a little under the weight
            u = i / 69
            x, y = (1 - u) ** 3 * 5 + 3 * u * (1 - u) ** 2 * 3 + 3 * u * u * (1 - u) * 3 + u ** 3 * 12, (1 - u) ** 3 * 25 + 3 * u * (1 - u) ** 2 * 14 - 3 * u * u * (1 - u) * 3 + u ** 3 * 6
            p.dot(x, y, "grass", 2).dot(x + 1, y, "grass", 1)
        p.line(5, 11, 8, 12, "grass", 2)
        for x, y, d in ((4, 20, -1), (6, 17, 1)):       # two leaves
            p.dots([(x + d, y - 1), (x + 2 * d, y - 2), (x + 3 * d, y - 2), (x + 2 * d, y - 1)], "grass", 3).dot(x + 3 * d, y - 1, "grass", 2)
        p.outline()
        for j, (x, y, r) in enumerate(((11.5, 10.5, 2.7), (8.5, 16, 2.1))):
            q = Px(16, 30)
            q.ell(x, y, r, r + .4, "water", 3, 4).dot(x, y - r - 1, "grass", 2)
            q.ell(x, y + .6, r * .5, r * .5, "yellow", flat=3 if (k + j) % 4 else 2).dot(round(x - r * .5), round(y - r * .5), "white", 3)
            p.blit(q.outline(("water", 1)))
        fr.append(p)
    return fr, 3


@pic
def mossy_pillar():
    p = Px(16, 46)
    for x in range(3, 13):
        t = (3, 4, 3, 2, 3, 2, 2, 1, 2, 1)[x - 3]
        p.rect(x, 6, 1, 34, "stone", t)
    for y in (16, 28):
        p.rect(3, y, 10, 1, "stone", 1)
    for y, h in ((2, 4), (39, 5)):
        p.rect(1, y, 14, h, "stone", 2).rect(1, y, 14, 1, "stone", 4).rect(1, y + h - 1, 14, 1, "stone", 1).rect(13, y + 1, 2, h - 2, "stone", 1)
    p.outline()
    tuft(p, 1, 2, 14, 2)
    for j in range(32):                         # ivy, once and a half round
        a = j * .24
        if math.cos(a) > -.2:
            x, y = 7.5 + math.sin(a) * 5, 38 - j
            p.dot(x, y, "jungle", 1)
            if j % 2:
                p.dot(x - 1, y, "grass", 2).dot(x, y - 1, "grass", 3)
    tuft(p, 1, 40, 5, 3)
    return daisy(p, 11, 1)


@pic
def topiary_squire():
    """For which Sir Privet sat. It isn't easy to sit, when one is a hedge."""
    p = Px(16, 34)
    p.poly([(2, 25), (14, 25), (12, 33), (4, 33)], "orange", 2).rect(1, 24, 14, 2, "orange", 3).rect(3, 29, 10, 1, "orange", 1).outline()

    def clip(x, y, rx, ry, seed):
        q = Px(16, 34).ell(x, y, rx, ry, "jungle", 1, 3)
        for i in range(int(rx * ry * 1.4)):
            a, b = round(x - rx + (i * 7 + seed) % int(rx * 2)), round(y - ry + (i * 5 + seed * 3) % int(ry * 2))
            if (a, b) in q.p:
                t = q.p[a, b][1]
                q.dot(a, b, *(("grass", 3) if t == 3 else ("jungle", t + 1)))
        p.blit(q.outline())
    clip(7.5, 19.5, 5.4, 5, 1)
    clip(3, 16.6, 2.5, 2.3, 4)
    clip(12, 16.6, 2.5, 2.3, 2)
    clip(7.5, 9.6, 5, 5.4, 3)
    p.rect(4, 8, 8, 3, "ink", 0).rect(7, 5, 1, 10, "grass", 3).rect(3, 7, 10, 1, "grass", 3)
    p.dots([(5, 9), (10, 9)], "yellow", 3).dots([(5, 8), (10, 8)], "yellow", 2)
    q = Px(16, 34).line(7, 4, 9, 1, "jungle", 2).dots([(10, 1), (11, 2), (10, 0), (9, 0)], "grass", 3)
    p.blit(q.outline())
    p.blit(Px(16, 34).rect(7, 18, 2, 7, "grass", 4).rect(5, 17, 6, 1, "grass", 3).rect(7, 15, 2, 2, "brown", 3).outline())
    return daisy(p, 11, 21)
