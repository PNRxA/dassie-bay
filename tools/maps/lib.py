"""Map authoring toolkit: a tile canvas with splines, blobs, terraces, roads, buildings and tidy scattering."""
import json
import math
import pathlib
import random

import numpy as np
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[2]
WALKABLE = set("whsdgmjfrbnipkFc")
TILLABLE = set("gmd")
LAND = set("sdgmjfrbnip")
SWIM = set("Dwh")


def load_sizes():
    """docs/OBJECT_SIZES.md as {id: {solid, door, sprite, left}}."""
    out = {}
    for line in (ROOT / "docs/OBJECT_SIZES.md").read_text().splitlines():
        c = [p.strip() for p in line.split("|")[1:-1]]
        if len(c) < 8 or c[0] in ("id", "---"): continue
        pair = lambda t, sep: tuple(int(v) for v in t.split(sep)) if t else None
        out[c[0]] = {"solid": pair(c[1], ","), "door": pair(c[2], ","), "sprite": pair(c[3], "x"), "left": int(c[4]), "flags": c[5].split()}
    return out


SIZES = load_sizes()
ZONES = ["general_store", "bakery", "tailor", "workshop", "museum", "post_office", "town_hall", "lighthouse", "choir_hall",
         "spa", "tide_caves", "ember_caves", "crystal_grotto"]
# Building doors are drawn by the building itself, so they have no art entry.
IDS = set(SIZES) | {f"door_{z}" for z in ZONES} | {"door_home"}


def load_solids():
    """Footprints: content/objects is what the game uses, the art doc fills in anything not there yet."""
    out = {k: (0, 0) for k in IDS} | {k: v["solid"] for k, v in SIZES.items()}
    for f in sorted((ROOT / "content/objects").glob("*.json")):
        for d in json.loads(f.read_text()):
            out[d["id"]] = tuple(d.get("solid", (0, 0)))
    return out


