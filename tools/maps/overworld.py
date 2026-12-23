"""The bay. x grows east, y grows south; high ground is in the north, the sea opens to the south."""
import math

import numpy as np

from dressing import dress
from lib import Map, dilate, distance, smooth

W, H = 320, 256
V, B, S, M, K, J, F, I, E, L, O = "PBSMKVWIELO"
REGIONS = {V: "pebble_village", B: "burrow_lane", S: "sunrise_beach", M: "clover_meadow", K: "kopje_highlands", J: "fern_vale",
           F: "whisper_woods", I: "seal_skerries", E: "emberpeak", L: "moonlit_lagoon", O: "open_sea"}


def build():
    m = Map("overworld", "Dassie Bay", W, H, "D", seed=11)
    m.region_key = REGIONS
    land = coast(m)
    regions(m, land)
    level = heights(m, land)
    water(m)
    roads(m)
    village(m)
    burrow_lane(m)
    beach(m)
    meadow(m)
    kopje(m)
    vale(m)
    woods(m)
    ember(m)
    lagoon(m)
    skerries(m)
    sea(m)
    mend(m)
    m.seal((163, 114))
    m.dressing = True
    dress(m, level)
    while m.seal((163, 114)): pass
    # A treeline on the mountains that close off the north.
    top = m.is_("C") & (m.level > 4)
    for x in range(2, W - 2):
        ys = np.nonzero(top[:12, x])[0]
        k = "pine_tree" if 116 < x < 206 or m.rng.random() < .3 else "acacia_tree" if x < 116 else "pine_tree"
        if len(ys) and m.rng.random() < (.4 if x < 206 else .12) * (m.noise.field(9)[0, x] * 1.6) and not any(o["y"] < 6 and abs(o["x"] - x) < 2 for o in m.objects[-3:]):
            m.put(k, x, int(m.rng.randint(1, max(1, ys.max() - 1))))
    return m


# --- the lie of the land ------------------------------------------------------
def coast(m):
    main = m.poly([(12, -30), (13, 18), (18, 40), (12, 66), (17, 92), (10, 118), (13, 146), (8, 172), (12, 198), (20, 222), (38, 236), (60, 239),
                   (82, 234), (97, 222), (102, 206), (99, 192), (106, 178), (115, 167), (124, 158), (131, 148), (140, 140), (152, 136), (172, 135),
                   (190, 138), (201, 144), (212, 153), (223, 163), (232, 176), (240, 190), (246, 204), (251, 215), (259, 218), (267, 212), (272, 199),
                   (284, 188), (298, 174), (305, 157), (303, 140), (311, 118), (307, 92), (313, 62), (308, 30), (312, -30)], wobble=2.4, scale=8, smoothing=2)
    isles = np.zeros_like(main)
    for pts in ([(142, 212), (152, 205), (166, 203), (182, 205), (198, 204), (208, 212), (210, 224), (202, 234), (188, 242), (170, 246), (152, 242), (141, 232), (137, 221)],
                [(116, 222), (123, 217), (130, 222), (129, 231), (121, 235), (114, 230)], [(218, 234), (226, 230), (232, 236), (227, 243), (218, 242)],
                [(118, 200), (124, 198), (127, 204), (121, 207)], [(219, 208), (225, 206), (228, 211), (222, 215)]):
        isles |= m.poly(pts, wobble=1.6, scale=6)
    # Little islands to swim to: a sandbar in the bay, and stacks off the headlands.
    sand = m.ellipse(186, 172, 6, 3.6, .3) | m.ellipse(4, 208, 3, 4, .3) | m.ellipse(289, 208, 5, 3.5, .3) | m.ellipse(313, 146, 3.4, 4, .3)
    m.icy = isles
    land = main | isles | sand
    d = distance(land, 14)
    offshore = distance(isles, 14)
    shoal = m.noise.field(9, 2)
    m.g[(d > 0) & (d < 3.2 + shoal * 6)] = "w"
    m.g[(d > 0) & m.poly([(232, 176), (222, 178), (218, 190), (228, 204), (242, 212), (250, 214)], 1.5)] = "w"   # surfing shallows
    m.g[(offshore > 5) & (offshore < 9) & m.is_("w")] = "D"   # the Skerries are a real swim away
    m.g[land] = "g"
    return land


def regions(m, land):
    r = np.full((H, W), O)
    east = land & (m.xx > 206)
    warp = lambda pts, w=2.0: m.poly(pts, w, 7)
    r[land] = V
    r[land & warp([(-9, -9), (118, -9), (116, 50), (114, 70), (114, 88), (90, 90), (60, 90), (30, 90), (-9, 90)], 1)] = K
    r[land & warp([(-9, 91), (30, 88), (60, 89), (96, 90), (118, 90), (128, 100), (127, 126), (128, 146), (118, 164), (108, 175), (90, 168), (60, 166), (30, 168), (-9, 166)])] = M
    r[land & warp([(-9, 167), (30, 167), (60, 165), (90, 167), (110, 172), (110, 250), (-9, 250)])] = L
    r[land & warp([(115, 49), (150, 48), (206, 48), (206, 92), (180, 94), (150, 94), (117, 92)], .8)] = B
    r[land & warp([(116, -9), (206, -9), (206, 50), (180, 50), (150, 50), (116, 50)], 1)] = F
    r[east & warp([(200, 131), (330, 129), (330, 230), (230, 230), (200, 152)], .8)] = S
    r[east & warp([(200, 68), (330, 68), (330, 132), (200, 132)], .8)] = J
    r[east & warp([(200, -9), (330, -9), (330, 71), (200, 71)], .8)] = E
    r[m.icy] = I
    for _ in range(9):  # shallows belong to the shore beside them
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            s = np.roll(r, (dy, dx), (0, 1))
            r = np.where((r == O) & (s != O), s, r)
    # Icy water ends at the shore: you are at the Skerries once you have landed.
    r[(r == I) & ~land] = O
    pier = m.rect(166, 192, 169, 206) | m.rect(164, 192, 171, 194)
    r[dilate(m.icy | pier, True) & ~(land & ~m.icy)] = I
    m.region = r
    n, inland = m.noise.field(7, 2), distance(~land, 14)
    g = m.g
    base = {V: "g", B: "g", S: "g", M: "m", K: "g", J: "j", F: "f", I: "n", E: "b", L: "g"}
    for k, ch in base.items(): g[land & (r == k)] = ch
    P = lambda k: land & (r == k)
    g[P(M) & (n < .42)] = "g"
    g[P(V) & (n > .68)] = "m"
    g[P(B) & (n > .62)] = "m"
    g[P(L) & (n > .5)] = "f"
    g[P(F) & (n < .33)] = "g"
    g[P(J) & (n < .27)] = "g"
    g[P(E) & (m.yy > 52) & (n > .5)] = "d"
    g[P(K) & (n > .60)] = "r"
    g[P(K) & (m.yy < 60) & (n > .5)] = "r"
    g[P(K) & (m.yy < 34)] = "r"
    g[P(K) & (m.yy < 34) & (n < .42)] = "g"
    # Beaches: broad and golden in the east, narrow round the harbour, shingle below the kopjes.
    wide = np.full((H, W), 2.0)
    wide[r == S] = 10
    wide[(r == M) | (r == L)] = 3
    wide[r == V] = 3
    edge = land & (inland <= wide + n * 3 - 1.5) & ~np.isin(r, [K, J, E, I, F, B])
    g[edge] = "s"
    g[P(K) & (inland <= 3)] = "r"
    g[P(S) & (n > .5) & (m.yy > 142)] = "s"


