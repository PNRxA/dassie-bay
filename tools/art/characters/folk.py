"""Poses, the shared frame pipeline and the three player bodies (dinosaur, seal, hyrax)."""
from dataclasses import dataclass, replace

from kit import (INK, WHITE, Canvas, Image, col, ell, grid, limb, mirror, mix, move, ramp, rows, shifted, spans,
                 submerge)

DIRS = ("down", "up", "side")


@dataclass
class Pose:
    kind: str = "idle"
    f: int = 0
    hop: int = 0        # whole body, negative = up
    by: int = 0         # torso drop (breath, crouch)
    hy: int = 0         # extra head drop
    sx: int = 0         # sway: pixels to the right (front/back) or lean forward (side)
    fl: int = 0         # left / right foot lift
    fr: int = 0
    na: int = 0         # side: near / far foot travel
    nl: int = 0         # side: near / far foot lift
    fa: int = 0
    fal: int = 0
    arm: str = "down"
    eye: str = "open"
    mouth: bool = False
    wag: int = 0


POSES = [
    Pose(),
    Pose(by=1, eye="shut", wag=1),
    # walk: contact, passing, contact, passing
    Pose("walk", 0, by=1, sx=-1, fr=2, na=3, fa=-3, fal=1, arm="fwd", wag=-1),
    Pose("walk", 1, hop=-1, nl=1, na=0, fa=0, fal=0, arm="down"),
    Pose("walk", 2, by=1, sx=1, fl=2, na=-3, nl=1, fa=3, arm="back", wag=1),
    Pose("walk", 3, hop=-1, na=0, fa=0, fal=1, arm="down"),
    Pose("swim", 0, arm="paddle0"),
    Pose("swim", 1, arm="paddle1", wag=1),
    Pose("swim", 2, arm="paddle2"),
    Pose("swim", 3, arm="paddle1", wag=-1),
    Pose("act", 0, hop=0, arm="up", sx=-1, na=-1, fa=1),
    Pose("act", 1, by=1, arm="mid", sx=1, na=2, fa=-2, eye="squint"),
    Pose("act", 2, by=2, hy=1, arm="low", sx=2, na=2, fa=-2, eye="squint"),
    Pose("sit", 0),
    Pose("sleep", 0, eye="shut"),
    Pose("sing", 0, hop=0, hy=-1, arm="cheer", eye="happy", mouth=True),
]

# (x, y) of a hand per arm pose, relative to the shoulder; x grows outwards (front) or forwards (side)
ARM_FRONT = {"down": (2, 4), "fwd": (2, 3), "back": (2, 5), "up": (2, -5), "mid": (4, 0), "low": (3, 4),
             "cheer": (4, -4), "lap": (0, 4), "paddle0": (4, 1), "paddle1": (5, 0), "paddle2": (4, -1)}
ARM_SIDE = {"down": (1, 4), "fwd": (4, 3), "back": (-2, 4), "up": (0, -5), "mid": (5, -1), "low": (4, 4),
            "cheer": (4, -4), "lap": (4, 2), "paddle0": (4, 1), "paddle1": (3, 3), "paddle2": (0, 3)}


