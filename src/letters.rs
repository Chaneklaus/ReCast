//! The map's letter for who plays Lucia or Jason (2026-12-16): Lucia's missions and Lucia herself are
//! shown on the map with an `L` (`blip_mission_lucia`, `blip_ambient_lucia`), Jason with a `J`. The game
//! has a letter of their own for many of the partners already (Mattia's `M` for Mandy, Vicki's `VW`, Kat's
//! `Ka`...): a picture is found in its dictionary by the hash of its name, and where the name asked for is
//! one of those, the partner's is looked for instead. Tried by hand first in the dictionary itself (the `L`
//! turned to an `M` on the map, 2026-12-16 23:2x). Nothing else is touched.
//!
//! The game's are a mission's alone. One with a black edge, for where the lead is, and the small one in the corner of
//! another icon are ours for everyone, and a mission's too for who has none, in the game's own lettering (`ours`): a dictionary of one picture in the
//! store where the map's search looks. Once it is in, the search is given that dictionary and its picture in place of
//! the markers'. Till then, and without VISE or the menu's script: the game's letter of another who has the very same
//! letters, or else the lead's own.
//!
//! Two more kinds of the game's pictures name the leads (2026-12-30): those for the two together, `J+L` and `J/L`, and
//! their faces, small on the map and big where one is changed for the other. Both have only ours in their place.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use crate::hook::{self, Patch, Regs};
use crate::{ours, pair, settings, wears::say, who::Letter};

/// Which register holds the name asked for.
#[derive(Clone, Copy)]
enum Name {
    Rdx,
    R9,
}

/// The game's searches for a picture by its name's hash: in a dictionary (`rcx`) and its parents; in the
/// dictionaries' store by a slot and a name (two); and the map's own, by the dictionary's 64-bit hash
/// (`r8`) and the name (`r9`), which searches the dictionary itself (found 2026-12-16 23:53 by `watch` on
/// the `L`'s place in the markers' dictionary: the map read it there, and nowhere else).
const SEARCHES: [(usize, &[u8], Name, &str); 4] = [
    (0x0052_3d20, &[0x56, 0x0F, 0xB7, 0x41, 0x28], Name::Rdx, "picture by name"),
    (0x02ba_c9c0, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28], Name::Rdx, "picture by store and name"),
    (0x02ba_ce60, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28], Name::Rdx, "picture by store and name, the other"),
    (0x01a2_fed0, &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53], Name::R9, "picture by dictionary and name (the map's)"),
];

/// The dictionary the markers are in, as the map's search is asked for it.
const DICTIONARY: u64 = 0x6d1c_c0f2_d547_99bb;
/// Each lead's markers, as `ours::FORMS`: a mission's, the lead's own where they are, and the one in the corner of another icon.
const MARKERS: [[u32; 3]; settings::LEADS] = [[0xfe3d_c9b5, 0xd5c8_a0cc, 0x8f02_7d27], [0x3fa6_ded3, 0x7fb9_3cf1, 0xd1f6_831a]];
/// The markers of the two together, as `pair::FORMS`.
const BOTH: [u32; pair::FORMS.len()] = [0x4db7_80e3, 0xaee1_aee3, 0x6991_2024, 0xceae_e92e, 0x2dc9_98fa];
/// Each lead's faces, by dictionary: the markers', and the one of the big ones.
const FACES: [(u64, [u32; settings::LEADS]); 2] = [(DICTIONARY, [0x333d_f4ff, 0x9293_28bb]), (0x93ab_527c_6576_1533, [0x8be0_862c, 0x4200_4f53])];
/// The corner's place among a lead's: the game's letters are too big for it, so without ours it stays the lead's own.
const CORNER: usize = 2;