def heights(m, land):
    q = np.arange(W) // 3 * 3 + 1

    def lift(pts, wobble=1.6):
        a = m.poly(pts, wobble, 11, curved=False, smoothing=2)
        a = a[:, np.clip(q, 0, W - 1)]
        return smooth(a, 1) & land

    lv = np.zeros((H, W), int)
    lv += lift([(16, -30), (17, 40), (17, 84), (30, 87), (44, 84), (58, 86), (76, 83), (96, 87), (108, 83), (112, 74), (113, 50), (114, 40), (114, -30)])
    lv += lift([(27, -30), (26, 40), (24, 58), (34, 62), (50, 57), (66, 60), (84, 57), (100, 60), (107, 52), (108, 30), (108, -30)])
    lv += lift([(34, -30), (32, 30), (40, 36), (54, 32), (72, 35), (92, 33), (101, 25), (102, -30)])
    lv += lift([(50, -30), (51, 14), (62, 19), (80, 18), (88, 12), (89, -30)], 1)
    lv += lift([(118, -30), (118, 47), (130, 50), (144, 47), (147, 60), (152, 66), (168, 66), (173, 60), (176, 48), (192, 50), (201, 46), (202, -30)], 1)
    lv += lift([(211, -30), (211, 60), (211, 118), (216, 130), (232, 133), (250, 129), (268, 134), (284, 132), (298, 134), (303, 122), (301, 90), (304, 60), (302, -30)])
    lv += lift([(238, -30), (232, 6), (227, 34), (221, 56), (221, 66), (230, 71), (244, 68), (262, 72), (282, 68), (297, 71), (296, 54), (291, 30), (288, 4), (284, -30)])
    lv += lift([(244, -30), (238, 6), (233, 22), (229, 40), (244, 50), (262, 46), (280, 50), (292, 46), (289, 34), (285, 18), (282, 4), (278, -30)])
    lv += lift([(250, -30), (246, 8), (241, 25), (250, 32), (264, 34), (276, 32), (283, 26), (279, 8), (272, -30)], 1)
    n = m.noise.field(6, 2)
    ridge = land & (m.yy < 3 + n * 4) & ~m.rect(243, 0, 285, 9)
    ridge |= land & m.rect(243, 0, 285, 3)
    lv[ridge] += 5
    # One knoll in the skerries for the slide, one on the lagoon isle for the grotto.
    lv[m.icy & lift([(172, 206), (173, 212), (184, 216), (200, 216), (206, 211), (205, 190), (174, 190)], .6)] = 1
    lv[~land] = 0
    m.level = lv
    m.terraces(lv)
    m.g[lv > 4] = "C"
    m.g[m.icy & m.is_("C") & ((m.yy < 211) | (m.xx > 201))] = "n"
    return lv


def water(m):
    g = m.g
    salt = m.is_("wD")
    # The gorge: deep, fast and too wide to hop.
    path = [(206, 4), (207, 20), (206, 36), (206, 48), (202, 64), (206, 82), (206.5, 100), (203, 116), (204, 128), (208, 142), (207, 152)]
    m.fill(m.stroke(path, 8.5, .5), "w", "gmfsdjbr")
    m.fill(m.stroke(path, 6.5, .5), "D", "wgmfsdjbr")
    # Kopje stream: spring on the second terrace, pool below the first cliff, meadow, bay.
    m.fill(m.ellipse(90, 93, 5.5, 3.2, .3), "w", "gmrs")
    m.fill(m.stroke([(90, 94), (87, 104), (92, 116), (90, 128), (98, 140), (106, 150), (118, 164), (124, 170)], 4, .8), "w", "gmsrd")
    m.fill(m.ellipse(90, 79.5, 3.6, 2.2, .3), "w", "gmr")
    # Meadow pond, woods pond.
    m.fill(m.ellipse(70, 146, 9, 5.5, .4), "w", "gm")
    m.fill(m.ellipse(180, 22, 10, 6.5, .45), "w", "gf")
    m.fill(m.ellipse(181, 22, 6, 3, .3), "D", "w")
    # Fern Vale: falls, river, swamp.
    m.fill(m.ellipse(290, 77, 6, 3.6, .3), "w", "gj")
    m.fill(m.stroke([(290, 78), (282, 84), (280, 92), (270, 100), (258, 108), (248, 114)], 4, .7), "w", "gj")
    m.fill(m.ellipse(246, 115, 13, 6.5, .5), "w", "gj")
    # Emberpeak: hot pools and the lava.
    for x, y, rx, ry in ((241, 58, 4.5, 2.8), (248, 63, 3.6, 2.4), (238, 65, 3, 1.8)):
        m.fill(m.ellipse(x, y, rx + 1.4, ry + 1.4, .2), "r", "bdg")
        m.fill(m.ellipse(x, y, rx, ry, .2), "h", "bdgr")
    m.fill(m.ellipse(264, 13, 14, 9, .15), "b", "Cbdgr")
    m.fill(m.ellipse(264, 13, 11, 6.8, .2), "L")
    m.fill(m.stroke([(254, 15), (248, 19), (245, 26), (242, 34), (239, 39)], 2.6, .4), "L")
    m.fill(m.ellipse(238, 40, 4.5, 2.6, .3), "L", "bdgrL")
    # The lagoon, brim full, with its isle and a channel to the sea.
    m.fill(m.ellipse(55, 203, 27, 15.5, .25), "w", "gfmsd")
    m.fill(m.ellipse(55, 203, 23.5, 12.5, .22), "D", "w")
    m.fill(m.stroke([(32, 206), (22, 212), (8, 214)], 6, .8), "D", "wgfmsd")
    isle = m.ellipse(56, 203, 11, 7.4, .2)
    m.fresh = m.is_("wD") & ~salt
    m.fill(isle, "s"); m.fill(m.ellipse(56, 202.5, 9, 5.6, .2), "f")
    m.fill(m.rect(52, 198, 60, 201), "C"); m.fill(m.rect(53, 197, 59, 197), "C")
    m.fill(m.rect(55, 200, 57, 201), "p"); g[199, 56] = "c"


