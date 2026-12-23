"""Writes src/who.rs: what is known of everyone offered who is not in roster.rs: the name shown for theirs, the
texts of the game that name them, their pictures in the phone and their letters on the map.

    python -I tools/gen-who.py <names.json> <texts.pkl> <letters.json>

names.json: per character (`id`, `name`, `label`: the text of the game that is this one's name). texts.pkl: the
game's texts, {language: {hash: words}}. letters.json: per character (`id`, `letra`, `origen`, `imagen`, `hash`).
All three read from the game's own files (1.0.2.1), 2026-12-22. What cannot be told by a program was looked at
by eye: the lists below.

A text names someone when their name, as each language writes it, is a word of it in nearly all of the 13
languages: a common word ("buddy") is translated, a name is not. Texts that are spoken are left out.
"""
import json
import pathlib
import pickle
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
names, texts, letters = (pathlib.Path(p) for p in sys.argv[1:4])
RESEARCHED = set(re.findall(r'^    \("([a-z_]+)", "[^"]+", (?:0x|MANDY|VICKI)', (ROOT / "src/roster.rs").read_text("utf8"), re.M))
EN = "8410e9bb60b98d7e"
ES = ("0c8f5ad65275e37d", "cc84237a2f2ac362")
# Russian, Japanese, Korean, Chinese (Traditional, Simplified): as people::LUCIA_ELSEWHERE.
ELSE = ("8a9c24ad5a127dc9", "b02ce5b0b8c589ea", "b2e07982db85140e", "0e8470e5b16f8949", "41ae4b784153eee6")

# The text with their name's first word is of something or someone else.
NOT_THEIR_LABEL = set("""anchor_bartender bar_aviator1 bar_aviator2 bar_aviator4 bar_dancer boobie_driver buddy_krever
bush cal_brother_in_law cal_sister cellerica_cassie cellerica_jenna cellerica_lauren cellerica_megan cellerica_natalie
club_vip_guest delights_bartender delights_bouncer delights_dj dj_sj_manager dodo_steve donatello_assistant
fire_marshal homeowner hotel_bartender lucia_dad rob_car_salesman y_valet_svr""".split())
CALLED = {
    "cellerica_cassie": "Cassie", "cellerica_jenna": "Jenna", "cellerica_lauren": "Lauren", "cellerica_megan": "Megan",
    "cellerica_natalie": "Natalie", "rob_car_salesman": "Rob", "bar_aviator1": "Bar Aviator", "bar_aviator2": "Bar Aviator",
    "bar_aviator4": "Bar Aviator", "boobie_driver": "Boobie's Driver", "kd": "KD",
}
# Better known by the first name alone, whose text another of the same name was given.
LABEL_OF = {"brian": "brian_bradley", "tyrone_russo": "tyrone_havenall"}
# Named by none of the texts for certain: another of the same name, or a common word.
NOBODYS = set("""abel alicia bj buck_wilder bush cellerica_cassie cellerica_jenna cellerica_lauren cellerica_megan
cellerica_natalie chart_bachelor chart_friend brian_bradley ernesto florencio hollow_earther jimmy_speargunguy
monalisa pete_galecki rob_car_salesman shane tyrone_havenall vypertec""".split())
# Only the texts that are the name and nothing else.
ALONE = set("alex carter_abbott castro catfish doug dave herbert_watson jerry_turner jordan levi luis marco merman missy mommy percy sandy savon theo wax".split())
# Somebody else's surname or nickname beside it, or a place.
NOT_WITH = {
    "ali": "ZEIDAN", "andrew_node": "Matoya|Pender|Isabel", "arnold_rubio": "Botero|Schiffer|KELLY", "bailey": "Moore|Jessie",
    "bert": "O'Keefe", "billy": "Sanchez|Silly", "briana": "Inzoni", "chester": "Fuller", "danny": "McLean", "donnie": "Donnie Carter",
    "evelyn_andrews": "Miller", "frank": "Waffles|Malley|OCEAN|Pudney", "gabriel": "Wexler", "gil_reynolds": "Peyton",
    "hank": "Waffles|Croft|Driscoll|Wright|the Hog", "hotel_playboy": "Stevenson", "janice": "Hartless|Edwards", "jeremy": "Sim\\b",
    "kenny_brewster": "Rooster|kenny dont|Kenny's|with Kenny", "kyle": "Lewicki|McKittrick", "lance_the_dancer": "McGuire|Second and",
    "linda": "Sykes", "lori": "Scott", "mario_the_dancer": "Rugama|Mitico|Spanish|crack|whole family", "mike_jimenez": "Big|Yo, Mike|Calloway|eel",
    "noah": "Marcus", "omar_dawoud": "OMAR D|SHUT", "pilot_pete": "Daven|Moretti|Wozniak|Galecki|Pizza|Lil'",
    "ricky_miller": "SAWDUST|Ricky-Joe|ay ricky|bike was", "rita": "Herrera", "rocky_chavez": "Lil |Uncle", "tyler": "McNeil",
    "sam_billysgang": "Uncle|Lil'|Bookie|cousin", "santiago_lamora": "Lopez|Ave|9th|Restaurant", "diego_lamora": "Lopez|Ave|9th|Restaurant",
    "thiago": "Spanish",
}
ONLY_WITH = {"ricky_billysgang": "bike was|^Ricky$"}

