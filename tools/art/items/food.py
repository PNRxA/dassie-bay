"""Cooked food and gifts."""
import math
from px import Px
from reg import I, S, fin, it, put


def bowl(ramp="white", y=8, inner=None):
    """A round bowl with an open top; returns the canvas, food goes in rows y-2..y+1."""
    p = Px()
    for j in range(6):
        w = [6.5, 6.2, 5.8, 5, 4, 2.6][j]
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y + 1 + j, ramp, 1 if x > 10 or j == 4 else 3 if x < 5 else 2)
    p.rect(5, y + 6, 6, 1, ramp, 0)
    p.ell(7.5, y, 6.6, 2.4, ramp, flat=3)
    if inner:
        p.ell(7.5, y, 5.4, 1.6, inner[0], flat=inner[1])
    return p


def plate(y=11, ramp="white"):
    p = Px().ell(7.5, y + 1, 7, 2.6, ramp, flat=0).ell(7.5, y, 7, 2.6, ramp, flat=3).ell(7.5, y, 5, 1.5, ramp, flat=1)
    return p


def steam(p, xs=(6, 9), y=1):
    for x in xs:
        for a, b in ((x, y), (x + 1, y + 1), (x + 1, y + 2), (x, y + 3)):
            p.dot(a, b, "white", 3, 200)  # see-through, so it gets no outline
    return p


def cup(ramp, liquid, y=6):
    p = Px()
    for j in range(8):
        for x in range(3, 12):
            if j == 7 and x in (3, 11):
                continue
            p.dot(x, y + j, ramp, 3 if x < 5 else 1 if x > 9 or j == 7 else 2)
    p.ell(7, y, 4, 1.4, ramp, flat=3).ell(7, y, 3, .8, *liquid[:1], flat=liquid[1])
    p.dots([(12, y + 1), (13, y + 1), (14, y + 2), (14, y + 3), (14, y + 4), (13, y + 5), (12, y + 5)], ramp, 2)
    p.dots([(12, y + 2), (13, y + 2), (12, y + 3), (13, y + 3), (12, y + 4), (13, y + 4)], ramp, 0)
    return p


def over(p, rows, ramps, x=0, y=0):
    return p.s(rows, ramps, x, y)


