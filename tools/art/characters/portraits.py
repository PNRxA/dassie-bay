"""48x48 busts. The sprites are redrawn at double resolution: every part's mask is smoothed up (EPX),
then shaded and outlined with fine pixels, and eyes, brows and mouths are drawn by mood."""
from folk import Pose
from kit import INK, N4, WHITE, Canvas, Image, bbox, col, grow, mix, ramp
from npcs import NPCS

MOODS = ("neutral", "happy", "sad")


def up(m):
    """Scale2x for a pixel set."""
    out = set()
    x0, y0, x1, y1 = bbox(m)
    for y in range(y0 - 1, y1 + 2):
        for x in range(x0 - 1, x1 + 2):
            p = (x, y) in m
            a, b, c_, d = (x, y - 1) in m, (x + 1, y) in m, (x - 1, y) in m, (x, y + 1) in m
            q = [p] * 4
            if c_ == a and c_ != d and a != b:
                q[0] = a
            if a == b and a != c_ and b != d:
                q[1] = b
            if d == c_ and d != b and c_ != a:
                q[2] = c_
            if b == d and b != a and d != c_:
                q[3] = d
            for k, on in enumerate(q):
                if on:
                    out.add((2 * x + k % 2, 2 * y + k // 2))
    return out


class HiCanvas(Canvas):
    """Keeps the sprite-size canvas (for clips) and paints a double-size twin."""
    hires = True

    def __init__(self, w, h=None, mood="neutral"):
        super().__init__(w, h)
        self.hi = Canvas(2 * w)
        self.mood = mood
        self.late = []

    def part(self, m, r, sep=True, box=None, clip=None, **kw):
        m = m & clip if clip is not None else m
        if not m:
            return m
        super().part(m, r, sep, box, **kw)
        self.hi.part(up(m), r, sep, [2 * v for v in box] if box else None, **kw)
        return m

    def flat(self, m, colour, clip=None, own=None):
        m = m & clip if clip is not None else set(m)
        if not m:
            return
        super().flat(m, colour, None, own)
        self.hi.flat(up(m), colour, None, own)

    def thin(self, m, colour):
        super().thin(m, colour)
        if m:
            self.hi.thin(up(m), colour)

    def under(self, other):
        super().under(other)
        self.hi.under(other.hi)

    # -- fine features
    def eye(self, x, y, w, h, lid, fur):
        """w x h sprite pixels -> a glossy eye with a coloured glow; closed arcs when happy."""
        self.flat_lo = None
        X, Y, W, H = 2 * x, 2 * y, 2 * w, 2 * h
        left = x < 16
        if self.mood == "happy":
            mid = Y + H // 2
            arc = {0: 3, 1: 2, 2: 1, 3: 0}
            pts = set()
            for i in range(W + 2):
                e = min(i, W + 1 - i)
                yy = mid - 2 + arc.get(e, 0)
                pts |= {(X - 1 + i, yy), (X - 1 + i, yy + 1)}
            self.hi.flat(pts, lid)
            return
        cut = {(0, 0): 1, (0, 1): 1, (1, 0): 1}
        m = {(X + i, Y + j) for i in range(W) for j in range(H)
             if (min(i, W - 1 - i), min(j, H - 1 - j)) not in cut}
        self.hi.flat(m, INK)
        glow = mix(fur[2], INK, .45)
        self.hi.flat({(a, b) for a, b in m if b >= Y + H - 3 and X < a < X + W - 1}, glow)
        self.hi.flat({(X + 1 + i, Y + 1 + j) for i in (0, 1) for j in (0, 1, 2)} | {(X + 3, Y + 1), (X + 3, Y + 2)}, WHITE)
        self.hi.flat({(X + W - 2, Y + H - 3), (X + W - 3, Y + H - 3)}, mix(glow, WHITE, .6))
        if self.mood == "sad":
            # heavy lids sloping down to the outside, brows pinched up in the middle, a tear waiting
            for i in range(W):
                k = i if left else W - 1 - i        # 0 = outer edge
                n = max(0, 3 - k * 3 // W)
                self.hi.flat({(X + i, Y + j) for j in range(n)}, fur[2])
                self.hi.flat({(X + i, Y + n)}, lid)
                yy = Y - 3 + (2 - k * 4 // W)
                self.hi.flat({(X + i, yy), (X + i, yy + 1)}, lid)
            self.hi.flat({(X + (1 if left else W - 2), Y + H - 1), (X + (1 if left else W - 2), Y + H)}, "ice:2")

    def mouth(self, m, colour, fur):
        """Replace the sprite's closed mouth with a finer curve."""
        x0, y0, x1, y1 = bbox(m)
        cx, w = x0 + x1 + 1, (x1 - x0 + 1)
        Y = 2 * y0 + 1
        # erase the doubled sprite line with what lies just around it
        for q in sorted(up(m), key=lambda p: p[1]):
            up_ = (q[0], q[1] - 1)
            self.hi.px[q] = self.hi.px.get(up_, self.hi.px[q])
        pts = set()
        for i in range(-w, w):
            t = abs(i + .5) / w
            d = round((1 - t * t) * 3)
            yy = Y + (d if self.mood != "sad" else 3 - d)
            pts.add((cx + i, yy))
        self.late.append((pts, colour))


def bust(who, mood):
    cv = HiCanvas(who.size, mood=mood)
    who.cx, who.g, who.an = 16, 28, {}
    p = Pose(mouth=mood == "happy", eye="happy" if mood == "happy" else "open")
    who.front(cv, p)
    for m, k in cv.late:
        cv.hi.flat(m, k)
    who.dress(cv, "down", p)
    hx, hy = who.an["head"]
    dx, dy = getattr(who, "bust", (0, 0))
    ox, oy = 2 * hx - 24 + dx, 2 * hy - 15 + dy
    if mood == "sad":
        oy -= 1
    cv.hi.finish()
    im = Image.new("RGBA", (48, 48))
    for (x, y), v in cv.hi.px.items():
        if 0 <= x - ox < 48 and 0 <= y - oy < 48:
            im.putpixel((x - ox, y - oy), tuple(v))
    return im


def portraits():
    return {n: [bust(w, m) for m in MOODS] for n, w in NPCS.items()}
