"""Pegg: a hatstand of bentwood with eight arms, a brass ring, a bow tie, and one foot that has been mended. Keeps the door of the Cloakroom.

The sprite is an object of the world (`pegg`, and with 6, 12, 18 or 24 hats), the portrait one of the portraits.
"""
from kit import INK, WHITE, Canvas, Image, ell, limb, rows, spans
from portraits import MOODS, HiCanvas

BENT = "brown:0 wood:1 wood:2 wood:3 wood:4"
BRASS = "wood:1 yellow:0 yellow:1 yellow:2 yellow:3"
SIZE, FOOT = (56, 76), (28, 72)
# where a hat hangs: the knob at the end of each arm, back ones first
KNOBS = [(-8, -53), (8, -53), (-15, -47), (15, -47), (-10, -38), (10, -38), (-17, -32), (17, -32)]

HATS = ("bowler red", "straw yellow", "beanie teal", "cap water", "sailor white", "topper ink", "bonnet pink", "bowler brown",
        "straw orange", "beanie purple", "cap grass", "bowler stone")


def hat(cv, x, y, kind, colour):
    """(x, y): the middle of its brim."""
    if kind == "bowler":
        cv.part(spans(x, y - 5, [5, 7, 7, 7]), colour)
        cv.part(spans(x, y - 1, [7]), "ink")
        cv.part(spans(x, y, [11, 9]), colour)
    elif kind == "straw":
        cv.part(spans(x, y - 4, [5, 7, 7]), colour)
        cv.part(spans(x, y - 1, [7]), "red")
        cv.part(spans(x, y, [13, 11]), colour)
    elif kind == "beanie":
        cv.part(spans(x, y - 5, [5, 7, 9, 9, 9]), colour)
        cv.part(spans(x, y, [9, 9]), "white")
        cv.part(ell(x, y - 7, 1.5, 1.5), "white")
    elif kind == "cap":
        cv.part(spans(x, y - 4, [5, 7, 9, 9]), colour)
        cv.part(rows(y, [(x - 4, x + 7), (x + 1, x + 7)]), colour)
    elif kind == "sailor":
        cv.part(spans(x, y - 4, [7, 9, 9]), colour)
        cv.part(spans(x, y - 1, [9, 7]), "water")
    elif kind == "topper":
        cv.part(spans(x, y - 8, [7, 7, 7, 7, 7, 7]), colour)
        cv.part(spans(x, y - 2, [7]), "red")
        cv.part(spans(x, y - 1, [11, 9]), colour)
    elif kind == "bonnet":
        cv.part(spans(x, y - 5, [5, 9, 9, 9, 9]), colour)
        cv.part(spans(x, y, [11, 9]), "white")
        cv.part(ell(x + 3, y - 2, 1.4, 1.4), "yellow")