class Folk:
    """A character. Subclasses draw front/back/side/sleep on a Canvas and record anchors."""
    size = 32
    sink = 7            # swim depth
    waterline = 25
    eye_dark = "ink:0"

    def __init__(self, fur, belly, accent, **kw):
        self.fur, self.belly, self.accent = fur, belly, accent
        self.__dict__.update(kw)

    # -- pipeline
    def frame(self, d, i):
        p = POSES[i]
        self.cx, self.g = self.size // 2, self.size - 4
        self.an = {}
        cv = Canvas(self.size)
        if p.kind == "sleep":
            self.sleep(cv, d, p)
        else:
            getattr(self, {"down": "front", "up": "back", "side": "side"}[d])(cv, p)
        for q in [q for q in cv.px if q[1] > self.g]:    # nothing pokes through the ground
            del cv.px[q]
        im = cv.finish().image()
        dy = p.hop
        if p.kind == "swim":
            bob = (0, 1, 0, -1)[p.f]
            dy = self.sink + bob
            im = submerge(im, dy, self.waterline, p.f)
        elif dy:
            im = shifted(im, 0, dy)
        an = {k: ([v[0], v[1] + dy] if v else None) for k, v in self.an.items()}
        return im, an

    def sheet(self):
        im = Image.new("RGBA", (self.size * 16, self.size * 3))
        anchors = {}
        for r, d in enumerate(DIRS):
            for i in range(16):
                f, an = self.frame(d, i)
                im.paste(f, (i * self.size, r * self.size))
                for k in ("head", "neck", "back", "hand"):
                    anchors.setdefault(k, [[], [], []])[r].append(an.get(k))
        return im, anchors

    # -- shared bits
    def eye(self, cv, x, y, p, w=3, h=4, side=False, line=None):
        """Big shiny eye with its top left at (x, y)."""
        lid = line or mix(ramp(self.fur)[0], INK, .5)
        if p.eye == "shut":
            cv.flat({(x + i, y + h - 1) for i in range(w)} | ({(x - 1, y + h - 2), (x + w, y + h - 2)} if w < 4 else
                    {(x, y + h - 2), (x + w - 1, y + h - 2)}), lid)
            return
        if p.eye == "happy":
            cv.flat({(x + i, y + 1) for i in range(1, w - 1)} | {(x, y + 2), (x + w - 1, y + 2)} if w > 3 else
                    {(x + i, y + 1) for i in range(w)} | {(x - 1, y + 2), (x + w, y + 2)}, lid)
            return
        top = 1 if p.eye == "squint" else 0
        m = {(x + i, y + j) for i in range(w) for j in range(top, h)}
        if w > 3:
            m -= {(x, y + top), (x + w - 1, y + top), (x, y + h - 1), (x + w - 1, y + h - 1)}
        cv.flat(m, self.eye_dark)
        if w > 3:
            cv.flat({(x + 1, y + 1)}, WHITE)
            cv.flat({(x + w - 2, y + h - 1)}, "ink:2")
        else:
            cv.flat({(x, y + top)}, WHITE)
            if w > 2:
                cv.flat({(x + w - 1, y + h - 1)}, "ink:2")

    def limb_to(self, cv, sx, sy, table, name, out=1, r0=1.6, r1=1.3, fur=None, k=1.0):
        dx, dy = table[name]
        hx, hy = sx + out * dx * k, sy + dy * k
        cv.part(limb([(sx, sy), (hx, hy)], r0, r1), fur or self.fur)
        return round(hx), round(hy)


