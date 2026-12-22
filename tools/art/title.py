"""The title screen's bay at first light, in layers the client moves separately.

768x432 so the middle 480x270 is always covered however the window is shaped.
Run: python3 tools/art/title.py [proof.png]
"""
import math
import pathlib
import random
import sys
from PIL import Image, ImageDraw
from palette import c, mix

OUT = pathlib.Path(__file__).resolve().parents[2] / "game" / "assets" / "title"
W, H = 768, 432
HORIZON = 236
R = random.Random(7)
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def noise(seed, n=6):
    r = random.Random(seed)
    waves = [(r.uniform(0.006, 0.05), r.uniform(0, 7), r.uniform(0.3, 1)) for _ in range(n)]
    tot = sum(w[2] for w in waves)
    return lambda x: sum(math.sin(x * f + p) * a for f, p, a in waves) / tot


def sky():
    """Dithered bands from soft teal down to peach, and a big pale sun."""
    im = Image.new("RGBA", (W, H))
    stops = [mix(c("water", 2), c("purple", 2), 0.25), c("water", 3), mix(c("water", 4), c("ice", 2)), c("yellow", 3), c("orange", 3), c("pink", 2)]
    bands = [stops[0]]
    for a, b in zip(stops, stops[1:]):
        bands += [mix(a, b, 0.34), mix(a, b, 0.67), b]
    px = im.load()
    for y in range(H):
        f = min(y / HORIZON, 1) ** 1.1 * (len(bands) - 1)
        i = min(int(f), len(bands) - 2)
        for x in range(W):
            px[x, y] = bands[i + 1] if (f - i) * 16 > BAYER[y % 4][x % 4] + 0.5 else bands[i]
    d = ImageDraw.Draw(im)
    sx, sy = W // 2 + 96, HORIZON - 14
    for rad, col, step in ((62, c("yellow", 3), 4), (48, c("yellow", 3), 2)):
        for y in range(sy - rad, HORIZON):
            for x in range(sx - rad, sx + rad):
                if (x - sx) ** 2 + (y - sy) ** 2 < rad * rad and (x + y * 2) % step == 0:
                    px[x, y] = col
    d.ellipse([sx - 30, sy - 30, sx + 30, sy + 30], fill=c("white", 3))
    d.ellipse([sx - 27, sy - 25, sx + 29, sy + 31], fill=mix(c("yellow", 3), c("white", 3), 0.4))
    return im


def cloud(w, seed):
    """Long and low, lit from the left, blushing underneath."""
    r = random.Random(seed)
    h = w // 4 + 10
    im = Image.new("RGBA", (w, h))
    puffs = []
    for i in range(9):
        q = (i + 0.5) / 9
        size = w * (0.05 + 0.075 * math.sin(q * math.pi) * r.uniform(0.6, 1.2))
        puffs.append((8 + q * (w - 16), h - 8 - size * 0.55 - r.uniform(0, 1) * h * 0.22 * math.sin(q * math.pi), size))
    for dx, dy, grow, col in ((0, 2, 1, mix(c("pink", 2), c("orange", 3))), (0, 0, 1, c("pink", 3)), (-1, -2, 0.92, mix(c("pink", 3), c("white", 3), 0.6)), (-2, -4, 0.78, c("white", 3))):
        d = ImageDraw.Draw(im)
        for x, y, q in puffs:
            q2 = q * grow
            d.ellipse([x - q2 * 1.4 + dx, y - q2 + dy, x + q2 * 1.4 + dx, y + q2 * 0.72 + dy], fill=col)
    return im


def tree_canopy(d, x, y, w, h, dark, mid, light):
    d.ellipse([x - w, y - h, x + w, y + h], fill=dark)
    d.ellipse([x - w + 1, y - h, x + w - 2, y + h - 3], fill=mid)
    d.ellipse([x - w * 0.7, y - h + 1, x + w * 0.2, y], fill=light)


