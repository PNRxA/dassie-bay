"""What the Cloister throws, spills and breathes, for the `fx` atlas. All centred."""
import math

from bout import trim
from px import Px


def seed(size, body, ramp, hook=None):
    """Something small that spins, a quarter turn a frame."""
    fr = []
    for f in range(4):
        a = f * math.pi / 2 + .5
        p = Px(size, size)
        m = size / 2 - .5
        for y in range(size):
            for x in range(size):
                dx, dy = x - m, y - m
                u, v = dx * math.cos(a) + dy * math.sin(a), -dx * math.sin(a) + dy * math.cos(a)
                if (u / body[0]) ** 2 + (v / (body[1] * (1 - u / body[0] * .35))) ** 2 <= 1:
                    k = dx * .6 + dy * .8
                    p.dot(x, y, ramp, 3 if k < -1 else 1 if k > 1.4 else 2)
        p.outline()
        if hook:
            for i in range(8):
                b = a + i * math.pi / 4
                for r in (body[0] + .6, body[0] + 1.8):
                    p.dot(round(m + math.cos(b) * r), round(m + math.sin(b) * r), *hook)
        fr.append(p)
    return fr


def cloud():
    """What a Puffcap was holding in. 1.4 tiles to each side, and it hangs there."""
    fr = []
    spots = [(0, 0, 13), (-13, -3, 9), (13, -2, 9.5), (-8, 7, 9), (9, 7, 8.5), (-5, -9, 8.5), (7, -9, 8), (-19, 3, 5), (19, 4, 4.6)]
    for f in range(4):
        p = Px(52, 40)
        for i, (x, y, r) in enumerate(spots):
            b = .8 * math.sin(f * math.pi / 2 + i * 1.9)
            p.ell(25.5 + x + b, 19.5 + y * .9 - b * .6, r + b * .5, (r + b * .5) * .82, "yellow", 1, 3)
        p.p = {k: ("yellow", v[1], 190) for k, v in p.p.items()}
        rim = [k for k in p.p if any((k[0] + a, k[1] + b) not in p.p for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)))]
        for k in rim:
            p.p[k] = ("orange", 1, 215)
        for i in range(12):
            a, r = i * 2.4 + f * .22, 4 + i * 1.5
            x, y = round(25.5 + math.cos(a) * r), round(19.5 + math.sin(a) * r * .75)
            if (x, y) in p.p:
                p.dot(x, y, "orange", 2).dot(x, y - 1, "yellow", 3)
        fr.append(p)
    return fr


def splash(reach):
    """A ring of water that runs out to `reach` pixels."""
    s = reach * 2 + 12
    m, fr = s / 2 - .5, []
    for f in range(5):
        p = Px(s, s)
        k = (f + 1) / 4 if f < 4 else 1
        r = reach * min(1, k ** .7)
        w = (5, 4, 3, 2, 1)[f]
        for y in range(s):
            for x in range(s):
                d = math.hypot(x - m, (y - m) / .8)
                if r - w < d <= r:
                    p.dot(x, y, "water", 4 if d > r - 1.2 else 3 if d > r - w * .6 else 2, 255 if f < 3 else 190)
        for i in range(10):
            a = i * math.tau / 10 + .2
            h = math.sin(min(1, (f + .6) / 4.6) * math.pi) * 7
            x, y = round(m + math.cos(a) * r * 1.02), round(m + math.sin(a) * r * .8 - h)
            if f < 4:
                p.dot(x, y, "water", 4).dot(x, y + 1, "water", 2)
                if i % 2:
                    p.dot(x + 1, y, "white", 3)
        fr.append(p)
    return fr


def build(add):
    for key, fr, fps in (("fig_seed", seed(12, (3.6, 2.3), "pink"), 12), ("burr", seed(16, (4.2, 4.2), "wood", ("grass", 3)), 12), ("spore_cloud", cloud(), 5),
                         ("splash_ring", splash(16), 16), ("splash_small", splash(11), 16)):
        trim(add, key, fr, fr[0].w // 2, fr[0].h // 2, fps)
