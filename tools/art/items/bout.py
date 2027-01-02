"""Effects of a bout, for the `fx` atlas: what a swing leaves in the air, what a hit does, and what becomes of the beaten.

Swings come in five directions, `_side` (right), `_downside`, `_down`, `_upside` and `_up`; the left ones are mirrored. Their anchor is the
feet of whoever swings, and the outer edge of the shape is the reach of the weapon, 6 pixels above the floor.
"""
import math

from fx import chip, fly, puff, ring, star
from px import Px

DIRS = {"side": 0, "downside": 45, "down": 90, "upside": -45, "up": -90}
LIFT = 6


def arc(reach, a0, a1, width, tones, motes=None, n=4):
    """A crescent that runs from a0 to a1 (degrees, clockwise on the screen), widest at its head. `tones`: outer edge inwards."""
    size = reach * 2 + 8
    mid, fr = size / 2, []
    span = a1 - a0
    for f in range(n):
        p = Px(size, size)
        head = min(1, (f + 1.3) / (n - .7))
        tail = max(0, (f - .75) / (n - 1.1))
        wide = width * (1, 1, .8, .45)[min(3, round(f * 3 / (n - 1)))]
        for y in range(size):
            for x in range(size):
                dx, dy = x + .5 - mid, y + .5 - mid
                r = math.hypot(dx, dy)
                if not reach - width - 1 < r <= reach + .3:
                    continue
                d = math.degrees(math.atan2(dy, dx))
                k = next((v for v in ((d + t - a0) / span for t in (-720, -360, 0, 360, 720)) if tail <= v <= head), None)
                if k is None:
                    continue
                w = wide * math.sin(math.pi * min(1, .06 + .62 * (k - tail) / max(.01, head - tail))) ** .8
                if r > reach - w:
                    ramp, tone = tones[min(len(tones) - 1, int((reach - r) / max(1, w) * len(tones)))]
                    p.dot(x, y, ramp, tone, 255 if f < n - 1 else 190)
        if motes:
            a = math.radians(a0 + span * head)
            for i, (back, out) in enumerate(((8, 3), (20, 1), (-4, -4), (30, -7))):
                b = a - math.radians(back) * (1 if span > 0 else -1)
                q = reach + out - f
                p.dot(round(mid + q * math.cos(b)), round(mid + q * math.sin(b)), *motes)
                if i == 0 and f < n - 1:
                    p.dot(round(mid + q * math.cos(b)) + 1, round(mid + q * math.sin(b)), *motes)
        fr.append(p)
    return fr, round(mid), round(mid) + LIFT


def line(reach, half, a, tones, spark=False, n=4):
    """A thrust: a lance of air that shoots out and thins away from behind."""
    size = reach * 2 + 14
    mid, fr = size / 2, []
    s, k = math.sin(math.radians(a)), math.cos(math.radians(a))
    for f in range(n):
        p = Px(size, size)
        lo, hi = ((6, .62), (9, 1), (20, 1), (reach * .74, 1))[f]
        hi *= reach
        fat = half * (1, 1, .7, .4)[f]
        for y in range(size):
            for x in range(size):
                dx, dy = x + .5 - mid, y + .5 - mid
                u, v = dx * k + dy * s, abs(dy * k - dx * s)
                if not lo <= u <= hi:
                    continue
                t = (u - lo) / (hi - lo)
                w = fat * (.25 + .9 * t if t < .8 else (1 - t) / .2 * .95 + .1)
                if v <= w:
                    p.dot(x, y, *(tones[0] if v < w * .45 else tones[1] if v < w * .8 or t > .6 else tones[2]))
                elif f and abs(v - half - 2) < .6 and .2 + .1 * f < t < .62:
                    p.dot(x, y, *tones[2])
        if spark and f in (1, 2):
            star(p, round(mid + hi * k), round(mid + hi * s), 4 if f == 1 else 3)
        fr.append(p)
    return fr, round(mid), round(mid) + LIFT


AIR = [("white", 3), ("white", 2), ("sand", 3), ("sand", 2)]           # broom: dust in it
CLEAN = [("white", 3), ("ice", 3), ("ice", 2)]                         # umbrella
KEEN = [("white", 3), ("white", 3), ("ice", 3), ("teal", 3)]           # sword


