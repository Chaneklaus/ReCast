//! The story characters researched for this build: Mandy (cs_mandy), Vicki (cs_vicki) and those of
//! `people.rs` in place of Lucia, the men of `men.rs` in place of Jason; their ids and keys are those
//! of the full list, `everyone.rs`, written by tools\gen-roster.ps1 from the `peds` list of Menyoo
//! DX12 3.1.0's names.json (joeplenty/menyoo-dx12, MIT licence). Since trial 3 either lead can be
//! anyone of that list but those of `EXCLUDED`: what is known of the researched ones (their names in
//! the game's texts, their phone pictures, their bodies) is used where the one chosen has it, and for
//! everyone else nothing of the kind is changed.

use crate::{people, style};

pub const MANDY: u64 = 0x9546_0bfd_b390_7738;
pub const VICKI: u64 = 0x6307_3d1e_e4a0_783a;

#[rustfmt::skip]
pub const ALL: &[(&str, &str, u64)] = &[
    ("mandy", "Mandy", MANDY),
    ("vicki", "Vicki", VICKI),
    ("valentina", "Valentina", 0x93c2_cf38_3849_8dd7),
    ("andrea", "Andrea", 0xe964_8a99_e287_0f62),
    ("nicole", "Nicole", 0x2d01_873c_887f_0976),
    ("petra", "Petra", 0x0684_90b0_dff2_cd9c),
    ("kat", "Kat", 0xc109_b0fc_fa93_4ae2),
    ("roxy", "Roxy", 0x607d_06da_3e30_8a2c),
    ("baeluxe", "Bae-Luxe", 0x83b2_f7d6_6155_d398),
    ("selina", "Selina", 0x138d_0fad_85de_3de1),
];

/// Those researched for Jason's place. Nothing else has to be known of them: what is their person and what
/// is clothing, the game's own slots tell (`wears::Lead::his_clothes`).
#[rustfmt::skip]
pub const MEN: &[(&str, &str, u64)] = &[
    ("cal", "Cal", 0x78b2_6fde_4636_0cd8),
    ("raul", "Raul", 0x0520_920f_df95_1443),
    ("boobie", "Boobie", 0x1ac3_3233_2a7e_7c3f),
    ("drequan", "Dre'Quan", 0x7bec_e054_2858_499b),
];

/// Never offered, for either lead, and not followed where a settings file or the menu names them (there
/// it is the lead themselves): by
/// their id in `everyone::ALL`, the model and why. More can be added here (one found to be a minor,
/// say); the menu's list is made from what is offered.
#[rustfmt::skip]
pub const EXCLUDED: &[(&str, &str)] = &[
    // Possible nudity.
    ("naked_john", "cs_naked_john, possible nudity"),
    ("dick_pic", "cs_dick_pic, possible nudity"),
    // A monster, not a person (2026-12-18).
    ("mister_mangrove", "cs_mister_mangrove, a monster"),
    // The game gives him the skeleton of its children (ambient_kidbody): everyone offered is an adult.
    ("rafanavarro", "cs_rafanavarro, a child's body in the game"),
    // Not a character: the stand-in the game uses in cutscenes (tools\gen-roster.ps1 leaves it out
    // already; here too should it ever be in the list).
    ("null", "cs_null, not a character"),
];

/// Whether the character of this id is never offered.
pub fn excluded(id: &str) -> bool {
    EXCLUDED.iter().any(|e| e.0 == id)
}

/// Lucia's relatives (Mia, Lorena, her father) are offered since 2026-12-17, as asked for:
/// grown bodies (fr1 / mr1). Jason's place is Lucia's partner: one of these plays it only while
/// Lucia is someone else too (`settings::session_starts`), never beside Lucia herself.
#[rustfmt::skip]
pub const NOT_WITH_LUCIA: &[(&str, &str)] = &[
    ("lucia_dad", "cs_lucia_dad, Lucia's father"),
];

/// Whether the character of this id plays Jason only while Lucia is someone else.
pub fn not_with_lucia(id: &str) -> bool {
    NOT_WITH_LUCIA.iter().any(|e| e.0 == id)
}