class Noise:
    """Smooth value noise in 0..1."""

    def __init__(self, seed, w, h):
        self.r, self.w, self.h = np.random.RandomState(seed), w, h

    def field(self, scale, octaves=1):
        total, amp, out = 0, 1.0, np.zeros((self.h, self.w))
        for _ in range(octaves):
            gw, gh = int(self.w / scale) + 3, int(self.h / scale) + 3
            g = self.r.rand(gh, gw)
            ys, xs = np.arange(self.h) / scale, np.arange(self.w) / scale
            y0, x0 = ys.astype(int), xs.astype(int)
            fy, fx = ys - y0, xs - x0
            fy, fx = (fy * fy * (3 - 2 * fy))[:, None], (fx * fx * (3 - 2 * fx))[None, :]
            a, b = g[np.ix_(y0, x0)], g[np.ix_(y0, x0 + 1)]
            c, d = g[np.ix_(y0 + 1, x0)], g[np.ix_(y0 + 1, x0 + 1)]
            out += amp * ((a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy)
            total, amp, scale = total + amp, amp / 2, scale / 2
        return out / total


def spline(pts, closed=False, step=0.3):
    """Catmull-Rom through `pts`, sampled about every `step` tiles."""
    n, out = len(pts), []
    if n == 2:
        pts, n = [pts[0], ((pts[0][0] + pts[1][0]) / 2, (pts[0][1] + pts[1][1]) / 2), pts[1]], 3
    at = (lambda i: pts[i % n]) if closed else (lambda i: pts[max(0, min(n - 1, i))])
    for i in range(n if closed else n - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        k = max(2, int(math.dist(p1, p2) / step))
        for j in range(k):
            t = j / k
            out.append(tuple(
                0.5 * (2 * p1[a] + (p2[a] - p0[a]) * t + (2 * p0[a] - 5 * p1[a] + 4 * p2[a] - p3[a]) * t * t
                       + (3 * p1[a] - p0[a] - 3 * p2[a] + p3[a]) * t ** 3) for a in (0, 1)))
    if not closed:
        out.append(tuple(pts[-1]))
    return out


def dilate(m, diag=False):
    o = m.copy()
    o[1:] |= m[:-1]; o[:-1] |= m[1:]; o[:, 1:] |= m[:, :-1]; o[:, :-1] |= m[:, 1:]
    if diag:
        o[1:, 1:] |= m[:-1, :-1]; o[:-1, :-1] |= m[1:, 1:]; o[1:, :-1] |= m[:-1, 1:]; o[:-1, 1:] |= m[1:, :-1]
    return o


def distance(m, limit=14):
    """Rounded distance (in tiles, capped) from each tile to mask `m`."""
    d = np.full(m.shape, limit, int)
    cur = m.copy()
    d[m] = 0
    for i in range(1, limit):
        cur = dilate(cur, i % 2 == 0)
        d[cur & (d == limit)] = i
    return d


def smooth(m, times=2):
    for _ in range(times):
        p = np.pad(m.astype(int), 1, mode="edge")
        s = sum(p[1 + dy:p.shape[0] - 1 + dy, 1 + dx:p.shape[1] - 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1))
        m = s >= 5
    return m


class Map:
    def __init__(self, id, name, w, h, fill=" ", seed=7, music=None, dark=False, underwater=False, outdoors=False):
        self.id, self.name, self.w, self.h, self.music, self.dark = id, name, w, h, music, dark
        self.underwater, self.outdoors = underwater, outdoors
        self.g = np.full((h, w), fill, "<U1")
        self.region = np.full((h, w), ".", "<U1")
        self.region_key, self.objects, self.spots = {}, [], {}
        self.rooms = []                         # burrows: rooms with a style of their own, [x, y, w, h]
        self.solid = np.zeros((h, w), bool)     # blocked by objects in any project state
        self.keep = np.zeros((h, w), bool)      # reserved: no solid objects
        self.paths = np.zeros((h, w), bool)     # every road tile, whatever it is paved with
        self.low = np.zeros((h, w), bool)       # nothing tall: it would hide a path, a doorstep or a neighbour
        self.used = np.zeros((h, w), bool)      # has an object anchor/visual, keep others off
        self.rng, self.noise = random.Random(seed), Noise(seed, w, h)
        self.solids, self.dressing = load_solids(), False
        self.yy, self.xx = np.mgrid[0:h, 0:w]

    # --- shapes -------------------------------------------------------------
    def poly(self, pts, wobble=0.0, scale=9.0, curved=True, smoothing=1):
        """Mask of a (curved) polygon with an organically warped outline."""
        pad = 40
        im = Image.new("1", (self.w + 2 * pad, self.h + 2 * pad))
        path = spline(pts, closed=True) if curved else pts
        ImageDraw.Draw(im).polygon([(x + pad, y + pad) for x, y in path], fill=1)
        a = np.array(im)
        yy, xx = self.yy, self.xx
        if wobble:
            dx, dy = self.noise.field(scale, 2) * 2 - 1, self.noise.field(scale, 2) * 2 - 1
            xx = np.rint(xx + dx * wobble * 2).astype(int)
            yy = np.rint(yy + dy * wobble * 2).astype(int)
        m = a[np.clip(yy + pad, 0, a.shape[0] - 1), np.clip(xx + pad, 0, a.shape[1] - 1)]
        return smooth(m, smoothing) if smoothing else m

    def ellipse(self, cx, cy, rx, ry, wobble=0.0):
        n = (self.noise.field(5, 2) * 2 - 1) * wobble if wobble else 0
        return ((self.xx - cx) / rx) ** 2 + ((self.yy - cy) / ry) ** 2 + n <= 1

    def rect(self, x0, y0, x1, y1):
        """Inclusive rectangle."""
        return (self.xx >= x0) & (self.xx <= x1) & (self.yy >= y0) & (self.yy <= y1)

    def stroke(self, pts, width, wobble=0.0, taper=None):
        m = np.zeros((self.h, self.w), bool)
        path = spline(pts)
        n = self.noise.field(4)
        for i, (x, y) in enumerate(path):
            r = width / 2
            if taper:
                r = (width + (taper - width) * i / len(path)) / 2
            if wobble:
                r += (n[int(min(self.h - 1, max(0, y))), int(min(self.w - 1, max(0, x)))] - 0.5) * 2 * wobble
            R = int(r) + 2
            for ty in range(int(y) - R, int(y) + R + 1):
                for tx in range(int(x) - R, int(x) + R + 1):
                    if 0 <= tx < self.w and 0 <= ty < self.h and (tx + .5 - x) ** 2 + (ty + .5 - y) ** 2 <= r * r:
                        m[ty, tx] = True
        return m

    def fill(self, mask, ch, only=None):
        if only:
            mask = mask & np.isin(self.g, list(only))
        self.g[mask] = ch

    def is_(self, chars):
        return np.isin(self.g, list(chars))

    # --- terrain helpers ----------------------------------------------------
    def terraces(self, level):
        """Turns a height field into cliffs: two deep facing south, two wide at the sides."""
        lo = np.pad(level, 3, mode="edge")
        H, W = level.shape
        at = lambda dy, dx: lo[3 + dy:3 + dy + H, 3 + dx:3 + dx + W]
        c = (at(1, 0) < level) | (at(2, 0) < level) | (at(0, 1) < level) | (at(0, -1) < level)
        c |= (at(1, 1) < level) | (at(1, -1) < level) | (at(2, 1) < level) | (at(2, -1) < level)
        self.g[c] = "C"
        return c

    def road(self, pts, width=3, ch="p", bridge="k", wobble=0.35, keep=True, over=None):
        """A path that bridges water and cuts ramps through cliffs."""
        m = self.stroke(pts, width, wobble)
        if over:
            m &= self.is_(over)
        water = m & self.is_("Dw")
        self.g[m & ~water & ~self.is_("hkp" if ch == "d" else "hk")] = ch
        self.g[water] = bridge
        self.paths |= m
        if keep:
            self.keep |= m
            for i in (1, 2): self.low[i:] |= m[:-i]
        return m

    # --- objects ------------------------------------------------------------
    def size(self, kind):
        if kind not in self.solids:
            raise KeyError(f"no size for object {kind}")
        return self.solids[kind]

    def tiles(self, kind, x, y):
        w, h = self.size(kind)
        return [(x + dx, y - dy) for dx in range(w) for dy in range(h)]

    def put(self, kind, x, y, text=None, only=None, unless=None, force=False, **_):
        """Authored placement: complains loudly rather than overlapping something."""
        t = self.tiles(kind, x, y)
        if not force:
            for a, b in t:
                assert 0 <= a < self.w and 0 <= b < self.h, f"{self.id}: {kind} at {x},{y} off the map"
                assert not self.solid[b, a], f"{self.id}: {kind} at {x},{y} overlaps something at {a},{b}"
        o = {"kind": kind, "x": int(x), "y": int(y)}
        if text: o["text"] = text
        if only: o["if_project"] = only
        if unless: o["unless_project"] = unless
        self.objects.append(o)
        for a, b in t:
            self.solid[b, a] = True
        self.used[y, x] = True
        if not self.dressing and kind in SIZES and "tree" not in kind:  # keep hand-placed things in view
            self.low[y + 1:y + 4, max(0, x - 1):x + max(1, self.size(kind)[0]) + 1] = True
        if "flat" in SIZES.get(kind, {}).get("flags", ()):
            (w, h), l = SIZES[kind]["sprite"], SIZES[kind]["left"]
            self.used[max(0, y - h // 16 + 1):y + 1, max(0, x - l // 16):x + (w - l) // 16] = True
        return o

    def building(self, kind, x, y, zone=None, ruin=None, project=None):
        """House with its door object and `door_<zone>` spot; returns the tile in front of the door."""
        dx = SIZES[kind]["door"][0]
        if ruin:
            self.put(ruin, x, y, unless=project)
            self.put(kind, x, y, only=project, force=True)
        else:
            self.put(kind, x, y)
        if zone:
            self.objects.append({"kind": f"door_{zone}", "x": x + dx, "y": y} | ({"if_project": project} if project and zone != "lighthouse" else {}))
            self.spot("baobab" if zone == "home" else f"door_{zone}", x + dx, y + 1)
        self.shade(kind, x, y)
        w = self.size(kind)[0]
        self.keep[y + 1:y + 3, max(0, x - 1):x + w + 1] = True
        return x + dx, y + 1

    def shade(self, kind, x, y):
        """Nothing small may hide behind a tall sprite."""
        w, h = SIZES[kind]["sprite"]
        left = SIZES[kind]["left"]
        self.used[max(0, y - math.ceil(h / 16) + 2):y + 1, max(0, x - left // 16):x + math.ceil((w - left) / 16)] = True
        self.low[y + 1:y + 5, max(0, x - 1 - left // 16):x + math.ceil((w - left) / 16) + 1] = True

    def fence(self, x0, y0, x1, y1, gates=()):
        """Wooden fence around an inclusive rectangle, open at `gates`."""
        for x in range(x0, x1 + 1):
            for y in (y0, y1):
                if (x, y) not in gates and not self.solid[y, x]: self.put("wood_fence", x, y)
        for y in range(y0 + 1, y1):
            for x in (x0, x1):
                if (x, y) not in gates and not self.solid[y, x]: self.put("wood_fence_v", x, y)

    def can(self, kind, x, y, on=LAND, margin=0):
        """May decoration go here without covering anything or closing a gap?"""
        w, h = self.size(kind)
        if self.low[y, x] and SIZES[kind]["sprite"][1] >= 44: return False
        cells = self.tiles(kind, x, y) or [(x, y)]
        for a, b in cells:
            if not (1 <= a < self.w - 1 and 1 <= b < self.h - 1): return False
            if self.solid[b, a] or self.used[b, a] or self.g[b, a] not in on: return False
            if w and self.keep[b, a]: return False
        if w == 0:
            W, H = SIZES[kind]["sprite"] if "flat" in SIZES[kind]["flags"] else (16, 16)
            under = self.g[y - H // 16 + 1:y + 1, x:x + W // 16]
            return not self.keep[y, x] and bool(np.isin(under, list(on)).all())
        if margin and self.solid[max(0, y - h + 1 - margin):y + margin + 1, max(0, x - margin):x + w + margin].any():
            return False
        # Open tiles around the footprint must stay connected to each other.
        ring = ([(a, y - h) for a in range(x - 1, x + w + 1)] + [(x + w, b) for b in range(y - h + 1, y + 1)]
                + [(a, y + 1) for a in range(x + w, x - 2, -1)] + [(x - 1, b) for b in range(y, y - h, -1)])
        free = [self.g[b, a] in WALKABLE and not self.solid[b, a] for a, b in ring]
        corner = {0, w + 1, w + 1 + h + 1, w + 1 + h + 1 + w + 1}
        gaps = 0
        for i in range(len(ring)):
            if free[i] and not free[i - 1]:
                gaps += 1
        if gaps > 1:
            # A lone free corner touches nothing orthogonally, so it does not count as a passage.
            for i in range(len(ring)):
                if i in corner and free[i] and not free[i - 1] and not free[(i + 1) % len(ring)]:
                    gaps -= 1
        return gaps <= 1 and any(free)

    def deco(self, kind, x, y, on=LAND, margin=0, **kw):
        if self.can(kind, x, y, on, margin):
            self.put(kind, x, y, **kw)
            return True
        return False

    def spot(self, name, x, y, clear=1):
        self.spots[name] = (x, y)
        self.keep[max(0, y - clear):y + clear + 1, max(0, x - clear):x + clear + 1] = True
        self.low[y:y + 4, max(0, x - 1):x + 2] = True

    def clear(self, x0, y0, x1, y1, kinds):
        """Takes away loose decoration of `kinds` standing in an inclusive rectangle; anything else there is a mistake."""
        stay = []
        for o in self.objects:
            t = self.tiles(o["kind"], o["x"], o["y"]) or [(o["x"], o["y"])]
            if not any(x0 <= a <= x1 and y0 <= b <= y1 for a, b in t): stay.append(o); continue
            assert o["kind"] in kinds, f"{self.id}: {o['kind']} at {o['x']},{o['y']} is in the way"
            for a, b in self.tiles(o["kind"], o["x"], o["y"]): self.solid[b, a] = False
        self.objects = stay

    def scatter(self, mask, table, density, spacing=2, on=LAND, tries=None, margin=0):
        """Poisson-ish scatter. `table`: {kind: weight}; `density`: 0..1 array or number."""
        ys, xs = np.nonzero(mask & self.is_(on))
        order = list(range(len(ys)))
        self.rng.shuffle(order)
        kinds, weights = list(table), list(table.values())
        taken, cell, n = {}, max(1, spacing), 0
        for i in order[:tries]:
            x, y = int(xs[i]), int(ys[i])
            d = density if np.isscalar(density) else density[y, x]
            if self.rng.random() >= d: continue
            near = False
            for cy in range(y // cell - 1, y // cell + 2):
                for cx in range(x // cell - 1, x // cell + 2):
                    for (a, b) in taken.get((cx, cy), ()):
                        near |= (a - x) ** 2 + (b - y) ** 2 < spacing * spacing
            if near: continue
            if self.deco(self.rng.choices(kinds, weights)[0], x, y, on, margin):
                taken.setdefault((x // cell, y // cell), []).append((x, y))
                n += 1
        return n

    def clump(self, cx, cy, table, count, radius, on=LAND):
        """A loose little group around a point."""
        kinds, weights = list(table), list(table.values())
        placed = 0
        for _ in range(count * 8):
            if placed >= count: break
            a, r = self.rng.random() * math.tau, radius * self.rng.random() ** 0.7
            placed += self.deco(self.rng.choices(kinds, weights)[0], round(cx + math.cos(a) * r), round(cy + math.sin(a) * r * .8), on)
        return placed

    def seal(self, start, ch="C"):
        """Ground nobody could ever reach (behind ridges, between cliffs) becomes solid rock."""
        ok = self.is_("whsdgmjfrbnipkFcDv")
        for o in self.objects:
            if "unless_project" not in o:
                for a, b in self.tiles(o["kind"], o["x"], o["y"]): ok[b, a] = False
        seen = np.zeros_like(ok)
        seen[start[1], start[0]] = True
        n = 0
        while n != (n := int(seen.sum())):
            for _ in range(8): seen = dilate(seen) & ok
        lost = ok & ~seen
        self.g[lost] = ch
        near, before = dilate(seen), len(self.objects)
        self.objects = [o for o in self.objects if any(near[b, a] for a, b in self.tiles(o["kind"], o["x"], o["y"]) or [(o["x"], o["y"])])]
        return int(lost.sum()) + before - len(self.objects)

    # --- output -------------------------------------------------------------
    def save(self, folder="maps"):
        self.objects.sort(key=lambda o: (o["y"], o["x"], o["kind"]))
        doc = {"id": self.id, "name": self.name, "width": self.w, "height": self.h}
        if self.music: doc["music"] = self.music
        for flag in ("dark", "underwater", "outdoors"):
            if getattr(self, flag): doc[flag] = True
        if self.rooms: doc["rooms"] = [list(r) for r in self.rooms]
        doc["ground"] = ["".join(r) for r in self.g]
        if self.region_key:
            doc["region_key"] = self.region_key
            doc["regions"] = ["".join(r) for r in self.region]
        doc["spots"] = {k: {"x": x + 0.5, "y": y + 0.5} for k, (x, y) in sorted(self.spots.items())}
        doc["objects"] = self.objects
        rows = lambda v: "[\n" + ",\n".join("  " + json.dumps(i, ensure_ascii=False) for i in v) + "\n ]"
        parts = [f' {json.dumps(k)}: {rows(v) if isinstance(v, list) else json.dumps(v, ensure_ascii=False)}' for k, v in doc.items()]
        out = ROOT / "content" / folder
        out.mkdir(parents=True, exist_ok=True)
        (out / f"{self.id}.json").write_text("{\n" + ",\n".join(parts) + "\n}\n")
