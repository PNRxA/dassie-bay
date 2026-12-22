"""Wearables. Each function draws one item for one direction with its anchor at (x, y):

head: top row of the skull (eyes start 3 rows lower, skull is 16 wide)
neck: first row under the chin
back: just below that; back items are drawn behind the body when facing down
NPC accessories reuse the same drawings.
"""
from kit import INK, WHITE, Canvas, bbox, ell, limb, mix, ramp, rows, spans

GOLD = "yellow"
WHT = "ink:2 white:0 white:1 white:2 white:3"
NAVY = "ink:0 water:0 water:0.6 water:1 water:2"
BLACK = "ink:0 ink:0.6 ink:1 ink:1.5 ink:2.4"
STRAW = "wood:1 sand:1 sand:2 sand:2.5 sand:3"
TAN = "wood:0 wood:2 wood:3 sand:1.5 sand:2"
STEEL = "stone"
LEATHER = "wood"
PEARL = "purple:1 white:0 white:1 white:2 white:3"

HEAD, NECK, BACK = {}, {}, {}


def item(table):
    def deco(fn):
        table[fn.__name__] = fn
        return fn
    return deco


def star(cv, x, y, colour="yellow:2", big=False):
    cv.flat({(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)}, colour, own=GOLD)
    if big:
        cv.flat({(x - 2, y), (x + 2, y), (x, y - 2), (x - 1, y + 2), (x + 1, y + 2)}, colour, own=GOLD)
    cv.dot(x, y, "yellow:3")


def flower(cv, x, y, petal, own="pink"):
    cv.flat({(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 1)}, petal, own=own)
    cv.dot(x, y, "yellow:2")


def dome(cv, x, y, r, w=16, h=6):
    """Close-fitting cap reaching down to row y+2."""
    ws = {5: [8, 12, 14, 16, 16], 6: [6, 10, 14, 16, 18, 18], 7: [6, 10, 14, 16, 16, 18, 18]}[h]
    return cv.part(spans(x, y + 3 - h, [q + w - 16 for q in ws]), r)


# --- head ---------------------------------------------------------------------------------------
def brimmed(cv, x, y, d, r, band, crown, brim, by=1):
    s = 1 if d == "side" else 0
    cv.part(spans(x + s, y + by, brim), r)
    m = cv.part(spans(x, y + by + 1 - len(crown), crown), r)
    cv.flat(spans(x, y + by - 1, [crown[-2]] if len(crown) < 7 else [crown[-2], crown[-1]]), band, clip=m)


@item(HEAD)
def straw_hat(cv, x, y, d):
    brimmed(cv, x, y, d, STRAW, "red:2", [8, 10, 12, 12, 12, 12], [18, 22, 20])
    for i in (-8, -4, 4, 8):
        cv.dot(x + i, y + 2, "sand:1")


@item(HEAD)
def explorer_hat(cv, x, y, d):
    brimmed(cv, x, y, d, TAN, "wood:1", [6, 10, 12, 12, 12, 12], [16, 20, 18])
    if d != "up":
        cv.dot(x + (3 if d == "side" else 0), y, "yellow:2")


@item(HEAD)
def sun_bonnet(cv, x, y, d):
    r = "pink:0 pink:2 pink:2.6 pink:3 white:2"
    if d == "up":
        cv.part(spans(x, y - 3, [8, 12, 16, 18, 20, 20, 20, 20, 18, 16, 12]), r)
        cv.part(spans(x, y + 7, [6, 4]), "white")
        return
    if d == "side":
        cv.part(rows(y - 3, [(10, 17), (8, 18), (7, 19), (6, 19), (6, 15), (6, 13), (6, 12), (6, 11), (7, 11), (8, 11)], x - 15), r)
        cv.part(rows(y - 2, [(18, 21), (17, 22), (16, 21), (14, 18), (13, 15), (12, 14), (11, 13), (11, 13), (10, 12)], x - 15), WHT)
        cv.part({(x - 4, y + 7), (x - 3, y + 8), (x - 4, y + 9), (x - 5, y + 8), (x - 4, y + 8)}, "red")
        return
    cv.part(spans(x, y - 3, [8, 12, 16, 18, 20]), r)
    cv.part(spans(x, y + 1, [20, 20]) | {(x + s, y + 3 + j) for j in range(6) for s in (-10, -9, 8, 9)}, WHT)
    cv.part(spans(x + 8, y - 1, [2, 4, 2]), "red")


@item(HEAD)
def sailor_cap(cv, x, y, d):
    if d != "side":
        cv.part({(x + 6, y + 2), (x + 7, y + 3), (x + 7, y + 4), (x + 8, y + 3)} if d == "down" else
                rows(y + 1, [(x - 2, x + 1), (x - 3, x + 2), (x - 3, x + 2), (x - 3, x - 2)]) | {(x + 2, y + 4)}, NAVY)
    else:
        cv.part(rows(y + 1, [(x - 9, x - 7), (x - 11, x - 8), (x - 11, x - 9)]), NAVY)
    cv.part(spans(x, y - 4, [8, 14, 18, 18, 16]), WHT)
    cv.part(spans(x, y, [14, 14]), NAVY)
    if d != "up":
        cv.flat(spans(x + (4 if d == "side" else 0), y, [2]), "yellow:2")


