//! What is picked for a lead in the salon, at the barber's, at the mirror or at the tattoo studio and is in none of the
//! tables of `style` or `looks`, as another mod's shops offer more than the game's own: told by the slot the game's own
//! catalogue gives the piece (read 2026-12-25), from what the game puts together on whoever is in the lead's place. A
//! hairstyle, a colour, nails, grillz, a layer of make-up or a tattoo that the tables call a part of a person was left
//! out, and one in no table went under the character's own. Now it goes on them, in place of what they have there. What
//! was put together on someone else is that one's, and stays with them (`wears::on_another`).

use crate::style;
use crate::{slots, zrox};

type Pieces = Vec<(u32, u32)>;

/// The slots of hair, its colour, brows, lashes, lipstick, blush, eyeshadow, eyeliner and whole make-ups, and those a
/// whole make-up brings along (makeuplashes and one without a name known here; not its makeupbrows: Mandy has her own). The last: what is worn in the hair.
const HAIR: u32 = 0x864b_03ae;
const HAIR_COLOR: u32 = 0x83bc_550a;
const BROWS: u32 = 0x7c50_ad43;
const IN_HAIR: u32 = 0x5438_003c;
const GROOMING: [u32; 13] = [
    HAIR, HAIR_COLOR, BROWS, 0x83a6_64e7, 0x9f7c_e58f, 0x8397_3cba, 0x8cbf_fd53, 0x424f_80a0, 0xd45c_c3ce, 0x637b_c818, 0xb451_c220, IN_HAIR,
    0xf43d_8a9d,
];
/// fingernails, toenails, grillz.
const NAILS: [u32; 3] = [0xb7f3_eca1, 0xc946_9a2b, 0xb1b1_9590];
/// The slots of which every piece is marked `tattoo` in the game's catalogue. Many of the
/// characters have some of their own there, Jason two; Lucia none, nor is dirt, sunburn or exercise in one.
/// Left out: seven of which only layers of another kind are so marked, and `bodyshape`.
#[rustfmt::skip]
const TATTOOS: [u32; 165] = [
    0x006f_abe3, 0x012a_53de, 0x02a1_ff8c, 0x04d1_72f6, 0x082c_ae2b, 0x089b_9d09, 0x0c40_1bc2, 0x0d1f_1b4d,
    0x0d9b_4bc4, 0x0fe6_2d1b, 0x1292_6679, 0x1309_0c0c, 0x1509_eaff, 0x1527_e13c, 0x16af_092e, 0x17c0_9418,
    0x17ca_fac2, 0x18c9_3acd, 0x1f1e_163b, 0x1f58_90a9, 0x2423_5ca1, 0x24f9_02a2, 0x256a_3a62, 0x25c3_fbe2,
    0x25fb_1905, 0x2828_6d14, 0x2b32_474f, 0x2e3f_f261, 0x2eed_ce35, 0x2efc_9cdc, 0x302a_6ad5, 0x312f_a0f1,
    0x34e6_7252, 0x375c_d11a, 0x37ad_e687, 0x38e8_fa91, 0x399a_9c28, 0x399f_b475, 0x3a34_4dd0, 0x3c24_a7cb,
    0x3e31_b83c, 0x4052_0ccd, 0x413d_a039, 0x4196_01b4, 0x4214_a25d, 0x4226_6c96, 0x44dd_ca4a, 0x44eb_5200,
    0x47a5_d9db, 0x4a15_1301, 0x4ac1_b72a, 0x4c32_8051, 0x4f5c_ffdc, 0x5093_45d4, 0x50c9_6f0a, 0x51e0_0d73,
    0x533a_38d4, 0x5718_fedf, 0x5798_9f8a, 0x5939_ffe0, 0x5969_339c, 0x5a52_cdb7, 0x5c4a_dac3, 0x5cfb_929b,
    0x60b5_31c3, 0x60db_1bb0, 0x61cb_f41f, 0x63e6_86b7, 0x6594_d21d, 0x65cd_c12b, 0x66df_db06, 0x675a_069f,
    0x67c2_24c3, 0x68a2_bd50, 0x6905_7228, 0x69da_bb8b, 0x6b39_70a2, 0x7054_a1bb, 0x70c9_9fc5, 0x75eb_5122,
    0x764d_8a26, 0x766e_f65a, 0x76a6_da77, 0x7892_5e45, 0x7bb4_3cd5, 0x7fea_21f5, 0x8111_acbd, 0x8145_4a90,
    0x822a_4d8c, 0x86cc_072b, 0x87cc_5b32, 0x8827_6b28, 0x8cf6_10fc, 0x8ec4_f0aa, 0x9410_e79c, 0x97d5_8b97,
    0x980c_20e1, 0x99ad_9136, 0x9ab1_c4de, 0x9b5a_9421, 0x9d7f_c81c, 0x9f28_e232, 0xa34e_73fa, 0xa478_2c36,
    0xa87a_2e0f, 0xaa69_96b4, 0xab86_a011, 0xabb2_213b, 0xacbd_21c8, 0xad66_6f11, 0xaef4_908b, 0xb0ea_2a38,
    0xb249_c93b, 0xb28d_1f1a, 0xb302_4c9f, 0xb3a9_19f8, 0xb7e3_3546, 0xb933_9a05, 0xb9aa_0034, 0xba50_9595,
    0xbba3_35b4, 0xbef4_a1e0, 0xbefe_c37c, 0xc14b_d9a6, 0xc671_acaf, 0xc795_0f0f, 0xcdd2_0c03, 0xd069_da5a,
    0xd094_f77e, 0xd249_82fd, 0xd37f_7931, 0xd53a_cc89, 0xd5b7_625f, 0xd5cf_893b, 0xd75a_045f, 0xd775_abe6,
    0xd9be_bef6, 0xdb28_20cb, 0xdbd8_d6c2, 0xe0bb_7418, 0xe125_1173, 0xe232_c2d2, 0xe3a1_7fe7, 0xe534_fd0f,
    0xe85f_0996, 0xe8e4_417b, 0xe9e4_a2eb, 0xeb0b_acee, 0xeb40_99ee, 0xeb63_6bb7, 0xebd5_70e3, 0xec45_046e,
    0xed13_b364, 0xeda1_1c9a, 0xf13c_c158, 0xf1ba_7686, 0xf3a5_6b84, 0xf4a6_aca1, 0xf969_c61b, 0xf97f_a983,
    0xfc7d_53d9, 0xfcc0_c531, 0xfd51_ee81, 0xfd86_6d63, 0xfde1_c3b3,
];

