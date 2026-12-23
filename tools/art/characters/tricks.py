"""What companions do when nobody asked: two tricks each, four frames of 40x32 with the feet at (20, 28), and asleep, two of 24x24.

The animals are those of critters.py, put into poses; only what they show, balance or cough up is drawn here."""
import math

from critters import COMPANIONS, PupSeal, Sprite
from kit import Canvas, Image, ell, limb, ramp, rows, spans

W, H, OX, OY = 40, 32, 20, 28


def pose(who, view, f=0, nod=0, eyes="open", bob=0, extra=None, before=None):
    """One frame of a companion, standing at (12, 21) of 24x24. `before` and `extra` draw under and over it."""
    cv = Canvas(24)
    who.f, who.bob, who.view, who.nod, who.eyes = f, bob, view, nod, eyes
    if before:
        before(cv, 12, who.top + bob)
    getattr(who, view)(cv, 12, who.top + bob)
    if extra:
        extra(cv, 12, who.top + bob + nod)
    who.nod, who.eyes = 0, "open"
    return cv.finish().image()


def on(im, dx=0, dy=0, flip=False, turn=0, under=None, over=None):
    """The pose on the big frame. turn: quarters, clockwise, about the middle of the animal."""
    out = Image.new("RGBA", (W, H))
    if under:
        out.alpha_composite(under)
    if flip:
        im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    if turn:
        im = im.rotate(-90 * turn, expand=True)
    big = Image.new("RGBA", (W, H))
    big.paste(im, (OX - 12 + dx, OY - 21 + dy))
    out.alpha_composite(big)
    if over:
        out.alpha_composite(over)
    return out


def things(*draw):
    """A picture of small things, each a function of a canvas, with their outlines."""
    out = Image.new("RGBA", (W, H))
    for d in draw:
        cv = Canvas(W, H)
        d(cv)
        out.alpha_composite(cv.finish().image())
    return out


def ticks(pts, colour="white:3"):
    """Thin marks that take no outline."""
    return lambda cv: cv.thin(set(pts), colour)


def spark(x, y, r, colour="yellow:3"):
    return ticks([(x, y)] + [(x + a * i, y + b * i) for i in range(1, r + 1) for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))], colour)


def puff(x, y, r, ramp_="stone:2 stone:3 stone:4 white:2 white:3", wide=1):
    return lambda cv: cv.part(ell(x, y, r * wide, r), ramp_)


def note(x, y):
    """The quaver of the choir's effect."""
    art = "...ab\n...a.a\n...a\n...a\n.aba\nabba\n.bb"
    return lambda cv: [cv.flat({(x + i, y + j)}, "teal:3" if ch == "a" else "teal:2", own="teal")
                       for j, r in enumerate(art.split("\n")) for i, ch in enumerate(r) if ch != "."]


# ---------------------------------------------------------------------------------------- the sixteen
def raptor_door(w):
    """A paw on a handle, a push, and through. The door is a few dots: it is not there."""
    def arm(dx, dy):
        return lambda cv, x, y: cv.part(limb([(15, 15), (17 + dx, 14 + dy)], 1.3, 1.2), w.fur)
    frame = [(31, y) for y in range(6, 28, 2)] + [(x, 5) for x in range(31, 39, 2)] + [(39, y) for y in range(6, 28, 2)]
    ajar = [(31, y) for y in range(6, 28, 2)] + [(34, y + 1) for y in range(4, 26, 2)] + [(32, 5), (33, 4)]
    return [on(pose(w, "side", extra=arm(1, 1)), -2, under=things(ticks(frame))),
            on(pose(w, "side", extra=arm(3, 0)), under=things(ticks(frame)), over=things(spark(31, 20, 1))),
            on(pose(w, "side", 1, extra=arm(4, -1)), 2, under=things(ticks(ajar))),
            on(pose(w, "down", eyes="happy", bob=-1), 3)]


def circles(w, seen=("side", "up", "side", "down"), rx=8, ry=3, dust=True, lift=0):
    out = []
    for f, view in enumerate(seen):
        a = math.tau * (f / 4)
        dx, dy = round(rx * math.sin(a)), round(ry * math.cos(a))
        b = a - .95
        x, y = OX + rx * 1.3 * math.sin(b), OY - 2 + ry * math.cos(b)
        back = things(puff(round(x), round(y), 2.2), puff(round(x) - (3 if dx >= 0 else -3), round(y) - 1, 1.3)) if dust else None
        out.append(on(pose(w, view, f), dx, dy - 1, flip=f == 2, under=back))
    return out


