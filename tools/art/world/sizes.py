"""Footprints, sprite canvases and flags of every map object. Source of docs/OBJECT_SIZES.md; build.py enforces it."""
import pathlib

SEASONS = ["spring", "summer", "autumn", "winter"]
OBJ = {}


def o(ids, solid, size, ox=0, door=None, flags="", light=0, note=""):
    """flags: S seasonal, W only an extra `<id>_winter`, D has depleted, F flat (under characters), O over what stands on the same tile, A animated. ox: pixels left of the anchor tile."""
    for i in ids.split():
        assert i not in OBJ, i
        OBJ[i] = dict(solid=solid, size=size, ox=ox, door=door, flags=flags, light=light, note=note)


# --- trees: trunk stands on the anchor tile
o("oak_tree birch_tree", (1, 1), (48, 60), 16, flags="S", note="depleted = `stump`")
o("pine_tree", (1, 1), (48, 64), 16, flags="S", note="depleted = `stump`")
o("palm_tree", (1, 1), (56, 64), 20, flags="S", note="depleted = `stump`")
o("acacia_tree", (1, 1), (64, 56), 24, flags="S", note="depleted = `stump`")
o("fern_tree", (1, 1), (56, 56), 20, flags="S", note="depleted = `stump`")
o("baobab_small", (2, 1), (56, 64), 12, flags="S", note="depleted = `stump`")
o("apple_tree orange_tree cherry_tree peach_tree mango_tree fig_tree marula_tree", (1, 1), (48, 56), 16, flags="SD")
o("banana_tree", (1, 1), (48, 56), 16, flags="SD")
o("coconut_palm", (1, 1), (56, 64), 20, flags="SD")
# --- bushes
o("berry_bush blueberry_wild raspberry_bush gooseberry_bush", (1, 1), (24, 22), 4, flags="SD")
o("prickly_pear_cactus", (1, 1), (24, 30), 4, flags="SD")
o("beehive", (1, 1), (20, 28), 2, flags="D")
o("bamboo_clump", (1, 1), (28, 48), 6, flags="SD")
o("kelp_bed", (0, 0), (24, 24), 4, flags="DA", note="in water")
o("reed_clump", (0, 0), (20, 28), 2, flags="SD")
# --- rocks
o("small_rock", (1, 1), (16, 14), flags="D")
o("big_rock", (2, 1), (32, 28), flags="D")
o("copper_node iron_node gold_node coal_node crystal_node amethyst_node basalt_node ice_node amber_node", (1, 1), (20, 22), 2, flags="D")
o("geode_rock", (1, 1), (24, 24), 4, flags="D")
o("clay_mound", (1, 1), (20, 16), 2, flags="D")
o("star_crystal", (1, 1), (24, 32), 4, flags="DA", light=2.5)
# --- buildings: full-width walls, door in the bottom row
o("house_general_store", (6, 3), (108, 100), 6, (4, 0), "S")
o("house_bakery", (6, 3), (108, 104), 6, (1, 0), "S")
o("house_tailor", (5, 3), (92, 100), 6, (2, 0), "S")
o("house_workshop", (7, 3), (124, 100), 6, (2, 0), "S", note="open forge on the right side")
o("house_museum", (9, 4), (156, 136), 6, (4, 0), "S")
o("house_post_office", (5, 3), (92, 120), 6, (2, 0), "S")
o("house_town_hall", (7, 4), (124, 144), 6, (3, 0), "S")
o("house_lighthouse", (3, 2), (64, 144), 8, (1, 0), "S", 6)
o("house_lighthouse_dark", (3, 2), (64, 144), 8, (1, 0), "S", note="unless relight_lighthouse; same footprint")
o("house_choir_hall", (9, 4), (156, 128), 6, (4, 0), "S")
o("ruin_choir_hall", (9, 4), (156, 128), 6, (4, 0), "S", note="unless rebuild_choir_hall; same footprint")
o("house_spa", (7, 3), (124, 100), 6, (3, 0), "S")
o("ruin_spa", (7, 3), (124, 100), 6, (3, 0), "S", note="unless restore_springs; same footprint")
o("trunk_braces", (0, 0), (176, 176), 32, flags="O", note="drawn over `great_baobab`, on the same tile")
o("trunk_lights_low trunk_lights_high", (0, 0), (176, 176), 32, flags="O", light=1.5, note="drawn over `great_baobab`, on the same tile")
o("great_baobab", (7, 3), (176, 176), 32, (3, 0), "S", 3, note="door = burrow door (`door_home`); canopy overhangs 2 tiles each side")
o("cottage_dino cottage_seal cottage_hyrax", (5, 3), (92, 88), 6, (2, 0), "S", note="door is only drawn; put `home_<npc>` just below it")
o("farm_barn", (7, 3), (124, 104), 6, (3, 0), "S", note="door is only drawn")
o("igloo", (4, 2), (68, 48), 2, (1, 0), "", 1, note="tunnel mouth is only drawn, facing the bottom-left tiles 1-2")
o("ferry_boat", (8, 2), (136, 104), 4, None, "", 2, note="floats on water beside the dock, bow right")
o("windmill", (3, 2), (88, 112), 20, (1, 0), "SA", note="door is only drawn")
# --- cave mouths and exits
o("door_tide_caves door_ember_caves door_crystal_grotto", (0, 0), (48, 48), 16, (0, 0), note="anchor = the walkable mouth tile, set into a cliff face; stand below it")
o("exit_general_store exit_bakery exit_tailor exit_workshop exit_museum exit_post_office exit_town_hall exit_lighthouse exit_choir_hall exit_spa exit_home",
  (0, 0), (32, 16), 8, (0, 0), "F", note="door mat")
