"""Writes src/body_parts.rs: every piece of the game's catalogue that is a body (a skin tone, a body
part, or one of the body pieces made in every skin tone), but none of Lucia's own kit. Read only from
the game's own files (1.0.2.1); nothing of any other mod.

    python -I tools/gen-body-parts.py <catalogue.xml> <lucia.xml>

catalogue.xml: the PSO of packs.rpf/packs/base/data/character_kits_streamed.zmt as XML (19,828
pieces). lucia.xml: the PSO of player_story000_00 of the same archive, as XML (Lucia's kit, 1,291
pieces).

How a body is told: every piece of the catalogue has a list of tags, and its first tag (key 2d497cdb)
says what kind of piece it is: clothing (3aa5d196), make-up and tattoos ("cosmetic"), brows (4a735af1),
hair and eyes (d0e32028), skin details (4ed5bf9d), and the body: "skintone", "bodypart", and a3c85cbf,
the body pieces of the story's characters, each one made in every skin tone (21, 11 or 6 of a slot).
A child piece without tags has its parent's.
"""
import pathlib
import sys
import xml.etree.ElementTree as E

here = pathlib.Path(__file__).resolve().parent.parent
CATALOGUE, LUCIA = (pathlib.Path(a) for a in sys.argv[1:3])


def jo(s: str) -> int:
    q = 0
    for c in s.lower().encode():
        q = (q + c) & 0xFFFFFFFF
        q = (q + (q << 10)) & 0xFFFFFFFF
        q ^= q >> 6
    q = (q + (q << 3)) & 0xFFFFFFFF
    q ^= q >> 11
    return (q + (q << 15)) & 0xFFFFFFFF


KIND = 0x2D497CDB
BODY = {jo("skintone"), jo("bodypart"), 0xA3C85CBF}


def val(t):
    t = (t or "").strip()
    return int(t, 16) if t.startswith("0x") else t


def pieces(path):
    """id -> (parent, kind or None)."""
    out = {}
    for it in E.parse(path).getroot().iter("Item"):
        if it.get("type") != "_0xF795E8BA":
            continue
        c = {x.tag: x for x in it}
        kind = None
        for pr in c.get("_0x12F85293", []):
            k, vs = pr.find("_0x6098A50E"), pr.find("_0x063FA3F2")
            if k is not None and val(k.text) == KIND and vs is not None and len(vs):
                kind = val(vs[0].text)
        out[val(c["_0x65121749"].text)] = (val(c["_0x080EEC39"].text), kind)
    return out


ALL = pieces(CATALOGUE)
LUCIAS = set(pieces(LUCIA))
assert len(ALL) > 19000 and len(LUCIAS) > 1000, (len(ALL), len(LUCIAS))


def kind_of(i):
    for _ in range(6):
        x = ALL.get(i)
        if x is None:
            return None
        if x[1] is not None:
            return x[1]
        if not x[0] or x[0] == i:
            return None
        i = x[0]
    return None


body = sorted(i for i in ALL if kind_of(i) in BODY and i not in LUCIAS)
rows = []
for n in range(0, len(body), 8):
    rows.append("    " + " ".join(f"0x{c >> 16:04x}_{c & 0xFFFF:04x}," for c in body[n:n + 8]))
text = f"""//! Written by tools/gen-body-parts.py from the game's own catalogue (character_kits_streamed,
//! 1.0.2.1): the {len(body)} pieces that are a body (a skin tone, a body part, the body pieces made
//! in every skin tone) and none of Lucia's own kit. Do not edit by hand.

/// Sorted.
#[rustfmt::skip]
pub static BODY: [u32; {len(body)}] = [
{chr(10).join(rows)}
];

/// Whether a piece is someone's body, and not Lucia's.
pub fn anyones(piece: u32) -> bool {{
    BODY.binary_search(&piece).is_ok()
}}
"""
(here / "src" / "body_parts.rs").write_text(text, encoding="utf-8", newline="\n")
print(f"{len(body)} pieces of a body, of {len(ALL)}; Lucia's kit: {len(LUCIAS)}")
