"""The neighbours. The two who live under the bay are in deep.py."""
import deep
import wear
from folk import ARM_FRONT, Dino, Hyrax, Quad, Seal
from kit import INK, WHITE, ell, flipx, limb, mix, poly, ramp, rows, spans

BONE = "wood:1 sand:2 sand:3 white:2 white:3"
WHT = wear.WHT
GOLD = "yellow"


def leaf(x, y, w, h, tilt=0):
    """Upright plate with its base centred at (x, y)."""
    m = set()
    for j in range(h):
        t = j / (h - 1)
        r = w / 2 * (1 - abs(2 * t - .7) ** 2 * .75) if t < .75 else w / 2 * (1 - t) * 2.4
        cx = x + tilt * t
        m |= {(i, y - j) for i in range(int(cx - r), int(cx + r + 1))}
    return m


def horn(cv, a, b, r=1.6):
    cv.part(limb([a, b], r, .5), BONE)


def glasses(cv, d, x, y, frame="ink:1", w=5, lens=None):
    """Round spectacles around 3x4 eyes whose top row is y; x: head centre (front) or left edge of the eye (side)."""
    boxes = [(x - 8, y - 1), (x + 3, y - 1)] if d == "down" else [(x - 1, y - 1)] if d == "side" else []
    for a, b in boxes:
        ring = {(a + i, b + j) for i in range(5) for j in range(6)} - {(a, b), (a + 4, b), (a, b + 5), (a + 4, b + 5)}
        inner = {(a + i, b + j) for i in range(1, 4) for j in range(1, 5)}
        if lens:
            cv.flat(inner, lens)
            cv.flat({(a + 1, b + 1), (a + 2, b + 1), (a + 1, b + 2)}, "ink:3")
        cv.flat(ring - inner, frame)
    if d == "down":
        cv.flat({(x - 3 + i, y + 1) for i in range(6)}, frame)
    if d == "side":
        cv.flat({(x - 2 - i, y + 1) for i in range(5)}, frame)


def lashes(cv, d, x, y, w=3):
    """Little flicks on the outer corners of 3-wide eyes."""
    pts = {"down": [(x - 8, y), (x + 7, y)], "side": [(x - 1, y)]}.get(d, [])
    cv.flat(set(pts), INK)


def brows(cv, d, x, y, colour, angry=0):
    if d == "down":
        for s in (-1, 1):
            cv.flat({((x + 3 + i) if s > 0 else (x - 4 - i), y - (angry * (i > 1)) - (0)) for i in range(5)} , colour)
            cv.flat({((x + 4 + i) if s > 0 else (x - 5 - i), y - 1 - (angry * (i > 0))) for i in range(3)}, colour)
    elif d == "side":
        cv.flat({(x + i, y) for i in range(5)} | {(x + 1 + i, y - 1) for i in range(3)}, colour)


# ------------------------------------------------------------------------------------ dinosaurs
class Bronwyn(Quad):
    """Brontosaurus: a neck like a crane, a mayoral chain and a very small hat."""
    top, HX, HY, bt = -8, 9, -7, 11
    HEAD = [8, 12, 14, 16, 16, 16, 16, 18, 18, 18, 16, 12]
    BODY = [12, 18, 22, 24, 26, 26, 26, 26, 26, 26, 24, 22]
    BSIDE = [(6, 15), (1, 19), (-1, 21), (-3, 22), (-4, 23), (-4, 23), (-4, 23), (-4, 23), (-4, 23), (-3, 22), (-2, 21), (0, 20)]
    LEGW, legx = 7, 7
    TAIL_F = [(20, -8), (28, -3), (33, -3), (37, -8)], 4, 1
    TAIL_S = [(2, -10), (-3, -5), (-7, -10)], 4.5, 1

    def neck(self, cv, d, x, y, by):
        if d == "side":
            m = limb([(17, self.bt + 6 + by), (x + 14, y + 16), (x + 15, y + 8)], 6, 3.6)
            cv.part(m, self.fur)
            cv.part({q for q in m if (q[0] + 2, q[1]) not in m and q[1] > y + 11}, self.belly, sep=False, light=-9, dark=9)
            self.chain(cv, d, x, y, by)
        else:
            top = y + (9 if d == "down" else 11)
            h = self.bt + by + 4 - top
            m = cv.part(spans(x, top, [10] * (h - 3) + [12, 14, 16]), self.fur)
            if d == "down":
                cv.part(spans(x, top + 2, [4] * (h - 4) + [6, 8]), self.belly, clip=m, sep=False, light=-9, dark=9)
                self.chain(cv, d, x, y, by)

    def chain(self, cv, d, x, y, by):
        b = self.bt + by
        if d == "down":
            pts = [(-8, 1), (-7, 3), (-5, 5), (-3, 6), (2, 6), (4, 5), (6, 3), (7, 1)]
            cv.flat({(x + a + i, b + c) for a, c in pts for i in (0, 1) if a + i < 9}, "yellow:1", own=GOLD)
            cv.flat({(x + a, b + c) for a, c in pts}, "yellow:2", own=GOLD)
            cv.part(spans(x, b + 6, [4, 6, 6, 4]), GOLD)
            cv.flat(spans(x, b + 7, [2, 2]), "red:2")
        else:
            cv.flat(limb([(12, b + 1), (16, b + 6), (22, b + 7)], .8), "yellow:2")
            cv.part(ell(22, b + 9, 2.2, 2.2), GOLD)
            cv.dot(22, b + 9, "red:2")

    def spikes_side(self, cv, x, y): pass

    def trim(self, cv, d, x, y, p):
        cv.part(spans(x, y - 1, [12, 14]), "ink")
        m = cv.part(spans(x, y - 6, [8] * 6), "ink")
        cv.flat(spans(x, y - 3, [8, 8]), "red:2", clip=m)
        if p.kind not in ("sing",) and p.eye == "open":
            lashes(cv, d, x if d == "down" else x + 3, y + 3)


class Tilly(Quad):
    """Triceratops farmer: scalloped frill, straw hat, a daisy on the horn side."""
    top, HX, HY, swim_head = 10, 8, 9, 4
    HEAD = [8, 12, 16, 16, 16, 18, 18, 18, 18, 16, 14, 10]
    SIDE = [(12, 18), (10, 20), (9, 21), (8, 22), (8, 23), (8, 24), (8, 25), (8, 26), (8, 27), (9, 28), (10, 28), (12, 27)]

    def around(self, cv, d, x, y, p):
        frill, rim = self.accent, self.belly
        if d == "side":
            for a, b in ((-3, -11), (-9, -10), (-13, -5), (-14, 1), (-12, 7), (-7, 11)):
                cv.part(ell(x + a, y + b, 2.3, 2.3), rim)
            cv.part(poly([(x + 1, y + 1), (x - 1, y - 11), (x - 8, y - 11), (x - 13, y - 5), (x - 14, y + 1), (x - 12, y + 7),
                          (x - 6, y + 11), (x + 1, y + 9)]), self.fur)
            cv.part(poly([(x - 3, y), (x - 4, y - 8), (x - 8, y - 8), (x - 11, y - 3), (x - 11, y + 2), (x - 8, y + 6), (x - 3, y + 7)]),
                    frill, sep=False)
            return
        y -= 4
        for a, b in ((-13, 2), (-11, -5), (-4, -9), (4, -9), (11, -5), (13, 2), (-13, 9), (13, 9)):
            cv.part(ell(x + a - .5, y + b, 2.5, 2.5), rim)
        cv.part(spans(x, y - 9, [12, 18, 22, 24, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 26, 24, 20]), self.fur)
        if d == "down":
            cv.part(spans(x, y - 6, [14, 18, 20, 22, 22, 24, 24, 24, 24, 24, 24, 24, 22, 20]), frill, sep=False)
        else:
            for a, b in ((-8, 0), (0, -4), (8, 0), (-9, 7), (9, 7), (0, 4)):
                cv.part(spans(x + a, y + b - 1, [2, 4, 4, 2]), frill, sep=False)

    def spikes_side(self, cv, x, y): pass

    def trim(self, cv, d, x, y, p):
        hx = x + (1 if d == "side" else 0)
        cv.part(spans(hx, y - 1, [14, 16]), wear.STRAW)
        m = cv.part(spans(hx, y - 6, [4, 8, 8, 10, 10]), wear.STRAW)
        cv.flat(spans(hx, y - 2, [10]), "red:2", clip=m)
        if d == "down":
            horn(cv, (x - 8, y), (x - 12, y - 8), 1.9)
            horn(cv, (x + 7, y), (x + 11, y - 8), 1.9)
            cv.part(spans(x, y + 5, [2, 2, 4, 4]), BONE)
        elif d == "side":
            horn(cv, (x + 7, y), (x + 13, y - 7), 1.8)
            cv.part(rows(y + 5, [(10, 10), (10, 11), (9, 11)], x), BONE)
        if d != "up":
            wear.flower(cv, x + (4 if d == "down" else -2), y - 3, "white:3", "white")

    def torso(self, cv, d, x, y, body):
        if d == "side":     # work bib strap
            cv.flat({q for q in body if q[0] in (10, 11, 12)}, "water:1")
            cv.flat({q for q in body if q[0] == 10}, "water:2")


