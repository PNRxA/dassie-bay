"""Small pixel canvas used by every world generator: hard-edged primitives, ramp shading, tinted outlines, snow."""
import math
import pathlib
import random
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from palette import RAMPS, c, mix  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[3]
TILES = ROOT / "game" / "assets" / "tiles"
WHERE = {c(r, i)[:3]: (r, i) for r in RAMPS for i in range(len(RAMPS[r]))}
INK = c("ink", 0)


def col(s):
    """'grass2' -> colour; 'grass2.5' -> halfway mix; tuples pass through."""
    if not isinstance(s, str):
        return s
    r = s.rstrip("0123456789.-")
    v = float(s[len(r):])
    i = int(v)
    return c(r, i) if v == i else mix(c(r, i), c(r, i + 1), v - i)


def dark(rgb, k=1):
    """A darker, cooler neighbour of any colour, following its ramp when it is on one."""
    rgb = tuple(int(v) for v in rgb[:3])
    if rgb in WHERE:
        r, i = WHERE[rgb]
        if i - k >= 0:
            return c(r, i - k)
        return mix(c(r, 0), INK, 0.35)
    return mix(rgb + (255,), INK, min(0.8, 0.3 * k))


def edge(rgb):
    """Tinted outline colour for a fill colour."""
    rgb = tuple(int(v) for v in rgb[:3])
    if rgb in WHERE:
        r, i = WHERE[rgb]
        if r == "white":
            return c("ink", 2) if i > 0 else c("ink", 1)
        return mix(c(r, 0), INK, 0.3)
    return mix(rgb + (255,), INK, 0.7)


def rng(*k):
    return random.Random("|".join(map(str, k)))


