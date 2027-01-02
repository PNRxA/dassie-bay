"""The `furniture` atlas: voxel models (turned for each rotation) and flat pictures for rugs and walls."""
import math

from px import Px
from sizes import SIZES
from vox import Vox

M = {}  # id -> function(Vox) for models
V = {}  # id -> function(rot) -> Px for pieces built round a drawn animal
P = {}  # id -> function() -> Px or [Px] for flat pictures


def model(f):
    M[f.__name__] = f
    return f


def pic(f):
    P[f.__name__] = f
    return f


def views(f):
    V[f.__name__] = f
    return f


# -- shared parts --------------------------------------------------------------
def legs(v, x0, y0, x1, y1, h, ramp="wood", t=2, s=2):
    for x in (x0, x1 - s + 1):
        for y in (y0, y1 - s + 1):
            v.box(x, y, 0, s, s, h, ramp, t)


def planks(v, x, y, w, d, ramp="wood", t=1, step=4):
    """Grooves across a wooden top (running left to right)."""
    for k in range(step, d, step):
        v.paint_top(("a" if t == 0 else "bcd"[t - 1]) * w, "ink " + ramp, x, y + k)


def cushion(v, x, y, z, w, d, ramp, t=2, h=2):
    return v.rbox(x, y, z, w, d, h, ramp, t)


def bed(v, frame, sheet, pillow="white", head=11, foot=6, ft=2, st=2):
    """Two by two, headboard at the back."""
    v.rbox(1, 28, 0, 30, 3, head + 6, frame, ft)
    v.rbox(1, 1, 0, 30, 3, foot, frame, ft)
    v.box(2, 3, 2, 28, 26, 3, frame, ft - 1)
    v.rbox(2, 4, 5, 28, 24, 2, "white", 2)
    v.rbox(2, 4, 5, 28, 15, 3, sheet, st)
    v.box(2, 17, 8, 28, 2, 1, "white", 2)
    for x in (4, 17):
        v.ball(x + 5, 24, 7.4, 5, 2.8, 1.8, pillow, 2)
    return v


def face(v, x, y, z, k=0, ramp="ink", t=0):
    """A dark (or other) voxel on the front-most surface at this spot; visible from the front and side."""
    x, z = round(x), round(z)
    col = [j for j in range(v.d) if v.r[x, j, z] >= 0]
    if col:
        from vox import NAMES
        v.r[x, col[0], z], v.t[x, col[0], z], v.s[x, col[0], z] = NAMES.index(ramp), t, 0


# Animals for statues, toys and lamps: front (mirrored), side (faces right), back.
BEASTS = {
    "hyrax": ("""
        ..22...
        ..22222
        .222222
        .22x222
        .222223
        .22223x
        ..22233
        .222222
        2222222
        2222333
        2222333
        2222333
        .222233
        .22.222
        """, """
        ........22
        .......22222
        ..222222222222
        .22222222222x22
        22222222222222x
        2222222222222222
        222222222222333
        22222222222223
        2222222222222
        2222222222222
        .222.22222222
        .222....22.22
        """),
    "seal": ("""
        ....222
        ...2222
        ..22222
        ..2x222
        ..22222
        ..2223x
        ..22233
        ...2222
        ...2222
        ..22233
        .222333
        2222333
        22.2333
        ...2222
        ..222.2
        """, """
        ........2222
        .......222222
        .......2222x22
        .......222222x
        .......2222233
        ........22222
        .......222222
        ......2222222
        2....22222223
        22..222222223
        .222222222233
        ..222222222223
        22222222222222
        2.......222.22
        """),
    "dino": ("""
        ....222
        ...2222
        ...2x22
        ...2222
        ...2222
        ...222x
        ....222
        ....222
        ....222
        ...2222
        ..22223
        .222233
        .222233
        .222233
        .222.22
        .22..22
        """, """
        ........222
        .......22222
        .......22x222
        .......222222
        .......2222
        .......222
        .......222
        ......2222
        ......222
        ....22222
        .222222222
        .2222222222
        22222222222
        2.222222222
        ...22222222
        ...22..222
        ...22..222
        """),
}


def beast(kind, ramp, rot=0, eyes=("ink", 0), tone=0):
    """rot as for furniture: 0 front, 1 right, 2 back, 3 left."""
    front, side = BEASTS[kind]
    p = Px(16, 18)
    if rot in (0, 2):
        p.s(front, ramp, 1, 0, 1)
    else:
        p.s(side, ramp, 0, 0)
    dark = [k for k, v in p.p.items() if v[0] == "ink"]
    for k in dark:
        p.dot(*k, ramp, 2)
    if rot == 2:
        p.p = {k: (r, min(t, 2), a) for k, (r, t, a) in p.p.items()}
    p.light(tone).bevel()
    if rot != 2:
        for k in dark:
            p.dot(*k, *eyes)
    if rot == 3:
        p.flip()
    ys = [k[1] for k in p.p]
    p.outline()
    q = Px(16, max(ys) + 2)
    q.p = {k: v for k, v in p.p.items() if k[1] <= max(ys) + 1}
    return q


def on_plinth(kind, ramp, rot, base, eyes=("ink", 0), tone=0):
    v = Vox(16, 16)
    base(v)
    b, a = v.render(rot), beast(kind, ramp, rot, eyes, tone)
    p = Px(16, b.h + a.h - 7)
    return p.blit(b, 0, a.h - 7).blit(a, 0, 0)


# -- wood ----------------------------------------------------------------------
@model
def wooden_chair(v):
    legs(v, 2, 3, 13, 13, 7)
    v.rbox(2, 2, 7, 12, 12, 2, "wood", 2, 1)
    cushion(v, 4, 4, 9, 8, 7, "red")
    for x in (2, 12):
        v.box(x, 12, 7, 2, 2, 13, "wood", 2)
    v.box(2, 12, 17, 12, 2, 3, "wood", 3)
    v.box(4, 12, 12, 8, 1, 2, "wood", 2)


@model
def wooden_table(v):
    legs(v, 2, 2, 29, 13, 8)
    v.box(3, 3, 6, 26, 10, 2, "wood", 1)
    v.rbox(1, 1, 8, 30, 14, 2, "wood", 2)
    planks(v, 2, 1, 28, 14, step=5)


@model
def wooden_bed(v):
    bed(v, "wood", "teal")
    v.paint("\n".join(["2.2"]), "yellow", 14, 13)


def shelf_unit(v, w, h, ramp="wood", t=2, levels=3, d=9, fill=None):
    """Open-fronted shelving against the back edge."""
    y = v.d - 1 - d
    v.box(1, y, 0, w, d, h, ramp, t)
    step = (h - 2) // levels
    for k in range(levels):
        z = 1 + k * step
        v.box(3, y, z + 1, w - 4, 5, step - 1, None, 0)
        v.box(3, y + 5, z + 1, w - 4, 1, step - 1, ramp, 0)
        if fill:
            fill(v, k, 3, y + 1, z + 1, w - 4, step - 1)


def books(v, k, x, y, z, w, h, seed=0):
    cols = ["red", "teal", "yellow", "purple", "grass", "orange", "water"]
    i, n = 0, seed + k * 3
    while i < w:
        bw = 2 if (n * 7) % 5 < 3 else 1
        if (n * 11) % 9 == 4:
            i += 1
            n += 1
            continue
        hh = h - 1 - (n * 5) % 3 // 1
        v.box(x + i, y, z, min(bw, w - i), 3, max(2, hh), cols[n % 7], 2)
        i += bw
        n += 1


@model
def wooden_shelf(v):
    def f(v, k, x, y, z, w, h):
        if k == 1:
            books(v, k, x, y, z, w - 4, h)
            v.cyl(x + w - 2, y + 2, z, 1, 3, "red")
        elif k == 0:
            v.box(x, y, z, 5, 4, 4, "sand", 1)
            v.box(x + 6, y, z, 4, 4, 3, "teal", 2)
        else:
            v.ball(x + 2, y + 2, z + 1, 2, 2, 2, "orange")
            v.box(x + 6, y, z, 2, 3, 4, "purple")
            v.box(x + 8, y, z, 2, 3, 3, "yellow")
    shelf_unit(v, 14, 23, fill=f)
    v.cyl(5, 10, 23, 2, 3, "orange", 2).ball(5, 10, 27, 3, 3, 2.4, "grass", 2)


@model
def wooden_dresser(v):
    legs(v, 2, 4, 29, 13, 2, t=1)
    v.rbox(1, 3, 2, 30, 12, 14, "wood", 2)
    for x in (3, 17):
        for z in (4, 10):
            v.paint("\n".join(["333333333333", "322222222221", "322222222221", "322222222221", "111111111111"]), "wood", x, z)
            v.paint("22\n11", "yellow", x + 5, z + 1)


@model
def wooden_bench(v):
    legs(v, 2, 3, 29, 12, 6)
    v.box(1, 2, 6, 30, 5, 2, "wood", 2).box(1, 8, 6, 30, 5, 2, "wood", 2)
    for x in (3, 27):
        v.box(x, 13, 6, 2, 2, 12, "wood", 1)
    v.box(1, 13, 10, 30, 2, 3, "wood", 2).box(1, 13, 15, 30, 2, 3, "wood", 3)


@model
def log_stool(v):
    v.cyl(7.5, 7.5, 0, 6, 8, "wood", 1)
    v.cyl(7.5, 7.5, 8, 5.4, 1, "sand", 2)
    v.paint_top(".3333.\n3....3\n3.33.3\n3.33.3\n3....3\n.3333.".replace("3", "1"), "sand", 5, 5)
    v.paint("2\n3", "grass", 4, 2)


@model
def stump_table(v):
    v.cyl(7.5, 7.5, 0, 4.6, 8, "wood", 1, r2=4)
    v.box(2, 4, 0, 3, 3, 2, "wood", 1).box(10, 4, 0, 3, 3, 2, "wood", 1)
    v.cyl(7.5, 7.5, 8, 7, 2, "wood", 2).cyl(7.5, 7.5, 9, 5.6, 1, "sand", 2)
    v.paint_top("..1111..\n.1....1.\n1..11..1\n1.1..1.1\n1.1..1.1\n1..11..1\n.1....1.\n..1111..", "sand", 4, 4)


# -- driftwood and shells --------------------------------------------------------
@model
def driftwood_bench(v):
    for x in (4, 24):
        v.hcyl(x + 1, 3, 3, 2, 10, "brown", 3, "y", 3)
    v.hcyl(1, 5, 7, 2, 30, "brown", 3).hcyl(2, 9.5, 7, 2, 28, "brown", 3)
    v.hcyl(1, 13, 14, 1.6, 30, "brown", 3)
    v.box(5, 13, 6, 2, 2, 8, "brown", 2).box(25, 13, 6, 2, 2, 8, "brown", 2)
    v.ball(28, 13, 17, 1.6, 1.4, 2, "brown", 3)


@model
def driftwood_table(v):
    for x in (5, 23):
        v.hcyl(x + 1, 3, 3, 2, 10, "brown", 2, "y", 4)
    for y, n, x in ((3, 28, 2), (6, 30, 1), (9, 29, 1), (12, 27, 3)):
        v.box(x, y - 1, 8, n, 3, 2, "brown", 3)
        v.paint_top("d" * (n - 4), "ink brown", x + 2, y - 1)
    v.ball(25, 10, 10.6, 1.6, 1.3, 1, "pink", 2)