/// The letter of each character that the game has, by the id of `everyone.rs`: `blip_mission_<id>` in the map's
/// dictionary (6d1cc0f2d54799bb of textures.rpf). Read 2026-12-22, and each picture looked at: all are that
/// one's letters (`BD` for Billy, `MC` for Mia Caminos). Mandy's is Mattia's `M`, Bae-Luxe's is written
/// `bae_lux`. Those of the last three lines are written with the first name alone: whose they are is told by the
/// letters in the picture, first name and surname (`AG` for Abe Gonzales, `YJ` for Yago Jimenez).
#[rustfmt::skip]
const LETTERS: [(&str, u32); 62] = [
    ("mandy", 0x5608_2e2d), ("vicki", 0x3314_5697), ("valentina", 0xefa7_0b10), ("andrea", 0x78b3_dd65), ("nicole", 0x9527_eb45),
    ("kat", 0x27b9_5ce8), ("roxy", 0x732a_f5a4), ("cal", 0xab2c_9799), ("raul", 0x8110_c5dc), ("boobie", 0x50a0_5d20),
    ("drequan", 0x0344_03b4), ("jason", 0x3fa6_ded3), ("lucia", 0xfe3d_c9b5), ("baeluxe", 0x4c66_9b58), ("andy", 0xdfd3_7bec),
    ("annabelle", 0x6aa8_5e61), ("bailey", 0x32cc_2034), ("billy", 0xbcfa_520a), ("brian", 0x2d19_8204), ("chester", 0x2042_8b76),
    ("courtney", 0x8447_f614), ("danny", 0xc88e_5aa7), ("donnie", 0xe8b7_0369), ("dook", 0x0af6_5a0e), ("dr_merle", 0x2cbc_3412),
    ("dunk", 0x2c7e_f6cd), ("dwnply", 0x4e77_b697), ("felipe", 0x1990_addc), ("frank", 0xad29_0973), ("freddie", 0x024e_f764),
    ("iris", 0xca90_cebf), ("karim", 0x0235_7cfa), ("kyle", 0xeaf3_db8e), ("levi", 0x1f9b_6b45), ("linda", 0x5c88_b8e4),
    ("lori", 0x88c0_94ca), ("mattia", 0x5608_2e2d), ("mia", 0xa611_938c), ("papa_audacity", 0x3a59_a46e), ("pilot_pete", 0x2537_425a),
    ("santino", 0x215e_df8d), ("scarlet_sun", 0xc89c_e434), ("shanese", 0xfb3b_859c), ("sparky", 0x6efd_82ae), ("wyman", 0x1786_3f9e),
    ("yolanda", 0xe6ec_fdde), ("zach", 0x2b03_4a0c),
    ("abe_gonzales", 0xfa37_5633), ("andres_deleon", 0xf0ae_cd45), ("francisco_delgado", 0x7ca2_cecf), ("benedict_halifax", 0xdd81_d5a2), ("jalen_wang", 0x6e11_23b3),
    ("kenton_rees", 0x8514_e071), ("kordell_grant", 0xd1db_2e62), ("mam_matthews", 0xd160_296c), ("moses_watkins", 0x1bb6_695d), ("nate_bozer", 0x3912_5cae),
    ("randy_kozlov", 0x0d26_c6c3), ("shirley_baker", 0x1d42_6e55), ("tyrone_russo", 0xfbc6_8663), ("yago_jimenez", 0x0a62_6622), ("yasmani_cabrera", 0x7ff8_cc47),
];

/// The letter put in place of each lead's markers now (0: none).
static NOW: [AtomicU32; settings::LEADS] = [AtomicU32::new(0), AtomicU32::new(0)];

/// The game's own letters of a character.
pub fn game_letter(id: &str) -> Option<u32> {
    LETTERS.iter().find(|l| l.0 == id).map(|l| l.1)
}

/// The game's letter for a character: theirs, or till ours is in, one with the same letters.
fn letter_of(id: &str) -> u32 {
    game_letter(id).unwrap_or(match ours::letters_of(id) {
        Some(Letter::Own(_, till)) => till,
        _ => 0,
    })
}

/// The letter for who plays a lead now (0: the lead's own).
fn letter_for(lead: usize) -> u32 {
    let who = settings::character(lead);
    let on = !settings::restore() && settings::swap_places() && settings::map_letter() && who.key != 0;
    let letter = if on { letter_of(who.id) } else { 0 };
    // Another lead's marker stands for no one else while that lead has changed letters too.
    if MARKERS[1 - lead].contains(&letter) && settings::character(1 - lead).key != 0 { 0 } else { letter }
}

/// What is shown for each lead from now on: called every frame, cheap.
pub fn frame() {
    for lead in 0..settings::LEADS {
        let who = settings::character(lead);
        let letter = letter_for(lead);
        if NOW[lead].swap(letter, Relaxed) != letter {
            let (name, whose) = (["Lucia", "Jason"][lead], if letter == 0 { "their own" } else { who.name });
            say(format_args!("letters: {name}'s markers show {whose}{} letter", if letter == 0 { "" } else { "'s" }));
        }
    }
    ours::frame();
}

/// The name asked for, or the partner's letter in its place.
fn instead(name: u32) -> u32 {
    for (lead, markers) in MARKERS.iter().enumerate() {
        if markers[..CORNER].contains(&name) {
            let letter = NOW[lead].load(Relaxed);
            if letter != 0 {
                return letter;
            }
        }
    }
    name
}

fn change(register: &mut u64) {
    let name = *register as u32;
    let new = instead(name);
    if new != name {
        *register = (*register & !0xffff_ffff) | u64::from(new);
    }
}

