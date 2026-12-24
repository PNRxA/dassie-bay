"""Every indoor map: shops, the museum, homes and the three cave systems."""
import numpy as np

from lib import Map, dilate, distance


class Room(Map):
    """Floor rectangles joined by corridors; two-tile walls appear above every floor edge."""

    def __init__(self, id, name, w, h, rects, exit_at, music="shop", seed=3):
        super().__init__(id, name, w, h, " ", seed, music)
        for x0, y0, x1, y1 in rects: self.g[y0:y1 + 1, x0:x1 + 1] = "F"
        f = self.g == "F"
        up = np.zeros_like(f)
        up[:-1] |= f[1:]; up[:-2] |= f[2:]
        self.g[up & ~f] = "W"
        x, y = exit_at
        self.put("exit_home" if id.startswith("home") else f"exit_{id}", x, y)
        self.spot("entry", x, y - 1)

    def row(self, kind, xs, y):
        for x in xs: self.put(kind, x, y)

    def many(self, *items):
        for kind, x, y in items: self.put(kind, x, y)

    def shop_counter(self, x0, x1, y, npc_x):
        """A counter with one open end, so the keeper (and nosy players) can walk round."""
        self.row("counter_obj", range(x0, x1 + 1), y)
        self.spot("counter", npc_x, y - 1, 0)


def general_store():
    m = Room("general_store", "Nibbles' General Store", 18, 15, [(1, 3, 16, 12), (7, 13, 9, 13)], (8, 13))
    m.many(("bookshelf_obj", 1, 3), ("bookshelf_obj", 3, 3), ("goods_shelf", 5, 3), ("goods_shelf", 7, 3), ("plant_pot_obj", 9, 3), ("bookshelf_obj", 12, 3), ("bookshelf_obj", 14, 3), ("lamp_obj", 16, 3))
    m.shop_counter(1, 7, 6, 5)
    # Two aisles of treasures, and the sort of clutter that is actually a display.
    m.many(("crate_obj", 1, 9), ("crate_obj", 2, 9), ("barrel_obj", 3, 9), ("crate_obj", 1, 10), ("goods_shelf", 11, 6), ("goods_shelf", 13, 6), ("goods_shelf", 11, 9), ("goods_shelf", 13, 9),
           ("barrel_obj", 16, 12), ("crate_obj", 15, 12), ("crate_obj", 14, 12), ("rug_obj", 7, 12), ("barrel_obj", 1, 12), ("plant_pot_obj", 5, 12), ("lamp_obj", 11, 12), ("crate_obj", 5, 9))
    return m


def bakery():
    m = Room("bakery", "Rexford's Bakery", 19, 15, [(1, 3, 17, 12), (3, 13, 5, 13)], (4, 13))
    m.many(("stove_obj", 9, 3), ("stove_obj", 11, 3), ("stove_obj", 13, 3), ("bookshelf_obj", 16, 3), ("crate_obj", 15, 3), ("lamp_obj", 1, 3), ("goods_shelf", 2, 3), ("goods_shelf", 4, 3), ("plant_pot_obj", 6, 3))
    m.shop_counter(9, 16, 6, 12)
    for x, y in ((2, 7), (7, 9), (12, 9), (2, 11), (12, 12)):
        m.put("table_obj", x, y); m.put("chair_obj", x - 1, y); m.put("chair_obj", x + 2, y)
    m.many(("rug_obj", 4, 11), ("barrel_obj", 17, 9), ("barrel_obj", 17, 12), ("plant_pot_obj", 17, 10), ("lamp_obj", 9, 12), ("crate_obj", 16, 12))
    return m


def tailor():
    m = Room("tailor", "Veloria's Atelier", 17, 14, [(1, 3, 15, 11), (6, 12, 8, 12)], (7, 12))
    m.many(("wardrobe_obj", 1, 3), ("wardrobe_obj", 3, 3), ("loom_obj", 6, 3), ("loom_obj", 9, 3), ("bookshelf_obj", 12, 3), ("lamp_obj", 15, 3))
    m.shop_counter(9, 14, 6, 11)
    m.many(("wardrobe_obj", 1, 7), ("table_obj", 4, 7), ("chair_obj", 6, 7), ("rug_obj", 6, 10), ("rug_obj", 1, 10), ("chair_obj", 1, 11), ("plant_pot_obj", 15, 11), ("table_obj", 12, 9),
           ("chair_obj", 11, 9), ("crate_obj", 14, 11), ("plant_pot_obj", 4, 11), ("lamp_obj", 10, 11))
    return m