# Their pictures in the phone, each looked at beside the character: the contact's, and their other one. Those not
# here have none that shows them (a logo, a fish, a mask, or no picture): a photo of ours is shown (`who::photo`).
PICTURES = {k: v.split() for k, v in {
    "abe_gonzales": "0d8482877bfd37c2", "andres_deleon": "8718d2e7fc0d5072", "andy": "bf9c1cdcb633fb24 2f2037b526a25368",
    "annabelle": "2e386073c6f9b83a", "benicio_banda": "e9fe854a71e544d8", "billy": "1813f0769973a9ab", "bret_vogel": "abd7c36a9ca51033",
    "brian": "52c5868145f289af", "camila_fuentes": "a9615f4639ed9484", "carter_abbott": "63174530035d8e6d",
    "cecilia_richardson": "b78e22515d304986", "cesar_navarro": "c19c356a95cfb8ec", "chester": "eeeafeaeda761883",
    "courtney": "61853668a73095b7", "danny": "0d993ce68188a297", "dardan": "be2e393482f6b86c", "donnie": "7415127fa306cc4f ba6a19a8db9c5673",
    "dook": "06687937d59c28cf", "dr_merle": "769708530353ed75", "dunk": "66aa92065c992d64", "dwnply": "307340423310cf4a e6750eb2821f6294",
    "emilio_rayos": "fc82b7a170f5ecc7", "evelyn_andrews": "a8a5d8310f5a239e", "felipe": "3ce433a1447fbadd",
    "francisco_delgado": "346b25e0545a543f", "freddie": "84a52a8c40c3fbe2", "giorgio_gallo": "5c26749d6e6e4e7f 414c3c2a59ff57ec",
    "gustavo_herrera": "4beaef3434a3ba4d", "benedict_halifax": "edef6d4dc4db917c", "jalen_wang": "835475d246c0d639 3c5dd036e185699c",
    "jimmy_de_santa": "21770c789146c629", "joey": "13e86f778f0c87f4", "judd_beavan": "b1ad48ce4ddd808e", "kai": "7e4237a6ea01b407",
    "karim": "23b6670bcc4484d0", "kenton_rees": "9e49a858bb912cd4 ac6e807f6719d1c3", "kordell_grant": "8a7ebb31a66f5013",
    "levi": "d5d146310be1155c", "linda": "6220a2d45c51a247", "liquid_wilson": "fe9fd8f3ec583b4f", "liz_jackson": "d31d0375993d94d7",
    "lorena_caminos": "8befbf9ad7fe5a5f", "lori": "9e6bc0cb62e9b4a1", "maleek_rivers": "021bb38de60fc8ba", "manuel": "6d1b0d9b66c49943",
    "marta_ruiz": "431b6166c322b9c2", "mattia": "a626b4445a9476a5", "mia": "354ddf10a4899818", "nate_bozer": "51b3dbf8d213d580 9c9cbf8b024b78e3",
    "papa_audacity": "839a85fe178905b2", "parole_officer": "c1dcdee5d65e9389", "pilot_pete": "43956d19fb2efeb9", "pooch": "99c820be187ca743",
    "raina_koleva": "c26cb441803a60e1", "randy_kozlov": "870f1a45267ea8b7", "ricky_miller": "278bfe2b39d5fd95", "rocky_chavez": "0508cf6412edd016",
    "runthagauntlet": "d4b5d5c19bc446f0", "diego_lamora": "d3e41dd551e7bfad", "santiago_lamora": "d3e41dd551e7bfad", "santino": "6a5947f1f51d2737",
    "scarlet_sun": "e29fe0c5ddee185a", "shanese": "fec0fead1223c282", "shirley_baker": "f551c36967892f89", "sparky": "1eff1a13033a39be",
    "stefanie": "ec24bcfcc1df9917", "tyrone_russo": "9c0525b916693bea", "vinny_capsik": "aae0f49672252fdd", "wade_howard": "2d4dd4a229836b61",
    "wax": "19b00f9d67d84b59", "wyman": "91ec1e01a7086cdd ad166a8f66fc77c6", "yago_jimenez": "d182b8f6821fbe9b", "yasmani_cabrera": "81c852427d946e6c",
    "yolanda": "46039a974a4d3ec1", "yvonne": "4ea0580574d39c00", "zach": "4a8e76c17338cf83",
}.items()}

