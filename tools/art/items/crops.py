"""The `crops` atlas: every growth stage (16x24, soil line about four pixels up) and the tilled soil tiles."""
import json
import math
import pathlib

from px import Px

ROOT = pathlib.Path(__file__).resolve().parents[3]
BASE = 20  # y of the stem foot
C = {}


def new():
    return Px(16, 24)


def sprout(ramp="grass", kind=0):
    """Stage 0: a crumbly mound, seeds and the very first green."""
    p = new()
    p.s("""
        ...33333
        .333222233
        32222222222
        .222211122
        """, "brown", 2, 18).light(-1)
    p.dots([(4, 19), (9, 20), (11, 19)], "sand", 3)
    p.dots([(7, 18), (7, 17)], ramp, 2)
    p.dots([[(6, 16), (8, 16)], [(6, 16), (5, 15), (8, 15)], [(8, 16), (9, 16)]][kind], ramp, 3)
    return p


def blade(p, x, y, dx, h, ramp, t=2):
    """One curved leaf from the foot (x, y) leaning by dx over height h."""
    for i in range(h):
        k = i / max(1, h - 1)
        X = x + dx * k * k
        p.dot(round(X), y - i, ramp, t + (k > .6))
        if .25 < k < .8 and h > 4:
            p.dot(round(X) + (1 if dx <= 0 else -1), y - i, ramp, t - 1)
    return p


def clump(p, pts, ramp, lo=1, hi=3):
    """Leafy mass: overlapping lit balls, back to front, each with its own dark edge."""
    for x, y, r in sorted(pts, key=lambda q: q[1]):
        q = Px(16, 24).ell(x, y, r, r * .85, ramp, lo, hi)
        for (a, b), v in list(q.p.items()):
            if (a, b + 1) not in q.p:
                q.dot(a, b, ramp, lo)
        p.blit(q)
    return p


def fruit(p, x, y, r, ramp, lo=1, hi=3):
    return p.blit(Px(16, 24).ell(x, y, r, r, ramp, lo, hi).outline())


# -- families; g = growth 0..1 before ripening, ripe = last stage ------------
def root(leaf, body, shape):
    def f(g, ripe, i):
        p = new()
        if ripe:
            shape(p)
        n = 2 + round(g * 3) + ripe
        h = 4 + round(g * 6) + ripe
        y = BASE - (3 if ripe else 0)
        for k in range(n):
            t = (k / max(1, n - 1) - .5) * 2
            blade(p, 7.5 + t, y, t * (2 + 3 * g), h - round(abs(t) * 2), leaf, 2)
        return p
    return f


def rosette(ramp, heart=None, spiky=0, tall=0, hi=3):
    def f(g, ripe, i):
        p = new()
        r = 1.5 + g * 1.1 + ripe * .4
        w = 1.2 + g * 2.5 + ripe * .4
        up = tall * (g + ripe * .3)
        for k in range(7):
            a = math.pi * (k / 6)
            p.blit(Px(16, 24).ell(7.5 + w * math.cos(a), BASE - 1 - r * .6 - (1.6 + up) * g * math.sin(a), r, r * (.8 + tall * .12), ramp, 1, hi))
        if g > .3:
            p.blit(Px(16, 24).ell(7.5, BASE - 1.5 - up * .6, r * 1.15, r, ramp, 1, hi))
        for (x, y), v in list(p.p.items()):  # frilly edges and veins
            if spiky and (x, y - 1) not in p.p and (x + y) % 2:
                p.dot(x, y - 1, ramp, hi)
            if spiky and g > .4 and (x * 3 + y * 5) % 11 == 0:
                p.dot(x, y, ramp, v[1] - 1)
        if ripe and heart:
            heart(p)
        return p
    return f


