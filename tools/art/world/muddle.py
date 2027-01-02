"""The hatch in the meadow, the Cloakroom under it, and what stands about in the Sock Drawer."""
import pathlib
import sys

import numpy as np

from lib import ROOT, Cv, rng

sys.path.append(str(ROOT / "tools" / "art" / "characters"))
D = {}


def obj(id, *a):
    def w(fn):
        assert id not in D, id
        D[id] = lambda s, d: fn(d, *a)
        return fn
    return w


def of(im):
    t = Cv(*im.size)
    t.a = np.array(im.convert("RGBA"))
    return t


def box(t, x, y, w, h, tone=2, ramp="wood"):
    """A board: lit above and on the left."""
    t.rect(x, y, w, h, f"{ramp}{tone}")
    t.rect(x, y, w, 1, f"{ramp}{tone + 1}"); t.rect(x, y, 1, h, f"{ramp}{tone + 1}")
    t.rect(x, y + h - 1, w, 1, f"{ramp}{tone - 1}"); t.rect(x + w - 1, y, 1, h, f"{ramp}{tone - 1}")


def pair(t, x, y, ramp, cuff="white", flip=False, lie=False):
    """A sock, 7 x 9, hanging or lying."""
    s = Cv(9, 11)
    s.poly([(2, 1), (6, 1), (6, 5), (8, 7), (8, 9), (4, 9), (2, 7)], f"{ramp}2")
    s.rect(2, 1, 4, 2, f"{cuff}2" if cuff == "white" else f"{cuff}2"); s.rect(2, 4, 1, 3, f"{ramp}3"); s.rect(2, 5, 4, 1, f"{cuff}3" if cuff == "white" else f"{cuff}3")
    s.rect(7, 8, 1, 1, f"{ramp}1"); s.rect(4, 8, 4, 1, f"{ramp}1")
    s.outline()
    if lie:
        s.a = np.rot90(s.a).copy(); s.w, s.h = s.h, s.w
    t.blit(s, x, y, flip)


# ----------------------------------------------------------------------------------------- up above
@obj("door_cloakroom")
def hatch(d):
    """An oak hatch propped open in the clover, with steps, and a light on down there."""
    t = Cv(48, 44)
    # the lid, leaning back on its chain
    lid = Cv(48, 44)
    lid.poly([(7, 22), (9, 3), (39, 3), (41, 22)], "wood2")
    for x0, x1 in ((15, 14), (22, 21), (28, 29), (34, 35)):
        lid.line(x0, 4, x1, 21, "wood1")
    lid.poly([(9, 3), (39, 3), (39, 5), (9, 5)], "wood3")
    for y in (8, 17):
        k = 1 if y > 10 else 0
        lid.rect(8 - k, y, 32 + 2 * k, 2, "stone1"); lid.rect(8 - k, y, 32 + 2 * k, 1, "stone2")
        for x in (11, 24, 36):
            lid.px(x, y, "stone4")
    lid.ell(24, 13, 2.6, 2.6, "yellow1"); lid.ell(24, 13, 1.4, 1.4, "wood1"); lid.pts([(22, 12), (23, 11)], "yellow3")        # the ring somebody knocks on from the other side
    lid.outline()
    t.blit(lid, 0, 0)
    # the frame and the way down
    f = Cv(48, 44)
    f.rect(5, 22, 38, 20, "stone2"); f.rect(5, 22, 38, 1, "stone3")
    r = rng("hatch")
    for x in range(5, 43, 6):
        f.rect(x, 39, 5, 3, "stone3" if r.random() < .5 else "stone2"); f.rect(x + 5, 39, 1, 3, "stone1")
    for y in range(23, 39, 5):
        f.rect(5, y, 4, 4, "stone3"); f.rect(5, y + 4, 4, 1, "stone1"); f.rect(39, y, 4, 4, "stone2"); f.rect(39, y + 4, 4, 1, "stone1")
    f.rect(10, 24, 28, 15, "ink0")
    for i in range(5):                                     # going down, away from us, into the dark
        y, k = 36 - i * 3, i
        f.rect(11 + k, y, 26 - 2 * k, 3, ("wood2", "wood2", "wood1", "wood1", "wood0")[i]); f.rect(11 + k, y, 26 - 2 * k, 1, ("wood4", "wood3", "wood3", "wood2", "wood1")[i])
    f.rect(21, 36, 7, 1, "yellow3"); f.rect(21, 33, 7, 1, "yellow2"); f.rect(22, 30, 5, 1, "yellow1")                       # a light is on down there
    f.outline()
    t.blit(f, 0, 0)
    t.pts([(9, 20), (8, 23), (39, 20), (40, 23)], "stone4"); t.pts([(8, 21), (9, 22), (40, 21), (39, 22)], "stone2")
    for x, c in ((2, "pink3"), (4, "white3"), (44, "white3"), (45, "pink3"), (1, "white3")):                                # clover that has been let grow
        y = 40 - (x * 3) % 5
        t.rect(x, y, 1, 43 - y, "grass1"); t.px(x - 1, y + 2, "grass2"); t.px(x + 1, y + 1, "grass3"); t.px(x, y, c); t.px(x + 1, y, c); t.px(x, y - 1, c)
    return t


