"""The one palette. Every generated pixel uses these colours (or `mix` of two neighbours)."""

RAMPS = {  # dark -> light
    "ink": ["#2b2438", "#463c57", "#6b5f7d", "#9a90a8"],
    "stone": ["#4a4a5e", "#6e7086", "#979cab", "#c3c8cf", "#e8ebe8"],
    "wood": ["#4d2f2e", "#75463a", "#a0664a", "#c98f62", "#e8bf8a"],
    "sand": ["#a87c5a", "#d3a878", "#ecce9b", "#f8e8c0"],
    "grass": ["#2f5d50", "#43835a", "#66a861", "#97cb6c", "#cbe68a"],
    "jungle": ["#1f4a4a", "#2b6b55", "#3f8f5c", "#6fb866"],
    "forest": ["#2c4a4f", "#3c6b5c", "#5a8f68", "#86b27a"],
    "water": ["#2b4a78", "#35719e", "#479fbf", "#74cbd2", "#b9ecdf"],
    "ice": ["#6b8fbd", "#93bbdb", "#c0e0ec", "#eefaf8"],
    "red": ["#6e2a40", "#a83c4b", "#d95d5b", "#f2917e"],
    "orange": ["#8f4230", "#c96a3a", "#ee9a4d", "#fbc878"],
    "yellow": ["#a87332", "#e0ab42", "#f7d566", "#fdf0a8"],
    "pink": ["#7d3a63", "#bd5f86", "#e893a7", "#f9c9cb"],
    "purple": ["#433064", "#6a4c93", "#9a78bd", "#cbaee0"],
    "teal": ["#1f4f5c", "#2e7f7f", "#54b09a", "#9adbb8"],
    "brown": ["#3f2b34", "#664343", "#8f6552", "#b98f6c", "#dcbd95"],
    "white": ["#b9b4c4", "#dcd9de", "#f5f2ea", "#fffdf5"],
    "basalt": ["#2e2b3d", "#454257", "#625f75", "#8a8798"],
}


def rgba(h, a=255):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def c(ramp, i, a=255):
    """Colour `i` of a ramp; out-of-range clamps."""
    r = RAMPS[ramp]
    return rgba(r[max(0, min(len(r) - 1, i))], a)


def mix(a, b, t=0.5):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))