o("exit_tide_caves exit_ember_caves exit_crystal_grotto", (0, 0), (32, 32), 8, (0, 0), "F", 2, note="pool of daylight")
# --- fixtures
o("travel_post", (1, 1), (24, 48), 4, flags="W", light=1.5)
o("notice_board", (2, 1), (32, 36), flags="W")
o("signpost mailbox", (1, 1), (16, 26), flags="W")
o("plaza_fountain", (3, 2), (56, 60), 4, flags="AW")
o("fountain_broken", (3, 2), (56, 60), 4, flags="W")
o("bench", (2, 1), (32, 24), flags="W")
o("lamp_post", (1, 1), (20, 48), 2, flags="W", light=4)
o("crystal_lamp", (1, 1), (20, 48), 2, flags="W", light=4)
o("market_stall seed_stall_obj bait_stall_obj ferry_stall_obj", (3, 1), (56, 52), 4, flags="W")
o("bell_stall_obj", (3, 1), (56, 52), 4, note="stands on the seabed")
o("sunstone_stall_obj", (3, 1), (56, 52), 4, flags="W", light=2)
o("sun_rock", (0, 0), (48, 32), flags="F", note="3x2 tiles, walkable so friends can pile on")
o("choir_stage", (0, 0), (80, 48), flags="F", note="5x3 tiles, walkable stage")
o("project_fix_fountain project_repair_bridge project_relight_lighthouse project_rebuild_choir_hall project_clear_mine project_restore_springs project_mend_ferry project_moon_gate project_grand_baobab project_diving_bell project_kopje_terrace project_lantern_walk project_lagoon_stage",
  (2, 1), (32, 40), flags="W")