/// Mandy's own two, and her head: an outfit that has it was put together on her.
pub const HERS: [u32; 2] = [0xa28d_f068, 0xbdee_046e];
const HEAD: u32 = 0xda41_b1ae;

/// The studio's designs drawn over hers, which are both on the inside of the right wrist: those with ink on a fifth or
/// more of both, and of the larger one alone (`HERS[0]`). Worked out from the game's own pictures and where its catalogue
/// puts them on the arm (2026-12-28). From a fifth on the game itself takes a tattoo off under a new one, but not under
/// all of these (seen: not under 8ee7147f), and an outfit on Lucia's body has none of hers to take off.
#[rustfmt::skip]
const OVER_BOTH: [u32; 32] = [
    0x09b5_d153, 0x0d47_8648, 0x2863_6d7e, 0x2fa0_7e25, 0x41cd_f75c, 0x45d3_59af, 0x471b_5c4c, 0x49a4_2592,
    0x4ce3_bfe6, 0x5f0f_2930, 0x63d9_c43e, 0x6e33_13db, 0x763e_5d73, 0x7784_1355, 0x8208_f109, 0x8882_4bb6,
    0x8ee7_147f, 0x9910_906e, 0x9c36_603a, 0xa6b8_af97, 0xacb2_c476, 0xb73c_7141, 0xbc75_63fb, 0xc322_6a49,
    0xc993_d742, 0xcf36_961f, 0xd629_1c7b, 0xda90_546a, 0xe56e_a1ae, 0xe7e6_44ec, 0xf819_595b, 0xfded_40bf,
];
const OVER_THE_LARGER: [u32; 4] = [0x16aa_589b, 0x35be_83ca, 0xe05f_6c06, 0xe9a6_1f04];

