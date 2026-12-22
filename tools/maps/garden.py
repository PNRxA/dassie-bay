"""The Sunken Garden: what the founders planted before the sea came to live in it. An avenue leads from the bell rope
to the founders' bell; a ring path joins coral terraces, kelp wood, wreck and Marlow's beds around it."""
import numpy as np

from lib import Map, distance, smooth

W, H = 88, 64
AXIS = 44
FLOOR = "scdp"
# Wide enough for eight abreast in a hurry, or two having a chat.
WAYS = [[(44, 53), (44, 40), (44, 25)], [(44, 53), (30, 52), (18, 50)], [(18, 45), (27, 37), (25, 29), (17, 18)], [(17, 18), (30, 17), (44, 25)], [(44, 25), (58, 18), (70, 18)],
        [(70, 18), (79, 30), (70, 43)], [(70, 43), (59, 52), (44, 53)], [(27, 37), (35, 36), (44, 37)], [(44, 37), (57, 35), (70, 41)]]


def shape(m):
    f = np.zeros((H, W), bool)
    for x, y, rx, ry in ((44, 53, 11, 5.5), (44, 26, 13, 9.5), (17, 42, 13, 9), (17, 18, 13, 10.5), (70, 17, 14, 10), (70, 42, 13, 8.5)): f |= m.ellipse(x, y, rx, ry, .3)
    for i, w in enumerate(WAYS): f |= m.stroke(w, 9 if i == 0 else 6, .8)
    # Quiet corners, each with two ways in, so that nobody can be shut in by a neighbour who stops to think.
    for x, y, rx, ry in ((44, 10, 8, 3.6), (9, 55, 6, 4), (79, 55, 6, 4)): f |= m.ellipse(x, y, rx, ry, .2)
    for w in ([(28, 14), (33, 9), (44, 10)], [(44, 10), (54, 9), (59, 13)], [(8, 47), (6, 51), (9, 55)], [(9, 55), (17, 57), (24, 52)], [(80, 46), (82, 51), (79, 55)], [(79, 55), (71, 57), (64, 51)]): f |= m.stroke(w, 3.4, .3)
    room = m.rect(3, 5, W - 4, H - 5)
    f = smooth(f, 1) & room
    # Crumbs of rock with no top to speak of are floor.
    rock, body = ~f, np.zeros_like(f)
    for y, x in zip(*np.nonzero(rock[:-2, :-3] & rock[2:, 3:])): body[y:y + 3, x:x + 4] |= rock[y:y + 3, x:x + 4].all()
    f |= rock & ~body & room
    f |= m.rect(AXIS - 2, 54, AXIS + 2, 60)
    for _ in range(3):      # no slivers of rock too thin to have a face
        up, dn = np.roll(f, 1, 0), np.roll(f, -1, 0)
        f |= ~f & up & (dn | np.roll(f, -2, 0)) & room
    return f


