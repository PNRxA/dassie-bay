"""Contact sheet of object functions for review: python3 sheet.py out.png id id ..."""
import sys
from PIL import Image
from lib import Cv
from sizes import OBJ, SEASONS


def frames(ids, seasons=False):
    import importlib
    D = {}
    for m in ("nature", "buildings", "fixtures", "interior", "together", "garden", "understory"):
        try:
            D.update(importlib.import_module(m).D)
        except ModuleNotFoundError as e:
            if e.name != m:
                raise
    out = []
    for i in ids:
        fl = OBJ[i]["flags"]
        for s in (SEASONS if seasons and "S" in fl else ["summer"]):
            for d in ((False, True) if "D" in fl and (s == "summer") else (False,)):
                f = D[i](s, d)
                f = f if isinstance(f, list) else [f]
                assert (f[0].w, f[0].h) == OBJ[i]["size"], (i, f[0].w, f[0].h)
                out += [q.img() for q in (f if len(ids) < 4 else f[:1])]
    return out


def contact(ims, path, scale=4, width=1500, bg=(140, 190, 105)):
    x = y = row = 0
    pos = []
    for i in ims:
        w, h = i.width * scale + 8, i.height * scale + 8
        if x + w > width:
            x, y, row = 0, y + row, 0
        pos.append((x, y, h)); x += w; row = max(row, h)
    o = Image.new("RGB", (width, y + row), bg)
    for i, (px, py, h) in zip(ims, pos):
        q = i.resize((i.width * scale, i.height * scale), 0)
        o.paste(q, (px, py), q)
    o.save(path)


if __name__ == "__main__":
    a = sys.argv[2:]
    sc = 4
    if a[0].isdigit():
        sc = int(a.pop(0))
    se = "-s" in a
    contact(frames([i for i in a if i != "-s"], se), sys.argv[1], sc)
