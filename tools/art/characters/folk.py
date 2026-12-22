"""Poses, the shared frame pipeline and the three player bodies (dinosaur, seal, hyrax)."""
from dataclasses import dataclass

import wear
from kit import (INK, WHITE, Canvas, Image, col, ell, flipx, limb, mix, ramp, rows, shifted, spans,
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
        self.cx, self.g = 16, 28    # always drawn in 32x32 space; big sprites spill over its edges
        self.an = {}
        cv = Canvas(self.size)
        if p.kind == "sleep":
            self.sleep(cv, d, p)
        else:
            getattr(self, {"down": "front", "up": "back", "side": "side"}[d])(cv, p)
        self.dress(cv, d, p)
        for q in [q for q in cv.px if q[1] > self.g]:    # nothing pokes through the ground
            del cv.px[q]
        im = cv.finish().image((self.size - 32) // 2, self.size - 32)
        dy = p.hop
        if p.kind == "swim":
            bob = (0, 1, 0, -1)[p.f]
            dy = self.sink + bob
            im = submerge(im, dy, self.waterline + self.size - 32, p.f)
        elif dy:
            im = shifted(im, 0, dy)
        if p.kind == "swim":        # whatever hangs below the chin is under water
            self.an.update(neck=None, back=None)
        if self.an.get("back"):     # capes stop at the ground when their owner crouches
            self.an["back"][1] = min(self.an["back"][1], 19)
        an = {k: ([v[0] + (self.size - 32) // 2, v[1] + dy + self.size - 32] if v else None) for k, v in self.an.items()}
        return im, an

    # -- clothes: a tuple of wearable ids, plus free-form drawing hooks
    outfit = ()

    def dress(self, cv, d, p):
        for name in self.outfit:
            slot = "head" if name in wear.HEAD else "neck" if name in wear.NECK else "back"
            at = self.an.get(slot)
            if not at:
                continue
            if slot == "back" and d == "down":
                b = type(cv)(self.size)
                wear.ALL[name](b, at[0], at[1], d)
                cv.under(b)
            else:
                wear.ALL[name](cv, at[0], at[1], d)
        if self.an.get("head"):
            self.trim(cv, d, *self.an["head"], p)

    def trim(self, cv, d, x, y, p):
        """Extra details at the head anchor, over everything."""

    def torso(self, cv, d, x, y, body):
        """Markings and clothes on the body, under the arms. y: top row of the body."""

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
    def smile(self, cv, m, colour):
        """A closed mouth. Portraits redraw it finer and by mood."""
        cv.flat(m, colour)
        if cv.hires:
            cv.mouth(m, colour, ramp(self.fur))

    def eye(self, cv, x, y, p, w=3, h=4, side=False, line=None):
        """Big shiny eye with its top left at (x, y)."""
        if cv.hires:
            cv.eye(x, y, w, h, mix(ramp(self.fur)[0], INK, .5), ramp(self.fur))
            return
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
    TAIL_F = [(16, -5), (22, -2), (27, -4), (29, -8)], 3, 1        # tail peeking out from the front, side
    TAIL_S = [(14, -5), (8, -3), (3, -3), (1, -7)], 4, 1
    FOOT_S = [(11, 16), (11, 16), (11, 17), (11, 18), (11, 18)]    # near foot from the side
    far_foot = 5
    sleep_spikes = True
    sh, armk, fx = 6, 1.0, 4    # shoulder offset, arm length, foot offset

    def belly_spans(self):
        return [max(2, w - 4) for w in self.BODY[1:]]

    def spikes_front(self, cv, x, y):
        cv.part(spans(x, y - 3, [2, 4, 6, 6]), self.accent)

    def spikes_side(self, cv, x, y):
        """Little rounded plates down the back of the head."""
        for a, b in ((x + 15, y - 1), (x + 10, y + 1), (x + 7, y + 6)):
            cv.part(ell(a, b, 1.9, 1.9), self.accent)

    def spikes_tail(self, cv, x, g):
        for a, b in ((8 + x, g - 8), (5, g - 5)):
            cv.part(ell(a, b, 1.9, 1.9), self.accent)

    def tail(self, cv, spec, x, w):
        pts, r0, r1 = spec
        pts = [(a + (x if i == 0 else 0), self.g + b - (w if i == len(pts) - 1 else 0)) for i, (a, b) in enumerate(pts)]
        cv.part(limb(pts, r0, r1), self.fur)
        return pts[-1]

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
            self.smile(cv, {(x - 3, y + 9), (x + 2, y + 9)} | {(x + i, y + 10) for i in range(-2, 2)}, mix(fur[0], fur[1], .4))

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
                cv.part(spans(x + s * (self.fx + 1), self.g - 3, [4, 6, 6, 4]), self.fur)
                cv.part(spans(x + s * (self.fx + 1), self.g - 2, [2, 4, 2]), self.belly, sep=False)
            return
        for s, l in ((-1, p.fl), (1, p.fr)):
            cv.part(spans(x + s * self.fx, self.g - 3 - l, [4, 6, 6, 6]), self.fur)
            cv.flat({(x + s * self.fx + i, self.g - l) for i in (-2, 0, 2) if -3 <= i <= 2}, ramp(self.belly)[3])

    def front(self, cv, p):
        g, x = self.g, self.cx + p.sx // 1
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        hy = self.top + by + p.hy
        w = p.wag
        self.tail(cv, self.TAIL_F, 0, w)
        bt = g - 1 - len(self.BODY) + by
        body = {q for q in spans(x, bt, self.BODY) if q[1] < g}
        cv.part(body, self.fur)
        cv.part(spans(x, bt + 1, self.belly_spans()) & body, self.belly, sep=False, light=-.75, dark=.5)
        self.torso(cv, "down", x, bt, body)
        self.feet_front(cv, self.cx, p)
        arm = "lap" if sit else p.arm
        for s in (-1, 1):
            a = arm
            if p.kind == "act":
                a = p.arm if s > 0 else "down"
            if p.kind == "walk":
                a = {"fwd": ("fwd", "back"), "back": ("back", "fwd")}.get(arm, ("down", "down"))[s > 0]
            h = self.limb_to(cv, x + s * self.sh - (s < 0), g + 1 - len(self.BODY) + by, ARM_FRONT, a, s, k=self.armk)
            if s > 0:
                self.an["hand"] = [h[0], h[1]]
        hx = x
        self.spikes_front(cv, hx, hy)
        cv.part(spans(hx, hy, self.HEAD), self.fur)
        self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy], neck=[hx, hy + len(self.HEAD)], back=[hx, hy + len(self.HEAD) + 2])

    def back(self, cv, p):
        g, x = self.g, self.cx - p.sx
        sit = 3 if p.kind == "sit" else 0
        by = p.by + sit
        hy = self.top + by + p.hy
        for s, l in ((-1, p.fr), (1, p.fl)):
            cv.part(spans(self.cx + s * (self.fx + (1 if sit else 0)), g - 3 - l, [4, 6, 6, 6]), self.fur)
        arm = "lap" if sit else p.arm
        for s in (-1, 1):
            a = arm
            if p.kind == "act":
                a = p.arm if s < 0 else "down"
            h = self.limb_to(cv, x + s * self.sh - (s < 0), g + 1 - len(self.BODY) + by, ARM_FRONT, a, s, k=self.armk)
            if s < 0:
                self.an["hand"] = [h[0], h[1]]
        bt = g - 1 - len(self.BODY) + by
        body = {q for q in spans(x, bt, self.BODY) if q[1] < g}
        cv.part(body, self.fur)
        self.torso(cv, "up", x, bt, body)
        w = p.wag
        cv.part(limb([(x, g - 5), (x - 2, g - 2), (x - 8, g - 1), (x - 12, g - 4 - w)], 3.2, 1), self.fur)
        cv.part(spans(x, hy, self.HEAD), self.fur)
        self.spikes_back(cv, x, hy, by)
        self.an.update(head=[x, hy], neck=[x, hy + len(self.HEAD)], back=[x, hy + len(self.HEAD) + 2])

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
            cv.part(rows(g - 4 - p.fal, self.FOOT_S, p.fa + self.far_foot + x // 2), far)
        self.spikes_tail(cv, x, g + by)
        self.tail(cv, self.TAIL_S, x, w)
        bt = g - 1 - len(self.SBODY) + by
        body = {q for q in rows(bt, self.SBODY, x) if q[1] < g}
        cv.part(body, self.fur)
        cv.part(rows(g - 10 + by, [(17, 19), (17, 20), (17, 21), (17, 22), (17, 22), (17, 22), (17, 22), (16, 20), (16, 20)], x),
                self.belly, sep=False, clip=body, light=-.75, dark=.5)
        self.torso(cv, "side", x, bt, body)
        if sit:
            cv.part(rows(g - 3, [(14, 23), (13, 24), (13, 24), (14, 24)]), self.fur)
            cv.part(rows(g - 3, [(23, 24), (23, 25), (23, 25), (23, 24)]), self.belly)
        else:
            cv.part(rows(g - 4 - p.nl, self.FOOT_S, p.na + x // 2), self.fur)
            cv.flat({(17 + p.na + x // 2, g - p.nl), (15 + p.na + x // 2, g - p.nl)}, ramp(self.belly)[3])
        self.spikes_side(cv, x, hy)
        cv.part(rows(hy, self.SIDE, x), self.fur)
        self.face_side(cv, x, hy, p)
        h = self.limb_to(cv, 15 + x, bt + 3, ARM_SIDE, "lap" if sit else p.arm, k=self.armk)
        self.an.update(hand=[h[0], h[1]], head=[15 + x, hy], neck=[15 + x, hy + len(self.HEAD)], back=[10 + x, hy + len(self.HEAD) + 2])

    def sleep(self, cv, d, p):
        """Curled up on the ground, tail around the toes, chin down."""
        g = self.g
        if d == "side":
            ox = 3 if self.size == 32 else 7
            hy = g + 1 - len(self.SIDE)
            if self.sleep_spikes:
                for a, b in ((5, g - 9), (10, g - 12)):
                    cv.part(ell(a, b, 2, 2), self.accent)
            cv.part(rows(g - 11, [(9, 16), (6, 19), (4, 21), (3, 22), (2, 23), (2, 23), (2, 23), (2, 23), (2, 23), (2, 23), (3, 22), (4, 20)]), self.fur)
            cv.part(limb([(3, g - 4), (6, g - 1), (14, g - 1)], 2.4, 1), self.fur)
            self.spikes_side(cv, ox, hy)
            cv.part(rows(hy, self.SIDE, ox), self.fur)
            self.face_side(cv, ox, hy, p)
            self.an.update(head=[15 + ox, hy])
            return
        body = rows(g - 11, [(16, 22), (13, 25), (11, 27), (10, 28), (9, 29), (9, 29), (9, 29), (9, 29), (9, 29), (9, 29),
                             (10, 28), (12, 27)])
        for a, b in ((26, g - 9), (21, g - 12)) if self.sleep_spikes else ():
            cv.part(ell(a, b, 2, 2), self.accent)
        cv.part(body, self.fur)
        if d == "up":
            cv.part(limb([(28, g - 4), (24, g - 1), (15, g - 1), (9, g - 3)], 2.4, 1), self.fur)
            hx, hy = 10, g - 13
            cv.part(spans(hx, hy, [8, 12, 14, 16, 16, 16, 16, 16, 14, 12]), self.fur)
            if self.sleep_spikes:
                cv.part(spans(hx, hy + 1, [2, 4, 4, 2]), self.accent)
                cv.part(spans(hx, hy + 6, [2, 4, 2]), self.accent)
        else:
            cv.part(limb([(28, g - 4), (25, g - 1), (18, g - 1)], 2.4, 1), self.fur)
            hx, hy = 10, g + 1 - len(self.HEAD)
            self.spikes_front(cv, hx, hy)
            cv.part(spans(hx, hy, self.HEAD), self.fur)
            self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy])


class Quad(Dino):
    """Four-legged dinosaurs: a barrel on pillars, with the head carried in front (or up a neck)."""
    size = 48
    sink, waterline = 9, 25
    top = 8                 # head y, front
    HX, HY = 8, 8           # head offset, side
    bt = 10                 # body top, front and side
    BODY = [14, 20, 22, 24, 24, 24, 24, 24, 24, 24, 24, 22, 20]
    BSIDE = [(4, 16), (0, 19), (-2, 21), (-3, 22), (-4, 23), (-4, 23), (-4, 23), (-4, 23), (-4, 23), (-3, 22), (-3, 22), (-1, 21), (2, 19)]
    LEGW, LEGH = 6, 6
    LEGS = (-2, 16, 3, 11)  # near back, near front, far back, far front (left edges)
    legx = 7
    TAIL_F = [(20, -8), (27, -4), (32, -6), (35, -11)], 4, 1
    TAIL_S = [(2, -10), (-3, -6), (-6, -9)], 4, 1.2
    drop = 5
    swim_head = 0           # keeps low heads above water
    headsep = True

    def behind(self, cv, d, x, y, p):
        """Plates, frills and tails that sit behind the body. (x, y): top centre of the body."""

    def around(self, cv, d, x, y, p):
        """Drawn just before the head. (x, y): head anchor."""

    def neck(self, cv, d, x, y, by): pass

    def leg(self, cv, x, lift, h, r, toes=True):
        g, w = self.g, self.LEGW
        cv.part(rows(g - h + 1 - lift, [(x, x + w - 1)] * (h - 2) + [(x, x + w)] * 2), r)
        if toes:
            cv.flat({(x + i, g - lift) for i in range(1, w + 1, 2)}, ramp(self.belly)[3])

    def lowered(self, p):
        return self.drop if p.kind in ("sit", "sleep") else 0

    def front(self, cv, p, back=False):
        g, x = self.g, self.cx + (-p.sx if back else p.sx)
        low = self.lowered(p)
        lift = self.swim_head if p.kind == "swim" else 0
        by = p.by + low
        y = self.top + by + p.hy - lift + (3 if p.kind == "sleep" else 0)
        d = "up" if back else "down"
        lifts = (p.fr, p.fl) if back else (p.fl, p.fr)
        side = -1 if back else 1
        if back:
            cv.part(spans(x, y, self.HEAD), self.fur)
            self.around(cv, d, x, y, p)
            self.neck(cv, d, x, y, by)
        self.behind(cv, d, x, self.bt + by, p)
        if not back:
            self.tail(cv, self.TAIL_F, 0, p.wag)
        body = {q for q in spans(x, self.bt + by, self.BODY) if q[1] <= g - (0 if low else 2)}
        cv.part(body, self.fur)
        if not back:
            cv.part({q for q in spans(x, self.bt + by + 4, [w - 10 for w in self.BODY[4:]]) if q in body and q[1] < max(z[1] for z in body)},
                    self.belly, sep=False, light=-.75, dark=.5)
        self.torso(cv, d, x, self.bt + by, body)
        raised = p.arm in ("up", "mid", "cheer") and p.kind in ("act", "sing")
        for s, l in zip((-1, 1), lifts):
            lx = self.cx + s * self.legx - self.LEGW // 2
            if low:
                cv.part(spans(self.cx + s * (self.legx + 2), g - 2, [self.LEGW, self.LEGW + 2, self.LEGW + 2]), self.fur)
            elif raised and s == side:
                h = self.limb_to(cv, self.cx + s * self.legx, g - 7, ARM_FRONT, p.arm, s, self.LEGW / 2, self.LEGW / 2 - .4)
                self.an["hand"] = list(h)
            else:
                self.leg(cv, lx, l, self.LEGH, self.fur, not back)
                if s == side:
                    self.an["hand"] = [lx + self.LEGW, g - 3]
        if back:
            t = self.TAIL_F[1]
            cv.part(limb([(x, g - 10 + by), (x - 2, g - 4), (x - 7, g - 2 - p.wag)], t, self.TAIL_F[2]), self.fur)
            self.tail_tip(cv, "up", x - 8, g - 2 - p.wag)
        else:
            self.neck(cv, d, x, y, by)
            self.around(cv, d, x, y, p)
            cv.part(spans(x, y, self.HEAD), self.fur, sep=self.headsep)
            self.face_front(cv, x, y, p)
        self.an.update(head=[x, y], neck=[x, y + len(self.HEAD)], back=[x, y + len(self.HEAD) + 2])

    def back(self, cv, p):
        self.front(cv, p, True)

    def tail_tip(self, cv, d, x, y): pass

    def side(self, cv, p):
        g = self.g
        low = self.lowered(p)
        lift = self.swim_head if p.kind == "swim" else 0
        by = p.by + low
        lean = p.sx if p.kind == "act" else 0
        hx = self.HX + lean
        y = self.HY + by + p.hy - lift + (3 if p.kind == "sleep" else 0)
        far = [mix(q, ramp(self.fur)[1], .45) for q in ramp(self.fur)]
        nb, nf, fb, ff = self.LEGS
        na, fa = p.na * 2 // 3, p.fa * 2 // 3
        if not low:
            self.leg(cv, fb + fa, p.fal, self.LEGH + 2, far, False)
            self.leg(cv, ff - fa, p.fal, self.LEGH + 2, far, False)
        self.behind(cv, "side", 9, self.bt + by, p)
        tip = self.tail(cv, self.TAIL_S, 0, p.wag)
        self.tail_tip(cv, "side", *tip)
        body = {q for q in rows(self.bt + by, self.BSIDE) if q[1] <= g - (0 if low else 2)}
        cv.part(body, self.fur)
        b1 = max(q[1] for q in body)
        cv.part({q for q in body if q[1] >= b1 - 2} - rows(b1, [(-9, 4), ]) - rows(b1 - 1, [(-9, 1)]) - rows(b1 - 2, [(-9, 3)]), self.belly, sep=False, light=-9, dark=9)
        self.torso(cv, "side", 9, self.bt + by, body)
        if low:
            cv.part(rows(g - 2, [(nb, nb + 7), (nb, nb + 8), (nb, nb + 8)]), self.fur)
            cv.part(rows(g - 2, [(nf, nf + 7), (nf, nf + 8), (nf, nf + 8)]), self.fur)
        else:
            self.leg(cv, nb + na, p.nl, self.LEGH + 1, self.fur)
            if p.kind in ("act", "sing"):
                h = self.limb_to(cv, nf + 3, g - 7, ARM_SIDE, {"up": "mid", "cheer": "mid"}.get(p.arm, p.arm), 1, self.LEGW / 2, self.LEGW / 2 - .4)
                self.an["hand"] = list(h)
            else:
                self.leg(cv, nf - na, p.nl, self.LEGH + 1, self.fur)
                self.an["hand"] = [nf + 6, g - 3]
        self.neck(cv, "side", hx, y, by)
        self.around(cv, "side", hx + 15, y, p)
        cv.part(rows(y, self.SIDE, hx), self.fur, sep=self.headsep)
        self.face_side(cv, hx, y, p)
        self.an.update(head=[15 + hx, y], neck=[15 + hx, y + 12], back=[10 + hx, y + 14])

    def sleep(self, cv, d, p):
        if d == "side":
            self.side(cv, p)
        else:
            self.front(cv, p, d == "up")


# ----------------------------------------------------------------------------------------- seal
class Seal(Folk):
    HEAD = [8, 12, 14, 16, 16, 18, 18, 18, 18, 16, 14]
    BODY = [14, 16, 16, 18, 18, 18, 20, 20, 20, 20, 18, 14]
    top = 6
    nb = 9          # body starts this far below the top of the head
    sh, fs = 8, 1.0     # shoulder offset, flipper scale
    swim_y = 9
    foot = 10       # reach of the hind flippers, front view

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
            self.smile(cv, {(x - 1, y + 2), (x, y + 2), (x - 2, y + 3), (x + 1, y + 3), (x - 3, y + 2), (x + 2, y + 2)}, line)
        cv.flat({(x - 5, y + 1), (x + 4, y + 1)}, mix(ramp(self.belly)[1], ramp(self.belly)[2], .3))

    def belly_spans(self):
        return [max(2, w - 6) for w in self.BODY[1:-4]] + [self.BODY[-3] - 8, self.BODY[-3] - 10, self.BODY[-3] - 12]

    def flipper(self, cv, x, y, name, table, out):
        t = {"down": (2, 6), "fwd": (4, 4), "back": (1, 7), "up": (3, -7), "mid": (6, 0), "low": (4, 5), "cheer": (5, -6),
             "lap": (-1, 5), "paddle0": (6, 2), "paddle1": (7, 0), "paddle2": (6, -2)}
        if table is ARM_SIDE:
            t = {"down": (2, 7), "fwd": (5, 5), "back": (-1, 7), "up": (1, -7), "mid": (7, -1), "low": (6, 4),
                 "cheer": (8, -1), "lap": (4, 5), "paddle0": (3, 4), "paddle1": (0, 5), "paddle2": (-3, 4)}
        dx, dy = t[name]
        dx, dy = dx * self.fs, dy * self.fs
        cv.part(limb([(x, y), (x + out * dx * .6, y + dy * .5), (x + out * dx, y + dy)], 1.7 * self.fs, 2 * self.fs), self.fur)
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
            cv.part(limb([(x + s * 4 - (s < 0), g - 1), (x + s * self.foot - (s < 0), g - 1 - (w * s if p.kind != "walk" else 0))], 1.5, 1.8), self.fur)
        body = spans(x, y + self.nb, self.BODY[: g - y - self.nb + 1] if by < 1 else self.BODY[:4] + self.BODY[4 + by:])
        body = {q for q in body if q[1] <= g}
        cv.part(body, self.fur)
        cv.part(spans(x, y + self.nb + 2, self.belly_spans())
                & {q for q in body if q[1] < g}, self.belly, sep=False, light=-.75, dark=.6)
        self.torso(cv, "down", x, y + self.nb, body)
        arm = p.arm
        for s in (-1, 1):
            a = arm
            if p.kind == "act":
                a = p.arm if s > 0 else "down"
            if p.kind == "walk":
                a = ("fwd", "down", "back", "down")[p.f] if s > 0 else ("back", "down", "fwd", "down")[p.f]
            if p.kind == "sit":
                a = "lap"
            h = self.flipper(cv, x + s * self.sh - (s < 0), y + self.nb + 3, a, ARM_FRONT, s)
            if s > 0:
                self.an["hand"] = h
        cv.part(spans(hx, y, self.HEAD), self.fur, sep=.8)
        self.face_front(cv, hx, y, p)
        self.an.update(head=[hx, y], neck=[hx, y + len(self.HEAD)], back=[hx, y + len(self.HEAD) + 2])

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
            h = self.flipper(cv, x + s * self.sh - (s < 0), y + self.nb + 3, a if p.kind != "sit" else "down", ARM_FRONT, s)
            if s < 0:
                self.an["hand"] = h
        body = {q for q in spans(x, y + self.nb, self.BODY[:4] + self.BODY[4 + by:]) if q[1] <= g}
        cv.part(body, self.fur)
        self.torso(cv, "up", x, y + self.nb, body)
        w = p.wag
        for s in (-1, 1):
            cv.part(limb([(x + s * 2 - (s < 0), g - 2), (x + s * 7 - (s < 0), g - 1 + (w == s))], 1.4, 1.8), self.fur)
        cv.part(spans(hx, y, self.HEAD), self.fur, sep=.8)
        self.head_back(cv, hx, y)
        self.an.update(head=[hx, y], neck=[hx, y + len(self.HEAD)], back=[hx, y + len(self.HEAD) + 2])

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
        body = self.side_body(x, y, g, hump, tx)
        body = {q for q in body if q[1] <= g}
        cv.part(body, self.fur)
        cv.part(rows(y + 11, [(20, 26)] * 3 + [(19, 26)] * 3 + [(17, 26)] * 2 + [(14, 26)] * 4, x) , self.belly, sep=False,
                clip={q for q in body if q[1] < g}, light=-.75, dark=.6)
        self.torso(cv, "side", x, y + self.nb, body)
        cv.part(rows(y, self.HSIDE, x), self.fur, sep=.8)
        self.face_side(cv, x, y, p)
        h = self.flipper(cv, 16 + x, y + 14, arm, ARM_SIDE, 1)
        self.an.update(hand=h, head=[15 + x, y], neck=[16 + x, y + 11], back=[12 + x, y + 13])

    def side_body(self, x, y, g, hump, tx):
        return limb([(17 + x, y + 8), (18 + x, y + 13), (15 + x, g - 5)], 5.4, 5.7) | \
            limb([(15 + x, g - 5), (9 + tx, g - 4 - hump), (4 + tx, g - 1)], 5.6, 1.6)

    def side_swim(self, cv, p):
        """Long and low: head up, back just breaking the surface."""
        y, w = self.swim_y, (0, 1, 0, -1)[p.f]
        self.tail_fluke(cv, 3, y + 9 + w, 0)
        body = limb([(18, y + 7), (12, y + 9), (3, y + 9 + w)], 5.6, 1.6)
        cv.part(body, self.fur)
        self.torso(cv, "side", 0, y + 5, body)
        cv.part(rows(y, self.HSIDE, 1), self.fur)
        self.face_side(cv, 1, y, p)
        self.flipper(cv, 15, y + 9, p.arm, ARM_SIDE, 1)
        self.an.update(head=[16, y], neck=None, back=[10, y + 6], hand=None)

    def sleep(self, cv, d, p):
        """Flopped on the belly, chin on the sand."""
        g = self.g
        if d == "side":
            for m in (limb([(24, g - 2), (28, g - 6)], 1.4, 1.6), limb([(24, g - 1), (28, g - 1)], 1.4, 1.5)):
                cv.part(flipx(m), self.fur)
            body = {q for q in flipx(limb([(11, g - 5), (18, g - 5), (25, g - 1)], 6, 1.5)) if q[1] <= g}
            cv.part(body, self.fur)
            self.torso(cv, "side", -2, g - 9, body)
            hy = g + 1 - len(self.HSIDE)
            cv.part(rows(hy, self.HSIDE, 3), self.fur, sep=.6)
            self.face_side(cv, 3, hy, p)
            self.flipper(cv, 13, g - 5, "down", ARM_SIDE, -1)
            self.an.update(head=[18, hy])
            return
        cv.part(limb([(24, g - 2), (28, g - 6)], 1.4, 1.6), self.fur)
        cv.part(limb([(24, g - 1), (28, g - 1)], 1.4, 1.5), self.fur)
        body = {q for q in limb([(11, g - 5), (18, g - 5), (25, g - 1)], 6, 1.5) if q[1] <= g}
        cv.part(body, self.fur)
        self.torso(cv, "side", 4, g - 9, body)
        hx, hy = 10, g + (0 if len(self.HEAD) == 11 else 11 - len(self.HEAD)) - 11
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
    sh, ex = 7, 7.5     # shoulder and ear offsets
    teeth = True
    snout = "brown:1"

    def ears_front(self, cv, x, y, back=False):
        for s in (-1, 1):
            m = ell(x + s * self.ex - .5, y + 2, 2.1, 2.1)
            cv.part(m, self.fur)
            if not back:
                cv.flat(ell(x + s * self.ex - .5 + s * .3, y + 2, 1.1, 1.1), "pink:1")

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
            if self.teeth:
                cv.flat({(x - 1, y + 9), (x, y + 9)}, WHITE)
        else:
            self.smile(cv, {(x + i, y + 9) for i in range(-3, 3)}, mix(fur[0], INK, .4))
            if self.teeth:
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
        body = {q for q in spans(x, g + 1 - len(self.BODY) + by, self.BODY) if q[1] <= g - (0 if sit else 1)}
        cv.part(body, self.fur)
        cv.part({q for q in spans(x, g + 2 - len(self.BODY) + by, [w - 6 for w in self.BODY[1:-1]]) if q in body and q[1] < g}, self.belly, sep=False,
                light=-.75, dark=.55)
        self.torso(cv, "down", x, g + 1 - len(self.BODY) + by, body)
        for s, l in ((-1, p.fl), (1, p.fr)):
            cv.part(spans(self.cx + s * (5 if not sit else 6), g - 2 - l, [4, 6, 6]), self.snout_ramp())
        for s in (-1, 1):
            a = "lap" if sit else p.arm
            if p.kind == "act":
                a = p.arm if s > 0 else "down"
            if p.kind == "walk":
                a = {"fwd": ("fwd", "back"), "back": ("back", "fwd")}.get(p.arm, ("down", "down"))[s > 0]
            h = self.limb_to(cv, x + s * self.sh - (s < 0), g + 4 - len(self.BODY) + by, ARM_FRONT, a, s, k=.85)
            cv.part(ell(h[0], h[1], 1.2, 1.2), self.snout_ramp(), sep=False)
            if s > 0:
                self.an["hand"] = list(h)
        self.ears_front(cv, x, y)
        self.tuft(cv, x, y)
        cv.part(spans(x, y, self.HEAD), self.fur)
        self.face_front(cv, x, y, p)
        self.an.update(head=[x, y], neck=[x, y + len(self.HEAD)], back=[x, y + len(self.HEAD) + 1])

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
            h = self.limb_to(cv, x + s * self.sh - (s < 0), g + 4 - len(self.BODY) + by, ARM_FRONT, a, s, k=.85)
            if s < 0:
                self.an["hand"] = list(h)
        body = {q for q in spans(x, g + 1 - len(self.BODY) + by, self.BODY) if q[1] <= g - (0 if sit else 1)}
        cv.part(body, self.fur)
        self.back_mark(cv, x, g + 5 - len(self.BODY) + by)
        self.torso(cv, "up", x, g + 1 - len(self.BODY) + by, body)
        self.ears_front(cv, x, y, True)
        self.tuft(cv, x, y)
        cv.part(spans(x, y, self.HEAD), self.fur)
        self.an.update(head=[x, y], neck=[x, y + len(self.HEAD)], back=[x, y + len(self.HEAD) + 1])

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
        body = {q for q in rows(g + 1 - len(self.SBODY) + by, self.SBODY, x) if q[1] <= g - (0 if sit else 1)}
        cv.part(body, self.fur)
        cv.part(rows(g + 2 - len(self.SBODY) + by, [(18, 24)] * 4 + [(17, 24)] * 3 + [(15, 24)] * 2, x), self.belly, sep=False,
                clip={q for q in body if q[1] < g}, light=-.75, dark=.55)
        cv.flat(rows(g - 8 + by, [(7, 8), (6, 9), (7, 8)], x), ramp(self.accent)[3])
        self.torso(cv, "side", x, g + 1 - len(self.BODY) + by, body)
        if sit:
            cv.part(rows(g - 2, [(16, 22), (15, 23), (15, 23)]), self.snout_ramp())
        else:
            cv.part(rows(g - 3 - p.nl, [(9, 13), (9, 14), (9, 15), (9, 15)], p.na + x // 2), self.snout_ramp())
        cv.part(rows(y, self.HSIDE, x), self.fur)
        self.tuft(cv, x + 16, y)
        self.ear_side(cv, x, y)
        self.face_side(cv, x, y, p)
        h = self.limb_to(cv, 15 + x, g + 4 - len(self.SBODY) + by, ARM_SIDE, "lap" if sit else p.arm, k=.9)
        cv.part(ell(h[0], h[1], 1.2, 1.2), self.snout_ramp(), sep=False)
        self.an.update(hand=list(h), head=[15 + x, y], neck=[15 + x, y + 12], back=[11 + x, y + 13])

    def sleep(self, cv, d, p):
        """A perfect furry loaf."""
        g = self.g
        if d == "side":
            cv.part(rows(g - 11, [(9, 16), (6, 19), (4, 21), (3, 22), (2, 23), (2, 23), (2, 23), (2, 23), (2, 23), (2, 23), (2, 22), (4, 20)]), self.fur)
            cv.flat(rows(g - 9, [(8, 10), (7, 11), (8, 10)]), ramp(self.accent)[3])
            cv.part(rows(g - 2, [(7, 12), (6, 13), (6, 13)]), self.snout_ramp())
            hy = g + 1 - len(self.HSIDE)
            cv.part(rows(hy, self.HSIDE, 3), self.fur)
            self.tuft(cv, 19, hy)
            self.ear_side(cv, 3, hy)
            self.face_side(cv, 3, hy, p)
            self.an.update(head=[18, hy])
            return
        body = rows(g - 11, [(15, 22), (12, 25), (10, 27), (9, 28), (8, 29), (8, 29), (8, 29), (8, 29), (8, 29), (8, 29), (9, 29),
                             (11, 27)])
        cv.part(body, self.fur)
        cv.flat(rows(g - 9, [(21, 23), (20, 24), (21, 23)]), ramp(self.accent)[3])
        cv.part(rows(g - 2, [(19, 24), (18, 25), (18, 25)]), self.snout_ramp())
        hx, hy = 10, g + 1 - len(self.HEAD)
        self.ears_front(cv, hx, hy, d == "up")
        self.tuft(cv, hx, hy)
        cv.part(spans(hx, hy, self.HEAD), self.fur)
        if d != "up":
            self.face_front(cv, hx, hy, p)
        self.an.update(head=[hx, hy])
