"""The Cloister: what seven years of spring have put under Fern Vale. Dew, a fig, a mushroom, a beetle and the lawn."""
import math

from foes import INK, WHITE, Foe, col, dashes, ell, eye, limb, ramp, rows, turn, zed
from kit import bbox, move, poly

DEW = "water:0.6 water:1.6 water:2.4 water:3.2 ice:3"
LEAF = "jungle:0 jungle:1 grass:2 grass:3 grass:4"
DEEP = "jungle:0 jungle:1 jungle:2 jungle:3 grass:3"
FIG = "purple:0 pink:0 pink:0.7 pink:1.2 pink:2.2"
CAP = "orange:0 orange:0.5 orange:1.2 orange:2 orange:3"
HOT = "red:0 red:1 red:2 red:2.6 red:3"
STALK = "wood:1 sand:1 sand:2 sand:3 white:3"
BARK = "brown:0 wood:0.6 wood:1.3 wood:2.1 wood:3.2"
SHELL = "jungle:0 teal:0.4 teal:1 teal:1.8 teal:2.8"
LEGS = "ink:0 ink:0.7 basalt:1.2 basalt:2 basalt:3"
HORN = "wood:0 wood:1.5 sand:0.5 sand:1.4 sand:3"
EARTH = "brown:0 brown:1 brown:1.6 brown:2.3 brown:3"
GRASS = "jungle:0 grass:1 grass:2 grass:3 grass:4"


def petal(a, b, r):
    """A leaf from a to b, widest in the middle."""
    mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    return limb([a, (mx, my)], .5, r) | limb([(mx, my), b], r, .4)


def leaf(cv, a, b, r=1.8, tones=LEAF, rib="grass:0"):
    cv.part(petal(a, b, r), tones)
    if r > 1.5:
        q = (a[0] + (b[0] - a[0]) * .7, a[1] + (b[1] - a[1]) * .7)
        cv.thin(limb([a, q], .2), rib)


def drift(cv, pts, tones=LEAF):
    """Loose leaves and sparks: how everything here ends."""
    for i, (x, y) in enumerate(pts):
        if i % 3 == 2:
            cv.thin({(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)}, "yellow:3")
            cv.dot(x, y, "white:3")
        else:
            d = 3 if i % 2 else -3
            leaf(cv, (x - d, y - 1), (x + d, y + 1), 1.2, tones)


class Dewlap(Foe):
    """A drop of dew that got as big as a cushion. Wears a fern leaf."""
    k, frond = 1, 12

    def drop(self, cv, x, floor, w, h, look="open", lean=0, top=0, mouth=None, blush=True, dx=2, tip=None):
        """w: half the width; lean moves the top sideways; top: how far the leaf leans."""
        m = set()
        for j in range(round(h)):
            t = (j + .5) / h
            half = w * (1 - t ** 2.3) ** .5 if j else w - 1.5
            s = lean * t * t
            m |= {(i, floor - 1 - j) for i in range(round(x + s - half), round(x + s + half) + 1)}
        box = bbox(m)
        cv.part(m, DEW, box=box)
        x0, y0, x1, y1 = box
        cv.flat({(i, j) for i, j in ell(x + w * .3, floor - h * .18, w * .58, h * .2)} & m, "water:3.6")                # light come through to the far side
        cv.flat({p for p in ell(x + lean * .6 - w * .42, floor - h * .74, max(1.2, w * .22), max(.8, h * .1))} & m, "white:3")
        cv.flat({(round(x - w * .68 + lean * .3), round(floor - h * .5))} & m, "white:3")
        r = (round(x + lean), y0 + 1)
        end = tip or turn([(r[0] + 2, r[1] - self.frond)], top, r)[0]
        cv.thin(limb([(r[0], r[1] + 1), r], .4), "grass:0")
        leaf(cv, r, end, 2.9 * self.k ** .5)
        small = self.k < 1
        ex, ey = round(x + min(dx, w * .25) + lean * .3), round(floor - h * .5)
        if look == "up":            # too flat for a face: the eyes look out of the top
            for q in (ex - 5, ex + 3) if not small else (ex - 4, ex + 2):
                cv.part(ell(q + .5, y0 - .5, 2.6, 2.6), DEW)
                eye(cv, q, y0 - 2)
            look, blush = None, False
        d = (-3, 3) if not small else (-2, 2)
        for q in d:
            eye(cv, ex + q, ey - 1, look)
        say = {"o": ((0, 3), (1, 3), (0, 4), (1, 4)), "smile": ((-1, 2), (0, 3), (1, 3), (2, 2)), "grit": ((-1, 3), (0, 3), (1, 3), (2, 3))}.get(mouth, ())
        if small:
            say = ((0, 3), (1, 3)) if say else ()
        cv.flat({(ex + a, ey + b) for a, b in say} & m, "water:0")
        if blush:
            o = 2 if not small else 1
            cv.flat({(ex + a, ey + 3 - small) for a in (d[0] - o, d[0] - 1, d[1] + 2, d[1] + 1 + o)} & m, "pink:2")

    def beads(self, cv, pts):
        for x, y, r in pts:
            cv.part(ell(x, y, r, r), DEW)
            if r > 1:
                cv.dot(round(x - r * .4), round(y - r * .4), "white:3")

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        k = self.k
        s = lambda *v: [q * k for q in v]      # noqa: E731
        if pose == "idle":
            w, h = s(8.5 + f * .7, 13.5 - f)
            self.drop(cv, X, Y, w, h, top=f * 8 - 4, mouth="smile")
        elif pose == "move":
            lift, w, h, lean, top = ((0, 10, 10, 0, 12), (3, 7.5, 15, 2, -14), (6, 8, 13.5, 2, -8), (1, 8, 14, 0, 26))[f]
            self.drop(cv, X, Y - round(lift * k), w * k, h * k, lean=lean * k, top=top, mouth="smile")
        elif pose == "wind":        # a pancake, wider and wider, and the leaf straight up
            w, h = ((10, 9.5), (12, 7.5), (14, 6.5), (15, 6))[f]
            wob = (0, 0, 1, -1)[f]
            self.drop(cv, X + wob, Y, w * k, max(5, h * k), "cross" if f == 0 else "up", top=0, mouth=None, blush=False)
            if f > 1:
                dashes(cv, (round(X - 15 * k) - 5, Y - 2, 3), (round(X + 15 * k) + 3, Y - 2, 3))
        elif pose == "act":
            if f == 0:
                self.drop(cv, X + 2, Y - round(9 * k), 6.5 * k, 16 * k, "wide", lean=5 * k, top=-50, mouth="o")
                self.beads(cv, [(X - 8 * k, Y - 5 * k, 1.4), (X - 11 * k, Y - 9 * k, 1)])
            else:
                self.drop(cv, X, Y, 12 * k, 7 * k + 1, "squeezed", top=30, blush=False)
                q = [(-15, 5, 1.8), (-11, 12, 1.4), (-4, 16, 1.1), (13, 12, 1.5), (16, 5, 1.8), (7, 17, 1.1)]
                self.beads(cv, [(X + a * k, Y - b * k, max(1, r * k)) for a, b, r in q])
        elif pose == "rest":
            self.drop(cv, X, Y, (11 + f * .8) * k, (9 - f) * k, "shut", top=75, mouth="o", blush=False)
        elif pose == "dizzy":
            self.drop(cv, X, Y, 9 * k, 12 * k, "dizzy", lean=(-4, 4)[f] * k, top=(-40, 40)[f], mouth="o", blush=False)
        elif pose == "doze":
            self.drop(cv, X, Y, (9.5 + f * .6) * k, (10 - f) * k, "shut", top=60 + f * 6)
            zed(cv, X + round(9 * k), Y - round(15 * k) - f * 2)
        elif pose == "gone":
            self.part_ways(cv, f)

    def part_ways(self, cv, f):
        X, Y = self.foot
        if f == 0:
            self.drop(cv, X, Y, 12, 9, "glad", top=0, blush=False)
        elif f == 1:
            for s in (-5, 5):
                self.drop(cv, X + s, Y, 6, 9, "glad", lean=s * .5, top=s * 8, blush=False, dx=0, tip=(X + s * 1.6, Y - 15))
        else:
            self.beads(cv, [(X, Y - 3, 1.6), (X - 3, Y - 7 - f, 1.1), (X + 4, Y - 8 - f, 1)])
            if f == 2:
                drift(cv, [(X, Y - 13)])


