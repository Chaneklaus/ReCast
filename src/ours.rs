//! Pictures of ours in the game: the letters on the map, in the forms the game has none of for who is played, and the
//! phone photos of those it has no picture of (`who.rs`). The files are the menu's (`recast-retratos/letras` and `fotos`): VISE
//! makes a picture of the game of each (`vise.gameui.picture_load`) as the menu's script asks, by what it reads
//! here, in the mod's page of memory (`tile.rs`): which ones are wanted for who plays the two leads now. Each is
//! loaded once, and given back when it is not wanted any more, when the script stops and, as every picture of the
//! menu's, when a save starts to load (the game closed with one of VISE's in its store then), a few frames after.
//!
//! VISE had few places for the pictures of all the scripts together (16, and 64 from its 0.9.5 on): the first eight are the letter of a
//! mission, of the lead where they are and of the corner, and the photo for each lead; the letters first. With the 64, also
//! the letters of the two together (`pair`), which are not files but drawn here, and so are the face of each lead, for where the
//! game shows who can be played, and the two faces in one picture, for the card of what both can do. The photo is shown where the phone draws the lead's own
//! picture (game+0x4037a10, where VISE changes it: `picture_bind`); once given back, VISE leaves that place to the
//! game's (read in VISE 0.4.0's own code, 2026-12-22), so nothing of it stays with another character.
//!
//! Nothing here writes to the game. Whether a picture is in, is read in its own store, where the map looks for
//! its dictionaries too.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};

use crate::pair::Drawn;
use crate::who::{self, Letter};
use crate::{called, mem, pair, settings, tile, wears::say};

/// The game's store of pictures, by their 64-bit hash, and what its first field points at. As the game's own
/// routines go through it (game+0x1a2fed0, game+0x3b530); worked so in ReLove's 1.3.1 test o.
const STORE: usize = 0xab4_2e88;
const STORE_KIND: usize = 0x61c_f7c0;

/// In the mod's page: how many entries, and the entries: what it is asked with (0: nothing; another number with
/// every change), how many of the game's pictures it is shown for, where in the page it is drawn (0: it is a file), those (three at most), the file, the name.
pub const AT: usize = tile::PAGE + 0x1000;
const ENTRY: usize = 0xf0;
/// Those for the few places, and all.
const FEW: usize = 4 * settings::LEADS;
const MOST: usize = FEW + pair::FORMS.len() + settings::LEADS + 1;
/// Where the ones drawn are, one after the other.
const DRAWN: usize = tile::PAGE + 0x4000;
/// `task_partner`: both leads on the card of a mission.
const BOTH_FACES: u64 = 0xd10c_55be_063c_c47e;
const FILE: usize = 0x20;
const NAME: usize = 0x88;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The forms of a letter, one for each marker of a lead (`letters::MARKERS`), as the files have them: white for a
/// mission, with a black edge where the lead is, and small for the corner of another icon.
pub const FORMS: [&str; 3] = ["mission", "ambient", "overlay"];
/// The letters of ours for each lead's markers, by their key in the store (0: none).
static LETTERS: [[AtomicU64; FORMS.len()]; settings::LEADS] = [const { [const { AtomicU64::new(0) }; FORMS.len()] }; settings::LEADS];
/// Those of the two leads together, by `pair::FORMS`, and the faces.
static PAIRS: [AtomicU64; pair::FORMS.len()] = [const { AtomicU64::new(0) }; pair::FORMS.len()];
static FACES: [AtomicU64; settings::LEADS] = [const { AtomicU64::new(0) }; settings::LEADS];
static TOLD: Mutex<Vec<Asked>> = Mutex::new(Vec::new());
static CHANGES: AtomicU32 = AtomicU32::new(0);
static SEEN_IN: [AtomicBool; settings::LEADS] = [const { AtomicBool::new(false) }; settings::LEADS];