@item(HEAD)
def captain_hat(cv, x, y, d):
    s = 1 if d == "side" else 0
    if d != "up":
        cv.part(spans(x + s * 5, y + 1, [14, 14 - s * 2]), BLACK)
    cv.part(spans(x, y - 5, [10, 18, 20, 20, 18]), WHT)
    cv.part(spans(x, y - 1, [16, 16]), NAVY)
    cv.flat(spans(x, y, [16]), "yellow:1", clip=set(cv.px))
    if d != "up":
        cv.flat(spans(x + s * 5, y - 3, [2, 4, 2]), "yellow:2")
        cv.dot(x + s * 5, y - 2, "yellow:3")


@item(HEAD)
def chef_toque(cv, x, y, d):
    cv.part(spans(x, y - 8, [8, 14, 18, 18, 18, 16, 14]), WHT)
    line = "white:0"
    for i in (-4, 0, 4):
        cv.flat({(x + i, y - 4), (x + i, y - 3), (x + i, y - 5)}, line)
    cv.part(spans(x, y - 1, [14, 14, 14]), WHT)


@item(HEAD)
def miner_helmet(cv, x, y, d):
    s = 1 if d == "side" else 0
    cv.part(spans(x + s, y + 1, [20, 20]), GOLD)
    dome(cv, x, y - 1, GOLD, 16, 6)
    cv.flat(spans(x, y - 4, [2] * 5), "yellow:1", clip=set(cv.px))
    if d == "down":
        cv.part(spans(x, y - 2, [4, 6, 6, 4]), STEEL)
        cv.flat(spans(x, y - 1, [4, 4]), "yellow:3")
        cv.dot(x - 1, y - 1, WHITE)
    if d == "side":
        cv.part(rows(y - 2, [(x + 6, x + 9)] * 4), STEEL)
        cv.flat(rows(y - 1, [(x + 9, x + 10)] * 2), "yellow:3", own=GOLD)


@item(HEAD)
def flower_crown(cv, x, y, d):
    cv.part(spans(x, y, [14, 16, 16]) - spans(x, y - 1, [12, 10]), "forest")
    pts = [(-7, 2), (-4, 0), (0, -1), (4, 0), (7, 2)] if d != "side" else [(-7, 2), (-3, 1), (1, 1), (5, 1)]
    for k, (a, b) in enumerate(pts):
        flower(cv, x + a, y + b, ("pink:2", "white:3", "purple:3", "orange:3", "ice:2")[k], ("pink", "white", "purple", "orange", "ice")[k])


