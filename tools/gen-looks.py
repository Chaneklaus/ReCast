"""Writes src/looks_women.rs: each woman's own hairstyles and make-ups, read from all the looks the game
gives her, and for those that are not her default the option of Lucia's salon that stands for it. And
src/looks_men.rs: the same of each man's hairstyles and beards, with those of Jason's barber. Read only
from the game's own files (1.0.2.1); nothing of any other mod.

    python -I tools/gen-looks.py <styles.json> <salon.json> <barber.json> <sets.json>

styles.json: by character id, her hairstyles (`peinados`) and make-ups (`maquillajes`), each with its pieces,
the looks that have it, the option most like it (`sustituto`) and how sure that is (`confianza`).
salon.json: the hairstyles of Lucia's menus, the pieces of each make-up sold there, the style pieces that
Lucia's own outfits hold, and those of any woman's looks that the game sells too.
barber.json: the hairstyles and hair colours of Jason's menus, the pieces of each beard and beard colour
sold there, and the style pieces that Jason's own outfits hold. A beard is an item of its own, of one to
four pieces in five places, and an outfit has the pieces only.
sets.json: the style pieces of each of the two leads' own outfits, by the combinations there are (`lucia`,
`jason`), every style piece of each character's looks with its part (`piezas`), and the option most like a
beard that is the default's shape in another shade (`tono`).

An option that is doubtful (`dudosa`) is offered too: only its picture is less like, and what goes on is the
character's own. Mandy's four are those picked by hand for trial 11, in that order, and she has no other
make-up, as in trial 11 (`MANDY_ORDER`, `NO_MAKEUP`). A look of a woman's without make-up, whose default has
some, is "No Makeup" (`mirror::BARE`).
Everyone whose body is a woman's is in the table, also with nothing but her default: it tells
`settings::own_kind` what the name does not (17 marked '?' in everyone.rs). The same of the men, 77 of them
marked '?'. What of theirs is not offered is in the table too, for the log (`LEFT_OUT`).
"""
import collections
import json
import pathlib
import re
import sys

here = pathlib.Path(__file__).resolve().parent.parent
STYLES, SALON, BARBER, SETS = (json.loads(pathlib.Path(a).read_text(encoding="utf8")) for a in sys.argv[1:5])
KEYS = {m[1]: int(m[2].replace("_", ""), 16) for m in re.finditer(r'\("([a-z0-9_]+)",\s*"[^"]*",\s*(0x[0-9a-f_]+),', (here / "src/everyone.rs").read_text(encoding="utf8"))}

PLAIN = "44e21c90"
MANDY_ORDER = ["f95f2035", "1a13788b", "0c517518", "f2dd4d8d"]
NO_MAKEUP = {"mandy"}
SURE = {"exacta", "alta", "media", "dudosa", "elegido a mano (STANDS)"}
BARE = "5549e0bc"
PART = {"color": "HairColor", "cejas": "Brows", "color_cejas": "BrowsColor", "cara": "Makeup", "labial": "Lipstick", "colorete": "Blush", "sombra": "Eyeshadow", "delineador": "Eyeliner", "pestanas": "Lashes"}


def hx(piece):
    return f"0x{piece[:4]}_{piece[4:]}"


def pieces_of(entries, what=None):
    out = []
    for e in entries:
        part = PART.get(what or e["clase"])
        if part is None:
            continue
        assert e["variante"] == PLAIN, e
        if (e["pieza"], part) not in out:
            out.append((e["pieza"], part))
    return out


def every_piece(who, own):
    """`own` with what the styles leave out: a second hairstyle at once, a beard's colour without a beard."""
    missing = sorted(set(SETS["piezas"][who].items()) - set(own))
    if missing:
        print("not in the styles:", who, missing)
    return sorted(set(own) | set(missing))


def story(of):
    sets = [[tuple(p) for p in s["piezas"]] for s in SETS[of]]
    lines = [f"/// The style pieces of {of.capitalize()}'s own outfits, each combination there is of them once.", "#[rustfmt::skip]", f"pub static STORY: &[&[(u32, Part)]] = &["]
    return lines + [f"    &[{pairs(sorted(s))}]," for s in sorted(sets)] + ["];", ""]


def pairs(of):
    return ", ".join(f"({hx(p)}, Part::{part})" for p, part in of)