def body(cv, x, y, look="open", hats=0, mouth="neutral", dy=0):
    """(x, y): the middle of the feet."""
    # four feet: two behind, two in front, and the right one has been broken once
    for s in (-1, 1):
        cv.part(limb([(x, y - 11), (x + s * 5, y - 7), (x + s * 7, y - 4)], 1.5), BENT)
    for s in (-1, 1):
        cv.part(limb([(x, y - 13), (x + s * 6, y - 8), (x + s * 11, y - 2), (x + s * 13, y - 1)], 1.9, 2), BENT)
    m = limb([(x + 8, y - 6), (x + 10, y - 3)], 2.6)
    cv.part(m, "sand:0 sand:1 sand:2 sand:3 white:3")
    cv.flat({(x + 8, y - 5), (x + 10, y - 4), (x + 9, y - 3)}, "sand:0")
    t = y + dy
    arms = [((x, t - 46), (x + s * 5, t - 45), (x + s * 9, t - 48), (x + s * 8, t - 52)) for s in (-1, 1)]
    arms += [((x, t - 42), (x + s * 9, t - 39), (x + s * 16, t - 42), (x + s * 15, t - 46)) for s in (-1, 1)]
    arms += [((x, t - 30), (x + s * 7, t - 29), (x + s * 11, t - 33), (x + s * 10, t - 37)) for s in (-1, 1)]
    arms += [((x, t - 26), (x + s * 10, t - 23), (x + s * 18, t - 27), (x + s * 17, t - 31)) for s in (-1, 1)]
    for a in arms[:2]:
        cv.part(limb(list(a), 1.3), BENT)
    cv.part(limb([(x, t - 46), (x, y - 12)], 2.3, 2.7), BENT)
    cv.part(ell(x, y - 12, 4, 2.6), BENT)
    for a in arms[2:]:
        cv.part(limb(list(a), 1.4, 1.3), BENT)
    for kx, ky in KNOBS:
        cv.part(ell(x + kx, t + ky, 1.9, 1.9), BENT)
    # the brass ring, where umbrellas lean
    cv.part(limb([(x - 7, y - 20), (x + 7, y - 20)], 1.4), BRASS)
    # hats, from the outside in, and then on top of each other
    order = [6, 7, 2, 3, 4, 5, 0, 1]
    for i in range(hats):
        kx, ky = KNOBS[order[i % 8]]
        kind, colour = HATS[(i * 5 + i // 8) % 12].split()
        hat(cv, x + kx, t + ky - 1 - (i // 8) * 6, kind, colour)
    # the head: a turned knob with a good deal of character
    cv.part(spans(x, t - 64, [5, 9, 11, 13, 13, 13, 13, 13, 13, 11, 9, 7]), BENT)
    cv.part(ell(x, t - 66, 2.2, 2), BRASS)
    face(cv, x, t, look, mouth)
    cv.part({(x + s * i, t - 51 + j) for s in (-1, 1) for i in range(1, 6) for j in range(-(i + 1) // 2, (i + 1) // 2 + 1)}, "red")
    cv.part(ell(x, t - 51, 1.3, 1.5), "red")


def face(cv, x, t, look, mouth):
    for s in (-1, 1):
        a = x + s * 3 - (s > 0)
        if look == "shut":
            cv.flat({(a - 1, t - 58), (a, t - 57), (a + 1, t - 57), (a + 2, t - 58)} if s < 0 else {(a - 1, t - 58), (a, t - 57), (a + 1, t - 57), (a + 2, t - 58)}, INK)
        elif cv.hires:
            cv.eye(a - (s < 0), t - 61, 3, 4, INK, [(232, 191, 138, 255)] * 5)
        else:
            cv.flat({(a + i, t - 60 + j) for i in (0, 1) for j in (0, 1, 2)}, INK)
            cv.dot(a, t - 60, WHITE)
    cv.flat({(x - 5, t - 56), (x + 5, t - 56)}, "red:3")
    line = {(x - 1, t - 55), (x, t - 55), (x + 1, t - 55)}
    if cv.hires:
        pts = {"neutral": [(-2, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (3, 0)], "happy": [(-3, -1), (-2, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (3, 0), (4, -1)],
               "sad": [(-2, 1), (-1, 0), (0, 0), (1, 0), (2, 0), (3, 1)]}[mouth]
        cv.hi.flat({(2 * x + a, 2 * (t - 55) + b) for a, b in pts}, INK)
        for s in (-1, 1):           # brows, always a little raised
            k = {"neutral": 0, "happy": -1, "sad": 0}[mouth]
            b = {(2 * x + .5 + s * (3.5 + i), 2 * (t - 61) - 3 + k + ((3 - i) // 2 if mouth != "sad" else 0) * -1 + (i // 2 if mouth == "sad" else 0)) for i in range(5)}
            cv.hi.flat({(round(p), round(q)) for p, q in b}, "wood:0")
    else:
        cv.flat(line, "wood:0")


def sprite(hats=0):
    """Eight frames: it stands very straight, breathes as far as wood can, and blinks once."""
    out = []
    for f in range(8):
        cv = Canvas(*SIZE)
        body(cv, *FOOT, look="shut" if f == 6 else "open", hats=hats, dy=-(f in (2, 3, 4)))
        out.append(cv.finish().image())
    return out


def portrait():
    out = []
    for mood in MOODS:
        cv = HiCanvas(*SIZE, mood=mood)
        body(cv, *FOOT, mouth=mood)
        cv.hi.finish()
        im = Image.new("RGBA", (48, 48))
        for (x, y), v in cv.hi.px.items():
            a, b = x - 2 * FOOT[0] + 23, y - 6
            if 0 <= a < 48 and 0 <= b < 48:
                im.putpixel((a, b), tuple(v))
        out.append(im)
    return out


if __name__ == "__main__":
    import sys
    from sheets import contact
    contact([sprite(n)[0] for n in (0, 6, 12, 18, 24)] + [i for i in portrait()], 8, 5).save(sys.argv[1])
