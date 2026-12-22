"""Plants, stones and clutter: clustered by noise so each region has groves, glades and open ground."""
import numpy as np

from lib import distance

TREES = {"P": {"oak_tree": 5, "birch_tree": 3, "apple_tree": 1}, "B": {"acacia_tree": 5, "oak_tree": 2, "marula_tree": 1, "baobab_small": .6}}


def dress(m, level):
    n1, n2, n3 = m.noise.field(11, 2), m.noise.field(6, 2), m.noise.field(4)
    grove = np.clip((n1 - .5) * 5, 0, 1)
    R = lambda k: m.region == k
    road = distance(m.is_("pk"), 8)
    calm = np.where(road < 2, 0, 1)
    shore = distance(m.is_("wD"), 10)
    foot = np.zeros_like(calm)
    s = lambda mask, table, density, spacing=2, **kw: m.scatter(mask, table, density, spacing, **kw)

    # Pebble Village and Burrow Lane: garden trees, hedges of flowers.
    s(R("P"), {"oak_tree": 5, "birch_tree": 3, "cherry_tree": .7, "apple_tree": .7}, grove * .5 * calm, 3, on="gm")
    s(R("B"), {"acacia_tree": 5, "oak_tree": 2, "marula_tree": .8, "baobab_small": .7, "fig_tree": .5}, grove * .5 * calm, 3, on="gm")
    s(R("P") | R("B"), {"flower_patch": 6, "tall_grass": 2}, (n2 > .56) * .55, 1, on="gm")
    s(R("P") | R("B"), {"berry_bush": 2, "blueberry_wild": 1, "small_rock": 1, "stump": .4, "gooseberry_bush": 1}, .02, 3, on="gm")
    s((R("P")) & (road < 8), {"palm_tree": 3, "coconut_palm": 1}, .05, 4, on="s")

    # Sunrise Beach: palms at the back of the sand, shells of life at the front.
    s(R("S"), {"palm_tree": 6, "coconut_palm": 2, "banana_tree": .6}, np.where(shore > 5, .10 + grove * .3, .01) * calm, 3, on="gs")
    s(R("S"), {"tall_grass": 4, "flower_patch": 3, "berry_bush": .6, "prickly_pear_cactus": .5}, (n2 > .5) * .35, 1, on="g")
    s(R("S"), {"small_rock": 3, "big_rock": 1, "log_pile": .4}, .012, 4, on="s")
    s(R("S") | R("L") | R("P"), {"seaweed_patch": 3, "kelp_bed": 2, "coral_patch": 3}, (n3 > .5) * (shore == 0) * .16, 2, on="w")
    s(R("S") & (m.xx > 270), {"seaweed_patch": 1, "coral_patch": 1}, .1, 2, on="r")

    # Clover Meadow: open, with copses, hay and banks of flowers.
    s(R("M"), {"oak_tree": 6, "birch_tree": 3, "acacia_tree": 2, "marula_tree": .7, "apple_tree": .5}, np.clip((n1 - .6) * 6, 0, .6) * calm, 3, on="gm")
    s(R("M"), {"flower_patch": 6, "tall_grass": 4}, (n2 > .55) * .5, 1, on="gm")
    s(R("M"), {"berry_bush": 2, "raspberry_bush": 2, "blueberry_wild": 1, "gooseberry_bush": 1, "small_rock": 1.4, "hay_bale": .5, "clay_mound": .5}, .017, 3, on="gm")

    # Kopje Highlands: bare warm rock, aloes and thorn trees; ore gets better with height.
    K = R("K")
    s(K, {"acacia_tree": 6, "baobab_small": 1, "marula_tree": .8, "prickly_pear_cactus": 2}, (.05 + grove * .25) * calm, 3, on="gr")
    s(K, {"small_rock": 5, "big_rock": 4, "boulder_mossy": 3}, (.02 + (n2 > .58) * .14), 2, on="gr")
    s(K & (level == 1), {"copper_node": 4, "coal_node": 3, "clay_mound": 1, "small_rock": 2}, .022, 4, on="gr")
    s(K & (level == 2), {"copper_node": 3, "coal_node": 3, "iron_node": 4, "geode_rock": .5}, .032, 4, on="gr")
    s(K & (level >= 3), {"iron_node": 4, "gold_node": 2, "crystal_node": 1.5, "geode_rock": 1, "amethyst_node": 1}, .036, 4, on="gr")
    s(K, {"tall_grass": 5, "flower_patch": 2}, (n2 < .45) * .4, 1, on="g")

    # Fern Vale: walls of green with winding clearings.
    J = R("V")
    s(J, {"fern_tree": 7, "palm_tree": 2, "banana_tree": 1, "mango_tree": .8, "bamboo_clump": 3, "fig_tree": .6}, (.12 + grove * .6) * calm, 2, on="jg")
    s(J, {"fern_clump": 6, "tall_grass": 2, "flower_patch": 1.4}, (.08 + (n2 > .5) * .4), 1, on="jg")
    s(J, {"boulder_mossy": 3, "amber_node": 2, "big_rock": 1, "raspberry_bush": 1, "clay_mound": 1, "bones_decor": .5, "stump": .6}, .022, 4, on="jg")
    s(J, {"lily_pads": 4, "reed_clump": 3}, .12, 2, on="w")

    # Whisper Woods: the thickest trees, mushrooms and moss.
    F = R("W")
    s(F, {"pine_tree": 7, "birch_tree": 3, "oak_tree": 3}, (.16 + grove * .6) * calm, 2, on="fg")
    s(F, {"fern_clump": 4, "mushroom_ring": .5, "tall_grass": 2, "flower_patch": 1, "glow_shroom": .7}, (.05 + (n2 > .52) * .3), 1, on="fg")
    s(F, {"boulder_mossy": 3, "stump": 2, "blueberry_wild": 2, "raspberry_bush": 1, "log_pile": 1, "small_rock": 1}, .025, 3, on="fg")
    s(F, {"lily_pads": 4, "reed_clump": 3}, .14, 2, on="w")

    # Emberpeak: basalt, vents, a few stubborn trees low down.
    X = R("E")
    s(X, {"basalt_node": 5, "coal_node": 3, "small_rock": 1, "big_rock": 1.5}, (.02 + (n2 > .56) * .09), 2, on="bdr")
    s(X & (level >= 3), {"iron_node": 3, "gold_node": 2.4, "geode_rock": 2, "crystal_node": 1}, .03, 4, on="bdr")
    s(X & (level >= 4), {"star_crystal": 1, "gold_node": 2}, .02, 6, on="bdr")
    s(X & (level <= 2), {"acacia_tree": 3, "prickly_pear_cactus": 3, "pine_tree": 1.5}, (.03 + grove * .16) * calm, 3, on="bd")
    s(X, {"steam_vent": 1, "tall_grass": 1.4}, .02, 3, on="bd")

    # Moonlit Lagoon: willowy birches and things that glow.
    G = R("L")
    s(G, {"birch_tree": 5, "pine_tree": 3, "fern_tree": 1, "peach_tree": .4}, (.05 + grove * .45) * calm, 3, on="gf")
    s(G, {"glow_shroom": 4, "fern_clump": 2, "flower_patch": 3, "tall_grass": 3}, (.05 + (n2 > .52) * .3), 1, on="gf")
    s(G, {"crystal_cluster": 1.5, "boulder_mossy": 2, "amethyst_node": .8, "crystal_node": .8, "berry_bush": 1, "stump": 1}, .018, 4, on="gf")
    s(G & (m.yy > 184) & (m.yy < 222) & (m.xx > 24) & (m.xx < 88), {"lily_pads": 3, "reed_clump": 3}, .15, 2, on="w")

    # Skerries: snow, spikes, driftwood and hardy pines.
    Z = R("I")
    s(Z, {"pine_tree": 1}, np.clip(grove, 0, .35) * calm, 3, on="n")
    s(Z, {"ice_spike": 4, "ice_node": 4, "small_rock": 1, "crystal_node": .7, "iron_node": .6}, .045, 3, on="n")
    s(Z, {"seaweed_patch": 1, "kelp_bed": 2}, .05, 2, on="w")
    # Reeds along fresh water.
    s((R("M") | R("P") | R("B")) & (m.yy < 158), {"reed_clump": 3, "lily_pads": 1}, .10, 2, on="w")
