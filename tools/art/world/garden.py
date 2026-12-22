"""The Sunken Garden: the bell that goes down, the bell that rings, and what grows between them."""
import math

from fixtures import daylight, drifts, pillow
from lib import Cv, c, col, rng
from nature import ROCK, boulder, finish

D = {}


def obj(*ids):
    def w(fn):
        for i in ids:
            assert i not in D, i
            D[i] = fn
        return fn
    return w


SEA = [col(v) for v in ("teal0", "stone1", "stone2", "stone3", "stone4")]      # stone that has been down here a while


def sprig(t, x, y, ramp):
    """A cushion of brain coral sitting at (x, y)."""
    t.ball(x, y - 2, 4.6, 3.6, ramp, [f"{ramp}1", f"{ramp}2", f"{ramp}3"])
    t.pts([(x - 2, y - 3), (x - 1, y - 2), (x, y - 3), (x + 1, y - 4), (x + 2, y - 2), (x + 3, y - 3), (x - 3, y - 1), (x, y), (x + 1, y)], f"{ramp}1")


def bell(t, cx, top, h, r0, r1, tones):
    """A bell in profile: shoulders r0 at the top, lip r1 at the bottom. tones: dark -> light (4)."""
    for j in range(h):
        k = j / (h - 1)
        w = r0 * math.sin(min(1, k * 3.2 + .35) * math.pi / 2) + (r1 - r0) * max(0, (k - .35) / .65) ** 2.2
        for x in range(round(cx - w), round(cx + w) + 1):
            u = (x - cx) / max(1, w)
            t.px(x, top + j, tones[3] if -.72 < u < -.4 and k < .82 else tones[2] if u < .2 else tones[1] if u < .72 else tones[0])
    t.rect(round(cx - r1), top + h - 2, round(r1 * 2) + 1, 1, tones[3])
    t.rect(round(cx - r1), top + h - 1, round(r1 * 2) + 1, 1, tones[1])


@obj("door_sunken_garden")
def crane(s, d):
    """A timber crane on the shore with the diving bell on its hook, round window and all."""
    t = Cv(64, 80)
    # foot: stone block, winch
    boulder(t, [(2, 77), (2, 70), (6, 66), (26, 66), (30, 70), (30, 77)], ROCK, [([(6, 66), (26, 66), (22, 69), (8, 69)], 4)])
    for x in (12, 18):
        t.rect(x, 14, 3, 54, "wood2"); t.rect(x, 14, 1, 54, "wood3"); t.rect(x + 2, 14, 1, 54, "wood1")
    for y in range(20, 64, 11):
        t.line(13, y + 9, 19, y, "wood3"); t.line(13, y + 10, 19, y + 1, "wood1")
    t.line(20, 38, 40, 15, "wood2", 3); t.line(19, 37, 39, 14, "wood3")                 # brace
    t.rect(6, 10, 48, 4, "wood2"); t.rect(6, 10, 48, 1, "wood3"); t.rect(6, 13, 48, 1, "wood1")
    t.rect(4, 9, 5, 7, "stone1"); t.rect(4, 9, 5, 1, "stone3"); t.rect(4, 9, 1, 7, "stone2")   # counterweight
    t.ell(44, 9, 4, 4, "yellow1"); t.ell(43.6, 8.6, 3, 3, "yellow2"); t.ell(44, 9, 1.2, 1.2, "wood0")
    t.line(16, 57, 40, 7, "sand1")                                                       # rope to the winch
    t.ell(16, 57, 5, 5, "wood1"); t.ell(15.6, 56.6, 4, 4, "sand2"); t.ell(16, 57, 1.6, 1.6, "ink2")
    for y in (55, 57, 59):
        t.rect(13, y, 6, 1, "sand1")
    t.line(16, 57, 23, 61, "ink2"); t.rect(22, 60, 3, 3, "red2")
    t.outline()
    b = Cv(64, 80)
    b.rect(44, 12, 1, 18, "sand2"); b.rect(45, 12, 1, 18, "sand1")
    b.rect(42, 27, 6, 3, "yellow1"); b.rect(42, 27, 6, 1, "yellow3")
    bell(b, 44, 30, 32, 12, 16, [col(v) for v in ("wood1", "yellow0", "yellow1", "yellow2")])
    for y in (39, 54):
        b.rect(31, y, 27, 1, "yellow3")
        for x in range(32, 58, 4):
            b.px(x, y + 1, "wood1")
    b.outline()
    b.ell(43, 47, 6, 5.6, "wood1"); b.ell(43, 47, 5, 4.6, "yellow3"); b.ell(43, 47, 4, 3.6, "yellow2")
    b.ell(43, 47, 3.4, 3, "ice2"); b.line(41, 48, 44, 45, "white3"); b.px(45, 48, "ice1")
    t.blit(b, 0, 0)
    for x in (33, 55):                                                                  # ballast bags on the lip
        t.rect(x - 2, 62, 5, 5, "sand1"); t.rect(x - 2, 62, 5, 1, "sand3"); t.rect(x - 2, 66, 5, 1, "wood2"); t.px(x, 61, "wood1")
    if s == "winter":
        pillow(t, 6, 7, 32, 3); pillow(t, 35, 28, 17, 4, 2); pillow(t, 4, 64, 24, 3, 1)
    return finish(t, (40, 76, 22, 2.6), outline=False)


