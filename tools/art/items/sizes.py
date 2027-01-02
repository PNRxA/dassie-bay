"""Furniture footprints: the source of docs/FURNITURE_SIZES.md and of the sprite sizes.

id: (w, h, placement, rotations drawn, flags). Flags: s seat, t tabletop, l<radius> light, @<station>.
"""
F = """
wooden_chair 1 1 floor 4 s
wooden_table 2 1 floor 2 t
wooden_bed 2 2 floor 4 s
wooden_shelf 1 1 floor 4
wooden_dresser 2 1 floor 4 t
wooden_bench 2 1 floor 4 s
log_stool 1 1 floor 1 s
stump_table 1 1 floor 1 t
driftwood_bench 2 1 floor 4 s
driftwood_table 2 1 floor 2 t
driftwood_lamp 1 1 floor 1 l4
shell_chair 1 1 floor 4 s
shell_bed 2 2 floor 4 s
shell_lamp 1 1 surface 1 l3
shell_table 1 1 floor 1 t
coral_shelf 1 1 floor 4
aquarium_small 1 1 surface 1 l2
aquarium_large 2 1 floor 4 l3
clam_bed 2 2 floor 4 s
anchor_decor 1 1 floor 1
lobster_pot 1 1 floor 1
ship_bookcase 1 1 floor 4
dino_bed 2 2 floor 4 s
dino_chair 1 1 floor 4 s
dino_lamp 1 1 floor 4 l4
egg_chair 1 1 floor 4 s
fern_pot 1 1 floor 1
bone_table 2 1 floor 2 t
volcano_lamp 1 1 floor 1 l4
footprint_rug 3 2 rug 2
dino_statue 1 1 floor 4
kopje_seat 1 1 floor 4 s
rock_table 2 1 floor 2 t
moss_bed 2 2 floor 4 s
sun_lounger 1 2 floor 4 s
pebble_lamp 1 1 surface 1 l3
burrow_shelf 2 1 floor 4
hyrax_statue 1 1 floor 4
seal_statue 1 1 floor 4
ice_sofa 2 1 floor 4 s
ice_table 2 1 floor 2 t
snow_globe 1 1 surface 1
snowdino 1 1 floor 4
igloo_tent 2 2 floor 4
fireplace 2 1 floor 4 l5
campfire_kit 1 1 floor 1 l5 @campfire
stone_lantern 1 1 floor 1 l4
paper_lantern 1 1 floor 1 l4
string_lights 2 1 wall 1 l4
candle 1 1 surface 1 l2
picnic_rug 3 2 rug 2
round_rug 2 2 rug 1
shell_rug 2 2 rug 1
leaf_rug 2 2 rug 1
star_rug 2 2 rug 1
potted_cactus 1 1 floor 1
potted_flower 1 1 floor 1
bonsai 1 1 surface 1
sunflower_vase 1 1 surface 1
flower_box 2 1 floor 2
garden_gnome 1 1 floor 4
bird_bath 1 1 floor 1
scarecrow 1 1 floor 1
wooden_fence 1 1 floor 2
stone_fence 1 1 floor 2
garden_arch 2 1 floor 2
hammock 3 1 floor 2 s
beach_umbrella 1 1 floor 1
beach_towel 1 2 rug 2
sandcastle 1 1 floor 1
surfboard_stand 1 1 floor 1
picnic_table 2 2 floor 2 s t
tea_set 1 1 surface 1
cake_stand 1 1 surface 1
fruit_bowl 1 1 surface 1
workbench 2 1 floor 4 @workbench
kitchen_stove 1 1 floor 4 l2 @kitchen
loom 2 1 floor 4 @loom
furnace 1 1 floor 4 l4 @furnace
piano 2 1 floor 4
drum_kit 2 1 floor 4
guitar_stand 1 1 floor 1
music_stand 1 1 floor 4
gramophone 1 1 floor 1
bookcase 2 1 floor 4
writing_desk 2 1 floor 4 t
globe 1 1 floor 1
telescope 1 1 floor 4
grandfather_clock 1 1 floor 4
painting_bay 2 1 wall 1
painting_dino 1 1 wall 1
painting_seal 1 1 wall 1
painting_hyrax 1 1 wall 1
wall_clock 1 1 wall 1
wall_shelf 2 1 wall 1
trophy_fish 2 1 wall 1
wreath 1 1 wall 1
mirror 1 1 wall 1
bathtub 2 1 floor 4 s
hot_tub 2 2 floor 1 s
bunk_bed 2 2 floor 4 s
toy_box 1 1 floor 4
plush_pile 2 1 floor 2
festival_stall 2 1 floor 4
pumpkin_lantern 1 1 floor 4 l4
snow_lantern 1 1 floor 1 l4
star_projector 1 1 surface 1 l5
golden_hyrax 1 1 floor 4
golden_seal 1 1 floor 4
golden_dino 1 1 floor 4
reef_lamp 1 1 floor 1 l4
bubble_chair 1 1 floor 4 s
kelp_curtain 2 1 wall 1
coral_arch 2 1 floor 2
tide_bell 1 1 floor 1
fleece_rug 2 2 rug 1
quill_mobile 1 1 wall 1
map_rug 3 2 rug 2
beetle_compass 1 1 surface 1
picnic_quilt 3 2 rug 2
painted_eggs 1 1 surface 1
sledge_trophy 1 1 surface 1
lantern_string 2 1 wall 1 l4
corn_garland 2 1 wall 1
friendly_ghost 1 1 floor 1 l3
derby_plaque 1 1 wall 1
carol_book 1 1 surface 1
tide_glass 1 1 surface 1
three_leg_stool 1 1 floor 1 s
labelled_jar 1 1 surface 1
glade_posy 1 1 surface 1
counting_shells 1 1 surface 1
second_place_cup 1 1 surface 1
wool_basket 1 1 floor 1
fern_in_a_tin 1 1 surface 1
orange_bowl 1 1 surface 1
four_note_chimes 1 1 floor 1
question_jar 1 1 surface 1
pterrys_satchel 1 1 floor 1
little_rolling_pin 1 1 surface 1
ink_and_log 1 1 surface 1
small_drawer 1 1 surface 1
cloudy_cushion 1 1 floor 1 s
beetle_house 1 1 floor 1
pin_cushion 1 1 surface 1
baby_raptor_bed 1 1 floor 1
baby_trike_bed 1 1 floor 1
baby_ptero_bed 1 1 floor 1
seal_pup_bed 1 1 floor 1
snow_pup_bed 1 1 floor 1
hyrax_pup_bed 1 1 floor 1
ember_newt_bed 1 1 floor 1 l2
star_sprite_bed 1 1 floor 1 l3
verse_on_the_wall 2 1 wall 1 l2
dew_lamp 1 1 floor 1 l4
mossy_pillar 1 1 floor 1
topiary_squire 1 1 floor 1
"""
SIZES = {}
for _l in F.split("\n"):
    if _l:
        _i, _w, _h, _p, _r, *_f = _l.split()
        SIZES[_i] = dict(w=int(_w), h=int(_h), placement=_p, rots=int(_r), seat="s" in _f, tabletop="t" in _f,
                         light=next((int(x[1:]) for x in _f if x[0] == "l"), 0),
                         station=next((x[1:] for x in _f if x[0] == "@"), ""))


