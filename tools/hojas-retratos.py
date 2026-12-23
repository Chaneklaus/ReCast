"""ReCast, development tool: packs the portraits into a few big sheets.

The game closed on loading a save after the menu had given portraits back
(vise.gameui.picture_release), so the menu never gives any back. VISE has few picture
slots, so the portraits go in SHEETS of 2048 x 2048 (5 x 3 cells of 400 x 600, sharp: the game draws the menu at 3840 x 2160; VISE takes no bigger picture): 21
sheets hold all of them, and the menu loads each sheet once and draws one cell of it.

    python -I hojas-retratos.py

Reads  recast/menu/recast-retratos/<id>.jpg (400 x 600, the single portraits)
Writes recast/menu/recast-retratos/hoja-<n>.jpg and the index between the
       PORTRAIT_SHEETS markers of recast/menu/mandys-relove.luau.
"""

import pathlib
import site
import sys

sys.path.append(site.getusersitepackages())
from PIL import Image  # noqa: E402

HERE = pathlib.Path(__file__).resolve().parent.parent
SRC = HERE / "menu" / "recast-retratos"
MENU = HERE / "menu" / "mandys-relove.luau"
CELL_W, CELL_H = 400, 600
GAP = 2  # between cells, so a cell never shows its neighbour's edge
COLS, ROWS = 5, 3
SIDE = 2048  # VISE refuses pictures over 2048 a side (invalid_arg)
BEGIN = "-- PORTRAIT_SHEETS BEGIN (written by tools/hojas-retratos.py)"
END = "-- PORTRAIT_SHEETS END"


def main() -> None:
    ids = sorted(p.stem for p in SRC.glob("*.jpg") if not p.stem.startswith("hoja-"))
    per = COLS * ROWS
    entries = []
    sheets = (len(ids) + per - 1) // per
    for n in range(sheets):
        sheet = Image.new("RGB", (SIDE, SIDE), (40, 24, 52))
        for k, cid in enumerate(ids[n * per:(n + 1) * per]):
            col, row = k % COLS, k // COLS
            x, y = col * (CELL_W + GAP), row * (CELL_H + GAP)
            im = Image.open(SRC / f"{cid}.jpg").convert("RGB").resize((CELL_W, CELL_H), Image.LANCZOS)
            sheet.paste(im, (x, y))
            entries.append(f"{cid}={n + 1},{x},{y}")
        out = SRC / f"hoja-{n + 1}.jpg"
        sheet.save(out, quality=92, optimize=True)
        print(out.name, out.stat().st_size // 1024, "KB")
    text = MENU.read_text(encoding="utf-8")
    a, b = text.index(BEGIN), text.index(END)
    block = (
        f"{BEGIN}\n"
        f"local SHEET_SIDE, CELL_W, CELL_H = {SIDE}, {CELL_W}, {CELL_H}\n"
        f"local SHEET_COUNT = {sheets}\n"
        f"local SHEET_INDEX = \"{';'.join(entries)}\"\n"
    )
    MENU.write_text(text[:a] + block + text[b:], encoding="utf-8", newline="\n")
    print(len(entries), "portraits in", sheets, "sheets; index written to the menu")


if __name__ == "__main__":
    main()