/// Everyone of `everyone::ALL` a lead can be, besides the lead themselves: none of `EXCLUDED`, and
/// neither lead's own model (`settings::LEAD_KEYS`), should the list ever hold it.
pub fn offered() -> impl Iterator<Item = &'static (&'static str, &'static str, u64, u8)> {
    crate::everyone::ALL.iter().filter(|c| !excluded(c.0) && !crate::settings::LEAD_KEYS.contains(&c.2))
}

/// The kind of a character by its key (b'f' a woman, b'm' a man, b'?' not told), as
/// `everyone::ALL` has it; `None`: not in it.
pub fn kind(key: u64) -> Option<u8> {
    crate::everyone::ALL.iter().find(|c| c.2 == key).map(|c| c.3)
}

/// Each one's person: body, skin, brows, hair and make-up of their own looks (Vicki's read
/// 2026-12-15 from all fifteen of hers). A save made with one of them holds these, and the other's
/// looks cannot be read then, as their files are not in: what is here is left out of the save.
#[rustfmt::skip]
const MANDY_OWN: [u32; 27] = [
    0x03ff_7512, 0x0a2d_00a2, 0x14e0_819e, 0x1959_e557, 0x4ede_6da6, 0x4f8b_73eb, 0x53f9_a174, 0x5821_a41a,
    0x5d78_8b10, 0x72c8_3830, 0x75d9_6b01, 0x7733_f39e, 0x78db_dd55, 0x8ee4_1e40, 0x9342_c964, 0x9a20_772d,
    0xa28d_f068, 0xa58d_2940, 0xadb2_06b7, 0xb88e_9961, 0xba26_c63b, 0xbdee_046e, 0xca9a_0cef, 0xe180_d739,
    0xe2cf_81e3, 0xe50b_1137, 0xe989_04df,
];
#[rustfmt::skip]
const VICKI_OWN: [u32; 29] = [
    0x01f8_3d44, 0x0a47_80c5, 0x0e90_6361, 0x1036_32d5, 0x1e21_faa6, 0x2ad6_cf0d, 0x322b_75c7, 0x3845_e72b,
    0x3f39_c350, 0x49ac_91c5, 0x4a8d_f156, 0x4d15_6356, 0x4ddc_4266, 0x535c_3858, 0x55bc_168d, 0x56c8_472f,
    0x614a_8cef, 0x72c8_3830, 0x85de_0416, 0x9187_134f, 0x9349_b1d7, 0x9a20_772d, 0x9c73_231c, 0xadb2_06b7,
    0xb233_fc57, 0xc05b_9e31, 0xc16b_785b, 0xd8e9_5667, 0xe76e_e9cc,
];

pub fn own(key: u64) -> &'static [u32] {
    match key {
        MANDY => &MANDY_OWN,
        VICKI => &VICKI_OWN,
        _ => people::of(key).map_or(&[], |p| p.own),
    }
}

/// Whether a piece is Mandy's or Vicki's person, and not that of the one of `key`.
pub fn anothers(key: u64, piece: u32) -> bool {
    !own(key).contains(&piece) && [MANDY, VICKI].iter().any(|c| *c != key && own(*c).contains(&piece))
}

/// How many pieces of a person's body tell that an outfit was put together on them, one of them at
/// least one that no other partner has. (Two that nobody else has were asked for at first: a save made
/// as Andrea holds one, and her skin stayed on Kat, 2026-12-16 02:08.)
const A_BODY: usize = 2;

