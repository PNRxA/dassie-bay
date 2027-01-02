"""Places added to the finished bay. They go in last, so that not one tree, rock or path that was there before moves:
people have built between them."""
import numpy as np

from lib import SIZES

LOOSE = {"flower_patch", "tall_grass", "fern_clump", "small_rock", "berry_bush", "gooseberry_bush", "blueberry_wild", "raspberry_bush", "stump", "clay_mound", "hay_bale",
         "prickly_pear_cactus", "big_rock", "seaweed_patch", "kelp_bed", "coral_patch", "bones_decor", "log_pile", "boulder_mossy"}
# The three sites of the third round may take more away. The digs may not: they would look for their ground all over again, and move.
SITES = LOOSE | {"glow_shroom"}
# Sites of the big digs, each close to somewhere known and open to a newcomer without gear or projects. Saves remember these names.
DIGS = {"dig_beach": (262, 166), "dig_meadow": (84, 128), "dig_kopje": (46, 80), "dig_woods": (125, 21), "dig_lagoon": (98, 214)}


def put(m, kind, x, y, w=None, h=1, around=0, loose=LOOSE, **kw):
    w = w or max(1, m.size(kind)[0])
    m.clear(x - around, y - h + 1 - around, x + w - 1 + around, y + around, loose)
    return m.put(kind, x, y, **kw)


def together(m):
    """Pots, planks and roped-off ground."""
    put(m, "big_pot", 170, 110)
    put(m, "big_pot", 238, 179)
    put(m, "seesaw", 160, 154, 4)
    put(m, "seesaw", 170, 200, 4)
    for name, near in DIGS.items(): dig(m, name, *near)


