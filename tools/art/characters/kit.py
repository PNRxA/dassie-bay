"""Pixel-art kit: masks (sets of pixels), a canvas that shades and outlines parts, and frame effects.

Sprites are built from hand-placed row lists and ASCII grids. A *part* is a mask painted with a
five-step ramp (outline, dark, mid, light, highlight) lit from the top left. Parts painted over
others get a soft separation line; the finished silhouette gets a tinted outline.
"""
import pathlib
import sys
from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from palette import RAMPS, c, mix, rgba  # noqa: E402

GAME = pathlib.Path(__file__).resolve().parents[3] / "game" / "assets"


# --- colour -------------------------------------------------------------------------------------
def col(tok):
    """'grass:2' or 'grass:2.5' (half way between two neighbours)."""
    name, i = tok.split(":")
    i = float(i)
    lo = int(i)
    a = c(name, lo)
    return a if i == lo else mix(a, c(name, lo + 1), i - lo)


def ramp(spec):
    """Five colours. A palette ramp name, or five 'ramp:index' tokens."""
    if isinstance(spec, (list, tuple)):
        return list(spec)
    if ":" in spec:
        r = [col(t) for t in spec.split()]
        assert len(r) == 5, spec
        return r
    n = len(RAMPS[spec])
    idx = [0, 1, 2, 3, 4] if n == 5 else [0, 1, 2, 2.5, 3]
    return [col(f"{spec}:{i}") for i in idx]


INK = col("ink:0")
WHITE = col("white:3")