unsafe extern "win64" fn asked(regs: *mut Regs) {
    // SAFETY: the thunk hands the saved registers.
    change(unsafe { &mut (*regs).rdx });
}

unsafe extern "win64" fn asked_r9(regs: *mut Regs) {
    // SAFETY: as above.
    let regs = unsafe { &mut *regs };
    if let Some((dictionary, name)) = with_ours(regs.r8, regs.r9 as u32, in_the_game) {
        regs.r8 = dictionary;
        regs.r9 = (regs.r9 & !0xffff_ffff) | u64::from(name);
        return;
    }
    change(&mut regs.r9);
}

/// What of ours stands for one of the game's: a lead's letter (by `ours::FORMS`), the two's (by `pair::FORMS`), a lead's face.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ours {
    Letter(usize, usize),
    Both(usize),
    Face(usize),
}

fn in_the_game(which: Ours) -> Option<(u64, u32)> {
    match which {
        Ours::Letter(lead, marker) => ours::letter(lead, marker),
        Ours::Both(form) => ours::both(form),
        Ours::Face(lead) => ours::face(lead),
    }
}

/// The dictionary and the name to look for in place of a lead's marker or face, where ours is in.
fn with_ours(dictionary: u64, name: u32, there: impl Fn(Ours) -> Option<(u64, u32)>) -> Option<(u64, u32)> {
    let face = FACES.iter().filter(|f| f.0 == dictionary).find_map(|f| f.1.iter().position(|n| *n == name)).map(Ours::Face);
    let which = face.or_else(|| {
        if dictionary != DICTIONARY {
            return None;
        }
        let letter = MARKERS.iter().enumerate().find_map(|(lead, m)| m.iter().position(|m| *m == name).map(|i| Ours::Letter(lead, i)));
        letter.or_else(|| BOTH.iter().position(|n| *n == name).map(Ours::Both))
    })?;
    there(which)
}