ROADS = {}


def roads(m):
    def r(name, pts, width=3, **kw):
        ROADS[name] = pts
        m.road(pts, width, **kw)

    # Pebble Village: plaza, promenade, avenue to the baobab.
    plaza = m.ellipse(160, 111, 12, 8.6, .06)
    m.fill(plaza, "p"); m.keep |= m.ellipse(160, 111, 10, 7)
    r("avenue", [(160.5, 104), (160.5, 90), (160.5, 77), (160.5, 60)], 3.6, wobble=.15)
    r("market", [(160.5, 118), (160.5, 126), (161, 132)], 5, wobble=.2)
    r("promenade", [(130, 137), (138, 130.5), (150, 131), (163, 131.5), (178, 131), (190, 131.5), (198, 138), (207, 143)], 3.4)
    r("west", [(150, 114), (142, 115.5), (130, 115.5), (118, 117), (104, 115), (91, 112), (80, 113), (68, 112), (54, 109.5), (40, 110.5), (30, 108)], 3)
    r("east", [(170, 114), (182, 115.5), (192, 111.5), (199, 105), (204, 100.5)], 3.2)
    r("gorge", [(201, 100.5), (207, 100.5), (216, 100.5)], 3, wobble=0)
    r("village_back", [(151, 107), (144, 103), (134, 103), (126, 108), (122, 116)], 2.4)
    r("museum_way", [(169, 107), (177, 104), (187, 101), (196, 104)], 2.8)
    r("harbour_lane", [(136, 117), (137, 124), (139, 130)], 2.6)
    r("post_lane", [(186, 114), (186.5, 122), (186, 130)], 2.6)
    # Burrow Lane.
    r("lane", [(112, 75.5), (120, 76), (131, 74), (144, 78), (160, 77), (175, 80), (188, 76), (198, 79), (199, 92), (198, 104)], 3)
    r("lower_lane", [(160, 92), (148, 91.5), (136, 93), (126, 90), (121, 82), (122, 76)], 2.6)
    r("lower_lane_e", [(160, 91.5), (174, 92.5), (187, 92), (198, 90)], 2.6)
    # Sunrise Beach.
    r("beach", [(207, 143), (217, 147), (228, 157), (238, 168), (246, 181), (252, 194), (256, 207)], 3)
    r("cove", [(232, 161), (246, 153), (262, 149), (276, 143), (286, 137)], 2.6)
    r("cove_loop", [(276, 143), (287, 150), (288, 163), (276, 174), (262, 181), (249, 187)], 2.4)
    # Clover Meadow.
    r("farm", [(68, 112), (62, 118), (63, 128), (64, 137), (59, 147), (60, 157), (60, 168), (61, 177), (62, 183)], 2.8)
    r("orchard", [(110, 116), (112, 126), (108, 134), (112, 142), (120, 146), (130, 138)], 2.4)
    r("kopje_e", [(102, 115), (105, 104), (101, 94), (99, 88), (98, 80)], 3)
    r("kopje_w", [(30, 108), (24, 101), (27, 93), (31, 88), (31, 78)], 2.8)
    r("shore_w", [(78, 187), (92, 180), (103, 166), (112, 156), (121, 150), (131, 138)], 2.4)
    # Kopje Highlands.
    r("k1", [(112, 75.5), (104, 76), (98, 79), (86, 71), (70, 72), (56, 69), (42, 74), (31, 77), (26, 70), (29, 62), (30, 54)], 2.8, ch="d")
    r("k2", [(30, 54), (40, 49), (54, 47), (66, 51), (80, 46), (92, 43), (103, 42), (112, 42), (122, 41)], 2.8, ch="d")
    r("k3", [(60, 49), (61, 40), (61, 32), (61, 26)], 2.8, ch="d")
    r("k4", [(61, 26), (52, 25), (44, 24), (39, 20), (37, 16)], 2.4, ch="d")
    r("k5", [(61, 26), (74, 25), (79, 21), (78, 14), (70, 11)], 2.6, ch="d")
    # Whisper Woods.
    r("w1", [(160.5, 60), (152, 52), (152, 42), (158, 33), (154, 26)], 2.6, ch="d")
    r("w2", [(122, 41), (132, 37), (138, 28), (147, 25), (158, 27), (168, 32), (180, 34), (193, 37), (201, 38.5), (210, 38.5)], 2.6, ch="d")
    r("w3", [(138, 28), (133, 20), (134, 14)], 2.2, ch="d")
    r("w4", [(180, 34), (173, 24), (172, 15), (163, 12), (153, 15), (147, 25)], 2.2, ch="d")
    # Fern Vale.
    r("v1", [(212, 100.5), (222, 99), (234, 93), (248, 98), (256, 94), (266, 90), (276, 96), (286, 102), (291, 111)], 3)
    r("v2", [(224, 99), (226, 109), (230, 121), (244, 125), (260, 122), (274, 118), (290, 113)], 2.6, ch="d")
    r("v3", [(252, 97), (254, 86), (253, 76), (253, 66), (255, 60)], 3)
    r("v4", [(288, 104), (293, 94), (291, 84)], 2.4, ch="d")
    # Emberpeak.
    r("e1", [(255, 60), (244, 61), (232, 59)], 2.6)
    r("e2", [(255, 60), (268, 62), (281, 57), (285, 50), (284, 42), (274, 40), (262, 41), (256, 38), (255, 31), (257, 25), (264, 24)], 2.8)
    r("e3", [(258, 37), (249, 37), (241, 35), (235, 31), (234, 23)], 2.4)
    # Goat track to the hidden shelf on the west cliffs.
    r("k6", [(30, 62), (22, 55), (22, 40), (23, 26), (23, 15), (24, 10)], 2, ch="d")
    # Moonlit Lagoon.
    r("ring", [(62, 183), (74, 185), (86, 192), (90, 203), (85, 214), (70, 222), (54, 224), (38, 222), (28, 214), (23, 204), (27, 192), (38, 185), (50, 182), (62, 183)], 2.4, ch="d")
    # Skerries.
    r("s1", [(168, 196), (168, 203), (166, 211), (160, 217), (154, 224)], 2.8, ch="n")