first = lambda v: v[0] if isinstance(v, tuple) else v
TX = {l: {h: first(v) for h, v in t.items() if first(v)} for l, t in pickle.loads(texts.read_bytes()).items()}
SEEN = {l: {h: s for h, s in t.items() if "~sl:" not in s} for l, t in TX.items()}
LOW = {l: {h: s.lower() for h, s in t.items()} for l, t in SEEN.items()}
LATIN = [l for l in TX if l not in ELSE]


def word(lang, name):
    e = re.escape(name)
    if lang in ELSE[3:]:
        return re.compile(e)
    if lang == ELSE[1]:
        return re.compile("(?<![ァ-ヺー])" + e + "(?![ァ-ヺー])")
    if lang == ELSE[2]:
        return re.compile("(?<![가-힣])" + e)
    if lang == ELSE[0]:
        # Declined: what stays of it.
        return re.compile(r"(?<!\w)" + (re.escape(re.sub("[аяйьеоиыу]$", "", name)) if len(name) > 3 else e), re.I)
    return re.compile(r"(?<!\w)" + e + r"(?=\W|s\b|$)", re.I)


cache = {}


def hits(lang, name):
    if (lang, name) not in cache:
        r, low = word(lang, name), name.lower()
        near = LOW[lang].items() if lang != ELSE[0] else ((h, low) for h in LOW[lang])
        cache[lang, name] = {h for h, s in near if low in s and r.search(SEEN[lang][h])}
    return cache[lang, name]


def joaat(s):
    h = 0
    for c in s.encode():
        h = (h + c) * 1025 & 0xFFFFFFFF
        h ^= h >> 6
    h = h * 9 & 0xFFFFFFFF
    h ^= h >> 11
    return h * 32769 & 0xFFFFFFFF


def plain(s):
    s = re.sub(r"\s*[(（].*?[)）]", "", re.sub("~[^~]*~", "", s))
    return s.replace("\xa0", " ").strip()


def english(who, name):
    """The texts that name them, by their English words: the name by itself, not beside another's surname."""
    if who in NOBODYS:
        return set()
    r = re.compile(r"(?<!\w)" + re.escape(name) + r"(?=\W|$)", re.I)
    out = {h for h, s in SEEN[EN].items() if name.lower() in LOW[EN][h] and r.search(s)}
    if who in ALONE:
        out = {h for h in out if plain(SEEN[EN][h]).lower() == name.lower()}
    if NOT_WITH.get(who):
        out = {h for h in out if not re.search(NOT_WITH[who], plain(SEEN[EN][h]), re.I)}
    if who in ONLY_WITH:
        out = {h for h in out if re.search(ONLY_WITH[who], plain(SEEN[EN][h]))}
    return out