/// A picture asked for of the menu's script.
#[derive(Clone, PartialEq, Debug)]
pub struct Asked {
    pub file: String,
    pub name: String,
    pub shown_for: Vec<u64>,
    /// Drawn here, in place of a file.
    pub drawn: Option<Drawn>,
}

/// The key VISE gives a picture by its name (`vise.mm3_64`): the first half of murmur3's 128 bits.
pub fn key_of(name: &str) -> u64 {
    const C: [u64; 2] = [0x87c3_7b91_1142_53d5, 0x4cf5_ad43_2745_937f];
    let d = name.as_bytes();
    let half = |b: &[u8]| b.iter().take(8).rev().fold(0u64, |v, x| v << 8 | u64::from(*x));
    let first = |k: u64| k.wrapping_mul(C[0]).rotate_left(31).wrapping_mul(C[1]);
    let second = |k: u64| k.wrapping_mul(C[1]).rotate_left(33).wrapping_mul(C[0]);
    let end = |mut k: u64| {
        k = (k ^ k >> 33).wrapping_mul(0xff51_afd7_ed55_8ccd);
        k = (k ^ k >> 33).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^ k >> 33
    };
    let (mut a, mut b) = (0u64, 0u64);
    let parts = d.chunks_exact(16);
    let rest = parts.remainder();
    for p in parts {
        a = ((a ^ first(half(p))).rotate_left(27).wrapping_add(b)).wrapping_mul(5).wrapping_add(0x52dc_e729);
        b = ((b ^ second(half(&p[8..]))).rotate_left(31).wrapping_add(a)).wrapping_mul(5).wrapping_add(0x3849_5ab5);
    }
    if rest.len() > 8 {
        b ^= second(half(&rest[8..]));
    }
    a ^= first(half(rest));
    a ^= d.len() as u64;
    b ^= d.len() as u64;
    a = a.wrapping_add(b);
    b = b.wrapping_add(a);
    (a, b) = (end(a), end(b));
    a.wrapping_add(b)
}

/// The dictionary of the store by this key: its place in the list of its bucket, and the set it stands for.
fn dictionary(store: usize, key: u64) -> Option<usize> {
    let heads = mem::u32(store + 0x98).filter(|&n| n != 0)?;
    let at = mem::u64(store + 0x90)? as usize + (key % u64::from(heads)) as usize * 4;
    let mut next = mem::u32(at)?;
    for _ in 0..64 {
        if next == u32::MAX {
            return None;
        }
        let node = mem::u64(store + 0x80)? as usize + next as usize * 16;
        if mem::u64(node)? != key {
            next = mem::u32(node + 12)?;
            continue;
        }
        let place = (mem::u32(node + 8)? & 0x3f_ffff) as usize;
        if place == 0x3f_ffff || mem::u8(mem::u64(store + 0x60)? as usize + place / 8)? >> (place % 8) & 1 == 0 {
            return None;
        }
        return Some(mem::u64(mem::u64(store + 0x38)? as usize + place * mem::u32(store + 0x40)? as usize)? as usize);
    }
    None
}

/// The name (hash) of the one picture in the dictionary of `key`, if it is as VISE makes it: one, square, `side`
/// wide. That is the name it is found by.
fn picture(store: usize, key: u64, side: u32) -> Option<u32> {
    let set = dictionary(store, key)?;
    if mem::u32(set + 0x28)? & 0xffff != 1 {
        return None;
    }
    let texture = mem::u64(mem::u64(set + 0x30)? as usize)? as usize;
    if mem::u32(texture + 0x38)? != side << 16 | side {
        return None;
    }
    mem::u32(mem::u64(set + 0x20)? as usize).filter(|n| *n != 0)
}

fn store() -> Option<usize> {
    let base = BASE.load(Relaxed);
    let store = base + STORE;
    (base != 0 && mem::u64(store) == Some((base + STORE_KIND) as u64)).then_some(store)
}