def mend(m):
    """Fills one-tile holes left where roads meet."""
    for _ in range(2):
        for ch in "pd":
            n = sum((np.roll(m.g == ch, s, a)).astype(int) for s in (1, -1) for a in (0, 1))
            m.g[(n >= 3) & m.is_("gmfjdrbs") & (m.g != ch) & m.keep] = ch


def lamps(m, pts):
    for x, y in pts: m.put("lamp_post", x, y)


def cottage(m, npc, kind, x, y, mail=True):
    hx, hy = m.building(f"cottage_{kind}", x, y)
    m.spot(f"home_{npc}", hx, hy)
    if mail: m.put("mailbox", x + 5, y + 1) if not m.solid[y + 1, x + 5] and m.g[y + 1, x + 5] in "gmsfdjrbn" else None
    link(m, hx, hy)
    for dx in (0, 1, 3, 4):
        if m.rng.random() < .75 and m.g[y + 1, x + dx] in "gmfj": m.put("flower_patch", x + dx, y + 1)


def link(m, x, y, width=1.7):
    """Garden path from a doorstep to the nearest road, going down first."""
    best = None
    for ty in range(max(0, y), min(H, y + 16)):
        for tx in range(max(0, x - 14), min(W, x + 15)):
            if m.paths[ty, tx]:
                c = abs(tx - x) + abs(ty - y) * .8
                if best is None or c < best[0]: best = (c, tx, ty)
    if best is None: return
    _, tx, ty = best
    mid = (x + .5 + (tx - x) * .3, y + .5 + (ty - y) * .7)
    m.road([(x + .5, y + .5), mid, (tx + .5, ty + .5)], width, ch=m.g[ty, tx] if m.g[ty, tx] in "dn" else "p", over="gmfsdjrbn")


def travel(m, x, y, only=None): m.put("travel_post", x, y, only=only); m.low[y:y + 4, x - 1:x + 2] = True; m.keep[y:y + 3, x - 1:x + 2] = True


def sign(m, x, y, text, **when): m.put("signpost", x, y, text=text, **when); m.keep[y + 1, x] = True; m.low[y:y + 4, x] = True


# --- places -------------------------------------------------------------------
def village(m):
    m.put("fountain_broken", 159, 111, unless="fix_fountain")
    m.put("plaza_fountain", 159, 111, only="fix_fountain", force=True)
    m.spot("fountain", 160, 113); m.spot("plaza", 156, 114); m.spot("spawn", 163, 114); m.spot("plaza_bench", 153, 110)
    m.put("project_fix_fountain", 164, 109); m.put("notice_board", 166, 115); m.put("bench", 152, 109); m.put("bench", 167, 109)
    m.put("choir_stage", 154, 107); m.spot("plaza_stage", 156, 106)
    m.put("statue_founders", 164, 106); travel(m, 150, 112)
    m.building("house_town_hall", 140, 100, "town_hall")
    m.building("house_museum", 172, 101, "museum")
    m.building("house_general_store", 138, 113, "general_store")
    m.building("house_bakery", 176, 112, "bakery")
    m.building("house_tailor", 129, 127, "tailor")
    m.building("house_post_office", 188, 125, "post_office")
    m.building("house_workshop", 190, 107 + 2, "workshop")
    for z in ("town_hall", "museum", "general_store", "bakery", "tailor", "post_office", "workshop"):
        link(m, *m.spots[f"door_{z}"], 2.6)
    cottage(m, "bronwyn", "dino", 128, 103)
    cottage(m, "rexford", "dino", 177, 121)
    cottage(m, "pip", "seal", 146, 126)
    cottage(m, "coralie", "seal", 169, 126)
    cottage(m, "ankie", "dino", 192, 119)
    cottage(m, "stig", "dino", 119, 112)
    for x, y in ((154, 112), (166, 112)):
        m.fill(m.rect(x, y - 1, x + 1, y), "m", "p")
        for a in (x, x + 1):
            for b in (y - 1, y): m.put("flower_patch", a, b)
    for x, y in ((158, 109), (159, 108), (160, 108), (161, 108), (162, 109)): m.put("flower_patch", x, y)
    # Market Street and the harbour.
    m.put("market_stall", 153, 120); m.put("market_stall", 165, 120); m.spot("market", 160, 122)
    m.put("crate_obj", 156, 120); m.put("barrel_obj", 152, 120); m.put("crate_obj", 168, 120)
    pier = m.rect(160, 132, 164, 153) | m.rect(156, 150, 168, 153) | m.rect(178, 132, 179, 144) | m.rect(176, 143, 181, 145)
    m.fill(pier, "k"); m.keep |= pier
    m.g[m.rect(150, 137, 172, 158) & m.is_("s") & (m.yy > 138)] = "w"
    m.put("bait_stall_obj", 166, 133); m.spot("dock", 165, 130); m.spot("dock_end", 162, 151)
    m.put("ferry_stall_obj", 164, 151)
    m.put("ferry_boat", 169, 153); m.put("project_mend_ferry", 157, 151)
    cottage(m, "saltwick", "seal", 197, 133)
    for x, y in ((152, 141), (182, 147), (175, 140)): m.put("rowboat", x, y)
    for x, y, k in ((157, 150, "barrel_obj"), (156, 153, "crate_obj"), (168, 150, "crate_obj"), (164, 134, "barrel_obj"), (176, 143, "barrel_obj"), (170, 133, "crate_obj")):
        m.put(k, x, y, force=False) if not m.solid[y, x] else None
    m.spot("dash_1", 160, 116); m.spot("dash_2", 140, 116); m.spot("dash_3", 137, 124); m.spot("dash_4", 150, 131)
    m.spot("dash_5", 178, 131); m.spot("dash_6", 186, 121); m.spot("dash_7", 173, 115)
    m.put("flag_village_dash", 158, 117)
    lamps(m, [(158, 88), (163, 88), (158, 98), (163, 98), (157, 126), (164, 126), (144, 117), (134, 113), (175, 129), (152, 129), (140, 128), (184, 117), (193, 129), (171, 107), (148, 107),
              (160, 133), (164, 142), (160, 142), (156, 150)])
    sign(m, 157, 120, "PEBBLE VILLAGE. Harbour: south. Baobab: north. Bakery: follow your nose.")
    sign(m, 147, 117, "WEST: Clover Meadow. EAST: Fern Vale. If you get lost, sit down. Someone will bring a snack.")
    sign(m, 200, 98, "DANGER: BRIDGE MOSTLY MISSING. The remaining bits are excellent. Signed, Ankie.", unless="repair_bridge")
    sign(m, 200, 98, "THE VALE BRIDGE. Built by everybody. Jumped on by Ankie. Fern Vale: straight across.", only="repair_bridge", force=True)
    m.put("project_repair_bridge", 198, 97)
    m.g[99:102, 203:214] = "k"; m.keep[98:103, 200:217] = True
    m.put("bridge_broken", 210, 101, unless="repair_bridge")
    for p in ((150, 134), (172, 134), (156, 134)): m.put("bench", *p)
    # The village green: a pocket garden behind the bakery.
    m.put("shrine", 131, 109); m.put("bench", 134, 109)


