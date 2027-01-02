# Furniture footprints

Generated from `tools/art/items/sizes.py`; the sprites in the `furniture` atlas are drawn to these sizes.

- `w`,`h` are the footprint in tiles at rotation 0 and 2. **Rotations 1 and 3 swap w and h.**
- The sprite is `w*16` px wide and sits on the bottom-left corner of the anchor tile; it may be taller than the footprint.
- `rots` = sprites drawn: 1 = same from every side, 2 = `_0` and `_1`, 4 = all.
  Every item with fewer than 4 still has all the frames that differ; for a missing one try `rot % 2`, then `_0`.
- `wall` items: `h` is wall height used (one tile), anchor at the wall tile. `rug` lies flat under everything.
- `surface` items sit on a tabletop (the sprite is drawn about 10 px higher there) and also look right on the floor.
- `light` = suggested radius in tiles.

| id | w | h | placement | rots | seat | tabletop | light | station |
|---|---|---|---|---|---|---|---|---|
| wooden_chair | 1 | 1 | floor | 4 | yes |  |  |  |
| wooden_table | 2 | 1 | floor | 2 |  | yes |  |  |
| wooden_bed | 2 | 2 | floor | 4 | yes |  |  |  |
| wooden_shelf | 1 | 1 | floor | 4 |  |  |  |  |
| wooden_dresser | 2 | 1 | floor | 4 |  | yes |  |  |
| wooden_bench | 2 | 1 | floor | 4 | yes |  |  |  |
| log_stool | 1 | 1 | floor | 1 | yes |  |  |  |
| stump_table | 1 | 1 | floor | 1 |  | yes |  |  |
| driftwood_bench | 2 | 1 | floor | 4 | yes |  |  |  |
| driftwood_table | 2 | 1 | floor | 2 |  | yes |  |  |
| driftwood_lamp | 1 | 1 | floor | 1 |  |  | 4 |  |
| shell_chair | 1 | 1 | floor | 4 | yes |  |  |  |
| shell_bed | 2 | 2 | floor | 4 | yes |  |  |  |
| shell_lamp | 1 | 1 | surface | 1 |  |  | 3 |  |
| shell_table | 1 | 1 | floor | 1 |  | yes |  |  |
| coral_shelf | 1 | 1 | floor | 4 |  |  |  |  |
| aquarium_small | 1 | 1 | surface | 1 |  |  | 2 |  |
| aquarium_large | 2 | 1 | floor | 4 |  |  | 3 |  |
| clam_bed | 2 | 2 | floor | 4 | yes |  |  |  |
| anchor_decor | 1 | 1 | floor | 1 |  |  |  |  |
| lobster_pot | 1 | 1 | floor | 1 |  |  |  |  |
| ship_bookcase | 1 | 1 | floor | 4 |  |  |  |  |
| dino_bed | 2 | 2 | floor | 4 | yes |  |  |  |
| dino_chair | 1 | 1 | floor | 4 | yes |  |  |  |
| dino_lamp | 1 | 1 | floor | 4 |  |  | 4 |  |
| egg_chair | 1 | 1 | floor | 4 | yes |  |  |  |
| fern_pot | 1 | 1 | floor | 1 |  |  |  |  |
| bone_table | 2 | 1 | floor | 2 |  | yes |  |  |
| volcano_lamp | 1 | 1 | floor | 1 |  |  | 4 |  |
| footprint_rug | 3 | 2 | rug | 2 |  |  |  |  |
| dino_statue | 1 | 1 | floor | 4 |  |  |  |  |
| kopje_seat | 1 | 1 | floor | 4 | yes |  |  |  |
| rock_table | 2 | 1 | floor | 2 |  | yes |  |  |
| moss_bed | 2 | 2 | floor | 4 | yes |  |  |  |
| sun_lounger | 1 | 2 | floor | 4 | yes |  |  |  |
| pebble_lamp | 1 | 1 | surface | 1 |  |  | 3 |  |
| burrow_shelf | 2 | 1 | floor | 4 |  |  |  |  |
| hyrax_statue | 1 | 1 | floor | 4 |  |  |  |  |
| seal_statue | 1 | 1 | floor | 4 |  |  |  |  |
| ice_sofa | 2 | 1 | floor | 4 | yes |  |  |  |
| ice_table | 2 | 1 | floor | 2 |  | yes |  |  |
| snow_globe | 1 | 1 | surface | 1 |  |  |  |  |
| snowdino | 1 | 1 | floor | 4 |  |  |  |  |
| igloo_tent | 2 | 2 | floor | 4 |  |  |  |  |
| fireplace | 2 | 1 | floor | 4 |  |  | 5 |  |
| campfire_kit | 1 | 1 | floor | 1 |  |  | 5 | campfire |
| stone_lantern | 1 | 1 | floor | 1 |  |  | 4 |  |
| paper_lantern | 1 | 1 | floor | 1 |  |  | 4 |  |
| string_lights | 2 | 1 | wall | 1 |  |  | 4 |  |
| candle | 1 | 1 | surface | 1 |  |  | 2 |  |
| picnic_rug | 3 | 2 | rug | 2 |  |  |  |  |
| round_rug | 2 | 2 | rug | 1 |  |  |  |  |
| shell_rug | 2 | 2 | rug | 1 |  |  |  |  |
| leaf_rug | 2 | 2 | rug | 1 |  |  |  |  |
| star_rug | 2 | 2 | rug | 1 |  |  |  |  |
| potted_cactus | 1 | 1 | floor | 1 |  |  |  |  |
| potted_flower | 1 | 1 | floor | 1 |  |  |  |  |
| bonsai | 1 | 1 | surface | 1 |  |  |  |  |
| sunflower_vase | 1 | 1 | surface | 1 |  |  |  |  |
| flower_box | 2 | 1 | floor | 2 |  |  |  |  |
| garden_gnome | 1 | 1 | floor | 4 |  |  |  |  |
| bird_bath | 1 | 1 | floor | 1 |  |  |  |  |
| scarecrow | 1 | 1 | floor | 1 |  |  |  |  |
| wooden_fence | 1 | 1 | floor | 2 |  |  |  |  |
| stone_fence | 1 | 1 | floor | 2 |  |  |  |  |
| garden_arch | 2 | 1 | floor | 2 |  |  |  |  |
| hammock | 3 | 1 | floor | 2 | yes |  |  |  |
| beach_umbrella | 1 | 1 | floor | 1 |  |  |  |  |
| beach_towel | 1 | 2 | rug | 2 |  |  |  |  |
| sandcastle | 1 | 1 | floor | 1 |  |  |  |  |
| surfboard_stand | 1 | 1 | floor | 1 |  |  |  |  |
| picnic_table | 2 | 2 | floor | 2 | yes | yes |  |  |
| tea_set | 1 | 1 | surface | 1 |  |  |  |  |
| cake_stand | 1 | 1 | surface | 1 |  |  |  |  |
| fruit_bowl | 1 | 1 | surface | 1 |  |  |  |  |
| workbench | 2 | 1 | floor | 4 |  |  |  | workbench |
| kitchen_stove | 1 | 1 | floor | 4 |  |  | 2 | kitchen |
| loom | 2 | 1 | floor | 4 |  |  |  | loom |
| furnace | 1 | 1 | floor | 4 |  |  | 4 | furnace |
| piano | 2 | 1 | floor | 4 |  |  |  |  |
| drum_kit | 2 | 1 | floor | 4 |  |  |  |  |
| guitar_stand | 1 | 1 | floor | 1 |  |  |  |  |
| music_stand | 1 | 1 | floor | 4 |  |  |  |  |
| gramophone | 1 | 1 | floor | 1 |  |  |  |  |
| bookcase | 2 | 1 | floor | 4 |  |  |  |  |
| writing_desk | 2 | 1 | floor | 4 |  | yes |  |  |
| globe | 1 | 1 | floor | 1 |  |  |  |  |
| telescope | 1 | 1 | floor | 4 |  |  |  |  |
| grandfather_clock | 1 | 1 | floor | 4 |  |  |  |  |
| painting_bay | 2 | 1 | wall | 1 |  |  |  |  |
| painting_dino | 1 | 1 | wall | 1 |  |  |  |  |
| painting_seal | 1 | 1 | wall | 1 |  |  |  |  |
| painting_hyrax | 1 | 1 | wall | 1 |  |  |  |  |
| wall_clock | 1 | 1 | wall | 1 |  |  |  |  |
| wall_shelf | 2 | 1 | wall | 1 |  |  |  |  |
| trophy_fish | 2 | 1 | wall | 1 |  |  |  |  |
| wreath | 1 | 1 | wall | 1 |  |  |  |  |
| mirror | 1 | 1 | wall | 1 |  |  |  |  |
| bathtub | 2 | 1 | floor | 4 | yes |  |  |  |
| hot_tub | 2 | 2 | floor | 1 | yes |  |  |  |
| bunk_bed | 2 | 2 | floor | 4 | yes |  |  |  |
| toy_box | 1 | 1 | floor | 4 |  |  |  |  |
| plush_pile | 2 | 1 | floor | 2 |  |  |  |  |
| festival_stall | 2 | 1 | floor | 4 |  |  |  |  |
| pumpkin_lantern | 1 | 1 | floor | 4 |  |  | 4 |  |
| snow_lantern | 1 | 1 | floor | 1 |  |  | 4 |  |
| star_projector | 1 | 1 | surface | 1 |  |  | 5 |  |
| golden_hyrax | 1 | 1 | floor | 4 |  |  |  |  |
| golden_seal | 1 | 1 | floor | 4 |  |  |  |  |
| golden_dino | 1 | 1 | floor | 4 |  |  |  |  |
| reef_lamp | 1 | 1 | floor | 1 |  |  | 4 |  |
| bubble_chair | 1 | 1 | floor | 4 | yes |  |  |  |
| kelp_curtain | 2 | 1 | wall | 1 |  |  |  |  |
| coral_arch | 2 | 1 | floor | 2 |  |  |  |  |
| tide_bell | 1 | 1 | floor | 1 |  |  |  |  |
| fleece_rug | 2 | 2 | rug | 1 |  |  |  |  |
| quill_mobile | 1 | 1 | wall | 1 |  |  |  |  |
| map_rug | 3 | 2 | rug | 2 |  |  |  |  |
| beetle_compass | 1 | 1 | surface | 1 |  |  |  |  |
| picnic_quilt | 3 | 2 | rug | 2 |  |  |  |  |
| painted_eggs | 1 | 1 | surface | 1 |  |  |  |  |
| sledge_trophy | 1 | 1 | surface | 1 |  |  |  |  |
| lantern_string | 2 | 1 | wall | 1 |  |  | 4 |  |
| corn_garland | 2 | 1 | wall | 1 |  |  |  |  |
| friendly_ghost | 1 | 1 | floor | 1 |  |  | 3 |  |
| derby_plaque | 1 | 1 | wall | 1 |  |  |  |  |
| carol_book | 1 | 1 | surface | 1 |  |  |  |  |
| tide_glass | 1 | 1 | surface | 1 |  |  |  |  |
| three_leg_stool | 1 | 1 | floor | 1 | yes |  |  |  |
| labelled_jar | 1 | 1 | surface | 1 |  |  |  |  |
| glade_posy | 1 | 1 | surface | 1 |  |  |  |  |
| counting_shells | 1 | 1 | surface | 1 |  |  |  |  |
| second_place_cup | 1 | 1 | surface | 1 |  |  |  |  |
| wool_basket | 1 | 1 | floor | 1 |  |  |  |  |
| fern_in_a_tin | 1 | 1 | surface | 1 |  |  |  |  |
| orange_bowl | 1 | 1 | surface | 1 |  |  |  |  |
| four_note_chimes | 1 | 1 | floor | 1 |  |  |  |  |
| question_jar | 1 | 1 | surface | 1 |  |  |  |  |
| pterrys_satchel | 1 | 1 | floor | 1 |  |  |  |  |
| little_rolling_pin | 1 | 1 | surface | 1 |  |  |  |  |
| ink_and_log | 1 | 1 | surface | 1 |  |  |  |  |
| small_drawer | 1 | 1 | surface | 1 |  |  |  |  |
| cloudy_cushion | 1 | 1 | floor | 1 | yes |  |  |  |
| beetle_house | 1 | 1 | floor | 1 |  |  |  |  |
| pin_cushion | 1 | 1 | surface | 1 |  |  |  |  |
| baby_raptor_bed | 1 | 1 | floor | 1 |  |  |  |  |
| baby_trike_bed | 1 | 1 | floor | 1 |  |  |  |  |
| baby_ptero_bed | 1 | 1 | floor | 1 |  |  |  |  |
| seal_pup_bed | 1 | 1 | floor | 1 |  |  |  |  |
| snow_pup_bed | 1 | 1 | floor | 1 |  |  |  |  |
| hyrax_pup_bed | 1 | 1 | floor | 1 |  |  |  |  |
| ember_newt_bed | 1 | 1 | floor | 1 |  |  | 2 |  |
| star_sprite_bed | 1 | 1 | floor | 1 |  |  | 3 |  |
| verse_on_the_wall | 2 | 1 | wall | 1 |  |  | 2 |  |
| dew_lamp | 1 | 1 | floor | 1 |  |  | 4 |  |
| mossy_pillar | 1 | 1 | floor | 1 |  |  |  |  |
| topiary_squire | 1 | 1 | floor | 1 |  |  |  |  |
