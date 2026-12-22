"""The ranch: a clover hollow ringed by trees, in three sizes."""
import numpy as np

from lib import Map, distance

NAMES = {1: "Clover Hollow", 2: "Clover Hollow, Wider", 3: "Clover Hollow, Widest"}
SIZE = {1: (30, 22), 2: (38, 26), 3: (46, 30)}


def ranch(tier):
    w, h = SIZE[tier]
    m = Map(f"ranch_{tier}", NAMES[tier], w, h, "C", 50 + tier, "ranch", outdoors=True)
    cx, gate = w // 2, h - 5
    # The hollow: a soft rectangle with two rows of rock face at the back.
    n = m.noise.field(6, 2) * 2 - 1
    inside = (np.abs((m.xx + .5 - w / 2) / (w / 2 - 3.2)) ** 4.5 + np.abs((m.yy + .5 - (h + 1) / 2) / ((h - 1) / 2 - 3.4)) ** 4.5 + n * .22) <= 1
    inside &= m.rect(3, 4, w - 4, gate)
    inside |= m.rect(cx - 1, gate - 2, cx + 1, h - 1)
    for _ in range(2):      # no slivers of rock too thin to have a face
        up, dn = np.roll(inside, 1, 0), np.roll(inside, -1, 0)
        inside |= ~inside & up & (dn | np.roll(inside, -2, 0))
    m.g[inside] = "m"
    m.fill(m.noise.field(5, 2) > .55, "g", "m")
    m.fill(m.rect(cx - 1, gate - 1, cx + 1, h - 1), "p")
    m.put("exit_ranch", cx, h - 2); m.spot("entry", cx, h - 4)

    # Buildings along the back wall, a yard of trodden earth before them.
    sx, sy = 5 + tier, 8 + (tier > 1)
    m.put("ranch_shed", sx, sy); m.shade("ranch_shed", sx, sy); m.spot("shed", sx + 1, sy + 1)
    nx = sx + 8 + tier
    m.put("ranch_nursery", nx, sy - 1); m.shade("ranch_nursery", nx, sy - 1); m.spot("nursery", nx + 1, sy)
    m.road([(sx + .5, sy + 1.7), (sx + 5, sy + 2.2), (nx + 2, sy + 1.3)], 2.4, "d", over="mg")
    m.road([(cx + .5, gate - 1), (cx, (gate + sy) / 2 + 1), (nx - 1, sy + 2)], 2.2, "d", over="mg")
    m.put("log_pile", sx + 5, sy - 1)

    # The pot has its own corner, with somewhere to sit.
    px, py = w - 9 - tier, h - 9
    m.put("big_pot", px, py); m.spot("pot", px, py + 1)
    m.put("bench", px + 3, py - 1); m.put("bench", px - 3, py - 1)
    m.fill(m.ellipse(px + .5, py, 3.2, 1.9), "d", "mg"); m.keep |= m.ellipse(px + .5, py, 4, 2.6)
    # The pasture stays open: that is where everybody comes running.
    pasture = (cx - 5 - tier, (sy + h) // 2 - (tier < 2) * 2 + (tier > 1))
    m.spot("pasture", *pasture, 2)
    m.keep |= m.ellipse(*pasture, 4 + tier, 2.4 + tier * .6)
    for x, y in [(cx + 4, h - 6)] + [(w - 10, sy + 2)] * (tier > 1) + [(6, h - 9)] * (tier > 2): m.put("feed_trough", x, y)
    for x, y in ((cx - 3, gate), (cx + 3, gate), (nx + 3, sy - 1), *[(w - 6, sy + 4)] * (tier > 1), *[(7, h - 7)] * (tier > 2)):
        if m.g[y, x] in "mgd" and not m.solid[y, x]: m.put("lamp_post", x, y)
    if tier > 1: m.put("shrine", w - 7, sy - 1); m.put("hay_bale", w - 11, sy - 1)
    if tier > 2: m.building("windmill", w - 15, sy); m.put("hay_bale", w - 18, sy); m.put("stump", 6, h - 11)

    # Clover, long grass and a few things to sleep against.
    rim, soft = distance(~inside, 8), m.noise.field(4, 2)
    m.scatter(inside & (rim < 4), {"flower_patch": 5, "tall_grass": 5, "fern_clump": 2}, .5, 1, on="mg")
    m.scatter(inside & (soft > .56), {"flower_patch": 5, "tall_grass": 2}, .5, 1, on="mg")
    m.scatter(inside & (rim > 1), {"boulder_mossy": 2, "stump": 1, "hay_bale": 1}, .02 + .006 * tier, 5, on="mg")
    # Trees all round, standing on the rock.
    m.dressing = True
    edge, tall = distance(inside, 8), {"oak_tree": 5, "birch_tree": 3, "pine_tree": 2}
    order = [(x, y) for y in range(1, h) for x in range(w) if not inside[y, x] and edge[y, x] <= 3 and (y > 2 or x % 2)]
    m.rng.shuffle(order)
    trees = []
    for x, y in order:
        low = y > h // 2       # nothing may lean over the gate or hide the grass behind it
        if abs(x - cx) < 4 and low or low and 1 < x < w - 2 and edge[y, x] < 2: continue
        if not low and edge[y, x] < 2 and inside[y + 1:y + 3, x].any(): continue
        if all((a - x) ** 2 + ((b - y) * 1.5) ** 2 >= 4.6 for a, b in trees):
            trees.append((x, y)); m.put(m.rng.choices(list(tall), list(tall.values()))[0], x, y)
    # Grass and ferns between them, where the rock shows no face.
    top = ~inside & ~np.roll(inside, -1, 0) & ~np.roll(inside, -2, 0) & (m.yy < h - 2) & (m.yy > 0)
    for x, y in order:
        if top[y, x] and not m.solid[y, x] and not m.used[y, x] and m.rng.random() < .62:
            m.put(m.rng.choice(["tall_grass", "fern_clump", "tall_grass", "flower_patch"]), x, y)
    return m


ALL = {f"ranch_{t}": (lambda t=t: ranch(t)) for t in SIZE}
