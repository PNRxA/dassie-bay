"""A very small voxel modeller for furniture.

x = right, y = depth away from the viewer (0 = front), z = up. The picture is the usual top-down RPG
projection: a pixel's row is depth + z, so tops show at full depth and fronts at full height. Turning a piece
is then just turning the voxels, depth is squashed a little so round things look round, and light always falls from the top left.
"""
import math

import numpy as np

from px import GROUPS, OUT, Px, top
from palette import RAMPS

NAMES = list(RAMPS)
FACE = 99  # shade value: use the flat face rules
L = np.array([-.42, -.38, .82])


def rot4(a, k):
    """Turn the front (y = 0) to face right, back, left."""
    for _ in range(k % 4):
        a = np.flip(a, 1).swapaxes(0, 1)
    return a


class Vox:
    def __init__(self, w, d, h=64):
        self.w, self.d, self.h = w, d, h
        self.r = np.full((w, d, h), -1, np.int8)
        self.t = np.zeros((w, d, h), np.int8)
        self.s = np.full((w, d, h), FACE, np.int8)
        self.part, self.n = np.zeros((w, d, h), np.int16), 1
        self.X, self.Y, self.Z = np.meshgrid(np.arange(w), np.arange(d), np.arange(h), indexing="ij")

    def fill(self, mask, ramp, t, normal=None, same=False):
        if ramp is None:
            self.r[mask] = -1
            return self
        self.r[mask], self.t[mask] = NAMES.index(ramp), t
        if normal is None:
            self.s[mask] = FACE
        else:
            nx, ny, nz = normal
            ln = np.sqrt(nx * nx + ny * ny + nz * nz) + 1e-6
            v = (nx * L[0] + ny * L[1] + nz * L[2]) / ln
            q = np.where(v < -.05, -1, np.where(v < .55, 0, np.where(v < .93, 1, 2)))
            self.s[mask] = q[mask]
        self.part[mask] = self.n
        if not same:
            self.n += 1
        return self

    # -- solids ----------------------------------------------------------------
    def box(self, x, y, z, w, d, h, ramp, t=2):
        X, Y, Z = self.X, self.Y, self.Z
        return self.fill((X >= x) & (X < x + w) & (Y >= y) & (Y < y + d) & (Z >= z) & (Z < z + h), ramp, t)

    def rbox(self, x, y, z, w, d, h, ramp, t=2, r=1):
        """Box with its vertical edges and top rim knocked off."""
        X, Y, Z = self.X, self.Y, self.Z
        dx, dy = np.minimum(X - x, x + w - 1 - X), np.minimum(Y - y, y + d - 1 - Y)
        dz = z + h - 1 - Z
        m = (dx >= 0) & (dy >= 0) & (Z >= z) & (dz >= 0) & (dx + dy >= r) & ((dz >= 1) | (np.minimum(dx, dy) >= min(1, r)))
        return self.fill(m, ramp, t)

    def cyl(self, cx, cy, z, rx, h, ramp, t=2, ry=None, r2=None, smooth=True):
        """Upright cylinder or cone (r2 = top radius)."""
        X, Y, Z = self.X, self.Y, self.Z
        ry = rx if ry is None else ry
        k = np.clip((Z - z) / max(1, h - 1), 0, 1)
        f = 1 if r2 is None else 1 + (r2 / rx - 1) * k
        dx, dy = (X - cx) / (rx * f + .25), (Y - cy) / (ry * f + .25)
        m = (dx * dx + dy * dy <= 1) & (Z >= z) & (Z < z + h)
        self.fill(m, ramp, t, (dx, dy, np.full_like(dx, .28 if r2 is None or r2 >= rx else .5)) if smooth else None)
        self.s[m & (Z == z + h - 1)] = FACE
        return self

    def hcyl(self, x, y, z, r, ln, ramp, t=2, axis="x", rz=None):
        """Lying cylinder starting at x (or y)."""
        X, Y, Z = self.X, self.Y, self.Z
        rz = rz or r
        if axis == "x":
            a, b, along = (Y - y) / (r + .25), (Z - z) / (rz + .25), (X >= x) & (X < x + ln)
            n = (np.zeros_like(a), a, b)
        else:
            a, b, along = (X - x) / (r + .25), (Z - z) / (rz + .25), (Y >= y) & (Y < y + ln)
            n = (a, np.zeros_like(a), b)
        return self.fill((a * a + b * b <= 1) & along, ramp, t, n)

    def ball(self, cx, cy, cz, rx, ry=None, rz=None, ramp="stone", t=2, cut=None, same=False):
        X, Y, Z = self.X, self.Y, self.Z
        ry, rz = ry or rx, rz or rx
        a, b, k = (X - cx) / (rx + .25), (Y - cy) / (ry + .25), (Z - cz) / (rz + .25)
        m = a * a + b * b + k * k <= 1
        if cut is not None:
            m &= Z >= cut
        return self.fill(m, ramp, t, (a / rx, b / ry, k / rz), same)

    def shell(self, cx, cy, cz, rx, ry, rz, ramp, t=2, cut=0, inner=1.6):
        """Hollow dome open below (for tents)."""
        self.ball(cx, cy, cz, rx, ry, rz, ramp, t, cut)
        a, b, k = (self.X - cx) / (rx - inner), (self.Y - cy) / (ry - inner), (self.Z - cz) / (rz - inner)
        self.r[(a * a + b * b + k * k <= 1) & (self.Z >= cut)] = -1
        return self

    # -- pictures --------------------------------------------------------------
    @staticmethod
    def rows(rows, ramps):
        out = {}
        ramps = ramps.split()
        lines = [r.strip() for r in rows.strip().split("\n")]
        for j, r in enumerate(lines):
            for i, ch in enumerate(r):
                if ch in ". ":
                    continue
                if ch in "xwz":
                    out[i, len(lines) - 1 - j] = {"x": ("ink", 0), "w": ("white", 3), "z": ("white", 1)}[ch]
                else:
                    g = next(k for k, v in enumerate(GROUPS) if ch in v)
                    out[i, len(lines) - 1 - j] = (ramps[g], GROUPS[g].index(ch))
        return out

    def sheet(self, rows, ramps, x, y, z, depth=2):
        """Bitmap standing up, facing the front, `depth` thick; bottom row at z."""
        for (i, j), (r, t) in self.rows(rows, ramps).items():
            if 0 <= x + i < self.w and 0 <= z + j < self.h:
                q = (x + i, slice(y, y + depth), z + j)
                self.r[q], self.t[q], self.s[q], self.part[q] = NAMES.index(r), t, FACE, self.n
        self.n += 1
        return self

    def sheetx(self, rows, ramps, x, y, z, width=2):
        """Bitmap standing up, seen from the right; its left edge is the front."""
        for (i, j), (r, t) in self.rows(rows, ramps).items():
            if 0 <= y + i < self.d and 0 <= z + j < self.h:
                q = (slice(x, x + width), y + i, z + j)
                self.r[q], self.t[q], self.s[q], self.part[q] = NAMES.index(r), t, FACE, self.n
        self.n += 1
        return self

    def paint(self, rows, ramps, x, z):
        """Recolour the front surface (exact tones: front pixels show the tone given)."""
        for (i, j), (r, t) in self.rows(rows, ramps).items():
            col = self.r[x + i, :, z + j]
            hit = np.nonzero(col >= 0)[0]
            if len(hit):
                q = (x + i, hit[0], z + j)
                self.r[q], self.t[q], self.s[q] = NAMES.index(r), t, 0
        return self

    def paint_top(self, rows, ramps, x, y):
        """Recolour the top surface; the last row is the front."""
        for (i, j), (r, t) in self.rows(rows, ramps).items():
            col = self.r[x + i, y + j, :]
            hit = np.nonzero(col >= 0)[0]
            if len(hit):
                q = (x + i, y + j, hit[-1])
                self.r[q], self.t[q], self.s[q] = NAMES.index(r), t, 0
        return self

    # -- picture ---------------------------------------------------------------
    def render(self, rot=0, outline=True, squash=.75):
        """squash: how much of the depth shows; the model stays centred on its footprint."""
        r, t, s, part = (rot4(a, rot) for a in (self.r, self.t, self.s, self.part))
        W, D, H = r.shape
        solid = r >= 0
        up = np.zeros_like(solid)
        up[:, :, :-1] = solid[:, :, 1:]
        front = np.zeros_like(solid)
        front[:, 1:, :] = solid[:, :-1, :]
        row = [int(y * squash + .001) + int(D * (1 - squash) / 2) for y in range(D)]
        S = row[-1] + 1 + H
        hit = np.full((W, S), -1, int)  # depth of the visible voxel
        for y in range(D):
            for x in range(W):
                z = np.nonzero(solid[x, y])[0]
                rows = z + row[y]
                free = hit[x, rows] < 0
                hit[x, rows[free]] = y
        p = Px(W, S)
        kind = {}
        for x in range(W):
            for q in range(S):
                y = hit[x, q]
                if y < 0:
                    continue
                z = q - row[y]
                ramp, tone, sh = NAMES[r[x, y, z]], int(t[x, y, z]), int(s[x, y, z])
                topf, frontf = not up[x, y, z], not front[x, y, z]
                if sh != FACE:
                    tone += sh
                    k = "c"
                elif topf:
                    tone += 1
                    k = "t"
                elif frontf:
                    right = x + 1 >= W or not solid[x + 1, y, z]
                    left = x == 0 or not solid[x - 1, y, z]
                    tone -= 1 if right and not left else 0
                    k = "f"
                else:
                    tone -= 1
                    k = "g"
                lo = 0 if tone <= 0 and t[x, y, z] == 0 else 1
                kind[x, q] = (k, y, part[x, y, z], ramp)
                p.dot(x, S - 1 - q, ramp, max(lo, min(top(ramp), tone)))
        add = {}
        for (x, q), (k, y, pt, ramp) in kind.items():
            for dx, dq in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                o = kind.get((x + dx, q + dq))
                if not o or o[2] == pt:
                    continue
                if y - o[1] >= 5 and not (dq == 1):  # a nearer part in front of us: its edge
                    add[x, q] = ("line", ramp)
                elif dq == 1 and k == "t" and o[0] in "fc" and o[1] >= y and (x, q) not in add:
                    add[x, q] = ("ao", ramp)  # the foot of something standing on us
        for (x, q), (a, ramp) in add.items():
            v = p.p[x, S - 1 - q]
            p.p[x, S - 1 - q] = (*OUT[ramp], 255) if a == "line" else (ramp, max(1, v[1] - 1), 255)
        if outline:
            p.outline()
        ys = [k[1] for k in p.p]
        cut = min(ys) if ys else 0
        q = Px(W, S - cut)
        q.p = {(x, y - cut): v for (x, y), v in p.p.items()}
        return q