o("flag_belly_slide flag_village_dash flag_bay_swim flag_kopje_scramble flag_vale_run", (1, 1), (24, 40), 0, flags="A")
o("campfire", (1, 1), (24, 30), 4, flags="A", light=4)
o("bridge_broken", (3, 3), (48, 48), note="covers a 3x3 section of any 3-wide plank bridge, either direction")
o("mine_rubble", (3, 1), (52, 36), 2, note="put its middle tile on the tile below the cave mouth")
o("moon_gate_closed", (3, 1), (56, 68), 4)
o("moon_gate_swept", (3, 1), (56, 68), 4, note="a quarter of the way")
o("moon_gate_stirring", (3, 1), (56, 68), 4, light=2, note="half")
o("moon_gate_ajar", (3, 1), (56, 68), 4, light=3, note="three quarters")
o("moon_gate_open", (0, 0), (56, 68), 4, flags="A", light=4, note="3 tiles wide, walk through")
o("log_pile", (2, 1), (32, 24))
o("hay_bale", (2, 1), (32, 24))
o("wood_fence", (1, 1), (16, 20), note="tiles left-right")
o("wood_fence_v", (1, 1), (16, 28), note="tiles up-down; end a column with `wood_fence`")
o("stone_wall", (1, 1), (16, 22), note="tiles left-right, stacks up-down")
o("flower_patch", (0, 0), (16, 16), flags="S")
o("tall_grass", (0, 0), (18, 20), 1, flags="S")
o("fern_clump", (0, 0), (24, 20), 4, flags="S")
o("mushroom_ring", (0, 0), (48, 32), flags="F", note="3x2 tiles")
o("lily_pads", (0, 0), (32, 16), flags="FS", note="2x1 tiles, on water")
o("seaweed_patch", (0, 0), (16, 20), flags="A", note="in water or on shore rocks")
o("coral_patch", (0, 0), (24, 20), 4)
o("bones_decor", (0, 0), (40, 20), flags="F")
o("dino_nest_decor", (2, 1), (32, 24))
o("statue_founders", (3, 2), (56, 68), 4, flags="W")
o("stump", (1, 1), (20, 18), 2, flags="S")
o("boulder_mossy", (2, 1), (36, 32), 2)
o("ice_spike", (1, 1), (20, 34), 2)
o("steam_vent", (0, 0), (20, 36), 2, flags="A")
o("tide_pool", (0, 0), (32, 32), flags="FA", note="2x2 tiles")
o("shipwreck", (6, 2), (112, 88), 8)
o("rowboat", (3, 1), (48, 28))
o("buoy", (1, 1), (16, 30), flags="A", light=1.5, note="in water")
o("beach_umbrella_obj", (1, 1), (48, 46), 16)
o("towel_obj", (0, 0), (16, 32), flags="F", note="1x2 tiles")
o("shrine", (2, 1), (36, 44), 2, light=1.5)
# --- interiors
o("bookshelf_obj", (2, 1), (32, 40))
o("counter_obj", (1, 1), (16, 24), note="tiles left-right")
o("museum_desk", (3, 1), (48, 34))
o("display_case", (1, 1), (16, 28))
o("skeleton_rex", (4, 2), (72, 72), 4)
o("skeleton_sauropod", (6, 2), (112, 80), 8)
o("aquarium_tank", (3, 1), (48, 44), flags="A", light=1.5)
o("bed_obj", (2, 2), (32, 42))
o("nest_obj", (1, 1), (24, 20), 4)
o("wardrobe_obj", (2, 1), (32, 44))
o("storage_chest", (1, 1), (20, 20), 2)
o("home_upgrade_desk", (2, 1), (32, 32))
o("workbench_obj", (2, 1), (32, 32))
o("stove_obj", (2, 1), (32, 44), light=1.5)
o("loom_obj", (2, 1), (32, 40))
o("furnace_obj", (2, 1), (32, 46), flags="A", light=3)
o("rug_obj", (0, 0), (48, 32), flags="F", note="3x2 tiles")
o("table_obj", (2, 1), (32, 26))
o("chair_obj", (1, 1), (16, 24))
o("plant_pot_obj", (1, 1), (20, 32), 2)
o("lamp_obj", (1, 1), (16, 36), light=3)
o("crate_obj", (1, 1), (16, 22))
o("barrel_obj", (1, 1), (16, 22))
o("post_shelf", (2, 1), (32, 40))
o("goods_shelf", (2, 1), (32, 40))
o("piano_obj", (2, 1), (32, 36))
o("stalagmite", (1, 1), (20, 32), 2)
o("crystal_cluster", (1, 1), (28, 32), 6, light=2)
o("cave_pool", (0, 0), (48, 32), flags="FA", note="3x2 tiles")
o("glow_shroom", (0, 0), (20, 22), 2, light=2)
# --- done together
o("big_pot", (2, 1), (40, 44), 4, flags="AW", light=2)
o("seesaw seesaw_left seesaw_right", (0, 0), (64, 32), note="4 tiles wide, over water; level, left end down, right end down. Seats: 7 px in from each end, plank top 17 px (level), 10 px (low), 24 px (high) above the anchor's bottom")
o("big_dig", (0, 0), (64, 48), flags="F", note="what stands on the maps; drawn as one of the four stages below")
o("big_dig_0 big_dig_1 big_dig_2 big_dig_3", (0, 0), (64, 48), flags="F", note="4x3 tiles; roped off, then the skeleton in three stages")
o("guestbook_obj", (1, 1), (20, 30), 2, flags="W")
# --- the ranch
o("door_ranch", (0, 0), (48, 48), 16, (0, 0), "W", note="gate; anchor = the walkable tile in the opening, fences go on either side")
o("exit_ranch", (0, 0), (32, 16), 8, (0, 0), "F", note="trodden earth")
o("ranch_shed", (5, 2), (92, 88), 6, (1, 0), "W", note="door is only drawn; feed room on the right")
o("ranch_nursery", (2, 1), (40, 40), 4, flags="W", light=2)
o("feed_trough", (2, 1), (32, 22), flags="W")
# --- the Sunken Garden
o("door_sunken_garden", (0, 0), (64, 80), 36, (0, 0), "W", 2, note="crane on dry shore; the bell hangs over the anchor, the crane's foot covers the 2 tiles left of it")
o("exit_sunken_garden", (0, 0), (32, 32), 8, (0, 0), "F", 1, note="light down the bell rope")
o("founders_bell", (3, 1), (56, 60), 4, light=1.5)
o("kelp_tall", (1, 1), (24, 64), 4, flags="A")
o("coral_fan", (1, 1), (32, 32), 8)
o("coral_fan_gold", (1, 1), (26, 26), 5)
o("coral_fan_rose", (1, 1), (20, 20), 2)
o("coral_branch", (1, 1), (32, 34), 8)
o("coral_tower", (2, 1), (36, 48), 2)
o("anemone", (0, 0), (24, 20), 4, flags="A")
o("sunken_arch", (0, 0), (64, 68), 8, note="3 tiles wide, walk through")
o("bubble_vent", (0, 0), (20, 40), 2, flags="A")
# --- in company: the town hall's book, and what a festival has when everybody has done a bit of it
o("bay_book_obj", (1, 1), (16, 34), note="stands in a row of counter_obj")
o("picnic_cloth_0 picnic_cloth_1 picnic_cloth_2 picnic_cloth_3", (0, 0), (80, 48), flags="F", note="5x3 tiles; empty to full")
o("egg_basket egg_basket_open", (2, 1), (32, 30), note="covered, and opened")
o("painted_egg_1 painted_egg_2 painted_egg_3 painted_egg_4 painted_egg_5 painted_egg_6", (0, 0), (16, 16), note="round the field when the basket is open")
o("snowbank_0 snowbank_1 snowbank_2 snowbank_3", (5, 2), (80, 48), note="a heap, then somewhere to sit")
o("long_table_1", (4, 1), (64, 44))
o("long_table_2", (7, 1), (112, 44))
o("long_table_3", (10, 1), (160, 44))
o("long_table_side", (2, 5), (32, 92), note="end on, to turn a corner with")
o("path_candle", (0, 0), (16, 24))
o("path_candle_lit", (0, 0), (16, 24), flags="A", light=1.8)
o("derby_scales derby_scales_level", (2, 1), (56, 52), 12)
o("lantern_afloat", (0, 0), (20, 28), 2, flags="A", light=1.6, note="on water; the lowest 8 px are its reflection")
o("lantern_far", (0, 0), (10, 14), flags="A", light=.8, note="the same, further out")
o("big_rocket", (1, 1), (32, 72), 8)
# --- the Muddle: a hatch in the meadow, the Cloakroom, the Sock Drawer
o("door_cloakroom", (0, 0), (48, 44), 16, (0, 0), light=1.5, note="hatch; anchor = the walkable mouth, the frame covers 3x2 tiles")
o("exit_cloakroom", (0, 0), (32, 32), 8, (0, 0), "F", 2, note="steps in a pool of daylight")
o("pegg pegg_6 pegg_12 pegg_18 pegg_24", (1, 1), (56, 76), 20, flags="A", note="eight arms, and as many hats as the number says")
o("dumb_waiter", (2, 1), (32, 52), light=1, note="the lift")
o("hook_rail", (0, 0), (48, 30), note="on a wall, 3 tiles wide")
o("old_wardrobe_obj", (0, 0), (56, 64), 12, flags="A", note="afterwards, in the Cloakroom")
o("muddle_stairs", (3, 2), (48, 32), light=1, note="down; the same place as `muddle_stairs_stuck`")
o("muddle_stairs_stuck", (3, 2), (48, 44), note="under something heavy, until enough has been settled")
o("muddle_stairs_up", (2, 1), (32, 48), light=2.5, note="against a wall")
o("lost_chest", (1, 1), (28, 28), 6, flags="D", note="depleted = opened")
o("sock_heap", (2, 1), (48, 34), 8)
o("sock_heap_small", (1, 1), (28, 22), 6)
o("drawers_tall", (2, 1), (32, 46))
o("umbrella_stand", (1, 1), (20, 38), 2)
o("coat_rack", (3, 1), (48, 46))
o("hat_boxes", (1, 1), (24, 40), 4)
o("washing_line", (0, 0), (80, 34), note="5 tiles wide, hangs over the heads")
o("laundry_basket", (1, 1), (28, 28), 6)
o("ironing_board", (3, 1), (48, 34))