class Cv:
    def __init__(self, w, h, fill=None):
        self.w, self.h = w, h
        self.a = np.zeros((h, w, 4), np.uint8)
        if fill:
            self.a[:] = col(fill)

    # -- masks
    def grid(self):
        return np.mgrid[0:self.h, 0:self.w][::-1] + 0.0

    def m_ell(self, cx, cy, rx, ry):
        x, y = self.grid()
        return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0

    def m_poly(self, pts):
        x, y = self.grid()
        ins = np.zeros((self.h, self.w), bool)
        n = len(pts)
        for i in range(n):
            (x1, y1), (x2, y2) = pts[i], pts[(i + 1) % n]
            if y1 == y2:
                continue
            cond = (y + .01 >= min(y1, y2)) & (y + .01 < max(y1, y2))
            xi = x1 + (y + .01 - y1) * (x2 - x1) / (y2 - y1)
            ins ^= cond & (x + .01 >= xi)
        return ins

    def m_rect(self, x, y, w, h):
        m = np.zeros((self.h, self.w), bool)
        m[max(0, int(y)):max(0, int(y + h)), max(0, int(x)):max(0, int(x + w))] = True
        return m

    def on(self):
        return self.a[..., 3] > 0

    # -- painting
    def put(self, m, color):
        self.a[m] = col(color)

    def rect(self, x, y, w, h, color):
        self.put(self.m_rect(x, y, w, h), color)

    def px(self, x, y, color):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            self.a[y, x] = col(color)

    def get(self, x, y):
        return tuple(int(v) for v in self.a[y, x])

    def pts(self, pts, color):
        for x, y in pts:
            self.px(x, y, color)

    def poly(self, pts, color):
        self.put(self.m_poly(pts), color)

    def ell(self, cx, cy, rx, ry, color):
        self.put(self.m_ell(cx, cy, rx, ry), color)

    def line(self, x1, y1, x2, y2, color, w=1):
        n = int(max(abs(x2 - x1), abs(y2 - y1), 1))
        for i in range(n + 1):
            x, y = round(x1 + (x2 - x1) * i / n), round(y1 + (y2 - y1) * i / n)
            self.rect(x - (w - 1) // 2, y - (w - 1) // 2, w, w, color)

    def curve(self, pts, color, w=1):
        """Quadratic through 3 points (p0, control, p2); w may be a function of t."""
        (x0, y0), (x1, y1), (x2, y2) = pts
        n = int(abs(x1 - x0) + abs(y1 - y0) + abs(x2 - x1) + abs(y2 - y1)) * 2 + 2
        for i in range(n + 1):
            t = i / n
            x = (1 - t) ** 2 * x0 + 2 * t * (1 - t) * x1 + t * t * x2
            y = (1 - t) ** 2 * y0 + 2 * t * (1 - t) * y1 + t * t * y2
            k = w(t) if callable(w) else w
            self.rect(round(x - (k - 1) / 2), round(y - (k - 1) / 2), max(1, round(k)), max(1, round(k)), color)

    def art(self, x, y, rows, key):
        """ASCII stamp. key: char -> colour; space and '.' are transparent."""
        for j, r in enumerate(rows.strip("\n").split("\n") if isinstance(rows, str) else rows):
            for i, ch in enumerate(r):
                if ch in key:
                    self.px(x + i, y + j, key[ch])

    def blit(self, o, x, y, flip=False):
        x, y = int(x), int(y)
        s = o.a[:, ::-1] if flip else o.a
        sx, sy = max(0, -x), max(0, -y)
        ex, ey = min(o.w, self.w - x), min(o.h, self.h - y)
        if ex <= sx or ey <= sy:
            return
        src = s[sy:ey, sx:ex].astype(np.float32)
        dst = self.a[y + sy:y + ey, x + sx:x + ex]
        al = src[..., 3:] / 255
        da = dst[..., 3:].astype(np.float32) / 255
        oa = al + da * (1 - al)
        rgb = (src[..., :3] * al + dst[..., :3] * da * (1 - al)) / np.maximum(oa, 1e-6)
        dst[..., :3] = np.round(rgb)
        dst[..., 3] = np.round(oa[..., 0] * 255)

    def recolor(self, m, fn):
        ys, xs = np.nonzero(m & self.on())
        memo = {}
        for y, x in zip(ys, xs):
            k = tuple(int(v) for v in self.a[y, x])
            if k not in memo:
                memo[k] = fn(k)[:3] + (k[3],)
            self.a[y, x] = memo[k]

    def shade(self, m, k=1):
        """Darken everything under a mask by k ramp steps."""
        self.recolor(m, lambda v: dark(v, k))

    def tint(self, m, color, t):
        self.recolor(m, lambda v: mix(v, col(color), t))

    def outline(self, m=None, color=None, only=None):
        """Outline outside the (masked) opaque area with tinted darks. 4-neighbour, so corners stay soft."""
        on = self.on() if m is None else m
        src = self.a.copy()
        for y in range(self.h):
            for x in range(self.w):
                if self.on_at(on, x, y) or (only is not None and not only[y, x]):
                    continue
                best = None
                for dx, dy in ((0, 1), (1, 0), (-1, 0), (0, -1)):
                    if self.on_at(on, x + dx, y + dy):
                        v = src[y + dy, x + dx]
                        e = edge(v)
                        if best is None or sum(e[:3]) < sum(best[:3]):
                            best = e
                if best is not None:
                    self.a[y, x] = col(color) if color else best
        return self

    def on_at(self, on, x, y):
        return 0 <= x < self.w and 0 <= y < self.h and on[y, x]

    def img(self):
        return Image.fromarray(self.a, "RGBA")

    def copy(self):
        o = Cv(self.w, self.h)
        o.a = self.a.copy()
        return o

    # -- volumes
    def ball(self, cx, cy, rx, ry, ramp, tones=None, light=(-.55, -.75), mask=None):
        """Hard-toned ellipsoid lit from top-left. tones: colours dark -> light."""
        tones = tones or [f"{ramp}{i}" for i in range(1, len(RAMPS[ramp]))]
        x, y = self.grid()
        u, v = (x - cx) / rx, (y - cy) / ry
        rr = u * u + v * v
        m = rr <= 1.0
        if mask is not None:
            m &= mask
        z = np.sqrt(np.maximum(0, 1 - rr))
        val = u * light[0] + v * light[1] + z * .45
        cuts = np.linspace(-.35, .8, len(tones))
        for i, t in enumerate(tones):
            self.put(m & (val >= (cuts[i] if i else -9)), t)
        return m

    def cyl(self, x, y, w, h, tones, bend=0):
        """Upright cylinder: tones left->right clusters, e.g. (light, mid, mid, dark)."""
        n = len(tones)
        for i in range(w):
            t = tones[min(n - 1, int(i * n / w))]
            d = round(bend * (1 - ((i + .5 - w / 2) / (w / 2)) ** 2)) if bend else 0
            self.rect(x + i, y + d, 1, h, t)

    def leaves(self, cx, cy, rx, ry, tones, seed, leaf=2.2, gap=2.6, bias=0.0, under=True):
        """A fluffy clump: tone regions built from overlapping leaf stamps, so every tone edge is scalloped."""
        r = rng("leaves", seed, cx, cy)
        tones = [col(v) for v in tones]
        pts = []
        n = 0
        while n < 60:
            x, y = cx + (r.random() * 2 - 1) * rx, cy + (r.random() * 2 - 1) * ry
            if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1 and all((x - a) ** 2 + (y - b) ** 2 > gap * gap for a, b in pts):
                pts.append((x, y))
                n = 0
            else:
                n += 1
        for i in range(int((rx + ry) * 2)):  # rim stamps keep the silhouette full
            t = i / ((rx + ry) * 2) * math.tau
            pts.append((cx + math.cos(t) * rx * .93, cy + math.sin(t) * ry * .93))
        if under:
            for x, y in pts:
                if y > cy - ry * .2:
                    self.ell(round(x + .6), round(y + 1.2), leaf, leaf * .9, tones[0])
        k = len(tones)
        for i in range(k):
            thr = -9 if i == 0 else -.75 + 1.45 * (i - 1) / max(1, k - 2) if k > 2 else 0
            for x, y in pts:
                u, v = (x - cx) / rx, (y - cy) / ry
                val = -.5 * u - .8 * v + bias
                if val >= thr:
                    rad = leaf if i == 0 else leaf * (1 - .13 * i)
                    self.ell(round(x), round(y), rad, rad * .85, tones[i])
            if i:
                gx, gy = self.grid()
                u, v = (gx - cx) / rx, (gy - cy) / ry
                self.put((u * u + v * v <= .72) & (-.5 * u - .8 * v + bias >= thr + .04), tones[i])

        for i in range(min(7, int(rx * ry / 13))):  # a few leaf ticks, one tone down
            a, d = r.random() * math.tau, r.random() ** .5 * .72
            x, y = round(cx + math.cos(a) * d * rx), round(cy + math.sin(a) * d * ry)
            if 0 < x < self.w - 1 and 0 < y < self.h - 1:
                v = self.get(x, y)
                if v in tones[1:]:
                    lo = tones[tones.index(v) - 1]
                    self.pts([(x, y), (x + 1, y), (x - 1, y - 1)] if i % 2 else [(x, y), (x - 1, y), (x + 1, y - 1)], lo)

    def snowcap(self, depth=2, m=None, minrun=1, wob=1, seed=0):
        """Snow on every upward-facing edge."""
        on = self.on()
        r = rng("snow", seed)
        ph = r.random() * 6
        for x in range(self.w):
            d = depth + (round(math.sin(x * .9 + ph) * wob * .7 + math.sin(x * .37 + ph) * wob * .6) if wob else 0)
            y = 0
            while y < self.h:
                if on[y, x] and (y == 0 or not on[y - 1, x]):
                    run = 0
                    while y + run < self.h and on[y + run, x]:
                        run += 1
                    if run >= minrun and (m is None or m[y, x]):
                        k = max(1, min(d, run - 1))
                        for j in range(k):
                            self.a[y + j, x] = col("white3" if j < k - 1 else "ice2") if k > 1 else col("white3")
                    y += run
                y += 1


def save(img, path):
    path = TILES / path
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path, optimize=True)


def cat(imgs, vertical=False):
    if vertical:
        o = Image.new("RGBA", (imgs[0].width, sum(i.height for i in imgs)))
        y = 0
        for i in imgs:
            o.paste(i, (0, y)); y += i.height
        return o
    o = Image.new("RGBA", (sum(i.width for i in imgs), imgs[0].height))
    x = 0
    for i in imgs:
        o.paste(i, (x, 0)); x += i.width
    return o
