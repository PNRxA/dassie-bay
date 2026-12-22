"""What the neighbours give after a scene at ten hearts: one tile each, and the thing the scene was about must be plain at 16 pixels.
Most fit in an icon as they are; the two tall ones have an icon drawn by hand in havenicon.py."""
from furniture import pic
from px import Px


@pic
def three_leg_stool():
    """One leg is a little short, so there is a folded card under it."""
    p = Px(16, 16).line(3, 6, 1, 13, "wood", 2, 2).line(11, 6, 12, 11, "wood", 1, 2)
    p.outline()
    p.blit(Px(16, 16).rect(11, 13, 4, 1, "white", 3).outline())
    p.blit(Px(16, 16).line(7, 7, 7, 13, "wood", 3, 2).line(8, 7, 8, 14, "wood", 2).outline())
    t = Px(16, 16).ell(7.5, 5.4, 6.4, 2.8, "wood", flat=1).ell(7.5, 4.2, 6.4, 2.6, "wood", flat=3).ell(7.5, 4.0, 5, 1.7, "wood", flat=4)
    t.dots([(6, 4), (7, 3), (8, 3), (9, 4), (8, 5), (7, 5)], "wood", 3).outline()
    return p.blit(t)


@pic
def labelled_jar():
    """Something of today is in it, and the label is still nearly blank."""
    p = Px(16, 16).s("""
        ..hhiiihhg
        ..hhhhhggg
        ...322223
        ..32222223
        .3222mm2223
        .322mnnm223
        .322mnnm223
        .3wwwwwwwz3
        .3wggggwwz3
        .3wwwwwwwz3
        .3wwwwwwzz3
        .3222mm2213
        ..32222213
        ...111111
        """, "ice red wood yellow", 2, 1)
    p.outline().dots([(4, 5), (4, 6), (5, 4)], "white", 3)
    return p


@pic
def glade_posy():
    """Bluebells, a daisy and grass from the glade, tied with ribbon, in a mossy stone cup."""
    p = Px(16, 16).line(3, 4, 7, 10, "grass", 1).line(12, 4, 8, 10, "grass", 1).line(7, 4, 7, 10, "grass", 2).line(8, 4, 8, 10, "grass", 1)
    p.dots([(5, 9), (6, 9), (9, 9), (10, 9), (5, 8), (10, 8), (4, 9), (11, 9)], "grass", 3).dots([(6, 8), (9, 8)], "grass", 2)
    p.outline()
    for x in (1, 11):
        p.blit(Px(16, 16).s(".33\n3333\n3322\n3222\n2.2", "water", x, 3).outline())
    d = Px(16, 16).s(".3333\n33aa33\n3aaaa3\n33ab33\n.3333", "white yellow", 5, 1).dots([(5, 3), (10, 3)], "white", 2).outline()
    p.blit(d)
    p.blit(Px(16, 16).s("3222221\n3222221\n.22221", "stone", 5, 12).dots([(6, 14), (7, 14), (10, 13)], "grass", 2).outline())
    return p.rect(5, 10, 6, 1, "pink", 2).dots([(6, 11), (5, 11)], "pink", 2).dot(8, 10, "pink", 3)


@pic
def counting_shells():
    """Her counting frame: three wires, and shells for beads."""
    p = Px(16, 16).rect(1, 1, 14, 14, "wood", 2).rect(1, 1, 14, 1, "wood", 3).rect(1, 1, 1, 14, "wood", 3).rect(14, 2, 1, 13, "wood", 1).rect(1, 14, 14, 1, "wood", 1)
    p.outline().rect(2, 2, 12, 12, "brown", 0)
    for y in (3, 7, 11):
        p.line(2, y + 1, 13, y + 1, "stone", 2)
    for y, xs, r in ((3, (2, 6, 11), "pink"), (7, (2, 7, 11), "yellow"), (11, (3, 7, 11), "white")):
        for x in xs:
            p.s("333\n323\n.2.", r, x, y)
    return p


@pic
def second_place_cup():
    """Silver, on a block of ice, and kept."""
    p = Px(16, 16).s("""
        ..4444444433
        224333333221.2
        2.43333332212
        2.4333333221.2
        .224333332222
        ...43333322
        ....333322
        .....332
        ......32
        ....433322
        """.replace("2.43333332212", "2.4333333221.2"), "stone", 1, 1)
    p.rect(4, 4, 8, 1, "water", 2).dots([(4, 4)], "water", 3).dots([(6, 3), (9, 3)], "water", 2)
    p.outline()
    b = Px(16, 16).rect(3, 12, 10, 3, "ice", 1).rect(3, 12, 10, 1, "ice", 3).rect(3, 13, 1, 2, "ice", 2).outline()
    return p.blit(b)


