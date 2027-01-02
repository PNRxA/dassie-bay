"""Sir Privet's portrait: the helmet of a hedge, its visor, and the wren who rents the left shoulder. The whole of him is an object, `sir_privet`."""
import pathlib
import sys

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "world"))
from lib import Cv, c, col, mix  # noqa: E402
from understory import clipped  # noqa: E402

G = [col(v) for v in ("jungle0", "jungle1", "jungle2", "grass2", "grass3")]
MOODS = ("neutral", "happy", "sad")


def flower(t, x, y, petal="white3", big=True):
    p = [(-1, 0), (1, 0), (0, -1), (0, 1)] + ([(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, 1), (1, -1), (-1, 1)] if big else [])
    t.pts([(x + a, y + b) for a, b in p], petal)
    t.pts([(x + 1, y + 1), (x, y + 2)] if big else [], "white0" if petal == "white3" else "pink1")
    t.px(x, y, "yellow2")


def sprig(t, pts, tones=G, droop=0):
    b = Cv(48, 48)
    b.curve(pts, tones[1])
    (x0, y0), (x1, y1), (x2, y2) = pts
    for i, q in enumerate((.35, .55, .75, .95)):
        x = (1 - q) ** 2 * x0 + 2 * q * (1 - q) * x1 + q * q * x2; y = (1 - q) ** 2 * y0 + 2 * q * (1 - q) * y1 + q * q * y2
        b.ell(round(x), round(y) - 1 + droop, 2.6, 1.8, tones[4]); b.ell(round(x) + 1, round(y) + 1 + droop, 2, 1.4, tones[2])
    b.outline(); t.blit(b, 0, 0)


def bust(mood):
    t = Cv(48, 48)
    d = 3 if mood == "sad" else 0
    sprig(t, [(25, 10), (30, 0 + d), (41, 4 + d * 2)], droop=d // 2)
    sprig(t, [(23, 10), (18, 1 + d), (9, 3 + d * 2)], droop=d // 2)
    clipped(t, t.m_poly([(6, 47), (8, 39), (40, 39), (42, 47)]) | t.m_rect(6, 42, 37, 5), "bust", G)
    for x, k in ((6, 0), (41, 1)):
        clipped(t, t.m_ell(x, 43, 8, 7) & t.m_rect(1, 30, 46, 17), f"p{k}", G)
    helm = t.m_poly([(10, 14), (17, 7), (32, 7), (39, 14), (39, 32), (31, 40), (24.5, 43), (18, 40), (10, 32)])
    clipped(t, helm, "helmet", G)
    dark_ = mix(G[0], c("ink", 0), .6)
    t.rect(12, 18, 25, 10, dark_); t.rect(11, 16, 27, 2, G[4]); t.rect(11, 28, 27, 1, G[1]); t.rect(12, 18, 25, 1, mix(dark_, c("ink", 0), .5))
    t.rect(22, 8, 4, 34, G[3]); t.rect(22, 8, 1, 34, G[4]); t.rect(25, 8, 1, 34, G[1])
    for x in (13, 28):
        if mood == "happy":                                     # two arcs of light
            t.pts([(x, 24), (x + 1, 22), (x + 2, 21), (x + 3, 21), (x + 4, 21), (x + 5, 22), (x + 6, 24), (x, 23), (x + 6, 23), (x + 1, 23), (x + 5, 23), (x + 2, 22), (x + 4, 22), (x + 3, 22)], "yellow2")
            t.pts([(x + 2, 21), (x + 3, 21), (x + 4, 21)], "yellow3")
        else:
            low = mood == "sad"
            t.rect(x + 1, 20 + low, 6, 6 - low, "yellow1"); t.rect(x + 1, 20 + low, 5, 5 - low, "yellow2"); t.rect(x + 2, 21 + low, 2, 2, "yellow3")
            if low:                                             # the visor hangs on the outer side
                for i in range(7):
                    j = i if x < 20 else 6 - i
                    t.rect(x + 1 + i, 19, 1, max(1, 4 - round(j * .6)), dark_)
    for x in (14, 18, 29, 33):
        for y in (32, 35):
            if helm[y, x]:
                t.px(x, y, G[0]); t.px(x + 1, y, G[0])
    n = Cv(48, 48)                                              # the nest
    n.rect(0, 39, 16, 5, "wood2"); n.rect(1, 44, 14, 1, "wood1"); n.pts([(1, 39), (4, 38), (7, 39), (11, 38), (14, 39), (3, 41), (9, 41), (13, 42)], "wood3"); n.pts([(2, 43), (6, 42), (11, 43), (14, 41)], "wood1")
    y = 34 if mood != "sad" else 36
    n.ell(7, y, 5, 4.4, "brown2"); n.ell(6.4, y + 2, 3.2, 2, "sand2"); n.rect(2, y - 3, 3, 1, "brown3"); n.rect(9, y - 2, 2, 2, "ink0"); n.px(9, y - 2, "white3"); n.rect(12, y, 2, 1, "yellow1")
    n.rect(7, y - 3, 5, 1, "sand2"); n.line(3, y, 1, y - 6, "brown1")
    if mood == "happy":
        n.rect(12, y - 1, 2, 1, "yellow1"); n.px(12, y + 1, "yellow1"); n.px(12, y, "red1")
    n.rect(0, 39, 16, 2, "wood2"); n.pts([(1, 39), (5, 39), (10, 39), (14, 39)], "wood3")
    n.outline(); t.blit(n, 0, 0)
    if mood == "happy":                                         # he can't help it
        for x, yy, p, b in ((33, 11, "pink3", True), (17, 11, "white3", False), (37, 41, "white3", True), (35, 31, "white3", False), (29, 37, "pink3", False)):
            flower(t, x, yy, p, b)
        t.px(17, 2, "yellow3"); t.px(44, 12, "yellow3")
    elif mood == "neutral":
        flower(t, 34, 11, "pink3", False); flower(t, 38, 42, "white3", False)
    else:
        for x, yy in ((37, 36), (43, 24)):                      # a leaf comes off
            t.pts([(x, yy), (x + 1, yy), (x + 2, yy + 1), (x + 1, yy + 1)], "yellow1")
    return t.img()


def portrait():
    return [bust(m) for m in MOODS]


if __name__ == "__main__":
    from PIL import Image
    o = Image.new("RGBA", (48 * 3, 48), (236, 206, 155, 255))
    for i, im in enumerate(portrait()):
        o.alpha_composite(im, (i * 48, 0))
    o.resize((48 * 3 * 8, 48 * 8), 0).save(sys.argv[1])