rows, count, stands = [], collections.Counter(), set()
for who, c in sorted(STYLES.items(), key=lambda c: KEYS[c[0]]):
    if c["sexo"] != "f":
        continue
    own, hair, makeup, bare = [], [], [], []
    for h in c["peinados"]:
        assert h["variante"] == PLAIN, (who, h)
        own.append((h["pieza"], "Hair"))
        colour = [p for g in h["colores"] for k in ("color", "cejas", "color_cejas") for p in pieces_of(g[k], k)]
        own += colour
        if h["defecto"]:
            continue
        count["hair"] += 1
        if h["confianza"] not in SURE:
            count["hair left out"] += 1
            print("left out:", who, h["pieza"], h["nombre_del_sustituto"])
            continue
        # The colours of the first look that has it.
        first = [p for k in ("color", "cejas", "color_cejas") for p in pieces_of(h["colores"][0][k], k)]
        hair.append((h["sustituto"], h["pieza"], [] if who == "mandy" else first, h["nombre_del_sustituto"]))
    for m in c["maquillajes"]:
        lashes = [p for g in m["pestanas"] for p in pieces_of(g["pestanas"], "pestanas")]
        parts = pieces_of(m["piezas"])
        own += parts + lashes
        alternative = not m["defecto"]
        count["make-up"] += alternative and who not in NO_MAKEUP
        if alternative and not m["piezas"] and who not in NO_MAKEUP:
            assert lashes and any(pieces_of(d["piezas"]) for d in c["maquillajes"] if d["defecto"]), (who, m)
            bare.append((BARE, BARE, [], pieces_of(m["pestanas"][0]["pestanas"], "pestanas"), "No Makeup"))
        elif alternative and parts and m["confianza"] in SURE and who not in NO_MAKEUP:
            assert len(parts) == len(m["piezas"]) > 0, (who, m)
            sold = SALON["maquillajes"][m["sustituto"]]
            makeup.append((m["sustituto"], sold["cara"], sold["resto"], parts + pieces_of(m["pestanas"][0]["pestanas"], "pestanas"), m["nombre_del_sustituto"]))
        elif alternative and who not in NO_MAKEUP:
            count["make-up left out"] += 1
            print("left out:", who, "make-up of look", m["looks"][0], [p["clase"] for p in m["piezas"]])
    count["without make-up"] += len(bare)
    makeup += bare
    for g in c.get("pestanas", []):
        own += pieces_of(g["pestanas"], "pestanas")
    if who == "mandy":
        assert sorted(MANDY_ORDER) == sorted(h[0] for h in hair)
        hair.sort(key=lambda h: MANDY_ORDER.index(h[0]))
    for of in ([h[0] for h in hair], [h[1] for h in hair], [m[0] for m in makeup]):
        assert len(set(of)) == len(of), (who, of)
    own = every_piece(who, own)
    assert len({p for p, _ in own}) == len(own), who
    stands |= {h[0] for h in hair}
    count["women"] += 1
    count["women with other hair"] += bool(hair)
    count["women with other make-up"] += bool(makeup)
    row = [f"    // {c['nombre']}", "    Looks {", f"        key: 0x{KEYS[who]:016x},"]
    row.append("        hair: &[" + ("" if hair else "],"))
    if hair:
        row += [f"            Hair {{ stand: {hx(s)}, own: {hx(o)}, colour: &[{pairs(k)}] }}, // {n}" for s, o, k, n in hair] + ["        ],"]
    row.append("        makeup: &[" + ("" if makeup else "],"))
    if makeup:
        row += [f"            Makeup {{ stand: {hx(s)}, face: {hx(f)}, rest: &[{', '.join(map(hx, r))}], own: &[{pairs(o)}] }}, // {re.sub('~[^~]*~', '', n)}" for s, f, r, o, n in makeup] + ["        ],"]
    row.append("        beard: &[],")
    row.append("        pieces: &[")
    row += ["            " + pairs(own[i : i + 6]) + "," for i in range(0, len(own), 6)]
    rows += row + ["        ],", "    },"]


def table(name, doc, of):
    of = sorted(of)
    lines = [f"/// {doc} Sorted.", "#[rustfmt::skip]", f"pub static {name}: [u32; {len(of)}] = ["]
    return lines + ["    " + ", ".join(map(hx, of[i : i + 10])) + "," for i in range(0, len(of), 10)] + ["];", ""]