def garden():
    m = Map("sunken_garden", "The Sunken Garden", W, H, "C", 77, "garden", underwater=True)
    m.region_key = {"X": "sunken_garden"}
    floor = shape(m)
    m.g[floor] = "s"
    near = lambda x, y, rx, ry, w=.3: m.ellipse(x, y, rx, ry, w) & floor
    coral, kelp, wreck, beds = near(16, 41, 15, 11), near(16, 18, 15, 12), near(71, 16, 16, 12), near(70, 42, 14, 10)
    m.fill(kelp & (m.noise.field(5, 2) > .36), "c", "s")
    m.fill(floor & ~kelp & (m.noise.field(6, 2) + np.clip(17 - np.abs(m.xx - AXIS) + 5 * m.noise.field(3), 0, 12) * -.035 > .66), "c", "s")
    for w in WAYS: m.keep |= m.stroke(w, 3.6) & floor
    # The coral grows on four shelves, one above the other, with ramps to weave up by.
    for row, (y, bend) in enumerate(((47, 2.4), (43, 2.0), (39, 1.6), (35, 1.2))):
        ramps = ((9, 21), (14, 25), (8, 19), (15, 99))[row]
        for x in range(4, 27 - row * 2):
            top = round(y - bend * (1 - ((x - 15) / 11) ** 2))
            if any(r <= x < r + 4 for r in ramps): m.keep[top - 1:top + 3, x] = True; continue
            if floor[top - 2:top + 5, x].all(): m.g[top:top + 2, x] = "C"
    lone = m.is_("C") & floor & ~np.roll(m.is_("C"), 1, 1) & ~np.roll(m.is_("C"), -1, 1)
    m.g[lone] = "s"

    # The founders' avenue, paved, and worn through where the sand has come back.
    wear = m.noise.field(3, 2)
    ragged = m.noise.field(2.6, 2)       # both edges crumble
    avenue = m.rect(AXIS - 2, 26, AXIS + 2, 60) & ((np.abs(m.xx - AXIS) < 2) | (ragged > .45)) | m.rect(AXIS - 3, 26, AXIS + 3, 60) & (ragged > .6) | near(AXIS, 25, 8.5, 5.6, 0)
    m.g[avenue & floor & ((wear < .7) | m.rect(AXIS - 2, 51, AXIS + 2, 60) & (wear < .82))] = "p"
    m.keep |= m.rect(AXIS - 2, 26, AXIS + 2, 60) & floor
    m.put("exit_sunken_garden", AXIS, 59); m.spot("entry", AXIS, 57); m.spot("bell_rope", AXIS + 3, 55)
    m.keep |= near(AXIS, 54, 8, 4, 0)

    # Dulse's stall beside the rope.
    m.put("bell_stall_obj", 49, 52); m.shade("bell_stall_obj", 49, 52); m.spot("counter", 50, 53); m.spot("home_dulse", 48, 54)
    m.put("crate_obj", 53, 52); m.put("barrel_obj", 53, 53); m.put("bench", 36, 52); m.put("coral_fan", 35, 51)

    # The bell, in a round of low walls and old beds.
    m.put("founders_bell", 43, 22); m.shade("founders_bell", 43, 22); m.spot("garden_bell", 44, 24, 2)
    for x, y in ((43, 47), (43, 40), (43, 33)): m.put("sunken_arch", x, y); m.shade("sunken_arch", x, y)
    for s in (-1, 1):
        for y in (49, 44, 42, 36):
            for k in (3, 4): m.put("stone_wall", AXIS + s * k, y) if floor[y, AXIS + s * k] and (y != 36 or k == 3) and not m.keep[y, AXIS + s * k] else None
        bx = AXIS + s * 9 - (s > 0)
        for y in (21, 29):
            m.fill(m.ellipse(bx + .5, y, 2.7, 1.6) & floor, "d", "scp")
            for dx, k in ((-1, "coral_fan"), (0, "anemone"), (1, "coral_fan_gold"), (2, "coral_fan_rose")):
                if m.g[y, bx + dx] == "d": m.put(k, bx + dx, y)
        m.put("bench", AXIS + s * 6 - (s > 0), 19)
    m.keep |= near(AXIS, 25, 6.5, 4.6, 0)

    # The wreck lies in a bowl of clean sand, its cargo down the slope.
    m.put("shipwreck", 68, 14); m.shade("shipwreck", 68, 14); m.spot("wreck", 71, 16, 2)
    for k, x, y in (("crate_obj", 65, 15), ("crate_obj", 66, 17), ("barrel_obj", 75, 15), ("barrel_obj", 77, 17), ("crate_obj", 78, 16), ("barrel_obj", 64, 13)): m.put(k, x, y)
    m.put("bones_decor", 76, 21); m.put("bones_decor", 61, 15)
    m.keep |= near(71, 18, 6, 2.6, 0)

    # Marlow's beds: tidy, walled, and weeded daily.
    x0, y0, x1, y1 = 64, 37, 76, 45
    for x in range(x0, x1 + 1):
        if x not in (69, 70, 71): m.put("stone_wall", x, y0)
        if x not in (69, 70, 71): m.put("stone_wall", x, y1)
    for y in range(y0 + 1, y1):
        if y not in (40, 41, 42): m.put("stone_wall", x0, y); m.put("stone_wall", x1, y)
    for x in (66, 67, 73, 74):
        for y in (39, 43):
            m.g[y, x] = "d"; m.put({66: "coral_branch", 67: "anemone", 73: "coral_fan_rose", 74: "coral_fan_gold"}[x], x, y)
    m.g[m.rect(66, 39, 67, 39) | m.rect(73, 39, 74, 39) | m.rect(66, 43, 67, 43) | m.rect(73, 43, 74, 43)] = "d"
    m.fill(m.rect(69, 36, 71, 46) | m.rect(63, 40, 77, 42), "p", "sc")
    m.keep |= m.rect(65, 38, 75, 44)
    m.spot("marlow_garden", 70, 41); m.spot("home_marlow", 68, 41)
    m.put("bench", 78, 39)

    # Kelp wood, with a clearing that the path goes round and not into.
    m.spot("kelp_wood", 17, 19); m.spot("coral_terraces", 24, 48)
    glade = m.ellipse(8, 14, 3.4, 2.4) & floor
    m.keep |= glade | m.stroke([(8, 14), (12, 11), (17, 12), (19, 17)], 1.8) & floor | m.stroke([(8, 14), (6, 19), (10, 25)], 1.8) & floor
    m.g[glade] = "s"
    m.put("shrine", 8, 13); m.put("glow_shroom", 6, 14); m.put("glow_shroom", 11, 14); m.put("bench", 6, 16)

    # Quiet corners.
    m.put("statue_founders", 43, 9); m.shade("statue_founders", 43, 9); m.put("bench", 39, 10); m.put("bench", 48, 10)
    m.put("bench", 8, 54); m.put("bubble_vent", 6, 56); m.put("bubble_vent", 12, 55); m.put("crystal_cluster", 5, 54)
    m.put("bench", 79, 54); m.put("crystal_cluster", 83, 54); m.put("anemone", 78, 56); m.put("anemone", 81, 56); m.put("bones_decor", 75, 56)
    for x, y in ((44, 10), (9, 55), (79, 55)): m.keep |= near(x, y, 3.4, 1.6, 0)

    m.region[m.is_(FLOOR)] = "X"
    m.seal(m.spots["entry"])
    m.region[m.is_("C")] = "."
    dress(m, coral, kelp, wreck, beds)
    return m


