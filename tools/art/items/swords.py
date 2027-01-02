"""Swords: see weapons.py, which swings them."""


def sword(s, tier):
    """Cut, cut, flourish. The first came out of a hedge and has a leaf on it; the second is copper with a green edge."""
    if tier == 1:
        edge = lambda u, v: ("grass", 4 if v < -.35 else 3 if v < .25 else 2)  # noqa: E731
        s.fill(4.5, 17, 2, 1.9, edge).fill(17, 21.5, 1.9, .2, edge)
        s.fill(5, 18, .42, .3, lambda u, v: ("grass", 1))
        s.fill(3, 4.8, 4.3, 4.3, lambda u, v: ("wood", 3 if v < 0 else 2))
        s.rod(-3, 3, 1, "brown", 3)
        s.fill(-4.6, -2.6, 1.6, 1.6, lambda u, v: ("wood", 3 if v < 0 else 2))
        for a, b, t in ((6.5, 2.6, 4), (7.4, 3.6, 4), (8.3, 4.4, 3), (7.2, 4.4, 2), (6.4, 3.6, 2), (9, 5.2, 3)):       # the leaf does not come off
            s.p.dot(*s.at(a, b), "grass", t)
    elif tier == 2:
        edge = lambda u, v: ("teal", 3) if v < -.55 else ("orange", 3 if v < -.1 else 2 if v < .5 else 1)  # noqa: E731
        s.fill(4.5, 18, 2, 2.3, edge).fill(18, 23.5, 2.3, .2, edge)
        for a in (7, 10, 13, 16):               # a fern etched into it
            for b in (-.5, .6):
                s.p.dot(*s.at(a + abs(b), b), "grass", 3)
        s.fill(2.8, 4.8, 4.8, 4, lambda u, v: ("yellow", 3 if v < -.3 else 2 if v < .4 else 1))
        s.rod(-3, 3, 1.1, "jungle", 2)
        s.fill(-5, -2.8, 1.8, 1.8, lambda u, v: ("yellow", 2 if v < 0 else 1))