def bush(ramp, fr, spots, flower="white", rad=1.5, height=9, lo=1, stake=False, fshape=None):
    def f(g, ripe, i):
        p = new()
        h = 3 + g * height
        if stake and g > .25:
            p.line(8, BASE, 8, round(BASE - h - 3), "wood", 3).line(9, BASE, 9, round(BASE - h - 3), "wood", 1)
        p.line(7, BASE, 7, round(BASE - h * .5), "wood" if height > 9 else ramp, 1)
        r = 1.7 + g * 2.2
        pts = [(7.5, BASE - h + r * .6, r)]
        if g > .2:
            pts += [(7.5 - 1.4 - 1.8 * g, BASE - h * .6, r * .95), (7.5 + 1.4 + 1.8 * g, BASE - h * .62, r * .95)]
        if g > .5:
            pts += [(5.5, BASE - h * .25 - .5, r * .85), (10, BASE - h * .28 - .5, r * .85)]
        clump(p, pts, ramp, lo, lo + 2)
        p.dots([(x, y) for (x, y), v in p.p.items() if v[0] == ramp and (x * 7 + y * 3) % 13 == 0], ramp, lo)
        p.outline()
        if ripe:
            for x, y in spots:
                fshape(p, x, y) if fshape else fruit(p, x, y, rad, fr)
        elif g > .7:
            for x, y in spots:
                p.dots([(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)], flower, 3).dot(x, y, "yellow", 2)
        return p
    return f


def vine(ramp, body, flower="yellow"):
    def f(g, ripe, i):
        p = new()
        w = 1.5 + g * 4
        pts = [(7.5 - w, BASE - 1, 1.5 + g), (7.5 + w, BASE - 1, 1.5 + g), (7.5, BASE - 2 - g * 2, 1.7 + g * 1.2)]
        if g > .5:
            pts += [(4, BASE - 5, 2), (11, BASE - 5, 2)]
        clump(p, pts, ramp)
        p.line(round(7.5 - w), BASE + 1, round(7.5 + w), BASE + 1, ramp, 1)
        if g > .5 and not ripe:
            for x, y in ((4, 17), (10, 15)):
                p.dots([(x, y), (x + 1, y), (x, y - 1), (x + 1, y - 1)], flower, 2).dot(x, y - 1, flower, 3)
        if ripe:
            p.outline()
            body(p)
        return p
    return f


def stalks(draw):
    return lambda g, ripe, i: draw(new(), g, ripe)


def corn(p, g, ripe):
    h = 4 + round(g * 13)
    for x, d in ((5, 0), (10, 1)):
        p.line(x, BASE + d, x, BASE + d - h, "grass", 1)
        for k in range(1, 2 + round(g * 3)):
            y = BASE + d - k * 4 + 1
            for s in (-1, 1):
                p.dots([(x + s, y - 1), (x + 2 * s, y - 2)], "grass", 3 if s < 0 else 2).dot(x + 3 * s, y - 1, "grass", 2)
        if g > .7:
            p.dots([(x, BASE + d - h - 1), (x - 1, BASE + d - h), (x + 1, BASE + d - h)], "sand", 2)
    p.outline()
    if ripe:
        for x, y in ((6, 11), (11, 13)):
            p.blit(Px(16, 24).s("33\n32\n32\n22\ncc\n.c", "yellow grass", x, y).outline())
    elif g > .7:
        p.dots([(6, 12), (6, 13), (11, 14), (11, 15)], "grass", 4)
    return p