class Rexford(Dino):
    """T-rex baker: all jaw, no arms, spotless apron."""
    size, sink, waterline = 48, 11, 25
    top = 0
    HEAD = [10, 14, 18, 20, 20, 20, 20, 22, 22, 22, 22, 20, 18, 14]
    SIDE = [(9, 18), (7, 21), (6, 22), (5, 23), (5, 25), (5, 28), (5, 30), (5, 31), (5, 31), (5, 31), (6, 31), (7, 30), (8, 28), (11, 24)]
    BODY = [14, 16, 18, 18, 20, 20, 20, 20, 20, 18, 16, 14, 10]
    SBODY = [(9, 19), (8, 21), (7, 21), (6, 22), (5, 22), (5, 23), (5, 23), (5, 23), (5, 23), (6, 22), (6, 21), (8, 20), (9, 18)]
    sleep_spikes = False
    TAIL_F = [(18, -7), (26, -3), (32, -5), (35, -10)], 4.5, 1
    TAIL_S = [(12, -8), (4, -4), (-3, -4), (-7, -9)], 6, 1
    FOOT_S = [(9, 16), (9, 17), (9, 18), (9, 20), (9, 20)]
    far_foot = 6
    sh, armk, fx = 8, .55, 6

    def spikes_front(self, cv, x, y): pass
    def spikes_back(self, cv, x, y, by):
        for j in (4, 9):
            cv.flat(spans(x, y + j, [6]) | spans(x, y + j + 13, [6]), ramp(self.fur)[1])
    def spikes_side(self, cv, x, y): pass
    def spikes_tail(self, cv, x, g): pass

    def torso(self, cv, d, x, y, body):
        if d == "side":
            m = cv.part({q for q in body if q[0] >= 14 + x and q[1] < self.g - 1}, WHT)
            cv.flat({q for q in body if q[1] == y + 6 and q[0] < 14 + x}, "white:1")
            cv.part(rows(y + 7, [(17, 20)] * 3, x), WHT, clip=m)
        elif d == "down":
            m = cv.part(spans(x, y + 1, [10, 12, 14, 16, 16, 16, 16, 16, 14, 12]) & body, WHT)
            cv.flat(spans(x, y + 7, [8]) | {(x - 4, y + 8), (x - 4, y + 9), (x + 3, y + 8), (x + 3, y + 9)} | spans(x, y + 10, [6]), "white:0", clip=m)
        else:
            cv.flat({q for q in body if q[1] in (y + 6, y + 7)}, "white:2")
            cv.part(rows(y + 5, [(-4, -2), (-5, -1), (-5, -1), (-4, -2)], x) | rows(y + 5, [(1, 3), (0, 4), (0, 4), (1, 3)], x), WHT)

    def face_front(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(spans(x, y + 8, [14, 18, 20, 18, 16]), self.belly, sep=False, light=-.7, dark=.75)
        cv.flat({(x - 3, y + 8), (x + 2, y + 8)}, fur[0])
        for s in (-1, 1):
            self.eye(cv, x - 8 if s < 0 else x + 5, y + 4, p)
            cv.flat({(x - 10 + i if s < 0 else x + 7 + i, y + 9) for i in range(3)}, "pink:2")
        brows(cv, "down", x, y + 2, fur[0], 0)
        if p.mouth:
            cv.flat(spans(x, y + 10, [12, 12, 10]), "red:0")
            cv.flat(spans(x, y + 12, [6]), "pink:2")
            cv.flat({(x + a, y + 10) for a in (-5, -2, 1, 4)}, WHITE)
        else:
            self.smile(cv, spans(x, y + 11, [12]) | {(x - 7, y + 10), (x + 6, y + 10)}, fur[0])
            cv.flat({(x - 4, y + 12), (x + 3, y + 12)}, WHITE)

    def face_side(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(rows(y + 8, [(25, 31), (21, 31), (18, 31), (16, 30), (15, 28), (15, 24)], x), self.belly, sep=False, light=-.7, dark=.75)
        self.eye(cv, x + 17, y + 4, p)
        brows(cv, "side", x + 16, y + 2, fur[0])
        cv.flat({(x + 29, y + 7)}, fur[0])
        cv.flat({(x + 14 + i, y + 9) for i in range(3)}, "pink:2")
        if p.mouth:
            cv.flat(rows(y + 10, [(22, 31), (22, 30), (23, 28)], x), "red:0")
            cv.flat(rows(y + 12, [(23, 27)], x), "pink:2")
            cv.flat({(x + a, y + 10) for a in (23, 26, 29)}, WHITE)
        else:
            cv.flat({(x + i, y + 11) for i in range(21, 31)} | {(x + 20, y + 10)}, fur[0])
            cv.flat({(x + 24, y + 12), (x + 28, y + 12)}, WHITE)

    def trim(self, cv, d, x, y, p):
        wear.chef_toque(cv, x, y, d)


class Stig(Quad):
    """Stegosaurus toolsmith: copper plates, welding goggles, leather apron, magnificent grey moustache."""
    top, HX, HY, bt = 10, 9, 10, 6
    swim_head, headsep = 5, .01
    HEAD = [10, 14, 16, 18, 18, 18, 18, 18, 18, 18, 18, 16, 12]
    BODY = [10, 16, 20, 22, 24, 26, 26, 26, 26, 26, 26, 26, 26, 26, 24, 22, 20]
    BSIDE = [(6, 13), (4, 16), (2, 18), (1, 20), (0, 21), (-1, 22), (-1, 23), (-2, 23), (-2, 23), (-2, 23), (-2, 23), (-2, 23),
             (-2, 23), (-1, 22), (0, 21), (1, 20), (3, 18)]
    LEGS = (0, 16, 4, 11)
    TAIL_F = [(20, -8), (28, -4), (33, -6), (36, -11)], 4, 1.2
    TAIL_S = [(2, -10), (-3, -8), (-5, -13)], 3.6, 1.4

    def behind(self, cv, d, x, y, p):
        if d == "side":
            for a, b, w, h in ((-2, 8, 5, 6), (1, 5, 7, 9), (6, 2, 8, 12), (13, 3, 7, 10), (18, 6, 5, 7)):
                cv.part(leaf(a, y + b, w, h, -1), self.accent)
        elif d == "down":
            for a, b, w, h in ((-9, 4, 7, 9), (8, 4, 7, 9), (-4, 3, 8, 13), (4, 3, 8, 13), (0, 4, 8, 11)):
                cv.part(leaf(x + a, y + b, w, h, a / 4), self.accent)

    def torso(self, cv, d, x, y, body):
        if d == "up":
            for a, b, h in ((-4, 3, 9), (4, 6, 9), (-4, 10, 9), (4, 13, 9)):
                cv.part(leaf(x + a, y + b, 7, h, a / 4), self.accent)
        elif d == "down":
            cv.part(spans(x, y + 10, [12, 14, 14, 14, 14, 12]) & body, "wood")
        else:
            cv.flat({q for q in body if q[0] in (12, 13)}, "wood:1")
            cv.part(rows(y + 11, [(9, 15), (9, 15), (9, 15), (10, 14)]), "wood")

    def tail_tip(self, cv, d, x, y):
        if d == "side":
            horn(cv, (x, y + 1), (x - 2, y - 5), 1.3)
            horn(cv, (x + 1, y + 2), (x + 4, y - 4), 1.3)

    def spikes_front(self, cv, x, y): pass
    def spikes_side(self, cv, x, y): pass
    def spikes_back(self, cv, x, y, by): pass

    def trim(self, cv, d, x, y, p):
        if d == "up":
            return
        tash = "stone:0 stone:2 stone:3 stone:4 white:3"
        if d == "side":
            cv.part(rows(y - 1, [(-5, 4), (-6, 4)], x), "wood")
            cv.part(ell(x + 5, y - .5, 2.6, 2.2), "stone")
            cv.flat(rows(y - 1, [(5, 7), (5, 7)], x), "yellow:2")
            cv.dot(x + 5, y - 1, WHITE)
            cv.part(rows(y + 8, [(5, 9), (3, 11), (2, 11), (1, 6)], x), tash)
            return
        cv.part(spans(x, y - 2, [12, 14]), "wood")
        for a in (-4, 3):
            cv.part(ell(x + a, y - 1.5, 2.8, 2.2), "stone")
            cv.flat(rows(y - 2, [(x + a - 1, x + a + 1)] * 2), "yellow:2")
            cv.dot(x + a - 1, y - 2, WHITE)
        cv.part(spans(x, y + 9, [8, 14, 16]) - spans(x, y + 11, [4]) | rows(y + 8, [(-9, -8), (-10, -7)], x) | rows(y + 8, [(7, 8), (6, 9)], x), tash)
        cv.flat({(x - 1, y + 9), (x, y + 9), (x - 1, y + 10), (x, y + 10)}, "stone:2")
        if p.mouth:
            cv.flat(spans(x, y + 11, [4, 4]), "red:0")


class Pterry(Dino):
    """Pteranodon postie: big folded wings, long bill, cap and satchel."""
    size, sink, waterline = 48, 9, 25
    top = 5
    sleep_spikes = False
    HEAD = [8, 12, 14, 16, 16, 16, 16, 16, 14, 12, 8]
    SIDE = [(12, 18), (10, 20), (9, 21), (8, 22), (8, 23), (8, 23), (8, 23), (8, 23), (9, 22), (10, 21), (12, 18)]
    BODY = [8, 10, 12, 12, 14, 14, 14, 12, 10, 8]
    SBODY = [(12, 18), (11, 19), (10, 20), (10, 20), (9, 21), (9, 21), (9, 21), (10, 20), (11, 19), (12, 18)]
    TAIL_F = [(16, -4), (17, -3)], 1, 1
    TAIL_S = [(12, -5), (7, -3)], 2.4, .8
    FOOT_S = [(13, 15), (13, 15), (13, 15), (12, 17), (12, 18)]
    far_foot = 4
    BEAK = "orange:0 orange:1 orange:2 orange:3 yellow:3"

    def feet_front(self, cv, x, p):
        for s, l in ((-1, p.fl), (1, p.fr)):
            cv.part(spans(x + s * 3, self.g - 2 - l, [2, 4, 6]), self.BEAK)

    def wing(self, cv, d, x, y, name, s):
        """A leathery wing for one side: bone along the top, folds in the skin."""
        spread = name in ("cheer", "up", "mid", "paddle0", "paddle1", "paddle2")
        f = lambda pts: [(x + s * a - (s < 0), y + b) for a, b in pts]  # noqa: E731
        if spread:
            lift = {"cheer": -9, "up": -11, "mid": -3, "paddle0": 2, "paddle1": 0, "paddle2": -3}[name]
            m = poly(f([(3, -1), (10, lift), (19, lift + 3), (17, lift + 8), (13, lift + 10), (9, 9), (3, 9)]))
            bone = limb(f([(3, 0), (10, lift), (19, lift + 3)]), 1.2, .8)
            cv.part(m, self.accent)
            cv.flat(limb(f([(10, lift + 1), (13, lift + 9)]), .3) & m, ramp(self.accent)[1])
            tip = f([(11, lift)])[0]
        else:
            k = {"fwd": 1, "back": -1, "low": 3}.get(name, 0)
            m = poly(f([(4, 0), (9 + k, -1), (12 + k, 5), (11 + k, 13), (7, 13), (4, 9)]))
            bone = limb(f([(5, 1), (9 + k, 0), (11 + k, 5), (10 + k, 12)]), 1.2, .7)
            cv.part(m, self.accent)
            tip = f([(10 + k, 1)])[0]
        cv.part(bone, self.fur, sep=False)
        return [round(tip[0]), round(tip[1])]

    def arms(self, cv, p, d, x, y):
        side = 1 if d == "down" else -1
        for s in (-1, 1):
            a = p.arm
            if p.kind == "act":
                a = p.arm if s == side else "down"
            if p.kind == "walk":
                a = ("fwd", "down", "back", "down")[p.f]
            h = self.wing(cv, d, x, y, a, s)
            if s == side:
                self.an["hand"] = h

    def limb_to(self, cv, sx, sy, table, name, out=1, r0=1.6, r1=1.3, fur=None, k=1.0):
        return (sx, sy)     # wings replace the arms

    def torso(self, cv, d, x, y, body):
        if d == "side":
            return
        if d == "up":
            pass
        self.pose_arms(d, cv, x, y)

    def front(self, cv, p):
        self.pose_arms = lambda d, c_, x, y: self.arms(c_, p, d, x, y)
        super().front(cv, p)

    def back(self, cv, p):
        self.pose_arms = lambda d, c_, x, y: self.arms(c_, p, d, x, y)
        super().back(cv, p)

    def side(self, cv, p):
        super().side(cv, p)
        y = self.g - 11 + p.by + (3 if p.kind == "sit" else 0)
        x = p.sx if p.kind == "act" else 1 if p.kind == "walk" else 0
        if p.kind in ("act", "sing", "swim"):
            up = {"up": -12, "mid": -4, "low": 4, "cheer": -11, "paddle0": 1, "paddle1": -2, "paddle2": -5}[p.arm]
            m = poly([(17 + x, y + 1), (9 + x, y + up), (-3 + x, y + up + 1), (0 + x, y + up + 7), (6 + x, y + 9), (13 + x, y + 9)])
            cv.part(m, self.accent)
            cv.part(limb([(16 + x, y + 2), (9 + x, y + up), (-3 + x, y + up + 1)], 1.3, .7), self.fur, sep=False)
            self.an["hand"] = [18 + x, y + 5]
        else:
            k = {"fwd": 2, "back": -2}.get(p.arm, 0) if p.kind == "walk" else 0
            cv.part(poly([(17 + x, y + 1), (11 + x, y), (5 + x + k, y + 8), (2 + x + k, y + 13), (11 + x, y + 11), (15 + x, y + 7)]), self.accent)
            cv.part(limb([(16 + x, y + 2), (13 + x, y + 9), (3 + x + k, y + 12)], 1.2, .7), self.fur, sep=False)
        self.bag(cv, "side", x + 16, y)
        self.trim(cv, "side", *self.an["head"], p)

    def spikes_front(self, cv, x, y): pass
    def spikes_back(self, cv, x, y, by):
        cv.part(limb([(x, y + 4), (x, y - 5)], 2.4, 1), self.BEAK)
    def spikes_side(self, cv, x, y):
        cv.part(limb([(x + 13, y + 3), (x + 5, y - 2), (x - 1, y - 5)], 3, .9), self.BEAK)
    def spikes_tail(self, cv, x, g): pass

    def face_front(self, cv, x, y, p):
        for s in (-1, 1):
            self.eye(cv, x - 7 if s < 0 else x + 4, y + 3, p)
            cv.flat({(x - 8 + i if s < 0 else x + 6 + i, y + 7) for i in range(2)}, "pink:2")
        if p.mouth:
            cv.part(spans(x, y + 10, [6, 6, 4, 4, 2]), "red:0 red:0 red:0 red:0 red:0")
            cv.part(spans(x, y + 5, [4, 6, 6, 8, 8]), self.BEAK)
        else:
            cv.part(spans(x, y + 5, [4, 6, 6, 8, 8, 6, 6, 4, 4, 2]), self.BEAK)
            cv.flat({(x, y + j) for j in range(8, 14)}, "orange:1")
        cv.flat({(x - 2, y + 7), (x + 1, y + 7)}, "orange:0")

    def face_side(self, cv, x, y, p):
        self.eye(cv, x + 18, y + 3, p)
        cv.flat({(x + 16, y + 7), (x + 17, y + 7)}, "pink:2")
        if p.mouth:
            cv.part(limb([(x + 21, y + 9), (x + 32, y + 12)], 1.5, .7), self.BEAK)
            cv.part(limb([(x + 22, y + 5), (x + 34, y + 2)], 2, .7), self.BEAK)
        else:
            cv.part(rows(y + 4, [(22, 24), (21, 28), (21, 33), (21, 37), (21, 34), (22, 27)], x), self.BEAK)
            cv.flat({(x + i, y + 7) for i in range(22, 36)}, "orange:1")

    def bag(self, cv, d, x, y):
        if d == "side":
            cv.flat(limb([(x - 3, y), (x + 2, y + 5)], .6), "wood:0")
            m = cv.part(rows(y + 5, [(-2, 4)] * 5, x), "red")
            cv.flat(rows(y + 5, [(-2, 4)], x), "red:3", clip=m)
            cv.flat(rows(y + 7, [(0, 2), (0, 2)], x), WHITE)
        else:
            cv.flat(limb([(x - 5, y + 1), (x + 3, y + 8)], .5) if d == "down" else limb([(x + 4, y + 1), (x - 4, y + 8)], .5), "wood:0")
            k = 2 if d == "down" else -8
            m = cv.part(rows(y + 7, [(k, k + 6)] * 5, x), "red")
            cv.flat(rows(y + 7, [(k, k + 6)], x), "red:3", clip=m)
            if d == "down":
                cv.flat(rows(y + 9, [(k + 2, k + 4), (k + 2, k + 4)], x), WHITE)

    def trim(self, cv, d, x, y, p):
        if d != "side" and p.kind != "sleep":
            self.bag(cv, d, x, self.an["neck"][1])
        if d == "side":
            cv.part(rows(y, [(3, 11), (4, 12)], x), "ink")
        elif d == "down":
            cv.part(spans(x, y + 1, [12]), "ink")
        m = cv.part(spans(x, y - 5, [8, 14, 16, 16, 16]), "water:0 water:0 water:0.5 water:1 water:2")
        cv.flat(spans(x, y - 1, [16]), "red:2", clip=m)
        if d != "up":
            cv.flat(spans(x + (4 if d == "side" else 0), y - 4, [2, 2]), "yellow:2")


class Ankie(Quad):
    """Ankylosaurus builder: armoured dome, hard hat, tool belt and a club she apologises for."""
    top, HX, HY, bt = 11, 9, 11, 7
    swim_head = 5
    BODY = [14, 20, 24, 28, 30, 30, 32, 32, 32, 32, 32, 32, 30, 28, 26, 24]
    BSIDE = [(6, 14), (4, 17), (2, 19), (1, 21), (0, 22), (-1, 23), (-1, 24), (-2, 24), (-2, 24), (-2, 24), (-2, 24), (-1, 23), (-1, 23), (0, 22),
             (1, 21), (2, 20)]
    LEGS, legx = (0, 16, 4, 11), 9
    TAIL_F = [(22, -8), (30, -4), (35, -9), (35, -15)], 3.4, 1.6
    TAIL_S = [(1, -9), (-4, -8), (-4, -17)], 3, 1.5
    SHELL = "wood"

    def tail(self, cv, spec, x, w):
        tip = super().tail(cv, spec, x, w)
        cv.part(ell(tip[0] - .5, tip[1] - 2, 3.4, 3), self.SHELL)
        cv.part(ell(tip[0] - .5, tip[1] - 3, 1.5, 1.1), "sand", sep=False)
        return tip

    def torso(self, cv, d, x, y, body):
        by0 = max(q[1] for q in body)
        h = 9 if d != "up" else 11
        m = {q for q in body if q[1] < y + h}
        m = cv.part(m, self.SHELL)
        if d == "side":
            pts = [(a, y + 2 + b * 3) for b in range(3) for a in range(-3 + (b % 2) * 3 , 24, 6)]
        else:
            pts = [(x - .5 + a, y + 2 + b * 3) for b in range(4 if d == "up" else 3) for a in range(-12 + (b % 2) * 3, 14, 6)]
        for a, b in pts:
            s = ell(a, b, 1.6, 1.4)
            if s <= m:
                cv.part(s, "sand", sep=.6)
        edge = y + h
        w = [q[0] for q in body if q[1] == edge]
        if w:
            for a in range(min(w), max(w), 4):
                cv.part({(a, edge), (a + 1, edge), (a + 2, edge), (a + 1, edge + 1)}, "sand", sep=False)
        if d == "side":
            cv.flat({q for q in body if q[1] in (by0 - 2, by0 - 3)}, "water:1")
            cv.part(rows(by0 - 3, [(8, 12)] * 3), "wood")

    def spikes_front(self, cv, x, y): pass
    def spikes_side(self, cv, x, y): pass

    def around(self, cv, d, x, y, p):
        if d == "side":
            horn(cv, (x - 4, y + 4), (x - 10, y + 2), 2)
            horn(cv, (x - 5, y + 9), (x - 10, y + 10), 1.8)
        elif d == "down":
            for s in (-1, 1):
                horn(cv, (x + s * 7, y + 4), (x + s * 12, y + 1), 2)
                horn(cv, (x + s * 8, y + 9), (x + s * 12, y + 10), 1.8)

    def trim(self, cv, d, x, y, p):
        if d == "up":
            return
        s = 1 if d == "side" else 0
        cv.part(spans(x + s, y + 1, [20, 20]), "yellow")
        wear.dome(cv, x, y - 1, "yellow", 16, 6)
        cv.part(spans(x, y - 5, [2] * 6), "yellow:0 yellow:1 yellow:3 yellow:3 white:3")


class Veloria(Dino):
    """Velociraptor tailor: feather crest, wing sleeves, tape measure."""
    size, sink = 48, 7
    top = 4
    HEAD = [8, 12, 14, 16, 16, 16, 16, 16, 16, 14, 12, 8]
    SIDE = [(12, 18), (10, 20), (9, 21), (8, 22), (8, 23), (8, 25), (8, 28), (8, 30), (8, 30), (9, 30), (10, 27), (12, 20)]
    BODY = [8, 8, 10, 12, 12, 12, 12, 12, 10, 8]
    SBODY = [(12, 17), (11, 18), (10, 19), (9, 19), (8, 20), (8, 20), (8, 20), (8, 20), (9, 19), (10, 18)]
    TAIL_F = [(16, -6), (23, -5), (28, -9)], 2.4, 1
    TAIL_S = [(12, -6), (4, -6), (-2, -8)], 3.4, 1
    fx = 4
    sleep_spikes = False

    def tail(self, cv, spec, x, w):
        pts = spec[0]
        t = (pts[-1][0], self.g + pts[-1][1] - w)
        s = 1 if pts[-1][0] > 16 else -1
        for dy, c_ in ((-5, self.accent), (4, self.accent), (0, "yellow")):
            cv.part(limb([t, (t[0] + s * (5 if dy else 6), t[1] + dy)], 1.6, 1.4), c_)
        return super().tail(cv, spec, x, w)

    def spikes_front(self, cv, x, y):
        for a, b, c_ in ((-5, -5, self.accent), (5, -5, self.accent), (0, -7, "yellow")):
            cv.part(limb([(x + a * .4 - .5, y + 1), (x + a - .5, y + b)], 1.6, 1.3), c_)

    def spikes_back(self, cv, x, y, by):
        self.spikes_front(cv, x, y + 2)
        self.spikes_front(cv, x, y + 6)

    def spikes_side(self, cv, x, y):
        for a, b, c_ in ((4, 1, self.accent), (10, -6, self.accent), (6, -4, "yellow")):
            cv.part(limb([(x + 12, y + 3), (x + a, y + b)], 1.8, 1.4), c_)

    def spikes_tail(self, cv, x, g): pass

    def limb_to(self, cv, sx, sy, table, name, out=1, r0=1.6, r1=1.3, fur=None, k=1.0):
        dx, dy = table[name]
        hx, hy = sx + out * dx, sy + dy
        for t, c_ in ((1.0, self.accent), (.55, "yellow")):
            ex, ey = sx + out * dx * t, sy + dy * t
            cv.part(limb([(ex, ey), (ex + (out if table is ARM_FRONT else -1) * 3, ey + 3)], 1.5, 1.2), c_)
        cv.part(limb([(sx, sy), (hx, hy)], 1.7, 1.2), self.fur)
        return round(hx), round(hy)

    def face_front(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(spans(x, y + 7, [8, 10, 10, 8, 6]), self.belly, sep=False, light=-.7, dark=.75)
        cv.flat({(x - 2, y + 7), (x + 1, y + 7)}, fur[0])
        for s in (-1, 1):
            self.eye(cv, x - 7 if s < 0 else x + 4, y + 3, p)
            cv.flat({(x - 8 + i if s < 0 else x + 6 + i, y + 7) for i in range(2)}, "pink:2")
        if p.eye == "open":
            lashes(cv, "down", x, y + 3)
        if p.mouth:
            cv.flat(spans(x, y + 9, [6, 6, 4]), "red:0")
            cv.flat(spans(x, y + 11, [2]), "pink:2")
        else:
            self.smile(cv, {(x - 2, y + 10), (x - 1, y + 10), (x, y + 10), (x + 1, y + 9)}, fur[0])

    def face_side(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(rows(y + 7, [(24, 30), (21, 30), (19, 30), (18, 27)], x), self.belly, sep=False, light=-.7, dark=.75)
        self.eye(cv, x + 18, y + 3, p)
        if p.eye == "open":
            lashes(cv, "side", x + 18, y + 3)
        cv.flat({(x + 28, y + 6)}, fur[0])
        cv.flat({(x + 17, y + 8), (x + 16, y + 8)}, "pink:2")
        if p.mouth:
            cv.flat(rows(y + 8, [(23, 30), (23, 29), (24, 27)], x), "red:0")
        else:
            cv.flat({(x + i, y + 9) for i in range(22, 29)} | {(x + 21, y + 8)}, fur[0])

    def trim(self, cv, d, x, y, p):
        n = self.an.get("neck")
        if not n:
            return
        nx, ny = n
        t = "yellow:0 yellow:2 yellow:3 yellow:3 white:3"
        if d == "side":
            m = cv.part(rows(ny - 1, [(-4, 0), (-2, 5)], nx), t)
            m |= cv.part(rows(ny + 1, [(4, 5)] * 6, nx), t)
        elif d == "down":
            m = cv.part(rows(ny - 1, [(-6, -5), (-6, -4), (-5, -4)] + [(-5, -4)] * 5, nx) | rows(ny - 1, [(4, 5), (3, 5), (3, 4)] + [(3, 4)] * 3, nx), t)
        else:
            m = cv.part(spans(nx, ny - 1, [12, 12]), t)
        cv.flat({(a, b) for a, b in m if b > ny and (b - ny) % 2 == 0 and (a - nx) in (-5, 3, 4)}, "wood:1")


class Parker(Dino):
    """Parasaurolophus: the crest is a trombone."""
    size, sink = 48, 8
    top = 3
    HEAD = [8, 12, 14, 16, 16, 16, 16, 16, 18, 20, 20, 16]
    SIDE = [(12, 19), (10, 21), (9, 22), (8, 23), (8, 24), (8, 25), (8, 26), (8, 28), (8, 30), (9, 30), (10, 30), (12, 24)]
    BODY = [8, 10, 12, 14, 14, 14, 14, 14, 14, 12, 12, 10]
    SBODY = [(11, 18), (10, 19), (9, 19), (9, 20), (8, 21), (8, 21), (8, 21), (8, 21), (8, 21), (9, 20), (9, 20), (10, 19)]
    TAIL_S = [(14, -6), (6, -3), (0, -4), (-4, -9)], 4.4, 1

    def spikes_front(self, cv, x, y):
        cv.part(limb([(x - .5, y + 3), (x + 1, y - 4), (x + 5, y - 9)], 3.4, 2.2), self.accent)
        cv.part(limb([(x + 4, y - 8), (x + 6, y - 10)], 2.6, 2.6), "orange")

    def spikes_back(self, cv, x, y, by):
        cv.part(limb([(x - .5, y + 7), (x - 1.5, y - 3), (x - 6, y - 9)], 3.4, 2.2), self.accent)
        cv.part(limb([(x - 5, y - 8), (x - 7, y - 10)], 2.6, 2.6), "orange")

    def spikes_side(self, cv, x, y):
        cv.part(limb([(x + 19, y + 2), (x + 11, y), (x + 4, y - 4), (x - 1, y - 9)], 3.3, 2.2), self.accent)
        cv.part(limb([(x, y - 8), (x - 2, y - 10)], 2.7, 2.7), "orange")

    def spikes_tail(self, cv, x, g): pass

    def face_front(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(spans(x, y + 7, [12, 16, 18, 18]), self.belly, sep=False, light=-.7, dark=.75)
        cv.flat({(x - 2, y + 7), (x + 1, y + 7)}, fur[0])
        for s in (-1, 1):
            self.eye(cv, x - 7 if s < 0 else x + 4, y + 3, p)
            cv.flat({(x - 9 + i if s < 0 else x + 7 + i, y + 8) for i in range(2)}, "pink:2")
        if p.mouth:
            cv.flat(spans(x, y + 9, [10, 10, 8]), "red:0")
            cv.flat(spans(x, y + 11, [6]), "pink:2")
        else:
            self.smile(cv, spans(x, y + 10, [12]) | {(x - 7, y + 9), (x + 6, y + 9)}, fur[0])

    def face_side(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(rows(y + 7, [(24, 28), (21, 30), (19, 30), (18, 30), (18, 24)], x), self.belly, sep=False, light=-.7, dark=.75)
        self.eye(cv, x + 18, y + 3, p)
        cv.flat({(x + 27, y + 7)}, fur[0])
        cv.flat({(x + 17, y + 8), (x + 16, y + 8)}, "pink:2")
        if p.mouth:
            cv.flat(rows(y + 9, [(22, 30), (22, 29), (23, 27)], x), "red:0")
            cv.flat(rows(y + 11, [(23, 26)], x), "pink:2")
        else:
            cv.flat({(x + i, y + 10) for i in range(22, 29)} | {(x + 21, y + 9)}, fur[0])

    sleep_spikes = False
    outfit = ("bow_tie",)

# ---------------------------------------------------------------------------------------- seals
def speckle(cv, body, pts, colour, wide=True):
    """Little markings, only where the body is."""
    m = {(a + i, b) for a, b in pts for i in ((0, 1) if wide else (0,))}
    cv.flat(m, colour, clip=body)


class Saltwick(Seal):
    """Elephant seal captain: enormous, with a nose that arrives first."""
    size, sink, waterline = 48, 11, 25
    top, nb, sh, fs, foot = -2, 11, 12, 1.5, 15
    swim_y = 5
    HEAD = [10, 16, 18, 20, 22, 22, 22, 22, 22, 22, 22, 20, 18]
    BODY = [20, 22, 24, 26, 28, 28, 30, 30, 30, 32, 32, 32, 32, 32, 32, 32, 30, 28, 26, 22]
    HSIDE = [(10, 18), (8, 20), (7, 21), (6, 22), (5, 23), (5, 23), (5, 24), (5, 24), (5, 24), (5, 24), (5, 24), (6, 24), (8, 22)]
    BEARD = WHT

    def side_body(self, x, y, g, hump, tx):
        return limb([(15 + x, y + 9), (17 + x, y + 16), (13 + x, g - 7)], 7.6, 9) | \
            limb([(13 + x, g - 8), (2 + tx, g - 5 - hump), (-3 + tx, g - 1)], 9, 2)

    def tail_fluke(self, cv, x, y, up=0):
        super().tail_fluke(cv, x - 7, y, up)

    def face_front(self, cv, x, y, p):
        dark = [mix(a, ramp(self.fur)[1], .35) for a in ramp(self.fur)]
        for s in (-1, 1):
            self.eye(cv, x - 8 if s < 0 else x + 4, y + 4, p, 4, 4)
            cv.flat({(x - 10 + i if s < 0 else x + 7 + i, y + 9) for i in range(3)}, "pink:2")
        cv.part(spans(x, y + 9, [14, 18, 20, 18, 16, 12, 8]), self.BEARD)
        if p.mouth:
            cv.flat(spans(x, y + 12, [8, 8, 6]), "red:0")
            cv.flat(spans(x, y + 14, [4]), "pink:2")
        k = -1 if p.mouth else 0
        cv.part(spans(x, y + 5 + k, [6, 6, 8, 10, 10, 10, 8]), dark)
        cv.flat({(x - 3, y + 10 + k), (x + 2, y + 10 + k)}, ramp(self.fur)[0])
        cv.flat(spans(x, y + 7 + k, [6]), dark[1])

    def face_side(self, cv, x, y, p):
        dark = [mix(a, ramp(self.fur)[1], .35) for a in ramp(self.fur)]
        cv.part(rows(y + 8, [(12, 21), (11, 24), (11, 25), (12, 25), (13, 24), (15, 23), (17, 21)], x), self.BEARD)
        self.eye(cv, x + 15, y + 4, p, 4, 4)
        cv.flat({(x + 12 + i, y + 8) for i in range(3)}, "pink:2")
        if p.mouth:
            cv.flat(rows(y + 11, [(20, 25), (20, 24)], x), "red:0")
        k = -2 if p.mouth else 0
        cv.part(limb([(x + 21, y + 7), (x + 26, y + 8 + k), (x + 28, y + 13 + k)], 3, 2.7), dark)
        cv.flat({(x + 29, y + 14 + k), (x + 28, y + 15 + k)}, ramp(self.fur)[0])
        cv.flat({(x + 24, y + 7 + k), (x + 24, y + 8 + k), (x + 24, y + 9 + k)}, dark[1])

    def torso(self, cv, d, x, y, body):
        coat = "ink:0 water:0 water:0.6 water:1 water:2"
        if d == "side":
            m = cv.part({q for q in body if q[0] > -1 + x and q[1] >= y + 3}, coat)
            for j in (5, 9, 13):
                cv.flat({(x + 21, y + j), (x + 22, y + j)}, "yellow:2", clip=m)
            return
        m = cv.part({q for q in body if q[1] >= y + 2}, coat)
        if d == "down":
            cv.part(spans(x, y, [10, 10, 10, 8, 6, 4]), WHT, clip=body)
            for j in (7, 10, 13):
                cv.flat({(x - 4, y + j), (x - 3, y + j), (x + 2, y + j), (x + 3, y + j)}, "yellow:2", clip=m)
            cv.flat({(x - 1, y + j) for j in range(6, 17)}, "water:0", clip=m)
        else:
            cv.flat({(x + i, y + 9) for i in range(-6, 6)}, "yellow:1", clip=m)

    def sleep(self, cv, d, p):
        g = self.g
        coat = "ink:0 water:0 water:0.6 water:1 water:2"
        if d == "side":
            cv.part(flipx(limb([(30, g - 2), (36, g - 7)], 1.7, 2.2)), self.fur)
            body = {q for q in flipx(limb([(8, g - 8), (20, g - 8), (34, g - 1)], 9, 2)) if q[1] <= g}
            cv.part(body, self.fur)
            cv.part({q for q in body if q[0] > 3}, coat)
            hy = g - len(self.HSIDE) - 2
            cv.part(rows(hy, self.HSIDE + [(12, 21)], 7), self.fur)
            self.face_side(cv, 7, hy, p)
            self.flipper(cv, 13, g - 8, "down", ARM_FRONT, -1)
            self.an.update(head=[22, hy])
            return
        cv.part(limb([(30, g - 2), (36, g - 7)], 1.7, 2.2), self.fur)
        body = {q for q in limb([(8, g - 8), (20, g - 8), (34, g - 1)], 9, 2) if q[1] <= g}
        cv.part(body, self.fur)
        cv.part({q for q in body if q[0] < 28}, coat)
        hx, hy = 7, g - 15
        cv.part(spans(hx, hy, self.HEAD + [16]), self.fur)
        if d != "up":
            self.flipper(cv, 21, g - 8, "down", ARM_FRONT, 1)
            self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy])

    def trim(self, cv, d, x, y, p):
        wear.captain_hat(cv, x - (1 if d == "side" else 0), y - 1, d)


class Pip(Seal):
    """Harp seal pup: a snowball with eyes."""
    top, nb, sh = 11, 9, 8
    sink, swim_y = 4, 11
    HEAD = [8, 12, 16, 18, 18, 20, 20, 20, 18, 16, 12]
    BODY = [16, 18, 20, 20, 20, 20, 18, 16, 12]
    HSIDE = [(12, 19), (10, 21), (8, 22), (7, 23), (7, 23), (6, 24), (6, 25), (6, 25), (7, 25), (8, 25), (10, 23)]

    def belly_spans(self):
        return [10, 12, 12, 10, 8]

    def fluff(self, cv, pts):
        cv.part(pts, self.fur, sep=False, light=9)

    def face_front(self, cv, x, y, p):
        self.fluff(cv, {(x - 2, y - 1), (x - 1, y - 1), (x, y - 1), (x, y - 2), (x + 1, y - 2), (x + 2, y - 1), (x - 11, y + 8), (x + 10, y + 8), (x - 10, y + 9), (x + 9, y + 9)})
        for s in (-1, 1):
            ex = x - 8 if s < 0 else x + 4
            self.eye(cv, ex, y + 3, p, 4, 5)
            if p.eye == "open":
                cv.dot(ex + 2, y + 6, "ink:2")
            cv.flat({(x - 9 + i if s < 0 else x + 7 + i, y + 8) for i in range(2)}, "pink:2")
            cv.flat({(x - 6 if s < 0 else x + 5, y + 1), (x - 5 if s < 0 else x + 4, y + 1)}, "white:0")
        self.muzzle(cv, x, y + 7, p)

    def face_side(self, cv, x, y, p):
        self.fluff(cv, {(x + 15, y - 1), (x + 16, y - 1), (x + 17, y - 1), (x + 16, y - 2), (x + 6, y + 8), (x + 7, y + 9)})
        super().face_side(cv, x, y, p)

    outfit = ("red_scarf",)


class Coralie(Seal):
    """Leopard seal: long reptile smile, spots, a tackle hat with a lure in it."""
    HEAD = [8, 12, 14, 16, 16, 16, 18, 18, 18, 16, 14]
    HSIDE = [(12, 18), (10, 20), (9, 21), (8, 22), (8, 23), (8, 25), (8, 28), (8, 29), (8, 29), (9, 28), (10, 25)]
    SPOTS = "stone:0"

    def face_front(self, cv, x, y, p):
        self.muzzle_wide(cv, x, y, p)
        for s in (-1, 1):
            self.eye(cv, x - 7 if s < 0 else x + 4, y + 3, p)
        if p.eye == "open":
            lid = mix(ramp(self.fur)[0], ramp(self.fur)[1], .3)
            cv.flat({(x + a, y + 3) for a in (-7, -6, -5, 4, 5, 6)}, lid)
        speckle(cv, set(cv.px), [(x - 8, y + 7), (x + 7, y + 7), (x - 2, y + 4)], self.SPOTS, False)

    def muzzle_wide(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(spans(x, y + 7, [12, 16, 16, 12]), self.belly, sep=False, light=-.7, dark=.8)
        cv.flat(spans(x, y + 6, [4, 2]), "ink:0")
        if p.mouth:
            cv.flat(spans(x, y + 8, [10, 10, 8]), "red:0")
            cv.flat(spans(x, y + 10, [6]), "pink:2")
        else:
            self.smile(cv, spans(x, y + 9, [10]) | {(x - 6, y + 8), (x + 5, y + 8), (x - 7, y + 7), (x + 6, y + 7)}, fur[0])

    def face_side(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(rows(y + 7, [(26, 29), (20, 29), (18, 28), (18, 25)], x), self.belly, sep=False, light=-.7, dark=.8)
        cv.flat({(x + 27, y + 6), (x + 28, y + 6), (x + 29, y + 7)}, "ink:0")
        self.eye(cv, x + 17, y + 3, p)
        if p.eye == "open":
            cv.flat({(x + a, y + 3) for a in (17, 18, 19)}, mix(fur[0], fur[1], .3))
        if p.mouth:
            cv.flat(rows(y + 8, [(21, 29), (21, 28), (22, 26)], x), "red:0")
        else:
            cv.flat({(x + a, y + 8) for a in range(20, 28)} | {(x + 19, y + 7)}, fur[0])
        speckle(cv, set(cv.px), [(x + 12, y + 7), (x + 14, y + 9), (x + 22, y + 5)], self.SPOTS)

    def torso(self, cv, d, x, y, body):
        pts = {"down": [(-8, 3), (7, 4), (-9, 7), (8, 8), (-5, 5), (4, 6), (-3, 9), (2, 10)],
               "up": [(-7, 3), (-2, 5), (5, 3), (-5, 8), (2, 7), (7, 8), (-1, 10)],
               "side": [(9, 4), (12, 7), (8, 8), (4, 10), (13, 11), (0, 12), (10, 1)]}[d]
        speckle(cv, body, [(x + a, y + b) for a, b in pts], self.SPOTS)

    def trim(self, cv, d, x, y, p):
        wear.brimmed(cv, x, y - 2, d, wear.TAN, "forest:1", [8, 12, 14, 14, 14], [18, 18])
        if d != "up":
            k = 5 if d == "down" else 2
            cv.part(rows(y - 4, [(k, k + 2), (k, k + 3)], x), "red", sep=False)
            cv.dot(x + k + 1, y - 2, "stone:4")


class Moss(Seal):
    """Monk seal: towel on the head, eyes half shut, entirely unbothered."""
    HEAD = [8, 12, 14, 16, 18, 18, 18, 18, 18, 18, 14]

    def eye(self, cv, x, y, p, w=3, h=4, side=False, line=None):
        if p.eye != "open":
            return super().eye(cv, x, y, p, w, h)
        super().eye(cv, x, y, p, w, h)
        if cv.hires:
            return
        cv.flat({(x + i, y + j) for i in range(w) for j in (0, 1)}, ramp(self.fur)[2])
        cv.flat({(x + i, y + 1) for i in range(w)}, INK)
        cv.dot(x + 1, y + 2, WHITE)

    def trim(self, cv, d, x, y, p):
        cv.part(spans(x, y - 3, [14, 16]), WHT)
        m = cv.part(spans(x, y - 1, [14, 16, 16]), WHT)
        cv.flat({q for q in m if (q[0] - x) in (-6, -5, 4, 5)}, "teal:2")


class Nerida(Seal):
    """Ringed seal scientist: lab coat, round glasses, a pen behind nothing in particular."""
    RING = "stone:3"

    def torso(self, cv, d, x, y, body):
        coat = WHT
        if d == "down":
            cv.part({q for q in body if abs(q[0] + .5 - x) > 3 + max(0, 3 - (q[1] - y) * .5) and q[1] < self.g}, coat)
            cv.part(spans(x, y + 2, [4, 4, 2, 2, 4, 4]), "teal", clip=body)
            cv.flat({(x - 7, y + 6), (x - 6, y + 6)}, "red:2", clip=body)
        elif d == "up":
            m = cv.part({q for q in body if q[1] < self.g - 1}, coat)
            cv.flat({(x, y + j) for j in range(5, 14)}, "white:0", clip=m)
        else:
            m = cv.part({q for q in body if q[1] < self.g - 1 and 3 + x < q[0] < 21 + x}, coat)
            cv.flat({(x + 20, y + j) for j in range(0, 14)}, "white:0", clip=m)

    def rings(self, cv, x, y, pts):
        for a, b in pts:
            cv.flat({(x + a, y + b), (x + a + 1, y + b), (x + a - 1, y + b + 1), (x + a + 2, y + b + 1), (x + a, y + b + 2), (x + a + 1, y + b + 2)},
                    self.RING, clip=set(cv.px))

    def flipper(self, cv, x, y, name, table, out):
        fur, self.fur = self.fur, WHT
        h = super().flipper(cv, x, y, name, table, out)
        self.fur = fur
        cv.part(ell(h[0], h[1], 1.8, 1.8), self.fur, sep=False)
        return h

    def trim(self, cv, d, x, y, p):
        if d == "up":
            self.rings(cv, x, y, [(-5, 2), (2, 1), (-2, 5), (4, 6), (-7, 7)])
        elif d == "down":
            self.rings(cv, x, y, [(-1, 0)])
            for s in (-1, 1):
                a = x - 8 if s < 0 else x + 2
                ring = {(a + i, y + 2 + j) for i in range(6) for j in range(6)} - {(a + i, y + 2 + j) for i in range(1, 5) for j in range(1, 5)} \
                    - {(a, y + 2), (a + 5, y + 2), (a, y + 7), (a + 5, y + 7)}
                cv.flat(ring, "red:1")
            cv.flat({(x - 2, y + 4), (x - 1, y + 4), (x, y + 4), (x + 1, y + 4)}, "red:1")
        else:
            self.rings(cv, x - 15, y, [(10, 3), (13, 6), (14, 0)])
            a = x + 1
            ring = {(a + i, y + 2 + j) for i in range(6) for j in range(6)} - {(a + i, y + 2 + j) for i in range(1, 5) for j in range(1, 5)} \
                - {(a, y + 2), (a + 5, y + 2), (a, y + 7), (a + 5, y + 7)}
            cv.flat(ring | {(a - 1, y + 4), (a - 2, y + 4), (a - 3, y + 4)}, "red:1")


class Flop(Seal):
    """Ribbon seal champion: bold white ribbons, race goggles, gold medal."""
    BAND = "white:2"

    def torso(self, cv, d, x, y, body):
        if d == "down":
            cv.flat({q for q in body if q[1] in (y + 2, y + 3)}, self.BAND)
            cv.flat({q for q in body if q[1] in (self.g - 3, self.g - 2)}, self.BAND)
        elif d == "up":
            cv.flat({q for q in body if q[1] in (y + 2, y + 3) or q[1] in (self.g - 4, self.g - 3)}, self.BAND)
        else:
            cv.flat({q for q in body if 0 <= q[1] - y - 3 + (q[0] - x - 18) * .3 < 2 or 0 <= (q[0] - 8 - x) + (q[1] - self.g) * .4 < 2.4}, self.BAND)

    def flipper(self, cv, x, y, name, table, out):
        h = super().flipper(cv, x, y, name, table, out)
        mx, my = (x + h[0]) // 2, (y + h[1]) // 2
        cv.flat(ell(mx, my, 2, 2) & {q for q in cv.px if cv.own.get(q)}, self.BAND)
        return h

    def trim(self, cv, d, x, y, p):
        cv.part(spans(x, y + 1, [16, 16]) if d != "side" else rows(y + 1, [(-7, 3), (-7, 3)], x), "orange")
        if d == "down":
            m = cv.part(spans(x, y - 1, [12, 14, 14, 12]) - {(x - 1, y + 2), (x, y + 2)}, "orange")
            cv.flat(spans(x, y, [12, 12]) - spans(x, y, [2, 2]), "water:3", clip=m)
            cv.flat({(x - 5, y), (x + 2, y), (x - 4, y)}, WHITE)
        elif d == "side":
            cv.part(rows(y - 1, [(3, 7), (3, 8), (4, 8), (5, 8)], x), "orange")
            cv.flat(rows(y, [(5, 7), (6, 8)], x), "water:3")
        n = self.an.get("neck")
        if n and d != "up":
            k = 0 if d == "down" else 6
            nx, ny = n[0] + k, n[1]
            cv.flat({(nx - 4, ny), (nx - 3, ny + 1), (nx - 2, ny + 2), (nx + 3, ny), (nx + 2, ny + 1), (nx + 1, ny + 2)}, "red:2")
            cv.part(spans(nx, ny + 3, [2, 4, 4, 2]), GOLD)


class Bristle(Seal):
    """Bearded seal lighthouse keeper: yellow oilskins and a waterfall of whiskers."""
    OIL = "yellow:0 yellow:1 yellow:1.6 yellow:2 yellow:3"

    def muzzle(self, cv, x, y, p):
        cv.part(spans(x, y - 1, [6, 10, 12, 10]), self.belly, sep=False, light=-.6, dark=.8)
        if p.mouth:
            cv.flat(spans(x, y + 2, [4, 4]), "red:0")
        cv.flat(spans(x, y - 1, [4, 2]), "ink:0")
        w = "white:3"
        for s in (-1, 1):
            m = lambda pts: {(x + a if s > 0 else x - 1 - a, y + b) for a, b in pts}  # noqa: E731
            cv.part(m({(1, 1), (2, 1), (3, 1), (4, 1), (2, 2), (3, 2), (4, 2), (5, 2), (4, 3), (5, 3), (6, 3), (5, 4), (6, 4), (6, 5), (3, 3), (4, 4), (4, 5), (5, 5), (5, 6),
                       (2, 3), (3, 4)}), WHT)
            cv.flat(m({(3, 3), (4, 4), (4, 5), (5, 3)}), "white:0")
            cv.flat(m({(6, 6)}), w)

    def face_front(self, cv, x, y, p):
        super().face_front(cv, x, y, p)
        brows(cv, "down", x, y + 2, "white:2", -1)

    def face_side(self, cv, x, y, p):
        super().face_side(cv, x, y, p)
        brows(cv, "side", x + 17, y + 2, "white:2")
        cv.part(rows(y + 7, [(20, 24), (19, 25), (18, 23), (18, 22), (18, 21), (19, 21), (19, 20)], x), WHT)
        cv.flat({(x + 21, y + 9), (x + 20, y + 10), (x + 20, y + 11), (x + 22, y + 9)}, "white:0")

    def torso(self, cv, d, x, y, body):
        if d == "side":
            m = cv.part({q for q in body if q[0] > 6 + x and q[1] < self.g - 1}, self.OIL)
            cv.flat({(x + 22, y + j) for j in (4, 7, 10)}, "wood:1", clip=m)
            return
        m = cv.part({q for q in body if q[1] < self.g - 1}, self.OIL)
        if d == "down":
            cv.flat({(x, y + j) for j in range(3, 14)}, "yellow:0", clip=m)
            cv.flat({(x - 2, y + j) for j in (7, 10)}, "wood:1", clip=m)

    def trim(self, cv, d, x, y, p):
        s = 1 if d == "side" else 0
        cv.part(rows(y, [(-10, 7), (-12, 9), (-13, -6)], x) if s else spans(x, y, [18, 22]) | (spans(x, y + 2, [18, 14]) if d == "up" else set()), self.OIL)
        cv.part(spans(x, y - 5, [6, 10, 14, 14, 16]), self.OIL)
        cv.flat(spans(x, y - 1, [16]), "yellow:0")


class Selkie(Seal):
    """Harbour seal storyteller: midnight shawl, moon at the throat."""
    outfit = ("star_cloak",)

    def face_front(self, cv, x, y, p):
        super().face_front(cv, x, y, p)
        speckle(cv, set(cv.px), [(x - 3, y + 1), (x + 2, y + 2), (x - 1, y + 3), (x - 6, y + 2)], "ice:0", False)
        if p.eye == "open":
            lashes(cv, "down", x, y + 4)

    def face_side(self, cv, x, y, p):
        super().face_side(cv, x, y, p)
        speckle(cv, set(cv.px), [(x + 13, y + 2), (x + 11, y + 5), (x + 15, y + 5), (x + 12, y + 8)], "ice:0", False)

    def torso(self, cv, d, x, y, body):
        pts = {"down": [(-8, 8), (7, 9), (-8, 5), (7, 5)], "up": [], "side": [(10, 5), (6, 9), (3, 11), (9, 12), (13, 9)]}[d]
        speckle(cv, body, [(x + a, y + b) for a, b in pts], "ice:0")

    def trim(self, cv, d, x, y, p):
        n = self.an.get("neck")
        night = "ink:0 purple:0 purple:0.6 purple:1 purple:1.5"
        if d == "up":
            cv.part(spans(x, y - 1, [8, 12, 16, 18, 18, 20, 20, 20, 20, 20, 18, 16]), night)
            cv.flat({(x - 5, y + 3), (x + 4, y + 2), (x - 1, y + 6), (x + 6, y + 7)}, "yellow:3")
        elif d == "down":
            m = spans(x, y - 1, [10, 14, 18, 18, 20, 20, 20, 20, 20, 20, 20]) - spans(x, y + 1, [12, 16, 16, 18, 18, 18, 18, 18, 18])
            cv.part(m, night)
            cv.flat({(x - 5, y), (x + 3, y - 1), (x + 7, y + 1)}, "yellow:3")
        else:
            cv.part(rows(y - 1, [(-3, 3), (-6, 5), (-8, 5), (-9, 2), (-9, 0), (-9, -1), (-9, -2), (-9, -2), (-9, -2), (-9, -2), (-8, -1)], x), night)
            cv.flat({(x - 5, y + 1), (x + 1, y), (x - 6, y + 5)}, "yellow:3")
        if n and d != "up":
            k = 0 if d == "down" else 6
            nx, ny = n[0] + k, n[1]
            cv.part(rows(ny, [(-1, 1), (-2, 0), (-2, 0), (-2, 1), (-1, 2)], nx), GOLD)


# -------------------------------------------------------------------------------------- hyraxes
class Dassington(Hyrax):
    """Professor: tweed waistcoat, bow tie, spectacles, distinguished eyebrows."""
    outfit = ("bow_tie",)
    TWEED = "wood:0 forest:1 forest:2 forest:2.5 forest:3"

    def torso(self, cv, d, x, y, body):
        if d == "down":
            m = cv.part({q for q in body if abs(q[0] + .5 - x) > max(0, 4 - (q[1] - y)) and q[1] < self.g - 1}, self.TWEED)
            cv.flat({(x, y + j) for j in range(4, 9)}, "wood:0", clip=m)
            cv.flat({(x - 2, y + 5), (x - 2, y + 7)}, "yellow:2", clip=m)
            cv.flat({(x + 3 + i, y + 6 + (1 if 0 < i < 3 else 0)) for i in range(4)}, "yellow:2", clip=m)
        elif d == "up":
            cv.part({q for q in body if q[1] < self.g - 1}, self.TWEED)
        else:
            m = cv.part({q for q in body if q[0] > 8 + x and q[1] < self.g - 1}, self.TWEED)
            cv.flat({(x + 20, y + 5), (x + 20, y + 7)}, "yellow:2", clip=m)

    def trim(self, cv, d, x, y, p):
        ex = x if d == "down" else x + 3
        glasses(cv, d, ex, y + 4, "yellow:1")
        brows(cv, d, ex if d == "down" else ex - 1, y + 2, "white:2", 1 if d == "down" else 0)


class Nibbles(Hyrax):
    """Shopkeeper: green eyeshade, striped apron, pencil at the ready."""

    def torso(self, cv, d, x, y, body):
        if d == "down":
            m = cv.part(spans(x, y + 1, [8, 10, 12, 14, 14, 14, 14, 12, 10]) & body, WHT)
            cv.flat({q for q in m if (q[0] - x) % 4 in (0, 1)}, "grass:2")
            cv.part(spans(x, y + 5, [8, 8, 8]), "grass", clip=m)
        elif d == "up":
            cv.flat({q for q in body if q[1] in (y + 6,)}, "white:2")
            cv.part(rows(y + 5, [(-3, -1), (-4, -1), (-3, -1)], x) | rows(y + 5, [(1, 3), (1, 4), (1, 3)], x), WHT)
        else:
            m = cv.part({q for q in body if q[0] > 16 + x and q[1] < self.g - 1}, WHT)
            cv.flat({q for q in m if (q[0] - x) % 4 in (0, 1)}, "grass:2")
            cv.flat({q for q in body if q[1] == y + 6 and q[0] <= 16 + x}, "white:2")

    def trim(self, cv, d, x, y, p):
        if d == "side":
            cv.part(rows(y, [(-7, 5), (-7, 5)], x), "wood")
            cv.part(rows(y + 1, [(4, 11), (6, 12)], x), "grass")
            cv.flat(limb([(x - 5, y + 2), (x + 1, y + 1)], .5), "orange:2")
            return
        cv.part(spans(x, y, [14, 16]), "wood")
        if d == "down":
            cv.part(spans(x, y + 1, [14, 16, 14]), "grass")
            cv.thin({(x + 7, y - 3), (x + 7, y - 2), (x + 8, y - 1), (x + 8, y), (x + 9, y + 1), (x + 9, y + 2)}, "orange:2")
            cv.thin({(x + 7, y - 4)}, "red:2")


class Boulder(Hyrax):
    """The big one. Miner's helmet, dusty bandana, says "mm"."""
    size, sink = 48, 9
    top, sh, ex = 0, 11, 9.5
    HEAD = [8, 14, 18, 20, 20, 22, 22, 22, 22, 22, 20, 18, 14]
    BODY = [18, 22, 24, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 26, 24, 20]
    HSIDE = [(10, 18), (8, 20), (7, 21), (6, 22), (5, 23), (5, 24), (5, 25), (5, 26), (5, 26), (5, 26), (6, 26), (7, 25), (10, 22)]
    SBODY = [(6, 19), (3, 21), (1, 22), (0, 23), (-1, 24), (-2, 24), (-3, 25), (-3, 25), (-3, 25), (-3, 25), (-3, 25), (-3, 25), (-2, 24), (-2, 24),
             (-1, 23), (2, 21)]

    def tuft(self, cv, x, y): pass

    def trim(self, cv, d, x, y, p):
        s = 1 if d == "side" else 0
        cv.part(spans(x + s, y + 1, [22, 22]), "orange")
        cv.part(spans(x, y - 6, [8, 12, 16, 18, 18, 20, 20]), "orange")
        cv.part(spans(x, y - 7, [2] * 6), "orange:0 orange:2 orange:3 orange:3 yellow:3")
        if d != "up":
            k = 8 if s else 0
            cv.part(spans(x + k, y - 3, [4, 6, 6, 4]), "stone")
            cv.flat(spans(x + k, y - 2, [4, 4]), "yellow:3")
            cv.dot(x + k - 1, y - 2, WHITE)
        n = self.an.get("neck")
        if n:
            wear.blue_bandana(cv, n[0], n[1] + 1, d)


class Clementine(Hyrax):
    """Tree hyrax botanist: shaggy, soft-spoken, flowers wherever they land."""
    outfit = ("leaf_cape", "flower_crown")

    def tuft(self, cv, x, y):
        for s in (-1, 1):
            cv.part({(x + s * 9 - (s < 0), y + 8), (x + s * 10 - (s < 0), y + 9), (x + s * 9 - (s < 0), y + 9)}, self.fur, sep=False, light=9)


class Twitch(Hyrax):
    """Bug-mad pup: antennae headband, one plaster, too much energy."""
    top, sh = 12, 6
    sink = 3
    HEAD = [6, 10, 14, 16, 16, 18, 18, 18, 18, 16, 12]
    HSIDE = Hyrax.HSIDE[:9] + [(9, 26), (12, 23)]
    BODY = [12, 14, 16, 16, 16, 16, 14, 12]
    SBODY = [(9, 19), (8, 20), (7, 21), (6, 21), (6, 21), (6, 21), (7, 21), (8, 19)]

    def trim(self, cv, d, x, y, p):
        cv.part(spans(x, y, [12, 14]) if d != "side" else rows(y, [(-6, 5), (-7, 6)], x), "yellow")
        for s in (-1, 1):
            bx = x + s * 4 - (s < 0) if d != "side" else x + s * 3
            cv.thin({(bx, y - 1), (bx, y - 2), (bx + s, y - 3), (bx + s, y - 4), (bx + s * 2, y - 5)}, "wood:0")
            cv.part(rows(y - 7, [(bx + s * 2, bx + s * 2 + 1)] * 2), "yellow")
        n = self.an.get("neck")
        if n and d != "up":     # a jar with a firefly
            k = 0 if d == "down" else 3
            jx, jy = n[0] + k, n[1] + 3
            cv.part(spans(jx, jy, [4, 6, 6, 6]), "ice")
            cv.flat({(jx - 1, jy + 2), (jx, jy + 2)}, "yellow:2")
            cv.flat(spans(jx, jy - 1, [4]), "wood:2", own="wood")


class Granny(Hyrax):
    """Granny Kopje: silver bun, half-moon glasses, knitted shawl, always a ball of wool."""
    WOOL = "pink"

    def tuft(self, cv, x, y):
        cv.part(ell(x - .5, y - 3, 3.8, 3.4), "stone:0 stone:2 stone:3 stone:4 white:3")
        cv.thin({(x - 6, y - 7), (x - 5, y - 6), (x - 4, y - 5), (x + 3, y - 2), (x + 4, y - 1)}, "red:2")

    def trim(self, cv, d, x, y, p):
        n = self.an.get("neck")
        if n:
            nx, ny = n
            w = self.WOOL
            if d == "side":
                m = cv.part(rows(ny - 1, [(-6, 6), (-8, 7), (-10, 7), (-11, 6), (-11, 4), (-10, 2)], nx), w)
            else:
                m = cv.part(spans(nx, ny - 1, [14, 18, 20, 22, 20, 14]) - (spans(nx, ny + 2, [2, 6, 10]) if d == "down" else set()), w)
            cv.flat({q for q in m if (q[0] + q[1] * 2) % 4 == 0}, "pink:3")
            if d != "up":
                k = 6 if d == "side" else 0
                cv.part(spans(nx + k, ny, [2, 2]), GOLD)
                if p.kind in ("idle", "sit"):
                    kx, ky = nx + (7 if d == "side" else 0), ny + 6
                    cv.thin(limb([(kx - 6, ky - 3), (kx + 1, ky)], .4) | limb([(kx + 5, ky - 3), (kx - 2, ky)], .4), "stone:4")
                    cv.part(ell(kx - .5, ky + .5, 2.4, 2.2), "teal")
        glasses(cv, d, x if d == "down" else x + 3, y + 4, "red:1")


class Yowl(Hyrax):
    """Maestro: explosive mane, tailcoat, one volume."""
    COAT = wear.BLACK

    def tuft(self, cv, x, y):
        mane = "stone:0 stone:3 stone:4 white:2 white:3"
        cv.part(spans(x, y - 5, [8, 14, 16, 18, 18, 18, 18, 18, 18]), mane)
        for a, b, r in ((-8, 0, 2.6), (-6, -4, 2.6), (-1, -6, 2.8), (5, -4, 2.6), (8, 0, 2.6), (-9, 4, 2)):
            if a == -9:
                for s in (-1, 1):
                    cv.part(ell(x + s * 9 - .5, y + b, r, r), mane)
            else:
                cv.part(ell(x + a - .5, y + b, r, r), mane)

    def torso(self, cv, d, x, y, body):
        if d == "down":
            cv.part({q for q in body if abs(q[0] + .5 - x) > max(1.5, 5 - (q[1] - y) * .5) and q[1] < self.g - 1}, self.COAT)
        elif d == "up":
            m = cv.part({q for q in body if q[1] < self.g - 1}, self.COAT)
            cv.flat({(x, y + j) for j in range(5, 11)} | {(x - 1, y + j) for j in range(7, 11)}, ramp(self.fur)[1], clip=m)
        else:
            cv.part({q for q in body if q[0] < 18 + x and q[1] < self.g - 1}, self.COAT)

    def trim(self, cv, d, x, y, p):
        n = self.an.get("neck")
        if n and d != "up":
            nx, ny = n[0] + (5 if d == "side" else 0), n[1]
            cv.part(rows(ny - 1, [(-4, -3), (-4, -1), (-4, -3)], nx) | rows(ny - 1, [(2, 3), (0, 3), (2, 3)], nx), "red")
        h = self.an.get("hand")
        if h and p.kind != "swim":
            s = 1 if d != "up" else -1
            up = p.arm in ("up", "cheer", "mid", "down")
            cv.thin(limb([(h[0], h[1]), (h[0] + s * 4, h[1] - (6 if up else 1))], .3), WHITE)


class Sunny(Hyrax):
    """Sunbathing coach: shades, sweatband, professional glow."""
    outfit = ("flower_lei",)

    def trim(self, cv, d, x, y, p):
        cv.part(spans(x, y + 1, [16, 16]) if d != "side" else rows(y + 1, [(-6, 6), (-7, 6)], x), "teal", sep=False)
        if d == "down":
            cv.flat(spans(x, y + 4, [16]), "red:1")
            for a in (-8, 2):
                cv.flat(rows(y + 4, [(0, 5), (0, 5), (0, 5), (1, 4)], x + a), INK)
                cv.flat(rows(y + 4, [(0, 5)], x + a), "red:2")
                cv.flat({(x + a + 1, y + 6), (x + a + 2, y + 5)}, "ice:2")
        elif d == "side":
            cv.flat(rows(y + 4, [(2, 7), (2, 7), (2, 7), (3, 6)], x), INK)
            cv.flat(rows(y + 4, [(-3, 7)], x), "red:2")
            cv.flat({(x + 4, y + 5), (x + 3, y + 6)}, "ice:2")


NPCS = {
    "bronwyn": Bronwyn("purple", "pink:0 pink:1 pink:2.5 pink:3 white:3", "teal"),
    "tilly": Tilly("grass", "sand", "orange"),
    "rexford": Rexford("red", "sand", "orange"),
    "stig": Stig("teal", "sand", "orange"),
    "pterry": Pterry("water", "ice", "ice"),
    "ankie": Ankie("orange:0 sand:1 sand:1.5 sand:2 sand:3", "sand", "orange"),
    "veloria": Veloria("pink", "white", "teal"),
    "parker": Parker("jungle:0 jungle:1.5 jungle:2 jungle:2.5 jungle:3", "sand", "red"),
    "saltwick": Saltwick("brown", "brown:0 brown:2 brown:4 sand:2.5 sand:3", "white"),
    "pip": Pip("ink:2 white:0 white:1.6 white:2 white:3", "white", "white"),
    "coralie": Coralie("stone:0 stone:1 stone:2 stone:2.6 stone:3", "stone:0 stone:3 stone:4 white:3 white:3", "white"),
    "moss": Moss("wood:0 brown:1 brown:2 brown:2.6 brown:3", "sand", "white"),
    "nerida": Nerida("basalt:0 stone:0 stone:1 stone:1.6 stone:2", "stone:0 stone:2 stone:3 stone:4 white:3", "white"),
    "flop": Flop("ink:0 basalt:0.4 basalt:1 basalt:1.6 basalt:2", "stone:0 stone:2 stone:3 stone:4 white:3", "white"),
    "bristle": Bristle("wood:0 brown:1.5 brown:2.4 brown:2.8 brown:3.4", "sand:0 sand:1 sand:2 sand:3 white:3", "white"),
    "selkie": Selkie("ice:0 ice:0.6 ice:1.4 ice:2 ice:3", "white", "white"),
    "dassington": Dassington("brown:0 brown:1.5 brown:2.5 brown:3 brown:3.7", "sand", "yellow"),
    "nibbles": Nibbles("wood:1 wood:2 wood:3 wood:3.5 sand:2", "sand:0 sand:2 sand:3 white:2 white:3", "yellow"),
    "boulder": Boulder("basalt:0 brown:1 brown:1.7 brown:2.2 brown:3", "brown:0 brown:2 brown:3 brown:4 sand:3", "yellow"),
    "clementine": Clementine("wood:0 wood:1 wood:1.6 wood:2 wood:3", "sand", "white"),
    "twitch": Twitch("wood:1 orange:1 orange:1.6 orange:2 orange:3", "sand:0 sand:2 sand:3 white:2 white:3", "yellow"),
    "granny": Granny("stone:0 stone:1.4 stone:2 stone:3 stone:4", "white", "yellow"),
    "yowl": Yowl("ink:0 brown:1 brown:1.5 brown:2 brown:3", "sand:0 sand:2 sand:3 white:2 white:3", "yellow"),
    "sunny": Sunny("wood:2 sand:1 sand:1.7 sand:2 sand:3", "sand:0 sand:2.5 sand:3 white:2 white:3", "orange"),
} | deep.NPCS