def land():
    """Headlands: lighthouse point on the left; kopje, village and the Great Baobab on the right."""
    im = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(im)
    n1, n2, n3 = noise(3), noise(9), noise(21)
    far = mix(c("ice", 0), c("purple", 3), 0.35)
    for x in range(W):  # hazy mountains
        k = 20 + 13 * n1(x * 1.3) + 26 * math.exp(-((x - 560) / 90) ** 2) + 16 * math.exp(-((x - 180) / 120) ** 2) - 24 * math.exp(-((x - 470) / 60) ** 2)
        d.line([x, HORIZON - max(0, k), x, HORIZON], fill=far)
        if k > 3:
            d.point([x, HORIZON - int(k)], fill=mix(far, c("white", 3), 0.4))
    # Emberpeak
    for x in range(590, 720):
        k = max(0, 62 - abs(x - 655) * 0.95)
        k = min(k, 50 + (x % 3 == 0))
        d.line([x, HORIZON - k, x, HORIZON], fill=mix(far, c("basalt", 2), 0.35))
    for i, (sx, sy, q) in enumerate([(657, -58, 5), (661, -67, 7), (668, -78, 9), (679, -90, 11)]):
        d.ellipse([sx - q, HORIZON + sy - q * 0.7, sx + q, HORIZON + sy + q * 0.7], fill=mix(c("white", 1), c("pink", 3), 0.4, )[:3] + (200 - i * 35,))

    def hill(fn, ramp, x0, x1, seed):
        r = random.Random(seed)
        dark, mid, light = c(ramp, 1), c(ramp, 2), c(ramp, 3)
        tops = {}
        for x in range(x0, x1):
            k = fn(x)
            if k <= 0:
                continue
            top = int(HORIZON + 6 - k)
            tops[x] = top
            d.line([x, top, x, HORIZON + 6], fill=mid)
            d.line([x, top, x, top + 1 + (x // 3) % 2], fill=light)
            if k > 10:
                d.line([x, HORIZON + 1 - (x // 5) % 3, x, HORIZON + 6], fill=dark)
        for _ in range((x1 - x0) // 3):
            x = r.randrange(x0, x1)
            if x in tops and HORIZON - tops[x] > 8:
                y = r.randrange(tops[x] + 5, HORIZON + 2)
                d.line([x, y, x + r.randrange(2, 7), y], fill=light if r.random() < 0.4 else dark)
        return tops
    left = hill(lambda x: 44 * (1 - ((x - 60) / 190) ** 2) + 5 * n2(x) if x < 250 else 0, "grass", 0, 250, 1)
    right = hill(lambda x: 58 * (1 - ((x - 640) / 200) ** 2) + 6 * n3(x) if x > 440 else 0, "grass", 440, W, 2)
    # lighthouse
    x, y = 176, left[176] + 3
    for i in range(38):
        w = 6 - i // 13
        col = c("red", 2) if (i // 8) % 2 else c("white", 3)
        d.line([x - w, y - i, x + w, y - i], fill=col)
        d.line([x + w - 2, y - i, x + w, y - i], fill=mix(col, c("purple", 1), 0.35))
        d.point([x - w - 1, y - i], fill=c("ink", 1)), d.point([x + w + 1, y - i], fill=c("ink", 1))
    d.rectangle([x - 6, y - 40, x + 6, y - 38], fill=c("ink", 1))
    d.rectangle([x - 3, y - 47, x + 3, y - 41], fill=c("yellow", 3))
    d.rectangle([x - 4, y - 47, x - 4, y - 41], fill=c("ink", 1)), d.rectangle([x + 4, y - 47, x + 4, y - 41], fill=c("ink", 1))
    d.polygon([(x - 6, y - 48), (x, y - 54), (x + 6, y - 48)], fill=c("red", 1))
    # cottages with lit windows
    for hx, roof in ((516, "red"), (538, "teal"), (556, "orange"), (120, "purple"), (96, "red")):
        hy = (left if hx < 250 else right)[hx] + 6
        d.rectangle([hx - 7, hy - 9, hx + 7, hy], fill=c("white", 2))
        d.rectangle([hx + 4, hy - 9, hx + 7, hy], fill=c("white", 1))
        d.polygon([(hx - 10, hy - 9), (hx - 5, hy - 16), (hx + 5, hy - 16), (hx + 10, hy - 9)], fill=c(roof, 2))
        d.line([hx - 10, hy - 9, hx + 10, hy - 9], fill=c(roof, 1))
        d.rectangle([hx - 4, hy - 6, hx - 2, hy - 4], fill=c("yellow", 2))
        d.rectangle([hx + 1, hy - 5, hx + 4, hy], fill=c("wood", 1))
    # kopje boulders
    bx, by = 596, right[596] + 8
    for ox, oy, q in ((-22, 0, 11), (20, 1, 12), (0, -3, 14), (-10, -14, 10), (10, -15, 10), (0, -25, 8)):
        d.ellipse([bx + ox - q, by + oy - q * 0.8, bx + ox + q, by + oy + q * 0.7], fill=c("stone", 0))
        d.ellipse([bx + ox - q + 1, by + oy - q * 0.8 + 1, bx + ox + q - 2, by + oy + q * 0.7 - 3], fill=mix(c("stone", 2), c("sand", 1)))
        d.ellipse([bx + ox - q * 0.6, by + oy - q * 0.65, bx + ox + q * 0.2, by + oy - q * 0.1], fill=mix(c("stone", 3), c("sand", 2)))
    # the Great Baobab
    tx, ty = 470, right.get(470, HORIZON) + 8
    ty = HORIZON + 3
    for x in range(446, 498):
        k = 11 * (1 - ((x - 472) / 27) ** 2)
        if k > 0:
            d.line([x, HORIZON + 6 - k, x, HORIZON + 6], fill=c("grass", 2))
            d.point([x, HORIZON + 6 - int(k)], fill=c("grass", 3))
    ty = HORIZON - 3
    for i in range(34):
        w = 9 - min(4, i // 6) + (2 if i < 3 else 0)
        d.line([tx - w, ty - i, tx + w, ty - i], fill=c("brown", 3))
        d.line([tx + w - 4, ty - i, tx + w, ty - i], fill=c("brown", 2))
        d.line([tx - w, ty - i, tx - w + 1, ty - i], fill=c("brown", 4))
    for ex, ey in ((-24, -46), (-13, -52), (0, -55), (13, -52), (25, -45)):
        d.line([tx, ty - 30, tx + ex, ty + ey], fill=c("brown", 2), width=3)
    for ex, ey, q in ((-26, -47, 9), (26, -46, 9), (-14, -54, 10), (14, -54, 10), (0, -58, 11)):
        tree_canopy(d, tx + ex, ty + ey, q * 1.4, q * 0.55, c("forest", 1), c("forest", 2), c("grass", 3))
    for hx in (30, 52, 214, 200, 224, 690, 712, 735, 575, 632, 648):
        hy = (left if hx < 250 else right).get(hx)
        if hy:
            d.line([hx, hy + 4, hx, hy - 3], fill=c("wood", 0))
            tree_canopy(d, hx, hy - 6, 6, 5, c("forest", 1), c("forest", 2), c("grass", 3))
    return im


def sea():
    im = Image.new("RGBA", (W, H))
    px = im.load()
    bands = [mix(c("water", 4), c("yellow", 3)), c("water", 4), mix(c("water", 3), c("water", 4)), c("water", 3), mix(c("water", 2), c("water", 3)), c("water", 2), mix(c("water", 2), c("water", 3)), c("water", 3), c("water", 4)]
    for y in range(HORIZON, H):
        f = min((y - HORIZON) / 96, 0.999) * (len(bands) - 1)
        i = int(f)
        for x in range(W):
            px[x, y] = bands[i + 1] if (f - i) * 16 > BAYER[y % 4][(x + y) % 4] + 0.5 else bands[i]
    r = random.Random(5)
    for _ in range(520):
        y = HORIZON + 3 + int(r.random() ** 1.5 * 90)
        ln = 2 + (y - HORIZON) // 9 + r.randrange(4)
        x = r.randrange(W)
        near = abs(x - W // 2 - 96) < 26 + (y - HORIZON) * 0.4
        col = c("white", 3) if near and r.random() < 0.8 else mix(px[min(x, W - 1), y], c("white", 3) if r.random() < 0.4 else c("water", 1), 0.35)
        for k in range(ln):
            if x + k < W:
                px[x + k, y] = col
    return im


def shore_y(x):
    return HORIZON + 62 + 9 * math.sin(x * 0.011 + 0.6) + 5 * math.sin(x * 0.027) + ((x - W / 2) / 150) ** 2 * 2


def beach():
    im = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(im)
    r = random.Random(11)
    for x in range(W):
        y = int(shore_y(x))
        d.line([x, y, x, H], fill=c("sand", 2))
        d.line([x, y, x, y + 7 + int(2 * math.sin(x * 0.05))], fill=c("sand", 1))
        d.line([x, y, x, y + 1], fill=mix(c("sand", 0), c("sand", 1)))
        lit = int(y + 30 + 5 * math.sin(x * 0.02 + 2))
        d.line([x, lit, x, H], fill=mix(c("sand", 2), c("sand", 3), 0.55))
    for _ in range(1500):
        x = r.randrange(W)
        y = int(shore_y(x)) + 10 + r.randrange(150)
        if y < H:
            d.point([x, y], fill=c("sand", 3) if r.random() < 0.55 else c("sand", 1))
    for _ in range(26):  # shells, pebbles, starfish
        x, y = r.randrange(W), HORIZON + 86 + r.randrange(90)
        kind = r.randrange(3)
        if kind == 0:
            d.ellipse([x, y, x + 3, y + 2], fill=c("pink", 3)), d.line([x, y + 3, x + 3, y + 3], fill=c("sand", 0))
        elif kind == 1:
            d.rectangle([x, y, x + 2, y + 1], fill=c("stone", 3)), d.line([x, y + 2, x + 3, y + 2], fill=c("sand", 0))
        else:
            for dx, dy in ((0, -2), (0, -1), (-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0), (-1, 1), (1, 1), (-2, 2), (2, 2)):
                d.point([x + dx, y + dy], fill=c("orange", 2))
    # grassy dunes frame both corners
    n = noise(33)
    for x in range(W):
        e = min(x, W - 1 - x)
        k = 74 - e * 0.42 + 6 * n(x * 2)
        if k > 0:
            top = int(H - 26 - k)
            d.line([x, top, x, H], fill=c("grass", 2))
            d.line([x, top, x, top + 2], fill=c("grass", 3))
            d.line([x, top + 34, x, H], fill=c("grass", 1))
    for _ in range(420):
        x = r.randrange(W)
        e = min(x, W - 1 - x)
        k = 74 - e * 0.42 + 6 * n(x * 2)
        if k < 3:
            continue
        y = int(H - 26 - k) + r.randrange(0, 60)
        hgt = r.randrange(3, 8)
        for i in range(hgt):
            d.point([x + (i * i) // 14 * (1 if x % 2 else -1), y - i], fill=c("grass", 4 if i > hgt - 3 else 3))
        if r.random() < 0.13:
            fx, fy, col = x, y - hgt, r.choice([c("pink", 2), c("yellow", 2), c("white", 3), c("purple", 3)])
            for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                d.point([fx + dx, fy + dy], fill=col)
            d.point([fx, fy], fill=c("orange", 2))
    return im


def palm(flip):
    im = Image.new("RGBA", (110, 170))
    d = ImageDraw.Draw(im)
    x = 0
    for i in range(128):
        x = 30 + 26 * (i / 128) ** 1.6
        y = 168 - i
        w = 5 - i // 45
        ring = i % 9 == 0
        d.line([x - w, y, x + w, y], fill=c("wood", 1 if ring else 2))
        d.line([x - w, y, x - w + 2, y], fill=c("wood", 2 if ring else 3))
        d.point([x - w - 1, y], fill=c("wood", 0)), d.point([x + w + 1, y], fill=c("wood", 0))
    cx, cy = x, 42
    # (angle, length): back fronds first
    fronds = [(200, 46), (340, 46), (250, 34), (292, 36), (178, 50), (225, 46), (318, 46), (2, 50), (160, 38), (22, 38), (270, 30)]
    for n, (ang, ln) in enumerate(fronds):
        dark, mid, light = (c("jungle", 0), c("jungle", 1), c("jungle", 2)) if n < 4 else (c("jungle", 1), c("jungle", 2), c("jungle", 3))
        a = math.radians(ang)
        spine = []
        for i in range(ln):
            q = i / ln
            spine.append((cx + math.cos(a) * i, cy + math.sin(a) * i * (1 - q * 0.3) + 24 * q * q))
        for i, (px, py) in enumerate(spine):
            q = i / ln
            leaf = 10 * math.sin((0.12 + 0.88 * q) * math.pi) ** 0.7 + 1
            back = -1 if math.cos(a) > 0 else 1
            for k in range(int(leaf)):
                notch = (i // 2) % 4 == 3 and k > leaf * 0.45
                if not notch:
                    d.point([px + back * k * 0.35, py + k], fill=dark if k > leaf * 0.55 else mid)
                if k < leaf * 0.35:
                    d.point([px + back * k * 0.35, py - k], fill=mid)
        for px, py in spine[2:]:
            d.point([px, py], fill=light)
            d.point([px, py - 1], fill=light)
    for ox, oy in ((-5, 4), (4, 5), (0, 8)):
        d.ellipse([cx + ox - 4, cy + oy - 4, cx + ox + 4, cy + oy + 4], fill=c("wood", 0))
        d.ellipse([cx + ox - 3, cy + oy - 3, cx + ox + 2, cy + oy + 2], fill=c("wood", 2))
        d.point([cx + ox - 1, cy + oy - 2], fill=c("wood", 4))
    return im.transpose(Image.FLIP_LEFT_RIGHT) if flip else im


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    parts = {"sky": sky(), "land": land(), "sea": sea(), "beach": beach(), "palm": palm(False)}
    clouds = Image.new("RGBA", (420, 60))
    x = 0
    for w, s in ((120, 1), (84, 2), (60, 5), (140, 8)):
        q = cloud(w, s)
        clouds.paste(q, (x, 60 - q.height))
        x += w + 4
    parts["clouds"] = clouds
    for k, im in parts.items():
        im.save(OUT / f"{k}.png", optimize=True)
    if len(sys.argv) > 1:
        im = Image.new("RGBA", (W, H))
        im.alpha_composite(parts["sky"])
        im.alpha_composite(clouds, (180, 130))
        for k in ("sea", "land", "beach"):
            im.alpha_composite(parts[k])
        im.alpha_composite(parts["palm"], (140, 170))
        im.crop((144, 81, 624, 351)).resize((1440, 810), 0).save(sys.argv[1])


main()