@obj("exit_sunken_garden")
def rope_light(s, d):
    t = daylight(("ice", 3))(s, d)
    q = Cv(32, 32)
    q.rect(15, 0, 2, 27, "sand2")
    for y in range(0, 27, 3):
        q.px(16, y, "sand1"); q.px(15, y + 1, "sand3")
    q.rect(13, 24, 6, 4, "stone2"); q.rect(13, 24, 6, 1, "stone4"); q.rect(13, 27, 6, 1, "stone1")
    q.rect(17, 9, 4, 3, "red2"); q.rect(17, 9, 4, 1, "red3")
    q.outline()
    t.blit(q, 0, 0)
    return t


@obj("founders_bell")
def founders_bell(s, d):
    """The bell the founders sank, green with years, in a frame the coral has taken over."""
    t = Cv(56, 60)
    for x in (4, 44):
        t.rect(x, 12, 8, 44, SEA[2]); t.rect(x, 12, 2, 44, SEA[3]); t.rect(x + 6, 12, 2, 44, SEA[1])
        for y in (22, 33, 45):
            t.rect(x, y, 8, 1, SEA[1])
        t.rect(x - 2, 53, 12, 4, SEA[2]); t.rect(x - 2, 53, 12, 1, SEA[4]); t.rect(x - 2, 56, 12, 1, SEA[1])
    t.rect(1, 6, 54, 7, SEA[3]); t.rect(1, 6, 54, 1, SEA[4]); t.rect(1, 11, 54, 2, SEA[1])
    for x in (15, 28, 41):
        t.rect(x, 7, 1, 4, SEA[2])
    t.outline()
    b = Cv(56, 60)
    b.rect(25, 12, 6, 5, "teal1"); b.rect(25, 12, 6, 1, "teal2")
    bell(b, 28, 16, 28, 9, 14, [col(v) for v in ("teal0", "teal1", "teal2", "teal3")])
    b.rect(18, 34, 21, 1, "yellow1"); b.rect(18, 36, 21, 1, "teal1")
    for x, y in ((22, 22), (24, 30), (33, 26), (20, 39), (30, 40)):                     # bronze still showing through
        b.rect(x, y, 3, 2, "yellow1"); b.px(x, y, "yellow2")
    b.art(25, 22, [".w.w.", "wwwww", ".www.", "..w.."], dict(w="yellow2"))
    b.outline()
    b.ell(28, 46, 2.4, 2.4, "ink2"); b.px(27, 45, "ink3")
    t.blit(b, 0, 0)
    k = Cv(56, 60)
    for x, y, r in ((5, 56, "pink"), (49, 56, "orange"), (45, 7, "pink"), (8, 7, "orange")):
        sprig(k, x, y, r)
    for x, y, n in ((10, 13, 10), (15, 13, 6), (46, 13, 8), (52, 13, 12)):                # weed hanging from the beam
        for j in range(n):
            k.px(x + (j // 2) % 2, y + j, "grass1" if j % 3 else "grass2")
    k.outline()
    t.blit(k, 0, 0)
    return finish(t, (28, 57, 26, 2.4), outline=False)


@obj("kelp_tall")
def kelp(s, d):
    fr = []
    for k in range(4):
        t = Cv(24, 64)
        t.ell(12, 60, 7, 2.6, SEA[1]); t.ell(11.6, 59.4, 6, 2, SEA[2])
        for x0, top, r, ph in ((7, 16, "jungle", 1), (17, 10, "forest", 2.4), (12, 3, "jungle", 0)):
            for y in range(top, 60):
                f = (60 - y) / 60
                x = x0 + math.sin(y * .16 + ph + math.sin(k * math.pi / 2) * .5) * 2.6 * f + math.sin(k * math.pi / 2 + ph) * 1.6 * f
                x = round(x)
                t.rect(x, y, 2, 1, f"{r}2"); t.px(x + 1, y, f"{r}1")
                q = (y - top) % 6
                side = 1 if ((y - top) // 6) % 2 else -1
                if q < 4 and y < 56:                                                     # blades with a float at the root
                    n = (2, 4, 4, 2)[q]
                    for i in range(1, n + 1):
                        t.px(x + (1 + i if side > 0 else -i), y + (i > 2), f"{r}3" if q < 2 else f"{r}2")
                    if q == 3:
                        t.px(x + (2 if side > 0 else -1), y, "yellow2")
        fr.append(finish(t))
    return fr


@obj("coral_fan")
def fan(s, d):
    t = Cv(32, 32)
    t.ell(16, 28.6, 7, 2.4, SEA[1]); t.ell(15.6, 28, 6, 2, SEA[3])
    m = t.m_ell(15.5, 14.5, 14, 12.4) & t.m_poly([(16, 31), (-6, 13), (-2, -4), (34, -4), (38, 13)])
    t.put(m, "purple1")
    for i in range(-5, 6):                                                              # ribs and lattice
        a = math.pi / 2 + i * .27
        for l in range(2, 27):
            x, y = 15.5 + math.cos(a) * l * 1.06, 28 - math.sin(a) * l
            xi, yi = round(x), round(y)
            if 0 <= xi < 32 and 0 <= yi < 32 and m[yi, xi]:
                t.px(xi, yi, "pink2" if i < 2 else "purple2")
                if l % 5 == 0:
                    t.px(xi + 1, yi, "pink2" if i < 2 else "purple2")
    for i in range(-5, 6):
        a = math.pi / 2 + i * .27
        for l in (24, 25, 26, 27, 23, 22):
            xi, yi = round(15.5 + math.cos(a) * l * 1.06), round(28 - math.sin(a) * l)
            if 0 <= xi < 32 and 0 <= yi < 32 and m[yi, xi]:
                t.px(xi, yi, "pink3")
                break
    t.rect(14, 24, 4, 5, "purple1"); t.rect(14, 24, 1, 5, "pink2")
    return finish(t, (16, 29.6, 9, 1.8))


def small_fan(w, h, ramp, bright, spread, lean=0):
    """A younger fan than the purple ones: open fingers, no lattice."""
    def draw(s, d):
        t = Cv(w, h)
        cx = w / 2 - .5
        t.ell(cx + .5, h - 3.4, w * .24, 2, SEA[1]); t.ell(cx, h - 4, w * .2, 1.6, SEA[3])
        n = 4
        for i in range(-n, n + 1):
            a = math.pi / 2 + i * spread / n + lean
            r = (h - 7) * (1 - .035 * i * i) - (i % 2) * 2
            for l in range(1, round(r) + 1):
                x, y = round(cx + math.cos(a) * l * w / h), round(h - 5 - math.sin(a) * l)
                if 1 <= x < w - 1 and 1 <= y < h:
                    t.px(x, y, f"{ramp}2" if i % 2 else f"{ramp}3")
                    if l > r * .55: t.px(min(w - 2, x + 1), y, f"{ramp}2")
            x, y = round(cx + math.cos(a) * r * w / h), round(h - 5 - math.sin(a) * r)
            if 1 <= x < w - 1 and 1 <= y < h: t.px(x, y, bright)
        t.rect(round(cx) - 1, h - 8, 3, 4, f"{ramp}1"); t.px(round(cx) - 1, h - 8, f"{ramp}2")
        return finish(t, (cx, h - 2.6, w * .28, 1.4))
    return draw


D["coral_fan_gold"] = small_fan(26, 26, "orange", "yellow3", 1.05)
D["coral_fan_rose"] = small_fan(20, 20, "pink", "white3", .85, .12)


@obj("coral_branch")
def branch(s, d):
    t = Cv(32, 34)
    t.ell(16, 30.6, 8, 2.4, SEA[1]); t.ell(15.6, 30, 7, 2, SEA[3])
    def arm(x, y, a, l, w):
        for k in range(l):
            px, py = x + math.cos(a) * k, y - math.sin(a) * k
            t.rect(round(px), round(py), w, 2, "teal2"); t.px(round(px) + w - 1, round(py), "teal1"); t.px(round(px) + w - 1, round(py) + 1, "teal1")
        ex, ey = round(x + math.cos(a) * l), round(y - math.sin(a) * l)
        t.rect(ex, ey, w, 2, "teal3"); t.px(ex, ey, "white3")
        return x + math.cos(a) * l * .55, y - math.sin(a) * l * .55
    for x, a, l, w in ((15, 1.57, 24, 3), (14, 2.3, 17, 3), (17, .85, 16, 3), (13, 2.8, 9, 2), (17, .35, 8, 2)):
        jx, jy = arm(x, 28, a, l, w)
        if l > 15:
            arm(jx, jy, a + .75, l // 3, 2); arm(jx, jy, a - .75, l // 3, 2)
    return finish(t, (16, 31.4, 9, 1.8))


@obj("coral_tower")
def tower(s, d):
    t = Cv(36, 48)
    boulder(t, [(3, 45), (4, 38), (11, 33), (26, 33), (32, 39), (33, 45)], SEA, [([(11, 33), (24, 33), (20, 37), (9, 37)], 4)])
    t.outline()
    tubes = [(6, 25, 5, 15, "orange"), (24, 20, 6, 20, "pink"), (12, 6, 8, 32, "orange"), (19, 14, 6, 25, "yellow"), (28, 30, 5, 10, "orange"), (3, 33, 5, 8, "pink")]
    for x, y, w, h, r in tubes:
        q = Cv(36, 48)
        lo = {"yellow": 0}.get(r, 1)
        q.cyl(x, y, w, h, (f"{r}{lo + 2}", f"{r}{lo + 1}", f"{r}{lo + 1}", f"{r}{lo}"))
        for j in range(y + 5, y + h - 1, 5):
            q.rect(x + 1, j, w - 2, 1, f"{r}{lo}")
        q.ell(x + w / 2 - .5, y, w / 2 + .6, 2, f"{r}{lo + 2}"); q.ell(x + w / 2 - .5, y, w / 2 - .8, 1, f"{r}0")
        q.outline(); t.blit(q, 0, 0)
    q = Cv(36, 48)
    q.ball(10, 41, 5, 4, "purple", ["purple1", "purple2", "purple3"]); q.pts([(8, 40), (10, 39), (12, 41), (10, 42)], "purple1")
    q.ball(27, 43, 4, 3, "teal", ["teal1", "teal2", "teal3"]); q.pts([(25, 42), (28, 43)], "teal1")
    q.outline(); t.blit(q, 0, 0)
    return finish(t, (18, 45.4, 16, 2), outline=False)


@obj("anemone")
def anemone(s, d):
    fr = []
    for k in range(4):
        t = Cv(24, 20)
        t.cyl(8, 11, 8, 7, ("red3", "red2", "red2", "red1")); t.ell(12, 17, 5.4, 1.6, "red1")
        t.outline()
        q = Cv(24, 20)
        for i in range(9):
            a = math.pi * (i + .5) / 9
            sw = math.sin(k * math.pi / 2 + i * .8) * 1.3
            x1, y1 = 11.5 + math.cos(a) * 4, 11 - math.sin(a) * 1.5
            x2, y2 = 11.5 + math.cos(a) * 9 + sw, 10.5 - math.sin(a) * 8
            q.line(x1, y1, x2, y2, "pink2" if i % 2 else "pink3"); q.px(round(x2), round(y2), "yellow3"); q.px(round(x2), round(y2) + 1, "pink3")
        q.outline(); t.blit(q, 0, 0)
        t.ell(11.5, 11, 4.4, 1.6, "pink3"); t.ell(11.5, 11, 2.4, .9, "red1")
        fr.append(finish(t, (12, 17.6, 7, 1.4), outline=False))
    return fr


@obj("sunken_arch")
def arch(s, d):
    """What is left of the founders' garden gate."""
    t = Cv(64, 68)
    for x, top in ((3, 20), (48, 26)):
        t.rect(x, top, 13, 44, SEA[2]); t.rect(x, top, 3, 44, SEA[3]); t.rect(x + 10, top, 3, 44, SEA[1])
        for j, y in enumerate(range(top + 6, 62, 8)):
            t.rect(x, y, 13, 1, SEA[1]); t.rect(x, y + 1, 9, 1, SEA[3]); t.rect(x + (4 if j % 2 else 8), y - 7, 1, 7, SEA[1])
        t.rect(x - 2, 61, 17, 5, SEA[2]); t.rect(x - 2, 61, 17, 1, SEA[4]); t.rect(x - 2, 65, 17, 1, SEA[1])
    m = t.m_ell(32, 28, 30, 25) & ~t.m_ell(32, 29, 17, 15) & t.m_rect(0, 0, 64, 28)
    m &= ~t.m_poly([(45, 0), (50, 9), (47, 14), (53, 21), (64, 24), (64, 0)])            # the bite the storm took
    t.put(m, SEA[2]); t.put(m & ~t.m_ell(33, 30, 29.4, 25), SEA[4]); t.put(m & t.m_ell(32, 28.6, 19.4, 17), SEA[1])
    for i in range(1, 7):
        a = math.pi * i / 7.4 + .32
        t.line(32 - math.cos(a) * 18, 28 - math.sin(a) * 15.5, 32 - math.cos(a) * 29, 28 - math.sin(a) * 24, SEA[1])
    t.a[~t.m_rect(0, 0, 64, 67)] = 0
    t.outline()
    t.ell(31, 9, 4.4, 4, SEA[4]); t.ell(31.4, 9.4, 3.6, 3.2, SEA[2]); t.art(29, 7, ["w.w.w", "wwwww", ".www.", "..w.."], dict(w=SEA[4]))   # a shell on the keystone
    q = Cv(64, 68)
    r = rng("arch")
    for x, y, n in ((6, 21, 12), (11, 24, 7), (17, 14, 9), (24, 9, 6), (38, 8, 10), (50, 28, 9), (57, 27, 15), (42, 11, 5)):
        for j in range(n):
            xx = x + round(math.sin(j * .8 + x))
            q.px(xx, y + j, "grass1"); q.px(xx + 1, y + j, "grass2" if j % 3 else "grass3")
    for x, y, rr in ((5, 65, "pink"), (57, 65, "orange"), (54, 26, "pink")):
        sprig(q, x, y, rr)
    q.outline(); t.blit(q, 0, 0)
    for _ in range(9):
        x, y = r.choice((4, 8, 12, 50, 54, 58)), r.randrange(32, 60)
        t.px(x, y, "teal2"); t.px(x + 1, y, "teal1")
    return finish(t, outline=False)


@obj("bubble_vent")
def bubble_vent(s, d):
    fr = []
    for k in range(4):
        t = Cv(20, 40)
        boulder(t, [(2, 37), (3, 32), (7, 28), (13, 28), (17, 33), (18, 37)], SEA, [([(7, 28), (13, 28), (11, 31), (6, 31)], 4)])
        t.ell(10, 29, 3, 1.3, "ink1")
        finish(t, (10, 37, 9, 1.6))
        for i, (x, r) in enumerate(((10, 1), (8, 1.6), (12, 2.2), (9, 2.8))):              # each bubble climbs a quarter of the way
            y = 27 - (i + k / 4) * 6.4
            r = r + k * .14
            x += math.sin((i + k / 4) * 2.2) * 1.6
            q = Cv(20, 40)
            q.ell(x, y, r + .4, r + .4, c("ice", 3, 120))
            q.outline(color=c("ice", 3))
            t.blit(q, 0, 0)
            t.px(round(x - r * .5), round(y - r * .5), "white3")
        fr.append(t)
    return fr
