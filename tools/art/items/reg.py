"""Shared registry and helpers for the item icons."""
from px import Px

I = {}  # item id -> Px (16x16)


def put(key, p):
    assert key not in I, key
    I[key] = p
    return p


def S(rows, ramps="wood", mirror=0, bevel=True, only=None, centre=True, line=True, size=16):
    """Flat string -> centred, rim-lit, outlined icon."""
    p = Px(size, size).s(rows, ramps, 0, 0, mirror)
    if centre:
        p.centre()
    if bevel:
        p.bevel(only)
    return p.outline() if line else p


def it(key, rows, ramps="wood", mirror=0, **k):
    return put(key, S(rows, ramps, mirror, **k))


def fin(key, p):
    return put(key, p.outline())


def leaf(p, x, y, dx, dy, ramp="grass", t=2):
    """A small two-tone leaf from (x, y) in direction (dx, dy)."""
    for i in range(4):
        p.dot(x + dx * i, y + dy * i, ramp, t)
        if 0 < i < 3:
            p.dot(x + dx * i, y + dy * i - 1, ramp, t + 1)
    return p