def workshop():
    m = Room("workshop", "The Workshop", 22, 15, [(1, 3, 20, 12), (4, 13, 6, 13)], (5, 13))
    m.many(("bookshelf_obj", 1, 3), ("workbench_obj", 3, 3), ("workbench_obj", 5, 3), ("barrel_obj", 8, 3), ("furnace_obj", 12, 3), ("furnace_obj", 14, 3), ("workbench_obj", 17, 3), ("lamp_obj", 20, 3), ("lamp_obj", 10, 3))
    m.shop_counter(1, 6, 6, 4)          # Ankie's furniture side
    m.spots["counter_2"] = m.spots.pop("counter")
    m.shop_counter(12, 19, 6, 15)       # Stig's forge side
    m.many(("table_obj", 1, 9), ("chair_obj", 3, 9), ("log_pile", 1, 12), ("log_pile", 8, 12), ("crate_obj", 10, 12), ("crate_obj", 11, 12), ("barrel_obj", 20, 12), ("barrel_obj", 19, 12), ("log_pile", 17, 12),
           ("workbench_obj", 13, 9), ("crate_obj", 16, 9), ("chair_obj", 12, 9), ("rug_obj", 5, 9), ("table_obj", 18, 9), ("crate_obj", 20, 8))
    return m


def post_office():
    m = Room("post_office", "Pterry's Post Office", 17, 13, [(1, 3, 15, 10), (6, 11, 8, 11)], (7, 11))
    m.row("post_shelf", (1, 3, 5, 7, 9), 3); m.many(("lamp_obj", 15, 3), ("bookshelf_obj", 12, 3))
    m.shop_counter(1, 9, 6, 5)
    m.many(("crate_obj", 12, 6), ("crate_obj", 13, 6), ("crate_obj", 13, 5), ("barrel_obj", 15, 6), ("rug_obj", 6, 9), ("table_obj", 12, 9), ("chair_obj", 14, 9), ("chair_obj", 11, 9), ("mailbox", 1, 10), ("mailbox", 2, 10),
           ("plant_pot_obj", 4, 10), ("plant_pot_obj", 15, 10), ("crate_obj", 1, 8))
    return m


def town_hall():
    m = Room("town_hall", "Town Hall", 25, 18, [(1, 3, 23, 15), (11, 16, 13, 16)], (12, 16), "hall")
    m.row("bookshelf_obj", (1, 3, 5, 18, 20, 22), 3); m.many(("lamp_obj", 8, 3), ("lamp_obj", 16, 3), ("plant_pot_obj", 7, 3), ("plant_pot_obj", 17, 3))
    m.shop_counter(9, 13, 7, 12); m.put("bay_book_obj", 14, 7)      # the Bay Book lies at the open end, for whoever comes in
    m.put("rug_obj", 11, 5); m.put("rug_obj", 11, 11); m.put("rug_obj", 11, 13); m.put("rug_obj", 11, 15)
    for y in (10, 12, 14):
        m.row("bench", (3, 6, 16, 19), y)
    m.many(("table_obj", 2, 6), ("chair_obj", 1, 6), ("chair_obj", 4, 6), ("table_obj", 20, 6), ("chair_obj", 19, 6), ("chair_obj", 22, 6), ("plant_pot_obj", 1, 15), ("plant_pot_obj", 23, 15), ("lamp_obj", 1, 9),
           ("lamp_obj", 23, 9), ("piano_obj", 1, 13))
    return m