lucias = set(SALON["lucia"] + SALON["vendidas"] + [BARE]).union(*([m["cara"], *m["resto"]] for m in SALON["maquillajes"].values()))
sold = set(SALON["peinados"]) | set(SALON["maquillajes"])
assert BARE not in sold and BARE not in SALON["lucia"]
assert not any(f"0x{p[:4]}_{p[4:]}," in line for p in sold for line in rows if "Part::" in line and "stand:" not in line), "a piece of somebody's own is sold"
kept = count["hair"] - count["hair left out"], count["make-up"] - count["make-up left out"]
text = [
    "//! Written by tools/gen-looks.py from the game's own looks of each character and Lucia's salon (1.0.2.1).",
    "//! Do not edit by hand.",
    "//!",
    f"//! {count['women']} women. Besides the default: {kept[0]} hairstyles of {count['women with other hair']} of them and {kept[1]} make-ups of",
    f"//! {count['women with other make-up']}, {count['without make-up']} of them none at all; {count['hair left out']} hairstyles and {count['make-up left out']} make-ups are left out.",
    "",
    "use crate::looks::{Hair, Looks, Makeup};",
    "use crate::style::Part;",
    "",
    *table("STANDS", "The hairstyles that stand for one of somebody's own.", stands),
    *table("SALON_HAIR", "The hairstyles of Lucia's menus, the mirror's and the salon's.", SALON["peinados"]),
    *table("LUCIAS_TOO", "The style pieces that outfits of Lucia's own hold, and those that the game sells.", lucias),
    *story("lucia"),
    "/// By key.",
    "#[rustfmt::skip]",
    f"pub static ALL: [Looks; {count['women']}] = [",
    *rows,
    "];",
    "",
]
(here / "src/looks_women.rs").write_text("\n".join(text), encoding="utf8", newline="\n")
print(dict(count))

# The men, with Jason's barber.
rows, count, stands, left = [], collections.Counter(), set(), []
KITS = {k: sorted(p[0] for p in b["piezas"]) for k, b in BARBER["barbas"].items()}
# The piece whose length the game goes by, or the item itself when none has one.
MAIN = {k: next((p[0] for p in b["piezas"] if p[2] is not None), k) for k, b in BARBER["barbas"].items()}
DEFAULT_HAIR, DEFAULT_BEARD = "6324c736", "aa57d686"
colours = sorted(p[0] for c in BARBER["colores_barba"].values() for p in c["piezas"])
sold = set(BARBER["peinados"]) | set(BARBER["colores"])
assert not set(BARBER["peinados"]) & set(SALON["peinados"]) and not set(colours) & set(BARBER["jason"])
for who, c in sorted(STYLES.items(), key=lambda c: KEYS[c[0]]):
    if c["sexo"] != "m":
        continue
    own, hair, beard, no = [], [], [], []
    for h in c["peinados"]:
        assert h["variante"] == PLAIN, (who, h)
        own.append((h["pieza"], "Hair"))
        own += [p for g in h["colores"] for p in pieces_of(g["color"], "color")]
        if h["defecto"]:
            continue
        count["hair"] += 1
        if h["confianza"] not in SURE:
            count["hair left out"] += 1
            no.append(f"hairstyle {h['pieza']} (nothing of the barber's is like it)")
            continue
        assert h["sustituto"] not in (DEFAULT_HAIR, h["pieza"]), (who, h)
        # Of two colours (two men) the game keeps the last.
        hair.append((h["sustituto"], h["pieza"], pieces_of(h["colores"][0]["color"], "color")[-1:], h["nombre_del_sustituto"]))
    for v in c["vello"]:
        assert all(p["variante"] == PLAIN for p in v["piezas"]), (who, v)
        parts = [(p["pieza"], "Beard") for p in v["piezas"]]
        shades = [[(p["pieza"], "BeardColor") for p in g["color"]] for g in v["colores"]]
        own += parts + [p for g in shades for p in g]
        if v["defecto"]:
            continue
        count["beards"] += 1
        shade = SETS["tono"].get(who, {})
        if v["looks"][0] == shade.get("look") and shade["confianza"] != "dudosa":
            v.update(confianza=shade["confianza"], sustituto=shade["sustituto"], nombre_del_sustituto=shade["nombre"])
        if v["confianza"] not in SURE:
            count["beards left out"] += 1
            looks = " ".join(map(str, v["looks"]))
            no.append(f"look {looks} without a beard (the barber has no such option)" if not parts else f"beard {' '.join(p for p, _ in parts)} (the default's shape in another shade, and the barber has none like it)")
            continue
        assert v["sustituto"] != DEFAULT_BEARD and parts, (who, v)
        beard.append((v["sustituto"], parts + (shades[0] if shades else []), v["nombre_del_sustituto"]))
    if any(not m["defecto"] for m in c["maquillajes"]):
        no.append("make-up (Jason has no menu of it)")
    for of in ([h[0] for h in hair], [h[1] for h in hair], [b[0] for b in beard]):
        assert len(set(of)) == len(of), (who, of)
    own = every_piece(who, own)
    assert len({p for p, _ in own}) == len(own), who
    assert not {p for p, part in own if part == "Hair"} & (sold | {DEFAULT_HAIR}) and KITS[DEFAULT_BEARD][0] not in dict(own), who
    stands |= {h[0] for h in hair}
    count["men"] += 1
    count["men with other hair"] += bool(hair)
    count["men with another beard"] += bool(beard)
    if no:
        left.append((KEYS[who], who, "; ".join(no)))
        print("left out:", who, "; ".join(no))
    row = [f"    // {c['nombre']}", "    Looks {", f"        key: 0x{KEYS[who]:016x},"]
    row.append("        hair: &[" + ("" if hair else "],"))
    if hair:
        row += [f"            Hair {{ stand: {hx(s)}, own: {hx(o)}, colour: &[{pairs(k)}] }}, // {n}" for s, o, k, n in hair] + ["        ],"]
    row.append("        makeup: &[],")
    row.append("        beard: &[" + ("" if beard else "],"))
    if beard:
        row += [f"            Beard {{ stand: {hx(s)}, own: &[{pairs(o)}] }}, // {n}" for s, o, n in beard] + ["        ],"]
    row.append("        pieces: &[" + ("" if own else "],"))
    if own:
        row += ["            " + pairs(own[i : i + 6]) + "," for i in range(0, len(own), 6)] + ["        ],"]
    rows += row + ["    },"]
