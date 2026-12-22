"""The two neighbours under the bay."""
import wear
from folk import ARM_FRONT, Seal
from kit import INK, ell, flipx, limb, mix, ramp, rows, spans

KELP = "forest:0 forest:1 forest:2 forest:3 grass:3"
ROPE = "wood:1 sand:0.6 sand:1.4 sand:2 sand:3"
CORAL = "red:0 red:1 red:2 pink:2 pink:3"


class Marlow(Seal):
    """A mosasaur, large and shy: long jaws, paddles, a tail with a fluke, an apron of kelp and an anemone behind the brow."""
    size, sink, waterline = 48, 11, 25
    top, nb, sh, fs, foot = -3, 13, 11, 1.35, 13
    swim_y = 5
    HEAD = [8, 12, 14, 16, 18, 18, 18, 18, 18, 18, 18, 18, 16, 14, 10]
    BODY = [16, 20, 22, 24, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 26, 24, 20]
    HSIDE = [(11, 17), (9, 19), (8, 21), (7, 22), (6, 22), (6, 24), (6, 28), (6, 32), (6, 34), (7, 35), (8, 35), (9, 34), (11, 31)]

    def spikes(self, cv, pts):
        """The low frill along the spine."""
        for x, y in pts:
            cv.part({(x, y), (x + 1, y), (x, y - 1)}, "orange", sep=False)

    def fluke(self, cv, x, y, s=-1):
        """The tail fin stands upright, as a shark's does. s: the side it points to."""
        cv.part(limb([(x, y), (x + s * 4, y - 6)], 1.9, .8) | limb([(x, y), (x + s * 3, y + 1)], 1.6, .7), "orange")

    def tail_fluke(self, cv, x, y, up=0):
        self.fluke(cv, x - 7, y - 2 - up)

    def side_body(self, x, y, g, hump, tx):
        return limb([(15 + x, y + 9), (17 + x, y + 17), (14 + x, g - 6)], 6.6, 7.6) | \
            limb([(14 + x, g - 7), (5 + tx, g - 5 - hump), (-3 + tx, g - 2)], 7.4, 1.7)

    def anemone(self, cv, x, y):
        cv.part({(x + a, y + b) for a, b in ((-2, 0), (-1, -2), (-1, -1), (-1, 0), (0, -1), (0, 0), (1, -2), (1, -1), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (0, -2))}, "pink")
        cv.flat({(x, y)}, "yellow:2")

    def face_front(self, cv, x, y, p):
        line = mix(ramp(self.fur)[0], INK, .3)
        for s in (-1, 1):
            self.eye(cv, x - 8 if s < 0 else x + 4, y + 4, p, 4, 4)
        if p.mouth:
            cv.flat(spans(x, y + 13, [10, 10, 8]), "red:0")
            cv.flat(spans(x, y + 15, [6]), "pink:2")
        cv.part(spans(x, y + 6, [6, 8, 10, 12, 14, 14, 14]), self.fur, sep=False, light=.2)
        cv.part(spans(x, y + 11, [12, 14] if p.mouth else [14, 14, 12, 8]), self.belly, sep=False, light=-.6, dark=.8)
        cv.flat({(x - 2, y + 7), (x + 1, y + 7)}, line)
        for s in (-1, 1):
            cv.flat({(x - 9 + i if s < 0 else x + 7 + i, y + 9) for i in range(2)}, "pink:2")
        if not p.mouth:
            self.smile(cv, {(x + i, y + 12) for i in range(-3, 3)} | {(x - 4, y + 11), (x + 3, y + 11)}, line)
        cv.flat({(x - 4, y + 13), (x + 3, y + 13)}, "white:3")

    def face_side(self, cv, x, y, p):
        line = mix(ramp(self.fur)[0], INK, .3)
        k = 2 if p.mouth else 0
        if p.mouth:
            cv.flat(rows(y + 10, [(20, 33), (20, 32), (20, 30)], x), "red:0")
            cv.own.update({(x + i, y + j): ramp(self.fur) for i in range(20, 34) for j in (10, 11, 12)})
        cv.part(rows(y + 11 + k, [(12, 33), (14, 30)] if p.mouth else [(14, 34), (15, 31)], x), self.belly, sep=False, light=-.6, dark=.8)
        if not p.mouth:
            cv.flat({(x + i, y + 10) for i in range(20, 34)} | {(x + 19, y + 9)}, line)
        cv.flat({(x + 23, y + 11), (x + 28, y + 11), (x + 32, y + 11)}, "white:3")
        cv.flat({(x + 32, y + 7)}, line)
        self.eye(cv, x + 16, y + 3, p, 4, 4)
        cv.flat({(x + 16, y + 8), (x + 17, y + 8), (x + 18, y + 8)}, "pink:2")
        self.spikes(cv, [(x + 9, y), (x + 6, y + 3)])

    def head_back(self, cv, x, y):
        self.spikes(cv, [(x - 1, y + j) for j in (2, 6, 10)])

    def bands(self, cv, body, pts):
        """Darker bars down the back."""
        cv.flat({(x + a, y + b) for x, y, h in pts for a in (0, 1) for b in range(h)}, mix(*ramp(self.fur)[1:3], .35), clip=body)

    def torso(self, cv, d, x, y, body):
        if d == "side":
            y0 = min(q[1] for q in body)
            self.bands(cv, body, [(x - 1, y0, 9), (x + 4, y0, 9), (x + 9, y0, 8)])
            m = cv.part({q for q in body if q[0] >= x + 17 and q[1] >= y + 5}, KELP)
            cv.flat({(a, y + 8) for a in range(x + 17, x + 26)}, "forest:1", clip=m)
            return
        if d == "up":
            self.bands(cv, body, [(x - 9, y + 5, 7), (x + 8, y + 5, 7), (x - 6, y + 9, 7), (x + 5, y + 9, 7)])
            cv.flat({(x + i, y + 6) for i in range(-15, 15)}, "forest:1", clip=body)
            self.spikes(cv, [(x - 1, y + j) for j in (4, 8, 12)])
            return
        cv.part(limb([(x - 7, y), (x - 6, y + 6)], .7) | limb([(x + 6, y), (x + 5, y + 6)], .7), KELP, clip=body)
        m = cv.part(spans(x, y + 5, [16, 18, 18, 18, 18, 18, 18, 18, 16, 14, 10]), KELP, clip=body)
        cv.part(spans(x, y + 9, [8, 8, 8, 6]), "forest:0 forest:0.6 forest:1.2 forest:2 forest:3", clip=m)
        cv.part({(x + 1, y + 6), (x + 1, y + 7), (x + 1, y + 8), (x + 2, y + 6), (x + 2, y + 7)}, "stone", clip=body)   # a trowel
        cv.part(limb([(x + 1, y + 9), (x + 1, y + 10)], .5), "wood", clip=m)

    def trim(self, cv, d, x, y, p):
        if d == "down":
            self.anemone(cv, x + 7, y + 2)
        elif d == "side":
            self.anemone(cv, x - 3, y + 4)
        else:
            self.anemone(cv, x - 7, y + 2)

    def sleep(self, cv, d, p):
        g = self.g
        if d == "side":
            self.fluke(cv, 33, g - 2, 1)
            body = {q for q in flipx(limb([(9, g - 7), (20, g - 6), (34, g - 1)], 7.6, 1.8)) if q[1] <= g}
            cv.part(body, self.fur)
            self.bands(cv, body, [(4, g - 14, 8), (9, g - 14, 8), (-1, g - 13, 8)])
            hy = g + 1 - len(self.HSIDE)
            cv.part(rows(hy, self.HSIDE, 2), self.fur)
            self.face_side(cv, 2, hy, p)
            self.flipper(cv, 13, g - 7, "down", ARM_FRONT, -1)
            self.an.update(head=[17, hy])
            return
        self.fluke(cv, 33, g - 2, 1)
        body = {q for q in limb([(9, g - 7), (20, g - 6), (33, g - 1)], 7.6, 1.8) if q[1] <= g}
        cv.part(body, self.fur)
        self.bands(cv, body, [(20, g - 13, 8), (25, g - 11, 8)])
        hx, hy = 7, g + 1 - len(self.HEAD)
        if d == "down":
            self.flipper(cv, 19, g - 7, "down", ARM_FRONT, 1)
        cv.part(spans(hx, hy, self.HEAD), self.fur)
        if d == "down":
            self.face_front(cv, hx, hy, p)
        else:
            self.head_back(cv, hx, hy)
        self.an.update(head=[hx, hy])