/// Which of her tattoos an outfit put together on her is without, one bit each: her looks all have both, so they were
/// removed at the studio. `None`: not put together on her, it does not tell.
pub fn removed(pieces: &[(u32, u32)]) -> Option<u32> {
    let has = |c: u32| pieces.iter().any(|p| p.0 == c);
    has(HEAD).then(|| HERS.iter().enumerate().filter(|h| !has(*h.1)).fold(0, |off, h| off | 1 << h.0))
}
/// Which of them give way to a studio tattoo of the outfit that is drawn over them, the same way.
pub fn covered(pieces: &[(u32, u32)]) -> u32 {
    let over = |list: &[u32]| pieces.iter().any(|p| list.contains(&p.0));
    if over(&OVER_BOTH) { 3 } else { u32::from(over(&OVER_THE_LARGER)) }
}
/// Her look without those.
pub fn without_removed(mut own: Pieces, off: u32) -> Pieces {
    own.retain(|p| !HERS.iter().position(|h| *h == p.0).is_some_and(|i| off & 1 << i != 0));
    own
}

/// Whether a piece goes where any of this does: it tells nothing of whose body an outfit was put together on.
pub fn personal(piece: u32) -> bool {
    slots::slot_of(piece).is_some_and(|s| grooming(s) || goes_with_the_body(s))
}
/// Whether a piece is nails, grillz or a tattoo: they stay with who had them put on.
pub fn stays_behind(piece: u32) -> bool {
    slots::slot_of(piece).is_some_and(goes_with_the_body)
}
fn goes_with_the_body(slot: u32) -> bool {
    NAILS.contains(&slot) || is_tattoo(slot)
}

/// Whether a piece is a tattoo.
pub fn tattoo(piece: u32) -> bool {
    slots::slot_of(piece).is_some_and(is_tattoo)
}
pub fn is_tattoo(slot: u32) -> bool {
    TATTOOS.binary_search(&slot).is_ok()
}

/// Hair, brows and make-up.
fn grooming(slot: u32) -> bool {
    GROOMING.contains(&slot)
}

/// The pieces of `pieces` picked and in no table: with `hair`, hair, brows and make-up among them; `hers`: what is known
/// to be somebody's own, which stays off. Not what the character wears already (`worn`).
pub fn chosen(pieces: &[(u32, u32)], worn: &[(u32, u32)], hair: bool, hers: impl Fn(u32) -> bool) -> Pieces {
    of_slots(pieces, worn, hair, hers, slots::slot_of)
}
pub fn of_slots(pieces: &[(u32, u32)], worn: &[(u32, u32)], hair: bool, hers: impl Fn(u32) -> bool, slot: impl Fn(u32) -> Option<u32>) -> Pieces {
    let goes = |c: u32| {
        !zrox::is_wearable(c)
            && style::part(c).is_none()
            && !hers(c)
            && !crate::states::known_state(c)
            && !worn.iter().any(|w| w.0 == c)
            && slot(c).is_some_and(|s| hair && grooming(s) || NAILS.contains(&s) || is_tattoo(s))
    };
    pieces.iter().filter(|p| goes(p.0)).copied().collect()
}

/// Two of what is offered are also in some of Mandy's own looks: an eyeliner and toenails. With one of these beside it,
/// that nothing on offer has, a piece comes with the look she had before, not from the salon.
const OF_A_LOOK: [(u32, u32); 3] = [(0xd7ec_ebfc, 0x58ed_26d1), (0xf239_9373, 0x5821_a41a), (0xf239_9373, 0x4f8b_73eb)];

