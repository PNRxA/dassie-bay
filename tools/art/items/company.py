"""Somewhere to sleep for each companion, one tile each, made by the neighbour whose letter comes with it; and the fourth verse."""
from furniture import pic
from px import Px

@pic
def baby_raptor_bed():
    """Tilly: a turnip crate full of straw, with a door in the front. It opens."""
    p = Px(16, 16).ell(7.5, 5.6, 6.4, 3.4, "yellow", 1, 2)
    p.dots([(2, 3), (4, 1), (6, 2), (9, 1), (11, 2), (13, 3), (14, 5), (1, 5)], "yellow", 2).dots([(4, 4), (7, 3), (10, 4), (12, 5), (5, 6), (3, 5)], "yellow", 3)
    p.dots([(6, 5), (9, 4), (8, 6), (11, 6)], "wood", 3).outline()
    b = Px(16, 16).rect(1, 7, 14, 8, "wood", 2).rect(1, 7, 14, 1, "wood", 4).rect(1, 10, 14, 1, "wood", 1).rect(1, 14, 14, 1, "wood", 1).rect(1, 8, 1, 7, "wood", 3).rect(14, 8, 1, 7, "wood", 1)
    p.blit(b.outline())
    d = Px(16, 16).rect(5, 9, 6, 6, "jungle", 2).rect(6, 8, 4, 1, "jungle", 3).rect(5, 9, 1, 6, "jungle", 3).rect(10, 9, 1, 6, "jungle", 1).outline()
    return p.blit(d).dot(9, 11, "yellow", 3).dots([(7, 10), (7, 13)], "jungle", 1)


@pic
def baby_trike_bed():
    """Ankie: built to be butted, with a frill for a headboard. There are already three dents in it."""
    p = Px(16, 16)
    for y, w in ((0, 3), (1, 6), (2, 7), (3, 8), (4, 8), (5, 8), (6, 8), (7, 7)):
        for x in range(8 - w, 8 + w):
            rim = abs(x - 7.5) > w - 2 or y < 2
            p.dot(x, y + 1, "orange" if rim else "wood", (3 if x < 8 else 2) if rim else 3 if x < 6 else 2)
    p.outline().dots([(4, 5), (5, 6), (10, 4), (9, 7)], "wood", 1).dots([(1, 4), (14, 4), (4, 2), (11, 2)], "orange", 1)
    q = Px(16, 16).ell(7.5, 9.6, 6.6, 2.6, "water", 1, 3).outline()
    p.blit(q).dots([(4, 9), (5, 9), (9, 9), (10, 9), (7, 11), (8, 11)], "ice", 3)
    f = Px(16, 16).rect(1, 12, 14, 3, "wood", 2).rect(1, 12, 14, 1, "wood", 4).rect(1, 14, 14, 1, "wood", 1).rect(1, 10, 2, 5, "wood", 3).rect(13, 10, 2, 5, "wood", 2).outline()
    return p.blit(f).dots([(5, 13), (10, 13), (11, 14)], "wood", 1)


@pic
def baby_ptero_bed():
    """Pterry: a sling of mailbag between two posts, regulation height, and a peg for the sock."""
    p = Px(16, 16)
    for x in (1, 13):
        p.rect(x, 2, 2, 13, "wood", 2).rect(x, 2, 1, 13, "wood", 3).dot(x, 1, "yellow", 3).dot(x + 1, 1, "yellow", 2)
    p.rect(0, 14, 4, 1, "wood", 1).rect(12, 14, 4, 1, "wood", 1).outline()
    p.line(3, 3, 12, 3, "sand", 1)
    s = Px(16, 16)
    for x in range(2, 14):
        d = round(3.4 * (1 - ((x - 7.5) / 6.2) ** 2))
        s.line(x, 7, x, 8 + d, "water", 2).dot(x, 7, "water", 3).dot(x, 8 + d, "water", 1)
    s.outline()
    s.ell(7.5, 7.2, 4.6, 1.5, "white", 1, 3)
    p.blit(s)
    return p.blit(Px(16, 16).s("333\nwww\n333\n.33\n.332", "red", 8, 3).outline())


@pic
def seal_pup_bed():
    """Coralie: a fish tub with a clean net in it. It smells of nothing at all. She checked."""
    p = Px(16, 16).ell(7.5, 6.6, 6.6, 3.2, "stone", flat=2).outline()
    p.ell(7.5, 6.8, 5.6, 2.4, "ink", flat=1)
    p.blit(Px(16, 16).ell(7.5, 5.6, 5, 2.4, "teal", 1, 3).outline())
    p.dots([(4, 5), (6, 5), (8, 5), (10, 5), (5, 6), (7, 6), (9, 6), (11, 6), (7, 4), (9, 4)], "teal", 3)
    b = Px(16, 16)
    for y, w in ((7, 7), (8, 7), (9, 7), (10, 7), (11, 6), (12, 6), (13, 6), (14, 5)):
        for x in range(8 - w, 8 + w):
            if y > 8 or abs(x - 7.5) > 5.2 - (y == 8) * 1.4:
                b.dot(x, y, "stone", 1 if x > 11 else 3 if 3 <= x < 5 else 2)
    b.outline()
    p.blit(b)
    for x in range(2, 14):
        p.dot(x, 11, "sand", 3 if x % 3 else 1)
    return p.blit(Px(16, 16).s(".33.\n3223\n3223\n.33.", "orange", 9, 10).outline()).dots([(10, 11), (11, 12)], "white", 3)