def swings():
    """name -> (frames, ox, oy, fps)"""
    o = {}
    for d, a in DIRS.items():
        o[f"sweep_{d}"] = (*arc(27, a - 65, a + 65, 9, AIR, ("sand", 2)), 20)
        o[f"sweep_back_{d}"] = (*arc(27, a + 65, a - 65, 9, AIR, ("sand", 2)), 20)
        o[f"poke_{d}"] = (*line(42, 5, a, CLEAN), 20)
        o[f"lunge_{d}"] = (*line(51, 7, a, CLEAN, True), 18)
        o[f"slash_{d}"] = (*arc(22, a - 50, a + 50, 5, KEEN), 24)
        o[f"slash_back_{d}"] = (*arc(22, a + 50, a - 50, 5, KEEN), 24)
        o[f"flourish_{d}"] = (*arc(27, a - 75, a + 75, 8, KEEN, ("yellow", 3)), 20)
    fr, ox, oy = arc(30, -200, 190, 11, AIR, ("sand", 2), 6)
    o["twirl"] = (fr, ox, oy, 20)
    return o


# ---------------------------------------------------------------------------------------------- hits
def burst(size, r, points, ramp, n=4):
    """A star of light with `points` rays that opens in the middle."""
    fr = []
    for f in range(n):
        p, m = Px(size, size), size / 2
        out, hole = r * (.6, 1, 1.1, 1.15)[f], r * (0, 0, .5, .85)[f]
        for y in range(size):
            for x in range(size):
                dx, dy = x + .5 - m, y + .5 - m
                d, a = math.hypot(dx, dy), math.atan2(dy, dx)
                edge = out * (.45 + .55 * abs(math.cos(a * points / 2)) ** 2.2)
                if hole <= d <= edge:
                    p.dot(x, y, *(("white", 3) if d < edge * .62 or f == 0 else (ramp, 3) if d < edge * .85 else (ramp, 2)))
        fr.append(p)
    return fr


def tink():
    """What the lid says: a hard bright cross, a ring, and two sparks that fly back."""
    fr = []
    for f in range(4):
        p = Px(32, 32)
        if f < 3:
            star(p, 16, 16, (7, 5, 3)[f], "ice", 3)
            star(p, 16, 16, (3, 3, 1)[f], "white", 3)
        ring(p, 16, 16, 4 + f * 3, 4 + f * 3, "ice" if f < 3 else "water", 3, 20 * f, 360 + 20 * f, gap=(0, 0, 40, 30)[f])
        for a in (150, 205, 250):
            q = 6 + f * 3
            p.dot(round(16 + q * math.cos(math.radians(a))), round(16 + q * math.sin(math.radians(a))), "yellow", 3)
        fr.append(p)
    return fr


STAR = "..3..\n..3..\n33w33\n.333.\n.3.3."


def stars():
    """Three stars going round a dizzy head. The anchor is the crown."""
    fr = []
    for f in range(6):
        back, front = Px(30, 15), Px(30, 15)
        for k in range(3):
            a = math.tau * (f / 18 + k / 3)
            x, y = 15 + 11 * math.cos(a), 7.5 + 3.6 * math.sin(a)
            far = math.sin(a) < -.3
            if far:
                back.blit(Px(30, 15).s(".2.\n232\n.2.", "yellow", round(x) - 1, round(y) - 1))
            else:
                front.blit(Px(30, 15).s(STAR, "yellow", round(x) - 2, round(y) - 2).outline(("wood", 1)))
        fr.append(back.blit(front))
    return fr


def puff_big():
    dust = [(a, 19 - 5 * (i % 2), puff(5, 5.5 if i % 2 else 7.5, "white", 1, 3)) for i, a in enumerate(range(10, 370, 36))]
    fr = fly(9, 72, 64, dust)
    for f, r in ((0, 11), (1, 10)):
        fr[f].blit(Px(72, 64).ell(36, 32, r, r * .9, "white", 1, 3))
    for f in (4, 5, 6, 7):
        for i, (x, y) in enumerate(((20, 18), (52, 16), (57, 40), (16, 42))):
            if (f + i) % 3:
                star(fr[f], x, y - f, 2 if (f + i) % 3 == 1 else 1)
    return fr


def sneeze():
    """A ring of dust that runs outwards, 1.1 tiles wide."""
    fr = []
    for f in range(5):
        p, r = Px(48, 40), (6, 11, 15, 17.6, 18.4)[f]
        size = (3, 3.6, 3.4, 2.4, 1.3)[f]
        for a in range(0, 360, 30):
            x, y = 24 + r * math.cos(math.radians(a + f * 7)), 22 + r * .82 * math.sin(math.radians(a + f * 7))
            p.blit(Px(48, 40).ell(x, y, size * (1 if a % 60 else .7), size * (.9 if a % 60 else .65), "white", 1, 3))
        fr.append(p)
    return fr