def trike_butt(w):
    hit = things(spark(34, 14, 3), ticks([(33, 9), (37, 11), (37, 17), (33, 19)], "white:3"))
    return [on(pose(w, "side", 0, nod=1), -4), on(pose(w, "side", 1, nod=2), 4, over=hit),
            on(pose(w, "side", 0, nod=1), 3, over=things(ticks([(36, 10), (38, 14), (36, 18)]))), on(pose(w, "down", 0, nod=-1))]


def trike_bow(w):
    return [on(pose(w, "down")), on(pose(w, "down", nod=2)), on(pose(w, "down", nod=5, eyes="shut")), on(pose(w, "down", nod=5, eyes="shut", f=2))]


SOCK = {(x, y) for x in (0, 1, 2) for y in range(7)} | {(3, 5), (4, 5), (3, 6), (4, 6), (3, 7), (4, 7), (1, 7), (2, 7), (5, 6)}


def sock(x, y, lean=0):
    def d(cv):
        m = {(x + a + round(lean * b / 4), y + b) for a, b in SOCK}
        cv.part(m, "red")
        cv.flat({(x + a + round(lean * b / 4), y + b) for a, b in SOCK if b in (1, 3) and a < 3}, "white:3")
        cv.flat({(x + a + round(lean * b / 4), y + b) for a, b in SOCK if b == 6 and a > 3}, "white:2")
    return d


def ptero_sock(w):
    f = [on(pose(w, "down", 2), over=things(sock(29, 16))), on(pose(w, "down", 1, eyes="happy"), over=things(sock(29, 7, 1))),
         on(pose(w, "down", 1, eyes="happy", bob=-1), over=things(sock(29, 6, -1), ticks([(37, 6), (38, 9), (27, 4)]))),
         on(pose(w, "down", 1, eyes="happy"), over=things(sock(29, 7, 1)))]
    return f


def ptero_loop(w):
    trail = lambda a, b: things(ticks([(OX + round(11 * math.sin(math.radians(d))), 15 - round(10 * math.cos(math.radians(d)))) for d in range(a, b, 20)], "ice:3"))  # noqa: E731
    dizzy = things(spark(13, 5, 1), spark(27, 7, 1), spark(21, 2, 1))
    return [on(pose(w, "side", 1), 2, -3), on(pose(w, "side", 1), 5, -4, turn=3, under=trail(150, 200)), on(pose(w, "side", 2), -1, -4, turn=2, under=trail(60, 180)),
            on(pose(w, "down", 0, nod=2, eyes="shut"), -2, over=dizzy)]


class Clapper(PupSeal):
    """The seal pup with its flippers in front."""
    gap = 4

    def behind(self, cv, d, x, y): pass

    def over(self, cv, d, x, y):
        for s in (-1, 1):
            a = x - .5
            cv.part(limb([(a + s * 6.5, y + 11), (a + s * self.gap, y + 9.5)], 1.6, 1.4), self.fur)


def seal_clap(w):
    q = Clapper(w.fur, w.belly, w.accent)
    out = []
    for f, gap in enumerate((6, 1.5, 5, 1.5)):
        q.gap = gap
        hit = things(ticks([(15, 18), (24, 18), (16, 15), (23, 15)])) if f % 2 else None
        out.append(on(pose(q, "down", 0, nod=-1, eyes="happy" if f % 2 else "open"), 0, -(f % 2), over=hit))
    return out


def shell(x, y):
    """A scallop, 9 wide, with (x, y) under the middle of its hinge."""
    def d(cv):
        cv.part(rows(y - 6, [(x - 2, x + 2), (x - 4, x + 4), (x - 4, x + 4), (x - 4, x + 4), (x - 3, x + 3), (x - 1, x + 1)]), "pink")
        cv.flat({(x, y - 5), (x, y - 4), (x, y - 3), (x - 2, y - 4), (x - 3, y - 5), (x + 2, y - 4), (x + 3, y - 5), (x - 1, y - 2), (x + 1, y - 2)}, "pink:1")
    return d


def seal_shell(w):
    return [on(pose(w, "down", f), dx, over=things(shell(OX + dx + lean, 14 + (f == 2)))) for f, dx, lean in ((0, 0, 0), (0, -2, -1), (0, 0, 0), (0, 2, 1))]


def snow_nap(w):
    flake = lambda x, y: ticks([(x, y), (x - 1, y - 1), (x + 1, y - 1), (x - 1, y + 1), (x + 1, y + 1)], "ice:3")  # noqa: E731
    a, b = asleep(w)
    return [on(pose(w, "side", 0)), on(pose(w, "side", 0, nod=2, eyes="shut")), on(a), on(b, over=things(flake(29, 11), flake(33, 6)))]


