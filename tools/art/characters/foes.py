"""The `foes` atlas: whoever waits below. Every place has a file of its own, `foes_<place>.py`, with a dict `FOES`: id -> Foe.

Keys are `<foe>_<pose>`, seen from the side and facing right, and `<foe>_<pose>_down` / `_up` for those that have a front and a back.
A pose is one of POSES, or a wind-up, strike or rest that belongs to one move: `wind_slam`, `act_slam`, `rest_slam`.
All frames of one key share a size and an anchor; the anchor is the middle of the feet on the floor, also for whoever flies.
"""
import glob
import importlib
import math
import pathlib

from kit import INK, WHITE, Canvas, col, ell, limb, ramp, rows

# pose -> (frames, fps). fps 0: the frames are spread over the time the move takes, so the last of a wind-up is the strongest.
POSES = {"idle": (2, 3), "move": (4, 8), "wind": (4, 0), "act": (2, 0), "rest": (2, 4), "dizzy": (2, 6), "doze": (2, 1), "gone": (4, 0)}


class Foe:
    size, foot = (64, 56), (32, 46)
    views = ("side",)
    more = ()                       # wind-ups and strikes of single moves
    without = ()                    # poses it has no use for: with moves of their own, usually the plain `wind` and `act`
    frames = {}                     # pose -> frames, where POSES doesn't fit

    def poses(self):
        return [p for p in POSES if p not in self.without] + list(self.more)

    def draw(self, cv, pose, f, n, view):
        raise NotImplementedError

    def strip(self, pose, view):
        base = pose.split("_")[0]
        n, fps = self.frames.get(pose, POSES[base][0]), POSES[base][1]
        ims = []
        for f in range(n):
            cv = Canvas(*self.size)
            self.draw(cv, pose, f, n, view)
            ims.append(cv.finish().image())
        b = [im.getbbox() for im in ims]
        assert all(b), (pose, view, "is empty")
        for x0, y0, x1, y1 in b:
            assert x0 > 0 and y0 > 0 and x1 < self.size[0] and y1 < self.size[1], (type(self).__name__, pose, view, "touches the edge of its canvas")
        x0, y0, x1, y1 = min(q[0] for q in b), min(q[1] for q in b), max(q[2] for q in b), max(q[3] for q in b)
        return [im.crop((x0, y0, x1, y1)) for im in ims], self.foot[0] - x0, self.foot[1] - y0, fps


def places():
    here = pathlib.Path(__file__).resolve().parent
    return {pathlib.Path(p).stem[5:]: importlib.import_module(pathlib.Path(p).stem).FOES for p in sorted(glob.glob(str(here / "foes_*.py")))}


def table():
    """key -> (frames, ox, oy, fps)"""
    o = {}
    for foes in places().values():
        for name, foe in foes.items():
            for pose in foe.poses():
                for v in foe.views:
                    o[f"{name}_{pose}" + ("" if v == "side" else "_" + v)] = foe.strip(pose, v)
    return o


# ------------------------------------------------------------------------------------------------ for all of them
def eye(cv, x, y, kind="open", look=0):
    """2 x 3, its top left at (x, y): open, cross (a lid that slopes to the right), wide, shut, glad, dizzy."""
    if kind in ("open", "cross", "wide"):
        if kind == "wide":
            cv.flat({(x + i, y + j) for i in (-1, 0, 1, 2) for j in (-1, 0, 1, 2, 3)} - {(x - 1, y - 1), (x + 2, y - 1), (x - 1, y + 3), (x + 2, y + 3)}, WHITE)
        cv.flat({(x + i, y + j) for i in (0, 1) for j in (0, 1, 2)}, INK)
        cv.dot(x + look, y, WHITE)
        if kind == "cross":
            cv.flat({(x - 1, y - 2), (x, y - 1), (x + 1, y), (x - 1, y - 1)}, INK)
    elif kind == "shut":
        cv.flat({(x - 1, y + 1), (x, y + 2), (x + 1, y + 2), (x + 2, y + 1)}, INK)
    elif kind == "squeezed":
        cv.flat({(x - 1, y), (x, y + 1), (x + 1, y + 1), (x - 1, y + 2), (x, y + 1)}, INK)
    elif kind == "glad":
        cv.flat({(x - 1, y + 2), (x, y + 1), (x + 1, y + 1), (x + 2, y + 2)}, INK)
    elif kind == "dizzy":
        cv.flat({(x - 1, y), (x + 1, y), (x, y + 1), (x - 1, y + 2), (x + 1, y + 2)}, INK)


def turn(pts, a, about=(0, 0)):
    """Points turned by `a` degrees, clockwise on the screen."""
    s, k = math.sin(math.radians(a)), math.cos(math.radians(a))
    return [(about[0] + (x - about[0]) * k - (y - about[1]) * s, about[1] + (x - about[0]) * s + (y - about[1]) * k) for x, y in pts]


def zed(cv, x, y):
    cv.thin({(x, y), (x + 1, y), (x + 2, y), (x + 1, y + 1), (x, y + 2), (x + 1, y + 2), (x + 2, y + 2)}, "white:3")


def dashes(cv, *runs, colour="white:3"):
    """Short strokes in the air, (x, y, length): speed, a shiver, a start."""
    cv.thin({(x + i, y) for x, y, n in runs for i in range(n)}, colour)


def main():
    """python3 tools/art/characters/foes.py OUT.png [foe]   every pose in a row, four times as large"""
    import sys
    from PIL import Image
    from palette import c
    want = sys.argv[2] if len(sys.argv) > 2 else ""
    strips = [(k, v) for k, v in table().items() if k.startswith(want)]
    lines, x, y, h = [], 0, 0, 0
    for k, (ims, ox, oy, fps) in strips:
        w = (ims[0].width + 2) * len(ims) + 6
        if x + w > 330:
            x, y, h = 0, y + h + 3, 0
        lines.append((ims, x, y))
        x, h = x + w, max(h, ims[0].height)
    out = Image.new("RGBA", (330, y + h + 2), c("wood", 2))
    for ims, x, y in lines:
        for i, im in enumerate(ims):
            out.alpha_composite(im, (x + i * (im.width + 2), y))
    out.resize((out.width * 4, out.height * 4), 0).save(sys.argv[1])


if __name__ == "__main__":
    main()