/// The letter of ours for this marker of a lead (by `FORMS`), once it is in the game: its
/// dictionary and its name in it. Read anew each time: the script gives it back before a save loads.
pub fn letter(lead: usize, marker: usize) -> Option<(u64, u32)> {
    there(&LETTERS[lead][marker], 64)
}

/// The same for the letters of the two together (by `pair::FORMS`).
pub fn both(form: usize) -> Option<(u64, u32)> {
    there(&PAIRS[form], pair::SIDE as u32)
}

/// The same for the face of who plays a lead.
pub fn face(lead: usize) -> Option<(u64, u32)> {
    there(&FACES[lead], pair::FACE_SIDE as u32)
}

fn there(key: &AtomicU64, side: u32) -> Option<(u64, u32)> {
    let key = key.load(Relaxed);
    if key == 0 {
        return None;
    }
    Some((key, picture(store()?, key, side)?))
}

pub fn name_of(letter: Letter) -> &'static str {
    match letter {
        Letter::Game(l) | Letter::Own(l, _) => l,
    }
}

/// The two leads' letters together, Jason's first; none while both have their own.
fn pair_of(letters: [Option<Letter>; settings::LEADS]) -> Option<[&'static str; 2]> {
    let of = |lead: usize, own| letters[lead].map_or(own, name_of);
    letters.iter().any(Option::is_some).then(|| [of(1, "j"), of(0, "l")])
}

fn pair_name(form: usize, [jason, lucia]: [&str; 2]) -> String {
    format!("recast_{}_{jason}_and_{lucia}", pair::FORMS[form])
}

fn face_name(lead: usize, id: &str) -> String {
    format!("recast_face_{}_{id}", ["lucia", "jason"][lead])
}

/// The picture of ours of a letter in one of its forms; none where the game has that one.
fn picture_name(letter: Option<Letter>, form: usize) -> Option<String> {
    match letter? {
        Letter::Game(_) if form == 0 => None,
        Letter::Game(l) | Letter::Own(l, _) => Some(format!("recast_{}_{l}", FORMS[form])),
    }
}

/// What is asked for with these letters, photos and faces, each lead's: up to three of the letters, one of the photo; then
/// those of the two together and the faces, which wait where the places are few.
fn wanted(letters: [Option<Letter>; settings::LEADS], photos: [Option<&'static str>; settings::LEADS], faces: [Option<&'static str>; settings::LEADS]) -> Vec<Asked> {
    let mut all: Vec<Asked> = Vec::new();
    for letter in letters {
        for name in (0..FORMS.len()).filter_map(|form| picture_name(letter, form)) {
            // The two may have the same letters.
            if all.iter().all(|a| a.name != name) {
                all.push(Asked { file: format!("letras/{}.png", &name["recast_".len()..]), name, shown_for: Vec::new(), drawn: None });
            }
        }
    }
    for lead in 0..settings::LEADS {
        if let Some(id) = photos[lead] {
            all.push(Asked { file: format!("fotos/{id}.png"), name: format!("recast_photo_{}_{id}", ["lucia", "jason"][lead]), shown_for: called::LEADS_PICTURES[lead].to_vec(), drawn: None });
        }
    }
    if let Some(p) = pair_of(letters) {
        for form in 0..pair::FORMS.len() {
            all.push(Asked { file: String::new(), name: pair_name(form, p), shown_for: Vec::new(), drawn: Some(Drawn::Letters(form, pair::label(p[0]), pair::label(p[1]))) });
        }
    }
    for lead in 0..settings::LEADS {
        if let Some(id) = faces[lead] {
            all.push(Asked { file: String::new(), name: face_name(lead, id), shown_for: Vec::new(), drawn: Some(Drawn::Face(id)) });
        }
    }
    if faces.iter().any(Option::is_some) {
        let (jason, lucia) = (faces[1].unwrap_or("jason"), faces[0].unwrap_or("lucia"));
        all.push(Asked { file: String::new(), name: format!("recast_faces_{jason}_and_{lucia}"), shown_for: vec![BOTH_FACES], drawn: Some(Drawn::Faces(jason, lucia)) });
    }
    all
}