# --- masks --------------------------------------------------------------------------------------
def spans(cx, y, widths):
    """Symmetrical shape: even widths centred between columns cx-1 and cx."""
    return {(x, y + j) for j, w in enumerate(widths) for x in range(cx - w // 2, cx - w // 2 + w)}


def rows(y, ranges, dx=0):
    """One inclusive (x0, x1) per row, from y down."""
    return {(x + dx, y + j) for j, (a, b) in enumerate(ranges) for x in range(a, b + 1)}


def ell(cx, cy, rx, ry):
    return {(x, y) for x in range(int(cx - rx - 1), int(cx + rx + 2)) for y in range(int(cy - ry - 1), int(cy + ry + 2))
            if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1}


def limb(pts, r0, r1=None):
    """Tapering tube through pts (straight pieces)."""
    r1 = r0 if r1 is None else r1
    seg, tot = [], 0
    for a, b in zip(pts, pts[1:]):
        d = ((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2) ** .5
        seg.append((a, b, tot, d))
        tot += d
    out = set()
    for a, b, s, d in seg:
        n = max(1, int(d * 4))
        for k in range(n + 1):
            t = k / n
            r = r0 + (r1 - r0) * ((s + d * t) / (tot or 1))
            px, py = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
            q = int(r + 1)
            out |= {(x, y) for x in range(int(px) - q, int(px) + q + 2) for y in range(int(py) - q, int(py) + q + 2)
                    if (x - px) ** 2 + (y - py) ** 2 <= r * r + .1}
    return out


def poly(pts):
    ys = [p[1] for p in pts]
    xs = [p[0] for p in pts]
    out = set()
    for y in range(int(min(ys)), int(max(ys)) + 1):
        for x in range(int(min(xs)), int(max(xs)) + 1):
            inside = False
            for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
                if (y0 > y + .01) != (y1 > y + .01) and x <= (x1 - x0) * (y + .01 - y0) / (y1 - y0) + x0 + .25:
                    inside = not inside
            if inside:
                out.add((x, y))
    return out


def grid(x, y, art, chars=None):
    """Mask of the non-blank (or listed) characters of an ASCII drawing."""
    return {(x + i, y + j) for j, r in enumerate(lines(art)) for i, ch in enumerate(r)
            if ch not in " ." and (chars is None or ch in chars)}


def lines(art):
    return art if isinstance(art, list) else [r.rstrip() for r in art.strip("\n").split("\n")]


def mirror(art):
    """Left half -> whole symmetrical drawing."""
    ls = lines(art)
    w = max(map(len, ls))
    return [r.ljust(w, ".") + r.ljust(w, ".")[::-1] for r in ls]


def move(m, dx, dy):
    return {(x + dx, y + dy) for x, y in m}


def flipx(m, cx=16):
    return {(2 * cx - 1 - x, y) for x, y in m}


def bbox(m):
    xs, ys = [p[0] for p in m], [p[1] for p in m]
    return min(xs), min(ys), max(xs), max(ys)


N4 = ((1, 0), (-1, 0), (0, 1), (0, -1))


def grow(m):
    return m | {(x + a, y + b) for x, y in m for a, b in N4}


# --- canvas -------------------------------------------------------------------------------------
class Canvas:
    hires = False

    def __init__(self, w, h=None):
        self.w, self.h = w, h or w
        self.px, self.own = {}, {}

    def part(self, m, r, sep=True, box=None, clip=None, light=-.38, dark=.42, hi=-.8, base=2):
        """Paint a shaded part. `clip`: only over this mask. `box`: shade as part of a larger form."""
        r = ramp(r)
        if clip is not None:
            m = m & clip
        if not m:
            return m
        x0, y0, x1, y1 = box or bbox(m)
        cx, cy, rx, ry = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2 + .5, (y1 - y0) / 2 + .5
        if sep:
            line = mix(r[0], r[1], .35 if sep is True else sep)
            for p in grow(m) - m:
                if p in self.px:
                    self.px[p] = line
        for x, y in m:
            v = .5 * (x - cx) / rx + .78 * (y - cy) / ry
            k = base + (2 if v < hi else 1 if v < light else -1 if v > dark else 0)
            self.px[x, y] = r[max(1, min(4, k))]
            self.own[x, y] = r
        return m

    def flat(self, m, colour, clip=None, own=None):
        colour = col(colour) if isinstance(colour, str) else colour
        for p in m if clip is None else m & clip:
            self.px[p] = colour
            if own:
                self.own[p] = ramp(own)
            else:
                self.own.setdefault(p, None)

    def art(self, x, y, drawing, cmap, over=False, flip=False):
        """Plot characters directly; cmap: char -> colour or 'ramp:i'. `over`: only on painted pixels."""
        ls = lines(drawing)
        w = max(map(len, ls))
        for j, r in enumerate(ls):
            for i, ch in enumerate(r):
                if ch in " .":
                    continue
                p = (x + (w - 1 - i if flip else i), y + j)
                if over and p not in self.px:
                    continue
                v = cmap[ch]
                self.px[p] = col(v) if isinstance(v, str) else v
                self.own.setdefault(p, None)

    def dot(self, x, y, colour):
        self.flat({(x, y)}, colour)

    def thin(self, m, colour):
        """Wires, strings, needles: one-pixel lines that stay out of the outline."""
        colour = col(colour) if isinstance(colour, str) else colour
        for p in m:
            if p not in self.px:
                self.own[p] = False
            self.px[p] = colour

    def finish(self, soft=True):
        """Tinted outline around everything; a little lighter on the lit side."""
        out = {}
        for (x, y) in self.px:
            for a, b in N4:
                q = (x + a, y + b)
                if q in self.px:
                    continue
                r = self.own.get((x, y))
                if r is False:
                    continue
                if not r:
                    out.setdefault(q, INK)
                    continue
                k = 0 if (a, b) in ((1, 0), (0, 1)) or not soft else .3
                new = mix(r[0], r[1], k)
                if q not in out or k == 0 or out[q] == INK:
                    out[q] = new
        self.px.update(out)
        return self

    def under(self, other):
        """Slide another (unfinished) canvas underneath this one, with a separation line."""
        rim = grow(set(self.px)) - set(self.px)
        for p, v in other.px.items():
            if p not in self.px:
                r = other.own.get(p)
                self.px[p] = (mix(r[0], r[1], .3) if r else INK) if p in rim else v
                self.own[p] = r

    def image(self, dx=0, dy=0):
        im = Image.new("RGBA", (self.w, self.h))
        for (x, y), v in self.px.items():
            x, y = x + dx, y + dy
            if 0 <= x < self.w and 0 <= y < self.h:
                im.putpixel((x, y), tuple(v))
        return im


def shifted(im, dx, dy):
    out = Image.new("RGBA", im.size)
    out.paste(im, (dx, dy))
    return out


def submerge(im, dy, wl, f):
    """Sink a sprite by dy; below row `wl` only a tinted ghost remains, with a rippling waterline."""
    im = shifted(im, 0, dy)
    w, h = im.size
    src = im.load()
    tint = c("water", 2)
    edge = [x for x in range(w) if src[x, wl][3] or src[x, wl - 1][3]]
    near = lambda x: edge and min(edge) - 3 <= x <= max(edge) + 3  # noqa: E731
    for y in range(wl + 1, h):
        for x in range(w):
            p = src[x, y]
            if p[3]:
                src[x, y] = mix(p, tint, .65)[:3] + (120,) if y <= wl + 3 and near(x) else (0, 0, 0, 0)
    if edge:
        a, b = min(edge), max(edge)
        foam, pale = c("ice", 3), c("water", 3)
        grow_ = (1, 2, 3, 2)[f % 4]
        for x in range(a - grow_, b + grow_ + 1):
            if 0 <= x < w:
                src[x, wl] = foam if (x + f) % 5 != 0 or a < x < b else pale
        for x in list(range(a - grow_ - 1, a + 2)) + list(range(b - 1, b + grow_ + 2)):
            if 0 <= x < w and (x + f) % 3:
                src[x, wl + 1] = pale[:3] + (200,)
    return im