rows, shown = [], {c["id"]: c for c in json.loads(letters.read_text("utf8"))["personajes"]}
everyone = json.loads(names.read_text("utf8"))
labels = {c["id"]: c["label"] for c in everyone}
for c in everyone:
    who = c["id"]
    if who in RESEARCHED:
        continue
    name = CALLED.get(who) or re.sub(r" (#\d|\(.*\))$", "", c["name"])
    form = {l: name for l in TX}
    label = None if who in NOT_THEIR_LABEL or not c["label"] else int(labels[LABEL_OF.get(who, who)], 16)
    if label is not None:
        if who not in CALLED:
            name = plain(TX[EN][label])
        form = {l: plain(TX[l].get(label, name)) for l in TX}
        form[EN] = name
    if who == "vanessa":
        form[ELSE[0]], form[ELSE[1]] = "Ванесса", "ヴァネッサ"
    if who == "mommy":
        form[ELSE[1]] = "マミー"
    count = {}
    for l in TX if label is not None else LATIN:
        for h in hits(l, form[l]):
            count[h] = count.get(h, 0) + 1
    least = 11 if label is not None else 8
    named = sorted(h for h in english(who, name) if count.get(h, 0) >= least)
    letter = shown[who]
    if letter["origen"].startswith("juego"):
        kind = f'Letter::Game("{pathlib.Path(letter["ambiente"]).stem.split("_", 1)[1].lower()}")'
    else:
        # Till ours is in, another's with the very same letters, if the game has one.
        same = joaat(letter["mientras"]) if letter.get("mientras_letra") == letter["letra"] else 0
        kind = f'Letter::Own("{pathlib.Path(letter["imagen"]).stem.split("_", 1)[1].lower()}", {same and f"0x{same >> 16:04x}_{same & 0xffff:04x}"})'
    rows.append((who, name, form[ES[1]], [form[l] for l in ELSE], PICTURES.pop(who, []), kind, named))
assert not PICTURES, PICTURES

q = lambda s: '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'
h64 = lambda s: "0x" + "_".join(s[i : i + 4] for i in range(0, 16, 4))
out = ['''//! What is known of everyone offered who is not in `roster.rs`: the name shown for theirs, the texts of the
//! game that name them, their pictures in the phone and their letters on the map. Written by tools/gen-who.py
//! from the game's own files (1.0.2.1), read 2026-12-22; what was told by eye is listed there.

/// Their letters on the map, by the name of our pictures of them in the game's lettering (`recast_ambient_<name>`,
/// `recast_overlay_<name>`). A mission's is the game's own picture (`letters::LETTERS`), or ours too
/// (`recast_mission_<name>`), and till that one is in, another's of the game with the very same letters (0: it has none).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Letter {
    Game(&'static str),
    Own(&'static str, u32),
}

pub struct Who {
    pub id: &'static str,
    /// Their name, as the game's own text of it has it, else as the menu shows it.
    pub name: &'static str,
    pub spanish: &'static str,
    /// For each of `people::LUCIA_ELSEWHERE`.
    pub elsewhere: [&'static str; 5],
    /// Their contact's picture, and their other one (0: none that shows them).
    pub pictures: [u64; 2],
    pub letter: Letter,
    /// The texts that name them for certain.
    pub named: &'static [u32],
}

pub fn of(id: &str) -> Option<&'static Who> {
    ALL.iter().find(|w| w.id == id)
}

impl Who {
    /// Their name in the language Lucia's is in.
    pub fn called(&self, lucia: &str) -> &'static str {
        match crate::people::LUCIA_ELSEWHERE.iter().position(|l| *l == lucia) {
            Some(i) => self.elsewhere[i],
            None => if lucia == "Lucía" { self.spanish } else { self.name },
        }
    }
}

#[rustfmt::skip]
pub const ALL: &[Who] = &[''']
for who, name, spanish, elsewhere, pictures, letter, named in rows:
    p = [h64(k) for k in pictures] + ["0"] * (2 - len(pictures))
    out.append(f"    Who {{ id: {q(who)}, name: {q(name)}, spanish: {q(spanish)}, elsewhere: [{', '.join(map(q, elsewhere))}], pictures: [{', '.join(p)}], letter: {letter}, named: &[")
    for i in range(0, len(named), 12):
        out.append("        " + ", ".join(f"0x{h >> 16:04x}_{h & 0xffff:04x}" for h in named[i : i + 12]) + ",")
    out.append("    ] },")
out.append("];")
(ROOT / "src/who.rs").write_text("\n".join(out) + "\n", "utf8", newline="\n")
print(len(rows), "written;", sum(bool(r[6]) for r in rows), "named in texts,", sum(len(r[6]) for r in rows), "texts;", sum(bool(r[4]) for r in rows), "with a picture of the game;", sum("Own" in r[5] for r in rows), "with letters of ours")