@model
def driftwood_lamp(v):
    v.cyl(7.5, 7.5, 0, 4.4, 2, "brown", 2)
    v.cyl(7.5, 7.5, 2, 1.4, 10, "brown", 3).box(9, 7, 6, 2, 2, 2, "brown", 3).box(4, 7, 9, 2, 2, 2, "brown", 2)
    v.cyl(7.5, 7.5, 12, 6.2, 8, "sand", 2, r2=4)
    v.paint("33333333\n33333333", "yellow", 4, 14)
    v.paint("2.2.2.2.2.2", "orange", 2, 12)


SCALLOP = """
    ....333333....
    ..3323332333..
    .333233323333.
    33323323323333
    33323323323333
    33332323233333
    .333232323333.
    .333323233333.
    ..3332323333..
    ..3333233333..
    ...33323333...
    ...33333333...
    """


@model
def shell_chair(v):
    v.cyl(7.5, 7, 0, 4, 5, "sand", 2)
    v.rbox(2, 2, 5, 12, 10, 3, "pink", 2, 2)
    cushion(v, 4, 3, 8, 8, 7, "white", 2, 1)
    v.sheet(SCALLOP.replace("2", "1").replace("3", "2"), "pink", 1, 11, 7, 3)


@model
def shell_table(v):
    v.cyl(7.5, 7.5, 0, 3, 8, "sand", 2, r2=2)
    v.cyl(7.5, 7.5, 0, 4.4, 2, "sand", 2)
    v.cyl(7.5, 7.5, 8, 7, 2, "white", 1)
    v.paint_top("..1....1..\n...1..1...\n1...11...1\n.11.11.11.\n...1111...\n.11.11.11.\n1...11...1\n...1..1...\n..1....1..", "white", 3, 3)
    v.paint_top("22\n22", "pink", 7, 7)


@pic
def shell_lamp():
    p = Px(16, 22)
    p.ell(7.5, 18, 5, 2, "sand", 1, 3).rect(6, 13, 4, 5, "sand", 2).rect(6, 13, 1, 5, "sand", 3)
    p.s(SCALLOP.replace("3", "2").replace("2", "3"), "yellow", 1, 2)
    for x in (4, 7, 11):
        p.line(7, 12, x, 3, "orange", 3)
    return p.bevel(["yellow"]).outline()


@model
def shell_bed(v):
    bed(v, "sand", "ice", head=4, ft=2)
    v.sheet("\n".join("".join(ch * 2 for ch in r.strip()) for r in SCALLOP.strip().split("\n") for _ in (0, 1))
            .replace("3", "c").replace("2", "b"), "sand pink", 2, 28, 7, 3)


@model
def coral_shelf(v):
    shelf_unit(v, 14, 20, "red", 2, 2, fill=lambda v, k, x, y, z, w, h:
               (v.ball(x + 2, y + 2, z + 2, 2, 2, 2, "white"), v.ball(x + 7, y + 2, z + 1, 2, 2, 1.6, "pink", 2)) if k else
               (v.box(x + 1, y, z, 3, 3, 5, "teal"), v.ball(x + 7, y + 2, z + 2, 2, 2, 2, "yellow", 2)))
    for x, h in ((3, 5), (7, 8), (11, 6), (13, 3)):
        v.cyl(x, 11, 19, 1, h, "red", 2).ball(x, 11, 19 + h, 1.4, 1.4, 1.4, "red", 3)


@model
def clam_bed(v):
    v.cyl(15.5, 14, 0, 14, 6, "purple", 2, ry=13, r2=14.5)
    v.cyl(15.5, 14, 6, 12.6, 2, "white", 2, ry=11.4)
    v.box(4, 3, 8, 24, 11, 0, "pink", 2)
    v.cyl(15.5, 11, 7, 11, 2, "pink", 2, ry=8)
    v.ball(15.5, 21.5, 9.6, 6, 2.6, 2, "white", 2)
    rows = []
    for j in range(20):
        w = round(14.5 * math.sin(math.acos(max(-1, min(1, (j - 1) / 19 * -1 + .02)))) if j else 5)
        w = [6, 9, 11, 12, 13, 14, 14, 15, 15, 15, 15, 15, 15, 15, 14, 14, 13, 13, 12, 12][j]
        row = ""
        for x in range(30):
            d = abs(x - 14.5)
            row += "." if d > w else "3" if j < 2 else "1" if int(d * 7 / (w + 2)) % 2 else "2"
        rows.append(row)
    v.sheet("\n".join(rows), "purple", 1, 27, 4, 3)
    v.ball(26, 6, 10, 2, 2, 2, "white", 2)