def burrow_lane(m):
    m.building("great_baobab", 157, 57, "home")
    # What a quarter, a half and three quarters of the work look like. All of it stays.
    for k, kind in enumerate(("trunk_braces", "trunk_lights_low", "trunk_lights_high"), 1):
        m.objects.append({"kind": kind, "x": 157, "y": 57, "if_project": f"grand_baobab@{k}"})
    m.g[m.rect(154, 58, 166, 61) & m.is_("gfm")] = "p"; m.keep |= m.rect(153, 58, 168, 62)
    m.spot("baobab_roots", 158, 59)  # for sitting beside the round door, not in it
    m.put("project_grand_baobab", 154, 60); m.put("mailbox", 165, 58); m.put("bench", 166, 61); m.put("lamp_post", 156, 62); m.put("lamp_post", 165, 62)
    # Once she is mended: lights and flowers all round the roots.
    for p in ((154, 58), (166, 58), (155, 55), (165, 55)): m.put("lamp_post", *p, only="grand_baobab")
    for p in ((155, 58), (155, 57), (156, 57), (156, 56), (164, 57), (164, 56), (165, 57), (164, 58), (154, 57), (166, 57), (156, 54), (164, 54)):
        m.put("flower_patch", *p, only="grand_baobab")
    m.building("house_choir_hall", 124, 67, "choir_hall", ruin="ruin_choir_hall", project="rebuild_choir_hall")
    link(m, 128, 68, 3); m.put("project_rebuild_choir_hall", 134, 69)
    cottage(m, "granny", "hyrax", 137, 71); cottage(m, "nibbles", "hyrax", 131, 88)
    cottage(m, "veloria", "dino", 169, 74); cottage(m, "dassington", "hyrax", 180, 71); cottage(m, "twitch", "hyrax", 191, 71)
    cottage(m, "yowl", "hyrax", 143, 88); cottage(m, "parker", "dino", 170, 88)
    cottage(m, "sunny", "hyrax", 181, 87)
    travel(m, 156, 80)
    m.put("campfire", 152, 84); m.put("bench", 148, 83); m.put("bench", 154, 83)
    lamps(m, [(158, 71), (163, 71), (146, 80), (134, 77), (178, 82), (190, 79), (124, 79), (138, 95), (176, 95)])
    sign(m, 158, 75, "BURROW LANE. Please knock softly: somebody is always napping, and it is usually Granny.")
    sign(m, 131, 70, "Choir practice at dusk. And midnight. And whenever Maestro Yowl feels a feeling.")
    sign(m, 163, 64, "THE GREAT BAOBAB. Free burrow inside for every newcomer. Mind the roots, they mind you.")


