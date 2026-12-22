"""Tiny pixel canvas that stores (ramp, tone) per pixel, so shading and outlines stay on palette.

Strings: digits 0-4 are tones of the first ramp, a-e the second, f-j the third, k-o the fourth, p-t the
fifth. `.` or space leaves the pixel, `_` erases, `x` is ink, `w` is white, `z` is a soft white.
"""
import math
import pathlib
import sys

from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from palette import RAMPS, c  # noqa: E402

GROUPS = ["01234", "abcde", "fghij", "klmno", "pqrst"]
# Outline colour per ramp: a dark tint of the same hue, never black.
OUT = {"ink": ("ink", 0), "stone": ("ink", 1), "wood": ("wood", 0), "sand": ("brown", 1), "grass": ("grass", 0),
       "jungle": ("jungle", 0), "forest": ("forest", 0), "water": ("water", 0), "ice": ("water", 0), "red": ("red", 0),
       "orange": ("red", 0), "yellow": ("wood", 1), "pink": ("pink", 0), "purple": ("purple", 0), "teal": ("teal", 0),
       "brown": ("brown", 0), "white": ("ink", 1), "basalt": ("ink", 0)}
LIGHT = (-0.48, -0.60, 0.64)


def top(r):
    return len(RAMPS[r]) - 1