def slam():
    """Dust thrown to both sides where something heavy came down. Its middle is the edge that hit."""
    bits = [(a, sp, puff(3.2, 4.8, "sand", 1, 3)) for a, sp in ((8, 24), (172, 24), (28, 17), (152, 17), (-12, 19), (192, 19))]
    bits += [(a, 22, chip("wood", 3, 2)) for a in (50, 75, 105, 130)]
    return fly(7, 72, 40, bits, g=9, oy=24)


def hop_dust():
    return fly(5, 24, 14, [(170, 7, puff(1.6, 2.6)), (195, 9, puff(1.2, 2)), (150, 5, puff(1, 1.8))], oy=9)


def leaves_light():
    """How those who are grown go: leaves that let go, and the light that held them, upwards."""
    def leaf(t):
        def d(p, x, y, k):
            turn = int(k * 7 + t) % 4
            q = Px(p.w, p.h).s((".33\n332\n22.", "3332\n.22.", "33.\n332\n.22", ".3\n32\n32\n2.")[turn], "grass" if t % 3 else "forest", x - 1, y - 1)
            if k < .96:
                p.blit(q.outline())
        return d
    fr = fly(10, 56, 56, [(a, 15 + 5 * (i % 3), leaf(i)) for i, a in enumerate(range(0, 360, 40))], g=10)
    for f, p in enumerate(fr):
        for i in range(7):
            k = f / 9
            x = 28 + 11 * math.sin(i * 2.4) + 2 * math.sin(f * .8 + i)
            y = 32 + 6 * math.cos(i * 1.7) - k * (20 + 3 * i)
            if k < .9 - i * .04:
                star(p, round(x), round(y), 1 if (f + i) % 2 else 0, "yellow", 3)
                p.dot(round(x), round(y), "white", 3)
    fr[0].blit(Px(56, 56).ell(28, 30, 8, 7, "yellow", 2, 3))
    return fr


def hanger():
    """A coat hanger in flight, a quarter turn a frame."""
    p = Px(19, 19).s("""
        .......33
        ......3..3
        .........3
        ........3
        ........3
        ......44322
        ....443...332
        ..443.......332
        443...........332
        44333333333333332
        """, "wood", 1, 4)
    for x, y in ((8, 4), (9, 4), (7, 5), (10, 5), (10, 6), (9, 7), (9, 8)):
        p.dot(x, y, "stone", 3)
    p.outline()
    fr = []
    for _ in range(4):
        fr.append(p.copy())
        p = p.copy().rot90()
    return fr


def notice():
    """The moment before: it has seen you."""
    p = Px(9, 15)
    p.rect(3, 2, 3, 7, "red", 2).rect(3, 2, 1, 6, "red", 3).rect(4, 9, 1, 1, "red", 1).rect(3, 11, 3, 2, "red", 2)
    p.outline(("white", 3), diag=True)
    return [p.copy().shift(0, d) for d in (1, -1, 0)]


def mended():
    """Half a heart or more coming back: a small one rises out of the crown."""
    fr = []
    for f in range(7):
        p = Px(22, 30)
        y = 22 - f * 2.6
        if f < 6:
            p.blit(Px(22, 30).s(".33.22.\n3w33222\n3333222\n.33322.\n..322..\n...2...", "red", 7, round(y)).outline())
        for i, x in enumerate((4, 17, 11)):
            if (f + i) % 3 == 0:
                star(p, x, round(y) + 6 - i * 2, 1)
        fr.append(p)
    return fr


def build(add):
    for k, (fr, ox, oy, fps) in swings().items():
        trim(add, k, fr, ox, oy, fps)
    for k, fr, fps in (("thump", burst(24, 11, 5, "yellow"), 20), ("thump_last", burst(40, 19, 7, "orange"), 18), ("tink", tink(), 16), ("puff_big", puff_big(), 14),
                       ("sneeze", sneeze(), 16), ("slam", slam(), 16), ("hop_dust", hop_dust(), 16), ("leaves_light", leaves_light(), 12), ("hanger", hanger(), 12)):
        add(k, [p.img() for p in fr], fr[0].w // 2, fr[0].h // 2, fps)
    add("stars", [p.img() for p in stars()], 15, 9, 10)
    add("notice", [p.img() for p in notice()], 4, 14, 12)
    add("mended", [p.img() for p in mended()], 11, 29, 12)


def trim(add, key, fr, ox, oy, fps):
    """Cut to what is used: a swing to one side leaves the other half of its square empty."""
    ims = [p.img() for p in fr]
    b = [im.getbbox() for im in ims]
    assert all(b), key
    x0, y0, x1, y1 = min(q[0] for q in b), min(q[1] for q in b), max(q[2] for q in b), max(q[3] for q in b)
    add(key, [im.crop((x0, y0, x1, y1)) for im in ims], ox - x0, oy - y0, fps)