/// The photo of ours of whoever has none in the game.
fn photo_of(id: &str) -> Option<&'static str> {
    who::of(id).filter(|w| w.pictures[0] == 0).map(|w| w.id)
}

/// The letters of those of `roster.rs`, who are not in `who.rs`: the game's but for a P and an S (till ours are in,
/// Pilot Pete's and Santino's).
#[rustfmt::skip]
const ROSTERS: [(&str, Letter); 14] = [
    ("mandy", Letter::Game("m")), ("vicki", Letter::Game("vw")), ("valentina", Letter::Game("v_a")), ("andrea", Letter::Game("a")),
    ("nicole", Letter::Game("n")), ("kat", Letter::Game("k_a")), ("roxy", Letter::Game("r_x")), ("baeluxe", Letter::Game("b_x")),
    ("cal", Letter::Game("c")), ("raul", Letter::Game("r")), ("boobie", Letter::Game("bi")), ("drequan", Letter::Game("dq")),
    ("petra", Letter::Own("p", 0x2537_425a)), ("selina", Letter::Own("s", 0x215e_df8d)),
];

/// The letters of whoever is offered.
pub fn letters_of(id: &str) -> Option<Letter> {
    ROSTERS.iter().find(|r| r.0 == id).map(|r| r.1).or_else(|| who::of(id).map(|w| w.letter))
}

/// What the two leads need now: called every frame, cheap.
pub fn frame() {
    type Now = ([Option<Letter>; settings::LEADS], [Option<&'static str>; settings::LEADS], [Option<&'static str>; settings::LEADS]);
    static LAST: Mutex<Option<Now>> = Mutex::new(None);
    let on = !settings::restore() && settings::swap_places();
    let who = [0, 1].map(|l| settings::character(l));
    let letters = [0, 1].map(|l| if on && settings::map_letter() && who[l].key != 0 { letters_of(who[l].id) } else { None });
    let photos = [0, 1].map(|l| if on && who[l].key != 0 { photo_of(who[l].id) } else { None });
    let faces = [0, 1].map(|l| if on && who[l].key != 0 { Some(who[l].id) } else { None });
    let now = (letters, photos, faces);
    if let Ok(mut last) = LAST.lock() {
        if *last != Some(now) {
            for lead in 0..settings::LEADS {
                for form in 0..FORMS.len() {
                    LETTERS[lead][form].store(picture_name(letters[lead], form).map_or(0, |name| key_of(&name)), Relaxed);
                }
                FACES[lead].store(faces[lead].map_or(0, |id| key_of(&face_name(lead, id))), Relaxed);
            }
            for form in 0..pair::FORMS.len() {
                PAIRS[form].store(pair_of(letters).map_or(0, |p| key_of(&pair_name(form, p))), Relaxed);
            }
            // Until the page can be written, again in the next frame.
            *last = tell(wanted(letters, photos, faces)).then_some(now);
        }
    }
    for lead in 0..settings::LEADS {
        // For the log alone, and not in every frame.
        static TURN: AtomicU32 = AtomicU32::new(0);
        if letters[lead].is_none() && !SEEN_IN[lead].load(Relaxed) || TURN.fetch_add(1, Relaxed) % 61 != 0 {
            continue;
        }
        // The one everyone has of ours, by the lead's own marker.
        let there = letter(lead, 1).is_some();
        if SEEN_IN[lead].swap(there, Relaxed) != there {
            say(format_args!("letters: ours for {} ({}) {}", ["Lucia", "Jason"][lead], picture_name(letters[lead], 1).as_deref().unwrap_or("none"), if there { "is in the game: the map shows it" } else { "is no longer in the game" }));
        }
    }
}