def beach(m):
    m.building("house_lighthouse", 255, 209, "lighthouse", ruin="house_lighthouse_dark", project="relight_lighthouse")
    m.g[m.rect(253, 210, 259, 213) & m.is_("gsm")] = "p"; m.keep |= m.rect(253, 210, 259, 213)
    m.put("project_relight_lighthouse", 260, 211); m.spot("lighthouse_point", 256, 214)
    cottage(m, "bristle", "seal", 261, 201); travel(m, 252, 206)
    cottage(m, "nerida", "seal", 279, 158)
    travel(m, 231, 159)
    m.spot("beach_fire", 240, 176, 2); m.put("campfire", 238, 175)
    for p in ((235, 173), (240, 172), (235, 177)): m.put("log_pile", *p)
    m.spot("beach_towels", 233, 183, 1)
    for x, y in ((231, 180), (234, 184), (237, 188), (229, 176)): m.put("towel_obj", x, y); m.put("beach_umbrella_obj", x + 1, y - 1)
    m.spot("surf_rock", 231, 194); m.put("big_rock", 229, 193)
    # Tide caves open where the vale's cliff meets the cove.
    x = 286
    y = max(int(v) for v in np.nonzero(m.g[:, x] == "C")[0] if 120 < v < 142)
    cave_mouth(m, "tide_caves", x, y)
    m.spot("tidepools", 291, 146, 2)
    for a, b in ((288, 144), (293, 147), (296, 142), (292, 152), (297, 149), (290, 157), (296, 155)):
        m.fill(m.ellipse(a + 1, b, 2.6, 2.2, .3), "r", "sg"); m.put("tide_pool", a, b); m.used[b - 1:b + 1, a:a + 2] = True
    m.put("shipwreck", 268, 188); m.shade("shipwreck", 268, 188); m.put("barrel_obj", 275, 189); m.put("crate_obj", 267, 190)
    m.spot("swim_1", 223, 177); m.spot("swim_2", 208, 172); m.spot("swim_3", 190, 162); m.spot("swim_4", 172, 170); m.spot("swim_5", 188, 184); m.spot("swim_6", 214, 187)
    m.put("flag_bay_swim", 226, 172)
    lamps(m, [(215, 144), (230, 154), (244, 175), (250, 186), (254, 199), (260, 206)])
    sign(m, 214, 150, "SUNRISE BEACH. Lifeguard on duty: Pip (seven and three quarters). Lighthouse: keep going until you run out of land.")
    sign(m, 283, 139, "TIDE CAVES. Dark, damp, delightful. Bring a lantern and an indoor voice.")
    sign(m, 252, 212, "Lighthouse. Visitors welcome. Seagulls are not visitors, they are a situation.")
    # Secret: a message-bottle nook on the sandbar and the far islet.
    m.put("towel_obj", 185, 172); m.put("beach_umbrella_obj", 187, 171); m.put("shrine", 288, 207); m.put("coconut_palm", 291, 208)


def cave_mouth(m, zone, x, y, project=None, rubble=None):
    """A mouth in a cliff whose bottom tile is (x, y); the cliff rises three tiles around it."""
    for a in range(x - 2, x + 3):
        for b in range(y - 3, y + 1): m.g[b, a] = "C"
        b = y + 1
        while m.g[b, a] == "C": m.g[b, a] = "p"; b += 1
    m.g[y, x] = "c"
    m.put(f"door_{zone}", x, y, only=project)
    m.keep[y - 5:y + 4, x - 2:x + 3] = True; m.used[y - 5:y + 1, x - 2:x + 3] = True
    m.g[m.rect(x - 1, y + 1, x + 1, y + 2) & m.is_("gmfsdjrb")] = "p"
    if rubble: m.put(rubble, x - 1, y + 1, unless=project)
    m.spot(f"door_{zone}", x, y + 1)


def meadow(m):
    m.building("farm_barn", 42, 106); m.spot("farm_barn", 45, 107); m.building("windmill", 53, 104)
    cottage(m, "tilly", "dino", 70, 107)
    # The big communal field: plenty of furrows, plenty of room for more.
    x0, y0, x1, y1 = 22, 116, 57, 142
    m.g[m.rect(x0, y0, x1, y1) & m.is_("gmsr")] = "m"
    for a in range(24, 54, 11):
        for b in (119, 128, 136): m.fill(m.rect(a, b, a + 8, b + 4 + (b == 128)), "d", "mg")
    gates = {(x1, 124), (x1, 125), (x1, 126), (39, y0), (40, y0), (41, y0), (39, y1), (40, y1), (41, y1), (x0, 128), (x0, 129), (x0, 130)}
    m.fence(x0, y0, x1, y1, gates)
    m.keep |= m.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1)
    m.spot("farm_field", 34, 127); m.spot("farm_gate", 60, 125)
    m.road([(58, 125.5), (63, 125.5)], 3); m.road([(40.5, 111), (40.5, 115)], 2.6)
    m.put("seed_stall_obj", 58, 121); m.put("hay_bale", 59, 116); m.put("hay_bale", 50, 108); m.put("hay_bale", 36, 108); m.put("barrel_obj", 41, 107)
    travel(m, 66, 123)
    # Orchard in neat, slightly wonky rows.
    kinds = ["apple_tree", "cherry_tree", "peach_tree", "orange_tree"]
    for j, b in enumerate((122, 126, 130, 134)):
        for i, a in enumerate((97, 101, 105)):
            m.deco(kinds[j], a + (j % 2), b, "gm")
        for a in (115, 119, 123): m.deco(kinds[(j + 2) % 4], a + (j % 2), b, "gm")
    m.spot("orchard", 110, 130)
    m.spot("beehives", 119, 107)
    for x, y in ((116, 105), (119, 104), (122, 105)): m.put("beehive", x, y)
    m.put("bench", 60, 143); m.put("bench", 78, 151); m.put("campfire", 80, 143)
    m.fill(m.rect(74, 141, 75, 146), "k", "w"); m.fill(m.rect(74, 139, 75, 141), "p", "gm"); m.keep |= m.rect(74, 139, 75, 146)
    lamps(m, [(104, 113), (76, 111), (60, 113), (62, 134), (56, 149), (110, 119)])
    sign(m, 106, 118, "CLOVER MEADOW. Please do not eat the clover. (This sign is for you, Tilly.)")
    sign(m, 61, 127, "COMMUNITY FIELD. Dig, sow, water, repeat. Helping a neighbour's turnip is good luck.")
    sign(m, 58, 152, "South: Moonlit Lagoon. Nicest after dark, when it remembers to glow.")
    # Secret clearing in the north-west corner.
    m.put("mushroom_ring", 34, 97); m.put("stump", 37, 95); m.put("glow_shroom", 33, 95)