def food():
    p = bowl("water", 8, ("pink", 3))
    p.blit(Px().ell(4.5, 6, 2, 2, "red", 1, 3).outline()).blit(Px().ell(10.5, 6, 2, 2, "orange", 1, 3).outline())
    p.blit(Px().ell(7.5, 5, 2, 2, "grass", 2, 4).outline()).dots([(6, 8), (7, 8), (9, 8), (10, 8)], "purple", 2)
    fin("fruit_salad", p)
    it("berry_jam", """
        ..33333333
        .3232323232
        .2222222222
        ..cccccccc
        .cccccccccc
        .ccccccccccc
        .ckkkkkkkccc
        .ckmkcmkkccc
        .ckmmmmkkccc
        .ckkmmkkkccc
        .ckkkkkkkccc
        .cccccccccc
        ..cccccccc
        """.replace("k", "p").replace("p", "i").replace("m", "a"), "teal red white", bevel=False)
    p = S("""
        ..2222222222
        .233333333332
        2333333333332
        2333333333332
        .23333333332
        .23333333332
        .23333333332
        .23333333332
        .23333333332
        .22222222222
        """, "sand wood", bevel=False)
    p.tint({"sand": "wood"}).light(1, lambda x, y: False)
    for (x, y), v in list(p.p.items()):
        if v[:2] == ("wood", 3):
            p.dot(x, y, "sand", 2)
    p.s("..333333\n.33223333\n333333223\n.333333\n..3.333\n....3", "yellow", 4, 4)
    put("honey_toast", p)
    p = bowl("wood", 8, ("grass", 1))
    p.ell(5, 6.5, 2.4, 2, "grass", 2, 4).ell(9.5, 6, 2.8, 2.2, "grass", 2, 4).dots([(7, 7), (8, 7), (7, 8), (8, 8)], "red", 2).dot(7, 7, "red", 3)
    fin("garden_salad", p.dots([(11, 7), (12, 7), (4, 8), (10, 8)], "orange", 2).dots([(6, 5), (10, 4)], "white", 3))
    fin("tomato_soup", steam(bowl("white", 8, ("red", 2)).dots([(5, 8), (6, 8), (7, 7)], "white", 3).dots([(9, 8), (10, 8), (10, 7)], "grass", 3)))
    p = steam(bowl("orange", 8, ("sand", 3)).dots([(5, 8), (6, 8), (9, 7), (10, 8)], "yellow", 2).dots([(7, 7), (8, 9)], "grass", 2))
    fin("potato_chowder", p)
    p = plate(11)
    p.ell(7.5, 9, 5, 2.6, "sand", 2, 3)
    p.dots([(5, 9), (8, 10), (10, 9), (6, 11)], "sand", 1)
    for x, y in ((5, 6), (9, 7)):
        p.blit(Px().s(".33.\n3332\n2222\n.xx.".replace("xx", "aa"), "wood sand", x - 1, y - 1).outline())
    fin("mushroom_risotto", p.dots([(4, 9), (11, 10), (7, 10)], "grass", 2))
    p = Px().line(1, 14, 14, 1, "wood", 3)
    for x, y, r in ((4, 11, "orange"), (7.5, 7.5, "ice"), (11, 4, "red")):
        p.blit(Px().ell(x, y, 2.3, 2.3, r, 1, 3).outline())
    fin("fish_skewer", p.dots([(8, 8), (7, 8), (8, 7), (7, 7)], "white", 3).dots([(6, 9), (9, 9)], "wood", 1))
    p = plate(10)
    for y in (6, 10):
        q = Px().s(".......22\n2..33333322\n22333333w32\n22333333332\n2..3333322", "stone", 2, y - 2).dots([(5, y), (7, y), (9, y)], "wood", 0)
        p.blit(q.outline())
    fin("grilled_sardines", p.dots([(13, 11), (12, 12), (13, 12)], "yellow", 2))
    p = Px()
    for x, y in ((4.5, 6), (10.5, 9.5)):
        q = Px().ell(x, y + 2, 3.6, 2.6, "jungle", flat=0).ell(x, y + 1, 3.6, 2.6, "jungle", flat=0).ell(x, y, 3.6, 2.6, "jungle", flat=1).ell(x, y, 2.7, 1.8, "white", flat=3)
        p.blit(q.dots([(int(x), int(y)), (int(x) + 1, int(y))], "red", 3).dots([(int(x), int(y) + 1)], "grass", 3).dots([(int(x) + 1, int(y) + 1)], "orange", 2))
    fin("sushi_roll", p.dots([(3, 13), (4, 13), (4, 12), (5, 13)], "grass", 3))
    it("seaweed_wrap", """
        ..........c33
        ........33c3c3
        .......2333333
        ......222333a3
        .....22222333
        ....2222222
        ...2222222
        ..2222222
        .2222222
        2222222
        .22222
        ..222
        """.replace("c", "h").replace("a", "c"), "jungle orange grass")
    I["seaweed_wrap"].dots([(6, 8), (7, 9), (8, 10), (5, 9), (6, 10)], "jungle", 3)
    p = steam(bowl("ice", 8, ("white", 2)))
    for x in (5, 9):
        p.s(".33\n3233\n2323", "pink", x - 1, 6)
    fin("clam_chowder", p.dots([(8, 9), (4, 9), (12, 8)], "grass", 2))
    p = Px().ell(7.5, 10, 6.6, 3.4, "wood", 2, 4)
    p.s("..22......22\n.2222.22.2222\n..2222222222\n...22222222", "red", 1, 5).s("...c...c\n.ccccccccc", "red grass", 2, 8)
    fin("lobster_roll", p.dots([(4, 5), (7, 7), (10, 7)], "red", 3).dots([(6, 7), (9, 6)], "white", 3))
    p = Px().s("\n".join(["333333333332", "323323323322", "332332332332", ".3323323322", ".2332332332", "..33233232", "..2222222"]), "white", 2, 8)
    for x, h in ((3, 4), (5, 2), (7, 3)):
        p.line(x, h, x + 1, 9, "yellow", 2).line(x + 1, h, x + 2, 9, "yellow", 1)
    q = Px().ell(10.5, 6.5, 2.4, 3.8, "orange", 1, 3).dots([(10, 5), (11, 7), (9, 7)], "orange", 3).outline()
    p.outline()
    q.p = {k: v for k, v in q.p.items() if k[1] < 8}
    put("fish_and_chips", p.blit(q))
    p = steam(bowl("red", 8, ("wood", 2)))
    fin("veggie_stew", p.dots([(4, 8), (5, 8), (9, 9)], "orange", 2).dots([(7, 7), (8, 7), (11, 8)], "grass", 3).dots([(6, 9), (10, 7)], "sand", 3))
    p = Px().ell(7.5, 10, 6.4, 4.2, "orange", 1, 3).line(4, 8, 4, 13, "orange", 1).line(11, 8, 11, 13, "orange", 1).ell(7.5, 6.5, 5, 1.6, "orange", flat=1).ell(7.5, 6.6, 4, 1, "orange", flat=3)
    fin("pumpkin_soup", steam(p.dots([(6, 6), (7, 7), (8, 6)], "white", 3)))

    def slice_(fill, ramp_top, top_t=2):
        p = Px().s("""
            ...........22
            ........22222
            .....22222222
            ..22222222222
            2222222222222
            aaaaaaaaaaa33
            aaaaaaaaaaa33
            aaaaaaaaaaa33
            3333333333333
            .333333333333
            """, [ramp_top, fill, "wood"], 1, 3)
        p.p = {k: ((ramp_top, top_t, 255) if v[1] == 2 else (fill, 2 if k[1] < 10 else 1, 255) if v[1] == 0 and v[0] == fill else ("wood", 4 if k[1] < 11 else 3, 255)) for k, v in p.p.items()}
        return p

    p = slice_("orange", "orange", 2)
    fin("pumpkin_pie", p.s("..33\n.3333\n.2332", "white", 8, 2))

    def pie(fill, lattice=True):
        p = Px().ell(7.5, 9.5, 7, 4.6, "wood", 2, 3).ell(7.5, 8, 7, 4.4, "wood", flat=4).ell(7.5, 8, 5.4, 3, *fill[:1], flat=fill[1])
        for (x, y) in list(p.p):
            if lattice and p.p[x, y][0] == fill[0] and ((x + y) % 4 == 0 or (x - y) % 4 == 0):
                p.dot(x, y, "wood", 4)
        for x in range(1, 15, 2):
            p.dot(x, 11 if 3 < x < 12 else 9, "wood", 3)
        return p

    fin("apple_pie", steam(pie(("orange", 2)), (5, 9), 0))
    p = Px().ell(7.5, 10, 6, 3.4, "wood", 2, 3).ell(7.5, 8.6, 6, 3, "wood", flat=4).ell(7.5, 8.4, 4.6, 2, "white", flat=2)
    for x, y in ((5, 7), (9, 7), (7, 9), (11, 8.6)):
        p.blit(Px().ell(x, y - .4, 1.4, 1.4, "red", 1, 3))
    fin("cherry_tart", p.line(9, 5, 11, 2, "grass", 1).dots([(12, 2), (12, 3)], "grass", 3))
    p = Px().s("""
        ...333333333
        .3333333333333
        .3333333333333
        .aaaaaaaaaaaaa
        .aaaaaaaaaaaaa
        .2333233323332
        .2222222222222
        .aaaaaaaaaaaaa
        .aaaaaaaaaaaaa
        .1111111111111
        """.replace("a", "c").replace("2", "d").replace("1", "c"), "white sand pink", 0, 5)
    p.p = {k: (("pink", 3, 255) if k[1] in (10, 11) else v) for k, v in p.p.items()}
    for x in (2, 7, 12):
        p.s("a\n222\n222\n.1", "red grass", x - 0, 2).dots([(x, 2), (x + 1, 2)], "grass", 2)
    fin("strawberry_cake", p)
    p = slice_("wood", "white", 3)
    for (x, y), v in list(p.p.items()):
        if y > 7:
            p.dot(x, y, "white" if y == 10 else "wood", 2 if y == 10 else 2 if y < 12 else 1)
    p.dots([(3, 9), (6, 11), (9, 8), (11, 12)], "orange", 2)
    fin("carrot_cake", p.s("aa\n22\n.2", "orange grass", 9, 2).dots([(9, 1), (11, 1)], "grass", 2))
    p = Px().ell(7.5, 6, 6, 4.2, "wood", 2, 4)
    p.s("22222222222\n12121212121\n.2121212121\n.121212121\n..2121212", "water", 2, 9)
    for q in ((5, 5), (9, 4), (7, 7), (11, 7), (4, 8)):
        p.dot(*q, "water", 1).dot(q[0] + 1, q[1], "water", 0)
    fin("blueberry_muffin", p)
    it("corn_bread", """
        ...3333333333
        ..33333333333
        .333333333332
        3333333333322
        2222222222222
        2221222122221
        2222222222221
        2122212221211
        222222222221
        """, "yellow", bevel=False).s("333\n332\n221", "white", 6, 3)
    p = plate(12)
    for y in (11, 9, 7):
        p.ell(7.5, y, 5.2, 1.8, "wood", flat=2).ell(7.5, y - 1, 5.2, 1.8, "wood", flat=4 if y == 7 else 3)
    p.ell(7.5, 5.6, 4, 1.1, "orange", flat=2).dots([(3, 7), (3, 8), (11, 7), (12, 7), (12, 8), (12, 9), (6, 7)], "orange", 2)
    fin("pancakes", p.s("333\n332", "yellow", 6, 4))
    p = Px().s("3a3a3a3a3a3\n3a3a3a3a3a3\n.a3a3a3a3a\n.a3a3a3a3a\n.a3a3a3a3a\n.a3a3a3a3a\n..3a3a3a3".replace("a", "c"), "white red", 2, 8)
    for x, y in ((3, 6), (6, 5), (9, 5), (12, 6), (5, 3), (8, 2), (10, 3), (7, 7), (11, 7), (4, 7)):
        p.ell(x, y, 1.3, 1.3, "yellow" if (x + y) % 3 == 0 else "white", 2, 3)
    p.dots([(4, 5), (7, 4), (10, 6), (8, 6), (6, 7), (11, 4)], "yellow", 1)
    fin("popcorn", p)
    p = Px().s("333333333333\n.3333333333\n.2222222222\n..22222222", "stone", 2, 10)
    for x, y in ((4, 8), (8, 8), (11, 8), (6, 5), (10, 5)):
        p.blit(Px().ell(x, y, 1.9, 1.8, "brown", 1, 3).dots([(x, y), (x, y - 1)], "sand", 2).outline())
    fin("roasted_chestnuts", steam(p, (3, 13), 1))
    p = Px()
    for (x, y), v in Px().ell(7.5, 9, 6.6, 3.6, "red", 0, 1).p.items():
        p.dot(x, y, *v[:2])
    p.ell(7.5, 8, 4.8, 1.8, "orange", flat=2).ell(7, 7.6, 3, 1, "orange", flat=3).s("333\n332", "yellow", 6, 6)
    fin("baked_yam", steam(p, (4, 10), 1))

    def noodles(b, broth, noodle, *tops):
        p = bowl(b, 8, broth)
        for x in range(3, 13):
            p.dot(x, 7 + (x // 2) % 2, *noodle).dot(x, 9 - (x // 2) % 2, noodle[0], noodle[1] - 1)
        for rows, ramps, x, y in tops:
            p.s(rows, ramps, x, y)
        return p

    p = noodles("teal", ("jungle", 1), ("jungle", 3), ("11\n22", "white", 8, 6))
    p.line(9, 7, 14, 1, "wood", 3).line(11, 7, 15, 2, "wood", 2)
    fin("kelp_noodles", p)
    p = noodles("red", ("red", 2), ("yellow", 3), (".33\n3223\n.33", "white", 3, 5), ("22\n22\n11", "jungle", 11, 4))
    fin("spicy_ramen", p.dots([(4, 6), (5, 6)], "orange", 2).dots([(8, 6), (9, 6), (9, 5), (10, 7)], "red", 1))
    p = Px().ell(7.5, 9.5, 6.4, 5, "brown", 1, 2).ell(7.5, 7.5, 6.2, 3, "white", flat=3).ell(7.5, 7.6, 4.8, 2, "yellow", flat=1)
    p.dots([(4, 11), (7, 12), (10, 11), (6, 13)], "brown", 3).dots([(5, 7), (6, 7), (9, 8)], "orange", 2).dots([(8, 7), (10, 7)], "red", 2)
    fin("coconut_curry", p.dots([(7, 8), (6, 8), (11, 8)], "grass", 3).line(8, 6, 11, 3, "grass", 2))
    p = Px().ell(5, 9.6, 3, 4, "red", 1, 3).ell(10.5, 9.6, 3, 4, "red", 1, 2).ell(7.5, 10, 1.8, 4.4, "red", 1, 3)
    p.ell(7.5, 6, 4.6, 2, "sand", 2, 3).dots([(5, 6), (8, 5), (10, 6)], "grass", 2).dots([(7, 6), (9, 7)], "wood", 2)
    fin("stuffed_pepper", p.s("..c.\n.ccc\n2222", "grass grass", 8, 1))
    p = Px().s("333333333333\n333333333333\n.2222222222\n.2222222222", "water", 2, 9).ell(7.5, 8, 5.8, 2, "red", flat=2)
    for x, y in ((11, 6.5), (4, 6.5), (7.5, 7.5)):
        p.blit(Px().ell(x, y, 2.6, 2.2, "purple", 0, 1).ell(x, y - .2, 1.7, 1.3, "sand", flat=2).outline())
    fin("eggplant_parm", p.dots([(6, 9), (9, 9), (5, 9), (12, 8)], "yellow", 3).dots([(7, 7), (4, 6)], "grass", 3))
    p = pie(("yellow", 2), False)
    for x, y in ((5, 7), (9, 9), (10, 6)):
        p.dots([(x, y), (x + 1, y), (x + 1, y + 1), (x, y - 1), (x - 1, y)], "grass", 1)
    fin("fern_quiche", p)
    p = plate(12)
    p.blit(Px().s("""
        ......33
        ......3333
        .....3333
        .....33
        ....333
        ..333333
        33333333
        ...3.33
        """, "orange", 5, 3).bevel().outline())
    p.blit(Px().s(".33\n3333\n.333\n.333333\n..3.3", "orange", 1, 8).bevel().outline())
    fin("dino_nuggets", p.dots([(12, 11), (13, 11), (12, 12), (11, 12)], "red", 2))
    p = Px().ell(7.5, 8, 5, 6, "wood", 3, 4)
    p.s("..33333\n.3333333\n.3333333\n333333333\n333333333\n.3333333\n..33333", "pink", 3, 4)
    fin("egg_shaped_cookie", p.dots([(4, 7), (5, 8), (6, 7), (7, 8), (8, 7), (9, 8), (10, 7), (11, 8)], "white", 3).dots([(6, 5), (9, 5), (6, 10), (9, 10)], "water", 3))
    p = plate(12)
    q = Px().s("""
        ....22222
        ....22222
        ...3222223
        ..332222333
        ..333323333
        .33333233333
        .333333233333
        3333333333333
        """, "red red", 1, 4)
    q.p = {k: (("brown", 1 if k[0] > 9 else 2, 255) if v[1] == 3 else ("orange", 2, 255)) for k, v in q.p.items()}
    p.blit(q.outline())
    fin("volcano_cake", p.dots([(7, 3), (6, 4), (8, 4), (7, 5)], "yellow", 2).dots([(4, 2), (10, 1), (11, 3)], "red", 2))
    p = Px().s("3333333333\n.33333332\n.33333332\n..333332\n..333332\n...3332\n...3332\n....32", "white", 3, 8).ell(7.5, 6, 5, 4, "ice", 2, 3)
    for (x, y), v in list(p.p.items()):
        if v[0] == "ice":
            p.dot(x, y, "red" if x < 6 else "yellow" if x < 9 else "water", 3 if v[1] == 3 else 2)
    fin("snow_cone", p.dots([(5, 4), (8, 3), (10, 5), (6, 7), (11, 7)], "white", 3))
    p = Px().s("33333333332\n3aaaaaaaa22\n3aaaaaaaa2\n3aaaaaaaa2\n.3aaaaaa2\n.3aaaaaa2\n.3aaaaaa2\n..3aaaa2\n...3332".replace("a", "c"), "ice orange", 2, 5).line(8, 6, 11, 0, "red", 2).line(9, 5, 12, 0, "white", 3)
    fin("mango_smoothie", p.ell(4, 4, 2, 2, "orange", 1, 3).dots([(3, 9), (4, 11)], "orange", 3))
    fin("rooibos_tea", steam(cup("white", ("red", 1)), (5, 8), 0).dots([(5, 9), (6, 10), (7, 9), (6, 9)], "red", 2))
    p = cup("red", ("brown", 1), 7)
    fin("hot_cocoa", p.blit(Px().rect(4, 4, 3, 3, "white", 3).rect(8, 4, 3, 3, "white", 2).outline()).dots([(5, 10), (7, 10), (6, 11)], "white", 3))
    p = cup("purple", ("ice", 2))
    fin("moonlight_tea", steam(p.s(".33\n33\n33\n.33", "yellow", 5, 8), (5, 8), 0))
    p = Px().s("33333333333\n.333333332\n..3333332\n....332\n....332\n...33322\n..3333222", "ice", 2, 8)
    p.ell(5, 6, 2.8, 2.6, "yellow", 2, 3).ell(10, 6, 2.8, 2.6, "yellow", 1, 3)
    fin("starfruit_sorbet", p.s("..3\n.333\n33333\n.333\n.3.3", "yellow", 6, 0).dots([(8, 2), (8, 3)], "orange", 2))
    p = Px().s("""
        ...33333333
        ..3333333333
        .333333333333
        .aabaabaabaab
        .222222222222
        .fffffffffff
        .333333333333
        ..3333333333
        """.replace("a", "c").replace("b", "d").replace("2", "h"), "wood grass red", 1, 5)
    p.light(1, lambda x, y: y < 8 or y > 10)
    fin("sun_rock_sandwich", p.line(8, 1, 8, 5, "wood", 2).ell(8, 1.5, 1.4, 1.4, "yellow", 1, 3).dots([(5, 6), (10, 6), (7, 7)], "sand", 3))
    p = Px().s("""
        ..3333333333
        ..2323232323
        .222222222222
        .222222222222
        .22aaaaaaaa22
        .22aaaaaaaa22
        .22aaaaaaaa22
        .222222222222
        .222222222222
        ..2222222222
        """.replace("a", "d"), "wood sand", 1, 5)
    for x, y, r in ((4, 3, "wood"), (7, 2, "red"), (10, 3, "yellow"), (12, 4, "brown")):
        p.blit(Px().ell(x, y, 1.5, 1.5, r, 1, 3).outline())
    fin("hyrax_trail_mix", p.dots([(6, 10), (7, 10), (8, 10), (9, 10), (6, 11), (7, 11), (8, 11), (9, 11)], "brown", 2).dots([(6, 9), (8, 9)], "brown", 2).dot(6, 10, "ink", 0))
    p = Px().s("33333333333\n.333333332\n.333333322\n..3333332\n....332\n....332\n..3333222", "ice", 2, 8)
    p.ell(7.5, 5.4, 4.2, 3.4, "stone", 2, 4).ell(4, 7.4, 1.6, 1.2, "pink", 2, 3).ell(11, 7.4, 1.6, 1.2, "pink", 2, 3)
    fin("seal_sundae", p.dots([(6, 5), (9, 5), (7, 6), (8, 6)], "ink", 0).dots([(7, 1), (8, 1), (7, 2), (8, 2)], "red", 2).dots([(5, 6), (10, 6)], "white", 3))
    p = Px().s("333333333333\n222222222222\n323232323232\n232323232323\n222222222222", "wood", 2, 10)
    for x, y in ((4, 8), (11, 8), (7.5, 5.5)):
        p.blit(Px().ell(x, y, 2.6, 2.2, "white", 1, 3).dots([(int(x), int(y) - 1), (int(x) + 1, int(y) - 1), (int(x) - 1, int(y)), (int(x) + 2, int(y))], "white", 0).outline())
    fin("festival_dumplings", steam(p, (3, 12), 1))
    p = Px().rect(0, 9, 16, 2, "ink", 1).ell(7.5, 10, 6, 4, "ink", 1, 2).ell(7.5, 8.6, 6, 3, "ink", flat=1).ell(7.5, 8.4, 5.2, 2.4, "yellow", flat=2)
    p.dots([(4, 8), (6, 10), (9, 7), (11, 9)], "yellow", 1).dots([(5, 7), (6, 7), (6, 8), (9, 9), (10, 9), (10, 10)], "red", 3).dots([(8, 8), (7, 10), (4, 9)], "grass", 1).dots([(8, 6), (11, 8), (12, 8)], "ink", 0)
    fin("golden_paella", steam(p, (5, 10), 1))
    p = steam(bowl("water", 8, ("orange", 2)), (3, 12), 1)
    p.s("22.22\n.222\n.222", "red", 4, 4).s(".33\n3233", "ice", 9, 6)
    fin("bay_bouillabaisse", p.dots([(9, 9), (5, 9), (8, 8)], "yellow", 3).dots([(12, 8), (4, 8)], "grass", 3))


def gifts():
    p = Px()
    for i in range(20):
        a = i * math.pi / 10
        x, y = 7.5 + 5 * math.cos(a), 7.5 + 4.6 * math.sin(a)
        r = ("red", "yellow", "teal", "purple")[i % 4]
        p.dot(round(x), round(y), r, 2).dot(round(x), round(y) + 1, r, 1)
    fin("friendship_bracelet", p.dots([(7, 13), (6, 14), (8, 13), (9, 14)], "red", 2))
    p = Px().s("22.22\n.333\n33333\n.333", "red", 5, 10)
    q = Px().s("..3333333\n.333333332\n.333333322\n..3333322\n...33322\n...3332\n....32", "white", 2, 8)
    for x, y, r in ((4, 6, "red"), (11, 6, "yellow"), (7.5, 4, "pink"), (6, 8, "purple"), (9.5, 8, "ice")):
        q.blit(Px().ell(x, y, 2, 2, r, 1, 3).dot(round(x - .1), round(y), "yellow", 3).outline())
    fin("flower_bouquet", q.dots([(6, 11), (7, 11), (8, 11), (7, 12), (6, 12), (9, 12)], "red", 2).dots([(2, 4), (13, 4), (10, 2), (5, 2)], "grass", 2))
    p = Px()
    for i in range(15):
        a = math.radians(-25 + i * 230 / 14)
        p.dot(7.5 + 5.6 * math.cos(a), 4.5 + 6 * math.sin(a), "wood", 3)
    for x, y, r in ((3, 8, "pink"), (12, 8, "orange"), (7.5, 11, "ice")):
        p.blit(Px().s("..3\n.333\n32323\n.323\n..2", r, int(x - 1.5), int(y - 1.5)).outline())
    fin("shell_necklace", p)

    it("plush_dino", """
        ......2222
        .....222222
        .....2x2222
        .....222222
        ..a..2222
        .a.a.2222
        ..a.222222
        ....2dddd2
        22.22dddd22
        .2222dddd22
        ..222dddd22
        ....222222
        ....33..33
        """.replace("a", ".").replace("d", "e"), "grass grass").dots([(10, 5), (11, 5)], "grass", 0)
    I["plush_dino"].s("2.2\n222\n.2", "red", 6, 7).dots([(12, 4), (5, 3), (4, 5), (4, 8)], "orange", 2)
    it("plush_seal", """
        ...22222
        ..2222222
        ..2x222x2
        ..22wxw22
        ..2wwwww2
        ...22222
        .222222222
        22222222222
        22.22222.22
        ...22222
        ...22222
        ....222
        ..222.222
        """, "ice")
    I["plush_seal"].s("2.2\n222\n.2", "red", 6, 8).dots([(4, 5), (10, 5)], "pink", 3)
    it("plush_hyrax", """
        .22.....22
        .2c22222c2
        ..2222222
        ..2x222x2
        .222333222
        .2223x3222
        ..2222222
        .222222222
        22233333222
        22233333222
        .223333322
        ..2222222
        ..33...33
        """, "brown pink")
    I["plush_hyrax"].s("2.2\n222\n.2", "water", 6, 8)
    p = Px().rect(4, 6, 8, 8, "purple", 2).rect(4, 6, 2, 8, "purple", 3).rect(10, 6, 2, 8, "purple", 1).ell(7.5, 6, 3.6, 1.2, "purple", flat=3)
    p.rect(5, 9, 5, 3, "white", 3).dots([(7, 10), (6, 10), (8, 10)], "purple", 1).dot(7, 4, "ink", 0).dot(7, 5, "ink", 0)
    fin("scented_candle", p.s(".2\n.2\n232\n.3", "orange", 6, 0))
    p = Px().rect(2, 2, 11, 12, "pink", 1).rect(2, 2, 2, 12, "pink", 0).rect(3, 13, 10, 2, "white", 2).line(2, 14, 12, 14, "pink", 0)
    fin("poetry_book", p.s(".33.33\n3333333\n3333333\n.33333\n..333\n...3", "pink", 5, 4))
    p = Px().ell(7.5, 8.5, 6, 4.6, "stone", 2, 4).line(3, 9, 12, 7, "white", 3).line(3, 10, 12, 8, "white", 3)
    fin("polished_pebble", p.dots([(12, 3), (12, 4), (12, 2), (11, 3), (13, 3)], "white", 3))
    p = Px().rect(3, 3, 10, 2, "wood", 3).line(7, 0, 7, 2, "wood", 2).rect(3, 5, 10, 1, "wood", 2)
    for x, h, r in ((3, 5, "teal"), (6, 8, "ice"), (9, 6, "teal"), (12, 4, "ice")):
        p.line(x, 6, x, 6 + h, r, 3).line(x + (x < 12), 7, x + (x < 12), 6 + h, r, 2)
    fin("wind_chime_small", p)


def build():
    food(), gifts()
