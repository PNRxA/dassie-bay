"""The Sock Drawer: four kinds of lost property and the wardrobe they fell out of."""
import math

from foes import INK, WHITE, Foe, col, dashes, ell, eye, limb, ramp, rows, turn, zed
from kit import Canvas, bbox, poly, spans

GOLD = "wood:0 yellow:0.5 yellow:1.5 yellow:2 yellow:3"
CREAM = "wood:1 sand:1 sand:2 sand:3 white:3"


def along(m, a, b, lo, hi):
    """The pixels of a mask between two fractions of the way from a to b."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    d = dx * dx + dy * dy
    return {(x, y) for x, y in m if lo <= ((x - a[0]) * dx + (y - a[1]) * dy) / d < hi}


class OddSock(Foe):
    """A striped sock that hops on its own foot."""
    frames = {"act": 2}

    def sock(self, cv, heel, cuff, toe, look="open", flop=0, mouth=None, gape=False):
        leg = limb([heel, cuff], 4.5, 5.2)
        foot = limb([heel, toe], 4.2, 3.7)
        m = leg | foot
        box = bbox(m)
        cv.part(m, "red", box=box)
        for lo, hi in ((.02, .17), (.32, .47)):
            cv.part(along(leg - foot, heel, cuff, lo, hi), CREAM, sep=False, box=box)
        cv.part(along(foot, heel, toe, .72, 2) - along(leg, heel, cuff, .2, 9), GOLD, sep=False, box=box)
        back = {p for p in m if math.dist(p, heel) < 4.6 and (p[0] - heel[0]) + (p[1] - heel[1]) * -.2 < -1.6}
        cv.part(back, GOLD, sep=False, box=box)
        # the cuff: a ribbed ring around a dark mouth, with a thread come loose
        dx, dy = cuff[0] - heel[0], cuff[1] - heel[1]
        d = math.hypot(dx, dy)
        ux, uy = dx / d, dy / d
        sx, sy = -uy, ux
        tip = (cuff[0] + ux * 3.4, cuff[1] + uy * 3.4)
        at = lambda k, u: (round(tip[0] + sx * k + ux * u), round(tip[1] + sy * k + uy * u))  # noqa: E731
        cv.part(limb([(tip[0] - sx * 4, tip[1] - sy * 4), (tip[0] + sx * 4, tip[1] + sy * 4)], 2.1), GOLD)
        for k in (-4, -2, 0, 2, 4):
            cv.flat({at(k, -1), at(k, 0)}, "yellow:1")
        cv.flat({at(k * .5, 1.7) for k in range(-7, 8)} | ({at(k * .5, .8) for k in range(-6, 7)} if gape else set()), "red:0")
        if flop is not None:
            t = at(-3, 3)
            cv.thin({(t[0], t[1]), (t[0] - 1, t[1] - 1), (t[0] - 1 - round(flop), t[1] - 2), (t[0] - 2 - round(flop), t[1] - 3), (t[0] - 3 - round(flop), t[1] - 2)}, "yellow:3")
        # the face sits under the cuff and looks where it goes
        up = abs(uy) > .5
        ex, ey = cuff[0] - ux * .6 + (1 if up else 0), cuff[1] - uy * .6 + (0 if up else -.5)
        ex, ey = round(ex), round(ey)
        for q in (ex - 3, ex + 2):
            if look in ("open", "cross"):
                cv.flat({(q + i, ey - 1 + j) for i in (-1, 0, 1, 2) for j in (0, 1, 2)} | {(q + i, ey + j) for i in (0, 1) for j in (-2, 2)}, WHITE, clip=set(cv.px))
                cv.flat({(q + i + 1, ey - 1 + j) for i in (0, 1) for j in (0, 1, 2)}, INK)
                if look == "cross":
                    k = 1 if q > ex else 0
                    cv.flat({(q - 1, ey - 2 - k * 0), (q, ey - 2), (q + 1, ey - 2), (q + 2, ey - 2)}, "red:0")
                    cv.flat({(q + i, ey - 1) for i in (-1, 0, 1, 2)}, "red:1")
            else:
                eye(cv, q, ey - 1, look)
        if mouth == "o":
            cv.flat({(ex, ey + 4), (ex, ey + 5), (ex + 1, ey + 4), (ex + 1, ey + 5)}, "red:0")
        elif mouth == "grit":
            cv.flat({(ex - 1, ey + 4), (ex, ey + 3), (ex + 1, ey + 3), (ex + 2, ey + 4)}, "red:0")

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        if pose == "idle":
            self.sock(cv, (X - 3, Y - 4), (X - 2, Y - 17 + f), (X + 5, Y - 4), flop=f)
        elif pose == "move":
            lift, h, lean = ((0, 11, 1), (4, 15, 3), (7, 14, 1), (2, 13, 3))[f]
            self.sock(cv, (X - 3, Y - 4 - lift), (X - 3 + lean, Y - 4 - h - lift), (X + 5, Y - 4 - lift + (f == 1) * 2 - (f == 3)), flop=(0, 1, 2, -1)[f])
        elif pose == "wind":        # lower and lower, leaning back, the toe digging in
            h, lean = ((11, -3), (9, -6), (7, -9), (6, -10))[f]
            wob = (0, 0, 0, 1)[f]
            self.sock(cv, (X - 3 + wob, Y - 4), (X - 3 + lean + wob, Y - 4 - h), (X + 5 + wob, Y - 4), "cross", flop=f % 2, mouth="grit")
            if f > 1:
                dashes(cv, (X + 11, Y - 1, 2), (X + 12, Y - 4, 2), (X + 10, Y - 7, 2))
        elif pose == "act":         # a long red streak, toe first
            up = (5, 8)[f]
            self.sock(cv, (X - 1, Y - 6 - up), (X - 13, Y - 8 - up + f), (X + 9, Y - 9 - up), "cross", flop=None, mouth=None, gape=True)
            dashes(cv, (X - 23, Y - 14 - up, 4), (X - 22, Y - 6 - up, 5))
        elif pose == "rest":        # flat on its heel, out of breath
            self.sock(cv, (X - 4, Y - 4), (X + 3, Y - 13 + f), (X + 5, Y - 4), "shut", flop=-1, mouth="o")
        elif pose == "dizzy":
            s = (-3, 3)[f]
            self.sock(cv, (X - 3, Y - 4), (X - 2 + s, Y - 16), (X + 5, Y - 4), "dizzy", flop=s * .4, mouth="o")
        elif pose == "doze":
            self.sock(cv, (X + 3, Y - 4), (X - 9, Y - 4 - f), (X + 7, Y - 9), "shut", flop=None)
            zed(cv, X - 12, Y - 18 - f * 2)
        elif pose == "gone":
            if f == 0:
                self.sock(cv, (X - 2, Y - 4), (X - 7, Y - 10), (X + 5, Y - 4), "shut", flop=-1)
            elif f == 1:
                self.sock(cv, (X + 3, Y - 4), (X - 9, Y - 4), (X + 8, Y - 6), "shut", flop=None)
            else:                   # folded, with a smile
                m = rows(Y - 9, [(X - 6, X + 6)] + [(X - 7, X + 7)] * 7 + [(X - 6, X + 6)])
                cv.part(m, "red")
                for a in (-4, 3):
                    cv.part(rows(Y - 9, [(X + a, X + a + 2)] * 9), CREAM, sep=False, clip=m, box=bbox(m))
                cv.part(rows(Y - 12, [(X - 6, X + 5)] + [(X - 7, X + 6)] * 2), GOLD)
                cv.flat({(X + a, Y - 11) for a in range(-5, 6, 2)}, "yellow:0")
                eye(cv, X - 1, Y - 8, "glad")
                eye(cv, X + 4, Y - 8, "glad")
                if f == 3:
                    cv.thin({(X + 9, Y - 13), (X + 8, Y - 14), (X + 10, Y - 14), (X + 9, Y - 15), (X + 9, Y - 14)}, "yellow:3")


FLUFF = "ink:1 ink:3 white:0 white:1 white:3"


def fluff(cx, cy, rx, ry, seed=0, bumps=11):
    """An ellipse with a soft ragged edge."""
    out = set()
    for x in range(int(cx - rx - 4), int(cx + rx + 5)):
        for y in range(int(cy - ry - 4), int(cy + ry + 5)):
            dx, dy = (x - cx) / rx, (y - cy) / ry
            a = math.atan2(dy, dx)
            r = 1 + .13 * abs(math.sin(a * bumps / 2 + seed)) * (1.3 if math.sin(a * 3 + seed) > 0 else .8)
            if math.hypot(dx, dy) <= r:
                out.add((x, y))
    return out


class DustBunny(Foe):
    """What gathers under a wardrobe, with ears."""

    def bunny(self, cv, x, y, rx=7.5, ry=6, look="open", ears=(-30, -8), nose=(0, 0), seed=0, blush=1, mouth=False, feet=(0, 0), earlen=9):
        """(x, y): the middle of the ball. ears: degrees from upright."""
        nx, ny = nose
        def ear(k, a):
            flat = abs(a) > 60
            bx, by = (x - 3 + k * 1.5, y - ry + 1 + k * 2) if flat else (x + 1 + k * 4 + nx * .5, y - ry + 2 + ny * .5)
            tip = turn([(bx, by - earlen)], a, (bx, by))[0]
            mid = turn([(bx, by - earlen * .55)], a * 1.15, (bx, by))[0]
            cv.part(limb([(bx, by), mid, tip], 2, 1.7), FLUFF)
            cv.flat({(round(mid[0]), round(mid[1])), (round((mid[0] + tip[0]) / 2), round((mid[1] + tip[1]) / 2))}, "pink:2")

        for k, a in enumerate(ears):
            if abs(a) <= 60:
                ear(k, a)
        cv.part(fluff(x - rx, y + 1, 2.4, 2.4, seed + 1, 7), FLUFF)
        cv.part(fluff(x, y, rx, ry, seed), FLUFF)
        for k, fx in enumerate((-4, 3)):
            cv.part(ell(x + fx + feet[k], y + ry, 2.6, 1.4), FLUFF)
        for k, a in enumerate(ears):
            if abs(a) > 60:
                ear(k, a)
        ex, ey = round(x + 2 + nx), round(y - 2 + ny)
        eye(cv, ex - 2, ey, look)
        eye(cv, ex + 3, ey, look)
        cv.flat({(ex + 1, ey + 3), (ex + 2, ey + 3)}, "pink:1")
        if mouth:
            cv.flat({(ex + i, ey + j) for i in (0, 1, 2, 3) for j in (4, 5)}, "pink:0")
            cv.flat({(ex + 1, ey + 6), (ex + 2, ey + 6)}, "pink:0")
        if blush:
            cv.flat({(ex - 4, ey + 3), (ex - 3, ey + 3)} | ({(ex + 5, ey + 3)} if blush > 1 else set()), "pink:2" if blush < 2 else "pink:1")

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        if pose == "idle":
            self.bunny(cv, X, Y - 7 - f * .5, 7.5, 6 + f * .5, ears=(-28 - f * 6, 4), seed=f * .4)
        elif pose == "move":
            lift, rx, ry, e = ((0, 8.4, 5.2, -50), (4, 7.2, 6.4, -70), (7, 7, 6.2, -35), (2, 7.6, 6, -10))[f]
            self.bunny(cv, X, Y - ry - 1 - lift, rx, ry, ears=(e, e + 22), seed=f * .5, feet=((-1, 1), (-2, -1), (0, 2), (1, 2))[f])
        elif pose == "wind":        # breathing in: bigger, redder, ears up, and shaking
            rx, ry = ((7.6, 6.2), (8.4, 7), (9.4, 8), (10.2, 9))[f]
            s = (0, 1, -1, 1)[f]
            self.bunny(cv, X + s, Y - ry - 1, rx, ry, "squeezed", ears=((-20, 0), (-10, 8), (-4, 10), (2, 14))[f], nose=(0, -f), seed=f * 1.3, blush=2, earlen=9 + f)
            if f:
                for d in (-1, 1):
                    q = X + d * (rx + 6)
                    cv.thin({(round(q), Y - 8), (round(q + d), Y - 9), (round(q), Y - 10), (round(q + d), Y - 11), (round(q), Y - 12)}, "white:3")
        elif pose == "act":         # and out
            self.bunny(cv, X + 1, Y - 5, 9.4, 4.4 + f * .6, "squeezed", ears=(-62, -84 + f * 8), nose=(3, 1), seed=f, blush=2, mouth=True, earlen=10)
        elif pose == "rest":
            self.bunny(cv, X, Y - 6 + f * .4, 8.2, 5 - f * .4, "shut", ears=(-64 - f * 6, -88 - f * 6), seed=.3, blush=2)
        elif pose == "dizzy":
            s = (-1, 1)[f]
            self.bunny(cv, X + s, Y - 7, 7.5, 6, "dizzy", ears=(-45 * s - 10, -30 * s + 10), seed=f)
        elif pose == "doze":
            self.bunny(cv, X, Y - 5.6 - f * .4, 7.6, 5.4 + f * .5, "shut", ears=(-52, -80), seed=f * .3)
            zed(cv, X + 11, Y - 15 - f * 2)
        elif pose == "gone":        # four balls of fluff that remember having been one
            r = (6.5, 5, 3.4, 1.9)[f]
            d = (2, 6, 10, 13)[f]
            for k, a in enumerate((200, 250, 295, 340)):
                cv.part(fluff(X + d * math.cos(math.radians(a)) * 1.2, Y - 6 + d * math.sin(math.radians(a)) * .8, r, r * .9, k + f, 7), FLUFF)


CHINA = "water:0 ice:1 ice:2 ice:3 white:3"
SHELL = "red:0 orange:1 orange:2 orange:3 yellow:3"


class TeapotCrab(Foe):
    """A hermit in good china. The lid is its shield, and its front door."""
    views = ("side", "down", "up")

    def legs(self, cv, x, y, f, spread=1.0, view="side", folded=False):
        for k in range(3):
            for s in (-1, 1):
                step = (f + k + (s > 0)) % 2
                a = x + s * (4 + k * 1.5)
                if folded:
                    cv.part(limb([(a, y - 4), (a + s * (2 + k), y - 7), (a + s * (1 + k), y - 9)], 1.1, .8), SHELL)
                else:
                    cv.part(limb([(a, y - 5), (a + s * (2.5 + k * 1.3) * spread, y - 5 - step), (a + s * (3 + k * 1.6) * spread, y - .6 - step)], 1.2, .8), SHELL)

    def claw(self, cv, a, b, r=3, shut=False):
        cv.part(limb([a, b], 1.5), SHELL)
        m = ell(b[0], b[1], r, r * .85)
        if not shut:
            d = 1 if b[0] >= a[0] else -1
            m -= {(round(b[0] + d * i), round(b[1] - 1)) for i in range(0, 5)}
        cv.part(m, SHELL)

    def pot(self, cv, x, y, view, tilt=0, steam=-1):
        """(x, y): the middle of the belly."""
        if view == "side":
            h = limb(turn([(x - 7, y - 4), (x - 12, y - 4), (x - 13, y + 1), (x - 7, y + 4)], tilt, (x, y)), 1.3)
            cv.part(h, CHINA)
            cv.part(limb(turn([(x + 7, y + 2), (x + 11, y - 1), (x + 12, y - 6)], tilt, (x, y)), 2.2, 1.5), CHINA)
        belly = ell(x, y, 9.4, 7.6)
        cv.part(belly, CHINA)
        rim = limb(turn([(x - 5, y - 7), (x + 5, y - 7)], tilt, (x, y)), 1.5)
        cv.part(rim, CHINA)
        # a blue band, and a flower where the eye rests
        cv.flat({(a, b) for a, b in belly if round(b - y - (a - x) * math.tan(math.radians(tilt))) == 5}, "water:2")
        if view != "up":
            q = (round(x - 2), round(y + 1)) if view == "side" else (round(x), round(y + 1))
            cv.flat({(q[0] + a, q[1] + b) for a, b in ((0, -1), (0, 1), (-1, 0), (1, 0))}, "water:1")
            cv.dot(q[0], q[1], "yellow:2")
            cv.flat({(q[0] - 3, q[1] + 1), (q[0] + 3, q[1] - 1), (q[0] - 2, q[1] + 2), (q[0] + 2, q[1] - 2)}, "water:3")
        else:
            cv.part(limb([(x, y - 4), (x, y + 5)], 1.5), CHINA)
        if steam >= 0:
            sx, sy = turn([(x + 12, y - 8)], tilt, (x, y))[0] if view == "side" else (x + 6, y - 11)
            for k in range(steam + 1):
                cv.thin({(round(sx + (k % 2) * 1 + k * .6), round(sy - 1 - k * 2)), (round(sx + 1 - (k % 2) + k * .6), round(sy - 2 - k * 2))}, "white:3")

    def eyes(self, cv, x, y, look="open", up=3, apart=3, back=False):
        """On stalks, out of the top of the pot."""
        for s in (-1, 1):
            a = x + s * apart
            cv.part(limb([(a * .5 + x * .5, y), (a, y - up)], 1), SHELL)
            cv.part(ell(a, y - up - 1, 2.3, 2.3), SHELL if back else "ink:1 white:1 white:2 white:3 white:3")
            if back:
                continue
            ax, ay = round(a), round(y - up - 2)
            if look == "dizzy":
                cv.flat({(ax - 1, ay), (ax + 1, ay), (ax, ay + 1), (ax - 1, ay + 2), (ax + 1, ay + 2)}, INK)
            elif look == "shut":
                cv.part(ell(a, y - up - 1, 2.3, 2.3), SHELL, sep=False)
                cv.flat({(ax - 1, ay + 1), (ax, ay + 2), (ax + 1, ay + 1)}, INK)
            else:
                cv.flat({(ax, ay), (ax + 1, ay), (ax, ay + 1), (ax + 1, ay + 1)}, INK)
                if look == "cross":
                    cv.flat({(ax - 2, ay - 2 + (s > 0)), (ax - 1, ay - 1), (ax, ay - 1), (ax + 1, ay - 1), (ax + 2, ay - 2 + (s < 0))}, "red:0")

    def lid(self, cv, x, y, view="side", a=0):
        """side: on edge, like a shield; down: flat towards us; flat: where a lid belongs."""
        if view == "side":
            m = {p for p in ell(x - 1, y, 4.2, 8.2) if p[0] >= x - 1}
            cv.part(m | limb([(x - 1, y - 7), (x - 1, y + 7)], 1.1), CHINA)
            cv.part(ell(x + 4, y, 1.8, 1.8), GOLD)
            cv.flat({(round(x), round(y) + k) for k in (-5, -4, 4, 5)}, "water:2")
        elif view == "down":
            cv.part(ell(x, y, 7, 6.6), CHINA)
            cv.flat({p for p in ell(x, y, 5.4, 5) - ell(x, y, 4.5, 4.1)}, "water:2")
            cv.part(ell(x, y, 2, 2), GOLD)
        else:
            pts = turn([(x - 6, y), (x + 6, y)], a, (x, y))
            cv.part(limb(pts, 1.6), CHINA)
            k = turn([(x, y - 3)], a, (x, y))[0]
            cv.part(limb([turn([(x, y - 1)], a, (x, y))[0], k], 1.7), GOLD)

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        if pose == "gone":          # both hands on its house, and off
            view = "side" if view == "side" else view
        bob = 0
        y = Y - 11
        look = "open"
        if pose in ("idle", "move", "gone", "wind", "act", "rest", "dizzy"):
            bob = (0, -1)[f % 2] if pose in ("idle", "move", "gone") else 0
        if pose == "doze":          # indoors, lid on
            y = Y - 7
            self.pot(cv, X, y, view)
            self.lid(cv, X, y - 9 - f, "flat")
            if f:
                cv.flat({(X - 3, y - 8), (X + 3, y - 8), (X - 2, y - 8), (X + 4, y - 8)}, INK)
            zed(cv, X + 9, y - 14 - f * 2)
            return
        if pose == "wind":          # down on its knees, lid before its face, and it begins to steam
            y += (0, 1, 2, 2)[f]
            s = (0, 0, -1, 1)[f]
            self.legs(cv, X + s, Y, 0, 1.25)
            back = (0, -1, -3, -4)[f] if view == "side" else 0
            self.eyes(cv, X + s + back, y - 7, "cross", 2, back=view == "up")
            self.pot(cv, X + s + back, y, view, -4 * f if view == "side" else 0, steam=f)
            if view == "side":
                self.claw(cv, (X + back + 7, y + 3), (X + 12 + back, y + 3))
                self.lid(cv, X + 15 + back, y + 1)
            elif view == "down":
                self.claw(cv, (X + 7, y + 3), (X + 12 + s, y - f), 3.4)
                self.claw(cv, (X - 7, y + 3), (X - 6, y + 4))
                self.lid(cv, X - 1 + s, y + 4, "down")
            else:
                self.claw(cv, (X + 7, y + 2), (X + 12 + s, y - f), 3.4)
                self.claw(cv, (X - 7, y + 2), (X - 12 + s, y - f), 3.4)
            if f > 1:
                dashes(cv, (X - 20, Y - 1, 3), (X + 17, Y - 1, 3))
            return
        if pose == "act":
            self.legs(cv, X, Y, f, 1.5)
            self.eyes(cv, X - (4 if view == "side" else 0), y - 7, "cross", 3, back=view == "up")
            self.pot(cv, X, y, view, 9 if view == "side" else 0)
            if view == "side":
                self.claw(cv, (X + 7, y + 3), (X + 12, y + 3))
                self.lid(cv, X + 15, y + 1)
                dashes(cv, (X - 22, y - 3, 6), (X - 21, y + 3, 5), (X - 20, y + 8, 4))
            elif view == "down":
                self.claw(cv, (X + 7, y + 3), (X + 13, y + 2 + f), 3.2)
                self.claw(cv, (X - 7, y + 3), (X - 13, y + 3 - f), 3.2)
                self.lid(cv, X, y + 4, "down")
            else:
                self.claw(cv, (X + 7, y + 2), (X + 13, y - 2 + f), 3.2)
                self.claw(cv, (X - 7, y + 2), (X - 13, y - 1 - f), 3.2)
            return
        if pose == "dizzy":         # sat on its back foot, the lid going round on its rim beside it
            s = (-1, 1)[f]
            self.legs(cv, X, Y, f, 1.6)
            self.eyes(cv, X + s, y - 5, "dizzy", 3, 4, back=view == "up")
            self.pot(cv, X, y + 2, view, 6 * s if view == "side" else 0)
            self.claw(cv, (X + 7, y + 4), (X + 11, Y - 3), shut=True)
            self.claw(cv, (X - 7, y + 4), (X - 11, Y - 3), shut=True)
            self.lid(cv, X + 15, Y - 3, "flat", (-14, 14)[f])
            return
        if pose == "rest":
            look, bob = "open", f
        if view == "side" or pose != "gone":
            self.legs(cv, X, Y, f, 1)
        else:
            self.legs(cv, X, Y, f, 1)
        y += bob
        if pose == "gone":
            self.eyes(cv, X, y - 7, "open", 3, back=True)
            self.pot(cv, X, y, view)
            self.claw(cv, (X + 7, y), (X + 7, y - 5), 2.6, True)
            self.claw(cv, (X - 7, y), (X - 7, y - 5), 2.6, True)
            self.lid(cv, X, y - 10 - f % 2, "flat")
            return
        self.eyes(cv, X + (1 if view == "side" else 0), y - 7, look, 3, back=view == "up")
        self.pot(cv, X, y, view)
        drop = 3 if pose == "rest" else 0
        if view == "side":
            self.claw(cv, (X + 7, y + 3), (X + 11, y + 4))
            self.lid(cv, X + 14, y + drop)
        elif view == "down":
            self.claw(cv, (X + 7, y + 3), (X + 11, y + 2), 3)
            self.claw(cv, (X - 6, y + 3), (X - 9, y + 5))
            self.lid(cv, X - 5, y + 4 + drop, "down")
        else:
            self.claw(cv, (X + 7, y + 2), (X + 11, y + 1), 3)
            self.claw(cv, (X - 7, y + 2), (X - 11, y + 3), 3)


CLOTH = "purple"
LINING = "purple:0 pink:0 pink:1 pink:1.5 pink:2"
HOOK = "wood:0 wood:2 wood:3 wood:4 wood:4"
STEEL = "ink:0 stone:1 stone:2 stone:3 stone:4"


class Brollybat(Foe):
    """It hung upside down in a stand for seven years, and liked it."""
    UP = 13         # how high it flies

    def face(self, cv, x, y, look="open", mouth=False):
        eye(cv, x - 3, y, look)
        eye(cv, x + 2, y, look)
        if mouth:
            cv.flat({(x - 1, y + 4), (x, y + 4), (x + 1, y + 4)}, INK)
            cv.flat({(x - 1, y + 5), (x + 1, y + 5)}, WHITE)
        else:
            cv.flat({(x - 1, y + 4), (x + 1, y + 4)}, WHITE)

    def body(self, cv, x, y, look="open", mouth=False, ears=0):
        """The furled middle: a spike, two ears, a face, and the crook for feet. (x, y): between the eyes."""
        cv.part(limb([(x, y + 7), (x, y + 11), (x + 2, y + 13), (x + 4, y + 12), (x + 4, y + 10)], .9), HOOK)
        cv.part(limb([(x, y - 5), (x, y - 8)], .8, .5), STEEL)
        for s in (-1, 1):
            cv.part(limb([(x + s * 3, y - 3), (x + s * (4 + ears), y - 7 + ears)], 1.7, .6), CLOTH)
        cv.part(spans(x, y - 5, [5, 9, 11, 11, 11, 11, 11, 9, 9, 7, 7, 5, 3]), CLOTH)
        self.face(cv, x, y - 2, look, mouth)

    def wing(self, cv, x, y, s, span, rise, drop=7):
        """One side of the cover: three ribs and the cloth between, scalloped below."""
        root, low = (x + s * 2, y - 3), (x + s * 3, y + 6)
        tips = [(x + s * span, y - rise), (x + s * span * .86, y - rise * .45 + drop * .6), (x + s * span * .52, y + drop - rise * .1)]
        edge = [root]
        for a, b in zip(tips, tips[1:] + [low]):
            edge += [a, ((a[0] + b[0]) / 2 - s * 1.2, (a[1] + b[1]) / 2 - 2)]
        m = poly(edge + [low])
        cv.part(m, CLOTH)
        for t in tips:
            cv.thin({p for p in limb([root, t], .3) if p in m}, "purple:0")
            cv.part(ell(t[0], t[1], .8, .8), STEEL, sep=False)

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot
        y = Y - self.UP - 9
        if pose in ("idle", "move"):
            k = f * 2 if pose == "idle" else f
            rise, span, by = ((8, 15, 0), (1, 16, -1), (-7, 12, -2), (0, 14, -1))[k]
            y += by
            for s in (-1, 1):
                self.wing(cv, X, y, s, span, rise)
            self.body(cv, X, y)
        elif pose == "wind":        # fwup: the whole cover opens behind it, a good deal larger than one expected
            r = (8, 13, 16.5, 17.5)[f]
            y -= (0, 1, 2, 2)[f]
            pts = []
            for k in range(8):
                a = math.radians(k * 45 + 22.5)
                b = math.radians(k * 45 + 45)
                pts += [(X + r * math.cos(a), y + r * .95 * math.sin(a)), (X + r * .83 * math.cos(b), y + r * .79 * math.sin(b))]
            m = poly(pts)
            cv.part(m, LINING)
            for k in range(8):
                a = math.radians(k * 45 + 22.5)
                t = (X + r * math.cos(a), y + r * .95 * math.sin(a))
                cv.thin({p for p in limb([(X, y), t], .3) if p in m}, "purple:0")
                cv.part(ell(*t, .9, .9), STEEL, sep=False)
            self.body(cv, X, y, "cross" if f else "open", f > 0, ears=-1 if f else 0)
        elif pose == "act":         # shut tight, spike first
            y = Y - 12 + f * 2
            cv.part(limb([(X - 10, y), (X - 16, y), (X - 18, y - 2), (X - 17, y - 5)], .9), HOOK)
            cv.part(limb([(X + 12, y), (X + 17, y)], .9, .4), STEEL)
            for s in (-1, 1):
                cv.part(limb([(X + 2, y + s * 3), (X - 9, y + s * 6), (X - 13, y + s * (7 - f))], 1.8, .6), CLOTH)
            m = limb([(X - 10, y), (X + 3, y)], 3, 4.8) | limb([(X + 3, y), (X + 12, y)], 4.8, 1.2)
            cv.part(m, CLOTH)
            cv.thin({(X - 10 + i, y + (2 if i % 5 < 2 else 3)) for i in range(11)}, "purple:0")
            eye(cv, X + 3, y - 2, "cross")
            eye(cv, X + 7, y - 2, "cross")
            dashes(cv, (X - 22, y - 7, 6), (X - 21, y + 5, 5))
        elif pose == "rest":        # down on the floor like a tent, breathing hard
            y = Y - 9 + f
            self.tent(cv, X, y, Y, "shut" if f else "open", 15 - f)
        elif pose == "dizzy":
            s = (-1, 1)[f]
            y += 7
            for d in (-1, 1):
                self.wing(cv, X + s, y, d, 11, -3 - 4 * s * d)
            self.body(cv, X + s, y, "dizzy", ears=2)
        elif pose == "doze":        # the right way up, for an umbrella: hanging from nothing by its crook
            y = Y - 20 + f
            cv.part(limb([(X, y - 7), (X, y - 13), (X + 2, y - 15), (X + 5, y - 14), (X + 5, y - 11)], .9), HOOK)
            cv.part(limb([(X, y + 11), (X, y + 14)], .8, .5), STEEL)
            m = spans(X, y - 8, [5, 9, 11, 11, 11, 11, 11, 11, 9, 9, 9, 7, 7, 7, 5, 5, 3, 3, 1])
            cv.part(m, CLOTH)
            cv.thin({(X - 2, y + k) for k in range(1, 8)} | {(X + 2, y + k) for k in range(2, 9)}, "purple:0")
            eye(cv, X - 3, y - 5, "shut")
            eye(cv, X + 2, y - 5, "shut")
            zed(cv, X + 9, y - 12 - f * 2)
        elif pose == "gone":        # rolled, buttoned, and stood in the corner
            if f == 0:
                self.tent(cv, X, Y - 9, Y, "glad", 12)
                return
            cv.part(limb([(X, Y - 20), (X, Y - 25), (X + 2, Y - 27), (X + 5, Y - 26), (X + 5, Y - 23)], .9), HOOK)
            cv.part(limb([(X, Y - 3), (X, Y - 1)], .8, .5), STEEL)
            w = (2, 0, 0)[f - 1]
            m = limb([(X, Y - 18), (X, Y - 5)], 4.4 + w, 1.4)
            cv.part(m, CLOTH)
            cv.thin({(X - 1, Y - 14 + k) for k in range(9)}, "purple:0")
            if f > 1:
                cv.part(rows(Y - 13, [(X - 4, X + 3)] * 2), GOLD, sep=False, clip=m)
                eye(cv, X - 2, Y - 19, "glad")
                eye(cv, X + 2, Y - 19, "glad")
            if f == 3:
                cv.thin({(X + 8, Y - 15), (X + 7, Y - 14), (X + 9, Y - 14), (X + 8, Y - 13), (X + 8, Y - 14)}, "yellow:3")

    def tent(self, cv, x, y, floor, look, half):
        cv.part(limb([(x, y - 8), (x, y - 12)], .8, .5), STEEL)
        pts = [(x - half, floor - 2), (x - half * .78, y - 1), (x - half * .4, y - 6), (x, y - 8), (x + half * .4, y - 6), (x + half * .78, y - 1), (x + half, floor - 2)]
        low = [(x + half * .66, floor - 4), (x + half * .33, floor - 1), (x, floor - 4), (x - half * .33, floor - 1), (x - half * .66, floor - 4)]
        m = poly(pts + low)
        cv.part(m, CLOTH)
        for q in (-half * .33, half * .33):
            cv.thin({p for p in limb([(x, y - 8), (x + q * .8, y - 3), (x + q, floor - 1)], .3) if p in m}, "purple:0")
        eye(cv, x - 2, y - 2, look)
        eye(cv, x + 3, y - 2, look)
        cv.flat({(x, y + 2), (x + 2, y + 2)}, WHITE)


OAK = "wood:0 wood:1 wood:2 wood:3 wood:4"
OLD = "wood:0 wood:0.5 wood:1 wood:2 wood:3"
DARK = "ink:0 ink:0 ink:0 ink:1 ink:1"


def warp(cv, back, clip=None):
    """Everything on the canvas moved: `back` says for a new pixel which old one to take."""
    px, own = {}, {}
    for y in range(cv.h):
        for x in range(cv.w):
            p = back(x, y)
            p = (math.floor(p[0] + .5), math.floor(p[1] + .5))
            if p in cv.px and (clip is None or y <= clip):
                px[x, y], own[x, y] = cv.px[p], cv.own.get(p)
    cv.px, cv.own = px, own


def tip(cv, a, about):
    """Tipped over by a degrees, clockwise."""
    warp(cv, lambda x, y: turn([(x, y)], -a, about)[0])


class OldWardrobe(Foe):
    """Nobody has hung anything in it for seven years. The frieze has eyes, the doors are its arms, and the drawer is its mouth."""
    size, foot = (152, 136), (76, 76)
    views = ("side", "down", "up")
    without = ("wind", "act")
    more = ("wind_slam", "act_slam", "wind_hangers", "act_hangers", "wind_sitdown", "act_sitdown", "rest_sitdown", "act_spill")

    def box(self, cv, x0, x1, y0, y1, r=OAK, **k):
        m = rows(y0, [(x0, x1)] * (y1 - y0 + 1))
        cv.part(m, r, **k)
        return m

    def leaf(self, cv, hx, s, width, a, y0, y1):
        """One door. hx: its hinge, s: -1 left, 1 right, a: 0 shut, 90 pointing at us, 180 flat out to its side."""
        k, q = math.cos(math.radians(a)), math.sin(math.radians(a))
        fx, d = hx - s * width * k, 4 * q
        if abs(fx - hx) < 1.5:
            fx = hx + (1.5 if fx >= hx else -1.5)
        inside_out = k < 0
        m = poly([(hx, y0), (fx, y0 + d), (fx, y1 + d * 1.3), (hx, y1)])
        cv.part(m, OLD if inside_out else OAK)
        n = abs(fx - hx)
        if n > 5:
            t = lambda u, v: (hx + (fx - hx) * u, y0 + d * u + (y1 - y0 + d * .3 * u) * v)  # noqa: E731
            for v0, v1 in ((.1, .44), (.56, .9)):
                panel = poly([t(.22, v0), t(.78, v0), t(.78, v1), t(.22, v1)])
                cv.part(panel, OLD if not inside_out else DARK.replace("ink:1", "wood:0"), sep=False)
        if not inside_out:
            kx, ky = round(fx + (hx - fx) * .12), round((y0 + y1) / 2 + d)
            cv.flat({(kx, ky), (kx, ky + 1)}, "yellow:2")
            cv.dot(kx, ky, "yellow:3")

    def things(self, cv, x0, x1, y0, y1, full=1.0, sock=False, shake=0):
        """The rail and what hangs on it."""
        m = self.box(cv, x0, x1, y0, y1, DARK, sep=False)
        cv.flat({(x, y0 + 2) for x in range(x0, x1 + 1)}, "stone:2")
        if sock:
            c = (x0 + x1) // 2
            cv.part(rows(y0 + 4, [(c - 2, c + 1)] * 6 + [(c - 2, c + 4)] * 3), "red", clip=m)
            cv.part(rows(y0 + 4, [(c - 2, c + 1)] * 2), GOLD, sep=False)
            return
        w = x1 - x0 + 1
        for i, (ramp_, long) in enumerate((("teal", 12), ("pink", 9), ("yellow", 13), ("water", 10), ("purple", 12))):
            a = x0 + 1 + round(i * (w - 1) / 5) + (shake if i % 2 else -shake)
            n = max(2, round((w - 1) / 5) - 1)
            if i / 5 < full:
                cv.part(rows(y0 + 3, [(a + n // 2, a + n // 2)] + [(a, a + n - 1)] * long), ramp_, clip=m)
            elif shake == 0:
                cv.flat({(a, y0 + 4), (a + 1, y0 + 3), (a + 2, y0 + 4)}, "wood:3", clip=m)

    def eyes(self, cv, x, y, gap, look, aim=0):
        """Two lamps in the frieze; (x, y) is between them."""
        for s in (-1, 1):
            c = x + s * gap - (s > 0)
            if look in ("shut", "glad", "dizzy"):
                cv.part(ell(c + .5, y + .5, 3.2, 2.8), OLD if look != "dizzy" else "ink:0 white:1 white:2 white:3 white:3", sep=False)
                eye(cv, c, y - 1, look)
                continue
            cv.part(ell(c + .5, y + .5, 3.4, 3), "wood:0 yellow:1 yellow:2 yellow:3 white:3", sep=False)
            cv.flat({(c + i + aim, y + j) for i in (0, 1) for j in (-1, 0, 1, 2)}, INK)
            if look == "cross":         # a lid that slopes down to the middle
                for i in range(-3, 5):
                    d = (i if s < 0 else 1 - i) * .5
                    cv.flat({(c + i, y - 3 + j) for j in range(0, max(1, round(2.2 + d)))}, "wood:1")
            elif look == "tired":
                cv.flat({(c + i, y - 3 + j) for i in range(-3, 5) for j in range(0, 4)}, "wood:2")
            elif look == "wide":
                cv.dot(c + aim, y - 1, WHITE)

    def front(self, cv, x, y, a=(0, 0), look="open", drawer=0, h=0, full=1.0, sock=False, shake=0, aim=0, tongue=False):
        """(x, y): the middle of its feet. h: how much taller than it is."""
        for s in (-1, 1):
            cv.part(limb([(x + s * 15 - .5, y - 4), (x + s * 16 - .5, y - 1)], 2.2, 2.4), OLD)
        t = y - 47 - h
        self.box(cv, x - 19, x + 18, t, y - 4)
        self.box(cv, x - 17, x + 16, t + 5, t + 14, OLD, sep=False)
        self.eyes(cv, x, t + 9, 8, look, aim)
        if max(a) > 8:
            self.things(cv, x - 17, x + 16, t + 17, y - 14, full, sock, shake)
        else:
            self.box(cv, x - 17, x + 16, t + 17, y - 14, DARK, sep=False)
        # the drawer, and what hangs out of it
        self.box(cv, x - 15, x + 14, y - 11 + drawer, y - 6 + drawer, OAK if drawer else OLD)
        cv.flat({(x + i, y - 8 + drawer) for i in range(-3, 3)}, "yellow:1")
        cv.flat({(x + i, y - 9 + drawer) for i in (-3, 2)}, "yellow:2")
        if tongue:
            cv.part(rows(y - 9 + drawer, [(x + 5, x + 8)] * 6 + [(x + 4, x + 9), (x + 5, x + 8), (x + 6, x + 7)]), "red")
        # the cornice, with a shell in the middle that has lost a piece
        cv.part(rows(t - 5, [(x - 10, x + 9), (x - 17, x + 16), (x - 22, x + 21), (x - 22, x + 21), (x - 21, x + 20)]), OAK)
        cv.part(ell(x - .5, t - 5, 5, 3.4), GOLD)
        cv.flat({(x - 3, t - 5), (x - 1, t - 7), (x + 1, t - 7), (x - 1, t - 5), (x + 2, t - 5)}, "yellow:0")
        for s, q in ((-1, a[0]), (1, a[1])):
            self.leaf(cv, x + s * 18 - (s > 0), s, 17, q, t + 17, y - 14)

    def back(self, cv, x, y, a=0, h=0):
        for s in (-1, 1):
            if a > 90:
                self.leaf(cv, x + s * 18 - (s > 0), s, 17, a, y - 31 - h, y - 14)
        for s in (-1, 1):
            cv.part(limb([(x + s * 15 - .5, y - 4), (x + s * 16 - .5, y - 1)], 2.2, 2.4), OLD)
        t = y - 47 - h
        m = self.box(cv, x - 19, x + 18, t, y - 4, OLD)
        for q in range(-13, 18, 6):
            cv.flat({(x + q, v) for v in range(t, y - 3)}, "wood:0", clip=m)
        self.box(cv, x - 19, x + 18, y - 30 - h, y - 26 - h, OAK)
        self.box(cv, x - 19, x + 18, y - 12, y - 8, OAK)
        for q in (-16, 15):
            for v in (y - 28 - h, y - 10):
                cv.dot(x + q, v, "stone:3")
        cv.part(rows(y - 22, [(x - 7, x + 1)] * 6), CREAM)          # somebody's label; no text in pictures
        cv.flat({(x - 5 + i, y - 20 + j) for j in (0, 2) for i in range(0, 6 - j)}, "sand:0")
        cv.part(rows(t - 5, [(x - 10, x + 9), (x - 17, x + 16), (x - 22, x + 21), (x - 22, x + 21), (x - 21, x + 20)]), OAK)

    def side(self, cv, x, y, a=0, look="open", drawer=0, h=0, full=1.0, sock=False, shake=0, tongue=False):
        """Three quarters from its left: a broad flank, and a narrow front that looks to the right."""
        for q in (-12, 2, 14):
            cv.part(limb([(x + q, y - 4), (x + q + (1 if q > 0 else 0), y - 1)], 2.1, 2.3), OLD)
        t = y - 47 - h
        self.box(cv, x - 15, x - 1, t, y - 4, OLD)
        for v0, v1 in ((t + 6, t + 21), (t + 25, y - 8)):
            self.box(cv, x - 12, x - 4, v0, v1, "wood:0 wood:0 wood:0.5 wood:1 wood:2", sep=False)
        self.box(cv, x, x + 17, t, y - 4)
        self.box(cv, x + 1, x + 16, t + 5, t + 14, OLD, sep=False)
        self.eyes(cv, x + 9, t + 9, 4, look, 1)
        if a > 8:
            self.things(cv, x + 2, x + 16, t + 17, y - 14, full, sock, shake)
        self.box(cv, x + 2 + drawer, x + 15 + drawer, y - 11 + drawer // 2, y - 6 + drawer // 2, OAK if drawer else OLD)
        cv.flat({(x + 7 + i + drawer, y - 8 + drawer // 2) for i in range(4)}, "yellow:1")
        if tongue:
            cv.part(rows(y - 8 + drawer // 2, [(x + 11 + drawer, x + 13 + drawer)] * 5 + [(x + 10 + drawer, x + 14 + drawer), (x + 11 + drawer, x + 13 + drawer)]), "red")
        cv.part(rows(t - 5, [(x - 10, x + 12), (x - 15, x + 17), (x - 18, x + 20), (x - 18, x + 20), (x - 17, x + 19)]), OAK)
        cv.part(ell(x + 9, t - 5, 3.4, 3.2), GOLD)
        cv.flat({(x + 8, t - 6), (x + 10, t - 6), (x + 9, t - 4)}, "yellow:0")
        self.leaf(cv, x + 1, -1, 8, a, t + 17, y - 14)
        self.leaf(cv, x + 17, 1, 8, a, t + 17, y - 14)

    def fallen(self, cv, view, f=0, look="dizzy", up=0):
        """On its front, the doors flat out to both sides on the floor."""
        X, Y = self.foot
        if view == "side":
            self.side(cv, X, Y - 1)
            tip(cv, 90, (X, Y - 1))
            warp(cv, lambda x, y: (x, y + up))
            cv2 = Canvas(*self.size)
            for y0, d in ((Y - 14, -1), (Y + 15, 1)):
                cv2.part(poly([(X + 15, y0), (X + 33, y0), (X + 30 + d * 4, y0 + d * 9), (X + 12 + d * 4, y0 + d * 9)]), OLD)
            cv.under(cv2)
        else:
            self.back(cv, X, Y, 180 if view == "up" else 0)
            if view == "down":                          # it lies towards us: feet at the back, cornice in front
                warp(cv, lambda x, y: (x, 2 * Y - y - 4))
                cv2 = Canvas(*self.size)
                for s in (-1, 1):
                    hx = X + s * 18 - (s > 0)
                    cv2.part(poly([(hx, Y + 11), (hx + s * 17, Y + 15), (hx + s * 17, Y + 33), (hx, Y + 29)]), OLD)
                    cv2.part(poly([(hx + s * 4, Y + 15), (hx + s * 13, Y + 17), (hx + s * 13, Y + 29), (hx + s * 4, Y + 27)]), DARK.replace("ink:1", "wood:0"), sep=False)
                cv.under(cv2)

    def draw(self, cv, pose, f, n, view):
        X, Y = self.foot

        def stand(a=0, look="open", roll=0, dx=0, dy=0, **k):
            a = a if isinstance(a, tuple) else (a, a)
            if view == "down":
                self.front(cv, X + dx, Y + dy, a, look, **k)
            elif view == "side":
                self.side(cv, X + dx, Y + dy, a[1], look, **{q: v for q, v in k.items() if q != "aim"})
            else:
                self.back(cv, X + dx, Y + dy, a[1], k.get("h", 0))
            if roll:
                tip(cv, roll, (X + (14 if roll > 0 else -14), Y))
        if pose == "idle":
            stand(h=f, a=f * 6)
        elif pose == "move":        # one foot, and then the other
            stand(roll=(-5, 0, 5, 0)[f], dy=(0, -1, 0, -1)[f], a=(10, 4, 10, 4)[f])
        elif pose == "wind_slam":   # holds its doors shut, draws itself up, and trembles with it
            stand(look="cross", h=(1, 3, 5, 6)[f], dx=(0, 0, -1, 1)[f], a=0, drawer=f // 2)
            if f and view != "side":
                for s in (-1, 1):
                    q = X + s * (26 + f * 2)
                    cv.thin({(q, Y - 30 + j * 6 + i) for j in range(3) for i in range(3)} | {(q - s * 3, Y - 27 + j * 6 + i) for j in range(2) for i in range(3)}, "white:3")
            elif f:
                cv.thin({(X + 25 + f, Y - 30 + j * 6 + i) for j in range(3) for i in range(3)}, "white:3")
        elif pose == "act_slam":    # BANG
            stand(look="wide", a=(150, 176)[f], h=-2, drawer=3)
        elif pose == "wind_hangers":    # opens up, and something rattles on the rail
            stand(look="cross", a=(25, 55, 80, 96)[f], shake=f % 2, dx=-(f == 3), h=f // 2)
        elif pose == "act_hangers":
            stand(look="cross", a=(118, 110)[f], full=.4, dy=0, h=-1, drawer=2)
        elif pose == "wind_sitdown":    # back on its heels, further than is wise
            q = (3, 7, 11, 13)[f]
            if view == "side":
                stand(look="wide", roll=-q, a=f * 4)
            else:
                stand(look="wide", h=0, a=f * 4)
                up, lift = view == "down", q * .55
                # its front comes off the floor: lower edge up, top away from us
                warp(cv, (lambda x, y: (X + (x - X) * (1 + (Y - y) * q * .00035), Y - (Y - lift - y) * (1 + q * .012))) if up else
                     (lambda x, y: (X + (x - X) * (1 - (Y - y) * q * .0003), Y - (Y - y) * (1 - q * .008))))
                if up:
                    cv.part(rows(round(Y - lift), [(X - 17, X + 16)] * max(1, round(lift) - 1)), DARK, sep=False)
            dashes(cv, (X - 26, Y - 1, 4), (X + 24, Y - 1, 4))
        elif pose == "act_sitdown":
            if f == 0 and view == "side":
                self.side(cv, X, Y, 20, "wide")
                tip(cv, 48, (X + 14, Y))
            elif f == 0:
                stand(look="wide", a=20, h=0)
                k = 1.18 if view == "down" else .8
                warp(cv, lambda x, y: (X + (x - X) / (1.12 if view == "down" else .94), Y - (Y + (14 if view == "down" else -6) - y) / k))
            else:
                self.fallen(cv, view)
        elif pose == "rest_sitdown":
            self.fallen(cv, view, f, up=f)
        elif pose == "act_spill":
            stand(look="wide", a=(130, 165)[f], full=(.6, 0)[f], drawer=5, tongue=True)
        elif pose == "rest":        # out of breath, a tie hanging out
            stand(look="tired", a=28 + f * 10, drawer=4 + f, tongue=True, h=-f)
        elif pose == "dizzy":
            s = (-1, 1)[f]
            stand(look="dizzy", a=(40 + 25 * s, 40 - 25 * s), roll=4 * s, drawer=3)
        elif pose == "doze":
            stand(look="shut", h=f)
            zed(cv, X + 22, Y - 56 - f * 2)
        elif pose == "gone":        # one sock on the rail, and the doors, softly
            stand(look="glad" if f else "open", a=(120, 90, 35, 0)[f], sock=True)


FOES = {"odd_sock": OddSock(), "dust_bunny": DustBunny(), "teapot_crab": TeapotCrab(), "brollybat": Brollybat(), "old_wardrobe": OldWardrobe()}