class Px:
    def __init__(self, w=16, h=16):
        self.w, self.h, self.p = w, h, {}

    def copy(self):
        o = Px(self.w, self.h)
        o.p = dict(self.p)
        return o

    # -- primitives ---------------------------------------------------------
    def dot(self, x, y, ramp, tone, a=255):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            if ramp is None:
                self.p.pop((x, y), None)
            else:
                self.p[x, y] = (ramp, max(0, min(top(ramp), tone)), a)
        return self

    def dots(self, pts, ramp, tone):
        for x, y in pts:
            self.dot(x, y, ramp, tone)
        return self

    def s(self, rows, ramps="wood", x=0, y=0, mirror=0, flip=False):
        """Stamp a string. mirror=1: the right half is generated; mirror=2: same with a shared middle column."""
        ramps = ramps.split() if isinstance(ramps, str) else ramps
        rows = [r.strip() for r in rows.strip().split("\n")]
        if mirror:
            n = max(len(r) for r in rows)
            rows = [r.ljust(n, ".") for r in rows]
            rows = [r + (r[::-1] if mirror == 1 else r[-2::-1]) for r in rows]
        if flip:
            n = max(len(r) for r in rows)
            rows = [r.ljust(n, ".")[::-1] for r in rows]
        for j, r in enumerate(rows):
            for i, ch in enumerate(r):
                if ch in ". ":
                    continue
                if ch == "_":
                    self.dot(x + i, y + j, None, 0)
                elif ch == "x":
                    self.dot(x + i, y + j, "ink", 0)
                elif ch == "w":
                    self.dot(x + i, y + j, "white", 3)
                elif ch == "z":
                    self.dot(x + i, y + j, "white", 1)
                else:
                    g = next(k for k, v in enumerate(GROUPS) if ch in v)
                    self.dot(x + i, y + j, ramps[g], GROUPS[g].index(ch))
        return self

    def rect(self, x, y, w, h, ramp, tone):
        for j in range(h):
            for i in range(w):
                self.dot(x + i, y + j, ramp, tone)
        return self

    def line(self, x0, y0, x1, y1, ramp, tone, th=1):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        n = math.ceil(n)
        for i in range(n + 1):
            x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
            for a in range(th):
                for b in range(th):
                    self.dot(math.floor(x + 0.5) + a, math.floor(y + 0.5) + b, ramp, tone)
        return self

    def ell(self, cx, cy, rx, ry, ramp, lo=1, hi=None, flat=None, a=255):
        """Lit ellipsoid; centre may sit on half pixels (cx is in pixel centres)."""
        hi = hi if hi is not None else top(ramp) if ramp else 0
        for y in range(math.floor(cy - ry), math.ceil(cy + ry) + 1):
            for x in range(math.floor(cx - rx), math.ceil(cx + rx) + 1):
                nx, ny = (x - cx) / (rx + 0.25), (y - cy) / (ry + 0.25)
                d = nx * nx + ny * ny
                if d > 1:
                    continue
                if flat is not None:
                    self.dot(x, y, ramp, flat, a)
                    continue
                v = nx * LIGHT[0] + ny * LIGHT[1] + math.sqrt(1 - d) * LIGHT[2]
                t = 0 if v < 0.12 else 1 if v < 0.58 else 2 if v < 0.93 else 3
                span = hi - lo
                tone = lo + (t if span == 3 else (0 if t == 0 else 1 if t < 3 else 2) if span == 2 else
                             (0 if t == 0 else 1) if span == 1 else min(span, t + 1) if span > 3 else 0)
                self.dot(x, y, ramp, tone, a)
        return self

    def poly(self, pts, ramp, tone):
        for y in range(self.h):
            for x in range(self.w):
                px, py, inside = x + 0.5, y + 0.5, False
                for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
                    if (y0 > py) != (y1 > py) and px < (x1 - x0) * (py - y0) / (y1 - y0) + x0:
                        inside = not inside
                if inside:
                    self.dot(x, y, ramp, tone)
        return self

    # -- whole-canvas passes ------------------------------------------------
    def bevel(self, only=None, up=1, down=1):
        """Rim light: pixels whose top/left neighbour is another material get lighter, bottom/right darker."""
        src = dict(self.p)

        def same(q, ramp):
            return q in src and src[q][0] == ramp

        for (x, y), (r, t, a) in src.items():
            if only and r not in only or (r, t) == OUT[r]:
                continue
            u, l = same((x, y - 1), r), same((x - 1, y), r)
            d, rr = same((x, y + 1), r), same((x + 1, y), r)
            lit, dark = not u or not l, not d or not rr
            if lit and not dark:
                self.dot(x, y, r, t + up, a)
            elif dark and not lit:
                self.dot(x, y, r, t - down, a)
        return self

    def outline(self, colour=None, diag=False, skip=()):
        """Dark rim around everything, except around pixels already in an outline colour (legs, antennae)."""
        add = {}
        nb = [(0, 1), (0, -1), (1, 0), (-1, 0)] + ([(1, 1), (-1, 1), (1, -1), (-1, -1)] if diag else [])
        for y in range(self.h):
            for x in range(self.w):
                if (x, y) in self.p:
                    continue
                for dx, dy in nb:
                    q = self.p.get((x + dx, y + dy))
                    if q and q[2] == 255 and q[0] not in skip and q[:2] != OUT[q[0]]:
                        add[x, y] = (*(colour or OUT[q[0]]), 255)
                        break
        self.p.update(add)
        return self

    def tint(self, m):
        """Swap ramps, keeping tones."""
        for k, (r, t, a) in list(self.p.items()):
            if r in m:
                self.dot(*k, m[r], t if top(m[r]) >= top(r) else round(t * top(m[r]) / top(r)), a)
        return self

    def under(self, ramp, frac=.35, d=1):
        """Darken the lowest part of every vertical run of a ramp: gives flat strings some roundness."""
        for x in range(self.w):
            run = []
            for y in range(self.h + 1):
                v = self.p.get((x, y))
                if v and v[0] == ramp and v[:2] != OUT[ramp]:
                    run.append(y)
                elif run:
                    for k in run[len(run) - int(len(run) * frac + .5):]:
                        r, t, a = self.p[x, k]
                        self.dot(x, k, r, t - d, a)
                    run = []
        return self

    def light(self, d, area=None):
        for k, (r, t, a) in list(self.p.items()):
            if area is None or area(*k):
                self.dot(*k, r, t + d, a)
        return self

    def alpha(self, a):
        self.p = {k: (r, t, a) for k, (r, t, _) in self.p.items()}
        return self

    def blit(self, o, x=0, y=0):
        for (i, j), v in o.p.items():
            if 0 <= x + i < self.w and 0 <= y + j < self.h:
                self.p[x + i, y + j] = v
        return self

    def flip(self):
        self.p = {(self.w - 1 - x, y): v for (x, y), v in self.p.items()}
        return self

    def vflip(self):
        self.p = {(x, self.h - 1 - y): v for (x, y), v in self.p.items()}
        return self

    def rot90(self):
        """Clockwise."""
        self.p = {(self.h - 1 - y, x): v for (x, y), v in self.p.items()}
        self.w, self.h = self.h, self.w
        return self

    def shift(self, dx, dy):
        self.p = {(x + dx, y + dy): v for (x, y), v in self.p.items()
                  if 0 <= x + dx < self.w and 0 <= y + dy < self.h}
        return self

    def centre(self):
        if self.p:
            xs, ys = [k[0] for k in self.p], [k[1] for k in self.p]
            self.shift((self.w - 1 - min(xs) - max(xs)) // 2, (self.h - 1 - min(ys) - max(ys) + 1) // 2)
        return self

    def img(self):
        im = Image.new("RGBA", (self.w, self.h))
        for k, (r, t, a) in self.p.items():
            im.putpixel(k, c(r, t, a))
        return im


def sheet(images, path, cols, scale=4, bg=(236, 206, 155, 255), labels=True, cell=None, page=0):
    """Contact sheet: [(name, image)] on the slot colour."""
    from PIL import ImageDraw, ImageFont
    f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 9)
    cw = cell[0] if cell else max(i.width for _, i in images)
    ch = cell[1] if cell else max(i.height for _, i in images)
    W, H = cw * scale + 8, ch * scale + (18 if labels else 6)
    rows = -(-len(images) // cols)
    out = Image.new("RGBA", (W * cols, H * rows), bg)
    d = ImageDraw.Draw(out)
    for n, (name, im) in enumerate(images):
        x, y = n % cols * W + 4, n // cols * H + 2
        big = im.resize((im.width * scale, im.height * scale), 0)
        out.alpha_composite(big, (x + (cw * scale - big.width) // 2, y + ch * scale - big.height))
        if labels:
            d.text((x, y + ch * scale + 1), name[: W // 5], fill=(60, 40, 40, 255), font=f)
    pathlib.Path(path).parent.mkdir(parents=True, exist_ok=True)
    out.convert("RGB").save(path)
