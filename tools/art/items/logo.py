"""Title logo (240x92) and the app icon, with the three mascots."""
import math
from px import Px

STROKES = {  # on a 20x26 grid
    "D": [[(3, 2), (3, 24)], [(3, 2), (9, 2), (15, 6), (17, 13), (15, 20), (9, 24), (3, 24)]],
    "A": [[(1, 24), (9, 2), (11, 2), (19, 24)], [(5, 17), (15, 17)]],
    "S": [[(17, 5), (13, 2), (7, 2), (3, 6), (5, 11), (14, 14), (17, 19), (13, 24), (7, 24), (2, 21)]],
    "I": [[(4, 2), (4, 24)]],
    "E": [[(16, 2), (3, 2), (3, 24), (16, 24)], [(3, 13), (13, 13)]],
    "B": [[(3, 2), (3, 24)], [(3, 2), (11, 2), (15, 6), (12, 12), (3, 12)], [(12, 12), (17, 18), (13, 24), (3, 24)]],
    "Y": [[(1, 2), (10, 13), (19, 2)], [(10, 13), (10, 24)]],
}
WIDTH = {"I": 8}


def letter(ch, ramp, tones, r=3.4):
    mask = set()
    for path in STROKES[ch]:
        for (x0, y0), (x1, y1) in zip(path, path[1:]):
            n = int(4 * max(abs(x1 - x0), abs(y1 - y0))) + 1
            for i in range(n + 1):
                cx, cy = x0 + (x1 - x0) * i / n + 6, y0 + (y1 - y0) * i / n + 6
                for y in range(int(cy - r) - 1, int(cy + r) + 2):
                    for x in range(int(cx - r) - 1, int(cx + r) + 2):
                        if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                            mask.add((x, y))
    p = Px(34, 44)
    for x, y in mask:
        t = tones[0] if y < 13 else tones[1] if y < 24 else tones[2]
        if (x - 1, y - 1) not in mask or (x, y - 1) not in mask:
            t = tones[0] + 1
        elif (x + 1, y + 1) not in mask or (x, y + 1) not in mask:
            t = tones[2] - 1
        p.dot(x, y, ramp, t)
    return p, mask


def word(cv, text, x, y, ramp, tones, bob):
    parts = []
    for i, ch in enumerate(text):
        p, mask = letter(ch, ramp, tones)
        parts.append((p, mask, x, y + bob[i % len(bob)]))
        x += WIDTH.get(ch, 20) + 6
    solid = set()
    for p, m, ox, oy in parts:
        solid |= {(a + ox, b + oy) for a, b in m}
    # chunky wooden backing, two pixels all round and three deep
    back = {(a + dx, b + dy) for a, b in solid for dx in range(-2, 3) for dy in range(-2, 6)
            if not (abs(dx) == 2 and dy in (-2, 5))}
    for a, b in back:
        cv.dot(a, b, "wood", 0)
    for a, b in {(a + dx, b + dy) for a, b in solid for dx in (-1, 0, 1) for dy in (2, 3, 4)}:
        cv.dot(a, b, "wood", 1)
    for p, m, ox, oy in parts:
        cv.blit(p, ox, oy)


def dino():
    p = Px(40, 44)
    g = "grass"
    # tail, body, legs, neck, head
    for i in range(16):
        p.ell(5 + i * .55, 33 - i * .1 + 3 * math.sin(i / 5), 1.2 + i * .22, 1.2 + i * .22, g, 1, 3)
    p.ell(18, 32, 9.5, 7.5, g, 1, 3)
    for i in range(15):
        p.ell(24 + i * .28, 29 - i * 1.25, 4.4 - i * .1, 4.4 - i * .1, g, 1, 3)
    p.ell(30, 10, 5.6, 4.8, g, 1, 3).ell(33.5, 11.5, 3.6, 3.2, g, 1, 3)
    for x in (12, 21):
        p.rect(x, 36, 5, 5, g, 2).rect(x, 36, 1, 5, g, 3).rect(x + 4, 36, 1, 5, g, 1)
        p.dots([(x, 40), (x + 2, 40), (x + 4, 40)], "sand", 3)
    # cream belly
    for (x, y), (r, t, a) in list(p.p.items()):
        if (x - 19) ** 2 / 40 + (y - 37) ** 2 / 10 < 1 and y < 38:
            p.dot(x, y, "grass", 4)
    p.dots([(12, 28), (13, 28), (12, 29), (17, 26), (18, 26), (18, 27), (22, 29), (23, 29), (26, 21), (26, 22), (28, 16)], "jungle", 2)
    p.outline()
    p.rect(30, 8, 2, 3, "ink", 0).dot(30, 8, "white", 3)
    p.dots([(36, 10)], "grass", 0)
    p.dots([(32, 13), (33, 14), (34, 14), (35, 13)], "grass", 0).dots([(29, 12), (28, 12)], "pink", 2)
    return p