@obj("exit_cloakroom")
def way_up(d):
    """Daylight, and the steps in it."""
    t = Cv(32, 32)
    for i, a in enumerate((60, 90, 130)):
        m = t.m_poly([(2 + i * 3, 31), (6 + i * 2, 1), (26 - i * 2, 1), (30 - i * 3, 31)])
        t.a[m] = (253, 240, 168, a)
    for i, y in enumerate((25, 19, 13, 7)):
        box(t, 6 + i, y, 20 - 2 * i, 4, 3 - (i < 1))
        t.rect(8 + i, y + 4, 16 - 2 * i, 1, "wood0")
    return t


# ----------------------------------------------------------------------------------------- the Cloakroom
def pegg(d, hats):
    import pegg as who
    return [of(im) for im in who.sprite(hats)]


for n in (0, 6, 12, 18, 24):
    obj("pegg" + (f"_{n}" if n else ""), n)(pegg)


@obj("dumb_waiter")
def dumb_waiter(d):
    """A lift for dinners. Nobody has told it that it takes people."""
    t = Cv(32, 52)
    box(t, 1, 6, 30, 45, 2)
    t.poly([(0, 7), (4, 2), (28, 2), (31, 7)], "wood3"); t.rect(4, 2, 24, 1, "wood4"); t.rect(0, 7, 32, 2, "wood1")
    t.rect(4, 11, 24, 30, "ink0")
    t.rect(6, 22, 20, 18, "wood1"); t.rect(6, 22, 20, 2, "wood2"); t.rect(6, 37, 20, 3, "wood3"); t.rect(7, 24, 18, 13, "brown0")       # the box on its ropes
    t.rect(9, 33, 14, 4, "red1"); t.rect(9, 33, 14, 1, "red3"); t.rect(9, 34, 14, 1, "red2")                                          # a cushion, for the people
    for x in (10, 21):
        t.rect(x, 11, 1, 11, "sand2"); t.pts([(x, y) for y in range(12, 22, 3)], "sand0")
    t.ell(15.5, 13, 3, 2.4, "stone1"); t.ell(15, 12.4, 2, 1.4, "stone3")
    t.ell(28.5, 20, 1.8, 2, "yellow2"); t.px(28, 19, "yellow3"); t.rect(28, 22, 1, 7, "sand1"); t.px(28, 29, "red2")                  # the bell
    for i in range(4):
        t.px(8 + i * 5, 46, "yellow2"); t.px(9 + i * 5, 46, "yellow1"); t.px(8 + i * 5, 47, "yellow1")                                # one button a stop
    t.outline()
    return t