def wheat(p, g, ripe):
    r = "yellow" if ripe else "grass"
    for k, x in enumerate((2, 5, 10, 13, 8) if g > .3 else (4, 8, 12)):
        h = 4 + round(g * 9) + (k * 5) % 4
        b = BASE + (k % 2)
        lean = (-1 if x < 7 else 1) if g > .3 else 0
        p.line(x, b, x + lean, b - h, r, 1 if ripe else 2)
        p.dot(x + lean * 2, b - h + 3, r, 2).dot(x - 1, b - h // 2, r, 2)
        if g > .6:
            X = x + lean
            for j in range(4):
                p.dot(X, b - h - j + 1, r, 2).dot(X + (1 if j % 2 else -1), b - h - j + 1, r, 3 if x < 9 else 2)
    return p


def sunflower(p, g, ripe):
    h = 4 + round(g * 11)
    p.line(7, BASE, 7, BASE - h, "grass", 1).line(8, BASE, 8, BASE - h, "grass", 2)
    for k in range(1, 1 + round(g * 3) + 1):
        y = BASE - k * 3
        s = 1 if k % 2 else -1
        p.ell(7.5 + s * 3, y, 1.8, 1.2, "grass", 1, 3)
        p.ell(7.5 - s * 2.6, y + 1, 1.4, 1, "grass", 1, 3)
    cy = BASE - h - 1
    p.outline()
    if ripe:
        q = Px(16, 24)
        for i in range(10):
            a = i * math.pi / 5
            q.ell(7.5 + 3.4 * math.cos(a), cy + 1 + 3.4 * math.sin(a), 1.4, 1.4, "yellow", flat=3 if i % 2 else 2)
        q.ell(7.5, cy + 1, 2.2, 2.2, "brown", 1, 3)
        p.blit(q.outline())
    elif g > .5:
        fruit(p, 7.5, cy, 1.8, "grass", 1, 4)
        if g > .8:
            p.dots([(7, cy), (8, cy), (7, cy - 1)], "yellow", 2)
    return p


def parsley(p, g, ripe):
    n = 3 + round(g * 2) + ripe
    for k in range(n):
        t = (k / (n - 1) - .5) * 2
        h = 4 + round(g * 5) + ripe * 2 - round(abs(t) * 2)
        x = 7.5 + t * (2 + 3 * g)
        p.line(7.5, BASE, x, BASE - h, "grass", 1)
        clump(p, [(x, BASE - h, 1.6 + .5 * g)], "grass", 2, 4)
        p.dots([(round(x) - 2, BASE - h - 1), (round(x) + 2, BASE - h - 1), (round(x), BASE - h - 2)], "grass", 3)
    return p


def rooibos(p, g, ripe):
    n = 4 + round(g * 4)
    for k in range(n):
        t = (k / (n - 1) - .5) * 2
        h = 5 + round(g * 10) - round(abs(t) * 4)
        x = 7.5 + t * (2 + 3.5 * g)
        p.line(7.5, BASE, x, BASE - h, "wood", 1 if k % 2 else 2)
        for j in range(3, h + 1):
            f = j / h
            X = 7.5 + (x - 7.5) * f
            r, tt = ("red", 2 + (j == h)) if ripe else ("grass", 2 + (j == h))
            p.dot(round(X) - (j % 2), BASE - j, r, tt).dot(round(X) + 1 - (j % 2), BASE - j, r, tt - (j % 3 == 0))
        if ripe:
            p.dot(round(x), BASE - h - 1, "orange", 3)
    return p


def grape(p, g, ripe):
    if g > .15:
        for x in (2, 13):
            p.line(x, BASE + 1, x, 5, "wood", 3).line(x + 1 if x < 5 else x - 1, BASE + 1, x + 1 if x < 5 else x - 1, 5, "wood", 1)
        p.line(1, 7, 14, 7, "wood", 3).line(1, 13, 14, 13, "wood", 3)
    h = 4 + round(g * 10)
    for y in range(h):
        p.dot(7 + round(math.sin(y * .9)), BASE - y, "wood", 2)
    pts = [(7.5, BASE - h, 2)]
    if g > .3:
        pts += [(5, 13, 2), (10, 14, 2)]
    if g > .6:
        pts += [(4, 7, 2.4), (11, 7, 2.4), (7.5, 6, 2.6), (12, 12, 1.8), (3, 12, 1.8)]
    clump(p, pts, "grass").outline()
    if ripe:
        for x, y in ((4, 9), (10, 10), (7, 14)):
            q = Px(16, 24).s("232\n321\n.21\n.1", "purple", x, y)
            p.blit(q.outline())
    elif g > .7:
        p.dots([(4, 10), (5, 10), (10, 11), (11, 11), (8, 15)], "grass", 4)
    return p


def starfruit(p, g, ripe):
    h = 4 + round(g * 9)
    p.line(7, BASE, 7, BASE - h, "wood", 2).line(8, BASE, 8, BASE - h, "wood", 1)
    r = 1.6 + g * 2.4
    pts = [(7.5, BASE - h, r)]
    if g > .2:
        pts += [(7.5 - 3.6 * g, BASE - h + 2.6, r * .9), (7.5 + 3.6 * g, BASE - h + 2.6, r * .9)]
    if g > .6:
        pts += [(7.5, BASE - h + 3.4, r)]
    clump(p, pts, "jungle").outline()
    if ripe or g > .8:
        for x, y in ((3, 9), (10, 8), (7, 12)):
            if ripe:
                p.blit(Px(16, 24).s(".3.\n332\n2.2", "yellow", x, y).outline())
            else:
                p.dots([(x, y), (x + 1, y)], "pink", 3)
    return p


# -- ripe bodies --------------------------------------------------------------
def turnip_body(p):
    p.ell(7.5, BASE - 1, 4, 3, "white", 1, 3)
    p.p = {k: (("pink" if k[1] < BASE - 1 else "white"), v[1], 255) if v[0] == "white" else v for k, v in p.p.items()}


def cone(ramp, lo=1):
    def f(p):
        p.ell(7.5, BASE - 1, 3, 2.6, ramp, lo, lo + 2).ell(7.5, BASE - 2.6, 2, 1, ramp, lo + 1, lo + 2)
        p.dots([(6, BASE), (9, BASE - 1)], ramp, max(0, lo - 0))
    return f


def tubers(ramp, lo):
    def f(p):
        for x, y, r in ((3.5, BASE, 2.2), (11.5, BASE, 2.4), (7.5, BASE + .6, 2.2)):
            fruit(p, x, y, r, ramp, lo, lo + 2)
    return f


def melon(p):
    q = Px(16, 24).ell(8, BASE - 2.6, 5.6, 4.4, "grass", 1, 3)
    for (x, y), v in list(q.p.items()):
        if (x + round(math.sin(y * 1.3))) % 4 == 0:
            q.dot(x, y, "forest", 0)
    p.blit(q.outline())


def pumpkin(p):
    y = BASE - 2.4
    q = Px(16, 24).ell(4.6, y, 3.2, 4, "orange", 1, 3).ell(11, y, 3.2, 4, "orange", 1, 2).ell(7.8, y, 2.8, 4.4, "orange", 1, 3)
    q.line(5, BASE - 5, 5, BASE, "orange", 1).line(10, BASE - 5, 10, BASE, "orange", 1).dots([(8, BASE - 7), (8, BASE - 8)], "forest", 2)
    p.blit(q.outline())


def squash(p):
    q = Px(16, 24).ell(8, BASE - 1.6, 4.6, 3.4, "forest", 1, 3).ell(8, BASE - 5.8, 2.6, 2.8, "forest", 1, 3)
    for x in (5, 8, 11):
        q.line(x, BASE - 5 + abs(x - 8) // 2, x, BASE + 1, "yellow", 2)
    p.blit(q.outline())


def pod(ramp, lo=0):
    return lambda p, x, y: p.blit(Px(16, 24).s(".c\n22\n32\n32\n21".replace("3", str(lo + 2)).replace("2", str(lo + 2)).replace("1", str(lo + 1)), [ramp, "grass"], x, y).outline())


def cabbage_heart(p):
    fruit(p, 7.5, BASE - 3, 3.6, "grass", 2, 4)
    p.line(7, BASE - 5, 6, BASE - 1, "grass", 2)


def frost(p):
    p.dots([(4, 12), (8, 9), (11, 13), (6, 15), (9, 16), (3, 17), (12, 17), (7, 12)], "ice", 3)


def lettuce_heart(p):
    fruit(p, 7.5, BASE - 3.4, 2.8, "ice", 2, 3)


SPEC = {
    "turnip": root("grass", "white", turnip_body), "carrot": root("grass", "orange", cone("orange")),
    "potato": root("forest", "wood", tubers("wood", 2)), "yam": root("jungle", "red", tubers("red", 0)),
    "snow_radish": root("teal", "ice", cone("ice")), "parsley": stalks(parsley),
    "cabbage": rosette("forest", cabbage_heart), "frost_kale": rosette("water", frost, 1, 4, 4),
    "ice_lettuce": rosette("teal", lettuce_heart, 1), "dino_kale": rosette("jungle", None, 1, 5),
    "strawberry": bush("grass", "red", [(4, 18), (10, 17), (7, 20)], height=4, rad=1.3),
    "cranberry": bush("forest", "red", [(3, 17), (7, 15), (11, 17), (6, 19), (10, 20)], "pink", 1, 4),
    "tomato": bush("grass", "red", [(4, 13), (10, 11), (7, 17), (12, 16)], "yellow", 1.4, 10, stake=True),
    "pepper": bush("jungle", "yellow", [(4, 13), (10, 13), (7, 17)], "white", 1.5, 8, fshape=pod("yellow", 1)),
    "eggplant": bush("forest", "purple", [(3, 12), (10, 12), (7, 15)], "purple", 1.5, 9, fshape=pod("purple", 0)),
    "blueberry_bush": bush("forest", "water", [(4, 12), (9, 10), (12, 14), (6, 16), (10, 18)], "pink", 1, 9),
    "watermelon": vine("grass", melon), "pumpkin": vine("forest", pumpkin, "orange"), "winter_squash": vine("jungle", squash),
    "corn": stalks(corn), "wheat": stalks(wheat), "sunflower": stalks(sunflower), "rooibos": stalks(rooibos),
    "grape": stalks(grape), "starfruit": stalks(starfruit),
}
LEAF = {"snow_radish": "teal", "frost_kale": "water", "ice_lettuce": "teal", "dino_kale": "jungle", "cranberry": "forest", "starfruit": "jungle"}


def soil(wet):
    """Three soft furrows that carry on across neighbouring tiles."""
    p = Px()
    a = 0 if wet else 1
    rows = [1, 2, 2, 1, 0, 1, 2, 2, 1, 1, 0, 1, 2, 2, 1, 0]
    for y in range(16):
        for x in range(16):
            bump = 1 if x in (5, 6, 7, 8, 9, 10) else 0
            p.dot(x, y, "brown", a + min(1, rows[(y + bump) % 16]))
    crest = [(1, 2, 3), (7, 1, 4), (13, 2, 2), (3, 7, 3), (9, 6, 3), (0, 13, 3), (6, 12, 4), (12, 13, 3)]
    for x, y, n in crest:
        p.line(x, y, min(15, x + n - 1), y, "brown", a + 2)
    if wet:
        p.dots([(4, 5), (11, 9), (8, 15), (2, 10)], "water", 1)
    else:
        p.dots([(4, 5), (12, 10)], "brown", 3)
    return p


def build(add):
    f = ROOT / "content" / "crops.json"
    data = json.loads(f.read_text()) if f.exists() else [c for g in sorted((ROOT / "content" / "crops").glob("*.json")) for c in json.loads(g.read_text())]
    for k, c in enumerate(data):
        n = len(c["stages"])
        i = c["id"]
        add(f"{i}_0", sprout(LEAF.get(i, "grass"), k % 3).outline().img(), 0, 24)
        for s in range(1, n + 1):
            ripe = s == n
            g = 1 if ripe else (s - .2) / n if n > 2 else .5
            p = SPEC[i](g, ripe, s)
            add(f"{i}_{s}", p.outline().img(), 0, 24)
    add("soil_dry", soil(False).img(), 0, 16)
    add("soil_wet", soil(True).img(), 0, 16)