def dig(m, name, nx, ny):
    """The nearest 4x3 of plain ground with room to walk round it."""
    fixed = np.zeros_like(m.solid)
    for o in m.objects:
        if o["kind"] in LOOSE: continue
        for a, b in m.tiles(o["kind"], o["x"], o["y"]) or [(o["x"], o["y"])]: fixed[b, a] = True
    free = m.is_("sdgmjfrp") & ~fixed
    tall = np.zeros_like(m.solid)       # where a tree or a roof would hide it
    for o in m.objects:
        (w, h), left = SIZES[o["kind"]]["sprite"] if o["kind"] in SIZES else (0, 0), SIZES.get(o["kind"], {}).get("left", 0)
        if h >= 40: tall[max(0, o["y"] - h // 16 + 1):o["y"] + 1, max(0, o["x"] - left // 16):o["x"] + (w - left + 15) // 16] = True
    best = None
    for y in range(max(4, ny - 14), ny + 15):
        for x in range(max(2, nx - 14), nx + 15):
            if not free[y - 3:y + 2, x - 1:x + 5].all() or m.paths[y - 2:y + 1, x:x + 4].any() or tall[y - 2:y + 1, x:x + 4].any(): continue
            if any(x - 3 <= a <= x + 6 and y - 5 <= b <= y + 3 for a, b in m.spots.values()): continue
            c = (x + 1.5 - nx) ** 2 + (y - 1 - ny) ** 2 + 40 * len(set(m.g[y - 2:y + 1, x:x + 4].flat))     # rather all on one kind of ground
            if best is None or c < best[0]: best = (c, x, y)
    assert best, f"no room for {name}"
    _, x, y = best
    put(m, "big_dig", x, y, 4, 3, 1, text=name)
    m.spots[name] = (x + 2, y - 1)      # keeps furniture off its middle


def ranch_gate(m):
    """West of Tilly's barn, looking out over the clover."""
    x, y = 37, 105
    m.clear(x - 6, y - 1, x + 3, y + 3, LOOSE)
    for a in [*range(x - 6, x - 1), *range(x + 2, x + 4)]:
        if not m.solid[y, a]: m.put("wood_fence", a, y)
    m.put("door_ranch", x, y)
    m.g[m.rect(x - 1, y, x + 1, y + 3) & m.is_("gm")] = "p"
    m.put("hay_bale", x + 2, y + 2); m.put("flower_patch", x - 2, y + 1); m.put("flower_patch", x - 3, y + 1); m.put("flower_patch", x + 2, y + 1)
    m.spots["door_ranch"] = (x, y + 1)


def bell_shore(m):
    """The crane that lowers the diving bell, on the sand behind the surf rock."""
    x, y = 243, 195
    m.clear(x - 3, y - 2, x + 5, y + 4, LOOSE)
    m.put("door_sunken_garden", x, y, only="diving_bell")
    m.put("project_diving_bell", x + 3, y)
    m.spots["door_sunken_garden"] = (x, y + 1)


def kopje_terrace(m):
    """The bare rock at the lookout: sun rocks along the top, pot and benches round the open middle."""
    k = dict(only="kopje_terrace", loose=SITES)
    put(m, "project_kopje_terrace", 40, 19, only="grand_baobab", loose=SITES)
    for x in (32, 35): put(m, "sun_rock", x, 8, 3, 2, **k)
    put(m, "big_pot", 34, 14, **k)
    for x, y in ((34, 11), (40, 11), (39, 14)): put(m, "bench", x, y, **k)
    for x, y in ((38, 11), (35, 18)): put(m, "lamp_post", x, y, **k)


def lantern_walk(m):
    """Lamps down the seaward side from the beach fire to the point, and a plank over the water where the land ends."""
    k = dict(only="lantern_walk", loose=SITES)
    put(m, "project_lantern_walk", 247, 177, only="grand_baobab", loose=SITES)
    for x, y in ((241, 178), (240, 182), (240, 186), (240, 191), (239, 195), (242, 199), (244, 202), (246, 205),
                 (248, 209), (249, 212), (251, 215), (253, 217), (258, 216), (262, 214)): put(m, "lamp_post", x, y, **k)
    for x, y in ((241, 186), (245, 202), (249, 209), (259, 214)): put(m, "bench", x, y, **k)
    put(m, "seesaw", 256, 220, 4, **k)


def lagoon_stage(m):
    """Between the path and the water, east of the shore: singers with the lagoon beside them."""
    k = dict(only="lagoon_stage", loose=SITES)
    put(m, "project_lagoon_stage", 90, 193, only="grand_baobab", loose=SITES)
    put(m, "choir_stage", 81, 195, 5, 3, **k)
    for x, y in ((80, 195), (82, 192), (84, 192), (86, 195)): put(m, "crystal_lamp", x, y, **k)
    for x, y in ((80, 197), (83, 197), (86, 197), (81, 199), (84, 199), (87, 199)): put(m, "bench", x, y, **k)
    for x, y in ((81, 192), (83, 192), (85, 192), (79, 193), (87, 194), (87, 196), (79, 196), (82, 201), (84, 201), (86, 201), (88, 200)): put(m, "flower_patch", x, y, **k)


def hatch(m):
    """Flat in the grass beside the north road, where no crown hides it: whoever is down there knocks."""
    x, y = 101, 106
    m.clear(x - 1, y - 2, x + 2, y + 1, LOOSE)
    m.put("door_cloakroom", x, y)
    m.spots["door_cloakroom"] = (x, y + 1)


def archway(m):
    """In the north wall of the ruins: steps down to the Hedge Hall. It was there all along, with a fern in front of it."""
    m.clear(294, 110, 296, 112, LOOSE | {"stone_wall", "bamboo_clump"})
    m.put("door_hedge_hall", 294, 112)
    m.spots["door_hedge_hall"] = (295, 113)


def add(m):
    together(m)
    ranch_gate(m)
    bell_shore(m)
    kopje_terrace(m)
    lantern_walk(m)
    lagoon_stage(m)
    hatch(m)
    archway(m)