def write_doc(path):
    out = ["# Furniture footprints", "",
           "Generated from `tools/art/items/sizes.py`; the sprites in the `furniture` atlas are drawn to these sizes.",
           "", "- `w`,`h` are the footprint in tiles at rotation 0 and 2. **Rotations 1 and 3 swap w and h.**",
           "- The sprite is `w*16` px wide and sits on the bottom-left corner of the anchor tile; it may be taller than the footprint.",
           "- `rots` = sprites drawn: 1 = same from every side, 2 = `_0` and `_1`, 4 = all.",
           "  Every item with fewer than 4 still has all the frames that differ; for a missing one try `rot % 2`, then `_0`.",
           "- `wall` items: `h` is wall height used (one tile), anchor at the wall tile. `rug` lies flat under everything.",
           "- `surface` items sit on a tabletop (the sprite is drawn about 10 px higher there) and also look right on the floor.",
           "- `light` = suggested radius in tiles.", "",
           "| id | w | h | placement | rots | seat | tabletop | light | station |", "|---|---|---|---|---|---|---|---|---|"]
    for i, s in SIZES.items():
        out.append(f"| {i} | {s['w']} | {s['h']} | {s['placement']} | {s['rots']} | {'yes' if s['seat'] else ''} | "
                   f"{'yes' if s['tabletop'] else ''} | {s['light'] or ''} | {s['station']} |")
    path.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    import pathlib
    write_doc(pathlib.Path(__file__).resolve().parents[3] / "docs" / "FURNITURE_SIZES.md")