/// Whether `piece` is there because the outfit was put together on another of her looks than the one she wears now.
pub fn of_another_look(piece: u32, pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> bool {
    let has = |list: &[(u32, u32)], c: u32| list.iter().any(|p| p.0 == c);
    OF_A_LOOK.iter().any(|o| o.0 == piece && has(pieces, o.1) && !has(worn, o.1))
}

/// Those of them that a Reset Hair (`hair`) or a Reset Make-up (`makeup`) takes off.
pub fn only_style(chosen: Pieces, hair: bool, makeup: bool) -> Vec<u32> {
    let goes = |s: u32| grooming(s) && if [HAIR, HAIR_COLOR, BROWS, IN_HAIR].contains(&s) { hair } else { makeup };
    chosen.into_iter().map(|p| p.0).filter(|c| slots::slot_of(*c).is_some_and(goes)).collect()
}

/// Lucia's own person without the hair, brows, make-up or nails that others in what she wears (`worn`) take the place of:
/// with the mod off she keeps what was picked, and not both.
pub fn one_of_each(person: &mut Pieces, worn: &[(u32, u32)]) {
    each(person, worn, slots::slot_of);
}
fn each(person: &mut Pieces, worn: &[(u32, u32)], slot: impl Fn(u32) -> Option<u32>) {
    let picks: Pieces = worn.iter().filter(|p| slot(p.0).is_some_and(|s| grooming(s) || NAILS.contains(&s))).copied().collect();
    room(person, &picks, &[], slot);
}

/// The character's own (`base`) without what one of `chosen` takes the place of. What the outfit asked for has itself
/// (`asked`) stays: the game has both on there.
pub fn make_room(base: &mut Pieces, chosen: &[(u32, u32)], asked: &[(u32, u32)]) {
    room(base, chosen, asked, slots::slot_of);
}
pub fn room(base: &mut Pieces, chosen: &[(u32, u32)], asked: &[(u32, u32)], slot: impl Fn(u32) -> Option<u32>) {
    let taken: Vec<u32> = chosen.iter().filter_map(|p| slot(p.0)).collect();
    base.retain(|b| asked.iter().any(|p| p.0 == b.0) || !slot(b.0).is_some_and(|s| taken.contains(&s)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(list: &[u32]) -> Pieces {
        list.iter().map(|c| (*c, 0x44e2_1c90)).collect()
    }
    const AFRO: u32 = 0x1883_ed22;
    const NAIL: u32 = 0x18b4_b0c3;
    const WEBS: u32 = 0x99d3_6c78;
    const BUTTERFLY: u32 = 0xa28d_f068;
    const MANDYS: u32 = 0x4f8b_73eb;
    fn slot(piece: u32) -> Option<u32> {
        Some(match piece {
            AFRO | MANDYS => HAIR,
            NAIL => NAILS[0],
            WEBS => 0x6905_7228,
            BUTTERFLY => 0x7fea_21f5,
            _ => return None,
        })
    }

    #[test]
    fn what_is_picked_goes_on() {
        let asked = of(&[AFRO, NAIL, WEBS, 0x1234_5678, MANDYS, BUTTERFLY]);
        let worn = of(&[BUTTERFLY]);
        // Mandy's own hairstyle is in the tables, her tattoo she has: not picked.
        assert_eq!(of_slots(&asked, &worn, true, |_| false, slot), of(&[AFRO, NAIL, WEBS]));
        // Without the lead's hairstyles: nails and tattoos.
        assert_eq!(of_slots(&asked, &worn, false, |_| false, slot), of(&[NAIL, WEBS]));
        assert_eq!(of_slots(&asked, &worn, true, |c| c == NAIL, slot), of(&[AFRO, WEBS]));
    }

    /// Grillz and a second blush that the tables call a part of the person go on too.
    #[test]
    fn grillz_and_blush_go_on() {
        let (emerald, blush) = (0x042f_782a, 0x127d_3d7d);
        assert!(zrox::is_identity(emerald) && zrox::is_identity(blush));
        let slot = |c: u32| if c == emerald { Some(0xb1b1_9590) } else { (c == blush).then_some(0xf43d_8a9d) };
        let asked = of(&[emerald, blush]);
        assert_eq!(of_slots(&asked, &[], true, |_| false, slot), asked);
        assert_eq!(of_slots(&asked, &[], false, |_| false, slot), of(&[emerald]));
    }

    /// Her own tattoos, removed at the studio one by one, stay off; an outfit on Lucia's body does not tell.
    #[test]
    fn her_tattoos_can_be_removed() {
        let own = of(&[HEAD, MANDYS, HERS[0], HERS[1]]);
        assert_eq!(removed(&own), Some(0));
        assert_eq!(without_removed(own.clone(), 0), own);
        assert_eq!(removed(&of(&[HEAD, HERS[1], WEBS])), Some(1));
        assert_eq!(without_removed(own.clone(), 1), of(&[HEAD, MANDYS, HERS[1]]));
        assert_eq!(removed(&of(&[HEAD, WEBS])), Some(3));
        assert_eq!(without_removed(own, 3), of(&[HEAD, MANDYS]));
        assert_eq!(removed(&of(&[0x1234_5678, WEBS])), None);
    }

    /// One of hers gives way to a design of the studio over it, each on its own; not to one elsewhere.
    #[test]
    fn a_design_over_hers() {
        assert_eq!(covered(&of(&[HEAD, HERS[0], HERS[1], WEBS, 0x5731_21bc])), 0);
        assert_eq!(covered(&of(&[HEAD, HERS[0], HERS[1], 0x8ee7_147f])), 3);
        assert_eq!(covered(&of(&[HEAD, HERS[0], HERS[1], 0x35be_83ca])), 1);
        assert_eq!(covered(&of(&[0x35be_83ca, WEBS, 0x2fa0_7e25])), 3);
        // On Lucia's own body too: that outfit tells of the design, not of hers.
        assert_eq!((removed(&of(&[0x1234_5678, 0x2fa0_7e25])), covered(&of(&[0x1234_5678, 0x2fa0_7e25]))), (None, 3));
        assert!(OVER_BOTH.is_sorted() && OVER_THE_LARGER.is_sorted() && !OVER_THE_LARGER.iter().any(|c| OVER_BOTH.contains(c)));
        // None is anything else the mod knows, or it would not go on her.
        for c in OVER_BOTH.iter().chain(&OVER_THE_LARGER) {
            assert!(!HERS.contains(c) && !zrox::is_wearable(*c) && !zrox::is_identity(*c) && style::part(*c).is_none() && !crate::states::known_state(*c), "{c:08x}");
        }
    }

    /// The mod off: a hairstyle picked takes the place of Lucia's own; without one hers stays, and her tattoo with both.
    #[test]
    fn lucia_has_one_hairstyle() {
        let own = of(&[0x07d2_7af3, MANDYS, 0x1234_5678]);
        let mut person = own.clone();
        each(&mut person, &of(&[AFRO, WEBS]), slot);
        assert_eq!(person, of(&[0x07d2_7af3, 0x1234_5678]));
        let mut person = own.clone();
        each(&mut person, &of(&[WEBS]), slot);
        assert_eq!(person, own);
    }

    #[test]
    fn hers_makes_room() {
        let own = of(&[0x806b_7d17, MANDYS, BUTTERFLY]);
        let mut base = own.clone();
        room(&mut base, &of(&[AFRO, WEBS]), &of(&[AFRO, WEBS]), slot);
        assert_eq!(base, of(&[0x806b_7d17, BUTTERFLY]));
        // Nothing picked: she is as she was. And what the game has on beside it stays.
        let mut base = own.clone();
        room(&mut base, &[], &[], slot);
        assert_eq!(base, own);
        room(&mut base, &of(&[AFRO]), &of(&[MANDYS, AFRO]), slot);
        assert_eq!(base, own);
    }

    /// Her look was changed: the eyeliner of the one before is not taken for picked; the same one from the salon is.
    #[test]
    fn what_her_other_looks_bring() {
        let (liner, blush, flip_flops) = (0xd7ec_ebfc, 0x58ed_26d1, 0x0f04_1bfd);
        let worn = of(&[MANDYS, BUTTERFLY]);
        assert!(of_another_look(liner, &of(&[MANDYS, blush, liner, flip_flops]), &worn));
        assert!(!of_another_look(liner, &of(&[MANDYS, liner, flip_flops]), &worn));
        assert!(!of_another_look(AFRO, &of(&[blush, liner, AFRO]), &worn));
    }

    #[test]
    fn the_slots_are_apart() {
        assert!(TATTOOS.is_sorted() && GROOMING.iter().chain(&NAILS).all(|s| !is_tattoo(*s)));
        assert!(NAILS.iter().chain(&TATTOOS).all(|s| goes_with_the_body(*s)) && !GROOMING.iter().any(|s| goes_with_the_body(*s)));
        assert!(is_tattoo(0x7fea_21f5) && is_tattoo(0xb302_4c9f) && is_tattoo(0xd069_da5a));
    }
}