def dress(m, coral, kelp, wreck, beds):
    m.dressing = True
    floor = m.is_(FLOOR)
    edge, soft = distance(~floor, 8), m.noise.field(4, 2)
    plain = floor & ~coral & ~kelp & ~wreck & ~beds & ~m.is_("pd")
    m.scatter(kelp & ~m.is_("pd"), {"kelp_tall": 12, "boulder_mossy": 1}, .75, 2, on="sc")
    m.scatter(kelp, {"seaweed_patch": 6, "glow_shroom": 1}, .3, 2, on="sc")
    # Growth comes in clumps with bare sand between, so that a landmark or a passing fish stands out.
    tuft = m.noise.field(6, 2)
    m.scatter(coral & (tuft > .42), {"coral_tower": 4, "coral_fan": 2, "coral_fan_gold": 3, "coral_fan_rose": 3, "coral_branch": 3, "boulder_mossy": .7}, .6, 3, on="sc")
    m.scatter(coral & (tuft > .46), {"anemone": 4, "coral_patch": 5, "seaweed_patch": 1}, .4, 2, on="sc")
    m.scatter(wreck & (edge < 4) & (soft > .45), {"kelp_tall": 3, "boulder_mossy": 3, "coral_fan": 1, "coral_branch": 1}, .4, 3, on="sc")
    m.scatter(wreck & (tuft > .5), {"seaweed_patch": 3, "coral_patch": 1, "anemone": 1}, .16, 3, on="sc")
    m.scatter(beds & (tuft > .5), {"anemone": 3, "seaweed_patch": 3, "coral_patch": 2, "coral_fan_rose": 1}, .35, 2, on="sc")
    m.scatter(plain & (edge < 4) & (tuft > .48), {"kelp_tall": 4, "coral_fan": 1, "coral_fan_gold": 1.4, "coral_fan_rose": 1.4, "coral_branch": 1.4, "boulder_mossy": 2, "coral_tower": 1.4}, .5, 3, on="sc")
    m.scatter(plain & (tuft > .55), {"seaweed_patch": 5, "coral_patch": 3, "anemone": 2, "bubble_vent": .5}, .35, 2, on="sc")
    # The tops of the rocks are grown over too.
    solid = m.is_("C")
    top = solid & ~np.roll(~solid, -1, 0) & ~np.roll(~solid, -2, 0) & (m.yy > 1) & (m.yy < H - 1)
    rows = np.zeros_like(solid)
    for i in (3, 4, 5): rows[:-i] |= ~solid[i:]                # tall growth keeps clear of the ground behind it
    order = [(x, y) for y in range(2, H - 1) for x in range(1, W - 1) if top[y, x]]
    m.rng.shuffle(order)
    taken = []
    for x, y in order:
        if len(taken) > 330: break
        if any((a - x) ** 2 + (b - y) ** 2 < 6 for a, b in taken): continue
        roof = solid[max(0, y - 3):y + 1, x - 1:x + 2].all()
        kind = m.rng.choices(["kelp_tall", "coral_fan", "coral_fan_gold", "coral_fan_rose", "coral_branch", "seaweed_patch", "coral_patch"], [6 if roof else 0, .8, 1, 1, 1, 4, 3])[0]
        taken.append((x, y)); m.put(kind, x, y)


ALL = {"sunken_garden": garden}