def lighthouse():
    m = Room("lighthouse", "The Lighthouse", 15, 23, [(2, 3, 12, 9), (6, 10, 8, 12), (1, 13, 13, 20), (6, 21, 8, 21)], (7, 21), "home")
    # Below: Bristle's snug. Above: the lamp room.
    m.many(("bookshelf_obj", 1, 13), ("stove_obj", 3, 13), ("bed_obj", 11, 14), ("table_obj", 2, 17), ("chair_obj", 1, 17), ("chair_obj", 4, 17), ("rug_obj", 6, 18), ("barrel_obj", 11, 20), ("barrel_obj", 13, 20),
           ("crate_obj", 12, 20), ("plant_pot_obj", 1, 20), ("storage_chest", 10, 16), ("lamp_obj", 9, 13))
    m.many(("lamp_obj", 5, 5), ("lamp_obj", 9, 5), ("lamp_obj", 5, 8), ("lamp_obj", 9, 8), ("bookshelf_obj", 2, 3), ("table_obj", 11, 3), ("chair_obj", 11, 5), ("crate_obj", 2, 9), ("bench", 11, 9), ("rug_obj", 6, 6))
    m.spot("counter", 6, 16, 0); m.spot("lamp_room", 7, 7, 0)
    return m


def choir_hall():
    m = Room("choir_hall", "The Choir Hall", 27, 20, [(1, 3, 25, 17), (12, 18, 14, 18)], (13, 18), "hall")
    m.put("choir_stage", 11, 7); m.used[4:8, 10:17] = True
    m.many(("piano_obj", 7, 5), ("piano_obj", 18, 5), ("lamp_obj", 9, 3), ("lamp_obj", 17, 3), ("bookshelf_obj", 1, 3), ("bookshelf_obj", 3, 3), ("bookshelf_obj", 22, 3), ("bookshelf_obj", 24, 3), ("plant_pot_obj", 6, 3), ("plant_pot_obj", 20, 3))
    for y in (10, 12, 14): m.row("bench", (3, 6, 9, 16, 19, 22), y)
    m.many(("rug_obj", 12, 11), ("rug_obj", 12, 13), ("rug_obj", 12, 15), ("rug_obj", 12, 17), ("lamp_obj", 1, 10), ("lamp_obj", 25, 10), ("plant_pot_obj", 1, 17), ("plant_pot_obj", 25, 17), ("crate_obj", 1, 7), ("chair_obj", 24, 7), ("lamp_obj", 10, 17), ("lamp_obj", 16, 17))
    m.spot("counter", 13, 8, 0); m.spot("stage", 13, 6, 0)
    return m


def spa():
    m = Room("spa", "Sunny's Spa", 25, 19, [(1, 3, 23, 16), (11, 17, 13, 17)], (12, 17), "spa")
    for cx, cy, rx, ry in ((6, 10, 3.6, 2.8), (18, 10, 3.6, 2.8)):
        m.fill(m.ellipse(cx, cy, rx + 1.2, ry + 1.1), "r", "F"); m.fill(m.ellipse(cx, cy, rx, ry), "h", "r")
    m.shop_counter(9, 14, 6, 12)
    m.many(("plant_pot_obj", 1, 3), ("bench", 3, 3), ("bench", 6, 3), ("goods_shelf", 10, 3), ("goods_shelf", 13, 3), ("bench", 17, 3), ("bench", 20, 3), ("plant_pot_obj", 23, 3), ("rug_obj", 11, 12), ("towel_obj", 2, 15), ("towel_obj", 4, 15), ("towel_obj", 19, 15), ("towel_obj", 21, 15),
           ("plant_pot_obj", 1, 16), ("plant_pot_obj", 23, 16), ("lamp_obj", 9, 16), ("lamp_obj", 15, 16), ("bench", 6, 16), ("bench", 17, 16), ("steam_vent", 5, 10), ("steam_vent", 18, 9)) 
    return m