def kopje(m):
    sun = lambda x, y, s: (m.put("sun_rock", x, y), m.used.__setitem__((slice(y - 1, y + 1), slice(x, x + 3)), True), m.spot(s, x + 1, y))
    sun(48, 66, "kopje_sunrock"); sun(72, 44, "kopje_sunrock2")
    m.spot("kopje_top", 69, 13, 2); m.put("shrine", 66, 9); m.put("bench", 71, 9); m.put("sun_rock", 60, 12)
    m.spot("kopje_lookout", 37, 15, 2); m.put("bench", 36, 11); travel(m, 64, 28)
    # Natural amphitheatre above the choir hall.
    m.fill(m.ellipse(103, 68, 6, 4, .15), "r", "gm")
    m.put("choir_stage", 101, 69); m.spot("choir_rocks", 103, 67, 2)
    for p in ((97, 66), (108, 66), (98, 72), (107, 72)): m.put("boulder_mossy", *p)
    x = 88
    y = max(int(v) for v in np.nonzero(m.g[:, x] == "C")[0] if 24 < v < 42)
    cave_mouth(m, "ember_caves", x, y, "clear_mine", "mine_rubble")
    m.road([(x + .5, y + 1.5), (x + .5, 44)], 3, ch="d", over="grmd")
    m.spot("kopje_mine", x + 4, y + 3); m.put("project_clear_mine", x + 4, y + 1); m.put("lamp_post", x - 3, y + 2)
    m.put("crate_obj", x - 4, y + 2); m.put("barrel_obj", x - 4, y + 3); m.put("log_pile", x + 6, y + 3)
    cottage(m, "boulder", "hyrax", 74, 41); cottage(m, "pterry", "dino", 44, 18)
    m.put("campfire", 52, 27)
    m.spot("kopje_secret", 24, 9, 1); m.put("shrine", 23, 7); m.put("sun_rock", 20, 10)
    for i, p in enumerate(((98, 82), (85, 71), (56, 69), (30, 58), (54, 47), (61, 29))): m.spot(f"climb_{i + 1}", *p)
    m.put("flag_kopje_scramble", 96, 81)
    travel(m, 34, 74)
    lamps(m, [(101, 90), (94, 74), (34, 81), (64, 48), (106, 44), (58, 30)])
    sign(m, 104, 97, "KOPJE HIGHLANDS. Sunbathing in progress. Do not disturb the pile.")
    sign(m, 92, 40, "OLD MINE. Closed due to rocks. Boulder says it was not him, and he is a hyrax.", unless="clear_mine")
    sign(m, 92, 40, "OLD MINE. Open. Mind your head. If you hear a sigh, ask it what's wrong. Signed, Boulder.", only="clear_mine", force=True)
    sign(m, 40, 16, "LOOKOUT. On a clear day you can see the Skerries. On a foggy day you can see the fog.")
    sign(m, 57, 50, "Up: more kopje. Up again: suspiciously even more kopje.")


def vale(m):
    m.spot("vale_gate", 215, 100); travel(m, 219, 96)
    m.spot("vale_nest", 270, 83, 2)
    m.road([(265, 91), (268, 87), (270, 84)], 2.4, ch="d")
    for p in ((267, 80), (271, 79), (274, 83)): m.put("dino_nest_decor", *p)
    m.put("bones_decor", 264, 82)
    m.spot("vale_swamp", 246, 122, 1); m.spot("vale_falls", 290, 82, 1)
    m.road([(246, 124), (246, 116)], 2.2, ch="d")
    m.spot("vale_ruins", 292, 116, 2)
    # Ruins of the first bay-folk: a broken square of walls around an old shrine.
    m.fill(m.ellipse(292, 117, 7, 5, .1), "p", "jg")
    for i in range(64):
        a = i / 64 * math.tau
        x, y = round(292 + 8 * math.cos(a)), round(117 + 5.4 * math.sin(a))
        if i % 9 not in (0, 1) and not m.paths[y, x] and not m.solid[y, x] and not (y < 115 and 290 < x < 295): m.put("stone_wall", x, y)
    for x, y in ((288, 115), (296, 115), (296, 120)): m.put("stone_wall", x, y)
    m.put("shrine", 292, 112); m.put("statue_founders", 288, 118); m.put("bones_decor", 294, 119)
    for i, p in enumerate(((220, 99), (234, 94), (249, 98), (266, 91), (284, 101), (274, 118), (232, 121))): m.spot(f"jungle_{i + 1}", *p)
    m.put("flag_vale_run", 221, 97)
    m.put("campfire", 240, 104); m.put("log_pile", 237, 103); m.put("log_pile", 242, 103)
    # Vines: a shortcut down to the beach for those with claws.
    for x in range(240, 243):
        ys = [y for y in range(122, 138) if m.g[y, x] == "C"]
        m.g[ys, x] = "v"; m.keep[min(ys) - 2:max(ys) + 3, x] = True
    lamps(m, [(226, 96), (246, 94), (262, 95), (283, 99), (257, 80), (264, 125)])
    sign(m, 217, 103, "FERN VALE. Everything here is bigger than you. Everything here is also friendlier than you'd think.")
    sign(m, 256, 78, "EMBERPEAK, uphill. Warm all year. Do not toast marshmallows directly on the volcano (again).")
    sign(m, 286, 107, "Ruins. Older than the bay's oldest hyrax, who would like it known she is only a little old.")


def woods(m):
    m.spot("woods_glade", 154, 25, 2); m.fill(m.ellipse(154, 23, 7, 4.5, .2), "g", "f")
    m.put("mushroom_ring", 150, 21); m.put("stump", 158, 21); m.put("bench", 156, 20)
    m.spot("woods_pond", 170, 27, 1); m.put("bench", 168, 24)
    m.spot("woods_shrine", 134, 14, 2); m.put("shrine", 134, 11); m.put("lamp_post", 131, 13); m.put("lamp_post", 138, 13)
    m.spot("woods_hollow", 127, 27, 2); m.fill(m.ellipse(127, 26, 5, 4, .2), "g", "f"); m.put("log_pile", 124, 24); m.put("mushroom_ring", 126, 25)
    m.road([(136, 31), (131, 29), (128, 27)], 1.8, ch="d")
    cottage(m, "clementine", "hyrax", 160, 40); travel(m, 149, 39)
    m.put("campfire", 163, 22)
    lamps(m, [(150, 30), (141, 24), (166, 34), (189, 34), (150, 48)])
    sign(m, 155, 45, "WHISPER WOODS. Shh. The trees are telling a joke and the ending is a long way off.")
    sign(m, 197, 35, "Rope bridge. Strong enough for one sauropod or nine hyraxes. The vines beyond need climbing claws.")
    for x in range(208, 214):
        for y in (37, 38, 39):
            if m.level[y, x] == 1 and m.g[y, x] == "p" and (m.level[y, x - 2:x + 1] == 0).any(): m.g[y, x] = "v"


