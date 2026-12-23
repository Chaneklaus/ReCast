"""Writes the CHARACTERS block of mandys-relove.luau from the mod's list of offered characters.

    python -I gen-characters.py <characters.tsv> [pictures.tsv]

characters.tsv: tab-separated, header `id name kind researched` (kind f / m / ?; researched: lucia
or jason, the lead whose place the mod knows the character's name, picture and letter for, or no), as written next to each build. Only the block between the BEGIN and END lines changes.
"""
import csv
import pathlib
import re
import sys

here = pathlib.Path(__file__).resolve().parent
menu = here / "mandys-relove.luau"


def lua(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


rows = list(csv.DictReader(open(sys.argv[1], encoding="utf-8", newline=""), delimiter="\t"))
# Never those the mod does not offer (roster.rs).
roster = (pathlib.Path(__file__).resolve().parent.parent / "src/roster.rs").read_text(encoding="utf-8")
excluded = set(re.findall(r'^    \("([a-z0-9_]+)",', roster.split("pub const EXCLUDED", 1)[1].split("];", 1)[0], re.M))
rows = [r for r in rows if r["id"] not in excluded]
ids = [r["id"] for r in rows]
assert len(ids) == len(set(ids)), "two characters with the same id"
assert all(r["kind"] in ("f", "m", "?") for r in rows)
rows.sort(key=lambda r: (r["name"].lower(), r["id"]))
lines = [
    f'    {{ id = {lua(r["id"])}, name = {lua(r["name"])}, kind = {lua(r["kind"])}, '
    f'lead = {lua(r["researched"].strip() if r["researched"].strip() in ("lucia", "jason") else "")} }},'
    for r in rows
]
text = menu.read_text(encoding="utf-8")
block = re.compile(r"(-- BEGIN CHARACTERS[^\n]*\nlocal CHARACTERS: \{ any \} = \{\n)(.*?)(\}\n-- END CHARACTERS)", re.S)
assert block.search(text), "the CHARACTERS block was not found"
text = block.sub(lambda m: m.group(1) + "\n".join(lines) + "\n" + m.group(3), text, count=1)
# The game's own pictures, by id (pictures.tsv: id set texture w h ...): only of characters offered.
if len(sys.argv) > 2:
    known = set(ids)
    pics = [r for r in csv.DictReader(open(sys.argv[2], encoding="utf-8", newline=""), delimiter="\t") if r["id"] in known]
    assert all(re.fullmatch(r"0x[0-9A-Fa-f]{16}", r["set"]) and int(r["w"]) > 0 and int(r["h"]) > 0 for r in pics)
    pics.sort(key=lambda r: r["id"])
    plines = [f'    [{lua(r["id"])}] = {{ set = {lua(r["set"])}, texture = {lua(r["texture"])}, w = {int(r["w"])}, h = {int(r["h"])} }},' for r in pics]
    pblock = re.compile(r"(-- BEGIN PICTURES[^\n]*\nlocal PICTURES: \{ \[string\]: any \} = \{\n)(.*?)(\}\n-- END PICTURES)", re.S)
    assert pblock.search(text), "the PICTURES block was not found"
    text = pblock.sub(lambda m: m.group(1) + "".join(l + "\n" for l in plines) + m.group(3), text, count=1)
    print(f"{len(plines)} pictures written")
menu.write_text(text, encoding="utf-8", newline="\n")
print(f"{len(rows)} characters written: {sum(r['kind'] == 'f' for r in rows)} women, "
      f"{sum(r['kind'] == 'm' for r in rows)} men, {sum(r['kind'] == '?' for r in rows)} not told; "
      f"{sum(r['researched'].strip() in ('lucia', 'jason') for r in rows)} researched")