/// Written where the script reads it. A number of its own with each change: the script takes what it was asked before
/// away and loads the new ones.
fn tell(all: Vec<Asked>) -> bool {
    // Nobody loads them under PengVIn: the game's stay.
    if cfg!(not(windows)) {
        return true;
    }
    let Ok(mut told) = TOLD.lock() else { return false };
    if *told == all {
        return true;
    }
    // The drawn ones before the list that says where they are.
    let mut at = DRAWN;
    for d in all.iter().filter_map(|a| a.drawn.as_ref()) {
        if d.picture().is_some_and(|p| !tile::write(at, &p)) {
            return false;
        }
        at += d.bytes();
    }
    if !tile::write(AT, &page_of(&all, CHANGES.load(Relaxed) + 1)) {
        return false;
    }
    CHANGES.fetch_add(1, Relaxed);
    let names: Vec<&str> = all.iter().map(|a| a.name.as_str()).collect();
    say(format_args!("pictures of ours asked of the menu's script: {}", if names.is_empty() { "none".to_string() } else { names.join(", ") }));
    *told = all;
    true
}

fn page_of(all: &[Asked], change: u32) -> Vec<u8> {
    let mut b = vec![0u8; 16 + MOST * ENTRY];
    b[..4].copy_from_slice(&change.to_le_bytes());
    b[4..8].copy_from_slice(&(all.len().min(MOST) as u32).to_le_bytes());
    let mut at = DRAWN - tile::PAGE;
    for (i, a) in all.iter().take(MOST).enumerate() {
        let e = &mut b[16 + i * ENTRY..][..ENTRY];
        e[..4].copy_from_slice(&(a.shown_for.len() as u32).to_le_bytes());
        if let Some(d) = &a.drawn {
            // Where it is, and in the file's place how wide.
            e[4..8].copy_from_slice(&(at as u32).to_le_bytes());
            e[FILE..][..4].copy_from_slice(&(d.side() as u32).to_le_bytes());
            at += d.bytes();
        }
        for (j, key) in a.shown_for.iter().enumerate() {
            e[8 + j * 8..][..8].copy_from_slice(&key.to_le_bytes());
        }
        // Each ends with a zero: shorter than its place (tested for everyone).
        e[FILE..][..a.file.len()].copy_from_slice(a.file.as_bytes());
        e[NAME..][..a.name.len()].copy_from_slice(a.name.as_bytes());
    }
    b
}