def snow_roll(w):
    base = pose(w, "side", 0)
    out = []
    for f, dx in enumerate((-8, -3, 3, 8)):
        drift = things(*[puff(OX + dx - 9 - 5 * k, 27, 1.5 - .4 * k, "ice", 2) for k in range(f)][:2]) if f else None
        out.append(on(base, dx, (0, 1, 2, 1)[f], turn=f, under=drift))
    return out


def hyrax_yowl(w):
    def mouth(cv, x, y):
        cv.flat(spans(x, y + 6, [2, 4, 2]), "red:0")
        cv.flat(spans(x, y + 7, [2]), "pink:2")
    return [on(pose(w, "down", nod=1, eyes="shut")), on(pose(w, "down", nod=-1, eyes="shut", extra=mouth)),
            on(pose(w, "down", nod=-1, eyes="shut", bob=-1, extra=mouth), over=things(note(30, 8), ticks([(29, 17), (31, 18), (10, 17), (8, 18)]))),
            on(pose(w, "down"), over=things(note(32, 3)))]


def hyrax_top(w):
    def rock(cv):
        cv.part(rows(20, [(14, 25), (12, 27), (11, 28), (10, 29), (10, 30), (9, 30), (9, 30), (10, 29)]), "orange:0 orange:1 sand:1 sand:2 sand:3")
        cv.flat({(17, 23), (18, 23), (18, 24), (24, 25), (25, 25)}, "orange:1")
    r = things(rock)
    return [on(pose(w, "down", 0), -9, 1, under=r), on(pose(w, "side", 1), -5, -7, under=r), on(pose(w, "down", 0), 0, -7, under=r),
            on(pose(w, "down", 0, nod=-1, eyes="shut"), 0, -7, under=r)]


def newt_hiccup(w):
    ember = lambda x, y, r: things(spark(x, y, r, "orange:3"), ticks([(x, y)], "white:3"))  # noqa: E731
    return [on(pose(w, "side", 0, nod=-1)), on(pose(w, "side", 1, eyes="shut", bob=-3), over=ember(32, 14, 2)),
            on(pose(w, "side", 0), over=things(spark(34, 9, 2, "orange:3"), spark(37, 14, 1), spark(31, 5, 1))),
            on(pose(w, "side", 0), over=things(puff(32, 14, 2.1), puff(35, 9, 1.1)))]


def newt_smoke(w):
    def ring_(x, y, r, th=1.2, gap=False):
        def d(cv):
            m = ell(x, y, r, r * .9) - ell(x, y, r - th, (r - th) * .9)
            if gap:
                m = {(a, b) for a, b in m if not (a > x and abs(b - y) < 1.5 or a < x and b > y + 1)}
            cv.part(m, "stone:2 stone:3 stone:4 white:2 white:3")
        return d
    return [on(pose(w, "side", 0, nod=1, eyes="shut")), on(pose(w, "side", 0, nod=-1), over=things(puff(32, 15, 2.1))),
            on(pose(w, "side", 0, nod=-1), over=things(ring_(32.5, 9, 3.6, 1.6))), on(pose(w, "side", 2, eyes="happy"), over=things(ring_(31.5, 6, 5.2, 1.7)))]


class Star(Sprite):
    """The sprite in another light."""
    gold = None

    def draw(self, cv, d):
        super().draw(cv, d)
        if self.gold:
            a = dict(zip(ramp("yellow:0 yellow:1 yellow:2 yellow:3 white:3"), ramp(self.gold)))
            star = [p for p, own in cv.own.items() if own]
            for p in list(cv.px):
                if p not in star and cv.own.get(p) is False:
                    del cv.px[p]
            for p in star:
                if p in cv.px:
                    cv.px[p] = a.get(cv.px[p], cv.px[p])
                    cv.own[p] = ramp(self.gold)


def sprite_dim(w):
    q = Star(w.fur, w.belly, w.accent)
    rays = things(ticks([(round(OX + r * math.cos(a)), round(17 + r * .92 * math.sin(a))) for i in range(8) for a in [math.tau * (i + .5) / 8] for r in (12, 13, 14)], "yellow:3"))
    out = []
    for f, (gold, eyes) in enumerate(((None, "open"), ("wood:1 wood:2 yellow:0 yellow:1 yellow:2", "open"), ("ink:0 ink:1 purple:0 purple:1 purple:2", "shut"), (None, "happy"))):
        q.gold = gold
        out.append(on(pose(q, "down", 0, eyes=eyes), 0, 0 if f < 3 else -1, under=rays if f == 3 else None))
    return out