kept = count["hair"] - count["hair left out"], count["beards"] - count["beards left out"]
text = [
    "//! Written by tools/gen-looks.py from the game's own looks of each character and Jason's barber (1.0.2.1).",
    "//! Do not edit by hand.",
    "//!",
    f"//! {count['men']} men. Besides the default: {kept[0]} hairstyles of {count['men with other hair']} of them and {kept[1]} beards of",
    f"//! {count['men with another beard']}; {count['hair left out']} hairstyles and {count['beards left out']} beards are left out (`LEFT_OUT`).",
    "",
    "use crate::looks::{Beard, Hair, Kit, Looks};",
    "use crate::style::Part;",
    "",
    *table("BARBER_HAIR", "The hairstyles of Jason's menus, the mirror's and the barber's.", BARBER["peinados"]),
    *table("BARBER_COLOR", "The hair colours of the barber's.", BARBER["colores"]),
    *table("BARBER_BEARD_COLOR", "The pieces of the barber's beard colours.", colours),
    "/// The beards of Jason's menus, by item: the pieces of each, and what its length is asked by. Sorted.",
    "#[rustfmt::skip]",
    f"pub static BARBER_BEARDS: [Kit; {len(KITS)}] = [",
    *(f"    Kit {{ item: {hx(k)}, main: {hx(MAIN[k])}, pieces: &[{', '.join(map(hx, KITS[k]))}] }}, // {BARBER['barbas'][k]['nombre']}" for k in sorted(KITS)),
    "];",
    "",
    "/// The colours of hair and beard that outfits of Jason's own hold. Sorted.",
    "#[rustfmt::skip]",
    "pub static JASONS_COLORS: &[(u32, Part)] = &[",
    *("    " + pairs([p]) + "," for p in sorted(BARBER["jason"].items()) if p[1] in ("HairColor", "BeardColor")),
    "];",
    "",
    *story("jason"),
    "/// What of each man's own is not offered, and why, for the log. By key.",
    "#[rustfmt::skip]",
    f"pub static LEFT_OUT: [(u64, &str); {len(left)}] = [",
    *(f'    (0x{k:016x}, "{why}"), // {who}' for k, who, why in left),
    "];",
    "",
    "/// By key.",
    "#[rustfmt::skip]",
    f"pub static ALL: [Looks; {count['men']}] = [",
    *rows,
    "];",
    "",
]
(here / "src/looks_men.rs").write_text("\n".join(text), encoding="utf8", newline="\n")
print(dict(count))