pub fn install(base: usize) {
    BASE.store(base, Relaxed);
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::roster;

    /// As VISE makes them: the one it is known to have made for ReLove, and those of the letters.
    #[test]
    fn the_keys() {
        assert_eq!(key_of("mandys_relove_hair"), 0xee6d_cf80_6d59_b6ef);
        assert_eq!(key_of("contact_mandy"), 0x7027_4b59_cd28_5231);
        assert_eq!(key_of("recast_mission_a"), 0x8fc9_d2c7_4915_f019);
        assert_eq!(key_of("recast_ambient_al"), 0x40a6_878d_6b2a_8001);
    }

    /// Everyone offered has letters in the three forms and a picture in the phone, the game's or ours; ours have their
    /// files, as VISE takes them: RGBA of eight bits, square.
    #[test]
    fn everyone_has_both() {
        let png = |file: &str, side: u32| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("menu/recast-retratos").join(file);
            let b = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let side = side.to_be_bytes();
            assert!(b[12..16] == *b"IHDR" && b[16..20] == side && b[20..24] == side && b[24..26] == [8, 6], "{file}");
        };
        let mut count = [0; 4];
        let mut files = std::collections::BTreeSet::new();
        for c in roster::offered() {
            let letter = letters_of(c.0).unwrap_or_else(|| panic!("{} has no letters", c.0));
            let (own, l) = match letter {
                Letter::Game(l) => (false, l),
                Letter::Own(l, _) => (true, l),
            };
            assert!(own != crate::letters::game_letter(c.0).is_some(), "{}", c.0);
            assert!(l.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'), "{l}");
            count[usize::from(own)] += 1;
            for form in usize::from(!own)..FORMS.len() {
                files.insert(format!("{}_{l}.png", FORMS[form]));
                png(&format!("letras/{}_{l}.png", FORMS[form]), 64);
            }
            let photo = photo_of(c.0);
            assert!(photo.is_some() != (called::pictures_of(c.2)[0] != 0), "{}", c.0);
            count[2 + usize::from(photo.is_some())] += 1;
            if let Some(id) = photo {
                png(&format!("fotos/{id}.png"), 128);
            }
            let asked = wanted([Some(letter); 2], [photo; 2], [Some(c.0); 2]);
            assert_eq!(asked.len(), 2 + usize::from(own) + 2 * usize::from(photo.is_some()) + pair::FORMS.len() + 3, "{}", c.0);
            assert_eq!(asked.iter().filter(|a| a.file.starts_with("letras/")).count(), 2 + usize::from(own), "{}", c.0);
            for a in &asked {
                assert!(a.file.len() < NAME - FILE && a.name.len() < ENTRY - NAME, "{}", a.name);
            }
        }
        assert_eq!(count, [60, 248, 90, 218]);
        assert_eq!(letters_of("mandy"), Some(Letter::Game("m")));
        // And no other file travels with the menu.
        let there = |dir: &str| {
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("menu/recast-retratos").join(dir);
            std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(there("letras"), files);
        assert_eq!(there("fotos"), roster::offered().filter_map(|c| photo_of(c.0)).map(|id| format!("{id}.png")).collect());
    }

    #[test]
    fn what_is_asked_for() {
        let own = |l| Some(Letter::Own(l, 0));
        let names = |l, p| wanted(l, p, [None; 2]).into_iter().filter(|a| a.drawn.is_none()).map(|a| a.name).collect::<Vec<_>>();
        assert!(names([None, None], [None, None]).is_empty());
        assert_eq!(names([own("a"), None], [None, Some("abel")]), ["recast_mission_a", "recast_ambient_a", "recast_overlay_a", "recast_photo_jason_abel"]);
        // Mandy keeps the game's M for a mission.
        assert_eq!(names([letters_of("mandy"), None], [None, None]), ["recast_ambient_m", "recast_overlay_m"]);
        // The same letters for both: once.
        assert_eq!(names([own("a"), own("a")], [Some("ali"), Some("abel")]).len(), 5);
        // The letters first, which are wanted sooner.
        let most = wanted([own("a"), own("b")], [Some("ali"), Some("bj")], [Some("ali"), Some("bj")]);
        assert!(most[..6].iter().all(|a| a.file.starts_with("letras/")));
        assert_eq!(most.len(), MOST);
        assert_eq!((most[6].shown_for.len(), most[7].shown_for.len()), (3, 2));
        let b = page_of(&most, 7);
        assert!(AT + b.len() <= DRAWN && DRAWN + most.iter().filter_map(|a| a.drawn.as_ref()).map(Drawn::bytes).sum::<usize>() <= tile::PAGE + tile::SIZE);
        assert_eq!((b[0], b[4]), (7, 16));
        // The two together come after those for the few places, each with where it is drawn; the faces last.
        let at = |i: usize| u32::from_le_bytes(b[16 + i * ENTRY + 4..][..4].try_into().unwrap());
        assert_eq!([7, 8, 9, 12, 13, 14, 15].map(at), [0, 0x4000, 0x8000, 0x1_4000, 0x1_8000, 0x2_8000, 0x3_8000]);
        assert_eq!([12, 13].map(|i| b[16 + i * ENTRY + FILE]), [64, 128]);
        assert_eq!((most[FEW].name.as_str(), most[FEW].drawn.clone()), ("recast_mission_both_b_and_a", Some(Drawn::Letters(0, "B".into(), "A".into()))));
        assert_eq!((most[13].name.as_str(), &most[14].drawn), ("recast_face_lucia_ali", &Some(Drawn::Face("bj"))));
        assert_eq!((&most[15].drawn, &most[15].shown_for), (&Some(Drawn::Faces("bj", "ali")), &vec![BOTH_FACES]));
        // The lead nobody stands for is there as they are.
        assert_eq!(wanted([None; 2], [None; 2], [Some("ali"), None])[1].drawn, Some(Drawn::Faces("jason", "ali")));
        // One lead with someone else: the other keeps their own letter. Neither: the game's.
        assert_eq!(pair_of([letters_of("valentina"), None]), Some(["j", "v_a"]));
        assert_eq!(pair_of([None, own("ab")]), Some(["ab", "l"]));
        assert_eq!(pair_of([None, None]), None);
        let e = &b[16 + 6 * ENTRY..];
        assert_eq!((e[0], &e[FILE..FILE + 14], &e[NAME..NAME + 23]), (3, &b"fotos/ali.png\0"[..], &b"recast_photo_lucia_ali\0"[..]));
        // The script reads the same places.
        let menu = include_str!("../menu/recast.luau");
        for needed in [format!("0x{AT:012X}, {})", b.len()), format!("buffer.readu32(b, 4), if MANY then {MOST} else {FEW})"), format!("0x{:012X} + ", tile::PAGE), format!("buffer.readu32(b, at + {FILE})"), format!("16 + (i - 1) * {ENTRY}"), format!("text(at + {FILE}, {})", NAME - FILE), format!("text(at + {NAME}, {})", ENTRY - NAME)] {
            assert!(menu.contains(&needed), "{needed}");
        }
    }

    /// A store like the game's, with another picture before ours in the same bucket.
    pub fn with_store(key: u64, side: u32, name: u32, then: impl FnOnce(usize)) {
        let put = |m: &mut [u8], at: usize, b: &[u8]| m[at..at + b.len()].copy_from_slice(b);
        let mut texture = [0u8; 0x50];
        put(&mut texture, 0x38, &(side << 16 | side).to_le_bytes());
        let textures = [texture.as_ptr() as u64];
        let names = [name, 0];
        let mut set = [0u8; 0x40];
        put(&mut set, 0x20, &(names.as_ptr() as u64).to_le_bytes());
        put(&mut set, 0x28, &1u16.to_le_bytes());
        put(&mut set, 0x30, &(textures.as_ptr() as u64).to_le_bytes());
        let places = [0u64, 0, 0, set.as_ptr() as u64];
        let used = [0b1000u8, 0];
        let mut nodes = [0u8; 32];
        put(&mut nodes, 0, &(key ^ 0x55 << 32).to_le_bytes());
        put(&mut nodes, 12, &1u32.to_le_bytes());
        put(&mut nodes, 16, &key.to_le_bytes());
        put(&mut nodes, 24, &(0x1040_0000u32 | 3).to_le_bytes());
        put(&mut nodes, 28, &u32::MAX.to_le_bytes());
        let mut heads = [u32::MAX; 5];
        heads[(key % 5) as usize] = 0;
        let mut store = [0u8; 0xa0];
        for (at, value) in [(0x38, places.as_ptr() as u64), (0x40, 8), (0x60, used.as_ptr() as u64), (0x80, nodes.as_ptr() as u64), (0x90, heads.as_ptr() as u64), (0x98, 5)] {
            put(&mut store, at, &value.to_le_bytes());
        }
        then(store.as_ptr() as usize);
    }

    #[test]
    fn found_in_the_store() {
        let key = key_of("recast_mission_ab");
        with_store(key, 64, 0x1234, |store| {
            assert_eq!(picture(store, key, 64), Some(0x1234));
            // Not another's size, nor another key.
            assert_eq!(picture(store, key, 128), None);
            assert_eq!(picture(store, key ^ 1, 64), None);
        });
        assert_eq!(letter(0, 0).filter(|_| BASE.load(Relaxed) == 0), None);
    }
}