@pic
def wool_basket():
    """The yellow scarf, still on its needles, over the edge of the basket."""
    p = Px(16, 16).line(3, 1, 8, 7, "wood", 4).line(13, 1, 8, 7, "wood", 4).dots([(3, 1), (13, 1)], "red", 2)
    p.outline()
    for x, y, r in ((4, 6.4, "teal"), (11.4, 6.4, "red")):
        q = Px(16, 16).ell(x, y, 2.8, 2.6, r, 1, 3)
        q.dots([(x - 1, y - 1), (x, y), (x + 1, y + 1)], r, 1)
        p.blit(q.outline())
    q = Px(16, 16).ell(7.6, 5.6, 3, 2.8, "yellow", 1, 3).dots([(6, 6), (7, 5), (8, 4), (8, 7), (9, 6)], "yellow", 1)
    p.blit(q.outline())
    b = Px(16, 16)
    for y in range(8, 15):
        w = 7 - (y > 10) - (y > 13)
        for x in range(8 - w, 8 + w):
            b.dot(x, y, "wood", 4 if y == 8 else 3 if (x // 2 + y) % 2 else 2)
    p.blit(b.outline())
    s = Px(16, 16).rect(7, 7, 5, 7, "yellow", 2)
    for y in range(7, 14):
        for x in range(7, 12):
            if (x + y) % 2:
                s.dot(x, y, "yellow", 3)
    s.rect(7, 12, 5, 1, "orange", 2).outline(("wood", 1)).dots([(7, 14), (9, 14), (11, 14)], "yellow", 1)
    return p.blit(s)


@pic
def fern_in_a_tin():
    """One curled fiddle and one open frond, in a tin with a dent."""
    p = Px(16, 16).line(7, 9, 5, 5, "jungle", 1).line(5, 5, 2, 3, "jungle", 1)
    p.dots([(3, 2), (4, 3), (5, 4), (6, 5), (6, 3), (5, 2)], "jungle", 3).dots([(2, 4), (3, 5), (4, 6), (5, 7), (3, 6), (2, 5), (1, 3), (4, 7)], "jungle", 2)
    p.outline()
    q = Px(16, 16).s("""
        .33333
        33...33
        33.33.3
        33..333
        .33
        ..33
        ..33
        ..33
        """, "jungle", 8, 1).dots([(9, 6), (10, 7), (10, 8), (8, 3), (8, 4)], "jungle", 2)
    q.outline()
    p.blit(q)
    t = Px(16, 16).rect(4, 9, 9, 6, "stone", 3).rect(4, 9, 1, 6, "stone", 4).rect(11, 9, 2, 6, "stone", 2).rect(4, 9, 9, 1, "stone", 4)
    t.rect(4, 11, 9, 2, "red", 2).rect(11, 11, 2, 2, "red", 1).rect(4, 11, 1, 2, "red", 3).dots([(8, 13), (9, 14)], "stone", 1).outline()
    return p.blit(t)


@pic
def orange_bowl():
    """An orange cut up, a piece for everybody."""
    p = Px(16, 16)
    p.blit(Px(16, 16).s("...2\n..33\n.333\n333\n222", "orange", 1, 5).outline()).blit(Px(16, 16).s("2\n33\n333\n.333\n..222", "orange", 10, 5).outline())
    h = Px(16, 16).ell(7, 5, 4, 4, "orange", flat=1).ell(7, 5, 3.1, 3.1, "yellow", flat=3).ell(7, 5, 2.2, 2.2, "orange", flat=2)
    h.line(7, 2, 7, 8, "yellow", 3).line(4, 5, 10, 5, "yellow", 3).dots([(6, 3), (5, 4), (6, 4)], "orange", 3).dots([(4, 3), (3, 4), (3, 5)], "orange", 2)
    p.blit(h.outline())
    b = Px(16, 16).s("""
        44444444444443
        .333333333332
        .3w33w33w33w2
        ..3333333322
        ....222221
        """, "water", 1, 10).outline()
    return p.blit(b)


@pic
def four_note_chimes():
    """Four tubes, and a hook that waits for a fifth."""
    p = Px(16, 25).rect(1, 2, 14, 2, "wood", 3).rect(1, 3, 14, 1, "wood", 1).rect(1, 4, 1, 19, "wood", 2).rect(14, 4, 1, 19, "wood", 1)
    p.rect(1, 1, 2, 1, "wood", 3).rect(13, 1, 2, 1, "wood", 3).rect(0, 23, 3, 1, "wood", 3).rect(13, 23, 3, 1, "wood", 2).outline()
    q = Px(16, 25)
    for x, n in ((3, 15), (5, 13), (7, 11), (9, 9)):
        q.rect(x, 5, 1, n, "yellow", 2).rect(x, 6, 1, 4, "yellow", 3).dot(x, 4 + n, "yellow", 1)
    p.blit(q.outline())
    for x in (3, 5, 7, 9):
        p.dot(x, 4, "sand", 2)
    return p.dots([(12, 4), (12, 5), (12, 6), (11, 7), (10, 6)], "stone", 3)


@pic
def question_jar():
    """A hundred folded questions, and one on top that was not one."""
    p = Px(16, 16)
    for x, y, r, rows in ((2, 3, "yellow", "333\n332\n322"), (10, 2, "teal", "333\n.332\n..32"), (6, 1, "pink", "3333\n3332\n3322\n3222")):
        p.blit(Px(16, 16).s(rows, r, x, y).outline())
    j = Px(16, 16).rect(2, 5, 12, 10, "ice", 2).rect(1, 5, 14, 1, "ice", 3)
    for x, y, r in ((2, 7, "pink"), (12, 7, "yellow"), (2, 11, "yellow"), (12, 11, "pink"), (12, 9, "teal"), (2, 9, "teal"), (2, 13, "purple"), (12, 13, "yellow")):
        j.rect(x, y, 2, 2, r, 3).dot(x + 1, y + 1, r, 2)
    j.p = {k: v for k, v in j.p.items() if k not in ((2, 14), (13, 14))}
    p.blit(j.outline())
    p.blit(Px(16, 16).rect(5, 7, 6, 8, "white", 3).outline(("water", 0)))
    return p.s(".22.\n2..2\n...2\n..2.\n....\n..2.", "red", 6, 8)


@pic
def pterrys_satchel():
    """The old post bag, with one letter left in it."""
    p = Px(16, 16).line(1, 8, 4, 1, "wood", 3).line(4, 1, 11, 1, "wood", 3).line(11, 1, 14, 8, "wood", 2).outline()
    e = Px(16, 16).rect(3, 3, 10, 6, "white", 3).dots([(4, 4), (5, 5), (6, 6), (9, 6), (10, 5), (11, 4)], "white", 0).rect(7, 5, 2, 3, "red", 2).dot(7, 5, "red", 3).outline()
    p.blit(e)
    b = Px(16, 16).rect(1, 8, 14, 7, "orange", 1).rect(1, 8, 1, 7, "orange", 2).rect(14, 8, 1, 7, "orange", 0)
    b.p.pop((1, 14)), b.p.pop((14, 14))
    b.outline()
    f = Px(16, 16).s("33333333333332\n32222222222221\n.222222222221\n...22222221\n.....2221", "orange", 1, 8)
    for y, xs in ((10, (1, 14)), (11, (2, 3, 12, 13)), (12, (4, 5, 10, 11)), (13, (6, 7, 8, 9))):
        b.dots([(x, y) for x in xs], "red", 0)
    p.blit(b).blit(f)
    return p.rect(7, 11, 2, 2, "yellow", 2).dot(7, 11, "yellow", 3)


@pic
def little_rolling_pin():
    """Made for very short arms: hardly any handle, and flour on it still."""
    p = Px(16, 16)
    for x in range(1, 15):
        for y in range(1, 15):
            u, v = (x + y - 15) / 1.414, (x - y) / 1.414
            if abs(v) <= 5.4 and abs(u) <= 2.9:
                p.dot(x, y, "sand", 3 if u < -.6 else 2 if u < 1.5 else 1)
            elif abs(v) <= 8.6 and abs(u) <= 1.2 and abs(v) > 6.3:
                p.dot(x, y, "red", 3 if u < 0 else 2)
            elif abs(v) <= 6.3 and abs(u) <= .8:
                p.dot(x, y, "red", 0)
    p.outline(("wood", 1))
    return p.dots([(5, 9), (8, 7), (9, 8), (10, 5), (6, 11), (12, 13), (14, 12), (13, 10), (2, 5), (4, 3)], "white", 3)


@pic
def ink_and_log():
    """The logbook open at the place, the ink, and the captain's quill."""
    p = Px(16, 16).rect(1, 13, 14, 2, "water", 0).outline()
    q = Px(16, 16)
    for x in range(1, 15):
        y = 7 + (1 if x in (1, 7, 8, 14) else 0)
        q.line(x, y, x, 13, "sand", 2 if x in (7, 8) else 3)
    q.outline()
    for y in (9, 11):
        q.line(2, y, 6, y, "ink", 1)
    q.line(9, 9, 11, 9, "ink", 1)
    p.blit(q)
    i = Px(16, 16).rect(2, 4, 4, 3, "water", 1).rect(3, 2, 2, 2, "water", 2).dot(2, 4, "water", 3).dot(3, 2, "stone", 3).dot(4, 2, "stone", 3).outline()
    p.blit(i)
    f = Px(16, 16).line(10, 10, 13, 3, "white", 1).dots([(12, 1), (13, 1), (14, 1), (12, 2), (13, 2), (14, 2), (11, 3), (12, 3), (13, 3), (14, 3), (11, 4), (12, 4), (13, 4), (11, 5), (12, 5), (13, 5), (11, 6), (12, 6)], "red", 2)
    f.dots([(13, 1), (12, 2), (11, 3), (11, 4)], "red", 3).dots([(13, 2), (13, 3), (12, 4), (12, 5), (11, 6)], "white", 2)
    return p.blit(f.outline())


@pic
def small_drawer():
    """One small drawer out of his wall, with your name on the front and one thing in it."""
    p = Px(16, 16).rect(2, 1, 12, 13, "wood", 1).rect(1, 1, 14, 1, "wood", 3).rect(3, 3, 10, 5, "brown", 0).rect(2, 2, 1, 12, "wood", 2).outline()
    p.s(".33\n3..33333\n3..3..3.3\n.33", "yellow", 4, 3).dots([(4, 5), (5, 6), (6, 6)], "yellow", 1)
    d = Px(16, 16).rect(1, 8, 14, 1, "wood", 4).rect(1, 9, 14, 5, "wood", 3).rect(1, 13, 14, 1, "wood", 2).rect(14, 9, 1, 5, "wood", 2).outline()
    p.blit(d)
    return p.rect(4, 10, 8, 2, "white", 3).line(5, 10, 9, 10, "ink", 2).rect(7, 12, 2, 1, "yellow", 1)


@pic
def cloudy_cushion():
    """They stayed for it anyway: a cloud to sit on, with a bit of sun behind."""
    p = Px(16, 16)
    for x, y in ((8, 0), (3, 2), (13, 2), (1, 6), (15, 6)):
        p.dot(x, y, "orange", 2)
    s = Px(16, 16).ell(8, 6, 4.4, 4, "yellow", 2, 3).outline(("orange", 1))
    p.blit(s)
    c = Px(16, 16).ell(3.8, 10.4, 2.8, 2.8, "white", flat=3).ell(7.4, 8.6, 3.4, 3.2, "white", flat=3).ell(11.6, 10.2, 2.8, 2.8, "white", flat=3).rect(2, 11, 12, 3, "white", 2)
    c.rect(2, 13, 12, 1, "white", 1).dots([(5, 10), (6, 11), (9, 10), (10, 11), (3, 12), (12, 12)], "white", 1)
    c.dots([(1, 11), (14, 11), (1, 12), (14, 12)], "white", 2)
    return p.blit(c.outline(("ice", 0)))


@pic
def beetle_house():
    """Three front doors, and somebody in."""
    p = Px(16, 25).rect(7, 16, 2, 8, "wood", 2).rect(8, 16, 1, 8, "wood", 1).ell(7.5, 23, 3.4, 1, "grass", 1, 3).outline()
    b = Px(16, 25).rect(3, 7, 10, 9, "wood", 3).rect(3, 7, 1, 9, "wood", 4).rect(12, 7, 1, 9, "wood", 2).rect(2, 15, 12, 2, "wood", 2).outline()
    for x, y in ((4, 11), (9, 11), (7, 7)):
        b.rect(x, y, 3, 3, "brown", 0)
    p.blit(b)
    r = Px(16, 25)
    for y in range(1, 8):
        for x in range(7 - y, 9 + y):
            r.dot(x, y, "red", 3 if x < 7 and x < 9 - y else 2 if x < 10 else 1)
    p.blit(r.outline().dots([(7, 3), (8, 3), (4, 5), (5, 5), (10, 5), (11, 5)], "ink", 0))
    p.s("22\n12", "teal", 9, 12).dot(11, 13, "teal", 3)
    return p


@pic
def pin_cushion():
    """Fat, soft, full of pins; the thread is still in the needle."""
    p = Px(16, 16)
    for x0, y0, x1, y1, r in ((5, 8, 3, 2, "yellow"), (8, 8, 8, 1, "red"), (10, 8, 13, 3, "teal")):
        p.line(x0, y0, x1, y1, "stone", 3).blit(Px(16, 16).rect(x1 - 1, y1 - 1, 2, 2, r, 2).dot(x1 - 1, y1 - 1, r, 3).outline())
    c = Px(16, 16).ell(7.5, 10, 6.6, 4.6, "purple", 1, 3)
    for x, y in ((7, 6), (7, 7), (7, 8), (4, 8), (3, 9), (3, 10), (3, 11), (4, 12), (11, 8), (12, 9), (12, 10), (12, 11), (11, 12), (7, 12), (7, 13), (7, 14)):
        if (x, y) in c.p:
            c.dot(x, y, "purple", 1)
    c.outline().rect(6, 9, 3, 2, "yellow", 2).dot(6, 9, "yellow", 3)
    return p.blit(c)
