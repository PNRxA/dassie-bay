"""Weapons, drawn once as lines from the grip (bottom left) to the head (top right): as an icon of 16 x 16 and, larger, for the hand.

`held_<id>` in the `fx` atlas is what swings. Its anchor is the grip, and it points up and to the right at 45 degrees, as icons do.
"""
import math

from px import Px
from reg import put
from swords import sword


class Stick:
    """A canvas with two axes of its own: u along the weapon, v across it (to the right of it)."""

    def __init__(self, size, grip, scale):
        self.p, self.g, self.k = Px(size, size), grip, scale

    def at(self, u, v):
        r = math.sqrt(.5) * self.k
        return self.g[0] + (u + v) * r, self.g[1] + (-u + v) * r

    def fill(self, u0, u1, half0, half1, paint):
        """Everything between u0 and u1, half as wide as half0 to half1. paint(u, v) -> (ramp, tone); v runs from -1 to 1."""
        for y in range(self.p.h):
            for x in range(self.p.w):
                a, b = (x + .5 - self.g[0]) / self.k, (y + .5 - self.g[1]) / self.k
                u, v = (a - b) * math.sqrt(.5), (a + b) * math.sqrt(.5)
                if u0 <= u <= u1:
                    h = half0 + (half1 - half0) * (u - u0) / (u1 - u0)
                    if abs(v) <= h:
                        self.p.dot(x, y, *paint((u - u0) / (u1 - u0), v / h))
        return self

    def rod(self, u0, u1, half, ramp, tone=2):
        return self.fill(u0, u1, half, half, lambda u, v: (ramp, tone + (1 if v < -.1 else -1 if v > .6 else 0)))


def broom(s, tier):
    wood, straw, band = (("wood", "sand", "red"), ("brown", "orange", "orange"))[tier - 1]
    s.rod(-4, 15.5, .95, wood, 3 if wood == "wood" else 2)

    def bristle(u, v):
        t = 2 if v < .15 else 1
        if abs(v) in (0,) or int((v + 1) * 3.2 + .5) % 2 == 0 and u > .18:
            t -= 1
        return straw, max(0, t + (1 if u < .45 and v < 0 else 0))
    s.fill(15.5, 25.5, 2.6, 5.8, bristle)
    s.fill(14.5, 16.5, 2.3, 2.9, lambda u, v: (band, 2 if v < 0 else 1))
    if tier > 1:            # Stig put some weight in the head
        s.fill(17.6, 19.2, 3.6, 4, lambda u, v: ("yellow", 2 if v < -.2 else 1))


def umbrella(s, tier):
    cloth, band = (("teal", "yellow"), ("red", "yellow"))[tier - 1]
    s.rod(-1, 24, .8, "stone", 2)
    for a in range(0, 190, 12):         # the crook
        b = math.radians(a)
        x, y = s.at(-1.5 - 2.4 * math.sin(b), 2.4 - 2.4 * math.cos(b))
        for dx in (0, 1):
            s.p.dot(x - dx * .6, y, "wood", 3 if a < 100 else 2)
    s.rod(-1.5, 3, 1, "wood", 3)
    fold = lambda u, v: (cloth, (3 if v < -.35 else 2 if v < .1 else 1 if v < .55 else 2 if u < .6 else 1))  # noqa: E731
    s.fill(4.5, 9, 1.6, 3.1, fold)
    s.fill(9, 22, 3.1, 1, fold)
    s.fill(11, 12.6, 3, 2.8, lambda u, v: (band, 2 if v < .2 else 1))
    if tier > 1:            # a tip that means it
        s.fill(21.5, 27, 1.7, .5, lambda u, v: ("orange", 3 if v < 0 else 1))
        s.fill(4, 5.4, 2.1, 2.3, lambda u, v: ("orange", 2 if v < 0 else 1))


DRAW = {"broom_1": (broom, 1), "broom_2": (broom, 2), "umbrella_1": (umbrella, 1), "umbrella_2": (umbrella, 2),
        "sword_1": (sword, 1), "sword_2": (sword, 2)}


def icon(kind, tier):
    s = Stick(16, (3, 13), .64)
    kind(s, tier)
    return s.p.centre().outline()


def hand(kind, tier):
    s = Stick(32, (8, 24), .92)
    kind(s, tier)
    return s.p.outline()


def icons():
    for k, (kind, tier) in DRAW.items():
        put(k, icon(kind, tier))


def held(add):
    for k, (kind, tier) in DRAW.items():
        im = hand(kind, tier).img()
        x0, y0, x1, y1 = im.getbbox()
        add(f"held_{k}", im.crop((x0, y0, x1, y1)), 8 - x0, 24 - y0)