/// Apart from the mod's other hooks: when these cannot be placed, all else works.
pub fn install(base: usize) {
    ours::install(base);
    let mut patches: Vec<Patch> = Vec::new();
    for (at, prologue, name, what) in SEARCHES {
        let before: hook::Before = match name {
            Name::Rdx => asked,
            Name::R9 => asked_r9,
        };
        match hook::hook_entry(base + at, prologue, before, what) {
            Ok(p) => patches.push(p),
            Err(e) => say(format_args!("letters: {e}")),
        }
    }
    let n = patches.len();
    match hook::write_live(&patches) {
        Ok(()) => say(format_args!("letters: {n} of {} hooks placed", SEARCHES.len())),
        Err(e) => say(format_args!("letters: NOT placed, the map keeps Lucia's L and Jason's J: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_markers_change() {
        NOW[0].store(letter_of("mandy"), Relaxed);
        NOW[1].store(0, Relaxed);
        assert_eq!(instead(0xfe3d_c9b5), 0x5608_2e2d);
        assert_eq!(instead(0xd5c8_a0cc), 0x5608_2e2d);
        assert_eq!(instead(0x3fa6_ded3), 0x3fa6_ded3);
        assert_eq!(instead(0x1234_5678), 0x1234_5678);
        // The corner's has no other of the game's.
        assert_eq!(instead(0x8f02_7d27), 0x8f02_7d27);
        NOW[0].store(0, Relaxed);
        assert_eq!(instead(0xfe3d_c9b5), 0xfe3d_c9b5);
    }

    /// The names' hashes, as the game's (joaat, small letters).
    #[test]
    fn the_names() {
        fn joaat(s: &str) -> u32 {
            let mut h: u32 = 0;
            for c in s.to_lowercase().bytes() {
                h = h.wrapping_add(c as u32);
                h = h.wrapping_add(h << 10);
                h ^= h >> 6;
            }
            h = h.wrapping_add(h << 3);
            h ^= h >> 11;
            h.wrapping_add(h << 15)
        }
        assert_eq!(MARKERS, [["blip_mission_lucia", "blip_ambient_lucia", "blip_overlay_mission_l"], ["blip_mission_jason", "blip_ambient_jason", "blip_overlay_mission_j"]].map(|l| l.map(joaat)));
        assert_eq!(BOTH, ["blip_mission_partner", "blip_ambient_partner", "blip_overlay_mission_partner", "blip_ambient_j_or_l", "blip_overlay_mission_j_or_l"].map(joaat));
        assert_eq!(FACES.map(|f| f.1), [["blip_picker_lucia", "blip_picker_jason"], ["switch_lucia", "switch_jason"]].map(|l| l.map(joaat)));
        for (id, hash) in LETTERS {
            let named = match id {
                "mandy" => "mattia",
                "baeluxe" => "bae_lux",
                "benedict_halifax" => "halifax",
                "abe_gonzales" | "andres_deleon" | "francisco_delgado" | "jalen_wang" | "kenton_rees" | "kordell_grant" | "mam_matthews" | "moses_watkins" | "nate_bozer" | "randy_kozlov" | "shirley_baker" | "tyrone_russo"
                | "yago_jimenez" | "yasmani_cabrera" => id.split('_').next().unwrap(),
                _ => id,
            };
            assert_eq!(joaat(&format!("blip_mission_{named}")), hash, "{id}");
            assert!(LETTERS.iter().filter(|l| l.0 == id).count() == 1, "{id}");
            assert!(["lucia", "jason"].contains(&id) || crate::everyone::ALL.iter().any(|c| c.0 == id), "{id}");
        }
        // `who.rs` says the same: the game's, or ours.
        for who in crate::who::ALL {
            assert_eq!(matches!(who.letter, Letter::Game(_)), game_letter(who.id).is_some(), "{}", who.id);
        }
    }

    /// Each lead's place has the letter of who is in it, and the lead's own with nobody or with one who has none.
    #[test]
    fn whose_letter() {
        let with = |lucia, jason| {
            settings::PICKED.with(|p| p.set([Some(lucia), Some(jason)]));
            [letter_for(0), letter_for(1)]
        };
        assert_eq!(with("mandy", "jason"), [0x5608_2e2d, 0]);
        assert_eq!(with("kat", "cal"), [0x27b9_5ce8, 0xab2c_9799]);
        assert_eq!(with("lucia", "brian"), [0, 0x2d19_8204]);
        // Ours: till it is in, the game's with the same letters, where there is one (Pilot Pete's P, Andrea's A).
        assert_eq!(with("petra", "abel"), [0x2537_425a, 0x78b3_dd65]);
        assert_eq!(with("bianca_celestino", "jason"), [0, 0]);
        // A man in Lucia's place, a woman in Jason's.
        assert_eq!(with("cal", "mandy"), [0xab2c_9799, 0x5608_2e2d]);
        // Jason's J is Jeff's too, but not while Jason has another.
        assert_eq!(with("jeff", "jason"), [0x3fa6_ded3, 0]);
        assert_eq!(with("jeff", "cal"), [0, 0xab2c_9799]);
        assert_eq!(with("lucia", "jason"), [0, 0]);
        settings::PICKED.with(|p| p.set([None; settings::LEADS]));
    }

    /// Ours in the map's search: only for the leads' markers in their own dictionary, and only once it is in.
    #[test]
    fn ours_in_the_map() {
        let there = |which| match which {
            Ours::Letter(lead, marker) => (lead == 1).then_some((0x1000 + marker as u64, 77)),
            Ours::Both(form) => Some((0x2000 + form as u64, 78)),
            Ours::Face(lead) => Some((0x3000 + lead as u64, 79)),
        };
        assert_eq!(with_ours(DICTIONARY, 0x3fa6_ded3, there), Some((0x1000, 77)));
        assert_eq!(with_ours(DICTIONARY, 0x7fb9_3cf1, there), Some((0x1001, 77)));
        assert_eq!(with_ours(DICTIONARY, 0xd1f6_831a, there), Some((0x1002, 77)));
        assert_eq!(with_ours(DICTIONARY, 0xfe3d_c9b5, there), None);
        assert_eq!(with_ours(DICTIONARY, 0x1234, there), None);
        assert_eq!(with_ours(DICTIONARY + 1, 0x3fa6_ded3, there), None);
        assert_eq!(BOTH.map(|n| with_ours(DICTIONARY, n, there)), [0, 1, 2, 3, 4].map(|i| Some((0x2000 + i, 78))));
        // The faces, each in its own dictionary.
        for (dictionary, names) in FACES {
            assert_eq!(names.map(|n| with_ours(dictionary, n, there)), [Some((0x3000, 79)), Some((0x3001, 79))]);
        }
        assert_eq!(with_ours(FACES[1].0, FACES[0].1[0], there), None);
        assert_eq!(with_ours(FACES[1].0, BOTH[0], there), None);
    }

    /// The three entries against the game's file: `GAME_EXE=... cargo test`.
    #[test]
    fn the_game_is_as_read() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        for (at, prologue, _, what) in SEARCHES {
            // .text starts at rva 0x1000, file offset 0x400 in this build.
            let o = at - 0x1000 + 0x400;
            assert_eq!(&exe[o..o + prologue.len()], prologue, "{what}");
        }
    }
}