class Dulse(Seal):
    """Weddell seal, round and old: bobble hat, freckled coat, and the bell rope worn as a scarf."""
    HEAD = [8, 12, 14, 16, 18, 18, 20, 20, 20, 18, 16]
    BODY = [18, 20, 22, 24, 24, 26, 26, 26, 26, 26, 24, 20]
    HSIDE = [(12, 19), (10, 21), (8, 22), (7, 23), (7, 23), (6, 24), (6, 25), (6, 25), (6, 25), (7, 25), (9, 23)]
    sh, fs = 9, .9
    top = 7

    def freckles(self, cv, pts, clip):
        cv.flat({(x + a, y + b) for x, y in pts for a, b in ((0, 0), (1, 0))}, ramp(self.fur)[4], clip=clip)

    def side_body(self, x, y, g, hump, tx):
        return limb([(16 + x, y + 8), (17 + x, y + 13), (14 + x, g - 6)], 6.4, 7.2) | \
            limb([(14 + x, g - 6), (8 + tx, g - 5 - hump), (3 + tx, g - 1)], 7, 1.7)

    def brows(self, cv, pts):
        cv.flat(set(pts), "white:2")

    def face_front(self, cv, x, y, p):
        super().face_front(cv, x, y, p)
        self.brows(cv, [(x - 6, y + 2), (x - 5, y + 1), (x + 5, y + 2), (x + 4, y + 1), (x - 7, y + 2), (x + 6, y + 2)])
        cv.flat({(x - 9, y + 5), (x - 10, y + 7), (x + 8, y + 5), (x + 9, y + 7)}, ramp(self.fur)[4])

    def face_side(self, cv, x, y, p):
        super().face_side(cv, x, y, p)
        self.brows(cv, [(x + 18, y + 2), (x + 19, y + 1), (x + 20, y + 2)])
        self.freckles(cv, [(x + 9, y + 5), (x + 12, y + 8), (x + 8, y + 8)], None)

    def head_back(self, cv, x, y):
        self.freckles(cv, [(x - 7, y + 5), (x - 2, y + 7), (x + 4, y + 5), (x + 1, y + 9), (x + 7, y + 8), (x - 6, y + 9)], None)

    def torso(self, cv, d, x, y, body):
        if d == "down":
            self.freckles(cv, [(x - 11, y + 6), (x - 10, y + 9), (x + 9, y + 6), (x + 8, y + 9)], body)
            return
        if d == "up":
            self.freckles(cv, [(x - 8, y + 4), (x - 3, y + 6), (x + 5, y + 4), (x + 1, y + 9), (x - 9, y + 8), (x + 8, y + 8), (x - 4, y + 10)], body)
            return
        self.freckles(cv, [(x + 8, y + 5), (x + 5, y + 8), (x + 11, y + 8), (x + 13, y + 4), (x + 2, y + 10)], body)

    def bell(self, cv, x, y):
        cv.part(rows(y, [(-1, 0), (-2, 1), (-2, 1), (-3, 2)], x), "yellow")
        cv.flat({(x - 1, y + 4), (x, y + 4)}, INK)

    def trim(self, cv, d, x, y, p):
        nk = self.an.get("neck")
        if nk and p.kind != "swim":
            a, b = nk
            if d == "side":
                m = cv.part(rows(b - 1, [(-7, 6), (-7, 7), (-5, 5)], a), ROPE)
                cv.flat({(a + i, b + (i // 2) % 2) for i in range(-6, 7, 3)}, "wood:2", clip=m)
                self.bell(cv, a + 5, b + 2)
            else:
                m = cv.part(spans(a, b - 1, [18, 20, 16]), ROPE)
                cv.flat({(a + i, b + (i // 3) % 2) for i in range(-9, 10, 3)}, "wood:2", clip=m)
                if d == "down":
                    self.bell(cv, a, b + 2)
        cv.part(spans(x, y - 3, [6, 10, 14, 16]), CORAL)
        for i in (-5, -2, 1, 4):
            cv.flat({(x + i, y - 1), (x + i, y)}, "red:1")
        cv.part(spans(x, y + 1, [18, 16]), wear.WHT)
        cv.part(ell(x - .5, y - 4.5, 2, 1.8), wear.WHT)


NPCS = {
    "marlow": Marlow("teal:0 teal:0.7 teal:1.3 teal:2 teal:3", "sand:0 sand:2 sand:3 white:2 white:3", "orange"),
    "dulse": Dulse("ink:0 basalt:1 stone:0.6 stone:1.2 stone:2.6", "stone:0 stone:2 stone:3 stone:4 white:3", "white"),
}