@obj("hook_rail")
def hook_rail(d):
    """On the wall, so nothing of it stands on the floor. Three things somebody will surely come back for."""
    t = Cv(48, 30)
    box(t, 1, 1, 46, 5, 2)
    for x in range(6, 46, 9):
        t.rect(x, 4, 1, 4, "yellow1"); t.pts([(x + 1, 8), (x + 2, 7)], "yellow2"); t.px(x, 3, "yellow3")
    q = Cv(48, 30)
    q.poly([(3, 9), (11, 9), (13, 25), (1, 25)], "teal2"); q.poly([(3, 9), (5, 9), (4, 25), (1, 25)], "teal3"); q.rect(7, 11, 1, 14, "teal0"); q.pts([(8, 14), (8, 18), (8, 22)], "yellow2")
    q.rect(21, 8, 3, 14, "red2"); q.rect(21, 11, 3, 2, "white2"); q.rect(21, 17, 3, 2, "white2"); q.rect(25, 8, 3, 10, "red1"); q.rect(25, 11, 3, 2, "white1"); q.pts([(21, 22), (23, 22), (25, 18), (27, 18)], "red2")
    q.ell(43, 11, 4.4, 2.2, "sand2"); q.ell(43, 9, 2.6, 2.4, "sand3"); q.rect(40, 10, 6, 1, "pink2")
    q.outline()
    t.outline()
    t.blit(q, 0, 0)
    return t


@obj("old_wardrobe_obj")
def old_friend(d):
    """Afterwards. It keeps your clothes now, and is very careful with its doors."""
    from foes_muddle import OldWardrobe
    from kit import Canvas
    out = []
    for f in range(4):
        cv = Canvas(64, 72)
        OldWardrobe().front(cv, 28, 66, (8 + 4 * (f % 2),) * 2, ("open", "open", "glad", "glad")[f], h=f % 2)
        q = of(cv.finish().image())
        t = Cv(56, 64)
        t.blit(q, 0, -5)
        out.append(t)
    return out


# ----------------------------------------------------------------------------------------- stairs and the chest
def stairwell(t):
    t.rect(1, 2, 46, 29, "wood1"); t.rect(1, 2, 46, 2, "wood3"); t.rect(1, 29, 46, 2, "wood2"); t.rect(1, 2, 2, 29, "wood2"); t.rect(45, 2, 2, 29, "wood0")
    t.rect(4, 5, 40, 23, "ink0")
    for i in range(6):          # down to the right, into the dark
        tone = ("wood3", "wood2", "wood2", "wood1", "wood1", "wood0")[i]
        t.rect(5 + i * 6, 6 + i, 6, 21 - i, tone); t.rect(5 + i * 6, 6 + i, 1, 21 - i, ("wood4", "wood3", "wood3", "wood2", "wood2", "wood1")[i])
        t.rect(10 + i * 6, 7 + i, 1, 20 - i, ("wood1", "wood1", "wood0", "wood0", "ink0", "ink0")[i])
    for x in (3, 44):           # two posts with brass knobs
        t.rect(x - 1, 0, 3, 7, "wood2"); t.rect(x - 1, 0, 1, 7, "wood3"); t.rect(x - 1, 0, 3, 2, "yellow2"); t.px(x - 1, 0, "yellow3")


@obj("muddle_stairs")
def stairs(d):
    t = Cv(48, 32)
    stairwell(t)
    t.outline()
    return t


@obj("muddle_stairs_stuck")
def stairs_stuck(d):
    """Somebody's trunk, sideways. It is not locked, it is only full."""
    t = Cv(48, 44)
    s = Cv(48, 32)
    stairwell(s); s.outline()
    t.blit(s, 0, 12)
    q = Cv(48, 44)
    q.rect(6, 12, 36, 24, "teal1"); q.poly([(6, 12), (9, 5), (39, 5), (42, 12)], "teal2"); q.rect(9, 5, 30, 2, "teal3"); q.rect(6, 12, 36, 2, "teal2"); q.rect(6, 33, 36, 3, "teal0")
    for x in (11, 34):
        q.rect(x, 5, 4, 31, "wood2"); q.rect(x, 5, 1, 31, "wood3"); q.rect(x + 3, 5, 1, 31, "wood1"); q.rect(x, 15, 4, 3, "yellow1"); q.px(x + 1, 16, "yellow3")
    for x, y in ((6, 12), (38, 12), (6, 32), (38, 32)):
        q.rect(x, y, 4, 4, "yellow1"); q.rect(x, y, 4, 1, "yellow2")
    q.rect(21, 13, 7, 7, "yellow1"); q.rect(21, 13, 7, 1, "yellow3"); q.rect(24, 16, 1, 3, "wood0")
    q.rect(18, 23, 9, 6, "sand3"); q.rect(18, 28, 9, 1, "sand1"); q.ell(22, 25.5, 1.6, 1.6, "red2")                                   # labels of places that don't exist
    q.ell(30, 27, 2.6, 2.6, "pink2"); q.ell(30, 27, 1.2, 1.2, "white2")
    q.outline()
    t.blit(q, 0, 0)
    pair(t, 36, 3, "red", "yellow"); pair(t, 5, 4, "purple", flip=True)
    return t


