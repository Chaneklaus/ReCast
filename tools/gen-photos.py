"""Makes the phone photos of those the game has no picture of (`who.rs`, `pictures: [0, 0]`): the head and shoulders
of each in a round picture of 128 x 128, cut out of our captures of the characters, in menu/recast-retratos/fotos.

    python -I tools/gen-photos.py <folder of captures> <letters> [from] [to]

photos.tsv has where each one's face is in the capture (centre and half the side cut out). Who has no capture (the
game never made his model there) gets his letters, from the folder of letters. VISE makes its textures without the
mark that the colours are not linear and the game's screens take them as such: seen as they are, they would come
out pale. So the colours are saved linear, what is lost by it spread over the neighbours (as the hair picture's).
"""
import pathlib
import sys

import numpy as np
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "menu/recast-retratos/fotos"
SIDE, BACK = 128, (58, 44, 78)


def lighter(im):
    """Many stood in the shade: the middle of the picture, where the face is, is brought up to be seen that small."""
    a = np.asarray(im).astype(float) / 255
    mid = float(np.dot(a[24:104, 24:104], (0.3, 0.59, 0.11)).mean())
    return Image.fromarray((a ** min(1.0, max(0.6, np.log(0.42) / np.log(mid))) * 255 + 0.5).astype(np.uint8), "RGB")


def linear(im):
    a = np.asarray(im.convert("RGB")).astype(float) / 255
    lin = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4) * 255
    out = np.zeros((SIDE, SIDE, 3), np.uint8)
    for c in range(3):
        rows = [r + [0.0] for r in lin[..., c].tolist()] + [[0.0] * (SIDE + 1)]
        for y in range(SIDE):
            row, below = rows[y], rows[y + 1]
            for x in range(SIDE):
                v = row[x]
                n = min(255, max(0, int(v + 0.5)))
                out[y, x, c] = n
                e = v - n
                row[x + 1] += e * 7 / 16
                if x:
                    below[x - 1] += e * 3 / 16
                below[x] += e * 5 / 16
                below[x + 1] += e / 16
    return Image.fromarray(out, "RGB")


def main():
    captures, letters = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    rows = [l.split("\t") for l in (ROOT / "tools/photos.tsv").read_text("utf8").splitlines()[1:]]
    OUT.mkdir(parents=True, exist_ok=True)
    mask = Image.new("L", (SIDE * 4, SIDE * 4))
    ImageDraw.Draw(mask).ellipse((4, 4, SIDE * 4 - 5, SIDE * 4 - 5), fill=255)
    mask = mask.resize((SIDE, SIDE), Image.LANCZOS)
    for who, x, y, half in rows[int(sys.argv[3]) if len(sys.argv) > 3 else 0 : int(sys.argv[4]) if len(sys.argv) > 4 else None]:
        if half == "0":
            im = Image.new("RGB", (SIDE, SIDE), BACK)
            mark = Image.open(letters / f"mission_{x}.png").convert("RGBA").resize((SIDE, SIDE), Image.LANCZOS)
            im.paste(mark, (0, 0), mark)
        else:
            x, y, r = float(x), float(y), float(half)
            im = Image.open(captures / f"{who}.png").convert("RGB").crop((int(x - r), int(y - r), int(x + r), int(y + r))).resize((SIDE, SIDE), Image.LANCZOS)
            im = lighter(im)
        im = linear(im)
        im.putalpha(mask)
        im.save(OUT / f"{who}.png", optimize=True)
    print(len(rows))


main()
