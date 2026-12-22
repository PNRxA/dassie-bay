"""The `furniture_paint` atlas: pieces that can be painted, once in each of five colours. Keys: `<item>_<rot>_t<1..5>`.

Nothing is drawn here. The finished sprite of a piece is taken from furniture.py and the ramps that are its "paint" (the wood of a
chair, the cloth of a sun lounger) change places with a colour; all the rest of it stays as it is.
"""
from PIL import Image

from furniture import sprites
from palette import RAMPS, c, mix
from px import OUT

COLOURS = ["rose", "sky", "fern", "honey", "night"]  # Placed.tint 1 to 5; 0 is plain
# The ramp of each colour, and what stands in for it on a piece that already is that colour.
RAMP = {"rose": ("pink", "red"), "sky": ("ice", "teal"), "fern": ("grass", "jungle"), "honey": ("yellow", "orange"), "night": ("purple", "purple")}
# Dark to light, as positions on the ramp. The first is the outline, which comes from px.OUT.
TONES = {"pink": (1, 1.5, 2, 3), "ice": (0, .5, 1.2, 2.2), "grass": (1, 2, 3, 4), "yellow": (.3, 1, 1.6, 2.4), "purple": (.5, 1, 1.5, 2.3),
         "red": (1, 1.5, 2, 3), "teal": (1, 1.5, 2, 3), "jungle": (.6, 1, 2, 3), "orange": (.6, 1, 2, 3)}
# Item: its paint. `a+` and `a-` go one tone lighter or darker, so that stripes stay stripes.
PAINT = {
    "wooden_chair": "wood", "wooden_table": "wood", "wooden_bench": "wood", "wooden_bed": "teal-", "wooden_dresser": "wood", "wooden_shelf": "wood",
    "bookcase": "wood", "burrow_shelf": "wood", "wall_shelf": "wood", "writing_desk": "wood", "bunk_bed": "wood", "toy_box": "water",
    "driftwood_table": "brown", "driftwood_bench": "brown", "stump_table": "wood", "log_stool": "wood", "kopje_seat": "orange", "rock_table": "stone",
    "shell_chair": "pink", "shell_table": "white", "shell_bed": "pink", "moss_bed": "grass", "sun_lounger": "teal-", "hammock": "orange red- yellow+",
    "round_rug": "teal", "picnic_rug": "red", "beach_towel": "water red", "footprint_rug": "forest", "flower_box": "wood", "fern_pot": "orange",
    "potted_flower": "water", "paper_lantern": "red", "pebble_lamp": "yellow", "shell_lamp": "yellow", "beach_umbrella": "red", "plush_pile": "brown",
}


def at(ramp, v):
    i = int(v)
    return c(ramp, i) if v == i else mix(c(ramp, i), c(ramp, i + 1), v - i)


def coat(px, spec, colour):
    """The sprite with its paint changed."""
    src = {s.rstrip("+-"): s.count("+") - s.count("-") for s in spec.split()}
    ramp, other = RAMP[colour]
    if ramp in src:
        ramp = other
    im = Image.new("RGBA", (px.w, px.h))
    for (x, y), (r, t, a) in px.p.items():
        q = c(r, t, a)
        if r in src:
            if t == 0 and OUT[r] == (r, 0):
                q = c(*OUT[ramp], a)
            else:
                # Four working tones: ramps of four have none to spare for their outline.
                k = (t - 1 if len(RAMPS[r]) == 5 else t if OUT[r] != (r, 0) else (0, 0, 1.6, 3)[t]) + src[r]
                k = max(0, min(3, k))
                lo, hi = at(ramp, TONES[ramp][int(k)]), at(ramp, TONES[ramp][min(3, int(k) + 1)])
                q = (*mix(lo, hi, k - int(k))[:3], a)
        im.putpixel((x, y), q)
    return im


def build(add):
    for item, spec in PAINT.items():
        for rot, (frames, fps) in sprites()[item].items():
            plain = [f.img().tobytes() for f in frames]
            for k, colour in enumerate(COLOURS, 1):
                out = [coat(f, spec, colour) for f in frames]
                assert [o.tobytes() for o in out] != plain, f"{item} looks the same in {colour}"
                add(f"{item}_{rot}_t{k}", out, 0, frames[0].h, fps)