@obj("muddle_stairs_up")
def stairs_up(d):
    """A steep little flight against the wall, with light at the top."""
    t = Cv(32, 48)
    t.rect(1, 1, 30, 46, "wood1"); t.rect(4, 3, 24, 40, "ink0")
    m = t.m_rect(5, 3, 22, 12)
    t.put(m, "yellow2"); t.put(t.m_rect(8, 3, 16, 7), "yellow3"); t.put(t.m_rect(5, 13, 22, 2), "yellow1")
    for i in range(7):
        y = 41 - i * 5
        k = i // 2
        t.rect(4 + k, y - 1, 24 - 2 * k, 5, "wood2" if i < 4 else "wood3"); t.rect(4 + k, y - 1, 24 - 2 * k, 1, "wood4"); t.rect(4 + k, y + 2, 24 - 2 * k, 2, "wood1" if i < 4 else "wood2")
    for x in (1, 28):
        box(t, x, 0, 3, 47, 2)
        t.rect(x, 0, 3, 3, "yellow2"); t.px(x, 0, "yellow3")
    t.outline()
    return t


@obj("lost_chest")
def chest(d):
    """What is in it belonged to somebody, and now it belongs to you. `_depleted`: opened."""
    t = Cv(28, 28)
    if d:
        t.poly([(3, 13), (4, 3), (24, 3), (25, 13)], "red1"); t.rect(4, 3, 20, 1, "red2"); t.poly([(6, 13), (7, 6), (21, 6), (22, 13)], "ink1")
        t.rect(4, 13, 20, 3, "ink0")
    else:
        t.poly([(3, 15), (3, 9), (6, 5), (22, 5), (25, 9), (25, 15)], "red2"); t.poly([(3, 10), (6, 5), (22, 5), (23, 7), (6, 7)], "red3")
    t.rect(3, 15, 22, 11, "red1"); t.rect(3, 15, 22, 2, "red2"); t.rect(3, 24, 22, 2, "red0")
    for x in (6, 19):
        t.rect(x, 5 if not d else 3, 3, 21 if not d else 10, "yellow1"); t.rect(x, 5 if not d else 3, 1, 21 if not d else 10, "yellow2")
        t.rect(x, 15, 3, 11, "yellow1"); t.rect(x, 15, 1, 11, "yellow2")
    t.rect(11, 13 if not d else 16, 6, 6, "yellow2"); t.rect(11, 13 if not d else 16, 6, 1, "yellow3"); t.ell(13.5, (16 if not d else 19), 1, 1.4, "wood0")
    t.outline()
    return t


# ----------------------------------------------------------------------------------------- the Sock Drawer
SOCKS = [("red", "yellow"), ("teal", "white"), ("purple", "pink"), ("orange", "white"), ("water", "yellow"), ("pink", "white"), ("grass", "yellow"), ("yellow", "white")]


def heap(d, w, h, n, seed):
    """No two alike. That is the whole trouble."""
    t = Cv(w, h)
    r = rng("heap", seed)
    cx = w / 2
    t.ball(cx - .5, h - 9, cx - 4, h - 14 if h < 30 else h - 16, "pink", mask=t.m_rect(0, 0, w, h - 1))
    t.tint(t.on(), "purple1", .55)
    t.outline()
    spots = []
    for i in range(n * 40):
        x, y = r.uniform(2, w - 12), r.uniform(1, h - 12)
        u, v = (x + 4.5 - cx) / (cx - 3), (h - 6 - (y + 5)) / (h - 9)
        if u * u + v * v < .82 and all(abs(x - a) + abs(y - b) > 6.3 for a, b in spots):
            spots.append((x, y))
    for i, (x, y) in enumerate(sorted(spots, key=lambda p: p[1])):
        pair(t, round(x), round(y), *SOCKS[(i * 3 + seed) % 8], flip=r.random() < .5, lie=r.random() < .55)
    return t


