"""The `fx` atlas: one-shot effects, weather and light. Effects are centred on the spot they happen at."""
import math

from PIL import Image

from palette import c
from px import Px

TAU = math.tau


def ring(p, cx, cy, rx, ry, ramp, tone, a0=0, a1=360, gap=0, a=255):
    n = max(12, int((rx + ry) * 5))
    for i in range(n):
        d = a0 + (a1 - a0) * i / n
        if gap and int(d // gap) % 2:
            continue
        p.dot(round(cx + rx * math.cos(math.radians(d))), round(cy + ry * math.sin(math.radians(d))), ramp, tone, a)
    return p


def star(p, x, y, r, ramp="yellow", tone=2, core=3):
    """Four-point twinkle."""
    for i in range(1, r + 1):
        for dx, dy in ((i, 0), (-i, 0), (0, i), (0, -i)):
            p.dot(x + dx, y + dy, ramp, tone)
    if r > 2:
        p.dots([(x + 1, y + 1), (x - 1, y - 1), (x + 1, y - 1), (x - 1, y + 1)], ramp, tone)
    return p.dot(x, y, "white", core)


def fly(n, w, h, bits, g=.0, ox=None, oy=None, grow=1.0):
    """Bits thrown from the middle: (angle, speed, draw(p, x, y, k)). k runs 0..1."""
    out = []
    for f in range(n):
        p, k = Px(w, h), f / max(1, n - 1)
        for ang, sp, draw in bits:
            e = 1 - (1 - k) ** 2
            x = (w / 2 if ox is None else ox) + math.cos(math.radians(ang)) * sp * (.25 + .75 * e) * grow
            y = (h / 2 if oy is None else oy) - math.sin(math.radians(ang)) * sp * (.25 + .75 * e) * grow + g * k * k
            draw(p, round(x), round(y), k)
        out.append(p)
    return out


def chip(ramp, tone=2, size=3):
    def d(p, x, y, k):
        if k > .95 and size < 3:
            return
        s = size if k < .4 else size - 1 if k < .85 else 1
        q = Px(p.w, p.h).rect(x - s // 2, y - s // 2, s, max(1, s - 1), ramp, tone)
        q.dot(x - s // 2, y - s // 2, ramp, tone + 1)
        p.blit(q.outline() if s > 1 else q)
    return d


def puff(r0, r1, ramp="white", lo=1, hi=3, die=.99):
    """A ball of dust that swells, then opens into a crescent."""
    def d(p, x, y, k):
        r = r0 + (r1 - r0) * math.sin(min(1, k * 1.3) * math.pi / 2)
        if k > .55:
            r *= 1 - (k - .55) * 1.5
        if r < .6 or k > die:
            return
        q = Px(p.w, p.h).ell(x, y, r, r, ramp, lo, hi)
        if k > .6:
            for c in [c for c in q.p if math.hypot(c[0] - x - r * .5, c[1] - y - r * .5) < r * .95]:
                del q.p[c]
        p.blit(q)
    return d


HEART = ".33.22.\n3w22221\n3222221\n.22221.\n..221..\n...1..."


def chop():
    fr = []
    bits = fly(6, 40, 40, [(20, 15, chip("wood", 2)), (60, 13, chip("wood", 3, 2)), (110, 14, chip("wood", 2)), (155, 15, chip("wood", 3, 2)),
                           (200, 11, chip("grass", 2, 2)), (-20, 12, chip("grass", 2, 2))], g=12)
    for f, b in enumerate(bits):
        p = Px(40, 40)
        if f < 3:  # the bite of the axe
            r = (5, 8, 9)[f]
            for a in range(0, 360, 45):
                for i in range((0, 4, 7)[f], r + (a % 90 == 0) * 2):
                    p.dot(round(20 + math.cos(math.radians(a)) * i), round(20 + math.sin(math.radians(a)) * i), "white" if f < 2 else "yellow", 3 if f < 2 else 2)
        fr.append(p.blit(b))
    return fr, 16


def mine():
    fr = []
    bits = fly(6, 40, 40, [(25, 15, chip("stone", 2)), (70, 14, chip("stone", 3, 2)), (115, 13, chip("stone", 2)), (160, 15, chip("stone", 3, 2)), (-10, 12, chip("stone", 1, 2))], g=13)
    for f, b in enumerate(bits):
        p = Px(40, 40)
        if f < 4:
            for i, a in enumerate((10, 50, 95, 140, 185, 230, 310)):
                r0, r1 = ((0, 5), (3, 9), (7, 12), (11, 13))[f]
                for q in range(r0, r1 + (i % 2) * 2):
                    p.dot(round(20 + math.cos(math.radians(a)) * q), round(20 - math.sin(math.radians(a)) * q), "yellow", 3 if q < r1 - 1 else 2)
            if f == 0:
                star(p, 20, 20, 4)
        fr.append(p.blit(b))
    return fr, 16


def burst(bits, dust, w=56, h=44, n=8, g=12):
    a = fly(n, w, h, dust, 0, oy=h - 14)
    b = fly(n, w, h, bits, g, oy=h - 18)
    return [x.blit(y) for x, y in zip(a, b)]


def tree_fall():
    dust = [(a, s, puff(3, 6, "sand", 1, 3)) for a, s in ((5, 20), (175, 20), (40, 13), (140, 13), (90, 6), (-15, 10), (195, 10))]
    bits = [(a, s, chip(r, t, z)) for a, s, r, t, z in ((30, 22, "grass", 2, 3), (60, 20, "forest", 2, 3), (85, 23, "grass", 3, 2), (115, 20, "grass", 2, 3), (150, 22, "forest", 2, 3), (45, 13, "wood", 2, 3), (130, 14, "wood", 3, 2))]
    return burst(bits, dust), 14


def rock_break():
    dust = [(a, s, puff(3, 5.6, "stone", 2, 4)) for a, s in ((0, 17), (180, 17), (45, 11), (135, 11), (90, 5))]
    bits = [(a, s, chip("stone", t, z)) for a, s, t, z in ((20, 21, 2, 4), (50, 20, 1, 3), (80, 22, 2, 4), (110, 18, 3, 3), (140, 21, 2, 4), (165, 19, 1, 3))]
    return burst(bits, dust), 14


def dig():
    bits = [(a, s, chip("brown", t, z)) for a, s, t, z in ((35, 14, 1, 3), (65, 16, 2, 3), (90, 14, 1, 2), (115, 16, 2, 3), (145, 14, 1, 3))]
    dust = [(a, s, puff(2, 3.6, "sand", 0, 2)) for a, s in ((0, 9), (180, 9))]
    return [x.blit(y) for x, y in zip(fly(6, 40, 34, dust, oy=22), fly(6, 40, 34, bits, 18, oy=20))], 14


def till():
    fr = []
    bits = fly(6, 32, 26, [(a, s, chip("brown", t, 2)) for a, s, t in ((30, 12, 1), (60, 12, 2), (120, 12, 2), (150, 12, 1))], 12, oy=16)
    for f, b in enumerate(bits):
        p = Px(32, 26)
        n = (4, 8, 12, 12, 8, 0)[f]
        for j, y in enumerate((13, 16, 19)):
            for i in range(n):
                p.dot(10 + i + (12 - n) // 2 * (f > 3), y, "brown", 2 if i % 4 else 3)
        fr.append(p.blit(b))
    return fr, 14


def water():
    def drop(p, x, y, k):
        if k > .9:
            p.dots([(x - 1, y), (x + 1, y)], "water", 3)
        else:
            p.dot(x, y - 1, "water", 4).dot(x, y, "water", 3).dot(x, y + 1, "water", 2)
    fr = fly(7, 32, 32, [(a, s, drop) for a, s in ((40, 11), (65, 13), (90, 11), (115, 13), (140, 11), (75, 7), (105, 7))], 19, oy=14)
    for f, p in enumerate(fr):
        if f > 2:
            q = Px(32, 32)
            ring(q, 16, 25, f * 1.5, f * .6, "water", 4 if f < 5 else 3, gap=0 if f < 6 else 30)
            p.blit(q)
    return fr, 14


def plant():
    fr = []
    for f in range(7):
        p = Px(24, 28)
        h = (0, 1, 2, 3, 4, 4, 4)[f]
        ring(p, 12, 21, 4 + f, 1.5 + f * .4, "brown", 2, 180, 360, 25) if f < 5 else None
        s = [None, ".2", "3.2\n.1", "33.22\n.212\n..1", "33...22\n332.222\n.22122\n...1\n...1", "33...22\n332.222\n.22122\n...1\n...1", "33...22\n332.222\n.22122\n...1\n...1"][f]
        if s:
            rows = s.split("\n")
            w = max(map(len, rows))
            p.blit(Px(24, 28).s(s, "grass", 12 - w // 2, 21 - len(rows)).outline())
        p.rect(9, 21, 7, 2, "brown", 1).rect(10, 20, 5, 1, "brown", 2)
        if f >= 4:
            for x, y in ((4, 12), (20, 9), (13, 5)):
                star(p, x, y - (f - 4), (2, 1, 0)[f - 4] if x != 13 else (1, 2, 1)[f - 4], "yellow", 2)
        fr.append(p)
    return fr, 12


def harvest():
    def leaf(p, x, y, k):
        if k < .95:
            p.blit(Px(p.w, p.h).s("33.\n322\n.21" if k < .5 else ".33\n221", "grass", x - 1, y - 1).outline())
    def tw(p, x, y, k):
        star(p, x, y, (1, 2, 3, 2, 1, 0, 0)[min(6, int(k * 7))])
    a = fly(7, 44, 44, [(20, 16, leaf), (160, 16, leaf), (55, 14, leaf), (125, 14, leaf)], 10)
    b = fly(7, 44, 44, [(90, 15, tw), (35, 13, tw), (145, 13, tw), (0, 10, tw), (180, 10, tw)])
    return [x.blit(y) for x, y in zip(a, b)], 14


def splash():
    fr = []
    for f in range(8):
        p = Px(40, 34)
        r = 4 + f * 1.8
        ring(p, 20, 25, r, r * .4, "water", 4 if f < 5 else 3, gap=0 if f < 5 else 24)
        if f > 2:
            ring(p, 20, 25, r - 5, (r - 5) * .4, "water", 3, gap=0 if f < 6 else 30)
        h = (4, 9, 12, 11, 7, 2, 0, 0)[f]  # the crown
        q = Px(40, 34)
        for a, s in ((-7, .7), (-4, 1), (0, 1.2), (4, 1), (7, .7)):
            top = round(h * s)
            x = 20 + a * (1 + f * .1)
            for i in range(top):
                if f < 4 or i > top - 4:
                    q.dot(round(x + a * i * .03), 24 - i, "water", 4 if i > top - 3 else 3)
                    if f < 3:
                        q.dot(round(x + a * i * .03) + 1, 24 - i, "water", 2 if i < top - 2 else 3)
            if 1 < f < 6:
                q.dot(round(x + a * .5), 24 - top - 2, "white", 3)
        fr.append(p.blit(q))
    return fr, 14


def shake():
    def leaf(p, x, y, k):
        p.blit(Px(p.w, p.h).s(["33\n.22", ".33\n22", "322"][int(k * 5 + x) % 3], "grass", x, y).outline())
    fr = fly(7, 44, 40, [(150, 14, leaf), (30, 14, leaf), (90, 8, leaf), (180, 10, leaf), (0, 9, leaf)], 16, oy=16)
    for f, p in enumerate(fr[:5]):
        for s in (-1, 1):  # wobble marks
            r = 13 + (f % 2) * 2
            for a in range(-30, 31, 6):
                p.dot(round(22 + s * r * math.cos(math.radians(a))), round(18 + r * math.sin(math.radians(a))), "white", 3)
    return fr, 12


def swing():
    """The whoosh of a net or a rod."""
    fr = []
    for f in range(5):
        p = Px(40, 40)
        a0, a1 = ((200, 240), (200, 300), (230, 350), (290, 370), (340, 375))[f]
        for d in range(a0, a1, 2):
            k = (d - a0) / (a1 - a0)
            for i in range(round(1 + 5 * k * (1 - .5 * (f > 3)))):
                r = 15 - i
                p.dot(round(20 + r * math.cos(math.radians(d))), round(22 + r * math.sin(math.radians(d))), "white" if i < 3 else "ice", 3)
        fr.append(p)
    return fr, 18


def pickup():
    fr = []
    for f in range(6):
        p = Px(28, 28)
        for i in range(8):
            a, r = i * TAU / 8, 3 + f * 1.8
            x, y = 14 + r * math.cos(a), 14 + r * math.sin(a)
            for j in range((3, 3, 2, 2, 1, 1)[f] if i % 2 == 0 else (2, 2, 2, 1, 1, 0)[f]):
                p.dot(round(x + j * math.cos(a)), round(y + j * math.sin(a)), "yellow" if i % 2 else "white", 3)
        if f < 3:
            star(p, 14, 14, 3 - f)
        fr.append(p)
    return fr, 16


def place():
    dust = [(a, s, puff(1.6, 3.2, "white", 1, 3)) for a, s in ((0, 15), (180, 15), (-25, 12), (205, 12), (25, 11), (155, 11))]
    return fly(6, 44, 28, dust), 14


def eat():
    fr = fly(7, 32, 28, [(a, s, chip(r, 2, 2)) for a, s, r in ((20, 9, "sand"), (65, 9, "orange"), (115, 9, "sand"), (160, 9, "orange"))], 9, oy=12)
    for f, p in enumerate(fr):
        for i, x in enumerate((10, 16, 22)):
            y = 16 - f * 1.5 - (i == 1) * 3
            if 1 <= f < 6:
                p.blit(Px(32, 28).s("3.3\n333\n.2" if f > 2 else "3\n2", "pink", round(x) - 1, round(y)))
    return fr, 12


def hearts():
    fr = []
    for f in range(10):
        p = Px(40, 40)
        for i, (x, d, big) in enumerate(((19, 0, 1), (9, 2, 0), (30, 3, 0))):
            k = f - d
            if not 0 <= k < 7:
                continue
            y = 27 - k * 2.6 + (i == 0) * 1
            x += round(math.sin(k * .9 + i) * 1.3)
            if k == 0:
                s, w = "3.3\n222\n.1", 3
            elif k == 6:
                s, w = "3.3\n333", 3
            else:
                s, w = (HEART, 7) if big else ("33.22\n32222\n.221\n..1", 5)
            p.blit(Px(40, 40).s(s, "red", x - w // 2, round(y)).outline())
        fr.append(p)
    return fr, 11


def sparkle():
    fr = []
    seq = (0, 1, 2, 3, 2, 1, 0)
    pts = ((16, 16, 0), (8, 9, 1), (24, 8, 2), (25, 22, 3), (9, 24, 2))
    for f in range(10):
        p = Px(32, 32)
        for x, y, d in pts:
            if 0 <= f - d < 7:
                star(p, x, y, seq[f - d] + (d == 0 and f == 3))
        fr.append(p)
    return fr, 14


def level_up():
    fr = []
    for f in range(10):
        p = Px(48, 56)
        if f < 9:  # a ring of light at the feet that opens out
            r = 6 + f * 1.7
            ring(p, 24, 46, r, r * .36, "yellow", 3 if f < 5 else 2, gap=0 if f < 5 else 20)
        for i in range(7):  # rising streaks
            y = 46 - ((f * 4 + i * 11) % 38)
            if f < 10:
                for j in range(4):
                    p.dot(8 + i * 5 + (i % 2), y + j, "yellow", 3 if j < 2 else 2)
        k = min(1, f / 5)
        y = round(30 - 14 * (1 - (1 - k) ** 2))
        if f > 0:
            s = "......2\n......2\n.....232\n.....232\n2222233322222\n.22333333322\n..223333322\n...2333332\n...2332332\n..2322.2232\n..22.....22" if f > 1 else "..2\n22322\n.232\n.2.2"
            rows = s.split("\n")
            w = max(map(len, rows))
            p.blit(Px(48, 56).s(s, "yellow", 24 - w // 2, y - len(rows) // 2).outline())
        if f > 5:
            for x, yy, d in ((10, 10, 0), (38, 8, 1), (40, 24, 2), (8, 26, 2)):
                star(p, x, yy, (0, 1, 2, 3, 2, 1, 0)[max(0, min(6, f - 6 + 1 - d + 1))])
        fr.append(p)
    return fr, 12


def firework():
    fr = []
    for f in range(8):
        p = Px(64, 64)
        k = f / 7
        r = 28 * (1 - (1 - k) ** 2.4)
        for i in range(16):
            a = i * TAU / 16
            q = 1 if i % 2 else .62
            c = ("red", "yellow", "teal", "pink")[i % 4]
            for j in range(0, 7 if f < 5 else 3):
                d = r * q - j
                if d > 2 and not (f > 5 and (i + j + f) % 2):
                    p.dot(round(32 + d * math.cos(a)), round(32 + d * math.sin(a) + 5 * k * k), "white" if j == 0 and f < 6 else c, 3 if j < 3 else 2)
        if f < 3:
            star(p, 32, 32, (3, 6, 3)[f])
        fr.append(p)
    return fr, 10


def firework_big():
    """The one at the end of the year: a ring, a heart of gold, and a willow that hangs for a while."""
    fr = []
    for f in range(10):
        p = Px(100, 100)
        k = f / 9
        r = 44 * (1 - (1 - min(1, k * 1.5)) ** 2.6)
        for i in range(30):                                       # the willow
            a, q = i * TAU / 30, .74 + .26 * ((i * 7) % 5) / 4
            for j in range(0, 26, 2 if f > 6 else 1):
                e = max(0, r * q - j)
                if e < 4 or f > 6 and (i + j + f) % 3 == 0 or f > 8 and (i + j) % 2:
                    continue
                y = 46 + e * math.sin(a) + 17 * (e / 44) ** 2 * k ** 1.5
                p.dot(round(50 + e * math.cos(a)), round(y), "white" if j < 2 and f < 8 else "yellow", 3 if j < 7 else 2 if j < 16 else 1)
        for i in range(18):                                       # and the ring round its middle
            a = (i + .5) * TAU / 18
            e = r * .50
            if 1 < f < 8 and not (f > 5 and (i + f) % 2):
                q = Px(100, 100)
                q.rect(round(50 + e * math.cos(a)) - 1, round(46 + e * math.sin(a) * .96 + 6 * k * k) - 1, 2, 2, ("pink", "teal", "purple")[i % 3], 3 if f < 8 else 2)
                p.blit(q)
        if f < 4:
            star(p, 50, 46, (4, 11, 8, 4)[f])
        fr.append(p)
    return fr, 10


def fish_leap():
    """One of everybody's fish going home, by the high road: out, over and in again. The spray is where it lands."""
    body = Px(17, 11).s("""
        ......3333
        ....33333333
        3..3333333333
        33.33333333x32
        .3332222222222
        33.w222222222
        3...wwwwwww
        ......22
        """, "water", 1, 1).outline()
    fr = []
    for f in range(9):
        p = Px(56, 48)
        k = f / 8
        x, y = 8 + 40 * k, 42 - 34 * 4 * k * (1 - k)
        ang = math.atan2(-(1 - 2 * k) * 34 * 4, 40)
        q = Px(56, 48)
        ca, sa = math.cos(ang), math.sin(ang)
        for v in range(-11, 12):
            for u in range(-11, 12):
                s = body.p.get((round(8 + u * ca + v * sa), round(5 - u * sa + v * ca)))
                if s and y + v < 42:
                    q.dot(round(x) + u, round(y) + v, *s[:2])
        p.blit(q)
        for g, x0 in ((f, 8), (f - 6, 48)):                       # drops where it went through the surface
            if 0 <= g < 4:
                ring(p, x0, 43, 3 + g * 2, 1.4 + g * .5, "ice", 3)
                for i, a in enumerate((60, 90, 120)):
                    p.dot(round(x0 + math.cos(math.radians(a)) * (3 + g * 2.5)), round(41 - math.sin(math.radians(a)) * (4 + g * 4 - g * g * .8)), "ice" if i % 2 else "white", 3)
        fr.append(p)
    return fr, 12


def lantern():
    fr = []
    for f in range(4):
        p = Px(9, 12).s([
            ".22222\n2333332\n2333332\n2344432\n.24442\n.22222"][0].replace("4", "d"), "orange yellow", 1, 1)
        p.dot(4, 7, "white", 3).dot(3 + f % 2, 6, "yellow", 3)
        p.outline(("red", 0)).dot(4, 9, "yellow", 2 + f % 2).dot(4, 10, "red", 2)
        fr.append(p)
    return fr, 4


def poof():
    dust = [(a, 12, puff(3.4, 4.2 if i % 2 else 5.4, "white", 1, 3)) for i, a in enumerate(range(0, 360, 45))]
    fr = fly(8, 48, 48, dust)
    fr[0] = Px(48, 48).ell(24, 24, 7, 6.4, "white", 1, 3)
    fr[1].blit(Px(48, 48).ell(24, 24, 7, 6.4, "white", 1, 3))
    return fr, 14


NOTES = ("...33\n...3.3\n...3\n...3\n.333\n3332\n.32", "..33333\n..3...3\n..3...3\n..3...3\n333.333\n332.332")


def note():
    fr = []
    for f in range(10):
        p = Px(40, 40)
        for i, (x, d, r) in enumerate(((18, 0, "teal"), (8, 3, "purple"), (28, 2, "orange"))):
            k = f - d
            if 0 <= k < 7:
                p.blit(Px(40, 40).s(NOTES[i % 2], r + " " + r, round(x + 2 * math.sin(k * 1.1 + i)) - 2, round(27 - k * 2.8)).outline())
        fr.append(p)
    return fr, 11


def teleport():
    """A swirl of light that lifts whoever stands in it."""
    fr = []
    for f in range(11):
        p = Px(40, 56)
        h = 44 * math.sin(math.pi * min(1, (f + 1) / 11))
        for j in range(3):
            for s in range(46):
                k = s / 46
                if k * 44 > h:
                    break
                a = k * 7 + f * .85 + j * TAU / 3
                x, y = 20 + 12 * (1 - k * .55) * math.cos(a), 50 - k * 44 + 3 * math.sin(a)
                front = math.sin(a) > -.2
                p.dot(round(x), round(y), ("teal", "ice", "purple")[j], 3 if front else 1)
                if front:
                    p.dot(round(x) + 1, round(y), "white" if s % 5 == 0 else ("teal", "ice", "purple")[j], 3 if s % 5 == 0 else 2)
        if f < 9:
            ring(p, 20, 50, 13 - abs(f - 5) * .8, 4 - abs(f - 5) * .3, "teal", 3)
        fr.append(p)
    return fr, 14


FX = (chop, tree_fall, mine, rock_break, dig, till, water, plant, harvest, splash, shake, swing, pickup, place, eat,
      hearts, sparkle, level_up, firework, firework_big, fish_leap, lantern, poof, note, teleport)


# -- weather and light -----------------------------------------------------------------------------
def flat(rows, ramps, line=False):
    rows = [r for r in rows.split("\n")]
    p = Px(max(map(len, rows)) + 2 * line, len(rows) + 2 * line).s("\n".join(rows), ramps, int(line), int(line))
    return p.outline() if line else p


def frames(*rows, ramps):
    q = [flat(r, ramps) for r in rows]
    w, h = max(p.w for p in q), max(p.h for p in q)
    return [Px(w, h).blit(p, (w - p.w) // 2, (h - p.h) // 2) for p in q]


def radial(size, colour, stops):
    """Soft light in clean steps, white-hot in the middle."""
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    c = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            d = math.hypot(x - c, y - c) / (size / 2)
            if d < 1:
                im.putpixel((x, y), (*colour, round(255 * (1 - d) ** stops)))
    return im


def build(add):
    for f in FX:
        fr, fps = f()
        add(f.__name__, [p.img() for p in fr], fr[0].w // 2, fr[0].h // 2, fps)

    def small(name, fr, fps=0):
        add(name, [p.img() for p in fr], fr[0].w // 2, fr[0].h // 2, fps)

    small("rain", [flat("..4\n..4\n.3\n.3\n3\n2", "water")])
    small("snow", frames("3", "33\n33", ".3.\n333\n.3.", "3.3\n.3.\n3.3", "..3..\n3.3.3\n.333.\n3.3.3\n..3..", ramps="white"))
    small("petal", frames(".33\n332\n22", "333\n.22", "33\n.32\n..2", ".2\n33\n3.", "3332", ".33\n22", ramps="pink"), 7)
    small("leaf", frames("..33\n.332\n221", ".333\n2221", "33\n.332\n..12", "3\n32\n.2\n.1", "33222", "..3\n.32\n22\n1", ramps="orange"), 7)
    small("ember", frames(".3.\n3c3\n.3.", "33\n33", "2", "1", ramps="orange yellow"), 6)
    g = []
    for k in (1, .8, .45, .15, .45, .8):
        im = radial(15, (222, 240, 120), 1.6)
        im.putalpha(im.getchannel("A").point(lambda a, k=k: round(a * k * .8)))
        core = Px(15, 15).dot(7, 7, "white" if k > .4 else "yellow", 3 if k > .4 else 1)
        if k > .7:
            core.dots([(6, 7), (8, 7), (7, 6), (7, 8)], "yellow", 3)
        g.append(Image.alpha_composite(im, core.img()))
    add("firefly_glow", g, 7, 7, 6)
    sh = Image.new("RGBA", (16, 6), (0, 0, 0, 0))
    for y in range(6):
        for x in range(16):
            d = ((x - 7.5) / 8) ** 2 + ((y - 2.5) / 3) ** 2
            if d <= 1:
                sh.putpixel((x, y), (30, 24, 52, 92 if d < .6 else 60))
    add("shadow", [sh], 8, 3)
    add("light", [radial(64, (255, 255, 255), 1.5)], 32, 32)
    deep(add)
    import bout
    import bout_green
    import weapons
    bout.build(add)
    bout_green.build(add)
    weapons.held(add)


# -- under the bay -----------------------------------------------------------------------------------
def deep(add):
    fr = []
    for k, r in enumerate((1.2, 1.7, 2.3, 2.8, 3.2)):     # a bubble swelling as it climbs, then bursting
        p, d = Px(9, 9), k % 2
        ring(p, 4 + d * .4, 4, r, r, "ice", 3).dot(4 - r * .5, 4 - r * .5, "white", 3)
        for a in (40, 60, 20):
            p.dot(round(4 + d * .4 + r * math.cos(math.radians(a))), round(4 + r * math.sin(math.radians(a))), "ice", 1)
        fr.append(p)
    pop = Px(9, 9)
    for a in range(0, 360, 60):
        pop.dot(4 + 3.6 * math.cos(math.radians(a)), 4 + 3.6 * math.sin(math.radians(a)), "white", 3)
    add("bubble", [p.img() for p in fr + [pop]], 4, 4, 6)

    # A bowl of air for those who are not seals: 24x22, mostly see-through; the anchor is the top row of the skull.
    fr = []
    for k in range(4):
        im = Image.new("RGBA", (24, 22), (0, 0, 0, 0))
        for y in range(22):
            for x in range(24):
                e = math.hypot((x - 11.5) / 11.9, (y - 10.5) / 10.9)
                if e > 1:
                    continue
                if e > .9:
                    lit = (x - 11.5) + (y - 10.5) < 0
                    im.putpixel((x, y), (*c("ice", 3 if lit else 1)[:3], 235))
                elif e > .8:
                    im.putpixel((x, y), (*c("ice", 3)[:3], 110))
                else:
                    im.putpixel((x, y), (*c("ice", 3)[:3], 34))
        g = Px(24, 22).dots([(5, 5), (4, 6), (4, 7), (6, 4), (7, 3), (3, 8), (5, 6)], "white", 3).dots([(19, 15), (18, 16)], "ice", 3)
        g.dot(18 - (k == 1), 8 - k, "white", 3, 200).dot(16, 5 + (k + 2) % 4, "white", 3, 120)
        fr.append(Image.alpha_composite(im, g.img()))
    add("bubble_helmet", fr, 12, 6, 4)

    # Light through the surface: a net of bright threads that tiles in space (64x64) and time (eight frames).
    n, fr = 64, []
    seeds = [((i * 37 + 11) % n, (i * 53 + i * i * 7 + 5) % n, i * 2.399, 3.4 + i % 3) for i in range(17)]
    for k in range(8):
        t = 2 * math.pi * k / 8
        pts = [(x + a * math.cos(t + ph), y + a * math.sin(t + ph * 1.7)) for x, y, ph, a in seeds]
        im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
        for y in range(n):
            for x in range(n):
                u = x + 3.2 * math.sin(2 * math.pi * y * 2 / n + t) + 1.6 * math.sin(2 * math.pi * (y * 3 + x) / n)      # bend the threads
                v = y + 2.6 * math.sin(2 * math.pi * x * 2 / n - t) + 1.4 * math.sin(2 * math.pi * (x * 3 - y) / n)
                ds = sorted(math.hypot((u - px + n / 2) % n - n / 2, ((v - py + n / 2) % n - n / 2) * 1.35) for px, py in pts)
                e = ds[1] - ds[0]
                knot = ds[2] - ds[0]
                w = 2.4 if knot < 4 else 1.5 if knot < 9 else .8                  # thick where threads meet, thin between
                if e < w:
                    im.putpixel((x, y), (236, 255, 250, 120 if knot < 4 else 84 if knot < 9 else 56))
                elif e < w + 1.2:
                    im.putpixel((x, y), (200, 244, 246, 36))
        fr.append(im)
    add("caustics", fr, 0, 0, 6)