def sprite_moon(w):
    """Round and round something in the middle, which is whoever stands there."""
    out = []
    for f, (dx, dy, view) in enumerate(((0, 2, "side"), (8, -2, "up"), (0, -6, "up"), (-8, -2, "down"))):
        a = f / 4 * math.tau
        dots = [(round(OX + 15 * math.sin(a - t)), round(17 - 2 + 7 * math.cos(a - t))) for t in (1.0, 1.35, 1.7, 2.1)]
        out.append(on(pose(w, view, f), dx, dy, under=things(ticks(dots[:2], "yellow:3"), ticks(dots[2:], "yellow:2"))))
    return out


TRICKS = {
    "baby_raptor": (raptor_door, circles), "baby_trike": (trike_butt, trike_bow), "baby_ptero": (ptero_sock, ptero_loop),
    "seal_pup": (seal_clap, seal_shell), "snow_pup": (snow_nap, snow_roll), "hyrax_pup": (hyrax_yowl, hyrax_top),
    "ember_newt": (newt_hiccup, newt_smoke), "star_sprite": (sprite_dim, sprite_moon),
}


# ------------------------------------------------------------------------------------------ asleep
def asleep(w):
    """Curled up on the floor, the head on the paws; the second frame breathes in."""
    out = []
    for f in (0, 1):
        cv = Canvas(24)
        w.f, w.bob, w.view, w.nod, w.eyes = 0, 0, "side", 0, "shut"
        n = len(w.SIDE)
        y = 22 - n
        if isinstance(w, Sprite):
            q = Star(w.fur, w.belly, w.accent)
            q.f, q.view, q.eyes = 0, "down", "shut"
            q.gold = "wood:1 yellow:0 yellow:1 yellow:2 yellow:3" if f == 0 else "yellow:0 yellow:1 yellow:1.5 yellow:2.5 yellow:3"
            q.draw(cv, "down")
            im = cv.finish().image()
            out.append(Image.new("RGBA", (24, 24)))
            out[-1].paste(im, (0, 3))
            continue
        cv.part(ell(8.5, 17 - f * .5, 7.6, 4.4 + f * .5), w.fur)                      # the back
        if hasattr(w, "flame"):
            cv.part(limb([(2.5, 18), (1.8, 15)], 1.4, 1), w.fur)
            w.f = f
            w.flame(cv, 2, 13)
            w.f = 0
        w.head(cv, "side", 15, y)
        cv.part(rows(y, w.SIDE, 2), w.fur)
        w.face_side(Shift(cv, 2), 12, y)
        if not isinstance(w, PupSeal) and not hasattr(w, "flame"):
            cv.part(limb([(3, 19), (7, 21), (12, 20.6)], 1.7, .8), w.fur)             # the tail comes round to the front
        if type(w).__name__ == "BabyPtero":
            cv.part(limb([(4, 16), (12, 19)], 2, 1.2), "ice")
        w.eyes = "open"
        out.append(cv.finish().image())
    return out


class Shift:
    """A canvas that draws a little to the right."""
    def __init__(self, cv, dx):
        self.cv, self.dx, self.px = cv, dx, cv.px

    def m(self, pts):
        return {(x + self.dx, y) for x, y in pts}

    def part(self, m, r, **k):
        return self.cv.part(self.m(m), r, **k)

    def flat(self, m, colour, **k):
        self.cv.flat(self.m(m), colour, **k)

    def dot(self, x, y, colour):
        self.cv.dot(x + self.dx, y, colour)


def table():
    """key -> (frames, ox, oy, fps)"""
    o = {}
    for name, w in COMPANIONS.items():
        for k, fn in enumerate(TRICKS[name], 1):
            ims = fn(w)
            assert len(ims) == 4 and all(im.size == (W, H) for im in ims), (name, k)
            o[f"{name}_trick_{k}"] = (ims, OX, OY, 5)
        o[f"{name}_sleep"] = (asleep(w), 12, 21, 1)
    return o


if __name__ == "__main__":
    import sys
    from sheets import contact
    t = table()
    contact([im for n in COMPANIONS for k in ("trick_1", "trick_2") for im in t[f"{n}_{k}"][0]], 8, 4, 2).save(sys.argv[1])
    contact([im for n in COMPANIONS for im in t[f"{n}_sleep"][0]], 8, 5, 2).save(sys.argv[2])
