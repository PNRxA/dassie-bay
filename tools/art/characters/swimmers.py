"""The garden's fish as they swim over the seabed: `bug_<id>`, two frames, facing right. Cut from the 16x16 icons so that the
thing in the net is the thing you saw."""
import importlib
import pathlib
import sys

from kit import Image
from planned import DIVES

# How each one moves: pulse (bell opens and shuts), wave (rows sway), tail (the back third wags), glide (wings dip), stay (peeps out)
MOVE = {
    "garden_eel": "sway", "parrotfish": "tail", "moon_jelly": "pulse", "sea_slug": "crawl", "cuttlefish": "tail",
    "lamp_squid": "pulse", "leafy_dragon": "wave", "glass_octopus": "pulse", "lullaby_ray": "glide", "dawn_oarfish": "ripple",
    "seahorse": "wave", "clownfish": "tail", "blue_tang": "tail", "pufferfish": "tail", "octopus": "pulse",
}


def icons():
    sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "items"))      # last, so that wear.py stays ours
    from reg import I
    for m in ("life", "sunken"):
        importlib.import_module(m).build()
    return {k: I[k].img() for k in DIVES}


def moved(im, how):
    """The second frame."""
    out = Image.new("RGBA", (18, 18))
    b = im.getbbox()
    mid, w = (b[1] + b[3]) // 2, b[2] - b[0]
    for y in range(16):
        for x in range(16):
            q = im.getpixel((x, y))
            if not q[3]:
                continue
            dx = dy = 0
            if how == "tail" and x < b[0] + w * .3:
                dy = 1
            elif how == "pulse":
                dy = -1 if y < mid else 0
            elif how == "sway":
                dx = 1 if y < 7 else 0
            elif how == "wave":
                dx = 1 if (y // 4) % 2 else 0
            elif how == "crawl":
                dy = -1 if b[0] + w * .3 < x < b[0] + w * .7 and y < b[3] - 2 else 0
            elif how == "glide":
                dy = 1 if x < b[0] + w * .25 or x >= b[2] - w * .25 else -1 if y < b[3] - 6 else 0
            elif how == "ripple":
                dy = 1 if (x // 4) % 2 else 0
            out.putpixel((x + 1 + dx, y + 1 + dy), q)
            if how == "pulse" and y == mid:      # stretch over the gap
                out.putpixel((x + 1, y), q)
    return patch(out)


def patch(im):
    """Close one-pixel tears between the parts that moved."""
    px = im.load()
    for y in range(1, 17):
        for x in range(1, 17):
            if not px[x, y][3]:
                if px[x, y - 1][3] and px[x, y + 1][3]:
                    px[x, y] = px[x, y + 1]
                elif px[x - 1, y][3] and px[x + 1, y][3] and px[x, y - 1][3]:
                    px[x, y] = px[x - 1, y]
    return im


def table():
    out = {}
    for k, im in icons().items():
        a = Image.new("RGBA", (18, 18))
        a.paste(im, (1, 1))
        out[f"bug_{k}"] = ([a, moved(im, MOVE[k])], 9, 16, 6 if MOVE[k] == "tail" else 4)
    return out
