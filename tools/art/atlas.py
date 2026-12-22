"""Shelf-packs named PIL images into game/assets/atlas/<name>.png + .json."""
import json
import pathlib
from PIL import Image

OUT = pathlib.Path(__file__).resolve().parents[2] / "game" / "assets" / "atlas"


class AtlasBuilder:
    def __init__(self, name, width=512):
        self.name, self.width, self.items = name, width, {}

    def add(self, key, frames, ox=0, oy=0, fps=0):
        """frames: one image or a list of equal-size images. (ox, oy): pixel placed on the anchor."""
        frames = frames if isinstance(frames, list) else [frames]
        assert key not in self.items, f"duplicate {key}"
        assert all(f.size == frames[0].size for f in frames), key
        self.items[key] = (frames, ox, oy, fps)

    def save(self):
        x = y = shelf = 0
        placed, meta = [], {}
        for key, (fr, ox, oy, fps) in sorted(self.items.items(), key=lambda kv: (-kv[1][0][0].height, kv[0])):
            w, h = fr[0].size
            assert w * len(fr) <= self.width, f"{key} strip too wide"
            if x + w * len(fr) > self.width:
                x, y, shelf = 0, y + shelf + 1, 0
            for i, f in enumerate(fr):
                placed.append((f, x + i * w, y))
            meta[key] = dict(x=x, y=y, w=w, h=h, n=len(fr), fps=fps, ox=ox, oy=oy)
            x += w * len(fr) + 1
            shelf = max(shelf, h)
        sheet = Image.new("RGBA", (self.width, y + shelf))
        for f, px, py in placed:
            sheet.paste(f.convert("RGBA"), (px, py))
        OUT.mkdir(parents=True, exist_ok=True)
        sheet.save(OUT / f"{self.name}.png", optimize=True)
        (OUT / f"{self.name}.json").write_text(json.dumps({"frames": dict(sorted(meta.items()))}, indent=0))