# --- the Understory
o("door_hedge_hall", (3, 2), (64, 64), 8, (1, 0), note="steps down in the north wall of the ruins")
o("exit_hedge_hall", (0, 0), (32, 32), 8, (0, 0), "F", 2, note="daylight down the steps")
o("sir_privet", (2, 1), (56, 76), 12, note="keeps the door of the Understory")
o("round_window round_window_0 round_window_1 round_window_2 round_window_3 round_window_4 round_window_5", (0, 0), (64, 64), light=1.2, note="on the wall; panes set so far")
o("window_light window_light_0 window_light_1 window_light_2 window_light_3 window_light_4 window_light_5", (0, 0), (80, 48), flags="F", note="what the window lays on the floor")
o("root_well", (3, 1), (48, 64), light=1.2, note="the lift of the Understory")
o("root_stairs", (3, 2), (48, 44), flags="FD", note="a root lies across; depleted = free")
o("root_stairs_down", (0, 0), (48, 44), flags="F", note="the free ones, for the hall")
o("root_stairs_up", (0, 0), (48, 44), 16, flags="F", note="3 tiles wide, its tile is the middle one")
o("cloister_pillar", (1, 1), (28, 64), 6)
o("cloister_pillar_broken", (1, 1), (36, 40), 6)
o("cloister_arch", (0, 0), (80, 72), note="5 tiles wide, walk through")
o("cloister_fern", (1, 1), (56, 56), 20, note="a tree fern that is always in its spring, and nobody's timber")
o("fern_urn", (1, 1), (32, 40), 8)
o("light_shaft", (0, 0), (64, 96), 16, flags="OA", light=2)
o("great_root", (3, 1), (56, 32), 4)
o("cloister_chest", (1, 1), (32, 32), 8, flags="D", note="depleted = opened")
o("mossy_bench", (2, 1), (32, 24))
o("hedge_block", (1, 1), (20, 30), 2)
o("unmown_asleep", (4, 2), (72, 44), 4, flags="A", light=0, note="shorn, and dreaming")
o("moss_patch", (0, 0), (32, 20), flags="F")

