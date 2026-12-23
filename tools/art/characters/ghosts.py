"""The ghosts of the spooky kopje: Stig under a bedsheet, which he fills, and the third one, which nobody has asked about."""
from kit import INK, Canvas, limb, rows, spans

W, H = 40, 44
SHEET = "ink:2 white:0 white:1 white:2 white:3"
TASH = "ink:1 stone:1 stone:2 stone:3 stone:4"
THIN = "purple:1 purple:3 white:1.5 white:3 white:3"


def holes(cv, eyes, y, tall=3):
    for x in eyes:
        cv.flat({(x + i, y + j) for i in (0, 1, 2) for j in range(tall)} - {(x, y), (x + 2, y)}, INK)


def stig(view, f):
    """The sheet stands off on his plates, and it stops a good way above his feet."""
    cv = Canvas(W, H)
    bob = f % 2
    y = 9 + bob
    lift = (0, 1, 0, 0)[f], (0, 0, 0, 1)[f]
    for x, up in ((11, lift[0]), (23, lift[1])):
        cv.part(rows(37 - up, [(x, x + 5), (x, x + 5), (x - 1, x + 6), (x - 1, x + 6)]), "teal")
    if view == "side":
        cv.part(limb([(9, 33), (4, 34), (2, 30)], 2.4, 1), "teal")
        points = ((8, 5), (15, 0), (22, 3))
        shape = [(26, 31), (24, 33), (13, 34), (10, 35), (8, 35), (7, 36), (6, 36), (6, 36), (5, 35), (5, 34), (4, 33), (4, 33), (4, 33), (3, 33), (3, 33), (3, 33), (3, 34), (2, 34), (2, 34), (2, 34), (2, 34), (1, 35)]
    else:
        points = ((9, 5), (15, 1), (24, 1), (30, 5))
        shape = [(16, 23), (13, 26), (11, 28), (9, 30), (8, 31), (8, 31), (7, 32), (7, 32), (6, 33), (6, 33), (5, 34), (5, 34), (5, 34), (4, 35), (4, 35), (4, 35), (4, 35), (3, 36), (3, 36), (3, 36), (3, 36), (2, 37)]
    body = rows(y + 5, shape)
    for x, dy in points:
        body |= {(a, b) for b in range(y + dy, y + 14) for a in range(int(x - (b - y - dy) * .55 - .5), int(x + (b - y - dy) * .55 + 1.5))}
    for b in range(y + 6, y + 27):                                                      # pulled straight between the plates
        r = [a for a, c in body if c == b]
        body |= {(a, b) for a in range(min(r), max(r) + 1)}
    hem = max(q[1] for q in body)
    sway = (0, 1, 2, 1)[f]
    body |= {(a, hem + 1) for a in range(3, 37) if (a, hem) in body and (a + sway) % 6 < 4} | {(a, hem + 2) for a in range(3, 37) if (a, hem) in body and (a + sway) % 6 in (1, 2)}
    cv.part(body, SHEET)
    for x in ((9, 16, 24, 30) if view != "side" else (8, 15, 26)):                       # folds
        cv.flat({(x, b) for b in range(y + 17, hem + 1)} & body, "white:1" if x < 20 else "white:0")
    if view != "side":                                                                  # a neat patch: he would not go out in a torn one
        cv.flat(rows(y + 22, [(27, 30)] * 4) & body, "orange:3")
        cv.flat({(26, y + 22), (31, y + 23), (26, y + 24), (31, y + 25), (28, y + 21), (29, y + 26)} & body, "orange:1")
    if view == "down":
        holes(cv, (13, 24), y + 12, 4)
        cv.part(spans(20, y + 17, [8, 14, 18]) - spans(20, y + 19, [4]) | rows(y + 20, [(11, 13), (11, 12)]) | rows(y + 20, [(26, 28), (27, 28)]), TASH)   # the moustache would not go under
    elif view == "side":
        holes(cv, (28,), y + 12, 4)
        cv.part(rows(y + 17, [(30, 35), (28, 37), (27, 36), (26, 30), (26, 28)]), TASH)
    return cv.finish().image()


def third(view, f, wave=False):
    """Narrow, a hand's width off the ground, and you can very nearly see the stones through it."""
    cv = Canvas(W, H)
    y = 12 + (0, 1, 2, 1)[f]
    lean = (0, 1, 0, -1)[f]
    shape = [6, 10, 12, 14, 14, 14, 14, 14, 14, 14, 14, 16, 16, 16, 16, 16, 16, 14, 14]
    body = spans(20, y, shape)
    end = y + len(shape)
    for j, m in enumerate(((0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13), (0, 1, 4, 5, 9, 10, 13), (0, 5, 9))):   # the hem trails off into three points
        body |= {(13 + a + lean * (j + 1) // 2, end + j) for a in m}
    arms = (((26, y + 11), (31, y + 5 - 2 * (f % 2)), (30 + 3 * (f % 2), y - (f % 2))) if wave else ((26, y + 11), (30, y + 12 + f % 2), (31, y + 15 + f % 2)),
            ((13, y + 11), (9, y + 12 + f % 2), (8, y + 15 + f % 2)))
    if view == "side":
        arms = arms[:1] if wave else (((21, y + 11), (26, y + 13), (29, y + 12 + f % 2)),)
    for a in arms:
        body |= limb(list(a), 2.2, 1.6)
    cv.part(body, THIN, hi=-.55)
    cv.flat({(16, b) for b in range(y + 14, end)} | {(23, b) for b in range(y + 13, end + 1)}, "purple:3")
    if view == "down":
        holes(cv, (15, 22), y + 6)
        cv.flat({(19, y + 10), (20, y + 10)} | ({(19, y + 11), (20, y + 11)} if wave else set()), "purple:0")
        cv.flat({(14, y + 9), (25, y + 9)}, "pink:3")
    elif view == "side":
        holes(cv, (23,), y + 6)
        cv.flat({(26, y + 10)}, "purple:0")
        cv.flat({(21, y + 9)}, "pink:3")
    im = cv.finish().image()
    px = im.load()
    for b in range(end - 5, H):                                                          # it thins out towards the ground
        for a in range(W):
            if px[a, b][3]:
                px[a, b] = (*px[a, b][:3], max(70, 255 - (b - end + 6) * 24))
    return im


def table():
    """key -> (frames, ox, oy, fps)"""
    o = {}
    for v in ("down", "up", "side"):
        o[f"ghost_stig_{v}"] = ([stig(v, f) for f in range(4)], 20, 40, 5)
        o[f"ghost_third_{v}"] = ([third(v, f) for f in range(4)], 20, 40, 4)
    o["ghost_third_wave"] = ([third("down", f, True) for f in range(4)], 20, 40, 5)
    return o


if __name__ == "__main__":
    import sys
    from sheets import contact
    ims = [im for fr, *_ in table().values() for im in fr]
    contact(ims, 8, 4, 2, ("purple", 0)).save(sys.argv[1])