def seal():
    p = Px(44, 34)
    s = "ice"
    for i in range(22):  # body rising from the tail to the chest
        t = i / 21
        r = 2.2 + 6.4 * math.sin(min(1, t * 1.05) * math.pi * .62)
        p.ell(38 - t * 24, 26 - r * .55 + 1 - t * t * 2, r, r * .9, s, 1, 3)
    p.ell(12, 13, 8, 7.4, s, 1, 3)
    p.s("..33\n.3333\n333332\n.33322\n..22\n.3332\n33322\n.22", s, 37, 18)
    p.s("....33\n...333\n..3332\n.33322\n33322\n.222", s, 16, 24)
    for (x, y), v in list(p.p.items()):
        if (x - 13) ** 2 / 30 + (y - 25) ** 2 / 30 < 1:
            p.dot(x, y, "ice", 3)
    p.outline(("water", 0))
    for x in (7, 15):
        p.rect(x, 11, 2, 3, "ink", 0).dot(x, 11, "white", 3)
    p.s("...xx\n..wxxw\n.wwxwww\n.wwwwww", "ice", 8, 14)
    p.dots([(5, 15), (6, 15), (17, 15), (18, 15)], "pink", 2)
    p.dots([(7, 17), (15, 17), (6, 18), (16, 18)], "ice", 1)
    p.dots([(24, 18), (28, 20), (25, 21), (31, 21), (21, 15)], "ice", 1)
    return p


def hyrax():
    p = Px(32, 28)
    b = "brown"
    p.ell(17, 17, 11, 8.5, b, 1, 3)          # loaf
    p.ell(9, 11, 7.2, 6.6, b, 1, 3)           # head
    p.ell(6, 5.5, 2, 2, b, 1, 3).ell(14, 5.5, 2, 2, b, 1, 3)
    p.dots([(6, 6), (14, 6)], "pink", 1)
    p.ell(7, 14.5, 4, 2.8, b, 3, 4)
    p.rect(6, 24, 4, 2, b, 2).rect(20, 24, 5, 2, b, 2).rect(12, 24, 3, 2, b, 1)
    p.dots([(15, 10), (17, 9), (20, 11), (23, 13), (18, 13), (25, 17), (21, 17), (16, 18), (23, 21)], b, 1)
    p.dots([(14, 9), (19, 10), (22, 12), (17, 12)], b, 4)
    p.outline()
    for x in (4, 11):
        p.rect(x, 9, 2, 3, "ink", 0).dot(x, 9, "white", 3)
        p.dots([(x, 8), (x + 1, 8)], b, 4)
    p.s("xx", b, 7, 12).dots([(6, 14), (7, 14), (8, 14), (9, 14)], b, 0)
    p.dots([(7, 15), (8, 15)], "white", 3)
    return p


def logo():
    cv = Px(240, 92)
    cv.blit(hyrax(), 58, 0)
    word(cv, "DASSIE", 44, 14, "yellow", (2, 2, 1), [2, 0, 3, 1, 2, 0])
    word(cv, "BAY", 77, 49, "water", (3, 3, 2), [1, 0, 1])
    cv.blit(dino(), 32, 48)
    cv.blit(seal(), 162, 57)
    return cv.img()


def app_icon(size=256):
    from PIL import Image
    p = Px(64, 64)
    for y in range(64):
        for x in range(64):
            dx, dy = min(x, 63 - x), min(y, 63 - y)
            cut = [9, 6, 5, 4, 3, 2, 1, 1, 1]
            if dy < 9 and dx < cut[dy]:
                continue
            p.dot(x, y, "water", 3 if y < 20 else 3 if y < 34 else 2)
    p.ell(48, 14, 7, 7, "yellow", 2, 3)
    for y in range(34, 46):
        for x in range(64):
            if (x, y) in p.p:
                p.dot(x, y, "water", 2 if (x // 3 + y * 2) % 9 else 4)
    for y in range(43, 64):
        for x in range(64):
            if (x, y) in p.p and y > 46 + 3 * math.sin(x / 9):
                p.dot(x, y, "sand", 3 if y < 50 + 3 * math.sin(x / 9) else 2)
    inside = set(p.p)
    p.blit(dino(), -2, 6).blit(seal(), 25, 24)
    h = hyrax()
    p.blit(h, 15, 35)
    p.p = {k: v for k, v in p.p.items() if k in inside}
    for x, y in inside:
        if not {(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)} <= inside:
            p.dot(x, y, "wood", 0)
        elif not {(x + 2, y), (x - 2, y), (x, y + 2), (x, y - 2)} <= inside:
            p.dot(x, y, "wood", 3)
    return p.img().resize((size, size), Image.NEAREST)