/// What another partner of `people.rs` than the one of `key` left in an outfit: all their person,
/// where enough of their body is in it. Without it nothing is: their lipstick, nails or hairstyle may
/// have been picked in the salon.
pub fn left_by_others(key: u64, pieces: &[(u32, u32)]) -> Vec<u32> {
    let mut left = Vec::new();
    for p in people::ALL.iter().filter(|p| p.key != key) {
        let theirs = |c: &u32| p.own.contains(c) && !p.shared.contains(c) && !own(key).contains(c);
        let held: Vec<u32> = pieces.iter().map(|p| p.0).filter(theirs).collect();
        // Of their body, what no other partner has: theirs for certain, or Lucia could have it too.
        let nobody_elses = |c: &u32| style::part(*c).is_none() && !crate::wears::lucias(*c) && !ALL.iter().any(|o| o.2 != p.key && own(o.2).contains(c));
        let too: Vec<u32> = pieces.iter().map(|w| w.0).filter(|c| p.shared.contains(c) && nobody_elses(c)).collect();
        let certain = held.iter().filter(|c| nobody_elses(c)).count();
        if certain >= 1 && certain + too.len() >= A_BODY {
            left.extend(held);
            left.extend(too);
        }
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(list: &[u32]) -> Vec<(u32, u32)> {
        list.iter().map(|c| (*c, 0x44e2_1c90)).collect()
    }

    #[test]
    fn the_people() {
        assert_eq!(ALL.len(), people::ALL.len() + 2);
        for (c, p) in ALL[2..].iter().zip(&people::ALL) {
            assert_eq!((c.0, c.1, c.2), (p.id, p.name, p.key));
            assert!(p.named.windows(2).all(|w| w[0] < w[1]) && p.style.iter().all(|s| p.own.contains(&s.0)));
            assert!(p.shared.iter().all(|s| p.own.contains(s)));
        }
        for (i, c) in ALL.iter().enumerate() {
            assert!(ALL[..i].iter().all(|o| o.0 != c.0 && o.2 != c.2));
        }
    }

    #[test]
    fn the_men() {
        for (i, c) in MEN.iter().enumerate() {
            let m = &crate::men::ALL[i];
            assert_eq!((c.0, c.1, c.2), (m.id, m.name, m.key));
            assert!(c.0 != "jason" && MEN[..i].iter().chain(ALL).all(|o| o.0 != c.0 && o.2 != c.2));
        }
    }

    /// A save made as one partner, loaded with another: all that person goes, the clothes stay.
    #[test]
    fn from_one_to_another() {
        let garment = 0x4f4a_1246;
        for from in &people::ALL {
            let mut save = of(from.own);
            save.extend(of(&[garment]));
            for to in ALL.iter().map(|c| c.2).chain([0]) {
                let left = left_by_others(to, &save);
                assert!(!left.contains(&garment) && left.iter().all(|c| !own(to).contains(c)));
                if to == from.key {
                    assert!(left.is_empty(), "{} loses their own", from.id);
                } else {
                    let stays = |c: &&u32| !left.contains(c) && !from.shared.contains(c) && !own(to).contains(c);
                    assert_eq!(from.own.iter().find(stays), None, "of {} with {to:#x}", from.id);
                }
            }
        }
    }

    /// The save made as Andrea that Kat was dressed from, 2026-12-16 02:08:59.
    #[test]
    fn andrea_on_kat() {
        let save = of(&[
            0xafea_d15f, 0xadb2_06b7, 0x9a20_772d, 0xdc8c_5595, 0xed03_0e9a, 0xedec_524e, 0xda9a_45cf, 0x776b_20b8, 0x72c8_3830, 0x6675_a3a8, 0x06be_d6f8, 0x843b_3916,
            0xc3a0_87dc, 0x4653_283c, 0x6539_db49, 0xdc09_f658,
        ]);
        let key = |id: &str| ALL.iter().find(|c| c.0 == id).unwrap().2;
        let mut left = left_by_others(key("kat"), &save);
        left.sort_unstable();
        assert_eq!(left, [0xda9a_45cf, 0xedec_524e]);
        assert!(left_by_others(key("andrea"), &save).is_empty());
    }

    /// Mandy's and Vicki's own looks, and a hairstyle or lipstick by itself, hold nobody else.
    #[test]
    fn nobody_else() {
        for key in [MANDY, VICKI] {
            for to in ALL {
                assert!(left_by_others(to.2, &of(own(key))).is_empty(), "{key:#x} with {}", to.0);
            }
        }
        for p in &people::ALL {
            let style: Vec<u32> = p.own.iter().copied().filter(|c| style::part(*c).is_some()).collect();
            assert!(left_by_others(MANDY, &of(&style)).is_empty(), "{}", p.id);
        }
    }

    /// Trial 3: everyone of `everyone.rs` but `EXCLUDED` for both leads, each id once, the researched
    /// ones with the ids and keys they have always had.
    #[test]
    fn everyone_offered() {
        use crate::settings::{roster, LEADS, LEAD_KEYS};
        let all = crate::everyone::ALL;
        for (i, c) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|o| o.0 != c.0 && o.2 != c.2), "{} twice", c.0);
            assert!(matches!(c.3, b'f' | b'm' | b'?') && !c.0.is_empty() && !c.1.is_empty());
        }
        for lead in 0..LEADS {
            let list = roster(lead);
            assert_eq!((list[0].id, list[0].key), (["lucia", "jason"][lead], 0));
            for (i, c) in list.iter().enumerate() {
                assert!(list[..i].iter().all(|o| o.id != c.id && o.key != c.key), "{} twice for lead {lead}", c.id);
                assert!(!excluded(c.id) && !LEAD_KEYS.contains(&c.key), "{} offered for lead {lead}", c.id);
                assert!(c.id != ["jason", "lucia"][lead], "the other lead offered");
            }
            // The same characters for both, everyone of the full list not excluded.
            assert_eq!(list.len(), offered().count() + 1);
            assert!(offered().all(|c| list.iter().any(|o| o.id == c.0 && o.key == c.2 && o.kind == c.3)));
            assert!(roster(1 - lead).iter().skip(1).all(|c| list.iter().any(|o| o.id == c.id && o.key == c.key)));
            // The researched ones: the same id, name and key as before, the lead's own first.
            let (own, other) = if lead == 0 { (ALL, MEN) } else { (MEN, ALL) };
            for (i, c) in own.iter().chain(other).enumerate() {
                assert_eq!((list[i + 1].id, list[i + 1].name, list[i + 1].key), (c.0, c.1, c.2));
                assert!(all.iter().any(|e| e.0 == c.0 && e.2 == c.2), "{} not in everyone.rs as it was", c.0);
            }
        }
        // Lucia's index 1 is Mandy: the default of the settings.
        assert_eq!(roster(0)[1].key, MANDY);
        // Of everyone offered it is known whether a woman or a man.
        assert!(offered().all(|c| matches!(c.3, b'f' | b'm')));
        assert_eq!((offered().filter(|c| c.3 == b'f').count(), offered().count()), (84, 308));
        assert!(ALL.iter().all(|c| kind(c.2) == Some(b'f')) && MEN.iter().all(|c| kind(c.2) == Some(b'm')));
    }

    /// The excluded ones are never offered, and each names one of the full list (but cs_null, which
    /// the list leaves out already): a mistyped id would let the character through.
    #[test]
    fn the_excluded() {
        let ids: Vec<&str> = EXCLUDED.iter().map(|e| e.0).collect();
        assert_eq!(ids, ["naked_john", "dick_pic", "mister_mangrove", "rafanavarro", "null"]);
        for (id, why) in EXCLUDED {
            assert!(why.starts_with("cs_"));
            assert_eq!(crate::everyone::ALL.iter().any(|c| c.0 == *id), *id != "null", "{id}");
            assert!(offered().all(|c| c.0 != *id));
            for lead in 0..crate::settings::LEADS {
                assert!(crate::settings::roster(lead).iter().all(|c| c.id != *id));
            }
        }
        // Lucia's relatives are offered, for both places.
        for id in ["mia", "lorena_caminos", "lucia_dad"] {
            for lead in 0..crate::settings::LEADS {
                assert!(crate::settings::roster(lead).iter().any(|c| c.id == id), "{id} for lead {lead}");
            }
        }
        for (id, why) in NOT_WITH_LUCIA {
            assert!(why.starts_with("cs_") && crate::everyone::ALL.iter().any(|c| c.0 == *id), "{id}");
        }
    }
}