# ------------------------------------------------------------------------------------- dinosaur
class Dino(Folk):
    HEAD = [8, 12, 14, 16, 16, 16, 16, 18, 18, 18, 16, 12]
    SIDE = [(12, 19), (10, 21), (9, 22), (8, 23), (8, 24), (8, 26), (8, 27), (8, 27), (8, 27), (8, 27), (9, 26),
            (11, 23)]
    BODY = [8, 10, 12, 12, 14, 14, 14, 14, 12, 10]
    SBODY = [(11, 18), (10, 19), (9, 19), (9, 20), (8, 21), (8, 21), (8, 21), (8, 21), (9, 20), (10, 19)]
    top = 5             # y of the head's first row

    def spikes_front(self, cv, x, y):
        cv.part(spans(x, y - 3, [2, 4, 6, 6]), self.accent)

    def spikes_side(self, cv, x, y):
        """Little rounded plates down the back of the head."""
        for a, b in ((x + 15, y - 1), (x + 10, y + 1), (x + 7, y + 6)):
            cv.part(ell(a, b, 1.9, 1.9), self.accent)

    def face_front(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(spans(x, y + 7, [10, 14, 14, 12]), self.belly, sep=False, light=-.7, dark=.75)
        cv.flat({(x - 2, y + 7), (x + 1, y + 7)}, fur[0])
        for s in (-1, 1):
            self.eye(cv, x - 7 if s < 0 else x + 4, y + 3, p)
            cv.flat({(x - 8 + i if s < 0 else x + 6 + i, y + 8) for i in range(2)}, "pink:2")
        if p.mouth:
            cv.flat(spans(x, y + 9, [6, 6, 4]), "red:0")
            cv.flat(spans(x, y + 11, [4]), "pink:2")
        else:
            cv.flat({(x - 3, y + 9), (x + 2, y + 9)} | {(x + i, y + 10) for i in range(-2, 2)}, mix(fur[0], fur[1], .4))

    def face_side(self, cv, x, y, p):
        fur = ramp(self.fur)
        cv.part(rows(y + 7, [(23, 27), (21, 27), (19, 27), (18, 26), (18, 23)], x), self.belly, sep=False,
                clip=set(cv.px), light=-.7, dark=.75)
        self.eye(cv, x + 18, y + 3, p)
        cv.flat({(x + 26, y + 6)}, fur[0])
        cv.flat({(x + 17, y + 8), (x + 16, y + 8)}, "pink:2")
        if p.mouth:
            cv.flat(rows(y + 9, [(22, 27), (22, 26), (23, 25)], x), "red:0")
            cv.flat(rows(y + 11, [(23, 25)], x), "pink:2")
        else:
            cv.flat({(x + i, y + 9) for i in range(22, 26)} | {(x + 21, y + 8)}, mix(fur[0], fur[1], .4))

    def feet_front(self, cv, x, p):
        if p.kind == "sit":
            for s in (-1, 1):
                cv.part(spans(x + s * 5, self.g - 3, [4, 6, 6, 4]), self.fur)
                cv.part(spans(x + s * 5, self.g - 2, [2, 4, 2]), self.belly, sep=False)
            return
        for s, l in ((-1, p.fl), (1, p.fr)):
            cv.part(spans(x + s * 4, self.g - 3 - l, [4, 6, 6, 6]), self.fur)
            cv.flat({(x + s * 4 + i, self.g - l) for i in (-2, 0, 2) if -3 <= i <= 2}, ramp(self.belly)[3])

    def front(self, cv, p):
        g, x = self.g, self.cx + p.sx // 1
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        hy = self.top + by + p.hy
        w = p.wag
        cv.part(limb([(16, g - 5), (22, g - 2), (27, g - 4), (29, g - 8 - w)], 3, 1), self.fur)
        cv.part(spans(x, g - 11 + by, self.BODY[: 11 - by]), self.fur)
        cv.part(spans(x, g - 10 + by, [6, 8, 8, 10, 10, 10, 10, 8, 6][: 9 - by]), self.belly, sep=False, light=-.75, dark=.5)
        self.feet_front(cv, self.cx, p)
        arm = "lap" if sit else p.arm
        for s in (-1, 1):
            a = arm
            if p.kind == "act":
                a = p.arm if s > 0 else "down"
            if p.kind == "walk":
                a = {"fwd": ("fwd", "back"), "back": ("back", "fwd")}.get(arm, ("down", "down"))[s > 0]
            h = self.limb_to(cv, x + s * 6 - (s < 0), g - 9 + by, ARM_FRONT, a, s)
            if s > 0:
                self.an["hand"] = [h[0], h[1]]
        hx = x + (p.sx if p.kind == "walk" else 0) * 0
        self.spikes_front(cv, hx, hy)
        cv.part(spans(hx, hy, self.HEAD), self.fur)
        self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy], neck=[hx, hy + 12], back=[hx, hy + 14])

    def back(self, cv, p):
        g, x = self.g, self.cx - p.sx
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        hy = self.top + by + p.hy
        for s, l in ((-1, p.fr), (1, p.fl)):
            cv.part(spans(self.cx + s * (5 if sit else 4), g - 3 - l, [4, 6, 6, 6]), self.fur)
        arm = "lap" if sit else p.arm
        for s in (-1, 1):
            a = arm
            if p.kind == "act":
                a = p.arm if s < 0 else "down"
            h = self.limb_to(cv, x + s * 6 - (s < 0), g - 9 + by, ARM_FRONT, a, s)
            if s < 0:
                self.an["hand"] = [h[0], h[1]]
        cv.part(spans(x, g - 11 + by, self.BODY[: 11 - by]), self.fur)
        w = p.wag
        cv.part(limb([(x, g - 5), (x - 2, g - 2), (x - 8, g - 1), (x - 12, g - 4 - w)], 3.2, 1), self.fur)
        cv.part(spans(x, hy, self.HEAD), self.fur)
        self.spikes_back(cv, x, hy, by)
        self.an.update(head=[x, hy], neck=[x, hy + 12], back=[x, hy + 14])

    def spikes_back(self, cv, x, y, by):
        cv.part(spans(x, y - 3, [2, 4, 4, 2]), self.accent)
        cv.part(spans(x, y + 2, [2, 4, 4, 2]), self.accent)
        cv.part(spans(x, y + 7, [2, 4, 4, 2]), self.accent)
        cv.part(spans(x, y + 13, [2, 4, 2]), self.accent)

    def side(self, cv, p):
        g, x = self.g, p.sx if p.kind == "act" else 0
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        hy = self.top + by + p.hy
        if p.kind == "walk":
            x = 1
        w = p.wag
        far = [mix(q, ramp(self.fur)[1], .45) for q in ramp(self.fur)]
        if not sit:
            cv.part(rows(g - 4 - p.fal, [(16, 20), (16, 20), (16, 21), (16, 22), (16, 22)], p.fa + x // 2), far)
        for a, b in ((8 + x, g - 8 + by), (5, g - 5 + by // 2)):
            cv.part(ell(a, b, 1.9, 1.9), self.accent)
        cv.part(limb([(14 + x, g - 5 + by // 2), (8, g - 3), (3, g - 3), (1, g - 7 - w)], 4, 1), self.fur)
        body = rows(g - 11 + by, self.SBODY[: 11 - by], x)
        cv.part(body, self.fur)
        cv.part(rows(g - 10 + by, [(17, 19), (17, 20), (17, 21), (17, 22), (17, 22), (17, 22), (17, 22), (16, 20), (16, 20)], x),
                self.belly, sep=False, clip=body, light=-.75, dark=.5)
        if sit:
            cv.part(rows(g - 3, [(14, 23), (13, 24), (13, 24), (14, 24)]), self.fur)
            cv.part(rows(g - 3, [(23, 24), (23, 25), (23, 25), (23, 24)]), self.belly)
        else:
            cv.part(rows(g - 4 - p.nl, [(11, 16), (11, 16), (11, 17), (11, 18), (11, 18)], p.na + x // 2), self.fur)
            cv.flat({(17 + p.na + x // 2, g - p.nl), (15 + p.na + x // 2, g - p.nl)}, ramp(self.belly)[3])
        self.spikes_side(cv, x, hy)
        cv.part(rows(hy, self.SIDE, x), self.fur)
        self.face_side(cv, x, hy, p)
        h = self.limb_to(cv, 15 + x, g - 8 + by, ARM_SIDE, "lap" if sit else p.arm)
        self.an.update(hand=[h[0], h[1]], head=[15 + x, hy], neck=[15 + x, hy + 12], back=[10 + x, hy + 14])

    def sleep(self, cv, d, p):
        """Curled up on the ground, tail around the toes, chin down."""
        g = self.g
        body = rows(g - 11, [(16, 22), (13, 25), (11, 27), (10, 28), (9, 29), (9, 29), (9, 29), (9, 29), (9, 29), (9, 29),
                             (10, 28), (12, 27)])
        for a, b in ((26, g - 9), (21, g - 12)):
            cv.part(ell(a, b, 2, 2), self.accent)
        cv.part(body, self.fur)
        if d == "up":
            cv.part(limb([(28, g - 4), (24, g - 1), (15, g - 1), (9, g - 3)], 2.4, 1), self.fur)
            hx, hy = 10, g - 13
            cv.part(spans(hx, hy, [8, 12, 14, 16, 16, 16, 16, 16, 14, 12]), self.fur)
            cv.part(spans(hx, hy + 1, [2, 4, 4, 2]), self.accent)
            cv.part(spans(hx, hy + 6, [2, 4, 2]), self.accent)
        else:
            cv.part(limb([(28, g - 4), (25, g - 1), (18, g - 1)], 2.4, 1), self.fur)
            hx, hy = 10, g - 11
            cv.part(ell(hx, hy - 1, 2, 2), self.accent)
            cv.part(spans(hx, hy, self.HEAD), self.fur)
            self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy])


# ----------------------------------------------------------------------------------------- seal
class Seal(Folk):
    HEAD = [8, 12, 14, 16, 16, 18, 18, 18, 18, 16, 14]
    BODY = [14, 16, 16, 18, 18, 18, 20, 20, 20, 20, 18, 14]
    top = 6

    def tail_fluke(self, cv, x, y, up=0):
        """Hind flippers seen from the side: two rounded leaves at the end of the tail."""
        cv.part(limb([(x + 2, y), (x - 2, y - 4 - up)], 1.4, 1.7), self.fur)
        cv.part(limb([(x + 2, y + 1), (x - 3, y - up)], 1.5, 1.6), self.fur)

    def muzzle(self, cv, x, y, p):
        """Whisker pads, nose and mouth centred at x."""
        line = mix(ramp(self.fur)[0], INK, .3)
        if p.mouth:
            cv.flat(spans(x, y + 2, [6, 6, 6, 4]), "red:0")
            cv.flat(spans(x, y + 5, [4]), "pink:2")
        cv.part(spans(x, y, [8, 10, 10]) | ({(x - 5 + i, y + 3) for i in range(10)} - {(x - 1, y + 3), (x, y + 3)} if p.mouth
                else spans(x, y + 3, [8])), self.belly, sep=False, light=-.6, dark=.9)
        cv.flat(spans(x, y - 1, [4, 4, 2]), "ink:0")
        cv.flat({(x - 1, y - 1)}, "ink:2")
        if not p.mouth:
            cv.flat({(x - 1, y + 2), (x, y + 2), (x - 2, y + 3), (x + 1, y + 3), (x - 3, y + 2), (x + 2, y + 2)}, line)
        cv.flat({(x - 5, y + 1), (x + 4, y + 1)}, mix(ramp(self.belly)[1], ramp(self.belly)[2], .3))

    def marks_front(self, cv, x, y, body, by): pass
    def marks_back(self, cv, x, y, body, by): pass
    def marks_side(self, cv, x, y, body, by): pass

    def flipper(self, cv, x, y, name, table, out):
        t = {"down": (2, 6), "fwd": (4, 4), "back": (1, 7), "up": (3, -7), "mid": (6, 0), "low": (4, 5), "cheer": (5, -6),
             "lap": (-1, 5), "paddle0": (6, 2), "paddle1": (7, 0), "paddle2": (6, -2)}
        if table is ARM_SIDE:
            t = {"down": (2, 7), "fwd": (5, 5), "back": (-1, 7), "up": (1, -7), "mid": (7, -1), "low": (6, 4),
                 "cheer": (8, -1), "lap": (4, 5), "paddle0": (3, 4), "paddle1": (0, 5), "paddle2": (-3, 4)}
        dx, dy = t[name]
        cv.part(limb([(x, y), (x + out * dx * .6, y + dy * .5), (x + out * dx, y + dy)], 1.7, 2), self.fur)
        return [round(x + out * dx), round(y + dy)]

    def face_front(self, cv, x, y, p):
        for s in (-1, 1):
            self.eye(cv, x - 7 if s < 0 else x + 3, y + 3, p, 4, 4)
            cv.flat({(x - 8 + i if s < 0 else x + 6 + i, y + 8) for i in range(2)}, "pink:2")
        self.muzzle(cv, x, y + 7, p)

    def front(self, cv, p):
        x, g = self.cx, self.g
        by = {"walk": (2, 0, 2, 0)[p.f % 4], "sit": 2, "swim": 0}.get(p.kind, p.by)
        hx = x + p.sx
        y = self.top + by + p.hy
        w = p.wag
        for s in (-1, 1):   # hind flippers peeking out behind
            cv.part(limb([(x + s * 4 - (s < 0), g - 1), (x + s * 10 - (s < 0), g - 1 - (w * s if p.kind != "walk" else 0))], 1.5, 1.8), self.fur)
        body = spans(x, y + 9, self.BODY[: g - y - 8] if by < 1 else self.BODY[:4] + self.BODY[4 + by:] + [self.BODY[-1]] * 0)
        body = {q for q in body if q[1] <= g}
        cv.part(body, self.fur)
        cv.part(spans(x, y + 11, [8, 12, 12, 14, 14, 14, 14, 12, 10, 8])
                & {q for q in body if q[1] < g}, self.belly, sep=False, light=-.75, dark=.6)
        self.marks_front(cv, x, y, body, by)
        arm = p.arm
        for s in (-1, 1):
            a = arm
            if p.kind == "act":
                a = p.arm if s > 0 else "down"
            if p.kind == "walk":
                a = ("fwd", "down", "back", "down")[p.f] if s > 0 else ("back", "down", "fwd", "down")[p.f]
            if p.kind == "sit":
                a = "lap"
            h = self.flipper(cv, x + s * 8 - (s < 0), y + 12, a, ARM_FRONT, s)
            if s > 0:
                self.an["hand"] = h
        cv.part(spans(hx, y, self.HEAD), self.fur, sep=.8)
        self.face_front(cv, hx, y, p)
        self.an.update(head=[hx, y], neck=[hx, y + 11], back=[hx, y + 13])

    def back(self, cv, p):
        x, g = self.cx, self.g
        by = {"walk": (2, 0, 2, 0)[p.f % 4], "sit": 2}.get(p.kind, p.by)
        hx = x - p.sx
        y = self.top + by + p.hy
        for s in (-1, 1):
            a = p.arm
            if p.kind == "act":
                a = p.arm if s < 0 else "down"
            if p.kind == "walk":
                a = ("fwd", "down", "back", "down")[p.f] if s < 0 else ("back", "down", "fwd", "down")[p.f]
            h = self.flipper(cv, x + s * 8 - (s < 0), y + 12, a if p.kind != "sit" else "down", ARM_FRONT, s)
            if s < 0:
                self.an["hand"] = h
        body = {q for q in spans(x, y + 9, self.BODY[:4] + self.BODY[4 + by:]) if q[1] <= g}
        cv.part(body, self.fur)
        self.marks_back(cv, x, y, body, by)
        w = p.wag
        for s in (-1, 1):
            cv.part(limb([(x + s * 2 - (s < 0), g - 2), (x + s * 7 - (s < 0), g - 1 + (w == s))], 1.4, 1.8), self.fur)
        cv.part(spans(hx, y, self.HEAD), self.fur, sep=.8)
        self.head_back(cv, hx, y)
        self.an.update(head=[hx, y], neck=[hx, y + 11], back=[hx, y + 13])

    def head_back(self, cv, x, y): pass

    HSIDE = [(12, 19), (10, 21), (9, 22), (8, 23), (8, 23), (8, 24), (8, 25), (8, 25), (8, 25), (9, 25), (10, 23)]

    def face_side(self, cv, x, y, p):
        fur, bel = ramp(self.fur), ramp(self.belly)
        if p.mouth:
            cv.flat(rows(y + 9, [(20, 25), (20, 24), (21, 23)], x), "red:0")
            cv.flat(rows(y + 11, [(21, 23)], x), "pink:2")
            cv.own.update({(x + i, y + 11): fur for i in range(21, 24)})
            cv.part(rows(y + 5, [(22, 24), (20, 25), (19, 25), (20, 24)], x), self.belly, sep=False, light=-.6, dark=.7)
        else:
            cv.part(rows(y + 6, [(21, 24), (19, 25), (19, 25), (20, 25), (20, 22)], x), self.belly, sep=False, light=-.6, dark=.7)
            cv.flat({(x + i, y + 9) for i in range(22, 25)}, mix(fur[0], fur[1], .3))
        cv.flat({(x + 24, y + 5), (x + 25, y + 5), (x + 25, y + 6)}, "ink:0")
        cv.flat({(x + 24, y + 5)}, "ink:2")
        cv.flat({(x + 21, y + 7), (x + 23, y + 8)}, mix(bel[1], bel[2], .3))
        self.eye(cv, x + 17, y + 3, p, 4, 4)
        cv.flat({(x + 16, y + 8), (x + 17, y + 8)}, "pink:2")

    def side(self, cv, p):
        g = self.g
        if p.kind == "swim":
            return self.side_swim(cv, p)
        f = p.f
        by = {"walk": (2, 0, 1, 0)[f % 4], "sit": 2}.get(p.kind, p.by)
        x = p.sx if p.kind == "act" else (0, 1, 2, 1)[f] if p.kind == "walk" else 0
        y = self.top + by + p.hy
        hump = (3, 0, -1, 1)[f] if p.kind == "walk" else 0
        tx = 2 if p.kind == "walk" and f == 0 else 0
        w = p.wag
        self.tail_fluke(cv, 5 + tx, g - 1, w)
        far = [mix(q, ramp(self.fur)[1], .45) for q in ramp(self.fur)]
        arm = {"walk": ("fwd", "down", "back", "down")[f % 4], "sit": "lap"}.get(p.kind, p.arm)
        if arm in ("down", "fwd", "back", "lap"):
            cv.part(limb([(20 + x, g - 6), (23 + x + (arm == "fwd") * 2, g - 1)], 1.6, 1.8), far)
        body = limb([(17 + x, y + 8), (18 + x, y + 13), (15 + x, g - 5)], 5.4, 5.7) | \
            limb([(15 + x, g - 5), (9 + tx, g - 4 - hump), (4 + tx, g - 1)], 5.6, 1.6)
        body = {q for q in body if q[1] <= g}
        cv.part(body, self.fur)
        cv.part(rows(y + 11, [(20, 26)] * 3 + [(19, 26)] * 3 + [(17, 26)] * 2 + [(14, 26)] * 4, x) , self.belly, sep=False,
                clip={q for q in body if q[1] < g}, light=-.75, dark=.6)
        self.marks_side(cv, x, y, body, by)
        cv.part(rows(y, self.HSIDE, x), self.fur, sep=.8)
        self.face_side(cv, x, y, p)
        h = self.flipper(cv, 16 + x, y + 14, arm, ARM_SIDE, 1)
        self.an.update(hand=h, head=[15 + x, y], neck=[16 + x, y + 11], back=[12 + x, y + 13])

    def side_swim(self, cv, p):
        """Long and low: head up, back just breaking the surface."""
        y, w = 9, (0, 1, 0, -1)[p.f]
        self.tail_fluke(cv, 3, y + 9 + w, 0)
        body = limb([(18, y + 7), (12, y + 9), (3, y + 9 + w)], 5.6, 1.6)
        cv.part(body, self.fur)
        self.marks_side(cv, 0, y - 4, body, 0)
        cv.part(rows(y, self.HSIDE, 1), self.fur)
        self.face_side(cv, 1, y, p)
        self.flipper(cv, 15, y + 9, p.arm, ARM_SIDE, 1)
        self.an.update(head=[16, y], neck=None, back=[10, y + 6], hand=None)

    def sleep(self, cv, d, p):
        """Flopped on the belly, chin on the sand."""
        g = self.g
        cv.part(limb([(24, g - 2), (28, g - 6)], 1.4, 1.6), self.fur)
        cv.part(limb([(24, g - 1), (28, g - 1)], 1.4, 1.5), self.fur)
        body = {q for q in limb([(11, g - 5), (18, g - 5), (25, g - 1)], 6, 1.5) if q[1] <= g}
        cv.part(body, self.fur)
        self.marks_side(cv, 4, g - 16, body, 0)
        hx, hy = 10, g - 11
        if d == "up":
            cv.part(spans(hx, hy - 1, self.HEAD), self.fur)
            self.head_back(cv, hx, hy - 1)
        else:
            self.flipper(cv, 19, g - 5, "down", ARM_SIDE, 1)
            cv.part(spans(hx, hy, self.HEAD + [12]), self.fur)
            self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy])


# ---------------------------------------------------------------------------------------- hyrax
class Hyrax(Folk):
    HEAD = [6, 10, 14, 16, 16, 18, 18, 18, 18, 16, 14, 10]
    BODY = [12, 16, 18, 18, 20, 20, 20, 20, 18, 16, 14]
    top = 7
    snout = "brown:1"

    def ears_front(self, cv, x, y, back=False):
        for s in (-1, 1):
            m = ell(x + s * 7.5 - .5, y + 2, 2.1, 2.1)
            cv.part(m, self.fur)
            if not back:
                cv.flat(ell(x + s * 7.5 - .5 + s * .3, y + 2, 1.1, 1.1), "pink:1")

    def face_front(self, cv, x, y, p):
        fur, bel = ramp(self.fur), ramp(self.belly)
        # pale brows and lips frame a darker snout
        for s in (-1, 1):
            m = lambda pts: {(x + a if s > 0 else x - 1 - a, y + b) for a, b in pts}  # noqa: E731
            cv.flat(m({(4, 2), (5, 2), (3, 3)}), bel[2])
            cv.part(m({(a, b) for a in range(2, 6) for b in range(8, 11)} - {(5, 10)}), self.belly, sep=False, light=-9, dark=.95)
            self.eye(cv, x - 7 if s < 0 else x + 4, y + 4, p)
            cv.flat(m({(6, 8), (7, 8)}), "pink:2")
        cv.part(spans(x, y + 4, [2, 4, 4, 6, 6, 4]), self.snout_ramp(), sep=False, light=-9, dark=9)
        cv.flat(spans(x, y + 7, [4, 2]), "ink:0")
        cv.flat({(x - 1, y + 7)}, "ink:2")
        if p.mouth:
            cv.flat(spans(x, y + 9, [6, 6, 4]), "red:0")
            cv.flat(spans(x, y + 11, [4]), "pink:2")
            cv.flat({(x - 1, y + 9), (x, y + 9)}, WHITE)
        else:
            cv.flat({(x + i, y + 9) for i in range(-3, 3)}, mix(fur[0], INK, .4))
            cv.flat({(x - 1, y + 10), (x, y + 10)}, WHITE)

    def snout_ramp(self):
        r = ramp(self.fur)
        return [r[0], mix(r[0], r[1], .5), mix(r[1], r[2], .15), mix(r[1], r[2], .5), r[2]]

    def tuft(self, cv, x, y):
        cv.part({(x - 2, y - 1), (x - 1, y - 1), (x, y - 2), (x, y - 1), (x + 1, y - 1), (x + 2, y - 2)}, self.fur, sep=False, light=9)

    def front(self, cv, p):
        g, x = self.g, self.cx + p.sx
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        y = self.top + by + p.hy
        body = {q for q in spans(x, g - 10 + by, self.BODY) if q[1] <= g - (0 if sit else 1)}
        cv.part(body, self.fur)
        cv.part({q for q in spans(x, g - 9 + by, [8, 10, 12, 14, 14, 14, 14, 12, 10]) if q in body and q[1] < g}, self.belly, sep=False,
                light=-.75, dark=.55)
        self.body_front(cv, x, y, body, by)
        for s, l in ((-1, p.fl), (1, p.fr)):
            cv.part(spans(self.cx + s * (5 if not sit else 6), g - 2 - l, [4, 6, 6]), self.snout_ramp())
        for s in (-1, 1):
            a = "lap" if sit else p.arm
            if p.kind == "act":
                a = p.arm if s > 0 else "down"
            if p.kind == "walk":
                a = {"fwd": ("fwd", "back"), "back": ("back", "fwd")}.get(p.arm, ("down", "down"))[s > 0]
            h = self.limb_to(cv, x + s * 7 - (s < 0), g - 7 + by, ARM_FRONT, a, s, k=.85)
            cv.part(ell(h[0], h[1], 1.2, 1.2), self.snout_ramp(), sep=False)
            if s > 0:
                self.an["hand"] = list(h)
        self.ears_front(cv, x, y)
        self.tuft(cv, x, y)
        cv.part(spans(x, y, self.HEAD), self.fur)
        self.face_front(cv, x, y, p)
        self.an.update(head=[x, y], neck=[x, y + 12], back=[x, y + 13])

    def body_front(self, cv, x, y, body, by): pass

    def back_mark(self, cv, x, y):
        """The pale dorsal patch every dassie has."""
        cv.part(spans(x, y, [2, 4, 4, 2]), self.accent, sep=False)

    def back(self, cv, p):
        g, x = self.g, self.cx - p.sx
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        y = self.top + by + p.hy
        for s, l in ((-1, p.fr), (1, p.fl)):
            cv.part(spans(self.cx + s * 5, g - 2 - l, [4, 6, 6]), self.snout_ramp())
        for s in (-1, 1):
            a = "lap" if sit else p.arm
            if p.kind == "act":
                a = p.arm if s < 0 else "down"
            h = self.limb_to(cv, x + s * 7 - (s < 0), g - 7 + by, ARM_FRONT, a, s, k=.85)
            if s < 0:
                self.an["hand"] = list(h)
        body = {q for q in spans(x, g - 10 + by, self.BODY) if q[1] <= g - (0 if sit else 1)}
        cv.part(body, self.fur)
        self.back_mark(cv, x, g - 6 + by)
        self.ears_front(cv, x, y, True)
        self.tuft(cv, x, y)
        cv.part(spans(x, y, self.HEAD), self.fur)
        self.an.update(head=[x, y], neck=[x, y + 12], back=[x, y + 13])

    HSIDE = [(13, 18), (11, 20), (10, 21), (9, 22), (9, 23), (8, 24), (8, 25), (8, 26), (8, 26), (9, 26), (10, 25), (12, 22)]
    SBODY = [(9, 19), (7, 20), (6, 21), (5, 22), (4, 22), (4, 23), (4, 23), (4, 23), (4, 22), (5, 22), (6, 20)]

    def face_side(self, cv, x, y, p):
        fur, bel = ramp(self.fur), ramp(self.belly)
        cv.flat({(x + 18, y + 2), (x + 19, y + 2), (x + 20, y + 2)}, bel[2])
        cv.part(rows(y + 8, [(15, 21), (14, 21), (15, 20)], x), self.belly, sep=False, dark=.7)
        cv.part(rows(y + 5, [(22, 24), (22, 25), (22, 26), (21, 26), (21, 26), (22, 25)], x), self.snout_ramp(), sep=False,
                light=-.6, dark=.6)
        cv.flat({(x + 26, y + 6), (x + 26, y + 7), (x + 25, y + 6)}, "ink:0")
        cv.own[x + 26, y + 6] = fur
        self.eye(cv, x + 18, y + 4, p)
        cv.flat({(x + 16, y + 8), (x + 17, y + 8)}, "pink:2")
        if p.mouth:
            cv.flat(rows(y + 9, [(21, 25), (21, 25), (22, 24)], x), "red:0")
            cv.flat(rows(y + 11, [(22, 24)], x), "pink:2")
            cv.own.update({(x + i, y + 11): fur for i in range(21, 25)})
            cv.dot(x + 24, y + 9, WHITE)
        else:
            cv.flat({(x + i, y + 9) for i in range(22, 26)}, mix(fur[0], INK, .4))
            cv.flat({(x + 24, y + 10)}, WHITE)

    def ear_side(self, cv, x, y):
        cv.part(ell(x + 12, y + 3, 2.2, 2.3), self.fur)
        cv.flat(ell(x + 12.4, y + 3.4, 1.1, 1.2), "pink:1")

    def side(self, cv, p):
        g = self.g
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        x = p.sx if p.kind == "act" else 1 if p.kind == "walk" else 0
        y = self.top + by + p.hy
        far = [mix(q, ramp(self.fur)[1], .6) for q in self.snout_ramp()]
        if not sit:
            cv.part(rows(g - 3 - p.fal, [(16, 20), (16, 20), (16, 21), (16, 21)], p.fa + x // 2), far)
        body = {q for q in rows(g - 10 + by, self.SBODY, x) if q[1] <= g - (0 if sit else 1)}
        cv.part(body, self.fur)
        cv.part(rows(g - 9 + by, [(18, 24)] * 4 + [(17, 24)] * 3 + [(15, 24)] * 2, x), self.belly, sep=False,
                clip={q for q in body if q[1] < g}, light=-.75, dark=.55)
        cv.flat(rows(g - 8 + by, [(7, 8), (6, 9), (7, 8)], x), ramp(self.accent)[3])
        self.body_side(cv, x, y, body, by)
        if sit:
            cv.part(rows(g - 2, [(16, 22), (15, 23), (15, 23)]), self.snout_ramp())
        else:
            cv.part(rows(g - 3 - p.nl, [(9, 13), (9, 14), (9, 15), (9, 15)], p.na + x // 2), self.snout_ramp())
        cv.part(rows(y, self.HSIDE, x), self.fur)
        self.tuft(cv, x + 16, y)
        self.ear_side(cv, x, y)
        self.face_side(cv, x, y, p)
        h = self.limb_to(cv, 15 + x, g - 7 + by, ARM_SIDE, "lap" if sit else p.arm, k=.9)
        cv.part(ell(h[0], h[1], 1.2, 1.2), self.snout_ramp(), sep=False)
        self.an.update(hand=list(h), head=[15 + x, y], neck=[15 + x, y + 12], back=[11 + x, y + 13])

    def body_side(self, cv, x, y, body, by): pass

    def sleep(self, cv, d, p):
        """A perfect furry loaf."""
        g = self.g
        body = rows(g - 11, [(15, 22), (12, 25), (10, 27), (9, 28), (8, 29), (8, 29), (8, 29), (8, 29), (8, 29), (8, 29), (9, 29),
                             (11, 27)])
        cv.part(body, self.fur)
        cv.flat(rows(g - 9, [(21, 23), (20, 24), (21, 23)]), ramp(self.accent)[3])
        cv.part(rows(g - 2, [(19, 24), (18, 25), (18, 25)]), self.snout_ramp())
        hx, hy = 10, g - 11
        self.ears_front(cv, hx, hy, d == "up")
        self.tuft(cv, hx, hy)
        cv.part(spans(hx, hy, self.HEAD), self.fur)
        if d != "up":
            self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy])
