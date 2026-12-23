"""Writes src/others.rs: of each character offered, the pieces of their person and their own clothes that are in
neither lead's kit, by the game's own catalogue (1.0.2.1). By them an outfit of a save made as that character is
told once the character is not picked any more and their looks cannot be read.

    python -I tools/gen-others.py <base.pkl>

base.pkl: the outfits of packs.rpf (its 55_* files), read with the PSO reader: (pieces: id -> parent, slot...;
kits by model key: ids and looks; ...). A piece's slot is its own or its parent's, and is clothing by the lists
of src/slots.rs, as in the game. Left out: what is of a slot of dirt, make-up that has run or exercise, and what the salon
and the mirror give (src/style.rs), which a lead can have too.
"""
import pathlib
import pickle
import re
import sys

SRC = pathlib.Path(__file__).resolve().parent.parent / "src"
A, K, _ = pickle.load(open(sys.argv[1], "rb"))


def jo(s):
    q = 0
    for c in s.lower().encode():
        q = (q + c) & 0xFFFFFFFF
        q = (q + (q << 10)) & 0xFFFFFFFF
        q ^= q >> 6
    q = (q + (q << 3)) & 0xFFFFFFFF
    q ^= q >> 11
    return "%08x" % ((q + (q << 15)) & 0xFFFFFFFF)


def text(name):
    return (SRC / name).read_text(encoding="utf8").split("mod tests {")[0]


def numbers(s, name):
    i = s.index(name)
    a = s.index("= [", i)
    return {x.replace("_", "") for x in re.findall(r"0x([0-9a-f_]+)", s[a : s.index("];", a)])}


slots, states = text("slots.rs"), text("states.rs")
CLOTHES, EITHER = numbers(slots, "const CLOTHES:"), numbers(slots, "const EITHER:")
HAIR = "864b03ae"
STATE = numbers(states, "const STATE_SLOTS:") | {"1e047664"}
STYLE = {x.replace("_", "").lower() for x in re.findall(r"0x([0-9a-fA-F]{4}_?[0-9a-fA-F]{4})\b", text("style.rs"))}
assert (len(CLOTHES), len(EITHER), len(STATE)) == (98, 2, 6) and len(STYLE) > 200, (len(CLOTHES), len(EITHER), len(STATE), len(STYLE))


def slot(i):
    seen = []
    while i in A and i not in seen and len(seen) < 6:
        s = A[i]["slot"]
        if s not in ("00000000", "0"):
            return s if re.fullmatch("[0-9a-f]{8}", s) else jo(s)
        seen.append(i)
        i = A[i]["par"]


LOOKS = {}
for v in K.values():
    for i, _, p in v["looks"]:
        LOOKS.setdefault(i, p)


def pieces(look, deep=0):
    out = []
    for p, _ in look:
        if p in LOOKS and p not in A:
            out += pieces(LOOKS[p], deep + 1) if deep < 8 else []
        else:
            out.append(p)
    return out


LEADS = ["6b13b6b43f959856", "fbf1dae41545b75d"]
leads = {p for k in LEADS for p in K[k]["ids"]} | {p for k in LEADS for l in K[k]["looks"] for p in pieces(l[2])}
offered = re.findall(r'^    \("(\w+)", "[^\n]*?", 0x([0-9a-f_]+), b\'.\'\),', text("everyone.rs"), re.M)
out_of = set(re.findall(r'^    \("(\w+)", "', text("roster.rs").split("EXCLUDED: ")[1].split("];")[0], re.M))
assert len(out_of) == 5, out_of
rows, tell = [], []
for id_, key in offered:
    k = key.replace("_", "")
    if id_ in out_of:
        continue
    person, clothes = set(), set()
    for look in K[k]["looks"]:
        for p in pieces(look[2]):
            s = slot(p)
            if p in leads or p in STYLE or s in STATE or s is None:
                continue
            (clothes if s in CLOTHES or s in EITHER and s != HAIR else person).add(p)
    whole = [x for x in (set(pieces(l[2])) for l in K[k]["looks"]) if len(x) >= 15] or [max((set(pieces(l[2])) for l in K[k]["looks"]), key=len)]
    tell.append((min(len(x & person) for x in whole), id_))
    rows.append((id_, k, sorted(person), sorted(clothes)))
rows.sort(key=lambda r: r[1])


def block(v):
    n = ["0x%s_%s" % (x[:4], x[4:]) for x in v]
    return "&[" + ", ".join(n) + "]"


head = '''//! Written by tools/gen-others.py from the game's own catalogue (1.0.2.1). Do not edit by hand.
//! Of each character offered, what their looks have that is in neither lead's kit: the pieces of their person and
//! their own clothes.

pub struct Other {
    pub id: &'static str,
    pub key: u64,
    /// Both sorted.
    pub person: &'static [u32],
    pub clothes: &'static [u32],
}

/// By key.
#[rustfmt::skip]
pub static ALL: [Other; %d] = [
''' % len(rows)
body = "".join(
    '    Other { id: "%s", key: 0x%s, person: %s, clothes: %s },\n' % (i, "_".join(k[j : j + 4] for j in range(0, 16, 4)), block(p), block(c)) for i, k, p, c in rows
)
tail = '''];

/// How many pieces of a person tell whose it is (in no look of theirs fewer).
const TELLS: usize = 4;

/// Whose person is in an outfit of a lead's: who has the most of it there, `picked` first.
pub fn whose(pieces: &[(u32, u32)], picked: u64) -> Option<&'static Other> {
    let held = |o: &Other| pieces.iter().filter(|p| o.person.binary_search(&p.0).is_ok()).count();
    ALL.iter().map(|o| (held(o), o.key == picked, o)).filter(|h| h.0 >= TELLS).max_by_key(|h| (h.0, h.1)).map(|h| h.2)
}

/// Whether a piece is of the person of any of them.
pub fn a_persons(piece: u32) -> bool {
    ALL.iter().any(|o| o.person.binary_search(&piece).is_ok())
}

impl Other {
    /// Whether what is worn in an outfit is their own: three or more of its garments, or a third of them.
    pub fn attire(&self, garments: &[u32]) -> bool {
        let own = garments.iter().filter(|g| self.clothes.binary_search(g).is_ok()).count();
        own >= 3 || own > 0 && own * 3 >= garments.len()
    }
}
'''
(SRC / "others.rs").write_text(head + body + tail, encoding="utf8", newline="\n")
tell.sort()
print(len(rows), "characters,", sum(len(r[2]) for r in rows), "+", sum(len(r[3]) for r in rows), "pieces; fewest of a person:", tell[:8])
print("no clothes of their own:", [r[0] for r in rows if not r[3]])