def museum():
    rooms = {"hall": (22, 29, 41, 46), "fish": (2, 31, 18, 44), "fossils": (45, 31, 61, 44), "gallery": (22, 15, 41, 23),
             "bugs": (2, 12, 18, 23), "shells": (45, 12, 61, 23), "minerals": (15, 3, 29, 9), "relics": (34, 3, 48, 9)}
    joins = [(30, 24, 33, 28), (19, 37, 21, 39), (42, 37, 44, 39), (19, 18, 21, 20), (42, 18, 44, 20), (25, 10, 27, 14), (36, 10, 38, 14), (31, 47, 33, 47)]
    m = Room("museum", "Bay Museum of Nearly Everything", 64, 50, list(rooms.values()) + joins, (32, 47), "museum")
    # Entrance hall: the sauropod greets everyone.
    m.put("skeleton_sauropod", 29, 35); m.row("museum_desk", (27, ), 42); m.spot("counter", 28, 41, 0)
    m.many(("rug_obj", 31, 40), ("rug_obj", 31, 45), ("plant_pot_obj", 22, 29), ("plant_pot_obj", 41, 29), ("bench", 23, 34), ("bench", 39, 34), ("lamp_obj", 28, 30), ("lamp_obj", 35, 30), ("bookshelf_obj", 22, 42), ("bookshelf_obj", 24, 42), ("lamp_obj", 36, 42),
           ("plant_pot_obj", 22, 46), ("plant_pot_obj", 41, 46), ("bench", 24, 46), ("bench", 37, 46), ("bookshelf_obj", 38, 29), ("bookshelf_obj", 24, 29))
    # Aquarium wing.
    m.row("aquarium_tank", (2, 6, 10, 14), 31); m.row("aquarium_tank", (4, 12), 35); m.row("aquarium_tank", (2, 6, 10, 14), 43)
    m.many(("bench", 8, 35), ("plant_pot_obj", 18, 31), ("plant_pot_obj", 18, 44), ("lamp_obj", 2, 38), ("rug_obj", 8, 39))
    m.spot("wing_fish", 9, 37, 0)
    # Fossil wing.
    m.put("skeleton_rex", 50, 36); m.put("bones_decor", 56, 36)
    m.row("display_case", (46, 48, 50, 52, 54, 56, 58, 60), 32); m.row("display_case", (46, 48, 50, 52, 54, 56, 58, 60), 43); m.row("display_case", (58, 60), 36)
    m.many(("bench", 52, 40), ("lamp_obj", 61, 39), ("plant_pot_obj", 45, 44), ("plant_pot_obj", 61, 44))
    m.spot("wing_fossils", 51, 38, 0)
    # Upper gallery and the four smaller wings.
    m.put("statue_founders", 30, 19); m.many(("bench", 25, 19), ("bench", 36, 19), ("plant_pot_obj", 22, 15), ("plant_pot_obj", 41, 15), ("lamp_obj", 24, 23), ("lamp_obj", 39, 23), ("rug_obj", 30, 21), ("plant_pot_obj", 22, 23), ("plant_pot_obj", 41, 23), ("bookshelf_obj", 30, 15), ("bookshelf_obj", 32, 15))
    for x0, y0, x1, y1, wing in (*[(*rooms[k], k) for k in ("bugs", "shells")],):
        for y in (y0 + 1, y0 + 4, y1 - 3, y1): m.row("display_case", [x for x in range(x0 + 2, x1, 3) if m.g[y, x] == "F"], y)
        m.many(("plant_pot_obj", x0, y0), ("plant_pot_obj", x1, y0), ("bench", x0 + 8, y0 + 6), ("lamp_obj", x0, y1), ("lamp_obj", x1, y1))
        m.spot(f"wing_{wing}", x0 + 9, y0 + 7, 0)
    for wing in ("minerals", "relics"):
        x0, y0, x1, y1 = rooms[wing]
        m.row("display_case", range(x0 + 1, x1, 2), y0 + 1); m.row("display_case", (x0 + 1, x0 + 3, x0 + 5, x1 - 5, x1 - 3, x1 - 1), y0 + 4)
        m.many(("lamp_obj", x0, y1), ("lamp_obj", x1, y1), ("bench", x0 + 2, y1), ("bench", x1 - 3, y1))
        m.spot(f"wing_{wing}", (x0 + x1) // 2, y0 + 5, 0)
    m.many(("crystal_cluster", 15, 5), ("crystal_cluster", 29, 5), ("plant_pot_obj", 48, 5), ("plant_pot_obj", 34, 5))
    return m


def home(tier):
    w, h, rects, ex = {
        1: (13, 13, [(1, 3, 11, 10), (5, 11, 7, 11)], (6, 11)),
        2: (18, 15, [(1, 3, 16, 12), (7, 13, 9, 13)], (8, 13)),
        3: (26, 20, [(1, 3, 15, 17), (19, 5, 24, 17), (16, 10, 18, 12), (7, 18, 9, 18)], (8, 18)),
        4: (38, 29, [(9, 13, 27, 26), (1, 15, 5, 24), (31, 15, 36, 24), (6, 19, 8, 21), (28, 19, 30, 21), (11, 3, 25, 8), (17, 9, 19, 12), (17, 27, 19, 27)], (18, 27)),
    }[tier]
    names = {1: "Cosy Burrow", 2: "Roomy Burrow", 3: "Grand Burrow", 4: "Baobab Manor"}
    m = Room(f"home_{tier}", names[tier], w, h, rects, ex, "home")
    # Rooms with paper of their own, wall faces included; the right one keeps its number when the burrow grows. Everything else is the main room.
    m.rooms = {3: [(19, 3, 6, 15)], 4: [(31, 13, 6, 12), (1, 13, 5, 12), (11, 1, 15, 8)]}.get(tier, [])
    # Furniture that comes with the burrow hugs the walls; the middle is all yours.
    if tier == 1: m.many(("bed_obj", 1, 4), ("nest_obj", 4, 3), ("wardrobe_obj", 6, 3), ("storage_chest", 9, 3), ("home_upgrade_desk", 10, 5), ("mailbox", 11, 10))
    if tier == 2: m.many(("bed_obj", 1, 4), ("nest_obj", 4, 3), ("wardrobe_obj", 10, 3), ("storage_chest", 13, 3), ("home_upgrade_desk", 15, 3), ("mailbox", 16, 12))
    if tier == 3: m.many(("bed_obj", 19, 6), ("nest_obj", 22, 5), ("wardrobe_obj", 23, 5), ("storage_chest", 1, 3), ("home_upgrade_desk", 14, 3), ("mailbox", 15, 17), ("lamp_obj", 24, 17))
    if tier == 4: m.many(("bed_obj", 1, 16), ("nest_obj", 4, 15), ("wardrobe_obj", 31, 15), ("storage_chest", 34, 15), ("storage_chest", 35, 15), ("home_upgrade_desk", 9, 13), ("mailbox", 27, 26), ("lamp_obj", 11, 3), ("lamp_obj", 25, 3), ("lamp_obj", 27, 13))
    m.put("guestbook_obj", *{1: (8, 10), 2: (10, 12), 3: (10, 17), 4: (20, 26)}[tier])      # by the door, for visitors
    return m


class Cave(Map):
    def __init__(self, id, name, w, h, seed, base, chambers, tunnels, entry):
        super().__init__(id, name, w, h, " ", seed, "cave", True)
        self.region_key = {"X": id}
        f = np.zeros((h, w), bool)
        for cx, cy, rx, ry in chambers: f |= self.ellipse(cx, cy, rx, ry, .35)
        for t in tunnels: f |= self.stroke(t, 3.8, .7)
        f &= self.rect(3, 5, w - 4, h - 4)
        # Fill slivers of rock too thin to draw a face on.
        for _ in range(3):
            up, dn = np.roll(f, 1, 0), np.roll(f, -1, 0)
            f |= ~f & up & (dn | np.roll(f, -2, 0)) & self.rect(3, 5, w - 4, h - 4)
        self.g[distance(f, 6) < 6] = "C"
        self.g[f] = base
        ex, ey = entry
        self.g[ey - 2:ey + 1, ex - 1:ex + 2] = base
        self.floor = self.is_(base)
        self.region[self.floor] = "X"
        self.put(f"exit_{id}", ex, ey); self.spot("entry", ex, ey - 1)
        for t in tunnels: self.keep |= self.stroke(t, 2.2)
        self.keep &= self.floor

    def heart(self, x, y, name="heart"):
        self.put("shrine", x, y - 1); self.spot(name, x, y, 1)

    def finish(self):
        self.seal(self.spots["entry"])
        # Rock faces only above open floor; everything else is plain dark.
        solid, up = self.is_("C "), np.zeros((self.h, self.w), bool)
        for i in (1, 2, 3): up[:-i] |= ~solid[i:]
        self.g[solid] = " "
        self.g[solid & up] = "C"
        self.region[self.is_("C ")] = "."

    def wet(self, mask, ch="w"):
        self.g[mask & self.floor & ~self.keep] = ch


def tide_caves():
    m = Cave("tide_caves", "Tide Caves", 72, 56, 21, "c",
             [(36, 47, 9, 5), (15, 42, 9, 6), (57, 42, 9, 6), (36, 30, 10, 7), (12, 24, 7, 6), (60, 24, 8, 6), (22, 11, 9, 5), (48, 11, 10, 5.5), (36, 19, 4, 3)],
             [[(36, 47), (25, 46), (15, 42)], [(36, 47), (47, 48), (57, 42)], [(36, 47), (38, 38), (36, 30)], [(15, 42), (9, 33), (12, 24)], [(57, 42), (64, 33), (60, 24)],
              [(12, 24), (24, 27), (36, 30)], [(12, 24), (13, 15), (22, 11)], [(60, 24), (60, 15), (48, 11)], [(22, 11), (30, 14), (36, 19), (43, 16), (48, 11)], [(60, 24), (50, 29), (46, 35), (48, 41), (57, 42)]], (36, 52))
    m.g[50:53, 35:38] = "c"; m.keep[48:53, 35:38] = True
    m.fill(m.noise.field(6) > .58, "s", "c")
    m.floor = m.is_("cs"); m.region[m.is_("cs")] = "X"
    for x, y, rx, ry in ((13, 44, 5, 3), (59, 43, 5.5, 3), (32, 32, 4.6, 3.4), (62, 22, 4, 3), (17, 10, 4, 2.4), (41, 28, 2.6, 2)):
        m.wet(m.ellipse(x, y, rx, ry, .3))
    m.wet(m.ellipse(13, 45, 3, 1.6), "D"); m.wet(m.ellipse(60, 44, 3.4, 1.7), "D")
    m.heart(50, 10); m.spot("pool", 38, 34, 1)
    m.finish()
    land = m.is_("cs")
    m.scatter(land, {"copper_node": 4, "coal_node": 2, "small_rock": 4, "crystal_node": 1.4, "clay_mound": 2, "big_rock": 1}, .10, 3, on="cs")
    m.scatter(land, {"stalagmite": 5, "crystal_cluster": 1.4, "boulder_mossy": 1}, .07, 3, on="cs")
    m.scatter(land, {"glow_shroom": 3, "seaweed_patch": 4, "tide_pool": 1, "bones_decor": .4}, .06, 3, on="cs")
    m.scatter(m.is_("w"), {"coral_patch": 3, "kelp_bed": 2, "seaweed_patch": 2}, .16, 2, on="w")
    return m


def ember_caves():
    m = Cave("ember_caves", "Ember Caves", 84, 62, 33, "c",
             [(42, 53, 9, 5), (18, 50, 9, 6), (66, 49, 10, 6), (30, 36, 9, 6), (56, 34, 9, 6), (11, 31, 7, 6), (74, 28, 7, 7), (22, 16, 10, 6), (44, 14, 9, 6), (65, 12, 10, 5.5), (43, 26, 4, 3)],
             [[(42, 53), (30, 54), (18, 50)], [(42, 53), (54, 54), (66, 49)], [(42, 53), (40, 44), (30, 36)], [(18, 50), (9, 41), (11, 31)], [(66, 49), (75, 40), (74, 28)], [(30, 36), (43, 38), (56, 34)],
              [(11, 31), (20, 30), (30, 36)], [(11, 31), (12, 21), (22, 16)], [(74, 28), (74, 18), (65, 12)], [(22, 16), (34, 11), (44, 14)], [(56, 34), (50, 27), (43, 26), (42, 20), (44, 14)], [(44, 14), (54, 17), (65, 12)],
              [(56, 34), (66, 32), (74, 28)], [(56, 34), (58, 42), (66, 49)]], (42, 58))
    m.g[56:59, 41:44] = "c"; m.keep[54:59, 41:44] = True
    m.fill(m.noise.field(8) > .5, "b", "c"); m.fill((m.yy > 44) & (m.noise.field(6) > .55), "d", "cb")
    m.floor = m.is_("cbd"); m.region[m.floor] = "X"
    for x, y, rx, ry in ((27, 37, 4, 2.6), (61, 37, 3, 2), (18, 14, 5, 2.6), (69, 11, 5, 2.4), (77, 30, 3, 4), (8, 32, 3, 3)): m.wet(m.ellipse(x, y, rx, ry, .3), "L")
    m.wet(m.ellipse(69, 51, 5, 2.6, .3), "w"); m.wet(m.ellipse(15, 52, 4, 2.4, .3), "h"); m.wet(m.ellipse(43, 11, 4.4, 2, .3), "h")
    m.heart(65, 14); m.spot("pool", 64, 52, 1)
    m.finish()
    low, high = m.yy > 40, m.yy <= 24
    ores = lambda mask, t, d: m.scatter(mask, t, d, 3, on="cbd")
    ores(low, {"copper_node": 3, "coal_node": 4, "iron_node": 2, "small_rock": 3, "big_rock": 1}, .13)
    ores(~low & ~high, {"iron_node": 4, "coal_node": 3, "basalt_node": 3, "gold_node": 1.4, "geode_rock": 1, "amber_node": .7}, .14)
    ores(high, {"gold_node": 4, "iron_node": 2, "geode_rock": 2, "crystal_node": 1.6, "amethyst_node": 1.4, "star_crystal": .4}, .15)
    m.scatter(m.floor, {"stalagmite": 4, "steam_vent": 1.6, "glow_shroom": 1.6, "crystal_cluster": .8, "bones_decor": .5}, .07, 3, on="cbd")
    return m


def crystal_grotto():
    m = Cave("crystal_grotto", "Crystal Grotto", 66, 52, 45, "c",
             [(33, 43, 8, 5), (33, 26, 15, 9), (11, 34, 7, 6), (55, 34, 7, 6), (12, 14, 8, 6), (54, 14, 8, 6), (33, 9, 8, 4)],
             [[(33, 43), (33, 34), (33, 30)], [(33, 43), (20, 42), (11, 34)], [(33, 43), (46, 42), (55, 34)], [(11, 34), (6, 24), (12, 14)], [(55, 34), (60, 24), (54, 14)], [(12, 14), (22, 10), (33, 9)], [(54, 14), (44, 10), (33, 9)],
              [(11, 34), (19, 29), (24, 27)], [(55, 34), (47, 29), (42, 27)], [(33, 9), (33, 16), (33, 20)]], (33, 48))
    m.g[46:49, 32:35] = "c"; m.keep[44:49, 32:35] = True
    n = m.noise.field(7)
    m.fill(n > .62, "f", "c"); m.fill(n < .3, "i", "c")
    m.floor = m.is_("cfi"); m.region[m.floor] = "X"
    # A mirror pool with a causeway to the heart of the grotto.
    m.keep &= ~m.rect(20, 18, 46, 34); way = m.rect(32, 27, 34, 36) | m.rect(32, 14, 34, 19) ; m.keep |= way & m.floor
    pool = m.ellipse(33, 26, 11.5, 6.4, .12)
    m.wet(pool, "w"); m.wet(m.ellipse(33, 26, 9, 4.4, .1), "D")
    m.g[m.ellipse(33, 25.5, 4, 2.6)] = "c"; m.g[m.rect(32, 27, 34, 34) & m.is_("wD")] = "k"
    m.heart(33, 25)
    m.wet(m.ellipse(9, 13, 4, 2.6, .3)); m.wet(m.ellipse(58, 35, 3.6, 2.6, .3)); m.spot("pool", 33, 37, 0)
    m.finish()
    land = m.is_("cfi")
    m.scatter(land, {"crystal_node": 4, "amethyst_node": 4, "star_crystal": 1.2, "geode_rock": 1.5, "gold_node": .8}, .12, 3, on="cfi")
    m.scatter(land, {"crystal_cluster": 5, "stalagmite": 2}, .12, 2, on="cfi")
    m.scatter(land, {"glow_shroom": 5, "fern_clump": 1.5, "mushroom_ring": .4}, .14, 2, on="cfi")
    m.scatter(m.is_("w"), {"lily_pads": 1}, .15, 2, on="w")
    return m


ALL = {f.__name__: f for f in (general_store, bakery, tailor, workshop, post_office, town_hall, lighthouse, choir_hall, spa, museum, tide_caves, ember_caves, crystal_grotto)}
ALL |= {f"home_{t}": (lambda t=t: home(t)) for t in (1, 2, 3, 4)}