@item(HEAD)
def party_hat(cv, x, y, d):
    m = cv.part(spans(x, y - 9, [2, 2, 4, 4, 6, 6, 8, 8, 10, 10, 12]), "teal")
    for j in range(-9, 2, 4):
        cv.flat({(x - 6 + i, y + j + 2 - i // 4) for i in range(12)}, "yellow:2", clip=m)
    cv.part(spans(x, y - 12, [2, 4, 4, 2]), "pink")


@item(HEAD)
def wizard_hat(cv, x, y, d):
    s = 1 if d == "side" else 0
    cv.part(spans(x + s, y, [16, 22, 20]), "purple")
    sh = [(-3, 0), (-4, 0), (-4, 1), (-4, 2), (-5, 2), (-5, 3), (-5, 3), (-6, 4), (-6, 5), (-6, 5)]
    m = rows(y - 9, [(x + a, x + b) for a, b in sh]) | rows(y - 10, [(x - 6, x - 2), (x - 6, x - 5)])
    m = cv.part(m, "purple")
    cv.flat(spans(x, y - 1, [12]), "yellow:2", clip=m)
    cv.flat({(x - 1, y - 5), (x + 2, y - 3), (x - 3, y - 3)}, "yellow:3")
    if d != "up":
        cv.flat(spans(x + s * 3, y - 2, [2, 4, 2]) - spans(x + s * 3, y - 1, [2]), "yellow:3")


def knit(cv, x, y, r, cuff):
    dome(cv, x, y - 1, r, 16, 6)
    m = cv.part(spans(x, y, [18, 18, 18]), cuff)
    cv.flat({(x + i, y + j) for i in range(-8, 9, 3) for j in (1, 2)}, mix(ramp(cuff)[1], ramp(cuff)[2]), clip=m)


@item(HEAD)
def beanie(cv, x, y, d):
    knit(cv, x, y, "teal", "teal")
    if d == "down":
        cv.part(rows(y, [(x + 3, x + 6)] * 2), "orange", sep=False)


@item(HEAD)
def bobble_hat(cv, x, y, d):
    cv.part(spans(x, y - 8, [4, 6, 6, 6, 4]), WHT)
    knit(cv, x, y, "red", WHT)
    cv.flat({(x + i, y - 2 + (i % 2)) for i in range(-7, 7)}, "white:2")


@item(HEAD)
def top_hat(cv, x, y, d):
    cv.part(spans(x, y, [18, 20]), BLACK)
    m = cv.part(spans(x, y - 9, [12, 12, 12, 12, 12, 12, 12, 12, 12, 12]), BLACK)
    cv.part(spans(x, y - 2, [12, 12]), "red", clip=m, sep=False)


@item(HEAD)
def snorkel_mask(cv, x, y, d):
    band = spans(x, y + 1, [16])
    if d == "up":
        cv.part(band, BLACK)
        cv.part(limb([(x - 8, y + 4), (x - 9, y - 6)], .7), "orange")
        return
    if d == "side":
        cv.part(rows(y + 1, [(x - 7, x + 4)]), BLACK)
        cv.part(limb([(x - 1, y + 5), (x - 2, y - 6)], .8), "orange")
        cv.part(rows(y - 1, [(x + 3, x + 7), (x + 3, x + 8), (x + 3, x + 8), (x + 4, x + 8)]), "yellow")
        cv.flat(rows(y, [(x + 5, x + 8), (x + 5, x + 8)]), "water:3")
        cv.dot(x + 6, y, WHITE)
        return
    cv.part(band, BLACK)
    cv.part(limb([(x + 8, y + 5), (x + 9, y - 6)], .8), "orange")
    cv.part(spans(x, y - 2, [12, 14, 14, 14]) - {(x - 1, y + 1), (x, y + 1)}, "yellow")
    for a in (-6, 1):
        cv.flat(rows(y - 1, [(x + a, x + a + 4)] * 2), "water:3")
        cv.dot(x + a, y - 1, WHITE)


@item(HEAD)
def bubble_helm(cv, x, y, d):
    """A glass bowl over the whole head on a brass collar; the glass is mostly rim and gleams, so the face shows."""
    x += 2 if d == "side" else 0
    top, ws = y - 6, [8, 12, 16, 18, 20, 22, 22, 24, 24, 24, 24, 24, 24, 24, 24, 22, 22, 20]
    glass = spans(x, top, ws)
    rim = {q for q in glass if any((q[0] + a, q[1] + b) not in glass for a, b in ((1, 0), (-1, 0), (0, -1)))}
    cv.flat(glass, "ice:3", own="ice")
    cv.flat({q for q in rim if not (q[0] < x and q[1] < y + 4)}, "ice:2", own="ice")
    cv.glass = {q: cv.px[q] for q in glass - rim}      # made see-through in sprites()
    s = 1 if d == "up" else -1
    cv.flat({(x + s * 8, y - 1), (x + s * 7, y - 2), (x + s * 9, y), (x + s * 9, y + 1), (x + s * 6, y - 3), (x + s * 5, y - 3)}, WHITE)
    cv.part(spans(x, y + len(ws) - 7, [20, 22, 20]), GOLD)
    for i in (-8, -3, 2, 7):
        cv.dot(x + i, y + len(ws) - 6, "wood:1")
    if d == "up":
        cv.part(rows(y + len(ws) - 9, [(-2, 1)] * 3, x), "teal")


def hood(cv, x, y, d, r):
    """Hood that frames the face; full from behind."""
    if d == "up":
        return cv.part(spans(x, y - 2, [8, 12, 16, 18, 18, 20, 20, 20, 20, 20, 20, 18, 16, 12]), r)
    if d == "side":
        return cv.part(rows(y - 2, [(-3, 3), (-6, 6), (-8, 7), (-9, 7), (-9, 5), (-9, 2), (-9, 0), (-9, -1), (-9, -2), (-9, -2),
                                    (-8, -2), (-8, -1), (-6, 0)], x), r)
    m = spans(x, y - 2, [8, 12, 16, 18, 20, 20, 20, 20, 20, 20, 20, 18, 16]) - spans(x, y + 2, [14, 16, 16, 16, 18, 18, 18, 18, 18])
    return cv.part(m, r)


@item(HEAD)
def frog_hood(cv, x, y, d):
    r = "grass:0 grass:2 grass:3 grass:3.5 grass:4"
    for a in ((-6, 5) if d != "side" else (1,)):
        cv.part(ell(x + a, y - 3, 2.6, 2.6), r)
    hood(cv, x, y, d, r)
    if d != "up":
        for a in ((-6, 5) if d != "side" else (1,)):
            cv.flat({(x + a + i, y - 3 + j) for i in (0, 1) for j in (0, 1)}, INK)
            cv.dot(x + a, y - 3, WHITE)
            if d == "down":
                cv.flat({(x - 3, y + 1), (x + 2, y + 1)} | spans(x, y + 1, [4]), "grass:1")


@item(HEAD)
def dino_hood(cv, x, y, d):
    r = "jungle:0 jungle:1.5 jungle:2 jungle:2.5 jungle:3"
    if d == "down":
        cv.part(spans(x, y - 5, [2, 4, 6, 6]), "yellow")
    if d == "side":
        for a, b in ((x + 1, y - 3), (x - 5, y - 2), (x - 9, y + 3), (x - 9, y + 8)):
            cv.part(ell(a, b, 2, 2), "yellow")
    hood(cv, x, y, d, r)
    if d == "up":
        for b in (-4, 0, 4, 8):
            cv.part(spans(x, y + b, [2, 4, 4, 2]), "yellow")
    if d == "down":
        cv.flat({(x + a, y + 2) for a in (-6, -3, 2, 5)}, WHITE)


@item(HEAD)
def pumpkin_hat(cv, x, y, d):
    cv.part(limb([(x, y - 5), (x + 1, y - 8)], 1, .8), "forest")
    m = cv.part(spans(x, y - 5, [8, 14, 18, 18, 20, 20, 18, 14]), "orange")
    for a in (-6, 0, 5):
        cv.flat({(x + a, y + j) for j in range(-4, 2)}, "orange:1", clip=m)
    if d == "down":
        cv.flat({(x - 4, y - 2), (x - 3, y - 2), (x - 3, y - 3), (x + 2, y - 2), (x + 3, y - 2), (x + 2, y - 3)} | spans(x, y, [6]) , "wood:0")


@item(HEAD)
def antler_band(cv, x, y, d):
    a = "wood:0 wood:2 wood:3 wood:4 sand:3"
    for s in ((-1, 1) if d != "side" else (1,)):
        bx = x + s * 4 - (s < 0) if d != "side" else x
        cv.part(limb([(bx, y - 1), (bx + s * 3, y - 5), (bx + s * 3, y - 9)], 1, .7) |
                limb([(bx + s * 2, y - 4), (bx + s * 6, y - 6), (bx + s * 6, y - 8)], .8, .7) |
                limb([(bx + s, y - 3), (bx - s, y - 6)], .7), a)
    cv.part(spans(x, y - 1, [10, 14, 16]) - spans(x, y + 1, [12]), "red")


@item(HEAD)
def leaf_hat(cv, x, y, d):
    cv.part(limb([(x, y - 3), (x + 2, y - 7)], .8), "forest")
    m = cv.part(spans(x, y - 4, [6, 12, 16, 18, 20, 20]) | {(x - 11, y + 2), (x - 10, y + 2), (x - 9, y + 2), (x + 9, y + 2), (x + 10, y + 2)}
                | spans(x, y + 2, [4]), "grass")
    v = {(x, y + j) for j in range(-3, 3)} | {(x + s * (2 + k), y - 1 + k // 2 + b) for s in (-1, 1) for k in range(5) for b in (-1,)}
    cv.flat(v, "grass:3.5", clip=m)


@item(HEAD)
def crown_of_shells(cv, x, y, d):
    for a in (-7, 0, 6) if d != "side" else (-6, 1, 6):
        cv.part(spans(x + a, y - 5, [2, 4, 4, 4]), "pink")
        cv.dot(x + a, y - 4, "pink:2")
    for a in (-4, 3):
        cv.part(spans(x + a, y - 3, [2, 2, 2]), "sand")
    m = cv.part(spans(x, y - 1, [16, 16, 16]), GOLD)
    cv.flat({(x + a, y) for a in (-6, -3, 0, 3, 6)}, WHITE, clip=m)


@item(HEAD)
def bow_red(cv, x, y, d):
    a = 4 if d == "down" else -4 if d == "up" else -2
    x += a
    cv.part(rows(y - 4, [(-5, -3), (-6, -2), (-6, -1), (-6, -2), (-5, -3)], x), "red")
    cv.part(rows(y - 4, [(3, 5), (2, 6), (1, 6), (2, 6), (3, 5)], x), "red")
    cv.part(rows(y - 3, [(-1, 1)] * 3, x), "red:0 red:2 red:2.5 red:3 red:3")


@item(HEAD)
def headphones(cv, x, y, d):
    if d == "side":
        cv.part(limb([(x, y - 2), (x, y + 4)], 1), BLACK)
        cv.part(ell(x, y + 5, 3, 3.4), "purple")
        cv.part(ell(x, y + 5, 1.5, 1.6), "teal", sep=False)
        return
    cv.part(spans(x, y - 3, [10, 14, 18, 20]) - spans(x, y - 1, [12, 16]), BLACK)
    for s in (-1, 1):
        cv.part(rows(y + 2, [(0, 2), (-1, 2), (-1, 2), (-1, 2), (-1, 2), (0, 2)] if s > 0 else
                     [(-3, -1), (-3, 0), (-3, 0), (-3, 0), (-3, 0), (-3, -1)], x + s * 9), "purple")


@item(HEAD)
def pirate_bandana(cv, x, y, d):
    if d == "side":
        cv.part(rows(y + 1, [(-10, -7), (-12, -8), (-12, -9), (-11, -10)], x), "red")
    if d == "down":
        cv.part(rows(y + 1, [(8, 10), (8, 11), (9, 11)], x), "red")
    m = cv.part(spans(x, y - 2, [10, 14, 16, 16, 18]), "red")
    cv.flat({(x - 5, y), (x - 1, y - 1), (x + 3, y), (x + 6, y + 1), (x - 3, y + 1), (x + 1, y + 1)}, WHITE, clip=m)
    if d == "up":
        cv.part(rows(y + 2, [(-1, 1), (-2, 2), (-4, -2), (-4, -3)], x) | rows(y + 4, [(2, 4), (3, 4)], x), "red")


@item(HEAD)
def star_tiara(cv, x, y, d):
    s = 5 if d == "side" else 0
    cv.part(spans(x, y - 1, [12, 16, 16]) - spans(x, y + 1, [14]), GOLD)
    if d != "up":
        star(cv, x + s, y - 3, big=True)
        cv.flat({(x + s - 5, y - 1), (x + s + 5, y - 1)} if not s else {(x, y - 1)}, "ice:3", own="ice")


@item(HEAD)
def mushroom_cap(cv, x, y, d):
    cv.part(spans(x, y + 1, [18, 16]), "sand")
    cv.part(spans(x, y - 6, [8, 14, 18, 20, 22, 22, 22, 20]), "red")
    for a, b in ((-7, -2), (-2, -5), (3, -2), (8, -1)):
        cv.flat({(x + a + i, y + b + j) for i in range(3) for j in range(2)} - {(x + a + 2, y + b + 1)}, WHITE, clip=set(cv.px))


@item(HEAD)
def viking_helm(cv, x, y, d):
    h = "sand:0 sand:1 sand:2 sand:3 white:3"
    for s in ((-1, 1) if d != "side" else (1,)):
        bx = x + s * 7 - (s < 0) if d != "side" else x - 1
        cv.part(limb([(bx, y - 1), (bx + s * 4, y - 3), (bx + s * 5, y - 8)], 1.7, .6), h)
    dome(cv, x, y - 1, STEEL, 16, 6)
    cv.part(spans(x, y, [16, 18]), LEATHER)
    cv.flat({(x + a, y + 1) for a in (-7, -3, 2, 6)}, "yellow:2")
    if d == "down":
        cv.part(spans(x, y - 4, [2] * 7), "stone:0 stone:3 stone:4 stone:4 stone:4")


# --- neck ---------------------------------------------------------------------------------------
def wrap(cv, x, y, d, r, stripes=None, tail=True):
    m = rows(y - 1, [(-6, 6), (-7, 7), (-6, 6)], x) if d == "side" else spans(x, y - 1, [14, 16, 14])
    if tail and d == "side":
        t = cv.part(rows(y + 1, [(-9, -5), (-11, -6), (-13, -8), (-13, -10)], x), r)
        m = m | t
    elif tail:
        k = 3 if d == "down" else -6
        t = cv.part(rows(y + 1, [(k, k + 3)] * 6, x), r)
        cv.flat({(x + k + i, y + 7) for i in (0, 2)}, ramp(r)[2], own=r)
        m = m | t
    cv.part(m if not tail else (rows(y - 1, [(-6, 6), (-7, 7), (-6, 6)], x) if d == "side" else spans(x, y - 1, [14, 16, 14])), r)
    for k, s in enumerate(stripes or []):
        n = len(stripes) + 1
        cv.flat({(a, b) for a, b in m if ((a - x + (b - y if b < y + 2 else 0)) // 2 + (b // 2 if b > y + 1 else 0)) % n == k}, s)


@item(NECK)
def red_scarf(cv, x, y, d):
    wrap(cv, x, y, d, "red")


@item(NECK)
def striped_scarf(cv, x, y, d):
    wrap(cv, x, y, d, "teal", ["white:2"])


@item(NECK)
def rainbow_scarf(cv, x, y, d):
    wrap(cv, x, y, d, "red", ["orange:2", "yellow:2", "grass:3", "water:3", "purple:2"])


@item(NECK)
def blue_bandana(cv, x, y, d):
    r = "water"
    if d == "side":
        cv.part(rows(y - 1, [(-6, 7), (-6, 8), (0, 8), (3, 7), (5, 6)], x), r)
        cv.part(rows(y - 1, [(-9, -7), (-9, -7)], x), r)
        cv.flat({(x + 4, y), (x + 6, y + 1), (x + 5, y + 2), (x, y)}, WHITE)
        return
    cv.part(spans(x, y - 1, [14, 14, 12, 8, 4] if d == "down" else [14, 14]), r)
    if d == "down":
        cv.flat({(x - 4, y), (x - 1, y + 1), (x + 3, y), (x + 1, y + 2)}, WHITE)
    else:
        cv.part(rows(y, [(-1, 1), (-3, -1), (-3, -2)], x) | rows(y + 1, [(1, 3), (2, 3)], x), r)


def beads(cv, x, y, d, cols, own, drop=True):
    if d == "side":
        pts = [(-5, -1), (-3, 0), (-1, 0), (1, 1), (3, 1), (5, 2), (7, 1)]
    elif d == "up":
        pts = [(-6, -1), (-4, 0), (-2, 0), (0, 0), (2, 0), (4, 0), (5, -1)]
    else:
        pts = [(-6, -1), (-5, 0), (-3, 1), (-1, 2), (1, 2), (3, 1), (5, 0), (6, -1)]
    for k, (a, b) in enumerate(pts):
        cv.flat({(x + a, y + b)}, cols[k % len(cols)], own=own)
        cv.flat({(x + a - (a > 0), y + b)} if d == "down" else {(x + a + 1, y + b)}, cols[k % len(cols)], own=own)


@item(NECK)
def pearl_necklace(cv, x, y, d):
    beads(cv, x, y, d, ["white:3", "white:1"], PEARL)


@item(NECK)
def flower_lei(cv, x, y, d):
    pts = {"down": [(-6, 0), (-3, 2), (0, 3), (3, 2), (6, 0)], "up": [(-6, 0), (-2, 0), (2, 0), (6, 0)],
           "side": [(-5, 0), (-1, 1), (3, 2), (7, 2)]}[d]
    for k, (a, b) in enumerate(pts):
        flower(cv, x + a - (d != "side" and a > 0), y + b, ("pink:2", "orange:3", "white:3")[k % 3], ("pink", "orange", "white")[k % 3])


@item(NECK)
def bow_tie(cv, x, y, d):
    if d == "up":
        cv.part(spans(x, y - 1, [12]), "purple")
        return
    if d == "side":
        cv.part(rows(y - 1, [(-5, 3)], x), "purple")
        x += 5
    r = "purple"
    cv.part(rows(y - 1, [(-5, -3), (-5, -1), (-5, -2), (-5, -4)], x), r)
    cv.part(rows(y - 1, [(2, 4), (0, 4), (1, 4), (3, 4)], x), r)
    cv.part(rows(y, [(-1, 0), (-1, 0)], x), "yellow")


@item(NECK)
def bell_collar(cv, x, y, d):
    cv.part(rows(y - 1, [(-5, 6), (-5, 7)], x) if d == "side" else spans(x, y - 1, [14, 14]), "red")
    if d != "up":
        k = 6 if d == "side" else 0
        cv.part(spans(x + k, y + 1, [4, 4, 4]), GOLD)
        cv.dot(x + k, y + 3, "wood:0")


def pendant(cv, x, y, d, cord):
    m = {(-6, -1), (-5, 0), (-4, 0), (-3, 1), (-2, 2), (1, 2), (2, 1), (3, 0), (4, 0), (5, -1)}
    if d == "up":
        m = {(a, 0) for a in range(-5, 5)} | {(-6, -1), (5, -1)}
    if d == "side":
        m = {(a, (a + 5) // 4 - 1) for a in range(-5, 6)}
    cv.flat({(x + a, y + b) for a, b in m}, cord, own=LEATHER)


@item(NECK)
def amber_pendant(cv, x, y, d):
    pendant(cv, x, y, d, "wood:1")
    if d != "up":
        k = 6 if d == "side" else 0
        cv.part(spans(x + k, y + 2, [2, 4, 4, 2]), "orange")
        cv.dot(x + k - 1, y + 3, "yellow:3")


@item(NECK)
def star_pendant(cv, x, y, d):
    pendant(cv, x, y, d, "stone:3")
    if d != "up":
        star(cv, x + (6 if d == "side" else 0), y + 3, big=True)


@item(NECK)
def lace_ruff(cv, x, y, d):
    m = rows(y - 1, [(-8, 8), (-9, 9), (-8, 8)], x) if d == "side" else spans(x, y - 1, [18, 20, 18])
    cv.part(m, WHT)
    cv.flat({(a, b) for a, b in m if (a - x) % 3 == 0 and b > y - 1}, "white:0")


@item(NECK)
def shell_choker(cv, x, y, d):
    cv.part(rows(y - 1, [(-5, 6)], x) if d == "side" else spans(x, y - 1, [14]), "teal")
    if d != "up":
        k = 6 if d == "side" else 0
        m = cv.part(spans(x + k, y, [4, 6, 4, 2]), "pink")
        cv.flat({(x + k - 1, y + 1), (x + k + 1, y + 1)}, "pink:1", clip=m)


# --- back ---------------------------------------------------------------------------------------
@item(BACK)
def explorer_pack(cv, x, y, d):
    if d == "side":
        cv.part(rows(y - 3, [(-9, -2), (-9, -2), (-9, -2)], x), "red")
        cv.part(rows(y, [(-8, 0), (-9, 0), (-9, 0), (-9, 0), (-9, 0), (-9, 0), (-9, 0), (-8, 0)], x), LEATHER)
        cv.part(rows(y + 3, [(-9, -5)] * 4, x), "wood:0 wood:2 wood:3 wood:3.5 wood:4")
        return
    w = 14 if d == "up" else 24
    cv.part(spans(x, y - 3, [w, w + 2, w]), "red")
    cv.part(spans(x, y, [w - 2, w, w, w, w, w, w, w - 2]), LEATHER)
    if d == "up":
        cv.part(spans(x, y + 3, [8, 8, 8, 8]), "wood:0 wood:2 wood:3 wood:3.5 wood:4")
        cv.flat(spans(x, y + 4, [2]), "yellow:2")
        cv.flat({(x + a, y + b) for a in (-5, 4) for b in range(-3, 3)}, "wood:0")


def cape(cv, x, y, d, r, hem=None, short=0):
    if d == "side":
        m = rows(y - 1, [(-3, 5), (-5, 3), (-6, 1), (-7, 0), (-8, 0), (-9, -1), (-10, -1), (-11, -2), (-12, -2), (-12, -3)][:10 - short], x)
    elif d == "down":
        m = spans(x, y - 3, [20, 22, 22, 22, 22, 24, 24, 26, 28, 28, 28, 28, 28][:13 - short])
    else:
        m = spans(x, y - 1, [12, 14, 16, 18, 18, 20, 20, 20, 20, 20, 18][:11 - short])
    cv.part(m, r)
    if d == "up":
        for a in (-4, 3):
            cv.flat({(x + a, y + j) for j in range(3, 9 - short)}, ramp(r)[1], clip=m)
    if hem:
        yb = max(q[1] for q in m)
        cv.flat({q for q in m if (q[0], q[1] + 2) not in m and q[1] >= yb - 1}, hem)
    return m


@item(BACK)
def red_cape(cv, x, y, d):
    cape(cv, x, y, d, "red")
    if d == "up":
        cv.part(spans(x, y - 1, [14]), GOLD)


@item(BACK)
def leaf_cape(cv, x, y, d):
    m = cape(cv, x, y, d, "grass:0 grass:1 grass:2 grass:2.5 grass:3", short=1)
    yb = max(q[1] for q in m)
    low = sorted(q[0] for q in m if q[1] == yb)
    cv.part({(a, yb + 1) for a in low if a % 4 < 2}, "grass:0 grass:1 grass:2 grass:2.5 grass:3", sep=False)
    cv.flat({(a, b) for a, b in m if (a + (b // 3 % 2) * 2) % 4 == 0 and b % 3 == 0}, "grass:3.5")


@item(BACK)
def fleece_poncho(cv, x, y, d):
    """Raw fleece with two woven bands. From the front the body hides all but the shoulders and the hanging corners, so those are wide."""
    r = "wood:1 sand:1.4 sand:2.2 sand:3 white:3"
    if d == "side":
        m = cv.part(rows(y - 2, [(-3, 6), (-4, 7), (-5, 8), (-6, 8), (-7, 8), (-8, 8), (-8, 8), (-7, 7)], x), r)
    else:
        m = cv.part(spans(x, y - 2, [14, 16, 18, 20, 22, 23, 23, 21]) if d == "up" else spans(x, y - 3, [20, 22, 22, 24, 25, 26, 27, 28, 29, 30, 30, 28]), r)
    y1 = max(q[1] for q in m)
    band = y + 5 if d == "down" else y + 1
    cv.flat({q for q in m if q[1] == band and q[0] % 2}, "orange:2")
    cv.flat({q for q in m if q[1] == band + 1}, "teal:2")
    cv.flat({q for q in m if q[1] == y1 and q[0] % 2}, "sand:1")
    if d != "down":                                              # rolled collar, soft where it meets the drape
        cv.part(rows(y - 3, [(-4, 6)], x) if d == "side" else spans(x, y - 3, [14]), r)
        cv.flat({(x + i, y - 2) for i in (range(-3, 6) if d == "side" else range(-6, 6))}, "sand:1.6", clip=m)


@item(BACK)
def star_cloak(cv, x, y, d):
    m = cape(cv, x, y, d, "ink:0 purple:0 purple:0.6 purple:1 purple:1.5", hem="yellow:2")
    pts = {"up": [(-5, 2), (3, 1), (-1, 5), (6, 5), (-6, 7)], "down": [(-12, 5), (11, 4), (-11, 8), (12, 7)], "side": [(-5, 3), (-8, 6)]}[d]
    cv.flat({(x + a, y + b) for a, b in pts}, "yellow:3", clip=m)


@item(BACK)
def royal_cloak(cv, x, y, d):
    m = cape(cv, x, y, d, "purple", hem="white:3")
    yb = max(q[1] for q in m)
    cv.flat({(a, b) for a, b in m if b == yb and a % 3 == 0}, INK)
    if d == "up":
        cv.part(spans(x, y - 1, [16, 18, 14]), WHT)
        cv.flat({(x - 5, y), (x - 1, y + 1), (x + 3, y), (x + 6, y)}, INK)


def wings(cv, x, y, d, up, low, r, r2, dots=None):
    """Mirrored upper and lower wing masks given for the right side, relative to the spine."""
    sides = (1, -1) if d != "side" else (-1,)
    for s in sides:
        f = lambda m: {(x + a if s > 0 else x - 1 - a, y + b) for a, b in m}  # noqa: E731
        cv.part(f(low), r2)
        cv.part(f(up), r)
        if dots:
            cv.flat(f(dots), "white:3", clip=set(cv.px))


@item(BACK)
def butterfly_wings(cv, x, y, d):
    off = 0 if d == "side" else 3 if d == "down" else 0
    up = rows(-7, [(8, 12), (6, 13), (4, 14), (3, 14), (1, 14), (0, 13), (0, 12), (0, 10)], off)
    low = rows(0, [(0, 9), (0, 10), (1, 10), (2, 10), (4, 9), (6, 8)], off)
    if d == "side":
        up = {(int(a * .8), b) for a, b in up}
        low = {(int(a * .8), b) for a, b in low}
    wings(cv, x, y, d, up, low, "orange", "purple", {(12 + off, -5), (13 + off, -4), (10 + off, 2), (9 + off, 3)})


@item(BACK)
def tiny_wings(cv, x, y, d):
    off = 5 if d == "down" else 0
    up = rows(-4, [(5, 7), (3, 8), (1, 8), (0, 7), (0, 6), (0, 4)], off)
    wings(cv, x, y, d, up, rows(1, [(0, 4), (1, 3)], off), WHT, WHT)
    for s in ((1, -1) if d != "side" else (-1,)):
        cv.flat({(x + (a if s > 0 else -1 - a), y + b) for a, b in ((6 + off, -2), (5 + off, -1), (4 + off, 0))}, "white:0")


@item(BACK)
def turtle_shell(cv, x, y, d):
    if d == "side":
        m = cv.part(rows(y - 2, [(-3, 0), (-6, 1), (-8, 1), (-9, 1), (-10, 1), (-10, 1), (-10, 1), (-9, 1), (-8, 0), (-6, -1)], x), "grass:0 grass:1 grass:2 grass:2.5 grass:3")
        cv.flat({(x - 6, y + j) for j in range(-1, 7)} | {(x - 9 + i, y + 2) for i in range(9)}, "grass:0.6", clip=m)
        return
    if d == "down":
        cv.part(spans(x, y - 4, [16, 20, 24, 26, 26, 26, 26, 26, 26, 24, 22, 18]), "sand:0 sand:1 sand:2 sand:2.5 sand:3")
        return
    cv.part(spans(x, y - 2, [8, 14, 16, 18, 18, 18, 18, 18, 16, 14, 8]), "sand:0 sand:1 sand:2 sand:2.5 sand:3")
    m = cv.part(spans(x, y - 1, [8, 12, 14, 16, 16, 16, 14, 12, 8]), "grass:0 grass:1 grass:2 grass:2.5 grass:3")
    hexa = spans(x, y + 1, [4, 6, 8, 6, 4])
    cv.flat((hexa - spans(x, y + 2, [4, 6, 4])) | {(x - 7 + i, y + 3) for i in range(14)} - spans(x, y + 2, [6, 8, 6])
            | {(x - 3, y), (x + 2, y), (x - 3, y + 6), (x + 2, y + 6), (x - 4, y - 1), (x + 3, y - 1), (x - 4, y + 7), (x + 3, y + 7)}, "grass:0.6", clip=m)


@item(BACK)
def picnic_basket(cv, x, y, d):
    if d == "side":
        cv.part(limb([(x - 8, y), (x - 5, y - 4), (x - 1, y)], .7), LEATHER)
        cx, w = x - 5, 10
    else:
        w = 16 if d == "up" else 26
        cx = x
        cv.part(limb([(x - w // 2 + 2, y), (x - 3, y - 4), (x + 2, y - 4), (x + w // 2 - 3, y)], .7), LEATHER)
    m = cv.part(spans(cx, y + 1, [w, w, w, w, w - 2, w - 2]), "wood:0 wood:2 wood:3 wood:3.5 wood:4")
    cv.flat({(a, b) for a, b in m if (a // 2 + b) % 2 == 0 and b > y + 2}, "wood:2.5")
    k = cv.part(spans(cx, y - 1, [w - 2, w, w]) | {(cx - 3 + i, y + 2) for i in range(6)}, "red")
    cv.flat({(a, b) for a, b in k if (a + b) % 2 == 0}, "white:2")


@item(BACK)
def balloon(cv, x, y, d):
    bx = x + {"down": 9, "up": -9, "side": -7}[d]
    cv.thin({(bx, y - 13 + j) for j in range(12)}, "white:2")
    cv.thin({(bx + (1 if bx < x else -1) * i, y - 2 + i // 3) for i in range(6)}, "white:2")
    cv.part(ell(bx, y - 19, 5.2, 6), "red")
    cv.flat({(bx - 2, y - 22), (bx - 3, y - 21), (bx - 3, y - 20)}, WHITE)
    cv.part(spans(bx + 1, y - 13, [2]), "red")


@item(BACK)
def surfboard(cv, x, y, d):
    r = "teal"
    if d == "side":
        m = limb([(x - 2, y - 14), (x - 5, y - 4), (x - 7, y + 9)], 1.3, 1.5)
    else:
        b = [2, 4, 6, 8, 8, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 8, 8, 6, 4]
        m = spans(x + (5 if d == "down" else 0), y - (25 if d == "down" else 13), b)
    m = cv.part(m, r)
    k = x + (5 if d == "down" else 0)
    if d != "side":
        cv.flat({(k - 1, y + j) for j in range(-13, 10)} | {(k, y + j) for j in range(-13, 10)}, "white:2", clip=m)
        if d == "down":
            cv.flat({(k + i, y + j) for i in (-1, 0) for j in range(-25, -12)}, "white:2", clip=m)
        cv.flat({(a, b) for a, b in m if b in (y - 6, y - 5, y + 4, y - 20)}, "orange:2")
    else:
        cv.flat({(a, b) for a, b in m if b in (y - 7, y - 6, y + 3)}, "orange:2")


@item(BACK)
def guitar_back(cv, x, y, d):
    s = {"up": -1, "down": 1, "side": -1}[d]
    if d == "side":
        cv.part(limb([(x - 4, y), (x + 1, y - 11)], .9), "wood:0 wood:0.5 wood:1 wood:1.5 wood:2")
        cv.part(ell(x - 5, y + 4, 3.2, 5), "wood:0 wood:2 wood:3 wood:3.5 wood:4")
        return
    e = 3 if d == "down" else 0
    cv.part(limb([(x, y + 1), (x + s * (8 + e), y - 9 - e)], 1.1), "wood:0 wood:0.5 wood:1 wood:1.5 wood:2")
    cv.part(limb([(x + s * (8 + e), y - 9 - e), (x + s * (10 + e), y - 12 - e)], 1.6), LEATHER)
    b = cv.part(ell(x - s * 4 - .5, y + 5, 5.4, 4.8) | ell(x - s * .5 - .5, y + 1, 4, 3.8), "wood:0 wood:2 wood:3 wood:3.5 wood:4")
    cv.flat(ell(x - s * 2.5 - .5, y + 3, 1.6, 1.6), "wood:0", clip=b)
    cv.flat({(x - s * 5 - i, y + 7 - i) for i in (-1, 0, 1)}, "wood:1", clip=b)


ALL = {**HEAD, **NECK, **BACK}


def sprites():
    """key -> (image, ox, oy)"""
    out = {}
    for name, fn in ALL.items():
        for d in ("down", "up", "side"):
            cv = Canvas(96)
            fn(cv, 48, 48, d)
            cv.finish()
            for q, v in getattr(cv, "glass", {}).items():
                if cv.px[q] == v:
                    cv.px[q] = (*v[:3], 52)
            x0, y0, x1, y1 = bbox(cv.px)
            out[f"{name}_{d}"] = (cv.image().crop((x0, y0, x1 + 1, y1 + 1)), 48 - x0, 48 - y0)
    return out
