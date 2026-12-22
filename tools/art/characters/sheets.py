"""Contact sheets for eyeballing: python3 sheets.py"""
from PIL import Image
from palette import c


def contact(ims, cols, scale=4, pad=2, bg=("grass", 2)):
    w = max(i.width for i in ims)
    h = max(i.height for i in ims)
    n = (len(ims) + cols - 1) // cols
    out = Image.new("RGBA", ((w + pad) * cols, (h + pad) * n), c(*bg))
    for k, im in enumerate(ims):
        x, y = k % cols * (w + pad) + (w - im.width) // 2, k // cols * (h + pad) + h - im.height
        out.alpha_composite(im, (x, y))
    return out.resize((out.width * scale, out.height * scale), 0)