@pic
def aquarium_small():
    fr = []
    for k in range(4):
        p = Px(16, 19).rect(1, 16, 14, 2, "wood", 2).rect(1, 2, 14, 2, "wood", 3)
        p.rect(1, 4, 14, 12, "water", 3).rect(1, 13, 14, 3, "sand", 1).rect(1, 13, 14, 1, "sand", 2).rect(1, 4, 14, 1, "water", 4)
        for y in range(8, 13):
            p.dot(3 + (y + k // 2) % 2, y, "grass", 2).dot(12 - (y + k // 2) % 2, y, "jungle", 2)
        x = [5, 6, 7, 6][k]
        p.s(".33\n3333\n.22", "orange", x, 7).dot(x + 3, 8, "ink", 0).dot(x - 1, 7 + k % 2, "orange", 2)
        p.dots([(10, 11 - k * 2), (9, 6 + (k + 2) % 4)], "white", 3).line(2, 5, 2, 9, "white", 3)
        fr.append(p.outline())
    return fr, 4


@model
def aquarium_large(v):
    v.box(1, 2, 0, 30, 12, 5, "wood", 1).paint("4" * 26, "wood", 3, 3)
    v.box(1, 2, 5, 30, 12, 15, "water", 3)
    v.box(1, 2, 20, 30, 12, 2, "wood", 2)
    v.paint("\n".join([
        "44444444444444444444444444444444"[:30],
        "4333333333333333333333333w3333",
        "43333333333333333333333333w333",
        "433333cc333333333333kk33333333",
        "4333c3ccc3333333333kkkk3k33333",
        "4333cccccx33333333xkkkkkk33333",
        "4333c3ccc3333333333kkkk3k33333",
        "g33333cc3333333333333k333333g3",
        "3g333333333rr33333333333333g33",
        "gg33333333rrrx3333333333333gg3",
        "3g333hh333rrr333g33333h3333g33",
        "gg333h3h3333333gg3g333hhh33gg3",
        "3g3333h333333333gg33333h3333g3",
        "llllllllllllllllllllllllllllll",
        "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkk"]).replace("l", "p").replace("k3", "k3").replace("p", "s"), "water orange jungle yellow sand", 1, 5)


@pic
def anchor_decor():
    p = Px(16, 26).s("""
        .....333
        ....3...3
        ....3...3
        .....333
        ......2
        ..3333333333
        ......2
        ......2
        ......2
        ......2
        ......2
        ......2
        ......2
        2.....2.....2
        22....2....22
        222...2...222
        .22...2...22
        .222..2..222
        ..222.2.222
        ...2222222
        ....22222
        ......2
        """.replace("......2\n", ".....332\n").replace("2.....2.....2", "2....332....2").replace("22....2....22", "22...332...22")
              .replace("222...2...222", "222..332..222").replace(".22...2...22", ".22..332..22").replace(".222..2..222", ".222.332.222").replace("..222.2.222", "..222332222"), "stone", 1, 1)
    p.bevel()
    for x, y in ((8, 5), (9, 8), (6, 10), (6, 12), (9, 13), (8, 16), (6, 18)):
        p.dots([(x, y), (x + 1, y)], "sand", 2).dot(x, y + 1, "sand", 0)
    return p.ell(7.5, 23.5, 6, 1.6, "sand", 1, 2).outline()


@pic
def lobster_pot():
    """A round-topped creel of netting over hoops."""
    p = Px(16, 19)
    for y in range(2, 16):
        w = 7 if y > 7 else round(7 * math.sqrt(1 - ((8 - y) / 7) ** 2))
        for x in range(8 - w, 8 + w):
            p.dot(x, y, "ink", 1)
            if (x + y) % 4 == 0 or (x - y) % 4 == 0:
                p.dot(x, y, "sand", 2 if x < 9 else 1)
            if x in (8 - w, 7 + w) or y == 2:
                p.dot(x, y, "wood", 3 if x < 8 else 2)
    p.rect(1, 14, 14, 3, "wood", 2).rect(1, 14, 14, 1, "wood", 3).outline()
    q = Px(16, 19).s("""
        2.....2
        22...22
        .2.3.2
        ..333
        .x333x
        ..333
        """, "red", 5, 8).outline()
    return p.blit(q)


@model
def ship_bookcase(v):
    """An upended rowing boat with shelves in its belly."""
    y = 6
    for z in range(30):
        w = 7 if z < 14 else 7 * math.sqrt(max(0, 1 - ((z - 14) / 17) ** 2))
        w = round(w)
        v.box(8 - w, y, z, 2 * w, 9, 1, "water" if (z // 1) % 30 > 25 else "teal", 1)
        if w > 2:
            v.box(8 - w + 1, y, z, 2 * w - 2, 1, 1, "wood", 3)
            v.box(8 - w + 2, y, z, 2 * w - 4, 5, 1, None, 0)
            v.box(8 - w + 2, y + 5, z, 2 * w - 4, 1, 1, "wood", 0)
    for k, z in enumerate((0, 8, 16)):
        v.box(3, y, z, 10, 5, 1, "wood", 3)
        books(v, k + 1, 4 + (k == 2), y + 1, z + 1, 8 - 2 * (k == 2), 6 - (k == 2))
    v.ball(8, y + 1, 26, 1.2, 1, 1.4, "yellow", 2)


# -- dinosaur things -------------------------------------------------------------
@model
def dino_bed(v):
    bed(v, "grass", "orange", head=5, foot=5)
    v.ball(15.5, 28, 15, 9, 3, 7, "grass", 2).ball(15.5, 26, 12, 6, 3, 4, "grass", 3)
    for q in (-1, 1):
        v.ball(15.5 + q * 6.4, 27, 21, 2.2, 2, 2.4, "grass", 2)
        v.paint("xw\nxx", "grass", 14 + (q > 0) * 1 + q * 6, 20)
    v.paint("0....0", "grass", 13, 13)
    for i, x in enumerate((8, 15, 22)):
        v.ball(x, 29, 22.6 + (i == 1) * 2, 1.6, 1, 2, "yellow", 2)


@model
def dino_chair(v):
    legs(v, 2, 3, 13, 13, 6, "grass", 1, 3)
    v.rbox(1, 2, 6, 14, 12, 3, "grass", 2, 2)
    cushion(v, 3, 3, 9, 10, 8, "sand", 2, 1)
    v.rbox(1, 11, 6, 14, 4, 13, "grass", 2, 1)
    v.ball(7.5, 11.5, 20, 5, 3.4, 4, "grass", 2)
    for q in (0, 1):
        v.paint("x\nx", "grass", 5 + q * 5, 20)
    v.paint("22..22", "pink", 5, 18)
    for y, z in ((13, 25), (15, 21), (15, 15)):
        v.ball(7.5, y, z, 1.2, 1.2, 1.8, "orange", 2)


@views
def dino_lamp(rot):
    v = Vox(16, 16)
    v.cyl(7.5, 7.5, 0, 6.4, 2, "wood", 2)
    b, a = v.render(rot), beast("dino", "teal", rot)
    shade = Px(16, 12)
    for y in range(9):
        w = 3.4 + y * .42
        for x in range(16):
            if abs(x - 7.5) <= w:
                shade.dot(x, y + 1, "yellow" if y < 7 else "orange", 3 if x < 7 else 2 if x < 11 else 1)
    p = Px(16, b.h + a.h + 3)
    return p.blit(b, 0, a.h + 3).blit(a, 0, 8).blit(shade.outline(), {0: 0, 1: 2, 2: 0, 3: -2}[rot], 0)


@model
def egg_chair(v):
    v.cyl(7.5, 7.5, 0, 4.6, 3, "wood", 2).cyl(7.5, 7.5, 3, 6, 2, "wood", 3)
    v.ball(7.5, 8, 14, 7, 6.6, 10.4, "white", 2, 4)
    X, Y, Z = v.X, v.Y, v.Z
    v.r[((X - 7.5) / 5.2) ** 2 + ((Z - 14.5) / 7) ** 2 + ((Y - 4) / 6.5) ** 2 <= 1] = -1
    m = (v.r >= 0) & (((X - 7.5) / 6) ** 2 + ((Z - 14.5) / 8) ** 2 + ((Y - 4) / 7.4) ** 2 <= 1)
    v.fill(m, "red", 1)
    v.rbox(3, 3, 8, 10, 6, 2, "red", 2)
    for x, z in ((2, 10), (12, 8), (3, 20), (12, 19), (7, 23)):
        face(v, x, 0, z, 0, "teal", 2)


@pic
def fern_pot():
    p = Px(16, 27)
    for a, l in ((-1, 9), (-.55, 11), (0, 11), (.55, 11), (1, 9)):
        for i in range(l):
            k = i / l
            x, y = 7.5 + a * 7 * k, 17 - 13 * k * (1 - .35 * abs(a)) + 9 * k * k * abs(a)
            p.dot(round(x), round(y), "jungle", 1)
            if i % 2:
                for s in (-1, 1):
                    p.dot(round(x) + s, round(y), "jungle", 3 if s < 0 else 2)
                    p.dot(round(x) + (2 * s if abs(a) < .8 else s), round(y) + 1, "jungle", 2)
    p.outline()
    q = Px(16, 27).s("""
        .3333333333
        333333333332
        .2222222222
        .3222222221
        .3222222221
        ..32222221
        ..32222221
        ..22222211
        """, "orange", 2, 17)
    return p.blit(q.outline())


@model
def bone_table(v):
    for x in (4, 24):
        v.cyl(x + 1, 7.5, 0, 1.6, 8, "white", 2)
        for q in (-2, 2):
            v.ball(x + 1 + q, 7.5, 1.4, 1.8, 2, 1.6, "white", 2)
    v.rbox(1, 2, 8, 30, 12, 2, "stone", 2, 2)
    v.paint_top("\n".join(["33.....................33", "333...................333", "3333333333333333333333333", "3333333333333333333333333", "333...................333", "33.....................33"]).replace("3", "d"), "ink white", 3, 5)
    v.paint_top("ccccccccccccccccccc", "ink white", 6, 7)


@pic
def volcano_lamp():
    fr = []
    for k in range(4):
        p = Px(16, 26).s("""
            .....3333
            ....333333
            ....222222
            ...22222222
            ...22222222
            ..2222222222
            ..2222222222
            .222222222222
            .222222222222
            22222222222222
            22222222222222
            """, "basalt", 1, 13).bevel()
        p.dots([(7, 14), (8, 14), (6, 13), (7, 13), (8, 13), (9, 13)], "yellow", 3)
        p.line(6, 14, 5, 19, "orange", 2).line(8, 15, 9, 20, "red", 2).line(9, 14, 11, 18, "orange", 2).line(7, 15, 7, 17, "yellow", 2)
        p.dot([5, 9, 7, 11][k], [18, 18, 17, 17][k], "yellow", 3)
        g = Px(16, 26).ell(7.5, 8.4 - (k == 2), 4.4 + (k % 2) * .5, 4.2, "orange", 1, 3).ell(7.5, 9.4, 2.6, 2.8, "yellow", 2, 3)
        g.s([".3..\n..3.", "...3\n.3..", "..3.\n3...", ".3..\n...3"][k], "yellow", 6, 1)
        p.outline()
        fr.append(g.outline().blit(p))
    return fr, 5


def statue_base(v, ramp="stone", t=3):
    v.rbox(1, 2, 0, 14, 12, 3, ramp, t - 1).rbox(2, 3, 3, 12, 10, 2, ramp, t)


@views
def dino_statue(rot):
    return on_plinth("dino", "stone", rot, statue_base, ("stone", 0), 1)


@views
def hyrax_statue(rot):
    return on_plinth("hyrax", "stone", rot, statue_base, ("stone", 0), 1)


@views
def seal_statue(rot):
    return on_plinth("seal", "stone", rot, statue_base, ("stone", 0), 1)


def plinth(v):
    v.rbox(1, 2, 0, 14, 12, 3, "purple", 1).rbox(2, 3, 3, 12, 10, 2, "purple", 2)
    v.paint("333333", "yellow", 5, 1)


@views
def golden_hyrax(rot):
    return on_plinth("hyrax", "yellow", rot, plinth, ("wood", 0))


@views
def golden_seal(rot):
    return on_plinth("seal", "yellow", rot, plinth, ("wood", 0))


@views
def golden_dino(rot):
    return on_plinth("dino", "yellow", rot, plinth, ("wood", 0))


@model
def kopje_seat(v):
    v.ball(7.5, 7.5, 0, 7, 6.6, 7, "orange", 1, 0)
    v.box(0, 0, 7, 16, 16, 9, None, 0)
    v.cyl(7.5, 7, 6, 5.6, 1, "orange", 1, ry=5)
    v.ball(7.5, 13, 8, 6.4, 2, 7, "orange", 1, 5)
    cushion(v, 4, 4, 7, 8, 7, "yellow", 2, 1)
    v.ball(2.4, 4, 1, 1.8, 1.8, 1.6, "stone", 2).ball(13, 3.4, .6, 1.4, 1.4, 1.2, "grass", 2)


@model
def rock_table(v):
    v.ball(8, 7.5, 0, 5, 5, 9, "stone", 2, 0).ball(23, 7.5, 0, 5, 5, 9, "stone", 2, 0)
    v.box(0, 0, 8, 32, 16, 6, None, 0)
    v.rbox(1, 1, 8, 30, 14, 3, "stone", 2, 3)
    v.paint_top("222..........\n...222......2\n......2222.22\n..........2..".replace("2", "2"), "stone", 8, 5)
    v.paint_top("dd\ndd", "ink grass", 3, 10).paint_top("ddd\n.dd", "ink grass", 25, 3)


@model
def moss_bed(v):
    v.rbox(1, 1, 0, 30, 30, 5, "wood", 1, 4)
    v.rbox(2, 2, 5, 28, 28, 2, "grass", 2, 5)
    for x, y, r in ((5, 6, 3), (26, 5, 3), (4, 16, 2.6), (27, 17, 3), (8, 27, 4), (23, 27, 4), (15.5, 28, 4)):
        v.ball(x, y, 6, r, r, r * .9, "grass", 2, 3)
    v.rbox(5, 4, 7, 22, 14, 2, "forest", 2, 2)
    v.ball(15.5, 22, 8, 7, 3, 2, "white", 2)
    for x, y in ((8, 8), (18, 12), (13, 6), (22, 7), (10, 14)):
        v.paint_top("d", "ink pink", x, y)
    v.ball(28, 28, 10, 1.6, 1.6, 1.4, "red", 2).cyl(28, 28, 6, .6, 4, "sand", 2)


@model
def sun_lounger(v):
    legs(v, 2, 2, 13, 29, 5)
    v.box(1, 1, 5, 14, 20, 2, "wood", 3)
    for i in range(10):
        v.box(1, 21 + i, 5 + i, 14, 1, 2, "wood", 3)
        v.box(3, 21 + i, 7 + i, 10, 1, 1, "teal" if (i // 2) % 2 else "white", 2)
    for i in range(18):
        v.box(3, 3 + i, 7, 10, 1, 1, "teal" if (i // 2) % 2 else "white", 2)
    v.ball(7.5, 28, 16, 4, 1.6, 2, "yellow", 2)


@pic
def pebble_lamp():
    p = Px(16, 21)
    for x, y, rx, ry, r in ((7.5, 18, 5.6, 2.2, "stone"), (7.5, 15, 4.4, 1.9, "basalt"), (7.2, 12.4, 3.4, 1.6, "stone")):
        p.blit(Px(16, 21).ell(x, y, rx, ry, r, 1, 3).outline())
    return p.blit(Px(16, 21).ell(7.5, 6, 4.2, 4.4, "yellow", 1, 3).dots([(6, 4), (5, 5), (6, 5)], "white", 3).outline())


@model
def burrow_shelf(v):
    """A mound of earth with round cubbies."""
    v.ball(15.5, 9, 0, 14.4, 6, 24, "wood", 1, 0)
    for x, z, r in ((8, 5, 4), (22, 5, 4), (15, 13, 4.2)):
        X, Y, Z = v.X, v.Y, v.Z
        m = ((X - x) ** 2 + (Z - z) ** 2 <= r * r) & (Y < 9)
        rim = ((X - x) ** 2 + (Z - z) ** 2 <= (r + 1.3) ** 2) & (Y < 9) & (v.r >= 0) & ~m
        v.fill(rim, "wood", 3)
        v.r[m] = -1
        v.fill(((X - x) ** 2 + (Z - z) ** 2 <= r * r) & (Y == 9), "brown", 0)
    v.ball(8, 7, 3, 2, 1.6, 2, "orange", 2)
    v.box(20, 6, 2, 2, 2, 5, "teal").box(22, 6, 2, 2, 2, 4, "red")
    v.cyl(15, 7, 10, 1.6, 3, "white", 2).ball(15, 7, 14, 1.8, 1.4, 1.6, "grass", 2)
    v.ball(12, 9, 23, 5, 3, 1.6, "grass", 2).ball(20, 9, 21, 4, 3, 1.6, "grass", 2).ball(4, 8, 13, 3, 3, 1.6, "grass", 2)


# -- ice ---------------------------------------------------------------------------
@model
def ice_sofa(v):
    v.rbox(1, 2, 0, 30, 13, 7, "ice", 1, 1)
    v.rbox(1, 11, 0, 30, 4, 17, "ice", 1, 1)
    v.rbox(1, 2, 0, 4, 13, 11, "ice", 1, 1).rbox(27, 2, 0, 4, 13, 11, "ice", 1, 1)
    cushion(v, 5, 3, 7, 11, 8, "water", 3).rbox(16, 3, 7, 11, 8, 2, "water", 3)
    v.paint("3\n.3\n..3", "ice", 8, 12).paint("3\n.3", "ice", 20, 12)


@model
def ice_table(v):
    v.box(4, 3, 0, 5, 10, 8, "ice", 1).box(23, 3, 0, 5, 10, 8, "ice", 1)
    v.rbox(1, 1, 8, 30, 14, 3, "ice", 2, 2)
    v.paint_top("2.......\n.2......\n..22....\n....2...", "ice", 5, 6).paint_top("...2\n..2.\n22..", "ice", 20, 4)


@pic
def snow_globe():
    fr = []
    for k in range(4):
        p = Px(16, 20).s("""
            ..2222222222
            .333333333332
            .222222222221
            2222222222222
            """, "red", 1, 15)
        p.ell(7.5, 8.5, 6.4, 6.6, "ice", flat=2)
        for (x, y) in list(p.p):
            if p.p[x, y][0] == "ice" and y > 11:
                p.dot(x, y, "white", 3 if y < 13 else 2)
        p.s("..2\n.222\n.222\n22222\n.222\n22222\n..1", "forest", 5, 5).dots([(7, 5), (6, 8), (9, 10)], "white", 3)
        for i, (x, y) in enumerate(((3, 6), (11, 4), (5, 3), (12, 9), (9, 2), (3, 10))):
            p.dot(x, 3 + (y - 3 + k * 2) % 9, "white", 3)
        p.dots([(4, 4), (3, 5)], "white", 3)
        fr.append(p.outline())
    return fr, 3


@views
def snowdino(rot):
    """A snow dinosaur with a scarf and a carrot."""
    a = beast("dino", "white", rot)
    p = Px(16, a.h + 4).blit(a, 0, 1)
    red = [(x, 8) for x in range(16) if p.p.get((x, 8), ("",))[0] == "white"]
    for x, y in red:
        p.dot(x, y, "red", 2).dot(x, y + 1, "red", 1)
    if rot != 2:
        p.dots([(red[-1][0], 10), (red[-1][0], 11)], "red", 2)
    if rot in (0,):
        p.dots([(7, 6), (8, 6)], "orange", 2)
    elif rot != 2:
        p.dots([(13, 4), (14, 4)] if rot == 1 else [(2, 4), (1, 4)], "orange", 2)
    base = Px(16, a.h + 4).ell(7.5, a.h, 7, 2, "white", 1, 3).outline(("water", 1))
    return base.blit(p)


@model
def igloo_tent(v):
    v.shell(15.5, 17, 0, 14.4, 13.4, 18, "ice", 1, 0)
    X, Y, Z = v.X, v.Y, v.Z
    v.fill((((X - 15.5) / 8) ** 2 + (Z / 12) ** 2 <= 1) & (Y >= 3) & (Y < 12) & ~(((X - 15.5) / 6) ** 2 + (Z / 10) ** 2 <= 1), "ice", 2)
    v.r[((((X - 15.5) / 6) ** 2 + (Z / 10) ** 2 <= 1) & (Y < 12))] = -1
    v.fill((((X - 15.5) / 6) ** 2 + (Z / 10) ** 2 <= 1) & (Y == 12), "water", 0)
    v.box(10, 4, 0, 11, 8, 1, "red", 2)
    m = (v.r >= 0) & ((Z % 5 == 0) | (((X + (Z // 5 % 2) * 4) % 8 == 0)))
    v.t[m & (v.s != 99)] = 0
    v.ball(15.5, 17, 19, 1.6, 1.6, 1.6, "red", 2)


# -- fire and light ------------------------------------------------------------------
FLAMES = ["...3....\n..33.3..\n..3333..\n.33443..\n.344443.\n3445543.\n3455554.\n.455554.", "....3...\n..3.33..\n..3333..\n.334433.\n.344443.\n3445544.\n.4555543\n.455554.",
          "..3.....\n..33..3.\n.33333..\n.334433.\n3344443.\n.3445543\n.4555554\n.455554."]


def flame(p, x, y, k):
    for j, r in enumerate(FLAMES[k % 3].split("\n")):
        for i, ch in enumerate(r):
            if ch != ".":
                p.dot(x + i, y + j, *{"3": ("red", 2), "4": ("orange", 2), "5": ("yellow", 3 if j > 5 else 2)}[ch])
    return p


@model
def fireplace(v):
    v.box(1, 4, 0, 30, 11, 20, "stone", 1)
    v.box(0, 2, 20, 32, 14, 3, "wood", 2)
    v.box(8, 0, 0, 16, 9, 12, None, 0).box(8, 9, 0, 16, 1, 12, "ink", 0)
    v.box(1, 2, 0, 30, 9, 1, "stone", 2).box(8, 4, 0, 16, 5, 2, "ink", 0)
    for x in range(1, 31):
        for z in range(1, 20):
            if (z % 5 == 0 or (x + (z // 5 % 2) * 4) % 8 == 0) and not (8 <= x < 24 and z < 12):
                v.paint("0", "stone", x, z)
    v.hcyl(10, 6, 2, 1.4, 12, "wood", 1).hcyl(12, 6, 4, 1.2, 9, "wood", 2)
    v.sheet(FLAMES[0].replace("3", "c").replace("4", "h").replace("5", "m"), "ink red orange yellow", 11, 5, 3, 1)
    v.cyl(6, 8, 23, 1.4, 4, "white", 2).ball(6, 8, 28, .8, .8, 1.2, "yellow", 2)
    v.ball(25, 8, 25, 2.4, 2, 2.2, "teal", 2).ball(25, 8, 29, 2.4, 2, 2, "grass", 2)


@pic
def campfire_kit():
    fr = []
    for k in range(3):
        p = Px(16, 22)
        for x, y in ((2, 16), (5, 14), (10, 14), (13, 16)):
            p.ell(x, y, 1.8, 1.5, "stone", 1, 3)
        p.outline()
        q = Px(16, 22).line(2, 18, 12, 14, "wood", 2, 2).line(3, 14, 13, 18, "wood", 3, 2).outline()
        p.blit(q)
        p.blit(flame(Px(16, 22), 4, 7, k).outline())
        r = Px(16, 22)
        for x, y in ((3, 19), (7, 20), (11, 19.4)):
            r.ell(x, y, 2, 1.5, "stone", 1, 3)
        fr.append(p.blit(r.outline()))
    return fr, 7


@pic
def stone_lantern():
    p = Px(16, 28).s("""
        ......33
        .....3332
        ......22
        ....333322
        ..3333333322
        33333333333222
        .2222222222211
        ...33aaaa22
        ...3abbbba2
        ...3abbbba2
        ...3abbbba2
        ...33aaaa22
        ..3333333322
        ...22222211
        .....3322
        .....3322
        .....3322
        .....3322
        ....333222
        ..3333333222
        ..2222222111
        """.replace("a", "c").replace("b", "d"), "stone yellow", 1, 5)
    return p.dots([(4, 24), (3, 10), (5, 10), (11, 25)], "grass", 2).outline()


@pic
def paper_lantern():
    p = Px(16, 30).rect(2, 27, 8, 2, "wood", 2).rect(5, 2, 2, 25, "wood", 2).rect(5, 2, 1, 25, "wood", 3).rect(5, 2, 8, 2, "wood", 3).outline()
    q = Px(16, 30).ell(11, 10.5, 4, 5, "red", 1, 3)
    for y in (8, 11, 14):
        q.dots([(x, y) for x in range(7, 16) if (x, y) in q.p], "red", 1)
    q.rect(9, 5, 4, 1, "yellow", 1).rect(9, 15, 4, 1, "yellow", 1).dots([(10, 17), (11, 16), (12, 17), (11, 18)], "yellow", 2).ell(11, 10, 1.6, 2.4, "orange", flat=3)
    return p.blit(q.outline())


@pic
def string_lights():
    fr = []
    cols = ["red", "yellow", "teal", "orange", "purple"]
    for k in range(2):
        p = Px(32, 14)
        for x in range(32):
            p.dot(x, 1 + round(5 * (1 - ((x % 16) - 7.5) ** 2 / 56)), "ink", 1)
        for i, x in enumerate((1, 5, 9, 13, 18, 22, 26, 30)):
            y = 2 + round(5 * (1 - ((x % 16) - 7.5) ** 2 / 56))
            r = cols[i % 5]
            q = Px(32, 14).ell(x, y + 2, 1.3, 1.8, r, 2 if (i + k) % 2 else 1, 3 if (i + k) % 2 else 2).outline()
            p.blit(q)
        fr.append(p)
    return fr, 2


@pic
def candle():
    fr = []
    for k in range(3):
        p = Px(16, 18).s("""
            ..3322
            .333222
            ..3322
            ..3322
            ..3322
            ..3322
            22322222
            """.replace("22322222", "..2222"), "white", 4, 6)
        p.ell(7.5, 14, 5, 2, "yellow", 1, 2).ell(7.5, 13.4, 3.4, .9, "yellow", flat=3).rect(6, 11, 4, 3, "white", 2).rect(6, 11, 1, 3, "white", 3)
        p.dots([(13, 13), (14, 12), (14, 13), (13, 12)], "yellow", 1).dot(7, 5, "ink", 0)
        p.s([".2\n.3\n232\n.3", "2.\n.3\n232\n.3", ".2.\n.32\n232\n.3"][k], "orange", 6, 1).dot(7, 4, "yellow", 3)
        fr.append(p.outline())
    return fr, 6


# -- rugs (flat, as big as the footprint) ----------------------------------------------
def rug(w, h, f):
    p = Px(w, h)
    for y in range(h):
        for x in range(w):
            c = f(x, y, min(x, w - 1 - x, y, h - 1 - y))
            if c:
                p.dot(x, y, *c)
    return p


@pic
def picnic_rug():
    return rug(48, 32, lambda x, y, d: ("white", 2) if d == 0 and (x + y) % 2 else None if d == 0 else
               ("red", 3) if d == 1 else ("red", 1 + ((x // 5 + y // 5) % 2 == 0)) if (x // 5) % 2 and (y // 5) % 2 else
               ("red", 2) if (x // 5) % 2 else ("red", 3) if (y // 5) % 2 else ("white", 2))


@pic
def round_rug():
    def f(x, y, d):
        r = math.hypot(x - 15.5, y - 15.5)
        return None if r > 15.6 else ("wood", 1) if r > 14.7 else (("teal", 2) if r > 12 else ("sand", 3) if r > 10.4 else ("orange", 2) if r > 7.4 else
                                                                  ("sand", 3) if r > 6 else ("teal", 2) if r > 2.6 else ("sand", 3))
    return rug(32, 32, f)


@pic
def shell_rug():
    def f(x, y, d):
        a = math.atan2(x - 15.5, 30 - y)
        r = math.hypot(x - 15.5, 30 - y)
        if y > 29 or r > 29 - 2.2 * abs(math.sin(a * 9)) - 6 * (abs(a) > 1.05) or abs(a) > 1.15:
            return ("pink", 2) if y in (28, 29, 30) and abs(x - 15.5) < 5 else None
        edge = r > 26 - 2.2 * abs(math.sin(a * 9))
        return ("pink", 1) if edge else ("pink", 2) if abs(math.sin(a * 9)) < .35 else ("white", 2) if 17 < r < 20 else ("pink", 3)
    return rug(32, 32, f).outline(("pink", 0))


@pic
def leaf_rug():
    def f(x, y, d):
        u, v = (x + (31 - y)) / 2, (x - (31 - y)) / 2  # along the diagonal, and across
        w = 9.6 * math.sin(max(0, min(1, (u - 2) / 28)) * math.pi) ** .75
        if abs(v) > w:
            return ("grass", 1) if abs(v) < .8 and u < 5 else None
        return ("grass", 4) if abs(v) < .8 else ("grass", 1) if abs(v) > w - 1 else ("grass", 3) if int(u + abs(v) + 100) % 5 == 0 else ("grass", 2)
    return rug(32, 32, f)


@pic
def star_rug():
    p = Px(32, 32)
    for rad, inner, c in ((15.6, 8, ("purple", 0)), (14, 7, ("purple", 1)), (11.6, 5.8, ("yellow", 2)), (10, 5, ("purple", 2))):
        pts = []
        for i in range(10):
            a, r = -math.pi / 2 + i * math.pi / 5, rad if i % 2 == 0 else inner
            pts.append((16 + r * math.cos(a), 17 + r * math.sin(a)))
        p.poly(pts, *c)
    for x, y in ((16, 12), (12, 16), (20, 17), (16, 20)):
        p.dots([(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "yellow", 3)
    return p


FOOT = "..3..3..3\n..3..33.3\n.33..33.33\n.33.333.33\n..33333333\n..3333333\n...333333\n...33333\n....333\n....333\n.....3"


@pic
def footprint_rug():
    p = rug(48, 32, lambda x, y, d: None if d == 0 and (x % 47 == 0 and y % 31 == 0) else ("forest", 0) if d == 0 else ("forest", 2) if d in (1, 2) else ("sand", 2) if d == 3 else ("sand", 3))
    for x, y in ((7, 5), (19, 15), (31, 5)):
        p.s(FOOT.replace("3", "c"), "sand forest", x, y)
    return p


@pic
def beach_towel():
    cols = [("water", 3), ("white", 3), ("yellow", 2), ("white", 3), ("red", 3), ("white", 3)]
    return rug(16, 32, lambda x, y, d: None if x in (0, 15) else (("white", 2) if x % 2 else None) if y in (1, 30) else None if y in (0, 31) else
               (cols[(y - 2) // 3 % 6][0], cols[(y - 2) // 3 % 6][1] - (x in (1, 14))))


# -- plants and garden --------------------------------------------------------------------
def pot(ramp, y=17, h=8):
    q = Px(16, 27).rect(2, y, 12, 2, ramp, 3).rect(2, y + 1, 12, 1, ramp, 2)
    for j in range(h - 2):
        w = 5 - j // 3
        for x in range(8 - w, 8 + w):
            q.dot(x, y + 2 + j, ramp, 3 if x == 8 - w else 1 if x > 5 + w else 2)
    return q.rect(4, y, 8, 1, "brown", 1).outline()


@pic
def potted_cactus():
    p = Px(16, 27).ell(7.5, 10, 3.2, 8, "forest", 1, 3).ell(2.6, 9, 1.5, 2.8, "forest", 1, 3).rect(3, 11, 3, 2, "forest", 2)
    p.ell(12.6, 7, 1.5, 3, "forest", 1, 3).rect(10, 9, 3, 2, "forest", 1)
    for x, y in ((6, 5), (8, 8), (6, 11), (9, 12), (8, 4), (7, 14)):
        p.dot(x, y, "sand", 3)
    p.s(".3.\n323\n.3", "pink", 6, 0)
    return p.outline().blit(pot("orange"))


@pic
def potted_flower():
    p = Px(16, 27)
    p.line(7, 17, 4, 9, "grass", 1).line(8, 17, 8, 6, "grass", 1).line(8, 17, 12, 10, "grass", 1)
    for x, y in ((4, 14), (11, 14), (7, 15), (5, 12), (10, 12)):
        p.ell(x, y, 1.8, 1.3, "grass", 1, 3)
    p.outline()
    for x, y, r in ((3.5, 7.5, "red"), (12, 8, "yellow"), (8, 4, "pink")):
        q = Px(16, 27)
        for i in range(5):
            a = i * 2 * math.pi / 5 - 1.57
            q.ell(x + 1.9 * math.cos(a), y + 1.9 * math.sin(a), 1.2, 1.2, r, 1, 3)
        p.blit(q.dot(round(x), round(y), "yellow" if r != "yellow" else "orange", 2).outline())
    return p.blit(pot("water"))


@pic
def bonsai():
    p = Px(16, 21).line(7, 15, 6, 11, "wood", 2, 2).line(6, 11, 9, 8, "wood", 2, 2).line(6, 11, 4, 9, "wood", 1)
    p.outline()
    for x, y, rx in ((4, 8, 3), (11.4, 7.6, 3.2), (7.5, 4, 4)):
        p.blit(Px(16, 21).ell(x, y, rx, 2.2, "forest", 1, 3).outline())
    return p.blit(Px(16, 21).rect(2, 15, 12, 3, "water", 1).line(2, 15, 13, 15, "water", 2).rect(3, 18, 2, 1, "water", 0).rect(11, 18, 2, 1, "water", 0).rect(4, 14, 8, 1, "grass", 2).outline())


@pic
def sunflower_vase():
    p = Px(16, 26).line(7, 18, 4, 8, "grass", 1).line(8, 18, 11, 6, "grass", 1).ell(6, 14, 1.6, 1, "grass", 2, 3).ell(11, 12, 1.6, 1, "grass", 2, 3).outline()
    for x, y in ((4.5, 7), (11, 5)):
        q = Px(16, 26)
        for i in range(8):
            a = i * math.pi / 4
            q.ell(x + 2.6 * math.cos(a), y + 2.6 * math.sin(a), 1, 1, "yellow", flat=2 + i % 2)
        p.blit(q.ell(x, y, 1.6, 1.6, "brown", 1, 3).outline())
    v = Px(16, 26).s("..3333\n..2222\n.322221\n32222221\n32222221\n32222221\n.322221\n..2221", "teal", 4, 16)
    return p.blit(v.s("w.w\n.w", "ink", 6, 20).outline())


@model
def flower_box(v):
    v.box(1, 4, 0, 30, 9, 7, "wood", 2).box(2, 5, 6, 28, 7, 1, "brown", 0)
    v.paint("1" * 28, "wood", 2, 3)
    cols = ["red", "yellow", "pink", "purple", "white", "orange"]
    for i, x in enumerate(range(4, 30, 4)):
        for j, y in enumerate((6, 10)):
            v.ball(x + j * 1.4, y, 7.6, 2, 1.6, 1.6, "grass", 2)
        r = cols[i % 6]
        v.ball(x + (i % 2), 7 + (i % 2) * 2, 10.6 + (i % 3), 1.6, 1.4, 1.5, r, 2)


@model
def garden_gnome(v):
    """A hyrax gnome, naturally."""
    v.cyl(7.5, 7.5, 0, 4.4, 8, "water", 2, r2=3.4)
    v.box(4, 3, 3, 8, 1, 1, "wood", 1)
    for q in (-1, 1):
        v.ball(7.5 + q * 2.4, 4.4, 1, 2, 2.4, 1.4, "wood", 1)
        v.ball(7.5 + q * 4, 6, 5.6, 1.4, 1.6, 2, "water", 2)
    v.ball(7.5, 6.6, 10, 3.8, 3.6, 3.2, "brown", 3)
    v.ball(7.5, 4.2, 8, 3, 1.8, 2.6, "white", 2)
    v.cyl(7.5, 7.4, 12, 4.2, 10, "red", 2, r2=.6)
    for q in (0, 1):
        face(v, 6 + q * 3, 0, 11)
    face(v, 7.5, 0, 10)


@pic
def bird_bath():
    p = Px(16, 25).ell(7.5, 21.5, 5, 2.2, "stone", 1, 3).rect(6, 12, 4, 9, "stone", 2).rect(6, 12, 1, 9, "stone", 4).rect(9, 12, 1, 9, "stone", 1)
    p.ell(7.5, 10.5, 7, 3.4, "stone", 1, 3).ell(7.5, 9, 7, 2.6, "stone", flat=3).ell(7.5, 9, 5.6, 1.7, "water", flat=3).dots([(5, 9), (6, 9), (9, 8), (10, 8)], "water", 4)
    p.outline()
    b = Px(16, 25).s(".33\n3x33\n33333.2\n.33333\n..22", "red", 8, 2).dot(7, 4, "yellow", 2).outline()
    return p.blit(b)


@pic
def scarecrow():
    p = Px(16, 32).rect(7, 4, 2, 27, "wood", 2).rect(7, 4, 1, 27, "wood", 3).rect(0, 14, 16, 2, "wood", 2).outline()
    b = Px(16, 32).rect(3, 13, 10, 9, "red", 2).rect(1, 13, 14, 4, "red", 2).bevel()
    for y in (15, 18, 21):
        for x in range(1, 15):
            if (x, y) in b.p:
                b.dot(x, y, "red", 1)
    b.rect(6, 13, 1, 9, "water", 2).rect(9, 13, 1, 9, "water", 2).rect(5, 19, 6, 5, "water", 1).dots([(3, 22), (5, 24), (7, 24), (9, 24), (11, 22), (0, 15), (0, 17), (15, 15), (15, 17)], "yellow", 2)
    p.blit(b.outline())
    h = Px(16, 32).ell(7.5, 8.6, 3.8, 3.4, "sand", 1, 3).dots([(6, 8), (9, 8)], "ink", 0).s("0...0\n.000", "wood", 5, 10).outline()
    p.blit(h)
    return p.blit(Px(16, 32).rect(5, 1, 6, 4, "yellow", 1).rect(2, 5, 12, 1, "yellow", 1).rect(5, 1, 2, 3, "yellow", 2).rect(5, 4, 6, 1, "red", 1).line(2, 5, 7, 5, "yellow", 2).outline())


@model
def wooden_fence(v):
    for x in (0, 11):
        v.box(x + 1, 7, 0, 3, 3, 13, "wood", 2).box(x + 2, 8, 13, 1, 1, 1, "wood", 3)
    v.box(0, 7, 4, 16, 2, 2, "wood", 3).box(0, 7, 9, 16, 2, 2, "wood", 3)


@model
def stone_fence(v):
    v.box(0, 5, 0, 16, 6, 9, "stone", 1)
    for i, (x, z, w) in enumerate(((0, 0, 5), (6, 0, 6), (13, 0, 3), (0, 4, 3), (4, 4, 6), (11, 4, 5))):
        v.paint("\n".join(["3" * w, "2" * w, "2" * (w - 1) + "1"]), "stone", x, z)
    for x, r in ((2, 2.6), (8, 3.2), (13.6, 2.4)):
        v.ball(x, 7.5, 8.6, r, 3, 2.2, "stone", 2)


@model
def garden_arch(v):
    for x in (1, 27):
        v.box(x, 4, 0, 1, 1, 26, "white", 2).box(x + 3, 4, 0, 1, 1, 26, "white", 2).box(x, 10, 0, 1, 1, 26, "white", 2).box(x + 3, 10, 0, 1, 1, 26, "white", 2)
        for z in range(3, 26, 5):
            v.box(x, 4, z, 4, 1, 1, "white", 2)
    X, Y, Z = v.X, v.Y, v.Z
    r = np_hyp(X - 15.5, (Z - 24) * 1.35)
    v.fill((r <= 15) & (r >= 12) & (Z >= 24) & (Y >= 4) & (Y <= 10), "white", 2)
    pts = [(2, 6, 6), (3, 4, 14), (1, 5, 21), (4, 5, 27), (8, 4, 32), (13, 5, 34), (19, 4, 34), (24, 5, 31), (28, 4, 27), (29, 5, 19), (28, 4, 11), (29, 5, 4)]
    for i, (x, y, z) in enumerate(pts):
        v.ball(x, y, z, 2.8, 2.4, 2.4, "grass", 2)
        if i % 2 == 0:
            v.ball(x + 1, y - 2, z + 1, 1.4, 1.2, 1.4, "pink" if i % 4 else "red", 2)


def np_hyp(a, b):
    import numpy as np
    return np.hypot(a, b)


@model
def hammock(v):
    for x in (1, 43):
        v.box(x, 6, 0, 4, 4, 18, "wood", 2)
        v.box(x - 1 if x > 9 else x, 3, 0, 5, 10, 2, "wood", 1)
    for i in range(5, 43):
        k = (i - 24) / 19
        z = round(6 + 9 * k * k)
        w = round(5.4 * (1 - k ** 4)) + 1
        for j in range(-w, w):
            up = abs(j) // 3
            v.box(i, 8 + j, z + up, 1, 1, 2, ("orange", "yellow", "red", "yellow")[(i // 4) % 4], 2)
    v.ball(35, 8, 13, 3.4, 4, 2, "white", 2)


@pic
def beach_umbrella():
    p = Px(16, 36)
    p.rect(7, 12, 2, 21, "wood", 3).rect(8, 12, 1, 21, "wood", 1).ell(7.5, 33, 4, 1.6, "sand", 1, 3).outline()
    q = Px(16, 36)
    for y in range(1, 13):
        w = 7 * math.sqrt(max(0, 1 - ((12 - y) / 11.5) ** 2)) + .3
        for x in range(16):
            d = (x - 7.5) / max(w, 1)
            if abs(d) <= 1:
                k = int((d + 1) * 2.5)
                q.dot(x, y, "red" if k % 2 == 0 else "white", (3 if d < -.3 else 2 if d < .5 else 1) if k % 2 == 0 else (3 if d < .3 else 1))
    for x in range(1, 15):
        if x % 3 == 0:
            q.dot(x, 12, None, 0)
    return p.blit(q.dot(7, 0, "yellow", 2).dot(8, 0, "yellow", 2).outline())


@pic
def sandcastle():
    p = Px(16, 25).s("""
        .......cc
        .......cccc
        .......cc
        .......2
        .....3.3.3
        .....33332
        .....33332
        .....3x332
        .....33332
        .3.3.33332.3.3
        .3333333223332
        .333233322x332
        .3x3233322.332
        .333333332.332
        .3333xx332.332
        333333xx33.3322
        33333xxxx333322
        33233xxxx332322
        23333xxxx333221
        """.replace("2.33", "2233").replace("33.33", "33233"), "sand red", 0, 3)
    p.ell(3, 22, 1.4, 1, "pink", 2, 3)
    return p.light(-0).outline()


@pic
def surfboard_stand():
    p = Px(16, 38)
    for y in range(1, 35):
        w = 5.4 * math.sin(max(0.02, min(1, (y - .5) / 34)) * math.pi) ** .6
        for x in range(16):
            if abs(x - 7.5) <= w:
                p.dot(x, y, *(("white", 3) if abs(x - 7.5) < 1 else ("yellow", 2) if 10 < y < 14 or 23 < y < 27 else ("teal", 3 if x < 5 else 1 if x > 10 else 2)))
    p.outline()
    return p.blit(Px(16, 38).rect(1, 30, 14, 2, "wood", 3).rect(1, 31, 14, 1, "wood", 1).rect(1, 32, 2, 5, "wood", 2).rect(13, 32, 2, 5, "wood", 1).outline())


@model
def picnic_table(v):
    for y in (2, 26):
        v.box(1, y, 5, 30, 4, 2, "wood", 3)
        for x in (4, 26):
            v.box(x, y + 1, 0, 2, 2, 5, "wood", 1)
    for x in (4, 26):
        v.box(x, 9, 0, 2, 14, 8, "wood", 1)
    v.box(1, 9, 8, 30, 14, 2, "wood", 2)
    planks(v, 1, 9, 30, 14, step=4)
    for x in range(10, 22):
        for y in range(9, 23):
            v.paint_top("d" if (x // 2 + y // 2) % 2 else "g", "ink white red", x, y)
    for x in range(10, 22):
        v.paint("h\ng", "ink white red", x, 8)


# -- tabletop -----------------------------------------------------------------------------
@pic
def tea_set():
    p = Px(16, 16).ell(7.5, 12.5, 7, 2.2, "wood", 2, 4).outline()
    t = Px(16, 16).ell(5.5, 7, 3.6, 3.6, "white", 1, 3).rect(4, 2, 3, 1, "white", 2).dots([(5, 1)], "water", 1).dots([(9, 6), (10, 5), (10, 4)], "white", 2).dots([(1, 5), (0, 6), (0, 7), (1, 8)], "white", 1)
    p.blit(t.dots([(4, 7), (6, 7), (5, 6), (5, 8)], "water", 2).outline())
    return p.blit(Px(16, 16).s("3333\n2aa1\n.21", "white wood", 10, 10).outline())


@pic
def cake_stand():
    p = Px(16, 22).ell(7.5, 19, 4, 1.5, "white", 0, 2).rect(7, 14, 2, 5, "white", 1).ell(7.5, 13, 6.6, 2, "white", flat=1).ell(7.5, 12.4, 6.6, 1.8, "white", flat=3).outline()
    c = Px(16, 22).rect(3, 6, 10, 6, "pink", 3).rect(3, 9, 10, 1, "red", 2).rect(3, 10, 10, 2, "sand", 2).ell(7.5, 6, 5, 1.6, "pink", flat=3).rect(11, 7, 2, 5, "pink", 2)
    for x in (4, 7, 10):
        c.dots([(x, 7), (x, 8)], "white", 3)
    return p.blit(c.ell(7.5, 4, 1.4, 1.4, "red", 1, 3).outline())


@pic
def fruit_bowl():
    p = Px(16, 18)
    for x, y, r in ((4.6, 6, "red"), (10.6, 6, "orange"), (7.6, 3.8, "grass")):
        p.blit(Px(16, 18).ell(x, y, 2.6, 2.5, r, 1, 3).outline())
    p.blit(Px(16, 18).s("33333332\n.3322222\n...221", "yellow", 6, 7).outline())
    return p.blit(Px(16, 18).s("33333333333333\n.222222222221\n.222222222221\n..2222222211\n...22222211\n....111111", "wood", 1, 10).outline())


# -- work --------------------------------------------------------------------------------
@model
def workbench(v):
    legs(v, 2, 3, 29, 14, 9, s=3)
    v.box(4, 5, 2, 24, 8, 1, "wood", 1)
    v.box(1, 2, 9, 30, 13, 3, "wood", 3)
    planks(v, 1, 2, 30, 13, step=4)
    v.box(1, 14, 12, 30, 1, 10, "wood", 1)
    v.sheet("333\n333\n.2.\n.2.\n.2", "stone", 4, 13, 14, 1).sheet("3..3\n3..3\n.33.\n.2..\n.2..", "stone", 10, 13, 14, 1).sheet("333333\n232323", "stone", 17, 13, 16, 1)
    v.sheet("22\n22\n22", "red", 25, 13, 14, 1)
    v.box(20, 5, 12, 7, 5, 2, "sand", 1).cyl(6, 6, 12, 2, 3, "red", 2).box(1, 1, 8, 4, 2, 4, "stone", 2)


@model
def kitchen_stove(v):
    v.rbox(1, 2, 0, 14, 13, 13, "red", 2)
    v.box(1, 2, 13, 14, 13, 1, "stone", 3)
    v.paint("1111111111\n1wwwwwwww1\n1hhiihhhi1\n1hihhihhh1\n1111111111".replace("w", "3"), "stone water orange", 3, 2)
    v.paint("a.a..a.a".replace("a", "d"), "ink yellow", 4, 9)
    v.box(1, 13, 13, 14, 2, 5, "red", 2)
    v.cyl(4, 5, 14, 2, 1, "ink", 0).cyl(11, 5, 14, 2, 1, "ink", 0)
    v.cyl(11, 7, 14, 2.6, 5, "teal", 2).cyl(11, 7, 19, 1, 1, "teal", 3).box(7, 6, 17, 2, 1, 1, "wood", 1)
    v.cyl(4, 13, 18, 1.4, 11, "stone", 1)


@model
def loom(v):
    for x in (1, 28):
        v.box(x, 3, 0, 3, 10, 3, "wood", 2).box(x, 10, 0, 3, 3, 24, "wood", 2)
    v.box(1, 10, 21, 30, 3, 3, "wood", 3).hcyl(4, 5, 6, 1.6, 24, "wood", 2)
    for x in range(5, 27):
        for z in range(7, 21):
            r = ("sand", 3 if x % 2 else 1) if z > 14 else (("teal", 2), ("white", 2), ("red", 2), ("yellow", 2))[(z - 7) // 2 % 4]
            v.box(x, 10, z, 1, 1, 1, *r)
    v.box(4, 9, 14, 24, 1, 1, "wood", 3)
    v.ball(6, 4, 1.8, 2, 2, 2, "red", 2).ball(11, 3, 1.4, 1.6, 1.6, 1.6, "teal", 2)


@model
def furnace(v):
    v.cyl(7.5, 8, 0, 6.8, 13, "stone", 1, ry=6.4)
    v.ball(7.5, 8, 12, 6.6, 6.2, 6, "stone", 1, 12)
    v.cyl(7.5, 9, 17, 2.4, 8, "stone", 1)
    v.cyl(7.5, 9, 25, 3, 2, "stone", 2)
    v.paint("..0000..\n.0hhhh0.\n0hhmmhh0\n0hmmmmh0\n0hmnnmh0\n00000000".replace("h", "g").replace("m", "h").replace("n", "m"), "ink red orange yellow", 4, 2)
    for x, z in ((2, 9), (6, 10), (11, 10), (12, 6), (3, 13), (9, 14)):
        v.paint("00", "stone", x, z)


@model
def piano(v):
    v.box(1, 7, 0, 30, 8, 20, "wood", 1)
    v.rbox(0, 6, 20, 32, 10, 2, "wood", 2)
    v.box(1, 2, 8, 30, 5, 2, "wood", 2)
    v.box(2, 3, 0, 2, 2, 8, "wood", 1).box(28, 3, 0, 2, 2, 8, "wood", 1)
    v.box(3, 3, 10, 26, 3, 1, "white", 2)
    for x in range(3, 29):
        if x % 3 == 2:
            v.box(x, 4, 11, 1, 2, 1, "ink", 0)
    v.sheet("333333333\n313131133\n333333333\n311313313", "white", 11, 6, 13, 1)
    v.cyl(5, 10, 22, 1, 4, "white", 2).ball(5, 10, 27, .8, .8, 1, "yellow", 2)


@model
def drum_kit(v):
    v.hcyl(15.5, 4, 7, 6.6, 8, "red", 2, "y")
    X, Y, Z = v.X, v.Y, v.Z
    v.fill((np_hyp(X - 15.5, Z - 7) <= 6) & (Y == 3), "white", 2)
    v.fill((np_hyp(X - 15.5, Z - 7) <= 6.9) & (np_hyp(X - 15.5, Z - 7) > 5.7) & (Y == 3), "yellow", 1)
    v.sheet(".33.33\n3333333\n3333333\n.33333\n..333\n...3", "teal", 12, 2, 4, 1)
    v.cyl(5, 9, 5, 3.8, 5, "red", 2).cyl(5, 9, 10, 3.6, 1, "white", 2)
    v.cyl(26, 9, 5, 3.8, 6, "red", 2).cyl(26, 9, 11, 3.6, 1, "white", 2)
    for x, y in ((3, 8), (7, 10), (24, 8), (28, 10)):
        v.box(x, y, 0, 1, 1, 5, "stone", 2)
    v.cyl(12, 9, 14, 3, 3, "red", 2).cyl(19, 9, 14, 3, 3, "red", 2).cyl(12, 9, 17, 2.8, 1, "white", 2).cyl(19, 9, 17, 2.8, 1, "white", 2)
    for x in (3, 28):
        v.box(x, 13, 0, 1, 1, 20, "stone", 2).cyl(x, 13, 20, 3, 1, "yellow", 2, ry=2.4)


@pic
def guitar_stand():
    p = Px(16, 30).line(3, 28, 7, 20, "ink", 1, 2).line(12, 28, 8, 20, "ink", 1, 2).outline()
    q = Px(16, 30).ell(7.5, 21.5, 5, 4.4, "orange", 1, 3).ell(7.5, 15.6, 3.8, 3.4, "orange", 1, 3).ell(7.5, 17.6, 1.5, 1.5, "ink", 0, 0)
    q.rect(7, 3, 2, 12, "brown", 1).rect(6, 1, 4, 3, "brown", 2).dots([(5, 1), (5, 3), (10, 1), (10, 3)], "yellow", 2).rect(6, 22, 4, 1, "brown", 0).line(7, 4, 7, 21, "white", 1)
    return p.blit(q.outline())


@model
def music_stand(v):
    v.cyl(7.5, 7.5, 0, 4, 1, "ink", 1).box(7, 7, 1, 2, 2, 12, "ink", 1)
    for i in range(9):
        v.box(2, 6 + i // 3, 12 + i, 12, 1, 1, "wood", 2)
    v.box(2, 4, 12, 12, 3, 1, "wood", 3)
    for i in range(1, 9):
        v.box(3, 5 + i // 3, 12 + i, 10, 1, 1, "white", 3)
    v.paint("0.00.0.00\n.........\n00.0.00.0", "ink", 3, 15)


@pic
def gramophone():
    p = Px(16, 27).rect(2, 18, 11, 7, "wood", 2).rect(2, 18, 11, 1, "wood", 3).rect(2, 24, 11, 1, "wood", 1).ell(7, 17.4, 5, 1.4, "ink", 0, 1).dots([(13, 21), (14, 21), (14, 20)], "yellow", 2)
    p.rect(5, 20, 5, 3, "yellow", 1).rect(6, 21, 3, 1, "yellow", 3).outline()
    q = Px(16, 27).line(5, 16, 5, 11, "yellow", 1, 2)
    q.ell(9, 6.4, 5.6, 5.4, "yellow", 1, 3).ell(9.6, 6.4, 3.6, 3.6, "orange", 0, 1).ell(9, 6.8, 1.4, 1.4, "red", 0, 0)
    return p.blit(q.outline())


@model
def bookcase(v):
    shelf_unit(v, 30, 28, levels=3, fill=lambda v, k, x, y, z, w, h: books(v, k, x, y, z, w, h, 2))
    v.box(0, 5, 27, 32, 11, 2, "wood", 3)
    v.ball(6, 9, 31, 2.4, 2.4, 2.4, "teal", 2).box(22, 8, 29, 6, 4, 2, "red", 2).box(23, 8, 31, 5, 4, 1, "sand", 2)


@model
def writing_desk(v):
    v.box(2, 3, 0, 8, 11, 9, "wood", 2).box(27, 3, 0, 2, 2, 9, "wood", 2).box(27, 12, 0, 2, 2, 9, "wood", 2)
    for z in (1, 5):
        v.paint("333333\n322221\n111111", "wood", 3, z).paint("2", "yellow", 6, z + 1)
    v.box(1, 2, 9, 30, 13, 2, "wood", 3)
    v.box(12, 4, 11, 8, 6, 1, "white", 2)
    v.paint_top("0000.0\n......\n000000\n......\n00000", "stone", 13, 4)
    v.cyl(24, 8, 11, 1.6, 3, "ink", 1).box(24, 8, 14, 1, 1, 6, "ice", 3)
    v.cyl(5, 11, 11, 2, 1, "teal", 2).box(5, 11, 12, 1, 1, 5, "teal", 2).cyl(5, 10, 16, 3.4, 4, "teal", 2, r2=2)


@pic
def globe():
    p = Px(16, 25).ell(7.5, 21.4, 5, 1.8, "wood", 1, 3).rect(7, 17, 2, 4, "wood", 2)
    for a in range(-100, 80, 5):
        p.dot(7.5 + 7 * math.cos(math.radians(a)), 9.5 + 7.4 * math.sin(math.radians(a)), "yellow", 1)
    p.ell(7, 9.4, 5.6, 5.6, "water", 1, 3)
    p.s("...22\n.22222\n..2222.2\n..222\n...22", "grass", 2, 6).s(".22\n222\n.2", "grass", 9, 10).dots([(6, 4), (7, 4), (8, 4)], "white", 3)
    return p.outline()


@model
def telescope(v):
    for x, y in ((3, 3), (12, 3), (7, 13)):
        for i in range(12):
            k = i / 11
            v.box(round(x + (7 - x) * k), round(y + (8 - y) * k), i, 2, 2, 1, "wood", 2)
    for i in range(22):  # tube, aiming up and to the front
        y, z = 14 - i * .55, 12 + i * .62
        v.ball(7.5, y, z, 2 + (i > 15) * .7, 1.6, 2 + (i > 15) * .7, "yellow" if i in (0, 1, 8, 9, 20, 21) else "water", 1, None, same=i > 0)
    v.ball(7.5, 14 - 21.5 * .55, 12 + 21.5 * .62, 1.6, 1, 1.6, "ice", 2)


@model
def grandfather_clock(v):
    v.box(3, 6, 0, 10, 8, 4, "wood", 2).box(4, 7, 4, 8, 7, 16, "wood", 1).box(2, 5, 20, 12, 9, 11, "wood", 2)
    v.box(2, 5, 31, 12, 9, 2, "wood", 3).box(5, 6, 33, 6, 7, 1, "wood", 3)
    v.paint("..3333..\n.333333.\n333x3333\n333x3333\n333xx333\n33333333\n.333333.\n..3333..".replace("3", "d"), "ink sand", 4, 21)
    v.paint("000000\n000000\n0.22.0\n000200\n000200\n002220\n002220\n000200\n000000".replace("2", "h").replace(".", "0").replace("0", "a"), "wood ink yellow".replace("wood ink", "ink brown"), 5, 6)


# -- on the wall ----------------------------------------------------------------------------
def frame(w, h, f, wood=("wood", 2)):
    p = Px(w, h).rect(1, 1, w - 2, h - 2, *wood).rect(1, 1, w - 2, 1, wood[0], wood[1] + 1).rect(1, 1, 1, h - 2, wood[0], wood[1] + 1)
    q = Px(w - 6, h - 6)
    f(q)
    p.rect(2, 2, w - 4, h - 4, wood[0], wood[1] - 1)
    return p.blit(q, 3, 3).outline()


@pic
def painting_bay():
    def f(q):
        q.rect(0, 0, 26, 7, "orange", 3).ell(18, 6, 3, 3, "yellow", 2, 3).rect(0, 7, 26, 6, "water", 2).rect(0, 7, 26, 1, "water", 3)
        q.dots([(17, 8), (18, 9), (19, 8), (18, 11), (16, 10), (20, 10), (5, 9), (9, 11)], "yellow", 3).poly([(0, 7), (4, 3), (10, 7)], "purple", 1)
        q.rect(0, 11, 9, 2, "sand", 2).s("..3\n..33\n..333\n22222\n.222", "white", 10, 4).rect(10, 7, 5, 1, "wood", 2)
    return frame(32, 19, f, ("yellow", 1))


def portrait(back, draw):
    return frame(16, 18, lambda q: (q.rect(0, 0, 10, 12, *back), draw(q)))


@pic
def painting_dino():
    return portrait(("sand", 2), lambda q: q.ell(4, 4, 3, 2.6, "grass", 1, 3).ell(7, 5, 2, 1.6, "grass", 1, 3).rect(2, 6, 4, 6, "grass", 2).dot(5, 3, "ink", 0).dots([(1, 2), (0, 5), (1, 8)], "orange", 2))


@pic
def painting_seal():
    return portrait(("water", 2), lambda q: q.ell(4.5, 5, 3.4, 3.4, "ice", 1, 3).rect(2, 8, 6, 4, "ice", 2).dots([(3, 5), (6, 5)], "ink", 0).dots([(4, 7), (5, 7)], "ink", 0).dots([(2, 7), (7, 7)], "pink", 2))


@pic
def painting_hyrax():
    return portrait(("yellow", 2), lambda q: q.ell(4.5, 6, 3.6, 3, "brown", 1, 3).dots([(1, 3), (2, 3), (7, 3), (8, 3)], "brown", 2).rect(1, 9, 8, 3, "brown", 2).dots([(3, 6), (6, 6)], "ink", 0).dots([(4, 8), (5, 8)], "ink", 0).dots([(4, 9), (5, 9)], "white", 3))


@pic
def wall_clock():
    p = Px(16, 17).ell(7.5, 8, 6.4, 6.4, "teal", 1, 3).ell(7.5, 8, 4.8, 4.8, "white", flat=3)
    p.dots([(7, 4), (8, 4), (7, 12), (8, 12), (3, 8), (12, 8)], "stone", 1).line(7, 8, 7, 5, "ink", 0).line(7, 8, 10, 9, "ink", 0).dot(7, 8, "red", 2)
    return p.outline()


@pic
def wall_shelf():
    p = Px(32, 18).rect(1, 12, 30, 2, "wood", 3).rect(1, 13, 30, 1, "wood", 2).rect(4, 14, 2, 3, "wood", 1).rect(26, 14, 2, 3, "wood", 1).outline()
    for x, h, r in ((3, 7, "red"), (5, 8, "teal"), (7, 6, "yellow")):
        p.blit(Px(32, 18).rect(x, 12 - h, 2, h, r, 2).rect(x, 12 - h, 1, h, r, 3))
    p.blit(Px(32, 18).ell(16, 8.4, 3, 2.8, "pink", 1, 3).outline()).blit(Px(32, 18).rect(23, 8, 5, 4, "orange", 2).ell(25, 5.4, 3, 2.6, "grass", 2, 4).outline())
    q = Px(32, 18).dots([(x, y) for x in range(2, 10) for y in range(3, 12)], "ink", 0)
    q.p = {k: v for k, v in q.p.items() if k not in p.p and any((k[0] + a, k[1] + b) in p.p and p.p[k[0] + a, k[1] + b][0] in ("red", "teal", "yellow") for a, b in ((0, 1), (1, 0), (-1, 0)))}
    return p.blit(q)


@pic
def trophy_fish():
    p = Px(32, 18).ell(15.5, 9, 14.4, 7.4, "wood", 1, 2)
    p.ell(15.5, 9, 13, 6, "wood", flat=2)
    q = Px(32, 18).ell(17, 8.6, 8, 3.6, "water", 1, 3)
    for (x, y), v in list(q.p.items()):
        if y > 9:
            q.dot(x, y, "white", 2 if y < 12 else 1)
    q.s("33\n333\n.333\n..33\n.333\n333\n33", "water", 4, 5).s("..33\n.3333\n333333", "water", 14, 3).dots([(22, 7), (22, 8)], "ink", 0).dot(21, 7, "white", 3).line(19, 7, 19, 11, "water", 1)
    return p.outline().blit(q.outline()).rect(12, 14, 7, 2, "yellow", 2)


@pic
def wreath():
    p = Px(16, 17)
    for i in range(14):
        a = i * math.pi / 7
        p.ell(7.5 + 4.8 * math.cos(a), 7.5 + 4.8 * math.sin(a), 1.9, 1.9, "forest" if i % 2 else "grass", 1, 3)
    for a in (.4, 2.2, 3.4, 5.2):
        p.dots([(7.5 + 5 * math.cos(a), 7.5 + 5 * math.sin(a)), (8.5 + 5 * math.cos(a), 7.5 + 5 * math.sin(a))], "red", 2)
    return p.outline().blit(Px(16, 17).s("33.33\n33333\n.222\n22.22\n2...2", "red", 5, 10).outline())


@pic
def mirror():
    p = Px(16, 21).ell(7.5, 10, 6.4, 8.8, "yellow", 1, 2).ell(7.5, 10, 4.8, 7.2, "ice", flat=2)
    for (x, y), v in list(p.p.items()):
        if v[0] == "ice" and (x + y) % 11 in (2, 3, 5):
            p.dot(x, y, "ice", 3)
        elif v[0] == "ice" and x + y > 20:
            p.dot(x, y, "ice", 1)
    return p.s("2.3.2\n.333", "yellow", 5, 0).outline()


# -- bathroom, bedroom, toys --------------------------------------------------------------------
@model
def bathtub(v):
    for x in (4, 26):
        for y in (3, 11):
            v.ball(x, y, 1, 1.4, 1.4, 1.4, "yellow", 1)
    v.rbox(1, 1, 2, 30, 14, 9, "white", 1, 3)
    v.rbox(3, 3, 6, 26, 10, 6, None, 0, 3)
    v.rbox(3, 3, 6, 26, 10, 4, "water", 3, 3)
    for x, y, r in ((7, 8, 2.6), (11, 6, 2), (10, 10, 2.4), (5, 11, 1.8), (15, 9, 1.6)):
        v.ball(x, y, 10, r, r, r * .8, "white", 2)
    v.box(27, 7, 11, 2, 2, 5, "yellow", 1).box(24, 7, 15, 4, 2, 1, "yellow", 2)
    v.ball(20, 7, 10.6, 1.8, 1.6, 1.4, "yellow", 2).ball(21, 6, 12.4, 1.2, 1.2, 1.2, "yellow", 2)
    v.paint_top("d", "ink orange", 21, 5)


@model
def hot_tub(v):
    v.cyl(15.5, 15.5, 0, 15, 9, "wood", 2, smooth=True)
    X, Y, Z = v.X, v.Y, v.Z
    r = np_hyp(X - 15.5, Y - 15.5)
    v.r[(r <= 12.4) & (Z >= 6)] = -1
    v.fill((r <= 12.4) & (Z == 6), "water", 2)
    import numpy as np
    a = np.arctan2(Y - 15.5, X - 15.5)
    v.t[(v.r >= 0) & (r > 13.6) & ((a * 9).astype(int) % 2 == 0)] = 1
    for x, y, q in ((9, 12, 2), (19, 9, 1.6), (22, 18, 2.4), (11, 21, 1.8), (16, 16, 1.4), (15, 24, 1.6)):
        v.paint_top("44\n44" if q > 1.7 else "4", "water", x, y)
    v.paint_top("33.\n.333\n..3", "water", 13, 11).paint_top("333\n.3", "water", 7, 17)
    v.box(20, 1, 9, 6, 4, 2, "red", 2).ball(5, 25, 10, 2, 2, 2, "yellow", 2)


@model
def bunk_bed(v):
    for x in (1, 28):
        for y in (2, 27):
            v.box(x, y, 0, 3, 3, 31, "wood", 2)
    for z, r in ((3, "red"), (19, "water")):
        v.box(2, 3, z, 28, 26, 2, "wood", 2)
        v.box(3, 4, z + 2, 26, 24, 2, r, 2)
        v.ball(15.5, 24, z + 5, 8, 2.4, 1.6, "white", 2)
        v.box(3, 18, z + 4, 26, 2, 1, "white", 2)
    v.box(2, 2, 24, 28, 1, 2, "wood", 3)
    for z in range(2, 24, 4):
        v.box(22, 1, z, 6, 1, 1, "wood", 3)
    v.box(21, 1, 0, 1, 1, 25, "wood", 2).box(27, 1, 0, 1, 1, 25, "wood", 2)


@model
def toy_box(v):
    v.rbox(1, 3, 0, 14, 11, 8, "water", 2)
    v.paint("..2..\n.222.\n22222\n.222.\n.2.2.", "yellow", 5, 1)
    v.box(2, 4, 7, 12, 8, 1, "ink", 0)
    v.box(1, 13, 8, 14, 2, 8, "water", 3)
    v.ball(4.6, 7, 9, 2.6, 2.6, 2.6, "red", 2).ball(11, 8, 9, 2.4, 2.4, 3, "brown", 3).ball(9.4, 8, 12.6, .9, .9, .9, "brown", 3).ball(12.8, 8, 12.6, .9, .9, .9, "brown", 3)
    face(v, 10, 0, 10), face(v, 12, 0, 10)
    v.box(7, 6, 8, 2, 2, 5, "yellow", 2)


@views
def plush_pile(rot):
    h, s, d = beast("hyrax", "brown", rot % 2 * 0, tone=1), beast("seal", "ice", 0), beast("dino", "grass", 0)
    ball = Px(16, 18).ell(4, 4, 2.6, 2.6, "red", 1, 3).outline()
    if rot % 2 == 0:
        return Px(32, 25).blit(d, 8, 0).blit(h, 0, 8).blit(s, 17, 7).blit(ball, 11, 16)
    return Px(16, 34).blit(d, 0, 0).blit(s, 0, 9).blit(h, 0, 19).blit(ball, 10, 26)


@model
def festival_stall(v):
    v.box(1, 3, 0, 30, 9, 9, "wood", 2).box(0, 2, 9, 32, 11, 2, "wood", 3)
    for x in range(3, 29, 6):
        v.paint("3333\n2332\n.22.", "red" if x % 12 == 3 else "yellow", x, 5)
    for x in (1, 29):
        v.box(x, 3, 11, 2, 2, 14, "wood", 2).box(x, 12, 11, 2, 2, 17, "wood", 1)
    for x in range(0, 32):
        r = ("red", 2) if (x // 4) % 2 == 0 else ("white", 2)
        for y in range(1, 15):
            v.box(x, y, 24 + (y - 1) // 3, 1, 1, 2, *r)
        v.box(x, 1, 22 + (x % 4 in (0, 3)), 1, 1, 3, *r)
    for x, r in ((5, "orange"), (9, "red"), (13, "yellow")):
        v.ball(x, 7, 12, 1.8, 1.8, 1.8, r, 2)
    v.cyl(20, 7, 11, 2.4, 4, "teal", 2).cyl(26, 7, 11, 2, 3, "pink", 2)


@views
def pumpkin_lantern(rot):
    p = Px(16, 17)
    for x, rx in ((3.4, 2.6), (11.6, 2.6), (5.4, 3), (9.6, 3), (7.5, 2.6)):
        p.ell(x, 9.5, rx, 5.6, "orange", 1, 3)
    p.dots([(4, 7), (4, 8), (3, 9), (3, 10), (11, 7), (12, 9), (12, 10), (11, 11)], "orange", 0)
    p.outline()
    p.blit(Px(16, 17).s(".22\n.12\n2112\n.11.2", "grass", 6, 1).outline())
    if rot % 4 != 2:
        dx = {0: 0, 1: 3, 3: -3}[rot]
        f = Px(16, 17).s("""
            .3..3.
            33..33
            ......
            3....3
            333333
            .3..3
            """, "yellow", 5 + dx, 8)
        for x, y in list(f.p):
            if (x, y) in p.p and p.p[x, y][0] == "orange":
                p.dot(x, y, "yellow", 3)
                if (x, y - 1) not in f.p and p.p[x, y - 1][0] == "orange":
                    p.dot(x, y - 1, "red", 0)
    return p


@pic
def snow_lantern():
    p = Px(16, 25)
    for x, y in ((3, 21), (7.5, 21.6), (12, 21), (5, 17.6), (10, 17.6), (7.5, 14)):
        p.blit(Px(16, 25).ell(x, y, 2.7, 2.5, "white", 0, 3).outline(("water", 1)))
    p.blit(Px(16, 25).ell(7.5, 19, 2.6, 2.6, "orange", flat=3).ell(7.5, 19.4, 1.4, 1.6, "yellow", flat=3).outline(("orange", 1)))
    q = Px(16, 25).ell(7.5, 10, 2.8, 2.6, "white", 0, 3).outline(("water", 1))
    return p.blit(q)


@pic
def star_projector():
    fr = []
    for k in range(4):
        p = Px(16, 24).rect(4, 20, 8, 2, "ink", 1).ell(7.5, 17, 4.6, 3.8, "purple", 1, 3).ell(7.5, 14.6, 2, 1, "yellow", flat=3).outline()
        for i, (x, y) in enumerate(((2, 6), (7, 2), (12, 5), (5, 9), (10, 10), (14, 9), (1, 11))):
            on = (i + k) % 4
            if on:
                p.dot(x, y, "yellow", 3)
            if on == 2:
                p.dots([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)], "yellow", 2)
        fr.append(p)
    return fr, 3


# -- building ----------------------------------------------------------------------------------
CACHE = {}


def sprites():
    """id -> {rot: ([Px], fps)}"""
    if CACHE:
        return CACHE
    import company  # noqa: F401
    import havens  # noqa: F401  its pieces register themselves above
    import keepsakes  # noqa: F401
    import understory  # noqa: F401
    assert set(M) | set(P) | set(V) == set(SIZES), set(SIZES) ^ (set(M) | set(P) | set(V))
    for k, s in SIZES.items():
        out = {}
        if k in V:
            for r in range(4):
                out[r] = ([V[k](r)], 0)
        elif k in M:
            v = Vox(s["w"] * 16, s["h"] * 16)
            M[k](v)
            n = s["rots"]
            for r in range(4 if n > 1 else 1):
                out[r] = ([v.render(r, squash=1 if "fence" in k else .75)], 0)
        else:
            q = P[k]()
            fr, fps = q if isinstance(q, tuple) else ([q], 0)
            out[0] = (fr, fps)
            if s["rots"] > 1:  # only flat rectangles
                out[1] = ([f.copy().rot90() for f in fr], fps)
                out[2], out[3] = out[0], out[1]
        CACHE[k] = out
    return CACHE


def build(add):
    for k, rots in sprites().items():
        w, h = SIZES[k]["w"] * 16, SIZES[k]["h"] * 16
        for r, (fr, fps) in rots.items():
            assert fr[0].w == (h if r % 2 else w), (k, r, fr[0].w)
            add(f"{k}_{r}", [f.img() for f in fr], 0, fr[0].h, fps)
