"""What a festival looks like when everybody has done a bit of it, and the book on the counter of the town hall.

The numbers at the end of an id are how far along it is: `picnic_cloth_0` is only a cloth, `picnic_cloth_3` is full."""
import json
import math

import numpy as np
from PIL import Image

from lib import ROOT, Cv, c, rng
from nature import finish

D = {}


def obj(id, *a):
    def w(fn):
        assert id not in D, id
        D[id] = lambda s, d: fn(*a) if a else fn()
        return fn
    return w


_ICONS = {}


def dish(name):
    """A dish is the picture it has in a bag, so a pie on the cloth is the pie that was brought. The items atlas is made first."""
    if not _ICONS:
        base = ROOT / "game/assets/atlas/items"
        _ICONS["j"] = json.loads(base.with_suffix(".json").read_text())["frames"]
        _ICONS["i"] = Image.open(base.with_suffix(".png")).convert("RGBA")
    f = _ICONS["j"][name]
    im = _ICONS["i"].crop((f["x"], f["y"], f["x"] + 16, f["y"] + 16))
    im = im.crop(im.getbbox())
    t = Cv(*im.size)
    t.a = np.array(im)
    return t


def serve(t, name, cx, foot, plate=True):
    """Put a dish down with the middle of its foot at (cx, foot)."""
    q = dish(name)
    if plate:
        on = t.on().copy()
        m = t.m_ell(cx, foot - 1.4, q.w / 2 + 1.6, 2.6)
        t.put(m & on, "white2"); t.put(m & on & ~t.m_ell(cx, foot - 2.2, q.w / 2 + 1.6, 2.6), "white1")
    t.blit(q, round(cx - q.w / 2 + .01), foot - q.h)


# ----------------------------------------------------------------- the town hall
@obj("bay_book_obj")
def bay_book():
    """A piece of the counter with the thickest book in the bay on it."""
    from interior import D as INSIDE
    t = Cv(16, 34)
    t.blit(INSIDE["counter_obj"]("summer", False), 0, 10)
    b = Cv(16, 34)
    b.poly([(0, 14), (2, 5), (14, 5), (16, 14)], "teal1"); b.rect(1, 13, 14, 2, "teal1"); b.rect(1, 13, 14, 1, "teal2")                       # boards
    b.poly([(1, 12), (3, 4), (13, 4), (15, 12)], "white2"); b.poly([(1, 12), (3, 4), (8, 4), (8, 12)], "white3")
    b.rect(1, 12, 14, 1, "sand2"); b.rect(7, 4, 2, 9, "white1"); b.rect(7, 13, 2, 2, "teal0")
    b.outline(color="wood0")
    for y, l, r in ((6, (4, 6), (10, 12)), (8, (3, 6), (10, 13)), (10, (3, 5), (10, 12))):
        b.rect(l[0], y, l[1] - l[0] + 1, 1, "stone2"); b.rect(r[0], y, r[1] - r[0] + 1, 1, "stone2")
    b.pts([(4, 10), (5, 9), (5, 11)], "red2"); b.pts([(12, 9), (13, 10), (12, 11), (11, 10)], "grass2"); b.px(12, 10, "yellow3")               # a paw and a flower
    b.rect(9, 12, 1, 6, "red2"); b.px(9, 17, "red1"); b.px(10, 17, "red2")                                                                    # ribbon
    t.blit(b, 0, 0)
    return t


# ----------------------------------------------------------------- blossom picnic
CLOTH = ["strawberry_cake", "fruit_salad", "apple_pie", "honey_toast", "garden_salad", "cherry_tart", "pancakes", "fern_quiche", "berry_fool", "carrot_cake", "rooibos_tea", "corn_bread"]


