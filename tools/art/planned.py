"""Ids of docs/EXPANSION.md that have art before they have content. The generators draw them; their coverage checks accept them
although docs/IDS.md does not list them yet. An id that has arrived in IDS.md may stay here: the lists are merged.
"""
ITEMS = """
garden_eel parrotfish moon_jelly sea_slug cuttlefish lamp_squid leafy_dragon glass_octopus lullaby_ray dawn_oarfish
sun_star wentletrap pearl_oyster mosaic_tile old_dive_lamp founders_cup
reef_lamp bubble_chair kelp_curtain coral_arch tide_bell bubble_helm
tuft_fleece quill_plume dapple_cream tuftback_egg quillhen_egg dapplebill_egg
cream_scones berry_fool cream_chowder fleece_rug quill_mobile fleece_poncho
map_half_left map_half_right beetle_compass map_rug
picnic_quilt painted_eggs sledge_trophy lantern_string corn_garland friendly_ghost derby_plaque carol_book tide_glass
""".split()
NPCS = ["marlow", "dulse"]
WEAR = ["bubble_helm", "fleece_poncho"]
# World sprites of what is netted under water: the ten new fish and the five that also live elsewhere.
DIVES = """garden_eel parrotfish moon_jelly sea_slug cuttlefish lamp_squid leafy_dragon glass_octopus lullaby_ray dawn_oarfish
seahorse clownfish blue_tang pufferfish octopus""".split()
# Rounds three and four (docs/ROUND_THREE.md, ROUND_FOUR.md): drawn as soon as somebody draws them. Until then nothing misses them.
COMING = """
three_leg_stool labelled_jar glade_posy counting_shells second_place_cup wool_basket fern_in_a_tin orange_bowl four_note_chimes
question_jar pterrys_satchel little_rolling_pin ink_and_log small_drawer cloudy_cushion beetle_house pin_cushion
wall_reef wall_quilt wall_night wall_fern wall_map wall_ember floor_reed floor_shellstone floor_patchwork floor_fern floor_ember floor_ice
baby_raptor_bed baby_trike_bed baby_ptero_bed seal_pup_bed snow_pup_bed hyrax_pup_bed ember_newt_bed star_sprite_bed verse_on_the_wall
broom_1 broom_2 umbrella_1 umbrella_2 lost_button loose_thread
sword_1 sword_2 dew_bead green_thorn dew_lamp mossy_pillar topiary_squire
""".split()
