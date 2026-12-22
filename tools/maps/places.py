"""Places added to the finished bay. They go in last, so that not one tree, rock or path that was there before moves:
people have built between them."""
import numpy as np

from lib import SIZES

LOOSE = {"flower_patch", "tall_grass", "fern_clump", "small_rock", "berry_bush", "gooseberry_bush", "blueberry_wild", "raspberry_bush", "stump", "clay_mound", "hay_bale",
         "prickly_pear_cactus", "big_rock", "seaweed_patch", "kelp_bed", "coral_patch", "bones_decor", "log_pile", "boulder_mossy"}
# Sites of the big digs, each close to somewhere known and open to a newcomer without gear or projects. Saves remember these names.
DIGS = {"dig_beach": (262, 166), "dig_meadow": (84, 128), "dig_kopje": (46, 80), "dig_woods": (125, 21), "dig_lagoon": (98, 214)}


def put(m, kind, x, y, w=None, h=1, around=0, **kw):
    w = w or max(1, m.size(kind)[0])
    m.clear(x - around, y - h + 1 - around, x + w - 1 + around, y + around, LOOSE)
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
    x, y = 243, 194
    m.clear(x - 3, y - 2, x + 5, y + 3, LOOSE)
    m.put("door_sunken_garden", x, y, only="diving_bell")
    m.put("project_diving_bell", x + 3, y)
    m.spots["door_sunken_garden"] = (x, y + 1)


def add(m, garden=False):
    together(m)
    ranch_gate(m)
    if garden: bell_shore(m)