@pic
def snow_pup_bed():
    """Flop: a bed of ice, third place, with the ribbon on."""
    p = Px(16, 16).ell(7.5, 6.8, 6.4, 3.6, "white", 1, 3).outline(("ice", 0)).dots([(5, 5), (9, 6), (11, 7), (6, 7)], "ice", 2)
    b = Px(16, 16)
    for x, y, w in ((1, 9, 5), (6, 9, 5), (11, 9, 4), (1, 12, 3), (4, 12, 5), (9, 12, 4), (13, 12, 2)):
        b.rect(x, y, w, 3, "ice", 2).rect(x, y, w, 1, "ice", 3).rect(x + w - 1, y, 1, 3, "ice", 1).rect(x, y + 2, w, 1, "ice", 1)
    b.outline()
    p.blit(b)
    r = Px(16, 16).s("3.2\n3.2\n.3.", "red", 7, 8).ell(8, 12.2, 1.8, 1.8, "orange", 2, 3).outline()
    return p.blit(r).dot(7, 11, "yellow", 3)


@pic
def hyrax_pup_bed():
    """Granny: every stitch of it knitted, and nobody has ever been in it."""
    p = Px(16, 16).ell(7.5, 6.4, 6.8, 5, "yellow", 1, 3).outline()
    p.ell(7.5, 7, 4.8, 3.2, "orange", flat=1).ell(7.5, 7.6, 4.4, 2.6, "red", 2, 3)
    p.dots([(5, 7), (7, 8), (9, 7), (6, 9), (8, 6), (10, 8)], "white", 2)
    b = Px(16, 16)
    rows = ((8, 7, 6), (9, 7, 5), (10, 7, 4), (11, 7, 0), (12, 7, 0), (13, 6, 0), (14, 5, 0))
    for y, w, gap in rows:
        for x in range(8 - w, 8 + w):
            if abs(x - 7.5) > gap:
                band = "yellow" if y < 11 else "teal" if y == 12 else "yellow"
                b.dot(x, y, band, 3 if (x + y) % 2 else 2 if x < 11 else 1)
    p.blit(b.outline())
    for x, y in ((2, 4), (4, 2), (7, 1), (10, 2), (12, 3), (13, 5)):       # ribs of the knitting
        p.dot(x, y, "yellow", 1)
    return p


@pic
def ember_newt_bed():
    """Moss: stones out of the spring, still warm, and moss to lie on."""
    fr = []
    for k in range(4):
        p = Px(16, 16).ell(7.5, 9, 7, 5.4, "stone", 1, 3)
        for x, y in ((1, 7), (4, 4), (7, 3), (11, 4), (14, 7), (1, 11), (4, 13), (4, 14), (8, 14), (8, 13), (11, 13), (11, 14), (14, 11), (2, 10), (13, 10)):
            p.dot(x, y, "stone", 0)         # where one stone stops and the next begins
        p.outline()
        p.ell(7.5, 8.2, 5, 3.4, "red", flat=1).ell(7.5, 8.2, 4.6, 3, "orange", flat=1 if k % 2 else 2)
        p.dots([((3, 8), (12, 8), (4, 6), (11, 6))[k], ((8, 5), (5, 6), (10, 6), (7, 5))[k]], "yellow", 3)
        p.ell(7.5, 8.8, 4, 2.3, "grass", 2, 4).dots([(5, 9), (9, 8), (7, 10)], "grass", 1).dots([(6, 8), (9, 10)], "yellow", 3)
        fr.append(p)
    return fr, 3


@pic
def star_sprite_bed():
    """Selkie: a piece of the moon that the tide had finished with."""
    fr = []
    for k in range(4):
        m = Px(16, 16)
        for y in range(16):
            for x in range(16):
                if (x - 7.5) ** 2 + (y - 7.6) ** 2 <= 57 and (x - 7.5) ** 2 + (y - 3.4) ** 2 > 36 and y > 2:
                    m.dot(x, y, "yellow", 3 if y < 9 or x < 7 and y < 13 else 2)
        m.outline(("wood", 1)).dots([(3, 11), (4, 12), (11, 12), (7, 13), (8, 13)], "yellow", 1)
        p = Px(16, 16).ell(7.5, 8.6, 4.8, 2.6, "purple", 1, 3).outline().dots([(5, 8), (8, 7), (10, 9)], "white", 3)
        p.blit(m)
        for i, (x, y) in enumerate(((7, 1), (11, 3), (4, 3), (9, 4))):
            t = (i + k) % 4
            if t < 3:
                p.dot(x, y, "white" if t else "yellow", 3)
            if not t:
                p.dots([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "yellow", 2)
        fr.append(p)
    return fr, 3


@pic
def verse_on_the_wall():
    """A rubbing of the grotto wall: three old lines, a new one, and room."""
    p = Px(32, 22).rect(1, 1, 30, 20, "wood", 2).rect(1, 1, 30, 1, "wood", 4).rect(1, 1, 1, 20, "wood", 3).rect(30, 2, 1, 19, "wood", 1).rect(1, 20, 30, 1, "wood", 1).outline()
    q = Px(32, 22).rect(3, 3, 26, 16, "ink", 0).rect(4, 4, 25, 15, "ink", 1)
    q.dots([(5, 6), (26, 6), (25, 17), (6, 17), (17, 17), (9, 18), (27, 12), (24, 17)], "ink", 2)
    for y, words, ramp, tone in ((5, (3, 5, 2, 6), "stone", 3), (8, (5, 2, 4, 5), "stone", 3), (11, (4, 4, 3, 5), "stone", 3), (14, (4, 2, 5, 5), "yellow", 3)):
        x = 6
        for n in words:
            q.rect(x, y, n, 1, ramp, tone)
            q.dots([(x + i, y - 1 if (i + n) % 3 == 0 else y + 1) for i in range(n) if (i + n + y) % 2 == 0], ramp, tone - 1)
            x += n + 1
    p.blit(q)
    return p