obj("sock_heap", 48, 34, 14, 1)(heap)
obj("sock_heap_small", 28, 22, 6, 4)(heap)


@obj("drawers_tall")
def drawers(d):
    """Five drawers, three of which have given up."""
    t = Cv(32, 46)
    for x in (3, 26):
        t.rect(x, 42, 3, 3, "wood0")
    box(t, 1, 4, 30, 39, 2)
    t.rect(0, 2, 32, 3, "wood3"); t.rect(0, 2, 32, 1, "wood4"); t.rect(0, 5, 32, 1, "wood1")
    for i, y in enumerate((8, 15, 22, 29, 36)):
        out = (0, 3, 0, 4, 2)[i]
        if out:
            t.rect(3, y - 1, 26, 3, "ink0")
        box(t, 3 - (out > 2), y + out // 2, 26 + 2 * (out > 2), 5 + out // 2, 3 if out else 2)
        for x in (9, 21):
            t.rect(x, y + 2 + out // 2, 3, 1, "yellow2"); t.px(x + 1, y + 3 + out // 2, "yellow1")
    t.outline()
    pair(t, 5, 11, "teal", "white"); pair(t, 17, 11, "pink", "yellow", True); pair(t, 20, 26, "orange", "white"); pair(t, 8, 26, "water", "yellow", True)
    return t


@obj("umbrella_stand")
def umbrellas(d):
    t = Cv(20, 38)
    for x, lean, ramp, top in ((6, -2, "red", 7), (10, 0, "grass", 3), (14, 2, "water", 9)):
        q = Cv(20, 38)
        q.line(x + lean, top + 2, x, 22, f"{ramp}2", 3); q.line(x + lean - 1, top + 3, x - 1, 22, f"{ramp}3")
        q.rect(x + lean, top - 1, 1, 3, "wood3"); q.pts([(x + lean + 1, top - 2), (x + lean + 2, top - 1), (x + lean + 2, top)], "wood3")
        q.outline()
        t.blit(q, 0, 0)
    v = Cv(20, 38)
    v.cyl(3, 20, 14, 16, ("ice3", "ice2", "ice2", "ice1", "ice1")); v.ell(9.5, 20, 7, 2.2, "ink0"); v.rect(3, 34, 14, 2, "ice1")
    v.rect(3, 25, 14, 2, "water1"); v.rect(3, 31, 14, 1, "water1"); v.pts([(6, 28), (8, 29), (10, 28), (12, 29), (14, 28)], "water2")
    v.outline()
    t.blit(v, 0, 0)
    return t


@obj("coat_rack")
def coats(d):
    """From the front it is a crowd."""
    t = Cv(48, 46)
    t.rect(5, 3, 2, 41, "wood2"); t.rect(41, 3, 2, 41, "wood1"); t.rect(3, 4, 42, 2, "wood3"); t.rect(1, 43, 10, 2, "wood2"); t.rect(37, 43, 10, 2, "wood1")
    t.outline()
    for i, (x, ramp, long) in enumerate(((8, "brown", 30), (15, "red", 25), (22, "forest", 32), (29, "yellow", 24), (35, "purple", 29))):
        q = Cv(48, 46)
        q.poly([(x, 9), (x + 2, 7), (x + 6, 7), (x + 8, 9), (x + 9, 7 + long), (x - 1, 7 + long)], f"{ramp}2")
        q.poly([(x, 9), (x + 2, 7), (x + 3, 9), (x + 2, 7 + long), (x - 1, 7 + long)], f"{ramp}3")
        q.rect(x + 7, 10, 2, long - 3, f"{ramp}1"); q.rect(x + 4, 9, 1, long - 2, f"{ramp}0")
        for y in range(13, 7 + long - 4, 5):
            q.px(x + 5, y, "sand3")
        q.rect(x + 3, 6, 2, 2, "stone3")
        q.outline()
        t.blit(q, 0, 0)
    return t


@obj("hat_boxes")
def boxes(d):
    t = Cv(24, 40)
    for y, w, a, b in ((26, 11, "pink", "white"), (15, 9, "teal", "yellow"), (6, 7, "yellow", "red")):
        t.cyl(12 - w, y, 2 * w, 11, (f"{a}3", f"{a}2", f"{a}2", f"{a}1"))
        t.ell(11.5, y + 11, w, 2, f"{a}1")
        for x in range(12 - w + 2, 12 + w - 1, 4):
            t.rect(x, y + 4, 1, 7, f"{b}2")
        t.ell(11.5, y, w + .6, 3, f"{a}2"); t.rect(12 - w, y, 2 * w, 2, f"{a}2"); t.ell(11.5, y - .6, w, 2.3, f"{a}3"); t.rect(12 - w, y + 2, 2 * w, 1, f"{b}2")
    t.pts([(9, 3), (10, 2), (11, 3), (12, 2), (13, 3), (11, 4), (12, 4)], "red2")
    t.outline()
    return t


@obj("washing_line")
def washing(d):
    """Across the room, and one walks under it."""
    t = Cv(80, 34)
    for x in range(1, 79):
        t.px(x, 2 + round(4 * (1 - ((x - 40) / 40) ** 2)), "sand2")
    for x, k in ((4, 0), (15, 1), (26, 5), (37, 3), (50, 4), (61, 6), (70, 2)):
        y = 3 + round(4 * (1 - ((x + 4 - 40) / 40) ** 2))
        if k in (5, 6):
            q = Cv(16, 20)
            a = "ice" if k == 5 else "pink"
            q.poly([(3, 1), (12, 1), (15, 5), (12, 7), (12, 17), (3, 17), (3, 7), (0, 5)], f"{a}2"); q.rect(3, 1, 2, 16, f"{a}3"); q.rect(10, 7, 2, 10, f"{a}1"); q.ell(7.5, 1, 2, 1.4, f"{a}0")
            q.outline()
            t.blit(q, x - 3, y)
        else:
            pair(t, x, y, *SOCKS[k])
        for p in (x + 2, x + 5):
            t.rect(p, y - 2, 1, 4, "wood4")
    return t


@obj("laundry_basket")
def laundry(d):
    t = Cv(28, 28)
    pair(t, 3, 2, "yellow", "white"); pair(t, 15, 1, "purple", "pink", True); pair(t, 9, 0, "red", "yellow")
    b = Cv(28, 28)
    for y in range(11, 27):
        w = 12 - (y > 17) - (y > 22)
        for x in range(14 - w, 14 + w):
            b.px(x, y, "sand2" if (x // 3 + y // 2) % 2 else "sand1")
        b.px(14 - w, y, "sand3"); b.px(13 + w, y, "sand0")
    b.rect(1, 10, 26, 3, "sand2"); b.rect(1, 10, 26, 1, "sand3"); b.rect(10, 17, 8, 2, "wood0")
    b.outline()
    t.blit(b, 0, 0)
    return t


@obj("ironing_board")
def ironing(d):
    t = Cv(48, 34)
    t.line(14, 14, 30, 32, "stone2", 2); t.line(34, 14, 18, 32, "stone1", 2); t.rect(13, 31, 8, 2, "stone1"); t.rect(28, 31, 8, 2, "stone1")
    t.poly([(1, 12), (6, 8), (44, 8), (47, 9), (47, 16), (44, 17), (6, 17), (1, 13)], "water2"); t.poly([(3, 11), (6, 8), (44, 8), (46, 9), (6, 10)], "water3")
    for x in range(9, 44, 6):
        t.px(x, 12, "white3"); t.px(x + 3, 14, "white3")
    t.rect(6, 17, 40, 2, "stone1")
    t.outline()
    q = Cv(48, 34)
    q.poly([(27, 12), (31, 7), (40, 7), (40, 12)], "stone3"); q.rect(27, 11, 13, 2, "stone2"); q.rect(32, 3, 8, 2, "red2"); q.rect(32, 4, 2, 4, "red1"); q.rect(38, 4, 2, 4, "red1")
    q.outline()
    t.blit(q, 0, 0)
    return t


if __name__ == "__main__":
    print(pathlib.Path(__file__).name, sorted(D))