def ember(m):
    m.spot("ember_foot", 253, 77); travel(m, 249, 78)
    m.building("house_spa", 228, 57, "spa", ruin="ruin_spa", project="restore_springs")
    link(m, 231, 58, 2.6); m.put("project_restore_springs", 236, 56)
    m.spot("ember_springs", 244, 61)
    cottage(m, "moss", "seal", 269, 58)
    m.put("bench", 251, 58); m.put("bench", 233, 63)
    m.spot("ember_forge", 283, 43); m.put("furnace_obj", 286, 41); m.put("workbench_obj", 289, 42); m.put("log_pile", 287, 45); m.put("barrel_obj", 290, 44)
    m.spot("ember_rim", 263, 25, 2); m.put("bench", 266, 23); travel(m, 281, 39)
    m.put("shrine", 276, 24); m.spot("ember_secret", 234, 21, 1); m.put("shrine", 233, 18)
    for p in ((242, 55), (236, 62), (250, 66), (257, 35), (272, 36), (250, 23), (275, 21), (245, 44), (225, 62), (290, 60), (233, 42)): m.put("steam_vent", *p)
    lamps(m, [(256, 67), (250, 74), (258, 57), (280, 53), (288, 48), (252, 34)])
    sign(m, 257, 63, "WEST: Hot Springs. EAST: the Forge. DOWN THE MIDDLE: lava. We advise west or east.")
    sign(m, 260, 23, "CRATER RIM. The volcano is not angry. It is just very, very enthusiastic.")


def lagoon(m):
    m.spot("lagoon_shore", 66, 185); m.put("sunstone_stall_obj", 65, 182)
    m.spot("lagoon_glow", 28, 199, 1); m.spot("lagoon_isle", 56, 206, 2)
    cottage(m, "selkie", "seal", 78, 181); travel(m, 58, 180)
    m.put("moon_gate_closed", 55, 202, unless="moon_gate@1"); m.put("moon_gate_open", 55, 202, only="moon_gate")
    # It wakes a quarter at a time.
    for kind, since, until in (("moon_gate_swept", "@1", "@2"), ("moon_gate_stirring", "@2", "@3"), ("moon_gate_ajar", "@3", "")):
        m.objects.append({"kind": kind, "x": 55, "y": 202, "if_project": f"moon_gate{since}", "unless_project": f"moon_gate{until}"})
    m.put("door_crystal_grotto", 56, 199, only="moon_gate"); m.spot("door_crystal_grotto", 56, 200)
    m.fill(m.rect(54, 200, 54, 202), "C"); m.fill(m.rect(58, 200, 58, 202), "C"); m.fill(m.rect(55, 202, 57, 203), "p")
    m.used |= m.rect(51, 194, 61, 202)
    m.put("project_moon_gate", 70, 187); m.put("shrine", 50, 207)
    m.put("campfire", 73, 181); m.put("bench", 92, 203); m.put("bench", 44, 226); m.put("bench", 20, 203)
    m.g[m.rect(89, 200, 91, 206) & m.is_("w")] = "k"
    lamps(m, [(56, 186), (80, 189), (87, 209), (40, 219), (30, 191)])
    sign(m, 63, 188, "MOONLIT LAGOON. Swim at your own wonder. Flippers strongly recommended for the deep bit.")
    sign(m, 70, 219, "Shh. The water is listening. It is a very good listener, actually. Tell it about your day.")


def skerries(m):
    pier = m.rect(166, 192, 169, 206)
    m.g[pier & m.is_("Dw")] = "k"; m.g[m.rect(164, 192, 171, 194)] = "k"; m.keep |= pier | m.rect(164, 192, 171, 194)
    m.spot("skerries_dock", 168, 205); travel(m, 172, 206, only="mend_ferry")
    m.put("igloo", 147, 217); m.shade("igloo", 147, 217); m.spot("home_flop", 148, 218); m.spot("skerries_igloo", 151, 219)
    m.keep |= m.rect(146, 218, 153, 220)
    # The belly-slide: one long ribbon of ice from the knoll, right round the island and home.
    run = [(178, 209), (188, 210), (198, 212), (202, 219), (194, 225), (182, 222), (173, 226), (176, 234), (166, 239), (155, 235), (157, 229)]
    ice = m.stroke(run, 4.6, .3) & ~m.is_("Dw")
    m.g[ice] = "i"; m.keep |= dilate(ice)
    for i, p in enumerate(((179, 209), (197, 212), (194, 225), (174, 227), (167, 238), (157, 231))): m.spot(f"slide_{i + 1}", *p)
    m.put("flag_belly_slide", 177, 206)
    m.road([(168, 208), (175, 210)], 2.6, ch="n", over="nC")
    m.fill(m.ellipse(147, 227, 5, 3, .3), "i", "n"); m.spot("skerries_ice", 147, 228, 1)
    m.fill(m.ellipse(122, 226, 4, 3, .3), "i", "n"); m.spot("skerries_floe", 122, 226, 1)
    m.put("shrine", 224, 235); m.put("campfire", 155, 216); m.put("log_pile", 152, 214)
    lamps(m, [(170, 206), (161, 212), (150, 221)]) 
    sign(m, 164, 208, "SEAL SKERRIES. Bellies only on the slide. Feet are for people who hate fun.")
    sign(m, 175, 206, "BELLY-SLIDE CUP. Undefeated champion: Flop. Also the only entrant until recently.")


def sea(m):
    for x, y in ((226, 181), (205, 168), (187, 158), (169, 166), (185, 187), (211, 191), (140, 176), (120, 188), (236, 222), (100, 236), (275, 222), (6, 160)):
        if m.g[y, x] in "Dw": m.put("buoy", x, y)