def cloth(stage):
    t = Cv(80, 48)
    x, y = t.grid()
    wob = np.round(np.sin(x * .45) * .8 + np.sin(y * .7 + 1) * .7)
    m = (x >= 2 + (y % 11 > 8)) & (x <= 77 - (y % 13 > 10)) & (y >= 3 + (wob > 0)) & (y <= 45 - (wob < 0))
    t.put(m, "white2")
    a, b = ((x - 2) // 5) % 2 == 0, ((y - 2) // 5) % 2 == 0
    t.put(m & a, "pink3"); t.put(m & b, "pink3"); t.put(m & a & b, "pink2")
    hem = (x < 4) | (x > 75) | (y < 5) | (y > 43)
    t.put(m & hem, "white3"); t.put(m & hem & ((x + y) % 4 < 1), "pink2")
    t.outline()
    t.shade(m & ((x == 27) | (x == 53) | (y == 24)) & ((x + y) % 3 > 0), 1)     # still creased from the drawer
    for i in range((0, 3, 7, 12)[stage]):
        order = (5, 0, 10, 7, 2, 9, 4, 1, 6, 11, 3, 8)
        k = order[i]
        serve(t, CLOTH[k], 13 + (k % 4) * 18 + (k // 4 % 2) * 2 - (k // 4 == 0) * 1, 17 + (k // 4) * 13)
    r = rng("petals", stage)
    for i in range((3, 5, 9, 26)[stage]):
        px, py = r.randrange(5, 74), r.randrange(6, 42)
        t.px(px, py, "pink3"); t.px(px + 1, py, "pink2")
    return t


for n in range(4):
    obj(f"picnic_cloth_{n}", n)(cloth)


# ----------------------------------------------------------------- the egg hunt
def basket(open_):
    t = Cv(32, 30)
    b = Cv(32, 30)
    for y in range(13, 28):
        w = 13 - (y > 20) - (y > 24)
        for x in range(16 - w, 16 + w):
            b.px(x, y, "wood3" if (x // 3 + y // 2) % 2 else "wood2")
        b.px(16 - w, y, "wood3"); b.px(15 + w, y, "wood1")
    b.rect(3, 13, 26, 2, "wood4"); b.rect(3, 15, 26, 1, "wood1"); b.rect(5, 27, 22, 1, "wood1")
    if open_:
        q = Cv(32, 30)
        for x, y, r, s in ((8, 10, "red", "white3"), (24, 10, "teal", "yellow3"), (16, 7, "yellow", "red2"), (12, 11, "purple", "pink3"), (20, 11, "pink", "white3")):
            e = Cv(32, 30)
            egg_at(e, x, y, r, s); q.blit(e, 0, 0)
        t.blit(q, 0, 0); b.outline(); t.blit(b, 0, 0)
        c_ = Cv(32, 30)                                                       # the cloth that was over it, hanging out at the front
        c_.poly([(5, 14), (15, 14), (12, 22), (6, 20)], "white2"); c_.line(8, 15, 7, 20, "red3"); c_.line(12, 15, 11, 20, "red3"); c_.line(5, 17, 13, 17, "red3"); c_.outline(); t.blit(c_, 0, 0)
    else:
        b.outline(); t.blit(b, 0, 0)
        q = Cv(32, 30)
        q.ell(15.5, 11, 13, 5.4, "white2"); q.ell(13.5, 9.6, 9, 3.4, "white3")
        on = q.on(); x, y = q.grid()
        q.put(on & ((x // 1) % 6 == 1), "red3"); q.put(on & (y % 4 == 0), "red3"); q.put(on & (x % 6 == 1) & (y % 4 == 0), "red2")
        q.outline(); t.blit(q, 0, 0)
    h = Cv(32, 30)                                                            # handle
    h.curve([(3, 14), (15.5, -13), (28, 14)], "wood3", 2); h.curve([(4, 14), (16, -11), (28, 14)], "wood2")
    h.outline()
    if open_:
        t2 = Cv(32, 30); t2.blit(h, 0, 0); t2.blit(t, 0, 0); t = t2
    else:
        t.blit(h, 0, 0)
    return finish(t, (15.5, 27.6, 14, 2), outline=False)


def egg_at(t, x, y, ramp, spot, wide=4, tall=5):
    tones = [f"{ramp}1", f"{ramp}2", f"{ramp}2", f"{ramp}3"]
    t.ball(x, y, wide, tall, ramp, tones)
    on = t.on()
    for i in range(-wide, wide + 1):
        yy = y + (i % 2)
        if 0 <= x + i < t.w and on[yy, x + i]:
            t.px(x + i, yy, spot)
    if tall > 4 and on[y - 3, x]:
        t.px(x, y - 3, spot); t.px(x - 2, y + 3, spot); t.px(x + 2, y + 3, spot)
    t.outline()


EGGS = (("red", "white3"), ("teal", "yellow3"), ("yellow", "red2"), ("purple", "pink3"), ("pink", "purple1"), ("orange", "white3"))
for n, (ra, sp) in enumerate(EGGS):
    def _egg(ramp, spot):
        t = Cv(16, 16)
        egg_at(t, 8, 8, ramp, spot)
        for x, h in ((2, 3), (4, 2), (12, 2), (14, 3)):                       # tucked into the grass
            t.line(x, 14, x + (1 if x < 8 else -1), 14 - h, "grass3" if h > 2 else "grass1")
        return finish(t, (8, 13.4, 5.4, 1.6), outline=False)
    obj(f"painted_egg_{n + 1}", ra, sp)(_egg)
obj("egg_basket", False)(basket)
obj("egg_basket_open", True)(basket)


# ----------------------------------------------------------------- the belly slide cup
def snowbank(stage):
    """What everybody pushed up, trodden into steps to sit on."""
    t = Cv(80, 48)
    top = (36, 28, 20, 17)[stage]
    w = (22, 29, 35, 37)[stage]
    b = Cv(80, 48)
    x, y = b.grid()
    edge = top + 5 * np.abs((x - 39.5) / w) ** 3 * (44 - top) / 6 + np.round(np.sin(x * .5) * .8 + np.sin(x * .23 + 2) * .9)
    m = (y >= edge) & (y <= 44 - (np.abs(x - 39.5) > w - 3) * 2) & (np.abs(x - 39.5) <= w)
    b.put(m, "white2"); b.put(m & (y < edge + 3), "white3"); b.put(m & (y > 40), "ice2"); b.put(m & (x + y * .5 > 56 + w * .62), "ice2")
    if stage >= 2:                                                             # steps
        for k, yy in enumerate(((27, 35), (22, 29, 36))[stage - 2]):
            half = w - 14 + k * (5 if stage == 2 else 4)
            s = m & (np.abs(x - 39.5) <= half)
            b.put(s & (y >= yy) & (y < yy + 3), "white3"); b.put(s & (y >= yy + 3) & (y < yy + 5), "ice1"); b.put(s & (y == yy + 5), "ice2")
    r = rng("snowbank", stage)
    for i in range((6, 10, 8, 8)[stage]):
        px, py = r.randrange(40 - w + 5, 40 + w - 6), r.randrange(min(top + 6, 38), 41)
        if m[py, px]:
            b.rect(px, py, 2 + i % 2, 1, "ice2")
    b.outline(color="ice0")
    t.blit(b, 0, 0)
    if stage == 0:                                                             # a shovel is how it begins
        s = Cv(80, 48); s.line(58, 20, 53, 36, "wood3", 2); s.rect(56, 18, 6, 2, "wood2"); s.poly([(49, 34), (56, 36), (54, 43), (49, 42)], "stone3"); s.outline(); t.blit(s, 0, 0)
    if stage == 3:                                                             # bunting, and cushions somebody brought out
        f = Cv(80, 48)
        for px in (5, 73):
            f.rect(px, 3, 2, 38, "wood3"); f.px(px, 2, "yellow3"); f.px(px + 1, 2, "yellow2")
        f.outline()
        for px in range(7, 73):
            yy = round(4 + 5 * (1 - ((px - 39.5) / 33) ** 2))
            f.px(px, yy, "wood1")
        for i, px in enumerate(range(10, 70, 7)):
            yy = round(4 + 5 * (1 - ((px + 1.5 - 39.5) / 33) ** 2))
            col = ("red2", "white3", "water2")[i % 3]
            f.rect(px, yy + 1, 4, 1, col); f.rect(px, yy + 2, 4, 1, col); f.rect(px + 1, yy + 3, 2, 2, col)
        t.blit(f, 0, 0)
        for px, py, ramp in ((26, 24, "red"), (45, 24, "teal"), (18, 31, "yellow"), (36, 31, "purple"), (54, 31, "orange")):
            q = Cv(80, 48); q.rect(px, py - 2, 9, 3, f"{ramp}2"); q.rect(px + 1, py - 3, 7, 1, f"{ramp}3"); q.outline(); t.blit(q, 0, 0)
    return finish(t, (39.5, 44, w + 1, 2.4), outline=False)


for n in range(4):
    obj(f"snowbank_{n}", n)(snowbank)


# ----------------------------------------------------------------- the harvest table
TABLE = ["pumpkin_pie", "potato_chowder", "corn_bread", "fruit_salad", "baked_yam", "apple_pie", "veggie_stew", "carrot_cake", "roasted_chestnuts", "cherry_tart", "stuffed_pepper", "honey_toast"]


def long_table(stage):
    """One, two or three tables pushed together under one cloth."""
    w = (64, 112, 160)[stage]
    t = Cv(w, 44)
    for i in range(stage + 2):
        px = 4 + round(i * (w - 12) / (stage + 1))
        t.rect(px, 30, 4, 12, "wood1"); t.rect(px, 30, 1, 12, "wood3")
    t.outline()
    b = Cv(w, 44)
    b.rect(1, 17, w - 2, 15, "white2"); b.rect(1, 17, w - 2, 1, "white3")
    for x in range(1, w - 1):                                                  # the cloth hangs over the front in scallops
        h = 32 + (2 if x % 8 in (3, 4, 5) else 1 if x % 8 in (2, 6) else 0)
        b.rect(x, 31, 1, h - 31 + 3, "white1" if x % 8 in (0, 1) else "white2")
    b.outline()
    b.rect(1, 29, w - 2, 1, "white1"); b.rect(1, 23, w - 2, 3, "orange2"); b.rect(1, 23, w - 2, 1, "orange3")                                    # a runner along the middle
    for x in range(3, w - 3, 6):
        b.px(x, 24, "yellow3"); b.px(x + 3, 32, "orange2"); b.px(x + 2, 33, "orange2"); b.px(x + 4, 33, "orange2"); b.px(x + 3, 34, "red2")
    t.blit(b, 0, 0)
    n = (3, 6, 9)[stage]
    for i in range(n):
        x = round((i + .5) * (w - 6) / n) + 3
        serve(t, TABLE[(i + stage) % len(TABLE)], x, 28 - 5 * (i % 2 == 0) + 1)
    for i in range(n - 1):
        x = round((i + 1) * (w - 6) / n) + 3
        q = Cv(w, 44)
        if i % 3 == 1:                                                         # a candle
            q.rect(x - 1, 15, 2, 6, "white3"); q.rect(x - 2, 20, 4, 2, "yellow2"); q.px(x - 1, 14, "orange3"); q.px(x - 1, 13, "yellow3"); q.px(x, 14, "yellow3")
        else:                                                                  # leaves and a gourd
            q.ell(x, 20, 3, 2.4, "orange2" if i % 2 else "yellow2"); q.px(x - 1, 19, "orange3" if i % 2 else "yellow3"); q.px(x, 17, "grass1")
        q.outline(); t.blit(q, 0, 0)
    return finish(t, (w / 2, 41.4, w / 2 - 1, 2), outline=False)


def side_table():
    """The same table end on, to go round a corner with."""
    t = Cv(32, 92)
    for x in (3, 25):
        t.rect(x, 78, 4, 12, "wood1"); t.rect(x, 78, 1, 12, "wood3")
    t.outline()
    b = Cv(32, 92)
    b.rect(1, 12, 30, 68, "white2"); b.rect(1, 12, 30, 1, "white3"); b.rect(1, 12, 1, 68, "white3")
    for x in range(1, 31):
        b.rect(x, 78, 1, 5 + (2 if x % 8 in (3, 4, 5) else 1 if x % 8 in (2, 6) else 0), "white1" if x % 8 in (0, 1) else "white2")
    b.outline()
    b.rect(1, 77, 30, 1, "white1"); b.rect(14, 12, 4, 66, "orange2"); b.rect(14, 12, 1, 66, "orange3")
    for y in range(15, 76, 6):
        b.px(16, y, "yellow3")
    for x in range(4, 29, 6):
        b.px(x, 80, "orange2"); b.px(x - 1, 81, "orange2"); b.px(x + 1, 81, "orange2"); b.px(x, 82, "red2")
    t.blit(b, 0, 0)
    for i, y in enumerate((26, 38, 51, 63, 75)):
        serve(t, TABLE[(i * 5 + 4) % len(TABLE)], 9 if i % 2 == 0 else 22, y)
    return finish(t, (15.5, 89.6, 15, 2), outline=False)


for n in range(3):
    obj(f"long_table_{n + 1}", n)(long_table)
obj("long_table_side")(side_table)


# ----------------------------------------------------------------- the spooky kopje
def path_candle(lit):
    """A candle set in the stones by whoever found it."""
    fr = []
    for k in range(4 if lit else 1):
        t = Cv(16, 24)
        for x, y, rx, ry, r in ((3.6, 20, 3, 2.4, "stone"), (12, 20.2, 3, 2.2, "stone"), (7.6, 21, 3.4, 2.2, "stone")):
            q = Cv(16, 24); q.ball(x, y, rx, ry, r, [f"{r}{i}" for i in (1, 2, 3, 4)]); q.outline(); t.blit(q, 0, 0)
        q = Cv(16, 24)
        q.rect(6, 11, 4, 8, "white2"); q.rect(6, 11, 1, 8, "white3"); q.rect(9, 12, 1, 7, "white1"); q.px(5, 14, "white2"); q.px(5, 15, "white2"); q.px(10, 13, "white1")
        q.outline(); q.px(7, 10, "ink1")
        if lit:
            lean = (0, 0, 1, 0)[k]
            f = Cv(16, 24); f.rect(7, 7, 2, 4, "orange2"); f.px(7 + lean, 5 + k % 2, "orange2"); f.rect(7, 6 + k % 2, 2, 2, "orange2"); f.outline(color="red2")
            f.rect(7, 8, 2, 2, "yellow3"); f.px(7 + lean, 7, "yellow2"); f.px(8, 9, "white3")
            q.blit(f, 0, 0)
        t.blit(q, 0, 0)
        fr.append(finish(t, (8, 22, 7, 1.6), outline=False))
    return fr if lit else fr[0]


obj("path_candle", False)(path_candle)
obj("path_candle_lit", True)(path_candle)


# ----------------------------------------------------------------- the fish derby
def scales(tilt):
    """Coralie's two brass pans on one long arm. tilt: -1 the left is down, 0 level."""
    t = Cv(56, 52)
    t.rect(16, 46, 24, 4, "wood2"); t.rect(16, 46, 24, 1, "wood4"); t.rect(16, 49, 24, 1, "wood1"); t.rect(20, 43, 16, 3, "wood2"); t.rect(20, 43, 16, 1, "wood3")
    t.rect(26, 10, 4, 33, "wood2"); t.rect(26, 10, 1, 33, "wood3"); t.rect(29, 10, 1, 33, "wood1")
    t.outline()
    a = Cv(56, 52)
    dy = 4 * tilt
    for x in range(8, 48):
        y = round(9 + dy * (x - 27.5) / 19)
        a.rect(x, y, 1, 2, "yellow2"); a.px(x, y, "yellow3")
    a.ell(27.5, 9, 3, 3, "yellow2"); a.ell(27, 8.4, 1.6, 1.6, "yellow3"); a.rect(27, 3, 2, 4, "yellow2"); a.px(27, 3, "yellow3")
    a.outline(); t.blit(a, 0, 0)
    for side in (-1, 1):
        cx = 27.5 + side * 17.5
        top = round(9 + dy * side) + 2
        pan = top + 17
        for x in (-7, 7):
            t.line(round(cx), top, round(cx + x), pan, "ink2")
        p = Cv(56, 52)
        fish = [("salmon", -2, 0), ("mackerel", 2, -3), ("perch", 0, -5)] if side < 0 or tilt == 0 else [("goldfish", 0, 0)]
        for name, fx, fy in fish:
            q = dish(name); p.blit(q, round(cx - q.w / 2 + fx), pan - q.h + 2 + fy)
        b = Cv(56, 52)
        b.m = b.m_ell(cx, pan, 8.4, 5) & (b.grid()[1] >= pan)
        b.put(b.m, "yellow2"); b.put(b.m & (b.grid()[0] > cx + 3), "yellow1"); b.rect(round(cx - 8), pan, 17, 1, "yellow3"); b.outline()
        p.blit(b, 0, 0); t.blit(p, 0, 0)
    return finish(t, (28, 49, 14, 2), outline=False)


obj("derby_scales", -1)(scales)
obj("derby_scales_level", 0)(scales)


# ----------------------------------------------------------------- lantern night, new tide
@obj("lantern_afloat")
def afloat():
    """One light on the water, and the same light again underneath it."""
    fr = []
    for k in range(4):
        t = Cv(20, 28)
        for i in range(6):                                                    # its reflection, in broken rows
            w = (5, 4, 4, 3, 2, 1)[i]
            dx = round(math.sin(k * math.pi / 2 + i * 1.4))
            t.rect(10 - w + dx, 20 + i, w * 2, 1, c("yellow", 3 if i < 2 else 2, 190 - i * 26))
        q = Cv(20, 28)
        q.rect(4, 17, 12, 2, "wood2"); q.rect(4, 17, 12, 1, "wood3")
        q.poly([(5, 7), (15, 7), (16, 17), (4, 17)], "orange2"); q.rect(6, 8, 8, 9, "orange3"); q.rect(8, 10, 4, 7, "yellow3"); q.rect(9, 12 - k % 2, 2, 5, "white3")
        q.rect(5, 6, 10, 1, "red2"); q.rect(5, 7, 10, 1, "red1")
        q.outline(); t.blit(q, 0, k % 4 == 1)
        fr.append(t)
    return fr


@obj("lantern_far")
def far():
    """The same, a long way out."""
    fr = []
    for k in range(4):
        t = Cv(10, 14)
        t.rect(3, 4, 4, 4, "orange2"); t.rect(4, 4, 2, 4, "yellow3"); t.px(4 + k % 2, 5, "white3"); t.outline(color="red0")
        for i, w in enumerate((2, 1, 1)):
            t.rect(5 - w + (k + i) % 2 * (i > 0), 9 + i, w * 2, 1, c("yellow", 2, 170 - i * 45))
        fr.append(t)
    return fr


@obj("big_rocket")
def rocket():
    """The one that Saltwick swore he had not bought."""
    t = Cv(32, 72)
    t.rect(15, 30, 3, 40, "wood3"); t.rect(17, 30, 1, 40, "wood1"); t.outline()
    b = Cv(32, 72)
    b.cyl(8, 20, 17, 30, ("red3", "red2", "red2", "red2", "red1"))
    for y in (22, 34, 46):
        for x in range(8, 25):
            v = (x + y) % 6
            b.rect(x, y, 1, 3, "yellow2" if v < 3 else "yellow3"); b.px(x, y + 2, "yellow1")
    b.poly([(5, 20), (16.4, 3), (28, 20)], "water2"); b.poly([(5, 20), (16.4, 3), (14, 20)], "water3"); b.poly([(21, 20), (16.4, 4), (28, 20)], "water1"); b.rect(5, 19, 23, 2, "water1")
    b.outline(); b.px(16, 2, "yellow3"); b.px(15, 3, "yellow3"); b.px(17, 3, "yellow3")
    for x, y in ((12, 29), (19, 31), (13, 41), (20, 42)):                      # stars
        b.pts([(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "white3")
    t.blit(b, 0, 0)
    q = Cv(32, 72)                                                             # a bow, which does not hide anything
    q.poly([(16, 52), (8, 48), (8, 56)], "pink2"); q.poly([(16, 52), (25, 48), (25, 56)], "pink2"); q.rect(15, 50, 3, 4, "pink3"); q.line(15, 54, 11, 61, "pink2", 2); q.line(17, 54, 21, 61, "pink2", 2)
    q.outline(); t.blit(q, 0, 0)
    f = Cv(32, 72); f.curve([(24, 47), (30, 50), (27, 57)], "white2"); t.blit(f, 0, 0)
    for x, w in ((8, 8), (17, 8)):                                             # sand heaped round the stick
        q = Cv(32, 72); q.ball(x + 4, 69, w * .8, 4, "sand", ["sand1", "sand2", "sand3"]); q.a[71:] = 0; q.outline(); t.blit(q, 0, 0)
    return finish(t, (16, 70, 12, 1.8), outline=False)