class Dewlet(Dewlap):
    """Half of one, and twice as quick."""
    k, frond = .62, 8

    def part_ways(self, cv, f):
        X, Y = self.foot
        if f == 0:
            self.drop(cv, X, Y, 7, 5, "glad", blush=False)
        elif f == 1:
            self.beads(cv, [(X - 5, Y - 3, 2), (X + 5, Y - 3, 2), (X, Y - 6, 2.3)])
            drift(cv, [(X, Y - 11)])
        else:
            r = 1.6 if f == 2 else 1
            self.beads(cv, [(X - 7 - f, Y - 4 - f, r), (X + 7 + f, Y - 4 - f, r), (X, Y - 9 - f * 2, r)])


class Figbat(Foe):
    """A fruit bat. That is to say, a fruit."""
    foot = (40, 50)
    size = (80, 60)

    def wing(self, cv, root, a, s, size=1.0, tones=DEEP):
        """A fig leaf: three long lobes and two short ones. a: degrees up from level, s: which side."""
        pts = [(0, -1.5), (4, -4), (7, -8.5), (9.5, -5.5), (14.5, -5.5), (12, -1.5), (14, 3), (9, 2.6), (7, 6), (4.6, 2.6), (0, 1.8)]
        p = [(x * size, y * size) for x, y in pts]
        p = [(root[0] + s * x, root[1] + y) for x, y in turn(p, -a)]
        m = poly(p) | limb([p[0], p[-1]], .8)
        cv.part(m, tones)
        c = lambda q: turn([(q[0] * size, q[1] * size)], -a)[0]     # noqa: E731
        for q in ((6.8, -6), (12, -4), (11.5, 1.6), (6.6, 4)):
            e = c(q)
            cv.thin(limb([(root[0] + s * 2, root[1]), (root[0] + s * e[0], root[1] + e[1])], .2) & m, "jungle:1")

    def fig(self, cv, x, y, look="open", w=6.5, h=7.5, mouth="fangs", tone=FIG, cheeks=0, shut_up=False, tilt=0):
        """(x, y): the middle of the fat part."""
        m = ell(x, y, w, h * .82)
        neck = limb([(x, y - h * .4), (x + tilt, y - h * 1.25)], w * .62, 1.5)
        m |= neck
        box = bbox(m)
        cv.part(m, tone, box=box)
        for s in (-1, 1) if cheeks else ():
            q = ell(x + s * (w * .5 + cheeks * .62), y + 2.5, cheeks, cheeks * .92)
            cv.part(q, tone)
            cv.flat({p for p in ell(x + s * (w * .5 + cheeks * .62) - cheeks * .4, y + 2.5 - cheeks * .45, cheeks * .22, cheeks * .16)} & q, "pink:3")
            m |= q
        hx, hy = round(x + tilt), round(y - h * 1.25)
        for k in (-3, 0, 3):           # the green going down into the purple
            cv.flat(limb([(hx, hy), (hx + k * .8, hy + 4 - abs(k) * .3)], .5) & m, "grass:2")
        cv.part(limb([(hx, hy), (hx + 1, hy - 3)], 1, .8), LEAF)
        if shut_up:
            return m
        for s in (-1, 1):
            leaf(cv, (hx + s * 1.5, hy + 1.5), (hx + s * 5.5, hy - 3.5), 1.5)
        ex, ey = round(x), round(y - 2)
        eye(cv, ex - 3, ey, look)
        eye(cv, ex + 2, ey, look)
        if mouth == "fangs":
            cv.flat({(ex - 2, ey + 4), (ex - 1, ey + 5), (ex, ey + 5), (ex + 1, ey + 4)}, "purple:0")
            cv.flat({(ex - 2, ey + 5), (ex + 1, ey + 5)}, WHITE)
        elif mouth == "o":
            cv.flat(ell(ex - .5, ey + 5, 1.6, 1.8), "purple:0")
            cv.dot(ex - 1, ey + 6, "red:2")
        elif mouth == "spit":
            cv.flat(ell(ex + 3, ey + 4, 2.4, 2.4), "pink:3")
            cv.flat(ell(ex + 3.4, ey + 4, 1.5, 1.5), "purple:0")
        elif mouth == "tight":
            cv.flat({(ex - 1, ey + 5), (ex, ey + 5), (ex - 1, ey + 4), (ex, ey + 4)}, "purple:0")
        return m

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        y = Y - 19
        if pose in ("idle", "move"):
            a, b = ((20, 0), (-18, 1))[f] if pose == "idle" else ((38, 1), (8, 0), (-30, -1), (-4, 0))[f]
            for s in (-1, 1):
                self.wing(cv, (X + s * 4, y + b - 1), a, s)
            self.fig(cv, X, y + b)
        elif pose == "wind":        # cheeks full of seeds, and pinker all the time
            w, ch, tone = ((6.5, 3, FIG), (6.8, 4.4, "purple:0 pink:0.4 pink:1 pink:1.6 pink:2.6"), (7.1, 5.8, "pink:0 pink:0.8 pink:1.5 pink:2 pink:3"), (7.4, 7, "pink:0 pink:1 pink:2 pink:2.6 pink:3"))[f]
            for s in (-1, 1):
                self.wing(cv, (X + s * 5, y - 3), (50, 62, 70, 74)[f], s, .92)
            self.fig(cv, X + (0, 0, 1, -1)[f], y, "open" if f == 0 else "squeezed", w, 7.5 + f * .5, "tight", tone, ch)
            if f > 1:
                dashes(cv, (X - 23, y + 1, 3), (X - 22, y + 5, 2), (X + 20, y + 1, 3), (X + 20, y + 5, 2))
        elif pose == "act":
            for s in (-1, 1):
                self.wing(cv, (X + s * 3 - f, y - 1), (-25, -40)[f], s)
            self.fig(cv, X - 1 - f, y, "squeezed", 5.5 - f * .5, 8, "spit")
            if f == 0:
                dashes(cv, (X + 10, y - 1, 4), (X + 9, y + 2, 6), (X + 10, y + 5, 4))
        elif pose == "rest":        # sat down on the floor, wings flat
            for s in (-1, 1):
                self.wing(cv, (X + s * 4, Y - 4), -4 - f * 4, s, .95)
            self.fig(cv, X, Y - 6 - f, "shut", 6.8 - f * .4, 6.6 + f * .6, "o")
        elif pose == "dizzy":
            s = (-1, 1)[f]
            self.wing(cv, (X - 4, y), 20 * s, -1)
            self.wing(cv, (X + 4, y), -20 * s, 1)
            self.fig(cv, X + s, y, "dizzy", mouth="o", tilt=-s * 3)
        elif pose == "doze":        # a fig. Nothing to see here
            x = X + f
            cv.part(limb([(X - 5, Y - 37), (X, Y - 35), (X + 6, Y - 37)], .9), BARK)
            leaf(cv, (X - 2, Y - 36), (X - 9, Y - 32), 2, DEEP)
            self.fig(cv, x, Y - 21, w=6, h=7.5, shut_up=True, tilt=X - x)
            cv.part(petal((x - 4, Y - 27), (x - 4, Y - 16), 2.2), DEEP)
            cv.part(petal((x + 4, Y - 27), (x + 4, Y - 16), 2.2), DEEP)
            eye(cv, x - 2, Y - 23, "shut") if f else None
            zed(cv, X + 10, Y - 30 - f * 2)
        elif pose == "gone":
            if f == 0:
                for s in (-1, 1):
                    self.wing(cv, (X + s * 4, Y - 9), 48, s, .9)
                self.fig(cv, X, Y - 7, "glad", mouth="o")
            elif f == 1:            # falls open, as ripe figs do
                for s in (-1, 1):
                    m = cv.part(ell(X + s * 6, Y - 6, 5, 5.5), FIG)
                    cv.flat(ell(X + s * 6, Y - 6, 3.4, 4) & m, "pink:3")
                    cv.flat(ell(X + s * 6, Y - 6, 2.2, 2.8) & m, "red:2")
                    cv.flat({(X + s * 6 + a, Y - 6 + b) for a, b in ((0, -2), (-1, 0), (1, 1), (0, 2))}, "yellow:3")
                drift(cv, [(X, Y - 17)], DEEP)
            else:
                g = f * 3
                drift(cv, [(X - 8 - g, Y - 8 - g // 2), (X + 8 + g, Y - 10 - g // 2), (X, Y - 16 - g), (X - 3, Y - 5)], DEEP)


class Puffcap(Foe):
    """A mushroom, until you are three tiles away."""
    size, foot = (72, 60), (36, 52)

    def cap(self, cv, x, y, w, h, tone, tilt=0, spots=True):
        """A dome standing on y, w half its width."""
        m = set()
        for j in range(round(h)):
            t = (j + .5) / h
            half = w * (1 - t ** 2.2) ** .5
            m |= {(i, round(y - j + (i - x) * tilt / max(1, w))) for i in range(round(x - half), round(x + half) + 1)}
        m |= {(i, j + 1) for i, j in m if (i, j + 1) not in m and abs(i - x) < w - 2}
        box = bbox(m)
        cv.part(m, tone, box=box)
        if spots:
            for a, b, r in ((-.5, .46, .17), (.08, .72, .2), (.55, .36, .15), (-.02, .22, .1), (-.84, .14, .08)):
                q = ell(x + a * w, y - b * h + a * tilt, max(1, r * w), max(.9, r * w * .7)) & m
                cv.flat(q, "white:2")
                cv.flat({p for p in q if (p[0], p[1] + 1) not in q}, "sand:2")
        return m

    def shroom(self, cv, x, floor, look="open", capw=10, caph=9, stem=(4.5, 9), tone=CAP, rise=0, tilt=0, mouth=None, feet=(0, 0), blush=True, puff=0):
        sw, sh = stem
        for k, s in enumerate((-1, 1)):
            cv.part(ell(x + s * 3 + feet[k], floor - 1, 2.4, 1.5), STALK)
        y = round(floor - 1 - sh)
        body = ell(x, floor - 1 - sh * .48, sw + 1 + puff, sh * .62) | limb([(x, floor - 1 - sw * .8), (x, y)], sw)
        cv.part(body, STALK)
        g = {(i, y - rise + 1) for i in range(round(x - capw * .72), round(x + capw * .72) + 1)}
        cv.part(g | move(g, 0, 1), "wood:1 wood:3 sand:1 sand:2 sand:2")                                     # gills
        self.cap(cv, x, y - rise, capw, caph, tone, tilt)
        ex, ey = round(x + 1), round(floor - 1 - sh * .5)
        eye(cv, ex - 3, ey - 2, look)
        eye(cv, ex + 2, ey - 2, look)
        if blush:
            cv.flat({(ex - 4, ey + 2), (ex - 3, ey + 2), (ex + 4, ey + 2)} & body, "pink:2")
        if mouth == "o":
            cv.flat({(ex - 1, ey + 2), (ex, ey + 2), (ex - 1, ey + 3), (ex, ey + 3)}, "red:0")
        elif mouth == "tight":
            cv.flat({(ex - 1, ey + 2), (ex, ey + 2)}, "red:0")
        elif mouth == "smile":
            cv.flat({(ex - 2, ey + 1), (ex - 1, ey + 2), (ex, ey + 2), (ex + 1, ey + 1)}, "red:0")

    def spores(self, cv, pts):
        for i, (x, y, r) in enumerate(pts):
            cv.part(ell(x, y, r, r * .85), "orange:1 yellow:0 yellow:1.4 yellow:2.4 yellow:3")

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        if pose == "idle":
            self.shroom(cv, X, Y, caph=9 - f * .6, stem=(4.5, 9 - f), mouth="smile")
        elif pose == "move":
            lift, tilt, ft = ((0, 1, (0, 0)), (1, 2.5, (-1, 2)), (0, -1, (0, 0)), (1, -2.5, (2, -1)))[f]
            self.shroom(cv, X, Y - lift, tilt=tilt, feet=ft, mouth="smile")
        elif pose == "wind":        # no breath out: bigger, redder, the cap coming off
            w, h, sw, rise, tone = ((11, 10, 5, 0, CAP), (13, 12.5, 6.2, 1, "red:0 orange:0.5 orange:1 orange:1.6 orange:2.4"), (15.5, 15, 7.4, 2, HOT), (17.5, 17, 8.4, 3, HOT))[f]
            self.shroom(cv, X + (0, 0, 1, -1)[f], Y, "open" if f == 0 else "squeezed", w, h, (sw, 9 + f * .6), tone, rise, mouth="tight", puff=f * .9)
            if f > 1:
                dashes(cv, (X - 24, Y - 14, 3), (X - 25, Y - 10, 4), (X + 21, Y - 14, 3), (X + 21, Y - 10, 4))
        elif pose == "act":         # all of it at once
            self.shroom(cv, X, Y, "squeezed", 12 - f, (5, 6)[f], (3.6, 7), CAP, 5 - f * 3, mouth="o", blush=False)
            r = (3.5, 5)[f]
            self.spores(cv, [(X - 13 - f * 3, Y - 9, r), (X + 13 + f * 3, Y - 9, r), (X - 15 - f * 4, Y - 3, r - 1), (X + 15 + f * 4, Y - 3, r - 1), (X - 9 - f * 3, Y - 14 - f, r - 1.4), (X + 9 + f * 3, Y - 14 - f, r - 1.4)])
        elif pose == "rest":        # nothing left in it
            self.shroom(cv, X, Y, "shut", 11, 5 + f, (3.3, 6 + f), "orange:0 orange:0.4 wood:2 wood:2.6 wood:3.4", 0, tilt=1, mouth="o", blush=False)
        elif pose == "dizzy":
            s = (-1, 1)[f]
            self.shroom(cv, X, Y, "dizzy", tilt=4 * s, mouth="o", feet=(-s, -s), blush=False)
        elif pose == "doze":        # a mushroom like any other
            g = {(i, Y - 4) for i in range(X - 7, X + 8)}
            cv.part(ell(X, Y - 3, 4.5, 3), STALK)
            cv.part(g, "wood:1 wood:3 sand:1 sand:2 sand:2")
            self.cap(cv, X, Y - 5, 9.5 + f * .5, 8 - f * .6, CAP)
            zed(cv, X + 9, Y - 18 - f * 2)
        elif pose == "gone":
            if f == 0:
                self.shroom(cv, X, Y, "glad", 11, 7, (4.5, 7), tilt=3, mouth="o")
            elif f == 1:
                self.cap(cv, X, Y - 1, 10, 7, CAP)
                self.spores(cv, [(X - 12, Y - 7, 2), (X + 12, Y - 8, 2.4), (X, Y - 14, 2)])
            else:
                g = f * 3
                self.spores(cv, [(X - 8 - g, Y - 8 - g, 1.6), (X + 8 + g, Y - 9 - g, 1.4)])
                drift(cv, [(X - 4, Y - 4 - f), (X + 5, Y - 6 - f), (X, Y - 13 - g)])


class BarkBeetle(Foe):
    """It is a beetle. It barks. Keeps a piece of bark between itself and everybody."""
    size, foot = (88, 64), (44, 54)
    views = ("side", "down", "up")

    def shield(self, cv, x, y, w=3, h=11, a=0, leaf_on=True):
        """A slab of bark seen from the edge (w small) or the front."""
        pts = turn([(x - w, y - h + 2), (x - w + 1.5, y - h), (x, y - h + 1), (x + w - 1, y - h - 1), (x + w, y - h + 3), (x + w + .6, y), (x + w, y + h - 2), (x + w - 2, y + h), (x, y + h - 1), (x - w + 1, y + h), (x - w, y + h - 3), (x - w - .6, y)], a, (x, y))
        m = cv.part(poly(pts), BARK)
        for k in ((-.45, 0), (.15, 2), (.6, -1)) if w > 4 else ((.1, 0),):
            l = turn([(x + k[0] * w, y - h + 3 + abs(k[1])), (x + k[0] * w + .6, y), (x + k[0] * w, y + h - 4 + k[1])], a, (x, y))
            cv.flat(limb(l, .3) & m, "brown:0")
        if w > 4 and leaf_on:
            p, q = turn([(x - 2, y + 3.5), (x + 2, y - 4)], a, (x, y))
            leaf(cv, p, q, 2.6)
        e = turn([(x - w * .3, y - h + 1), (x + w * .5, y - h + 1)], a, (x, y))
        cv.part(limb(e, 1.5), LEAF)             # moss along the top
        return m

    def legs(self, cv, x, floor, step=0, spread=0):
        for k, (a, b) in enumerate(((-9, -11), (-2, -3), (5, 7))):
            d = (step if k % 2 else -step)
            lift = 1 if d > 0 else 0
            cv.part(limb([(x + a, floor - 6), (x + b + d - spread * (1 - k), floor - 3), (x + b + d + 1 - spread * (1 - k), floor - 1 - lift)], 1.3, .9), LEGS)

    def body(self, cv, x, floor, step=0, head=(0, 0), horn=0, look="open", mouth=None, bob=0, rear=0, spread=0):
        """From the side. head: moved by; horn: degrees down from its usual slant."""
        self.legs(cv, x, floor, step, spread)
        y = floor - 9 - bob
        hx, hy = x + 10 + head[0], y + 1 + head[1]
        neck = ell(x + 6 + head[0] * .5, y + 1 + head[1] * .5, 5, 5)
        cv.part(neck, "ink:0 basalt:0.3 basalt:1 basalt:1.7 basalt:2.6")
        shell = {(i, j) for i, j in ell(x - 3, y, 11.5, 8.5) if j < y + 5} if not rear else {(i, j) for i, j in ell(x - 3, y - rear * .4, 11, 8.5 + rear * .3) if j < y + 5}
        cv.part(shell, SHELL)
        sx = x + 3
        cv.flat({p for p in limb([(sx, y - 9), (sx + 2.5, y - 2), (sx + 1, y + 5)], .4) if p in shell}, "jungle:0")     # where the wings meet the neck
        cv.flat({p for p in limb([(x - 13, y + 1), (x - 6, y + 2.5), (x + 4, y + 1.5)], .3) if p in shell}, "teal:0")
        for a, b, r in ((-7, -6, 3), (-2, -7.5, 2.6), (-11, -2, 1.8)):       # it has been lying in the moss
            cv.part(ell(x + a, y + b - rear * .4, r, r * .6), "jungle:0 jungle:1 grass:2 grass:3 grass:4", sep=False)
        cv.flat({(x - 5, y - 9 - round(rear * .5)), (x - 5, y - 10 - round(rear * .5))}, "grass:1")
        cv.flat({(x - 6, y - 11 - round(rear * .5)), (x - 4, y - 11 - round(rear * .5)), (x - 5, y - 12 - round(rear * .5))}, "white:3")
        cv.dot(x - 5, y - 11 - round(rear * .5), "yellow:2")
        h = cv.part(ell(hx, hy, 4.6, 4.4), "ink:0 basalt:0.4 basalt:1.2 basalt:2 basalt:3")
        base = (hx + 2, hy - 3)
        tip = turn([(base[0] + 4, base[1] - 5), (base[0] + 9, base[1] - 7), (base[0] + 11, base[1] - 11)], horn, base)
        cv.part(limb([base, tip[0], tip[1]], 1.9, 1.3) | limb([tip[1], tip[2]], 1.3, .5), HORN)
        ex, ey = round(hx + 1), round(hy - 1)
        if look in ("open", "cross", "wide"):
            cv.flat({(ex + a, ey + b) for a in (-1, 0, 1, 2) for b in (-1, 0, 1, 2)}, WHITE)
            cv.flat({(ex + 1, ey), (ex + 1, ey + 1), (ex + 2, ey), (ex + 2, ey + 1)}, INK)
            if look == "cross":
                cv.flat({(ex - 2, ey - 2), (ex - 1, ey - 2), (ex, ey - 1), (ex + 1, ey - 1), (ex + 2, ey)}, "ink:0")
        else:
            cv.flat({(ex + a, ey + b) for a, b in {"shut": ((-1, 1), (0, 2), (1, 2), (2, 1)), "glad": ((-1, 2), (0, 1), (1, 1), (2, 2)), "dizzy": ((-1, 0), (1, 0), (0, 1), (-1, 2), (1, 2))}[look]}, WHITE)
        if mouth:
            cv.flat({(ex + 2, ey + 4), (ex + 3, ey + 4), (ex + 3, ey + 3)} | ({(ex + 2, ey + 3), (ex + 4, ey + 4), (ex + 4, ey + 3), (ex + 3, ey + 5)} if mouth == "bark" else set()), "red:1")
        return h

    def front(self, cv, x, floor, step=0, look="open", horn=0, bob=0, up=False, low=0):
        """From before, or from behind."""
        for s in (-1, 1):
            for k, (a, b) in enumerate(((7, 11), (8, 12), (6, 9))):
                d = step * (1 if (k + (s > 0)) % 2 else -1)
                cv.part(limb([(x + s * a, floor - 8 + k * 2), (x + s * b, floor - 7 + k * 3 - (d > 0))], 1.2, .9), LEGS)
        y = floor - 9 - bob
        shell = cv.part(ell(x - .5, y - 1, 10.5, 9), SHELL)
        cv.flat({(x - 1, j) for j in range(y - 11, y + 9)} & shell if up else set(), "jungle:0")
        cv.flat({(x, j) for j in range(y - 11, y + 9)} & shell if up else set(), "teal:2.4")
        for a, b, r in ((-5, -7, 3), (1, -9, 2.6), (6, -5, 2)):
            cv.part(ell(x + a, y + b, r, r * .6), "jungle:0 jungle:1 grass:2 grass:3 grass:4", sep=False)
        cv.flat({(x + 2, y - 11), (x + 1, y - 12), (x + 3, y - 12), (x + 2, y - 13)}, "white:3")
        cv.dot(x + 2, y - 12, "yellow:2")
        if up:
            if horn <= 0:
                tip = limb([(x - .5, y - 9), (x - .5, y - 14)], 1.2, .5)
                cv.part({p for p in tip if p not in cv.px}, HORN)
            return
        hy = y + 3 + low
        cv.part(ell(x - .5, hy, 6, 5), "ink:0 basalt:0.4 basalt:1.2 basalt:2 basalt:3")
        ln = (13 if horn <= 0 else 9)
        cv.part(limb([(x - .5, hy - 2), (x - .5, hy - 2 - ln if horn <= 0 else hy + ln)], 2, .7), HORN)
        for s in (-4, 3):
            if look in ("open", "cross"):
                cv.flat({(x + s + a, hy - 1 + b) for a in (-1, 0, 1) for b in (-1, 0, 1, 2)}, WHITE)
                cv.flat({(x + s + a, hy + b) for a in (0,) for b in (0, 1)} | {(x + s + (1 if s < 0 else -1), hy), (x + s + (1 if s < 0 else -1), hy + 1)}, INK)
                if look == "cross":
                    o = 1 if s < 0 else -1
                    cv.flat({(x + s - o, hy - 3), (x + s, hy - 2), (x + s + o, hy - 1), (x + s - o, hy - 2), (x + s, hy - 3)}, "ink:0")
            else:
                cv.flat({(x + s - 1, hy), (x + s + 1, hy), (x + s, hy + 1)} | ({(x + s - 1, hy + 2), (x + s + 1, hy + 2)} if look == "dizzy" else set()), WHITE)

    def back_down(self, cv, x, floor, f):
        """On its back with its legs in the air."""
        y = floor - 6
        for k, a in enumerate((-9, -3, 3, 8)):
            d = 2 if (k + f) % 2 else -2
            cv.part(limb([(x + a, y - 1), (x + a + d, y - 6), (x + a - d, y - 10)], 1.3, 1), LEGS)
        cv.part(ell(x, y, 13, 6), SHELL)
        m = cv.part(ell(x, y - 2, 10.5, 3.6), "ink:0 basalt:0.6 basalt:1.6 basalt:2.4 basalt:3")
        for a in (-5, 0, 5):
            cv.flat({(x + a, j) for j in range(y - 6, y + 2)} & m, "basalt:0.6")
        cv.part(ell(x + 14, y, 5, 4.8), "ink:0 basalt:0.6 basalt:1.6 basalt:2.4 basalt:3")
        cv.part(limb([(x + 17, y + 3), (x + 22, y + 4), (x + 25, y + 1)], 1.8, .6), HORN)
        for c in (x + 11, x + 16):
            cv.flat({(c + a, y + b) for a, b in ((-1, -2), (1, -2), (0, -1), (-1, 0), (1, 0))}, WHITE)

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        X -= 3 if view == "side" else 0
        if view == "side" and pose in ("doze", "dizzy", "gone"):
            X += 1
        if pose == "doze":          # a log. With a flower on it
            self.front(cv, X, Y, bob=-3 - f, up=True, horn=1)
            self.shield(cv, X, Y - 8 + f, 8, 9)
            zed(cv, X + 15, Y - 22 - f * 2)
            return
        if pose == "dizzy":
            self.back_down(cv, X, Y, f)
            return
        if pose == "gone":
            if f == 0:
                self.back_down(cv, X, Y, 1)
            elif f == 1:
                self.shield(cv, X - 9, Y - 4, 3, 8, 80)
                cv.part(ell(X + 5, Y - 6, 7, 5), SHELL)
                drift(cv, [(X - 4, Y - 14), (X + 10, Y - 16), (X + 2, Y - 20)])
            else:
                g = f * 3
                drift(cv, [(X - 9 - g, Y - 7 - g), (X + 9 + g, Y - 8 - g), (X + 1, Y - 15 - g), (X - 5, Y - 4), (X + 6, Y - 4 - f)], GRASS)
            return
        step = (0, 2, 0, -2)[f] if pose == "move" else 0
        bob = f % 2 if pose in ("move", "idle") else 0
        if view == "side":
            if pose in ("idle", "move"):
                self.body(cv, X, Y, step, bob=bob, head=(0, -4))
                cv.part(limb([(X + 8, Y - 6), (X + 15, Y - 7 - bob)], 1.4), LEGS)
                self.shield(cv, X + 19, Y - 8 - bob, 2.8, 8.5, 3)
            elif pose == "wind":    # shield out of the way, horn down, and the back foot scrapes
                a = (30, 70, 100, 100)[f]
                sx, sy = X - 4 - f * 2, Y - 23 - (f > 0) * 2
                cv.part(limb([(X + 4, Y - 10), (X, Y - 18), (sx + 3, sy + 2)], 1.3), LEGS)
                self.body(cv, X - f, Y, (0, 0, 2, -2)[f], head=(0, f + 1), horn=(10, 40, 58, 58)[f], look="cross", mouth="bark" if f == 0 else None, rear=f * 2)
                self.shield(cv, sx, sy, 2.6, 10, a)
                if f == 0:
                    dashes(cv, (X + 22, Y - 9, 3), (X + 23, Y - 6, 3), (X + 22, Y - 3, 3))
                elif f > 1:
                    cv.part(ell(X - 21 - f, Y - 3, 2.2, 1.8) | ell(X - 25 - f, Y - 5, 1.6, 1.4), "sand:0 sand:1 sand:2 sand:3 white:3")
            elif pose == "act":
                self.body(cv, X + 3, Y - 2 - f, (3, -3)[f], head=(4, 2), horn=58, look="cross", spread=2)
                self.shield(cv, X - 13, Y - 14 - f, 2.6, 9, 115)
                dashes(cv, (X - 32, Y - 15, 6), (X - 34, Y - 9, 7), (X - 31, Y - 3, 6))
            elif pose == "rest":    # leaning on its horn
                self.body(cv, X, Y, bob=-2, head=(1, 4 - f), horn=42, look="shut", mouth="pant")
                self.shield(cv, X - 17, Y - 3, 2.4, 9, 86)
            return
        up = view == "up"
        if pose in ("idle", "move"):
            if up:
                self.shield(cv, X + 1, Y - 20 - bob, 7, 5)
            self.front(cv, X, Y, step * .5, bob=bob, up=up, low=-6)
            if not up:
                self.shield(cv, X - 1, Y - 4 - bob, 8, 6)
        elif pose == "wind":
            sx = X + 10 + f * 2
            self.shield(cv, sx, Y - 20 - min(f, 2) * 2, 3, 8, 20 + f * 20)
            self.front(cv, X, Y, (0, 0, 1, -1)[f], "cross", 1 if f and not up else 0, up=up, low=f, bob=f)
            if f > 1:
                dashes(cv, (X - 19, Y - 2, 4), (X + 15, Y - 2, 4))
        elif pose == "act":
            self.front(cv, X, Y - 2 - f, (2, -2)[f], "cross", 1 if not up else 0, up=up, low=3)
            dashes(cv, *((X + a, (Y - 24 - b if not up else Y + 2 + b), 1) for a in (-9, 0, 8) for b in range(4)))
        elif pose == "rest":
            self.front(cv, X, Y, 0, "shut", 0, bob=-2 - f, up=up, low=2)
            self.shield(cv, X + 15, Y - 3, 2.4, 7, 80)


class Unmown(Foe):
    """It was the lawn. Nobody has cut it since the founders, and it has had grass in its eyes all that time."""
    size, foot = (176, 136), (88, 116)
    views = ("side", "down", "up")
    more = ("wind_pounce", "act_pounce", "wind_shake", "act_shake", "wind_roll", "act_roll")
    without = ("wind", "act")
    frames = {"act_roll": 4, "gone": 6}

    def __init__(self, shorn=False):
        self.shorn = shorn

    def hair(self, cv, m, box, seed=0, every=5, ruff=0):
        """Turf: rows of hanging blades, lighter where the light falls."""
        x0, y0, x1, y1 = box
        cv.part(m, GRASS, box=box, light=-.3, hi=-.72, dark=.4)
        r = ramp(GRASS)
        cx, cy, rx, ry = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2
        for j, y in enumerate(range(y0 + 3, y1 + 1, every - 1)):
            for i, x in enumerate(range(x0 - 2, x1 + 3, every)):
                q = (i * 7 + j * 13 + seed) % 5
                bx, by = x + (j % 2) * 3 + q % 2, y + q // 2
                v = .5 * (bx - cx) / rx + .78 * (by - cy) / ry
                k = 4 if v < -.72 else 3 if v < -.3 else 1 if v > .4 else 2
                s = 1 if bx > cx else -1
                lo, hi = r[max(1, k - 1)], r[min(4, k + 1)]
                if k == 1:
                    lo = r[0]
                for a, b, tone in ((0, 0, lo), (s, 1, lo), (s, 2, lo), (-s, 0, hi), (-s, 1, hi)):
                    if (bx + a, by + b) in m:
                        cv.px[bx + a, by + b] = tone

    @staticmethod
    def ragged(m, seed=0, n=4):
        """Blades hanging out of the lower edge, and a few standing up on top."""
        out = set(m)
        lo, hi = {}, {}
        for x, y in m:
            lo[x] = max(lo.get(x, -99), y)
            hi[x] = min(hi.get(x, 999), y)
        for x in lo:
            q = (x + seed) % 4
            d = (n, n - 1, 1, 2)[q] if (x + seed) % 3 else n - 1
            out |= {(x, lo[x] + k) for k in range(1, max(1, d) + 1)}
            if (x * 5 + seed) % 7 < 2:
                out |= {(x, hi[x] - k) for k in (1, 2)}
            elif (x * 5 + seed) % 7 < 4:
                out.add((x, hi[x] - 1))
        return out

    def daisy(self, cv, x, y, big=True):
        x, y = round(x), round(y)
        if any((x + a, y + b) not in cv.px for a, b in ((-2, 0), (2, 0), (0, -2), (0, 2))):
            return
        m = {(x + a, y + b) for a, b in ((-1, 0), (1, 0), (0, -1), (0, 1))}
        if big:
            m |= {(x + a, y + b) for a, b in ((-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, -1), (-1, 1), (1, 1))}
        cv.flat(m, "white:3")
        cv.flat({(x + a, y + b) for a, b in ((1, 1), (0, 2), (2, 0)) if (x + a, y + b) in m}, "white:0")
        cv.flat({(x, y)} | ({(x - 1, y), (x, y - 1)} if big else set()), "yellow:2")

    def paw(self, cv, x, y, w=5.5, h=3.4):
        cv.part(ell(x, y - h + 1, w, h), EARTH)
        for a in (-2, 1):
            cv.flat({(round(x + a), y), (round(x + a), y - 1)}, "brown:0")

    def face(self, cv, x, y, look="open", mouth="smile", w=10, side=True, clip=None):
        """Nose, mouth, and either the fringe or what was behind it. (x, y): the nose."""
        x, y = round(x), round(y)
        if mouth == "open":
            m = cv.part(ell(x - 1, y + 5, 4.5, 3.8), "red:0 red:0 red:0.4 red:0.8 red:1")
            cv.part(ell(x - 1, y + 7, 3, 1.8) & m, "red:1 red:2 pink:2 pink:2.5 pink:3", sep=False)
        elif mouth == "smile":
            cv.flat({(x - 4, y + 3), (x - 3, y + 4), (x - 2, y + 4), (x - 1, y + 3), (x, y + 3), (x + 1, y + 4), (x + 2, y + 4), (x + 3, y + 3)}, "jungle:0")
        elif mouth == "o":
            cv.flat(ell(x - .5, y + 5, 2, 2), "red:0")
        cv.part(ell(x - .5, y, 3.6, 2.7), "brown:0 brown:0.4 brown:1 brown:1.5 brown:3")
        cv.flat({(x - 2, y - 1), (x - 1, y - 1)}, "brown:4")
        r = ramp(GRASS)
        for s in (-1, 1):
            ex = x + s * (w * .5) - (2 if side else 0) - .5
            ey = y - 6
            if self.shorn or look in ("dizzy", "glad"):
                if look in ("open", "cross", "wide"):
                    big = 3.6 if look == "wide" else 3
                    cv.part(ell(ex, ey, big, big + .6), "ink:0 white:1 white:2 white:3 white:3")
                    q = (round(ex + (.5 if side else 0)), round(ey))
                    cv.flat({(q[0] + a, q[1] + b) for a in (-1, 0, 1) for b in (-1, 0, 1, 2)}, INK)
                    cv.flat({(q[0] - 1, q[1] - 1), (q[0], q[1] - 1)}, WHITE)
                    if look == "cross":
                        cv.part(limb([(ex - s * -3.5, ey - 5), (ex - s * 3, ey - 2.5)], 1.2), GRASS)
                else:
                    o = {"shut": ((-2, 0), (-1, 1), (0, 1), (1, 1), (2, 0)), "glad": ((-2, 1), (-1, 0), (0, -1), (1, 0), (2, 1)), "dizzy": ((-2, -2), (-1, -1), (0, 0), (1, 1), (2, 2), (2, -2), (1, -1), (-1, 1), (-2, 2))}[look]
                    cv.flat({(round(ex) + a, round(ey) + b + t) for a, b in o for t in ((0, 1) if look != "dizzy" else (0,))}, "ink:0")
        if not self.shorn:          # one long fringe down to the nose
            top, n = y - 13, round(w * 2.1)
            for i in range(n):
                bx = round(x - n / 2 + i - (1 if side else 0))
                ln = (11, 9, 12, 8, 10)[i % 5] - abs(i - n / 2) * .28
                if look == "dizzy":
                    ln -= 6
                if (bx + 1, top + 5) not in clip or (bx - 1, top + 5) not in clip:
                    continue
                cv.part({(bx, top + k) for k in range(round(ln))}, GRASS, sep=False, box=(bx - 2, top - 2, bx + 2, top + 12), base=2 + (i % 3 == 0))
                cv.px[bx, top + round(ln) - 1] = r[1]
                if i % 3 == 2:
                    cv.flat({(bx, top + k) for k in range(2, round(ln))}, r[1], own=GRASS)
        else:                       # cut straight across, a little too high
            for i in range(round(w * 1.7)):
                bx = round(x - w * .85 + i - (1 if side else 0))
                cv.flat({(bx, y - 13 + k) for k in range(3 + (i % 4 == 0))}, r[4 if i % 3 == 0 else 3], own=GRASS)
                cv.px[bx, y - 11 + (i % 4 == 0)] = r[1]

    def body_side(self, cv, X, Y, step=0, head=(0, 0), squash=0, look="open", mouth="smile", tail=0, seed=0, n=4, rump=0, lift=0, feet=None):
        """Facing right: a long heap, a head in front, a tuft of a tail."""
        F = Y - lift
        for k, (a, back) in enumerate(((-16, 1), (12, 1), (-22, 0), (5, 0))):
            d = (step if k in (0, 3) else -step)
            fx, fy = (feet[k] if feet else (0, 0))
            self.paw(cv, X + a + d + fx, F - (1 if d > 0 else 0) + fy - (2 if back else 0), 5.5)
        for a in (-22, -16, 5, 12):
            if rump and a < 0:
                self.hair(cv, limb([(X + a, F - 16 - rump), (X + a, F - 5)], 5), (X + a - 5, F - 22 - rump, X + a + 5, F - 4), seed)
        top = 25 - squash
        tip = turn([(X - 33, F - 31 + squash - rump)], tail, (X - 26, F - 18 - rump))[0]
        t = limb([(X - 25, F - 16 - rump), ((X - 31), F - 21 - rump), tip], 3, 4.2)
        t = self.ragged(t, seed + 2, 2)
        self.hair(cv, t, bbox(t), seed)
        low = max(0, squash - 4) * .6
        m = ell(X - 8, F - 16 + low - rump * .4, 22 + squash * .5, top * .62) | ell(X - 14, F - 17 + low - rump, 15, top * .58)
        m = self.ragged({p for p in m if p[1] < F - 5}, seed, n)
        self.hair(cv, m, bbox(m), seed)
        for a, b, g in ((-22, -24, 1), (-9, -28, 1), (-15, -16, 0), (-28, -13, 0), (-2, -20, 0)):
            self.daisy(cv, X + a, F + b + squash - rump * (.9 if a < -8 else .3), g)
        hx, hy = X + 15 + head[0], min(F - 13, F - 21 + squash * .8 + head[1])
        for s in (-1, 1):           # ears: two tufts that stand up
            e = self.ragged(petal((hx - 2 + s * 7, hy - 8), (hx - 5 + s * 10, hy - 19 + squash * .4), 3.2), seed, 1)
            self.hair(cv, e, bbox(e), seed)
        h = self.ragged(ell(hx, hy, 14, 12.5), seed + 1, 3)
        self.hair(cv, h, bbox(h), seed + 3)
        self.face(cv, hx + 5, hy + 2, look, mouth, clip=h)

    def body_front(self, cv, X, Y, step=0, head=(0, 0), squash=0, look="open", mouth="smile", seed=0, up=False, n=4, lift=0, rump=0, tail=0):
        F = Y - lift
        for s in (-1, 1):
            self.paw(cv, X + s * 15, F - 1 - (s * step > 0), 6)
        m = ell(X - .5, F - 18 - rump * .5, 23 + squash * .5, 17 - squash * .5)
        m = self.ragged({p for p in m if p[1] < F - 5}, seed, n)
        self.hair(cv, m, bbox(m), seed)
        for a, b, g in ((-15, -27, 1), (12, -29, 1), (-18, -14, 0), (17, -16, 0)) + (((-7, -13, 1), (7, -11, 0)) if up else ()):
            self.daisy(cv, X + a, F + b + squash * .6 - rump * .5, g)
        hx, hy = X - .5 + head[0], min(F - 12, F - 20 + squash * .6 + head[1])
        if not up:
            for s in (-1, 1):
                self.paw(cv, X + s * 8, F + 1 - (s * step < 0), 5.5)
        for s in (-1, 1):
            e = self.ragged(petal((hx + s * 9, hy - 7), (hx + s * 13, hy - 18 + squash * .4), 3.2), seed, 1)
            if up:
                e = {p for p in e if p not in cv.px}
            if e:
                self.hair(cv, e, bbox(e), seed)
        if up:
            h = {p for p in self.ragged(ell(hx, hy - 5, 14, 12), seed + 1, 1) if p not in cv.px}
            if h:
                self.hair(cv, h, bbox(h), seed + 3)
            tip = turn([(X, F - 31 - rump)], tail, (X, F - 21 - rump))[0]
            t = self.ragged(limb([(X, F - 19 - rump), tip], 2.4, 3) | ell(*tip, 5.5, 5), seed + 2, 2)
            self.hair(cv, t, bbox(t), seed)
            return
        h = self.ragged(ell(hx, hy, 15, 12.5), seed + 1, 3)
        self.hair(cv, h, bbox(h), seed + 3)
        self.face(cv, hx + .5, hy + 2, look, mouth, 12, side=False, clip=h)

    def ball(self, cv, X, Y, a, r=18, seed=0, look=None):
        """Curled up: a swirl with four paws in it."""
        y = Y - r + 1
        m = ell(X, y, r, r)
        for k in range(18):
            q = math.radians(k * 20 + a)
            m |= limb([(X + math.cos(q) * (r - 1), y + math.sin(q) * (r - 1)), (X + math.cos(q + .16) * (r + 2), y + math.sin(q + .16) * (r + 2))], .8, .3)
        self.hair(cv, m, (X - r, y - r, X + r, y + r), seed)
        spiral = [(X + math.cos(math.radians(a + t * 20)) * (2 + t * .68), y + math.sin(math.radians(a + t * 20)) * (2 + t * .68)) for t in range(22)]
        cv.flat(limb(spiral, .8) & m, "jungle:0")
        cv.flat(limb([(px - 1, py - 1) for px, py in spiral], .4) & m, "grass:4")
        for k in range(4):
            q = math.radians(a + 45 + k * 90)
            cv.part(ell(X + math.cos(q) * (r - 3.5), y + math.sin(q) * (r - 3.5), 3.6, 3.2), EARTH)
        for k in (0, 130, 250):
            q = math.radians(a + k)
            self.daisy(cv, X + math.cos(q) * r * .55, y + math.sin(q) * r * .55, k == 0)

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        side, up = view == "side", view == "up"
        who = self.body_side if side else lambda *a, **k: self.body_front(*a, up=up, **{q: v for q, v in k.items() if q != "feet"})
        if pose == "idle":
            who(cv, X, Y, head=(0, f), squash=f * .8, tail=f * 14 - 7)
        elif pose == "move":
            who(cv, X, Y, (0, 3, 0, -3)[f], head=(0, (0, 1, 0, 1)[f]), squash=(0, 1, 0, 1)[f], tail=(-10, 0, 10, 0)[f])
        elif pose == "wind_pounce":     # chest on the ground, behind in the air, and a wiggle
            w = (0, 3, -3, 3)[f]
            who(cv, X + w // (2 if side else 1), Y, head=(3 if side else 0, (4, 8, 9, 9)[f]), squash=(3, 6, 7, 7)[f], rump=(3, 8, 10, 10)[f], tail=(-20, 25, -25, 25)[f], look="cross" if self.shorn else "open", mouth=None)
            if f:
                x = X - 42 if side else X + 30
                dashes(cv, (x, Y - 40, 4), (x - 1, Y - 35, 3), *(((X - 34, Y - 40, 4), (X - 33, Y - 35, 3)) if not side else ()))
        elif pose == "act_pounce":
            if f == 0:
                who(cv, X, Y, head=(4 if side else 0, -4), squash=-2, lift=14, look="wide", mouth="open", tail=-40, n=6, feet=[(-8, -2), (8, -4), (-8, 0), (10, -4)])
            else:
                who(cv, X, Y, head=(2 if side else 0, 6), squash=9, look="glad" if self.shorn else "open", mouth="open", tail=20, n=2)
                for a in (-34, -29, 30, 35):
                    leaf(cv, (X + a, Y - 2), (X + a * 1.18, Y - 9), 1.5)
        elif pose == "wind_shake":      # bristling
            who(cv, X + (0, 0, 2, -2)[f], Y, head=(-4 * (f > 0) if side else 0, 2 + f), squash=2 + f, look="shut" if self.shorn else "open", mouth=None, n=4, tail=-10)
            x0, y0, x1, y1 = bbox(set(cv.px))
            cx, cy, k = (x0 + x1) / 2, (y0 + y1) / 2 + 2, 2 + f * 2.2
            rim = {}
            for p in cv.px:
                a = round(math.degrees(math.atan2(p[1] - cy, p[0] - cx)) / 12)
                d = math.dist(p, (cx, cy))
                if d > rim.get(a, (0,))[0]:
                    rim[a] = (d, p)
            for a, (d, p) in rim.items():
                if p[1] < Y - 6:
                    u = ((p[0] - cx) / d, (p[1] - cy) / d)
                    cv.part(limb([(p[0] - u[0] * 3, p[1] - u[1] * 3), (p[0] + u[0] * k, p[1] + u[1] * k)], 1.7, .4), GRASS)
                    if f > 1 and a % 3 == 0:
                        cv.part(ell(p[0] + u[0] * k, p[1] + u[1] * k, 2.2, 2.2), "wood:0 wood:1 wood:2 wood:3 wood:4")
        elif pose == "act_shake":
            s = (-1, 1)[f]
            who(cv, X + s * 3, Y, head=(s * 4, 0), squash=1, look="shut" if self.shorn else "open", mouth="o", seed=f * 3, n=6, tail=s * 40)
            dashes(cv, (X - 46, Y - 30, 5), (X - 48, Y - 20, 6), (X - 45, Y - 10, 5), (X + 38, Y - 30, 5), (X + 40, Y - 20, 6), (X + 38, Y - 10, 5))
        elif pose == "wind_roll":
            if f < 2:
                who(cv, X, Y, head=(-5 * (f + 1) if side else 0, 6 + f * 4), squash=3 - f, look="shut" if self.shorn else "open", mouth=None, tail=30)
            else:
                self.ball(cv, X + (0, -3)[f - 2] * (1 if side else 0), Y, (0, -24)[f - 2])
                dashes(cv, (X - 32, Y - 2, 6), (X - 30, Y - 6, 4), *(((X + 25, Y - 2, 6), (X + 25, Y - 6, 4)) if not side else ()))
        elif pose == "act_roll":
            self.ball(cv, X, Y - (0, 1, 0, 1)[f], f * 22.5 * (1 if not up else -1) * 2)
            if side:
                dashes(cv, (X - 34, Y - 26, 7), (X - 38, Y - 17, 9), (X - 35, Y - 7, 8))
            leaf(cv, (X - 24, Y - 4 - f), (X - 29, Y - 9 - f), 1.4)
        elif pose == "rest":
            who(cv, X, Y, head=(1 if side else 0, 4 + f), squash=5 - f, mouth="open", look="shut" if self.shorn else "open", tail=50)
        elif pose == "dizzy":           # sat down, legs out
            s = (-3, 3)[f]
            who(cv, X, Y, head=(s, 2), squash=4, look="dizzy", mouth="o", tail=70, feet=[(-3, 0), (6, 0), (-3, 1), (8, 1)])
        elif pose == "doze":
            who(cv, X, Y, head=(2 if side else 0, 9 - f), squash=11 - f, look="shut", mouth=None, tail=60, n=3)
            zed(cv, X + 27, Y - 36 - f * 3)
        elif pose == "gone":
            was, self.shorn = self.shorn, True
            self.lawn(cv, f)
            self.shorn = was

    def lawn(self, cv, f):
        """Lies down, rolls over, and is a lawn: in stripes."""
        X, Y = self.foot
        if f < 2:
            self.body_side(cv, X, Y, head=(1, 6 + f * 3), squash=7 + f * 4, look="glad", mouth="open" if f else "smile", tail=(40, -20)[f], n=2)
            return
        q = (-1, 1)[f % 2] if f < 4 else 0
        for s, x in ((-1, X - 15), (1, X + 11)):            # on its back, paws up
            self.paw(cv, x + q, Y - 22 - (f % 2) * (s > 0), 4.5)
        m = ell(X - 3, Y - 10, 27, 11)
        m = {p for p in m if p[1] < Y}
        self.hair(cv, m, bbox(m), 2)
        tum = ell(X - 5, Y - 12, 20, 7.5) & m
        for x, y in sorted(tum):    # mown
            cv.px[x, y] = ramp(GRASS)[(4, 3)[((x + y // 2 - X) // 5) % 2]]
        self.daisy(cv, X - 24, Y - 6)
        self.daisy(cv, X - 14, Y - 5, False)
        for x in (X - 9, X + 2):
            self.paw(cv, x - q, Y - 2, 4.5)
        h = self.ragged(ell(X + 22, Y - 9, 11, 9.5), 1, 1)
        self.hair(cv, h, bbox(h), 5)
        self.face(cv, X + 24, Y - 7, "glad", "open", 9)
        if f > 2:
            drift(cv, [(X - 20, Y - 32), (X + 18, Y - 30 - f), (X, Y - 34 - f)])


FOES = {"dewlap": Dewlap(), "dewlet": Dewlet(), "figbat": Figbat(), "puffcap": Puffcap(), "bark_beetle": BarkBeetle(), "unmown": Unmown(), "unmown_shorn": Unmown(True)}