HEAD = """# Object sizes

Generated by `tools/art/world/sizes.py` (edit there). Every id has a sprite in the `objects` atlas.

- **solid**: suggested `ObjectDef.solid` (w, h) in tiles: from the anchor tile extending **right and up** (up = smaller y). (0, 0) = walkable.
- **door**: tile of the drawn door relative to the anchor tile (dx, dy), always in the bottom row of the footprint. Put the
  `door_<zone>` object on that tile and the `door_<zone>` spot one tile below it. Leave 2 free tiles below each building.
- **sprite**: w x h px, bottom edge on the bottom of the anchor tile; **left** = px it overhangs to the left of the anchor tile
  (the sprite usually overhangs the same on the right). Tall sprites hide what stands behind them, so leave tiles above free of small things.
- **flags**: `seasonal` (set `ObjectDef.seasonal`), `flat` (set `ObjectDef.flat`), `over` (set `ObjectDef.over`), `animated`, `depleted`.
- Benches, stalls, lamp posts, signs, boards, fountains and the founders' statue also have a snowy `<id>_winter`; they need no flag.
- Keys: `<id>`, `<id>_<season>`, `<id>_depleted`, and `<id>_depleted_<season>` for seasonal ones. For seasonal objects the plain `<id>` and
  `<id>_depleted` also exist (summer look), so a lookup can always fall back to them. Chopped trees show `stump` / `stump_<season>`.

| id | solid | door | sprite | left | flags | light | note |
|---|---|---|---|---|---|---|---|
"""


def write_doc():
    rows = []
    names = dict(S="seasonal", D="depleted", F="flat", O="over", A="animated")
    for i, d in OBJ.items():
        fl = " ".join(names[f] for f in d["flags"] if f in names)
        rows.append(f"| {i} | {d['solid'][0]}, {d['solid'][1]} | {'%d, %d' % d['door'] if d['door'] else ''} | "
                    f"{d['size'][0]}x{d['size'][1]} | {d['ox']} | {fl} | {d['light'] or ''} | {d['note']} |")
    p = pathlib.Path(__file__).resolve().parents[3] / "docs" / "OBJECT_SIZES.md"
    p.write_text(HEAD + "\n".join(rows) + "\n")


if __name__ == "__main__":
    write_doc()
