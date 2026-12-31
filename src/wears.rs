//! "A lead wears": a lead (Lucia or Jason) stays who they are (model, animations, phone, story
//! state) and is dressed in another character's look. Ported from the Vicky mod's
//! `playermodel.rs` (alpha 3.2), the part the released mod uses, and widened from "Lucia wears
//! cs_vicki" to either lead and any character of `settings::roster`. Game build 1.0.2.1;
//! addresses are offsets from the image's base (RVAs from the preferred base 0x140000000).
//!
//! Wherever a ped of a lead's model is dressed (`+0x2778520` dresses one that exists,
//! `+0xdc3fb0` builds one dressed), the appearance handed over is replaced by the other
//! character's look. The look's files are asked for with `+0x5bafa20`, again in every session.
//! A change of the character, of the look, or of the mod on/off asks the game to dress the
//! player at once through `+0x19e4e60`; that happens on the game's own thread, in the
//! every-frame hook.
//!
//! The wardrobe switch of each lead lets the game's own composed outfits through, but never
//! one with no body in it (the guard in `worn`). Lucia's only, as in the Vicky mod: AUTO (an
//! outfit with her own body is replaced), and the way back when the mod is off (a composed
//! outfit that holds none of her own body is replaced by her own default look). For Jason
//! nothing is done when he wears no character.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};

use crate::hook::{self, Patch, Regs};
use crate::mem;
use crate::settings::{self, Wardrobe};
use crate::{body_parts, event, known, picked, slots, style, zrox};

pub(crate) fn say(text: std::fmt::Arguments) {
    crate::log(&text.to_string());
}

/// Where the game keeps its models: a key-to-number map and the models' records.
const MAP_COUNT: usize = 0x076d_5cd4;
const MAP_BUCKETS: usize = 0x076d_5cd8;
const IN_USE: usize = 0x076d_5cc0;
const RECORDS: usize = 0x076d_5c98;
const STRIDE: usize = 0x076d_5ca0;
const BUCKET: usize = 0x58;
const NO_MODEL: u32 = 0x3f_ffff;

const LOCAL_PLAYER: usize = 0x0ab5_6e38;
/// The make-the-player routine: `push rsi; push rdi; push rbx; sub rsp, 0x1c0`.
const CREATE_PLAYER: usize = 0x0267_38d0;
const CREATE_PLAYER_PROLOGUE: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC0, 0x01, 0x00, 0x00];
const APPLY_OUTFIT: usize = 0x0277_8520;
const APPLY_OUTFIT_PROLOGUE: [u8; 19] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00];
const BUILD_PED: usize = 0x00dc_3fb0;
const BUILD_PED_PROLOGUE: [u8; 14] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x60];
/// The call of the dress routine in the game's wrapper `+0x19e4e60`.
const WRAPPER_DRESS_SITE: usize = 0x019e_4ec8;
/// The game's every-frame removal of peds: `call +0xc4ce10` at `+0x21f1fe4`.
const EVERY_FRAME_SITE: usize = 0x021f_1fe4;
const EVERY_FRAME_TARGET: usize = 0x00c4_ce10;
const DEFAULT_LOOK: usize = 0x05b5_6080;
const LOAD_LOOK: usize = 0x05ba_fa20;
/// Where the dress call of a ped just built returns to (a copy for a scene).
const COPY_DRESSED: usize = 0x006e_853a;
const OUTFIT_RECORD_OF: usize = 0x0277_8940;
const DRESS: usize = 0x019e_4e60;
/// Where a model record keeps the hash its outfits are filed under.
const RECORD_WARDROBE: usize = 0x21c;
/// A character has at most this many looks, as far as is looked.
const MOST_LOOKS: usize = 128;

const LUCIA_KEY: u64 = 0x6b13_b6b4_3f95_9856;
const JASON_KEY: u64 = 0xfbf1_dae4_1545_b75d;

/// Lucia's own body parts (bodypart components of her wardrobe that cs_vicki's has not).
#[rustfmt::skip]
const LUCIA_BODY: [u32; 28] = [
    0x0156_dbab, 0x06be_d6f8, 0x07d2_7af3, 0x144e_6ee3, 0x1c2a_333b, 0x1da9_07af, 0x202c_c73f, 0x343c_3d48,
    0x4086_335a, 0x492e_ee75, 0x4940_0ca6, 0x5ba5_864b, 0x5ca5_6403, 0x5f68_91a8, 0x6675_a3a8, 0x998d_7603,
    0x9b09_8d4e, 0xa4ee_28a8, 0xabc6_37da, 0xb669_3d58, 0xc4a5_0ff5, 0xc692_bc3f, 0xcd0b_9b15, 0xdc18_0dce,
    0xdd50_0b66, 0xdde9_3772, 0xf058_5a87, 0xf4bb_0664,
];

/// Jason's own body: the pieces that nearly all of his 228 whole outfits hold and none of the kits of
/// the men of `roster` nor Lucia's does (read from his kit 2026-12-16). Each of those outfits has some.
/// Not his beard, its colour and the hair of his chest (8580b9d6, b0d52151, b2024167), which the barber sells
/// or changes: with one of those alone an outfit is not on his body (trial 12).
#[rustfmt::skip]
const JASON_BODY: [u32; 24] = [
    0x025f_155a, 0x0a10_293e, 0x1ffa_54dc, 0x2578_9079, 0x32fe_9e34, 0x38c9_2bd2, 0x4043_69b4, 0x4763_f298, 0x55a0_8b23, 0x5d08_bce5,
    0x6f26_d753, 0x7697_8833, 0x7d49_e472, 0x8595_c4c1, 0x8797_57f2, 0x9035_5d25, 0x97ce_a2b6, 0x9b35_5f82, 0xaf03_009b,
    0xaf85_056d, 0xb543_c553, 0xb9ba_b173, 0xbb79_5106, 0xbdbf_ef4d,
];

/// An everyday outfit of Jason's own kit (30e2daa9), for himself in a save that holds the character's own clothes.
const JASON_DAILY: [(u32, u32); 7] = [
    (0x8b4e_776f, 0x44e2_1c90), (0x6e7f_7bae, 0x44e2_1c90), (0x6a65_8c14, 0x44e2_1c90), (0x14d0_6dca, 0x44e2_1c90),
    (0x8459_f6c8, 0x44e2_1c90), (0xc8c1_9db6, 0x1465_a09b), (0xf454_bfe1, 0x6d32_54dc),
];

static BASE: AtomicUsize = AtomicUsize::new(0);
static WEARS_SAID: AtomicU64 = AtomicU64::new(0);
static WEARS_LAST: Mutex<Option<((u64, [u8; 12], u8, u32), std::time::Instant)>> = Mutex::new(None);
static WEARS_SKIPPED: AtomicU64 = AtomicU64::new(0);
const WEARS_RUN: std::time::Duration = std::time::Duration::from_millis(1000);
/// A look's pieces: {component, wardrobe} pairs.
type Pieces = Vec<(u32, u32)>;
/// The pieces of the looks read this session, by look id and filed hash. Emptied when a
/// session starts.
static PIECES_SEEN: Mutex<Vec<((u32, u32), Option<Pieces>)>> = Mutex::new(Vec::new());
/// The game's outfits the guard has replaced this session (id, filed), each said once.
static GUARDED: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
/// 1.3.3: why `clothes_merged` last gave no look, per lead: [`NONE_OTHER`] (not such an outfit,
/// or nothing to put together), [`NONE_FAILED`] (the composer made nothing: no state left, or
/// busy), [`NONE_SAME`] (the game's own outfit already holds what would be put together).
static NONE_WHY: [AtomicU8; settings::LEADS] = [const { AtomicU8::new(NONE_OTHER) }; settings::LEADS];
const NONE_OTHER: u8 = 0;
const NONE_FAILED: u8 = 1;
const NONE_SAME: u8 = 2;
/// What would have been put together for an outfit of the game's left on her (the pieces, the
/// filed hash, the key of `merge_made`): made into a look of ours only when one is needed. The last:
/// the look put together all the same, when only that showed it to be the game's own.
type Pending = (Pieces, u32, OutfitKey, Option<Composed>);
/// What a look made of an outfit is kept under: the outfit's id, its filed hash and the worn look.
type OutfitKey = (u32, u32, u64);

/// A look the composer made, not given to the game yet, and its state in `merge_states`. Only one
/// that is given to the game, or kept to be, needs an address that lasts. By Guanzhw (pull request 9).
struct Composed {
    state: u32,
    bytes: Box<[u8; 16]>,
}

impl Composed {
    fn keep(self) -> usize {
        Box::leak(self.bytes).as_ptr() as usize
    }

    /// Whether it is the game's own outfit `id` with the content `filed`, under another id.
    fn is_the_games(&self, id: u32, filed: u32) -> bool {
        filed != 0 && self.bytes[4..8] == filed.to_le_bytes() && self.bytes[..4] != id.to_le_bytes()
    }
}

/// The states of the looks of [`PENDING`] that were never given to the game, once she wears another
/// outfit: given back by `compose`, all but the last, which may still be what is seen on her.
static RETIRED: [Mutex<Vec<u32>>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];
/// The contents of the game's outfits left on her this session: a copy of her for a scene asked for in
/// an earlier one is given what she wears now, as with the looks made here.
static LEFT: [Mutex<BTreeSet<u32>>; settings::LEADS] = [const { Mutex::new(BTreeSet::new()) }; settings::LEADS];

/// A state given back by other means (`recycle`, a session over) is forgotten at once: the game gives
/// its number to another look, which would be unmade on her.
fn still_ours(retired: &Mutex<Vec<u32>>, states: &[u32]) {
    if let Ok(mut retired) = retired.lock() {
        retired.retain(|s| states.contains(s));
    }
}

/// The states to give back now.
fn given_back(retired: &mut Vec<u32>) -> Vec<u32> {
    let older = retired.len().saturating_sub(1);
    retired.drain(..older).collect()
}
/// The last `NONE_SAME` outfit, as `clothes_merged` read it.
static SAME_SEEN: [Mutex<Option<Pending>>; settings::LEADS] = [const { Mutex::new(None) }; settings::LEADS];
/// The game's own outfit she wears now, left on her without a state spent (`Lead::settle`).
static PENDING: [Mutex<Option<Pending>>; settings::LEADS] = [const { Mutex::new(None) }; settings::LEADS];
/// A scene's own dirt for each lead, from the last outfit the game gave on her own body.
static SCENE: [Mutex<Pieces>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];
thread_local! {
    /// Set while an outfit is made ahead on this thread: it is not what she wears yet.
    static MAKING_AHEAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set while what a lead wears is made again without a scene's dirt (`Lead::mended`).
    static CLEANING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set while what they wear is made again for "Training Shows" (`Lead::mended`): the same pieces take a look of their own.
    static REMAKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// The game's outfits left on a lead (lead, id, filed), each said once.
static LEFT_SAID: Mutex<Vec<(usize, u32, u32)>> = Mutex::new(Vec::new());
/// Set while our own code runs on the game's thread in the every-frame hook.
static IN_TICK: AtomicBool = AtomicBool::new(false);

/// Trial 10, "Reset Hair", "Reset Make-up" and "Reset Outfit" in the menu (`orders`), one lead at a
/// time (ported from Mandy's ReLove 1.3.1 test b, where hair and make-up went together). Kept until
/// the game is closed. The game's own record of what the lead wears is never touched: the outfits it
/// asks for are made otherwise here (`Lead::reset`). `saves`, `shown` and `last_shown` are Mandy's
/// ReLove's: the last two tell what the player picks again, and `saves`, with Mandy alone, the save; with
/// anyone else a reset counts in every save, as in trial 10.
struct Reset {
    /// The salon's, the mirror's and the story's style pieces the character had at a Reset Hair
    /// (hairstyle, its colour, brows) or a Reset Make-up (make-up, lipstick, eyeshadow, blush,
    /// lashes), by component: not put on the character again. A new one is.
    left_out: Vec<u32>,
    /// The content hashes of what the lead wore at a reset, as the game asked for it and as made
    /// here: made again, not taken from what was made before.
    again: Vec<u32>,
    /// The same at a Reset Outfit: made of the character's own outfit in place of the lead's clothes.
    outfit: Vec<u32>,
    /// Since a Reset Outfit: the character's own clothes in an outfit the game puts together on them
    /// are theirs (the wardrobe's and the shops' things go on over what they wear), and the lead's
    /// everyday clothes are not put in their place.
    own_clothes: bool,
    /// One more at each reset: a look made before it is not given again for the same outfit.
    count: u64,
    /// 1.3.3 (test d): what the game has on record for the save of the resets (content hashes): it
    /// still asks for it at a load, with what was reset in it. Another save's is not among these.
    saves: Vec<u32>,
    /// Whether the save played now is the one of the resets (`None`: a session starts, not told yet).
    here: Option<bool>,
    /// The outfit asked for now is for the ped shown in the salon, at the mirror or in the wardrobe:
    /// what is picked there is the player's choice, and goes on even if it was reset before.
    shown: bool,
    /// The same for whoever is in the lead's place, also one who does not take the salon's style: it is for the ped
    /// shown, not for the lead. (Not one put on again by us.)
    beside: bool,
    /// The last one shown there: its content hash and its pieces.
    last_shown: Option<(u32, Vec<u32>)>,
}

impl Reset {
    const fn new() -> Reset {
        Reset { left_out: Vec::new(), again: Vec::new(), outfit: Vec::new(), own_clothes: false, count: 0, saves: Vec::new(), here: None, shown: false, beside: false, last_shown: None }
    }

    /// Whether what was reset is left out of the outfit asked for now.
    fn on(&self) -> bool {
        self.here == Some(true) && !self.shown
    }

    /// An outfit the game asks for Lucia, not a copy of her nor a look put on again by us. Says what
    /// was picked again by the player, and is not left out any more.
    fn asked(&mut self, filed: u32, pieces: &[u32]) -> Vec<u32> {
        if self.count == 0 {
            return Vec::new();
        }
        if self.shown {
            self.last_shown = Some((filed, pieces.to_vec()));
            return Vec::new();
        }
        let here = *self.here.get_or_insert(self.saves.contains(&filed));
        if !here {
            return Vec::new();
        }
        // Put on her as it was last shown: picked again.
        let mut back = Vec::new();
        if let Some((shown, with)) = &self.last_shown {
            self.left_out.retain(|h| {
                let picked = with.contains(h) && pieces.contains(h);
                if picked {
                    back.push(*h);
                }
                !picked
            });
            if *shown == filed && self.outfit.contains(&filed) {
                // With it, what was made of it here, which is in the list beside it.
                self.outfit.clear();
                back.push(filed);
            }
        }
        if !back.is_empty() {
            self.count += 1;
        }
        if self.outfit.contains(&filed) || self.left_out.iter().any(|h| pieces.contains(h)) {
            keep_last(&mut self.saves, [filed]);
        }
        back
    }
}
static RESET: [Mutex<Reset>; settings::LEADS] = [const { Mutex::new(Reset::new()) }; settings::LEADS];
/// How many of each list are kept, the last ones.
const RESET_MOST: usize = 64;
/// The 12 bytes of the last outfit of the game's own asked for each lead (not a copy for a scene,
/// not a look of ours). Cleared when a session starts: the game gives its ids to other looks later.
static LAST_ASKED: [Mutex<Option<[u8; 12]>>; settings::LEADS] = [const { Mutex::new(None) }; settings::LEADS];

fn with_reset<T>(lead: usize, f: impl FnOnce(&mut Reset) -> T) -> T {
    f(&mut RESET[lead].lock().unwrap_or_else(|e| e.into_inner()))
}

/// Whether what has the content hash `filed` was worn by the lead at a reset, and is made again.
fn reset_again(lead: usize, filed: u32) -> bool {
    with_reset(lead, |r| r.again.contains(&filed))
}

/// Whether what has the content hash `filed` was worn by the lead at a Reset Outfit.
fn reset_outfit(lead: usize, filed: u32) -> bool {
    with_reset(lead, |r| r.on() && r.outfit.contains(&filed))
}

/// Whether a style piece is left out for the lead's character since a Reset Hair or Make-up.
fn style_reset(lead: usize, component: u32) -> bool {
    with_reset(lead, |r| r.on() && r.left_out.contains(&component))
}

/// Whether the outfit asked for now is for the ped shown in a salon, a shop, at the mirror or in the wardrobe.
fn for_the_shown(lead: usize) -> bool {
    with_reset(lead, |r| r.shown || r.beside)
}

fn own_clothes_kept(lead: usize) -> bool {
    with_reset(lead, |r| r.here == Some(true) && r.own_clothes)
}

/// Mixed into the key a look made of an outfit is kept under: 0 until the first reset.
fn reset_salt(count: u64) -> u64 {
    if count == 0 { 0 } else { count.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1 }
}

/// The same, told apart by whether the resets count for the outfit asked for now.
fn reset_key(lead: usize) -> u64 {
    with_reset(lead, |r| match r.count {
        0 => 0,
        n => reset_salt(n * 4 + u64::from(r.shown) + 2 * u64::from(r.here == Some(true))),
    })
}

/// While it lives, the outfit asked for is told to be for the ped shown in the salon, at the mirror
/// or in the wardrobe, or not: there the game dresses a ped of her beside the player's own (seen
/// 2026-12-18 in the log: every option there; at a load, the player's only).
/// With who takes the salon's style alone (`settings::styled`): there their own hair can be looked at too
/// (`mirror`), and one only looked at must not take the hairstyle just chosen off the player.
struct Shown(usize);

impl Shown {
    fn of(lead: usize, ped: u64, copy: bool) -> Shown {
        let styled = settings::styled(lead);
        if !styled && !LEADS[lead].clothes_on() {
            return Shown(lead);
        }
        let player = local_player();
        let beside = !copy && player >= 0x1_0000 && ped != player && mem::u64(ped as usize + 0x20).is_some_and(|m| mem::u64(player as usize + 0x20) == Some(m));
        // One put on again by us (`tick`) is as it was made, and nothing is left out of it either.
        let shown = beside || IN_TICK.load(Relaxed);
        let beside = beside && !IN_TICK.load(Relaxed);
        with_reset(lead, |r| (r.shown, r.beside) = (shown && styled, beside));
        if beside {
            if let Ok(mut last) = BESIDE_LAST.lock() {
                *last = Some(std::time::Instant::now());
            }
        }
        Shown(lead)
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        with_reset(self.0, |r| (r.shown, r.beside) = (false, false));
    }
}

/// The look last put on the ped shown there, the ped and when: put on it once more when its files are
/// in. Until then only the player's own ped was, and the one seen kept the make-up before (issue 8).
static SHOWN_LAST: [Mutex<Option<ShownLast>>; settings::LEADS] = [const { Mutex::new(None) }; settings::LEADS];
/// The look, the ped shown, and when.
type ShownLast = (usize, u64, std::time::Instant);
/// After this long the ped may be gone, and is left alone.
const SHOWN_MOST: std::time::Duration = std::time::Duration::from_secs(12);

/// When the game last dressed another ped of hers (wardrobe, salon or mirror open).
static BESIDE_LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
/// After this long without one, nothing is being picked any more.
const BESIDE_MOST: std::time::Duration = std::time::Duration::from_secs(120);

/// Whether the outfit last asked for a lead was only looked at, on the ped shown: `merge_current` is
/// then not what the lead wears (`worn_again`).
static LOOKED_AT: [AtomicBool; settings::LEADS] = [const { AtomicBool::new(false) }; settings::LEADS];
/// The look of ours last asked for the lead's own ped: its files and its state are kept however many
/// others are looked at.
static ON_LEAD: [AtomicUsize; settings::LEADS] = [const { AtomicUsize::new(0) }; settings::LEADS];

/// Whether a look held stays held once `worn` is asked for.
fn stays_held(look: usize, worn: usize, on_lead: usize, ahead: &[usize]) -> bool {
    look == worn || look == on_lead || ahead.contains(&look)
}

/// The game's own outfit last left on the ped shown.
static SHOWN_LEFT: Mutex<Option<[u8; 12]>> = Mutex::new(None);
/// Where those bytes are handed to the game from: it copies them at once.
static SHOWN_GIVEN: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Whether two outfits are the same but for their number.
fn same_but_for_id(shown: &[u8; 12], ours: &[u8; 12]) -> bool {
    shown[4..] == ours[4..] && shown[4..8] != [0; 4]
}

/// The game's own outfit handed to a scene's copy, for each lead: it copies the bytes at once.
static COPY_GIVEN: [[AtomicU64; 2]; settings::LEADS] = [const { [const { AtomicU64::new(0) }; 2] }; settings::LEADS];

/// Which of these a scene's copy is given: the first with its files in (0: not to be had).
fn copy_choice(looks: [u64; 4], loaded: impl Fn(u64) -> bool) -> Option<usize> {
    looks.iter().position(|l| *l != 0 && loaded(*l))
}

/// Whether the game's own outfit last asked for a lead (content `last`) can go on a copy wanted in the
/// content `wanted`: the very same, or one left on them as right for the character's body.
fn games_serves(last: u32, wanted: u32, left: bool) -> bool {
    last != 0 && (last == wanted || left)
}

/// What the counted tries of a look still due do when its time is up.
#[derive(Debug, PartialEq)]
enum Try {
    Put,
    Wait,
    Drop,
}

/// `left` 1 is the last try and 0 a look waited for: without its files that one is not given up, or
/// they would stay in the clothes of the look picked, which the game may save. `wanted`: it is still the one to wear.
fn next_try(left: u8, loaded: impl FnOnce() -> bool, wanted: impl FnOnce() -> bool) -> Try {
    if left > 1 {
        Try::Put
    } else if !wanted() {
        Try::Drop
    } else if loaded() {
        Try::Put
    } else {
        Try::Wait
    }
}

/// The outfit on the ped shown if it matches `look` of ours and its files are in.
fn shown_alike(lead: usize, ped: u64, look: usize) -> Option<u64> {
    if ped != local_player() || IN_TICK.load(Relaxed) || with_reset(lead, |r| r.shown) {
        return None;
    }
    let shown = (*SHOWN_LEFT.lock().ok()?)?;
    let mut ours = [0u8; 12];
    if !mem::bytes(look, &mut ours) || !same_but_for_id(&shown, &ours) {
        return None;
    }
    SHOWN_GIVEN[0].store(u64::from_le_bytes(shown[..8].try_into().ok()?), Relaxed);
    SHOWN_GIVEN[1].store(u64::from(u32::from_le_bytes(shown[8..].try_into().ok()?)), Relaxed);
    let at = SHOWN_GIVEN.as_ptr() as usize;
    // The game reuses outfit numbers: check it still has our pieces.
    let same = look_pieces(at as u64).zip(look_pieces(look as u64)).is_some_and(|(a, b)| same_pieces(&a, &b));
    (same && look_loaded(at)).then_some(at as u64)
}

/// Whether the game's own outfit can go on the player first, with ours over it once its files are
/// in. Only where the game's already shows her as she should be.
fn games_goes_first(
    asked: &[(u32, u32)],
    made: &[(u32, u32)],
    base: &[(u32, u32)],
    left: impl Fn(u32) -> bool,
    alien: impl Fn(u32) -> bool,
    garments: impl Fn(&[(u32, u32)]) -> Vec<u32>,
) -> bool {
    let worn = |p: &[(u32, u32)]| garments(p).into_iter().filter(|c| *c != ANKLE_MONITOR).collect::<Vec<_>>();
    !asked.iter().any(|p| crate::mirror::is_ours_in(0, p.0) || left(p.0)) && worn(asked) == worn(made) && game_look_unfit(asked, base, alien).is_none()
}

/// Whether a look is for the ped shown alone, not for the player: whatever is only looked at. The game
/// makes the next option of what the player wears, so one put on her too stayed in all that followed
/// (seen 2026-12-25 in a salon with more make-up: 122 times in four minutes; 1.3.5 knew it of Mandy's
/// own hairstyles only; reported of clothes, hair and its colour 2026-12-28). Once it is chosen the game asks
/// for it for the player's own ped, and that is not `shown`. A ped that has become the player since is the player's.
fn only_shown(ped: u64, player: u64) -> bool {
    ped != player
}

/// Adds to a list what is not in it yet, and keeps its last `RESET_MOST`.
fn keep_last(list: &mut Vec<u32>, new: impl IntoIterator<Item = u32>) {
    for x in new {
        if x != 0 && !list.contains(&x) {
            list.push(x);
        }
    }
    if list.len() > RESET_MOST {
        let extra = list.len() - RESET_MOST;
        list.drain(..extra);
    }
}

/// Tells the resets of every outfit the game puts together for a lead as someone else (not of a look put on again by
/// us, nor of a copy of her for a scene), before anything is made of it: also of those left as they are.
fn note_reset(lead: &Lead, appearance: u64, copy: bool) {
    if copy || !(settings::styled(lead.index) || lead.clothes_on()) || appearance < 0x1_0000 || IN_TICK.load(Relaxed) {
        return;
    }
    if mem::u8(appearance as usize + 8).is_none_or(|k| k & 0xf != 3) {
        return;
    }
    if !for_the_shown(lead.index) {
        keep_asked(lead.index, appearance);
    }
    if with_reset(lead.index, |r| r.count == 0) {
        return;
    }
    let (Some(filed), Some(pieces)) = (mem::u32(appearance as usize + 4), look_pieces(appearance)) else { return };
    let pieces: Vec<u32> = pieces.iter().map(|p| p.0).collect();
    let back = with_reset(lead.index, |r| r.asked(filed, &pieces));
    if !back.is_empty() {
        say(format_args!("reset: picked again by the player, no longer left out: {back:08x?}"));
    }
}

/// The outfit of the game's own last asked for a lead, for a reset.
fn note_asked(lead: usize, appearance: u64) {
    // Not one only looked at in the salon, at the mirror or in the wardrobe.
    if !for_the_shown(lead) {
        keep_asked(lead, appearance);
    }
}

fn keep_asked(lead: usize, appearance: u64) {
    let mut b = [0u8; 12];
    if appearance >= 0x1_0000 && mem::bytes(appearance as usize, &mut b) {
        if let Ok(mut last) = LAST_ASKED[lead].lock() {
            *last = Some(b);
        }
    }
}

/// The looks made for each lead before its last reset: not taken for an outfit of the same content
/// asked for later (`Lead::same_content`). Our looks are never freed, so an address is never another's.
static PRE_RESET: [Mutex<Vec<usize>>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];
const PRE_RESET_MOST: usize = 512;

/// Adds to the list the looks not in it yet, and keeps its last `PRE_RESET_MOST`.
fn keep_last_looks(list: &mut Vec<usize>, new: impl IntoIterator<Item = usize>) {
    for x in new {
        if x != 0 && !list.contains(&x) {
            list.push(x);
        }
    }
    if list.len() > PRE_RESET_MOST {
        let extra = list.len() - PRE_RESET_MOST;
        list.drain(..extra);
    }
}
static TICKS: AtomicU64 = AtomicU64::new(0);

/// How it stands with the character a lead is to wear, for the menu.
pub const NOT_YET: usize = 0;
pub const READY: usize = 1;
pub const NO_LOOKS: usize = 2;
pub const NOT_FOUND: usize = 3;

/// One of the two leads, and what is known of the character they wear.
pub struct Lead {
    index: usize,
    name: &'static str,
    key: u64,
    /// The lead's own model: its record and number, and its own default look (16 bytes of
    /// ours); 0 until the game's model map has it.
    record: AtomicUsize,
    number: AtomicUsize,
    own_look: AtomicUsize,
    /// The 16 bytes of ours that hold the other character's look, handed to the game.
    look: AtomicUsize,
    /// The character those bytes are of (its model key; 0: none taken yet), the hash its looks
    /// are filed under, how many looks it has, and how it stands ([`READY`], ...).
    other: AtomicU64,
    /// That character's own model (number and record), for "swap places": peds of it are
    /// dressed as the lead. `NO_MODEL` and 0 while no character is taken.
    other_number: AtomicUsize,
    other_record: AtomicUsize,
    /// Cleared when a session starts: the lead's own look's files are then asked for again
    /// for the character's model.
    stand_in_asked: AtomicBool,
    /// Cleared when a session starts: "body: theirs" then asks for the look's files again.
    body_asked: AtomicBool,
    filed: AtomicUsize,
    looks: AtomicUsize,
    status: AtomicUsize,
    busy: AtomicBool,
    /// Cleared when a session starts: the look's files are then asked for again.
    loaded: AtomicBool,
    /// The pieces of the look the lead wears now (the other character's body and clothes), for
    /// the guard against outfits with no body. Empty: not known.
    wearing_pieces: Mutex<Pieces>,
    /// What the every-frame hook last acted on: the character's key, the look, whether off.
    seen: Mutex<Option<(u64, usize, bool)>>,
    /// "Lucia's clothes" (Mandy Love): an outfit of Lucia's own (her body in it) put on the
    /// worn character as the character's body with that outfit's clothes. The composer's state
    /// the made look lives in (0: none yet), the 16 bytes of ours that hold it, the outfit it
    /// was made from (id, filed), whether the state is of a session before, a guard against
    /// two at once, and the outfits already said in the log.
    merge_states: Mutex<Vec<u32>>,
    /// Every Lucia's-clothes look made this session: (outfit id, filed, worn look) and the look.
    merge_made: Mutex<Vec<(OutfitKey, usize)>>,
    /// The Lucia's-clothes look the lead was last dressed in: given to the copies the game builds
    /// of her (cutscenes), which it builds from her first outfit of the session (seen 2026-12-08:
    /// her black top in the prison cutscene, where she wears the orange jumpsuit).
    merge_current: AtomicUsize,
    /// The looks made this session by what they were made of.
    merge_content: Mutex<Vec<(Pieces, usize)>>,
    /// Set while the session's first ped is built: no Lucia's-clothes look then. Built in one, the
    /// game took another path in the prison (seen 2026-12-08: her tank top after the mugshot, not
    /// the orange jumpsuit she keeps when built in the character's own look).
    merge_hold: AtomicBool,
    /// A Lucia's-clothes look put on again a moment later, its files loaded by then (seen
    /// 2026-12-08: the diner's grey hoodie, eaba8bc0:a03cdd16, showed as the prison's orange top,
    /// eaba8bc0:9ed83011, which the look made in its place no longer held): look, when, times left.
    merge_redo: Mutex<Option<(usize, std::time::Instant, u8)>>,
    /// The ped the last Lucia's-clothes look was put on: dressed again when its files are loaded,
    /// also while the player is the other lead (seen 2026-12-14: left in Mandy's own outfit, the
    /// one she is built in, for as long as the story keeps the player on Jason).
    merge_ped: AtomicU64,
    /// The character's body, head and hair the last Lucia's-clothes look was put together on.
    merge_base: Mutex<Pieces>,
    merge_stale: AtomicBool,
    merge_busy: AtomicBool,
    merge_said: Mutex<Vec<(u32, u32)>>,
    /// The character whose person was last told apart in the log.
    person_said: AtomicUsize,
    /// The outfit an event of the story put on her, kept on while it loads.
    event: Mutex<event::Event>,
}

impl Lead {
    const fn new(index: usize, name: &'static str, key: u64) -> Lead {
        Lead {
            index,
            name,
            key,
            record: AtomicUsize::new(0),
            number: AtomicUsize::new(NO_MODEL as usize),
            own_look: AtomicUsize::new(0),
            look: AtomicUsize::new(0),
            other: AtomicU64::new(0),
            other_number: AtomicUsize::new(NO_MODEL as usize),
            other_record: AtomicUsize::new(0),
            stand_in_asked: AtomicBool::new(false),
            body_asked: AtomicBool::new(false),
            filed: AtomicUsize::new(0),
            looks: AtomicUsize::new(0),
            status: AtomicUsize::new(NOT_YET),
            busy: AtomicBool::new(false),
            loaded: AtomicBool::new(true),
            wearing_pieces: Mutex::new(Vec::new()),
            seen: Mutex::new(None),
            merge_states: Mutex::new(Vec::new()),
            merge_made: Mutex::new(Vec::new()),
            merge_content: Mutex::new(Vec::new()),
            merge_current: AtomicUsize::new(0),
            merge_hold: AtomicBool::new(false),
            merge_redo: Mutex::new(None),
            merge_ped: AtomicU64::new(0),
            merge_base: Mutex::new(Vec::new()),
            merge_stale: AtomicBool::new(false),
            merge_busy: AtomicBool::new(false),
            merge_said: Mutex::new(Vec::new()),
            person_said: AtomicUsize::new(0),
            event: Mutex::new(event::Event::new()),
        }
    }
}

static LEADS: [Lead; settings::LEADS] = [Lead::new(0, "Lucia", LUCIA_KEY), Lead::new(1, "Jason", JASON_KEY)];

fn at(rva: usize) -> usize {
    BASE.load(Relaxed) + rva
}

#[derive(Clone, Copy)]
struct Model {
    number: u32,
    record: usize,
}

fn record_of(number: u32) -> Option<usize> {
    if number == NO_MODEL {
        return None;
    }
    let in_use = mem::u64(at(IN_USE))? as usize;
    if mem::u8(in_use + (number >> 3) as usize)? >> (number & 7) & 1 == 0 {
        return None;
    }
    let records = mem::u64(at(RECORDS))? as usize;
    let stride = mem::u32(at(STRIDE))? as usize;
    if records == 0 {
        return None;
    }
    let record = mem::u64(records + number as usize * stride)? as usize;
    (record != 0).then_some(record)
}

/// The model of `key`, the way the game's own lookup goes through its map.
fn lookup(key: u64) -> Option<Model> {
    let buckets = u64::from(mem::u32(at(MAP_COUNT))?);
    if key == 0 || buckets == 0 {
        return None;
    }
    let bucket = at(MAP_BUCKETS) + (key % buckets) as usize * BUCKET;
    let entries = (mem::u32(bucket + 4)? as usize).min(1 << 20);
    let (keys, numbers) = (mem::u64(bucket + 8)? as usize, mem::u64(bucket + 0x18)? as usize);
    let i = (0..entries).find(|&i| mem::u64(keys + i * 8) == Some(key))?;
    let number = mem::u32(numbers + i * 4)? & NO_MODEL;
    Some(Model { number, record: record_of(number)? })
}

/// Whether the one played now is this lead as someone who takes the salon's hair (`settings::styled`):
/// Lucia as Mandy, or as any other woman.
pub fn styled_played(index: usize) -> bool {
    let lead = &LEADS[index];
    let player = local_player();
    player >= 0x1_0000
        && settings::styled(index)
        && (index != 0 || settings::lucia_hair())
        // Asked every frame: only once taken (`ready_early`). Taken from here, while the save loads,
        // the game stops (Tequila 1.0.0 with a man in Jason's place).
        && lead.other.load(Relaxed) == settings::character(index).key
        && lead.wearing()
        && lead.body_theirs()
        && mem::u64(player as usize + 0x20).is_some_and(|r| r != 0 && r == lead.other_record.load(Relaxed) as u64)
}

fn local_player() -> u64 {
    mem::u64(at(LOCAL_PLAYER)).unwrap_or(0)
}

/// The player's ped (0: none yet).
pub(crate) fn player() -> u64 {
    local_player()
}

/// The key of the lead built from the model with this key. `None`: no lead is.
pub(crate) fn lead_built_as(key: u64) -> Option<u64> {
    LEADS
        .iter()
        .find(|l| {
            let record = l.other_record.load(Relaxed);
            l.body_theirs() && record > 0x1_0000 && key != 0 && mem::u64(record + 0x60) == Some(key)
        })
        .map(|l| settings::LEAD_KEYS[l.index])
}

/// Whether a scene's own dirt is on a lead now.
pub(crate) fn scene_dirt(lead: usize) -> bool {
    SCENE[lead].try_lock().is_ok_and(|s| !s.is_empty())
}

/// Whether the every-frame hook is dressing someone now.
pub(crate) fn busy() -> bool {
    IN_TICK.load(Relaxed)
}

/// The pieces a lead has on as who shows their exercise, for the log. `None`: not so now.
pub fn worn_now(index: usize) -> Option<Vec<(u32, u32)>> {
    let lead = &LEADS[index];
    if !lead.trains() || !lead.body_theirs() || lead.merge_stale.load(Relaxed) {
        return None;
    }
    if let Some(left) = PENDING[index].try_lock().ok()?.as_ref() {
        return Some(left.0.clone());
    }
    let now = lead.merge_current.load(Relaxed);
    lead.merge_content.try_lock().ok()?.iter().find(|c| c.1 == now).map(|c| c.0.clone())
}

/// Whether the game put the outfit together.
fn composed_by_the_game(appearance: u64) -> bool {
    mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 3)
}

/// For `anim`: the record of the character's model while the lead is built from it, and the movement
/// group that record names for the character. `None`: not now, or (the group) not known.
pub fn anim_lead(index: usize) -> Option<(usize, Option<u32>)> {
    let lead = &LEADS[index];
    let record = lead.other_record.load(Relaxed);
    (lead.body_theirs() && record >= 0x1_0000).then(|| (record, own_group(record)))
}

/// The character's own word at `RECORD_GROUP`: as noted when the lead's was lent in its place, else what
/// the record holds. A lead's group is no character's own.
fn own_group(record: usize) -> Option<u32> {
    let lent = LENT.lock().ok()?;
    let noted = lent.iter().flatten().find(|l| l.0 == record).and_then(|l| l.1.iter().find(|w| w.0 == RECORD_GROUP)).map(|w| w.1);
    noted.or_else(|| mem::u32(record + RECORD_GROUP)).filter(|w| *w != 0 && crate::anim::BASES.iter().all(|b| b.0 != *w))
}

type DefaultLook = unsafe extern "win64" fn(*mut u8, u32, u32);
type LoadLook = unsafe extern "win64" fn(*mut u8, u32, *const u8, u8);
type OutfitRecordOf = unsafe extern "win64" fn(*const u8) -> u64;
type Dress = unsafe extern "win64" fn(u64, *const u8, u8, u64, *const u8, *const u8) -> u8;

/// The game's routines this calls, on its own threads, with the arguments its own code gives them.
fn default_look() -> DefaultLook {
    unsafe { std::mem::transmute(at(DEFAULT_LOOK)) }
}
fn load_look() -> LoadLook {
    unsafe { std::mem::transmute(at(LOAD_LOOK)) }
}

/// A model's look of that number, as the game's routine fills it (12 bytes of the 16), and the
/// hash it is filed under.
fn look_of(number: u32, index: usize) -> ([u8; 16], u32) {
    let mut look = [0u8; 16];
    // SAFETY: the game's routine that fills a model's default appearance, 16 bytes of ours.
    unsafe { default_look()(look.as_mut_ptr(), number, index as u32) };
    (look, u32::from_le_bytes([look[4], look[5], look[6], look[7]]))
}

/// Lucia's own head-side pieces (head, hair base, eyes, teeth) and the ones that mark her as Lucia,
/// from the Modmee Character Editor (g_lucia_face, g_lucia_ident; GPL-3.0): never put on the character.
const LUCIA_FACE: [u32; 13] = [
    0x9b09_8d4e, 0x144e_6ee3, 0x2e50_b2e8, 0x5305_781b, 0x776b_20b8, 0xadb2_06b7, 0x9a20_772d, 0x72c8_3830, 0x07d2_7af3, 0x492e_ee75,
    0x1058_a252, 0x02b8_4ee7, 0xafa8_b4c2,
];

/// Lucia's pieces in no table that every outfit of hers holds (seen 2026-12-11 in all four of
/// her outfits of a save, the prison jumpsuit's included): her skin and body, not clothing.
/// Never put on the character.
const LUCIA_SKIN: [u32; 8] = [
    0x09ee_558b, 0x117d_2b10, 0x20b0_fcc8, 0x3556_a951, 0x446b_58a5, 0x9d40_f390, 0x9df0_6b83, 0xc59b_1098,
];

/// Mandy's pieces in no table that all nine of her looks hold (read 2026-12-13 by putting each
/// look on in turn): her body and skin, kept under Lucia's clothes. Her other pieces in no
/// table are a look's own clothes.
const MANDY_BODY: [u32; 23] = [
    0x03ff_7512, 0x0a2d_00a2, 0x14e0_819e, 0x1959_e557, 0x53f9_a174, 0x5d78_8b10, 0x72c8_3830, 0x75d9_6b01,
    0x7733_f39e, 0x78db_dd55, 0x8ee4_1e40, 0x9342_c964, 0x9a20_772d, 0xa28d_f068, 0xa58d_2940, 0xadb2_06b7,
    0xba26_c63b, 0xbdee_046e, 0xca9a_0cef, 0xe180_d739, 0xe2cf_81e3, 0xe50b_1137, 0xe989_04df,
];

/// The lipstick of Mandy's look, part of her make-up.
const MANDY_LIPSTICK: u32 = 0xb88e_9961;

/// Whether a piece of Mandy's look is her person.
fn mandys(component: u32) -> bool {
    zrox::is_identity(component) || MANDY_BODY.contains(&component) || component == MANDY_LIPSTICK
}

/// The outfit put together: the character's body pieces in no table (MANDY_BODY) go first, then Lucia's
/// outfit pieces in no table (the prison jumpsuit) over them, then the character's person from the
/// tables (head, hair, body), what the salon put on (`style`) and Lucia's clothing last. What is chosen
/// takes the place of the character's own; of Mandy's (`mandy`), her lipstick that of no make-up with
/// chosen takes the place of the character's own; Mandy's lipstick (`mandy`) stays off under a
/// make-up with lips.
fn put_together(base: &[(u32, u32)], unknown: &[(u32, u32)], style: &[(u32, u32)], wearable: &[(u32, u32)], mandy: bool) -> Pieces {
    let (person, own_unknown): (Pieces, Pieces) = base.iter().copied().partition(|p| zrox::is_identity(p.0));
    let stays = |p: &&(u32, u32)| !style::gives_way(0, p.0, style) && !(mandy && style::lips_give_way(p.0, style));
    let chosen = style.iter().filter(|p| !(mandy && p.0 == MANDY_LIPSTICK));
    own_unknown.iter().chain(unknown).chain(person.iter()).filter(stays).chain(chosen).chain(wearable).copied().collect()
}

/// Lucia's other skin and hair, in no table, that a story outfit brings in place of her usual
/// ones (the boat party, 2026-12-14: 14 pieces where LUCIA_SKIN and part of LUCIA_BODY go).
/// Put on Mandy they stayed for good: the game takes garments off, not a person's skin.
const LUCIA_ALT: [u32; 14] = [
    0x7a9e_12e3, 0x91cf_418b, 0x0050_0c4f, 0xf152_31f2, 0x5c47_ac5c, 0xb969_1420, 0x70da_e552, 0xa91a_1d63,
    0x5a6b_247b, 0x8b38_9e51, 0xbbbe_4fd0, 0x7dcc_630e, 0xfa9b_99fc, 0x0593_44fc,
];
/// Pieces in no table that her outfits with her usual skin hold: clothing, never learned as skin.
const LUCIA_KNOWN_CLOTHES: [u32; 2] = [0x6f49_ee5a, 0xc370_5dc9];

/// Lucia's everyday clothes, as {component, variant}: an outfit of the story's own (seen 2026-12-14
/// 04:39), tank top, black cargo trousers, high tops, necklace, bracelet and earrings. Put on when an outfit on Lucia's own body is the character's own, and with the mod off: long stretches of the
/// story leave no way to change her clothes by hand. (Up to version 5 they were what she wears at
/// home, without trousers, and the game took them into the save.)
const LUCIA_DAILY: [(u32, u32); 6] = [
    (0x4653_283c, 0x44e2_1c90), (0x5d85_91e7, 0x44e2_1c90), (0xc3a0_87dc, 0x84ad_9a62),
    (0x6539_db49, 0x44e2_1c90), (0x4f4a_1246, 0x44e2_1c90), (0xdc09_f658, 0x1e2f_0834),
];

/// Her ankle monitor: the one piece of hers the game files under `anklets` (her catalogue). Until 1.3.5 it
/// was one of the everyday clothes, so she had it again after the story had taken it off (chapter 2), and
/// the game took it into the save. Now it goes by the story (`story_monitor`).
const ANKLE_MONITOR: u32 = 0x843b_3916;

/// Whether she is to wear it: as the stage of the story has it, or never with `ankle_monitor = off`.
/// `None`: not known, or just taken off: the outfit stays as the game gave it.
fn story_monitor() -> Option<bool> {
    if !settings::ankle_monitor() {
        return Some(false);
    }
    let now = crate::remembered::in_monitor(BASE.load(Relaxed), ANKLE_MONITOR);
    let told = now.map_or(0, |on| 1 + on as usize);
    if told != 0 && MONITOR_TOLD.swap(told, Relaxed) != told {
        say(format_args!("ankle monitor: at this stage of the story Lucia {}", if now == Some(true) { "wears it" } else { "no longer wears it: taken off every outfit" }));
    }
    now
}

/// What `story_monitor` said last; 0 when a session starts.
static MONITOR_TOLD: AtomicUsize = AtomicUsize::new(0);

/// An outfit as the story has it: past the first stage without it. In the first the game's own outfits
/// bring it, and the everyday clothes (`daily`) get it here.
fn as_the_story(pieces: Pieces, daily: bool, monitor: Option<bool>) -> Pieces {
    match monitor {
        Some(false) => without_monitor(pieces),
        Some(true) if daily && !pieces.iter().any(|p| p.0 == ANKLE_MONITOR) => pieces.into_iter().chain([(ANKLE_MONITOR, 0x44e2_1c90)]).collect(),
        _ => pieces,
    }
}

/// An outfit without it, unless nothing else is worn in it (no look could be made then).
fn without_monitor(pieces: Pieces) -> Pieces {
    if pieces.iter().any(|p| p.0 != ANKLE_MONITOR && zrox::is_wearable(p.0)) { pieces.into_iter().filter(|p| p.0 != ANKLE_MONITOR).collect() } else { pieces }
}

/// Lucia's everyday clothes in place of the character's own outfit, with what the story added to it.
fn everyday(pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> Pieces {
    pieces.iter().filter(|p| p.0 == ANKLE_MONITOR || story_piece(p.0, worn)).chain(LUCIA_DAILY.iter()).copied().collect()
}

/// A story piece of Lucia's outfit: in no table, and none of the two persons' bodies.
fn story_piece(component: u32, worn: &[(u32, u32)]) -> bool {
    component != 0xc370_5dc9
        && !zrox::is_wearable(component)
        && !zrox::is_identity(component)
        && !LUCIA_BODY.contains(&component)
        && !LUCIA_FACE.contains(&component)
        && !LUCIA_SKIN.contains(&component)
        && !MANDY_BODY.contains(&component)
        && component != MANDY_LIPSTICK
        && !worn.iter().any(|w| w.0 == component)
        && !lucia_alt(component)
        // Dirt and make-up are the game's states, never the story's pieces.
        && !crate::states::is_state(component)
}

/// Whether an outfit asked for as Lucia's is the character's own: three or more garments of the
/// look she wears. (An outfit of Lucia's shares one at most, 4c8626cc.) Never the prison
/// jumpsuit (6f49ee5a), nor an outfit on Lucia's own body with a story piece: a scene's.
fn own_attire(pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> bool {
    let own = pieces.iter().filter(|p| zrox::is_wearable(p.0) && worn.iter().any(|w| w.0 == p.0)).count();
    own >= 3
        && !pieces.iter().any(|p| p.0 == 0x6f49_ee5a)
        && !(lucias_body(pieces) && pieces.iter().any(|p| story_piece(p.0, worn)))
}

/// Whether the character's own clothes in an outfit are theirs to wear, and no everyday clothes of the lead's go on in its
/// place: since a Reset Outfit (`kept`), and in what the game holds on the character's own body (`rebuilt`). Picked one by
/// one or saved with others, they are not told from the saves the first versions spoiled (2026-12-14), and Lucia's
/// everyday clothes in their place took what was chosen with them (2026-12-28).
fn own_stays(kept: bool, rebuilt: bool) -> bool {
    kept || rebuilt
}

/// Whether a piece is a garment by the game's own slots. The tables, made for Lucia, take two pieces of
/// the men's bodies for garments (6f26d753, Jason's, and 255eb328, Raul's), so they only tell what the
/// game does not.
fn garment(component: u32) -> bool {
    slots::garment(component).unwrap_or_else(|| zrox::is_wearable(component) || !zrox::is_identity(component) && style::part(component).is_none())
}

/// The man in Jason's place: his person but for what gives way to the hair and beard chosen, these, and the
/// clothes last.
fn his_pieces(looks: Option<&crate::looks::Looks>, person: &[(u32, u32)], style: &[(u32, u32)], clothes: &[(u32, u32)]) -> Pieces {
    let stays = |p: &&(u32, u32)| !looks.is_some_and(|l| l.gives_way(p.0, style));
    person.iter().filter(stays).chain(style).chain(clothes).copied().collect()
}

/// Whether a piece is of Jason's own body. One of the list is a level of his exercise: where that shows on who is in his
/// place, it is theirs too.
fn jasons(component: u32) -> bool {
    JASON_BODY.contains(&component) && !(crate::fitness::on(1) && crate::fitness::kept(1, component))
}

/// Whether an outfit of the game's is a whole person, Jason or who is in his place, with no garment on (his 4f29237b;
/// the shower asks for one), not one read before all of it is in.
fn no_garment_on(pieces: &[(u32, u32)], person: &[(u32, u32)], garment: impl Fn(u32) -> bool) -> bool {
    let held = |body: &[u32]| !body.is_empty() && body.iter().filter(|c| pieces.iter().any(|p| p.0 == **c)).count() * 3 >= body.len() * 2;
    !pieces.iter().any(|p| garment(p.0)) && (held(&JASON_BODY) || held(&person.iter().map(|p| p.0).collect::<Vec<_>>()))
}

/// Whether an outfit asked for as Lucia's is a whole person, she herself (by her torso and legs) or who is in her place
/// (`person`), not one read before all of it is in.
fn whole_her(asked: &[(u32, u32)], person: &[(u32, u32)]) -> bool {
    let has = |c: u32| asked.iter().any(|p| p.0 == c);
    has(0x07d2_7af3) && has(0x492e_ee75) || !person.is_empty() && person.iter().filter(|p| has(p.0)).count() * 3 >= person.len() * 2
}

/// Whether a person has a body from the neck down: the torso and the legs, one mesh each for all men, that close at the
/// waist (Kent Paul, Merman and Papa Audacity lack one or both).
fn whole_body(person: &[(u32, u32)], slot_of: impl Fn(u32) -> Option<u32>) -> bool {
    [0x3817_131d, 0x4492_5bfd].iter().all(|place| person.iter().any(|p| slot_of(p.0) == Some(*place)))
}

/// As `own_attire` for a man: nearly all of the outfit's garments are the look's own (Jason has many in
/// common with them: 25 of Cal's, 75 of Dre'Quan's).
fn his_attire(pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> bool {
    if pieces.iter().any(|p| jasons(p.0)) {
        return false;
    }
    let all: Vec<u32> = pieces.iter().map(|p| p.0).filter(|c| garment(*c)).collect();
    let own = all.iter().filter(|c| worn.iter().any(|w| w.0 == **c)).count();
    own >= 3 && own * 5 >= all.len() * 4
}

/// The same for story outfits met later: learned from the outfit, kept in a file beside the DLL.
static ALT_LEARNED: Mutex<Option<Vec<u32>>> = Mutex::new(None);

fn alt_file() -> Option<std::path::PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap-learned.txt"))
}

/// Whether a piece is another skin or hair of Lucia's.
pub(crate) fn lucia_alt(component: u32) -> bool {
    // The game's exercise pieces are never left out of hers, where they show (`fitness`).
    if crate::fitness::on(0) && crate::fitness::is_piece(0, component) {
        return false;
    }
    if LUCIA_ALT.contains(&component) {
        return true;
    }
    let Ok(mut learned) = ALT_LEARNED.lock() else { return false };
    learned
        .get_or_insert_with(|| {
            let text = alt_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
            text.lines().filter_map(|l| u32::from_str_radix(l.trim(), 16).ok()).collect()
        })
        .contains(&component)
}

/// The salon's and mirror's pieces that go on her, but those removed by a reset. A stand-in gives
/// Mandy's own hairstyle (`mirror::hers_for`), after the reset's filter.
fn salon_style(pieces: &[(u32, u32)], worn: &[(u32, u32)], reset: impl Fn(u32) -> bool) -> Pieces {
    style::chosen(pieces, worn, lucias_body(pieces)).into_iter().filter(|p| !reset(p.0)).map(crate::mirror::hers_for).collect()
}

/// Which of Mandy's own tattoos were removed at the studio (`picked::removed`), by what was put on her last in a lead's
/// place. For an outfit on the lead's own body, which does not tell.
static TATTOOS_OFF: [AtomicU32; settings::LEADS] = [const { AtomicU32::new(0) }; settings::LEADS];

/// Whether an outfit that is not on the lead's own body was put together on someone else than the one of `key`, whose look
/// is `worn`: a save of when that one was picked. By their body alone, as nails, a tattoo or a hairstyle another person has
/// may have been picked (`personal`), and never by the exercise, which the game puts on whoever is there.
fn on_another(key: u64, pieces: &[(u32, u32)], worn: &[(u32, u32)], personal: impl Fn(u32) -> bool) -> bool {
    let body: Pieces = pieces.iter().filter(|p| !personal(p.0) && !(0..settings::LEADS).any(|l| crate::fitness::is_piece(l, p.0))).copied().collect();
    let told = crate::others::ALL.iter().any(|o| o.key == key);
    told && crate::others::whose(&body, key).is_some_and(|o| o.key != key) || !someone_elses(&body, worn).is_empty()
}

/// The character's own look plus the exercise pieces of the outfit asked for.
fn with_training(index: usize, own: &[(u32, u32)], asked: &[(u32, u32)]) -> Pieces {
    own.iter().copied().chain(asked.iter().filter(|p| crate::fitness::kept(index, p.0) && !own.iter().any(|o| o.0 == p.0)).copied()).collect()
}

/// Whether a piece is of the lead's exercise where that does not show on who is in their place (`trains`): with the switch
/// off, one of the story's outfits put it on them. Mandy's stays, and gives nothing (`fitness`).
fn unshown(lead: usize, trains: bool, component: u32) -> bool {
    !trains && !settings::mandy(lead) && crate::fitness::kept(lead, component)
}

/// Whether a piece of this slot can be another skin or hair (`skins`: where those known go; none: not told). One
/// whose slot is not told is worn, not learned: it may be a mod's.
fn goes_where_skins_do(slot: Option<u32>, skins: &[u32]) -> bool {
    skins.is_empty() || slot.is_some_and(|s| skins.contains(&s))
}

/// An outfit with Lucia's own body but without most of her usual skin brings another skin: its
/// pieces in no table are that. The prison jumpsuit comes with her usual skin, so it is not.
pub(crate) fn learn_alt(pieces: &[(u32, u32)], worn: &[(u32, u32)]) {
    let has = |c: u32| pieces.iter().any(|p| p.0 == c);
    // Only what goes where her skins do: the tattoos a character has are in no table either (1.3.5).
    let skins: Vec<u32> = LUCIA_SKIN.iter().chain(&LUCIA_ALT).filter_map(|c| slots::slot_of(*c)).collect();
    let usual = LUCIA_SKIN.iter().filter(|c| has(**c)).count();
    if !has(0x07d2_7af3) || !has(0x492e_ee75) || usual * 2 >= LUCIA_SKIN.len() {
        return;
    }
    let new: Vec<u32> = pieces
        .iter()
        .map(|p| p.0)
        .filter(|c| {
            !zrox::is_wearable(*c)
                && !zrox::is_identity(*c)
                && !LUCIA_BODY.contains(c)
                && !LUCIA_FACE.contains(c)
                && !LUCIA_SKIN.contains(c)
                && !LUCIA_KNOWN_CLOTHES.contains(c)
                && !MANDY_BODY.contains(c)
                && !worn.iter().any(|w| w.0 == *c)
                && style::part_on(0, *c).is_none()
                && !lucia_alt(*c)
                && !crate::fitness::is_piece(0, *c)
                && goes_where_skins_do(slots::slot_of(*c), &skins)
        })
        .collect();
    // One or two are more likely a garment missing from the tables than a whole skin.
    if new.len() < 4 {
        return;
    }
    let Ok(mut learned) = ALT_LEARNED.lock() else { return };
    let all = learned.get_or_insert_with(Vec::new);
    all.extend(&new);
    let text: String = all.iter().map(|c| format!("{c:08x}\n")).collect();
    let saved = alt_file().is_some_and(|f| std::fs::write(f, text).is_ok());
    let shown: Vec<String> = new.iter().map(|c| format!("{c:08x}")).collect();
    say(format_args!("a story outfit brings another skin or hair of Lucia's, {} pieces, never put on the character (saved: {saved}): {}", new.len(), shown.join(" ")));
}

/// Has the game load a look's files for a model, as its make-the-player routine does.
fn ask_files(number: u32, look: usize) {
    let out: &'static mut [u8; 0x40] = Box::leak(Box::new([0u8; 0x40]));
    // SAFETY: the game's loader with the arguments its make-the-player routine gives it.
    unsafe { load_look()(out.as_mut_ptr(), number, look as *const u8, 1) };
}

impl Lead {
    /// The lead's own model, once the game's model map has it: its record, its number, and
    /// its own default look.
    fn known(&self) -> bool {
        if self.record.load(Relaxed) != 0 {
            return true;
        }
        let Some(own) = lookup(self.key) else {
            return false;
        };
        if self.busy.swap(true, Relaxed) {
            return false;
        }
        if self.record.load(Relaxed) == 0 {
            let look: &'static mut [u8; 16] = Box::leak(Box::new(look_of(own.number, 0).0));
            self.own_look.store(look.as_ptr() as usize, Relaxed);
            self.number.store(own.number as usize, Relaxed);
            self.record.store(own.record, Relaxed);
        }
        self.busy.store(false, Relaxed);
        true
    }

    /// Whether the lead is to wear another character now, and that character's look is taken.
    fn wearing(&self) -> bool {
        let key = settings::character(self.index).key;
        if key == 0 || settings::restore() || !self.known() {
            return false;
        }
        if self.other.load(Relaxed) == key {
            return self.status.load(Relaxed) == READY;
        }
        if self.busy.swap(true, Relaxed) {
            return false;
        }
        let taken = self.take(key);
        self.busy.store(false, Relaxed);
        taken
    }

    /// Takes the character of `key`: counts its looks, takes the one asked for into our 16
    /// bytes, and has the game load that look's files for the lead's model.
    fn take(&self, key: u64) -> bool {
        let who = settings::character(self.index).name;
        self.other_number.store(NO_MODEL as usize, Relaxed);
        self.other_record.store(0, Relaxed);
        let Some(other) = lookup(key) else {
            self.looks.store(0, Relaxed);
            self.status.store(NOT_FOUND, Relaxed);
            self.other.store(key, Relaxed);
            say(format_args!("{} wears: {who} (key {key:#018x}) is not among the game's models: left as the game has them", self.name));
            return false;
        };
        let filed = mem::u32(other.record + RECORD_WARDROBE).unwrap_or(0);
        // The character's looks: numbers from 0 for as long as the look is filed under the
        // character's own hash and is not the first one again.
        let mut count = 0;
        let mut first = 0u32;
        while filed != 0 && count < MOST_LOOKS {
            let (look, under) = look_of(other.number, count);
            let id = u32::from_le_bytes([look[0], look[1], look[2], look[3]]);
            if under != filed || (count > 0 && id == first) {
                break;
            }
            if count == 0 {
                first = id;
            }
            count += 1;
        }
        if count == 0 {
            self.looks.store(0, Relaxed);
            self.status.store(NO_LOOKS, Relaxed);
            self.other.store(key, Relaxed);
            say(format_args!(
                "{} wears: {who} (model {}) has no looks of its own (filed under {filed:#010x}): cannot be worn, left as the game has them",
                self.name, other.number
            ));
            return false;
        }
        // The look asked for, or the character's last one.
        let index = settings::look(self.index).min(count - 1);
        let new = look_of(other.number, index).0;
        let look = match self.look.load(Relaxed) {
            0 => {
                let fresh: &'static mut [u8; 16] = Box::leak(Box::new([0u8; 16]));
                self.look.store(fresh.as_ptr() as usize, Relaxed);
                fresh.as_ptr() as usize
            }
            there => there,
        };
        // SAFETY: the 16 bytes of ours for this lead's look, written on the game's own thread.
        unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
        ask_files(self.number.load(Relaxed) as u32, look);
        self.note_pieces(look);
        self.filed.store(filed as usize, Relaxed);
        self.looks.store(count, Relaxed);
        // `loaded` is left as it is: the files are asked for again when the lead's ped is
        // built this session, as the built-in mod and alpha 4.0 did.
        self.other_number.store(other.number as usize, Relaxed);
        self.other_record.store(other.record, Relaxed);
        self.stand_in_asked.store(false, Relaxed);
        self.status.store(READY, Relaxed);
        self.other.store(key, Relaxed);
        say(format_args!(
            "{} wears: peds of {}'s model {} (record {:#x}) are dressed as {who} in {:02x?} (model {}, look {index} of {count}); its files were asked for",
            self.name,
            self.name,
            self.number.load(Relaxed),
            self.record.load(Relaxed),
            &new[..12],
            other.number
        ));
        // What of the barber's and of his own he has, for Jason's place.
        if self.index == 1 {
            match crate::looks::of(1, key) {
                Some(l) => say(format_args!(
                    "{} wears: {who}'s own at the barber's and at the mirror: his default, {} more hairstyles and {} more beards{}; not offered: {}; the hair of the chest stays his own{}",
                    self.name,
                    l.hair.len(),
                    l.beard.len(),
                    if settings::styled(1) { "" } else { " (off now: jason_hair, jason_wardrobe or jason_model)" },
                    crate::looks::left_out(key).unwrap_or("nothing"),
                    if l.pieces.is_empty() { "; no hair nor beard in any of his looks" } else { "" }
                )),
                None => say(format_args!("{} wears: nothing is known of {who}'s hair and beard as a man's: the barber's and the mirror's do not go on them, and their menus are the game's", self.name)),
            }
        }
        if !settings::own_kind(self.index) {
            let kind = match settings::character(self.index).kind {
                b'f' => "a woman",
                b'm' => "a man",
                _ => "not told by the name",
            };
            say(format_args!(
                "{} wears: {who} is {kind}, not of {}'s kind: {}'s own clothes are not put on {who} (the look picked stays), and the story's own {who} is not shown as {}",
                self.name, self.name, self.name, self.name
            ));
        }
        true
    }

    /// Asks the game to dress the player (if a ped of this lead's model) in `look` at once.
    fn dress_player(&self, look: usize, what: &str) -> bool {
        let player = local_player();
        let model = mem::u64(player as usize + 0x20);
        let theirs = self.body_theirs() && model == Some(self.other_record.load(Relaxed) as u64);
        if player == 0 || (model != Some(self.record.load(Relaxed) as u64) && !theirs) {
            say(format_args!("  the player is not {} now: it shows when the game next dresses them", self.name));
            return true;
        }
        // SAFETY: two of the game's routines with the arguments its own code gives them.
        let (record_of, dress): (OutfitRecordOf, Dress) = unsafe { (std::mem::transmute(at(OUTFIT_RECORD_OF)), std::mem::transmute(at(DRESS))) };
        // SAFETY: as above, on the game's own thread.
        let record = unsafe { record_of(look as *const u8) } as usize;
        let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
            say(format_args!("  the outfit record of {what} was not found: it shows when the game next dresses them"));
            return false;
        };
        let blocks = [[0u8; 32]; 2];
        // SAFETY: as above; the blocks are ours and empty.
        let done = unsafe { dress(player, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
        say(format_args!("  the game was asked to dress the player's ped at {player:#x} in {what}: {}", if done != 0 { "taken" } else { "refused" }));
        done != 0
    }

    /// The same for the lead's ped while the player is someone else: the ped the look was last
    /// put on, if it is still there and still of her model.
    fn dress_away(&self, look: usize, what: &str) {
        let ped = self.merge_ped.load(Relaxed);
        let hers = self.record.load(Relaxed) as u64;
        let theirs = self.body_theirs() && mem::u64(ped as usize + 0x20) == Some(self.other_record.load(Relaxed) as u64);
        if ped < 0x1_0000 || ((hers == 0 || mem::u64(ped as usize + 0x20) != Some(hers)) && !theirs) {
            say(format_args!("  {}'s ped is gone: it shows when the game next dresses her", self.name));
            return;
        }
        // SAFETY: as in `dress_player`: the same two routines, on the game's own thread, with a
        // ped just read to be of this lead's model.
        let (record_of, dress): (OutfitRecordOf, Dress) = unsafe { (std::mem::transmute(at(OUTFIT_RECORD_OF)), std::mem::transmute(at(DRESS))) };
        let record = unsafe { record_of(look as *const u8) } as usize;
        let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else {
            say(format_args!("  the outfit record of {what} was not found"));
            return;
        };
        let blocks = [[0u8; 32]; 2];
        // SAFETY: as above; the blocks are ours and empty.
        let done = unsafe { dress(ped as _, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
        say(format_args!("  the game was asked to dress {}'s ped at {ped:#x} (not the player) in {what}: {}", self.name, if done != 0 { "taken" } else { "refused" }));
    }

    /// The same for the ped shown in the salon, at the mirror or in the wardrobe (`SHOWN_LAST`), if it
    /// is still one of the player's model and kind: the one the player looks at.
    fn dress_shown(&self, look: usize, ped: u64) {
        let player = local_player();
        let same = |at: usize| mem::u64(ped as usize + at).is_some_and(|v| v != 0 && mem::u64(player as usize + at) == Some(v));
        if player < 0x1_0000 || ped < 0x1_0000 || ped == player || !same(0) || !same(0x20) {
            return;
        }
        // SAFETY: as in `dress_player`: the same two routines, on the game's own thread, with a ped
        // just read to be of the player's class and model.
        let (record_of, dress): (OutfitRecordOf, Dress) = unsafe { (std::mem::transmute(at(OUTFIT_RECORD_OF)), std::mem::transmute(at(DRESS))) };
        let record = unsafe { record_of(look as *const u8) } as usize;
        let Some(token) = mem::u64(record + 0x3d8).filter(|_| record >= 0x1_0000) else { return };
        let blocks = [[0u8; 32]; 2];
        // SAFETY: as above; the blocks are ours and empty.
        let done = unsafe { dress(ped, look as *const u8, 2, token, blocks[0].as_ptr(), blocks[1].as_ptr()) };
        say(format_args!("  the ped shown to the player at {ped:#x} (salon, mirror or wardrobe) is dressed in it too, its files in: {}", if done != 0 { "taken" } else { "refused" }));
    }

    /// After a change of the character or of the look, or the mod turned on: the look asked
    /// for is taken into the same 16 bytes, its files asked for, and the player dressed in it.
    fn put_on(&self) {
        if !self.wearing() {
            return;
        }
        let Some(other) = lookup(self.other.load(Relaxed)) else {
            return;
        };
        let count = self.looks.load(Relaxed).max(1);
        let index = settings::look(self.index).min(count - 1);
        let (new, under) = look_of(other.number, index);
        if under as usize != self.filed.load(Relaxed) {
            say(format_args!("{} wears: {} has no look {index}: the look stays as it is", self.name, settings::character(self.index).name));
            return;
        }
        let look = self.look.load(Relaxed);
        // SAFETY: the 16 bytes of ours for this lead's look, written on the game's own thread.
        unsafe { std::ptr::copy_nonoverlapping(new.as_ptr(), look as *mut u8, 12) };
        ask_files(self.number.load(Relaxed) as u32, look);
        self.note_pieces(look);
        say(format_args!("{} wears: the look is now {:02x?} ({}, look {index})", self.name, &new[..12], settings::character(self.index).name));
        self.dress_player(look, "the other look");
    }

    /// The lead as the game has them again, at once: dressed in their own default look.
    fn take_off(&self) {
        let own = self.own_look.load(Relaxed);
        if !self.known() || own == 0 {
            return;
        }
        ask_files(self.number.load(Relaxed) as u32, own);
        self.dress_player(own, "their own default look");
    }

    /// Has the game load the look's files for the lead's model if this session has not yet.
    fn files_this_session(&self, look: u64) {
        // Never a look put together here while the mod is off: the load would not end.
        if !self.wearing() && mem::u8(look as usize + 8).is_some_and(|k| k & 0xf == 3) {
            return;
        }
        if self.loaded.swap(true, Relaxed) || look == 0 {
            return;
        }
        ask_files(self.number.load(Relaxed) as u32, look as usize);
        say(format_args!("{} wears: a new session: the look's files were asked for again", self.name));
    }

    /// 1.3.5 (GitHub issue #10), the way back for Lucia: the game remembers her person (body, skin, hair)
    /// from what her ped wore, so a save made with the mod has Mandy's. Without the mod her body was then
    /// in no outfit: only eyes, teeth and clothes were drawn. Her default look in its place (until 1.3.3)
    /// could not be changed, and a story outfit that brought a part of her body left Mandy's in with it.
    /// Now the outfit asked for is made again on her own body, with its clothes; the game takes her person
    /// from that the same way. `None`: it could not be made, her default look as before.
    fn own_body_again(&self, appearance: u64, asked: &[(u32, u32)], own: u64) -> Option<u64> {
        if let Some(look) = self.her_look(appearance) {
            return Some(look as u64);
        }
        let (id, filed) = (mem::u32(appearance as usize)?, mem::u32(appearance as usize + 4)?);
        let key = (id, filed, self.her_key());
        // Made without the outfit's states, with the game's current ones at the end.
        let live = self.live_state();
        let pieces = if live.is_some() { crate::states::without_state(asked, crate::states::is_state) } else { asked.to_vec() };
        let pieces = &if self.index == 0 { crate::sunburn::whole(pieces, lucia_alt) } else { pieces };
        // Nor with the dirt of a look of who wore it.
        let who = someones(self.index, pieces).map(|o| o.id);
        let live = live.map(|l| crate::states::but_theirs(self.index, who, &l));
        let from_mandy = self.index == 0 && way_back_from_mandy(asked);
        let whole = self.index == 0 && clean(pieces) && !only_shared(pieces) && (from_mandy || someones(self.index, pieces).is_none());
        let (all, daily) = if whole {
            (without_monitor(pieces.to_vec()), mandys_attire(pieces))
        } else {
            let own = crate::remembered::with_her_hair(look_pieces(own)?, crate::remembered::her_hair().filter(|_| self.index == 0));
            let (all, daily) = if from_mandy { (on_her_body(pieces, &own)?, mandys_attire(pieces)) } else { on_own_body(self.index, pieces, &own, |c| if self.index == 0 { slots::garment(c) == Some(true) } else { garment(c) })? };
            (if self.index == 0 { as_the_story(all, daily, story_monitor()) } else { all }, daily)
        };
        let all = self.states_of(all, live.as_deref(), &crate::states::but_theirs(self.index, who, asked), true, daily);
        if same_pieces(&all, asked) {
            return None;
        }
        let look = match self.made_before(&all, false).filter(|_| !self.merge_stale.load(Relaxed)) {
            Some(look) => look,
            None => {
                let look = self.compose(&all, filed, false).0?.keep();
                if let Ok(mut c) = self.merge_content.lock() {
                    c.push((all.clone(), look));
                }
                look
            }
        };
        self.merge_made.lock().ok()?.push((key, look));
        say(format_args!(
            "{} is {} again: outfit id {id:#010x} filed {filed:#010x} ({} pieces) {}, {} pieces: {}",
            self.name,
            ["herself", "himself"][self.index],
            asked.len(),
            if whole {
                "is her own, with the ankle monitor of another stage: taken off".to_string()
            } else {
                let theirs = if from_mandy { "Mandy" } else { someones(self.index, pieces).map_or("someone else", |o| name_of_key(o.key)) };
                format!("has {theirs}'s body in it or none: put together on {} own{}", ["her", "his"][self.index], if daily { ", everyday clothes in place of theirs" } else { "" })
            },
            all.len(),
            shown(&all)
        ));
        Some(look as u64)
    }

    /// What tells the looks of `own_body_again` among those made.
    fn her_key(&self) -> u64 {
        mem::u64(self.own_look.load(Relaxed)).unwrap_or(0) ^ (1 << 61)
    }

    /// The look `own_body_again` made of this outfit before, in this session.
    fn her_look(&self, appearance: u64) -> Option<usize> {
        if self.merge_stale.load(Relaxed) {
            return None;
        }
        let key = (mem::u32(appearance as usize)?, mem::u32(appearance as usize + 4)?, self.her_key());
        let look = self.merge_made.lock().ok()?.iter().find(|m| m.0 == key).map(|m| m.1)?;
        // Not one with outdated states.
        self.state_fresh(look, false).then_some(look)
    }

    /// Whether `look` was made by `own_body_again`.
    fn is_way_back(&self, look: usize) -> bool {
        let own = self.her_key();
        look != 0 && !self.wearing() && self.merge_made.lock().is_ok_and(|m| m.iter().any(|l| l.1 == look && l.0.2 == own))
    }

    /// Whether a look of `own_body_again` still waits for its files and `appearance` is only what she has
    /// on until then, read back by the game: her default look, or another of those looks.
    fn still_waits(&self, appearance: u64) -> bool {
        if !self.merge_redo.lock().is_ok_and(|r| r.is_some()) {
            return false;
        }
        let Some(pieces) = look_pieces(appearance) else { return false };
        let own = self.her_key();
        let mut looks: Vec<u64> = self.merge_made.lock().map(|m| m.iter().filter(|l| l.0.2 == own).map(|l| l.1 as u64).collect()).unwrap_or_default();
        looks.push(self.own_look.load(Relaxed) as u64);
        looks.into_iter().any(|l| look_pieces(l).is_some_and(|p| same_pieces(&p, &pieces)))
    }

    /// Another outfit is on her, or the mod is on again: none of those looks is put on once more.
    fn way_back_over(&self) {
        self.merge_current.store(0, Relaxed);
        if let Ok(mut redo) = self.merge_redo.lock() {
            *redo = None;
        }
    }

    /// The mod is on again in the same session: what was made on Lucia's body is not for Mandy.
    fn forget_way_back(&self) {
        let own = self.her_key();
        let looks: Vec<usize> = self.merge_made.lock().map(|mut m| {
            let gone = m.iter().filter(|l| l.0.2 == own).map(|l| l.1).collect();
            m.retain(|l| l.0.2 != own);
            gone
        }).unwrap_or_default();
        if let Ok(mut c) = self.merge_content.lock() {
            c.retain(|c| !looks.contains(&c.1));
        }
        if looks.contains(&self.merge_current.load(Relaxed)) {
            self.way_back_over();
        }
    }

    /// The look to put on in place of `appearance`, if any.
    fn worn(&self, appearance: u64) -> Option<u64> {
        if appearance < 0x1_0000 {
            return None;
        }
        let filed = mem::u32(appearance as usize + 4)?;
        let composed = mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 3);
        if !self.wearing() {
            // The way back. Lucia's: a composed outfit that holds none of her own body (made
            // while she wore another character) is replaced by her own default look.
            //
            // Only once the lead has played as someone else (`settings::swapped`). Until then
            // nothing is read and nothing replaced: the game also makes outfits of Lucia's own
            // with only her head in them (20 of the 39 pieces of the whole one in the report of
            // 2026-12-06), and those hold none of the body parts either. And never one whose
            // pieces are all part of an outfit of hers seen this session with her body in it.
            //
            // Jason's (since alpha 1.4): he had none, and a save made while he played as Raul,
            // loaded with Jason as himself, showed him invisible (2026-12-06: the outfit on
            // record no longer fits him). There is no list of his body parts, so the outfit is
            // weighed against his own default look.
            let own = self.own_look.load(Relaxed) as u64;
            if !composed || own == 0 || !settings::swapped(self.index) {
                return None;
            }
            let pieces = look_pieces(appearance)?;
            if self.index == 0 {
                // Another's save than Mandy's, or hers.
                if !way_back_from_mandy(&pieces) {
                    let shared = only_shared(&pieces);
                    let hers = lucias_body(&pieces) && !shared;
                    let off = settings::restore() || settings::character(0).key == 0;
                    if someones(0, &pieces).is_none() && !shared && (hers || part_of_hers(&pieces)) {
                        let monitor = hers && settings::restore() && settings::changed(0) && pieces.iter().any(|p| p.0 == ANKLE_MONITOR) && story_monitor() == Some(false);
                        return if monitor && !self.merge_hold.load(Relaxed) { self.own_body_again(appearance, &pieces, own) } else { None };
                    }
                    // Hers with another's in it, if it cannot be made: as the game has it.
                    let otherwise = (!hers).then_some(own);
                    return if self.merge_hold.load(Relaxed) || !off { otherwise } else { self.own_body_again(appearance, &pieces, own).or(otherwise) };
                }
                // Whole, but with the ankle monitor the mod had put back: only that is taken off.
                if clean(&pieces) && pieces.iter().any(|p| p.0 == ANKLE_MONITOR) && (settings::restore() || settings::character(0).key == 0) && story_monitor() == Some(false) {
                    return if self.merge_hold.load(Relaxed) { None } else { self.own_body_again(appearance, &pieces, own) };
                }
                if !mandys_person(&pieces) && !only_shared(&pieces) && (lucias_body(&pieces) || part_of_hers(&pieces) && self.her_look(appearance).is_none()) {
                    return None;
                }
                // Not while a ped is built: what it is dressed in next is.
                // Nor while the character is only not ready yet, with the mod on.
                if self.merge_hold.load(Relaxed) || !(settings::restore() || settings::character(0).key == 0) {
                    return Some(own);
                }
                return Some(self.own_body_again(appearance, &pieces, own).unwrap_or(own));
            }
            // Seen 2026-12-06 on the save itself: the outfit the game puts together for Jason
            // as himself after he played as Raul holds 13 pieces, 7 of the 37 of his own default
            // look: his hair and clothes with no body under them. The same guard as for a worn
            // look: under two thirds of his own look's pieces, and his own default look is put
            // on in its place.
            let foreign = someones(self.index, &pieces);
            let his = self.own_body(&pieces);
            if his && foreign.is_none() {
                return None;
            }
            let whole = look_pieces(own)?;
            let held = whole.iter().filter(|p| pieces.contains(p)).count();
            let bodiless = !whole.is_empty() && held * 3 < whole.len() * 2;
            let id = mem::u32(appearance as usize).unwrap_or(0);
            if let Ok(mut said) = GUARDED.lock() {
                if !said.contains(&(id, filed)) && said.len() < 4096 {
                    said.push((id, filed));
                    say(format_args!(
                        "{} wears: the game's outfit id {id:#010x} filed {filed:#010x} ({} pieces) holds {held} of his own default look's {}: {}",
                        self.name,
                        pieces.len(),
                        whole.len(),
                        if let Some(o) = foreign { format!("{}'s body is in it, to be put on his own", name_of_key(o.key)) } else if bodiless { "no body in it, to be put on his own".to_string() } else { "left as it is".to_string() }
                    ));
                }
            }
            if foreign.is_none() && !bodiless {
                return None;
            }
            let otherwise = (!his).then_some(own);
            let off = settings::restore() || settings::character(self.index).key == 0;
            return if self.merge_hold.load(Relaxed) || !off { otherwise } else { self.own_body_again(appearance, &pieces, own).or(otherwise) };
        }
        // The worn look itself, asked for again (the game copies a ped's look to another ped,
        // and the base skin is a composed look of our own): never replaced.
        let ours = self.look.load(Relaxed);
        if ours != 0 && mem::u64(appearance as usize).is_some() && mem::u64(appearance as usize) == mem::u64(ours) {
            return None;
        }
        self.note_level(appearance, false);
        // The look made of Lucia's clothes on the character's body, asked for again: kept. Not one
        // the lead wore at a reset (trial 10): made again.
        let asked = mem::u64(appearance as usize);
        let renew = composed && reset_again(self.index, filed);
        // Not one with outdated states.
        let made = self.merge_made.lock().ok().and_then(|m| m.iter().find(|l| mem::u64(l.1) == asked).map(|l| l.1));
        if !renew && asked.is_some() && made.is_some_and(|l| self.state_fresh(l, self.ruled(appearance))) {
            return None;
        }
        if composed && made.is_none() {
            note_asked(self.index, appearance);
        }
        if composed {
            let mode = settings::wardrobe(self.index);
            if mode != Wardrobe::Off {
                let pieces = look_pieces(appearance);
                // Lucia's own body in it: put together from nothing for Lucia herself.
                let hers = pieces.as_ref().is_some_and(|p| self.own_body(p));
                // The guard: an outfit of the game's that holds neither Lucia's own body nor
                // at least half of the pieces of the look the lead wears has no body to show
                // (seen 2026-12-05: 20 to 23 pieces, drawn as floating clothes). It is not let
                // through; the worn look is put on in its place.
                let (held, of) = pieces.as_ref().map_or((0, 0), |p| self.of_worn(p));
                // Two thirds since alpha 1.1 (0.6.2 had three quarters, 0.5.1 a half). Every
                // outfit seen without a body held 60% of the worn look's pieces or fewer (21 of
                // Vicki's 35, 15 of Raul's 26), every whole one 77% or more (27 of 35, with the
                // save's clothes in place of some of hers): two thirds leaves room both ways.
                // With the files asked for early (`ready_early`) the game should no longer
                // hand such an outfit over at a load at all; this stays for what is left.
                // An outfit the game put together on a Lucia's-clothes look (seen 2026-12-08: 25
                // of the worn look's 39, the prison clothes on Mandy's body) holds that body.
                let on_merged = pieces.as_ref().is_some_and(|p| {
                    self.merge_base.lock().is_ok_and(|b| !b.is_empty() && b.iter().filter(|x| p.contains(x)).count() * 3 >= b.len() * 2)
                });
                // Lucia's other skin left on the character by a story outfit, in a save too: taken off.
                let alt_left = self.index == 0 && pieces.as_ref().is_some_and(|p| p.iter().any(|x| lucia_alt(x.0)));
                // The character's own outfit, saved as the lead's: made again (`merge_outfit` says with what).
                let attire = pieces.as_ref().is_some_and(|p| self.wearing_pieces.lock().is_ok_and(|w| if self.index == 0 { own_attire(p, &w) } else { his_attire(p, &w) }));
                if (on_merged || alt_left || attire) && !hers {
                    if let Some(look) = self.clothes_merged(appearance, true) {
                        return Some(look);
                    }
                }
                let bodiless = pieces.is_some() && of > 0 && !hers && !on_merged && held * 3 < of * 2;
                let through = match mode {
                    Wardrobe::On if self.index == 0 => !bodiless,
                    _ => !hers && !bodiless,
                };
                if through {
                    return None;
                }
                if bodiless {
                    let id = mem::u32(appearance as usize).unwrap_or(0);
                    if let Ok(mut said) = GUARDED.lock() {
                        if !said.contains(&(id, filed)) && said.len() < 4096 {
                            said.push((id, filed));
                            say(format_args!(
                                "{} wears: the game's outfit id {id:#010x} filed {filed:#010x} holds no body ({held} of the worn look's {of} pieces): the worn look is put on in its place",
                                self.name
                            ));
                        }
                    }
                }
            }
        }
        // A look of kind 1 is one piece the game adds on top of what the ped wears, not an
        // outfit: its id and filed hash are the piece's component and variant (read on
        // 2026-12-06: c23382aa:79928467 and ee2e4ae4:79928467 while a stash bag was carried,
        // asked for some ten times a second; b991af9e:44e21c90 after a grenade, 2026-12-02).
        // It is left to the game. Every version up to alpha 1.1 put the whole worn look in its
        // place: the bag's straps did not show, and a lead in an outfit of the game's wardrobe
        // was back in the character's plain look and hair ("picking up a bag or using
        // parachute/body armour causes the clothes to change back", reported 2026-12-06).
        if mem::u8(appearance as usize + 8).is_some_and(|k| k & 0xf == 1) {
            let id = mem::u32(appearance as usize).unwrap_or(0);
            if let Ok(mut said) = GUARDED.lock() {
                if !said.contains(&(id, filed)) && said.len() < 4096 {
                    said.push((id, filed));
                    say(format_args!("{} wears: a piece the game adds by itself ({id:08x}:{filed:08x}, a look of kind 1) is left to the game", self.name));
                }
            }
            return None;
        }
        if filed as usize == self.filed.load(Relaxed) {
            return None;
        }
        // An outfit of Lucia's own: her clothes on the character's body, if that can be made;
        // else the character's look, as before.
        Some(self.clothes_merged(appearance, false).unwrap_or(self.look.load(Relaxed) as u64))
    }

    /// "Lucia's clothes": for an outfit with Lucia's own body in it, a look put together by the
    /// game's composer from the pieces of the look the lead wears (the character's body and
    /// clothes) and then the outfit's pieces without Lucia's body parts, as the game's wardrobe
    /// adds a garment to what a ped wears. Kept until another outfit is asked for or a session
    /// starts. `None`: off, not such an outfit, or it could not be made.
    /// `rebuilt`: an outfit the game put together on such a look (it holds the character's body
    /// and may hold Lucia's hair back, seen 2026-12-08): made again the same way.
    fn clothes_merged(&self, appearance: u64, rebuilt: bool) -> Option<u64> {
        self.merge_outfit(appearance, rebuilt, false)
    }

    /// `direct`: asked for her herself, not for a copy, a scene or a reset: the game's own outfit can
    /// stay on her, and one made before can be used again.
    fn merge_outfit(&self, appearance: u64, rebuilt: bool, direct: bool) -> Option<u64> {
        NONE_WHY[self.index].store(NONE_OTHER, Relaxed);
        if let Ok(mut seen) = SAME_SEEN[self.index].lock() {
            *seen = None;
        }
        if self.merge_hold.load(Relaxed) || !self.clothes_on() {
            return None;
        }
        let (id, filed) = (mem::u32(appearance as usize)?, mem::u32(appearance as usize + 4)?);
        // The worn look's id and filed hash: another lucia_look makes the outfit again.
        let worn = mem::u64(self.look.load(Relaxed)).unwrap_or(0);
        // Nor is an outfit made with the hair setting otherwise given again, nor one made before a
        // reset (trial 10).
        let key = (id, filed, self.merge_worn(worn));
        if !self.merge_stale.load(Relaxed) {
            if let Some(look) = self.merge_made.lock().ok()?.iter().find(|m| m.0 == key).map(|m| m.1) {
                return Some(look as u64);
            }
        }
        let pieces = look_pieces(appearance)?;
        if !rebuilt && !self.own_body(&pieces) {
            return None;
        }
        if self.index != 0 {
            return self.his_clothes(appearance, (id, filed), key, &pieces, rebuilt, direct);
        }
        // The game's states are left out of the sources and added at the end as the game has them now.
        let live = self.live_state();
        let asked = pieces;
        let pieces = if live.is_some() { crate::states::without_state(&asked, crate::states::is_state) } else { asked.clone() };
        // 1.3.3 (test b): an outfit she wore at a Reset Outfit is made of the character's own outfit;
        // and since one, the character's own clothes in what the game puts together on her are hers.
        let own_outfit = reset_outfit(self.index, filed);
        let keep_own = own_outfit || own_clothes_kept(self.index);
        // Which piece is clothing and which is the person (head, hair, eyes, skin, body) is read
        // from the Z-ROX item tables (credit: KLVS and Z-ROX), the way the Modmee Character Editor
        // puts Mandy's look on Lucia: from Lucia's outfit only her clothing, from the character's
        // look everything but her clothing. Guessing it from the pieces (2026-12-08) took Lucia's
        // prison bun for clothes and Mandy's necklace for hair.
        // Local fix: of the character's look only her person is kept: the tables' head, hair and
        // body, and the pieces in no table that all nine of Mandy's looks hold (MANDY_BODY). Her
        // look's own clothes in no table (look 0: 9a933fc0 ec487e52) stayed on before,
        // with Lucia's clothes put beside them, so she kept her own outfit (seen 2026-12-13).
        // Read empty when the character was taken (the model not in yet): read again.
        if self.wearing_pieces.lock().is_ok_and(|w| w.is_empty()) {
            self.note_pieces(self.look.load(Relaxed));
        }
        let worn_all: Pieces = self.wearing_pieces.lock().ok()?.clone();
        if crate::fitness::look_due(0) {
            crate::fitness::look_read(0, &worn_all);
        }
        let worn_all = if live.is_some() { crate::states::without_state(&worn_all, crate::states::is_state) } else { worn_all };
        // Mandy by her own list, seen right on the screen; another by the game's own slots, and what
        // those do not tell by whether all of her looks hold it, as Mandy's list was made.
        let key_now = self.other.load(Relaxed);
        let listed = key_now == crate::roster::MANDY;
        // Mandy's tattoos can be removed at the studio, as any in the game: an outfit put together on her that is without
        // one stays without it. And one of hers gives way to a tattoo picked over it, as long as the outfit has that one:
        // told by the outfit itself, so hers is back after a design only looked at. (One she wears is read back from her
        // without hers, and then hers counts as removed.) Not where a Reset Outfit leaves that tattoo out too.
        let covered = if listed && (rebuilt || !own_outfit) { picked::covered(&pieces) } else { 0 };
        let (worn_all, key) = if listed {
            let told = &TATTOOS_OFF[self.index];
            let off = picked::removed(&pieces).filter(|_| rebuilt).unwrap_or(told.load(Relaxed));
            let key = if direct && told.swap(off, Relaxed) != off {
                say(format_args!("{} wears: {} of Mandy's own {} tattoos are removed", self.name, off.count_ones(), picked::HERS.len()));
                if let Ok(mut a) = AHEAD[self.index].lock() {
                    a.clear();
                }
                (id, filed, self.merge_worn(worn))
            } else {
                key
            };
            if direct && covered & !off != 0 {
                say(format_args!("{} wears: {} of Mandy's own {} tattoos give way to one over them", self.name, (covered & !off).count_ones(), picked::HERS.len()));
            }
            (picked::without_removed(worn_all, off | covered), key)
        } else {
            (worn_all, key)
        };
        let pieces = picked::without_removed(pieces, covered);
        // What was picked on her stays on her; what was on someone else, with that one.
        let another = rebuilt && on_another(key_now, &pieces, &worn_all, picked::personal);
        let hers_now = |c: u32| rebuilt && !another && picked::personal(c);
        let her_looks = if listed { Vec::new() } else { looks_of(key_now) };
        let own_person = |c: u32| {
            if listed {
                return mandys(c);
            }
            match slots::what(c) {
                slots::Is::Person => true,
                slots::Is::Clothes => false,
                slots::Is::Either => style::part_on(0, c).is_some() || crate::roster::own(key_now).contains(&c) || her_looks.is_empty() || in_every(&her_looks, c),
            }
        };
        let base: Pieces = worn_all.iter().filter(|p| !zrox::is_wearable(p.0) && own_person(p.0)).copied().collect();
        if !listed && self.person_said.swap(key_now as usize, Relaxed) != key_now as usize {
            let (hers, rest): (Pieces, Pieces) = worn_all.iter().partition(|p| own_person(p.0));
            say(format_args!("{}: of the {} pieces of her look, her person ({}): {}; her clothes: {}", settings::character(self.index).name, worn_all.len(), hers.len(), shown(&hers), shown(&rest)));
        }
        // A save made with another partner: what she wears was put together on that one's body.
        let mut pieces = pieces;
        // Her own clothes are hers to wear as any other.
        let mut attire = !own_stays(keep_own, rebuilt) && own_attire(&pieces, &worn_all);
        if rebuilt && base.iter().any(|b| style::part_on(0, b.0).is_none() && !pieces.iter().any(|p| p.0 == b.0)) {
            for (_, name, key) in crate::roster::ALL.iter().filter(|c| c.2 != key_now) {
                let looks = looks_of(*key);
                let Some(person) = strangers(&pieces, &looks, &worn_all) else { continue };
                attire |= looks.iter().any(|l| own_attire(&pieces, l));
                let before = pieces.len();
                pieces.retain(|p| !person.contains(&p.0));
                say(format_args!("{} wears: an outfit put together on {name}: {} of its {before} pieces are {name}'s own and left out", self.name, before - pieces.len()));
                break;
            }
        }
        // And what is known to be another partner's, whose looks are not in to be read.
        // Never one of any look of the one worn now: some have hair, lashes or a lipstick in common.
        let whole = lucias_body(&pieces);
        let hers = |c: u32| worn_all.iter().any(|w| w.0 == c) || !listed && crate::looks::of(0, key_now).is_some_and(|l| l.part(c).is_some()) || hers_now(c);
        pieces.retain(|p| !another || hers(p.0) || !picked::stays_behind(p.0));
        pieces.retain(|p| !crate::roster::anothers(key_now, p.0) || hers(p.0));
        let left = crate::roster::left_by_others(key_now, &pieces);
        pieces.retain(|p| !left.contains(&p.0) || hers(p.0));
        // Nor another hairstyle or make-up of who was played before (trial 12: the salon has those too now).
        pieces.retain(|p| whole || !crate::looks::anothers(0, key_now, p.0) || hers(p.0));
        // And anyone else's body, told by the game's own catalogue (trial 8): for everyone, not only
        // the researched ones above, whose looks cannot be read once another is picked.
        let mut gone = someone_elses(&pieces, &worn_all);
        gone.retain(|c| !hers_now(*c));
        pieces.retain(|p| !gone.contains(&p.0));
        // Lucia's other skins are told the same way for every partner. By their slot, the story's
        // wig (09ceab10, 44cb5cfa) was taken for one and left out (Vicki, 2026-12-15 23:26).
        learn_alt(&pieces, &worn_all);
        // Her hairstyle, its colour, her brows and make-up, where they are not just Lucia's own:
        // they take the place of the character's (asked for 2026-12-15).
        // Not those left out at a Reset Hair or Make-up (trial 10): the character's own in their place.
        // On Mandy a stand-in gives her own hairstyle (`mirror::hers_for`), after the reset's filter; on
        // any other woman, that and her other make-ups (`looks::Looks::on`).
        let mandy = settings::mandy(self.index);
        let left_out = |c: u32| style_reset(self.index, c);
        let (mut base, mut off) = (base, Vec::new());
        let style: Pieces = if !settings::lucia_hair() {
            Vec::new()
        } else if mandy {
            salon_style(&pieces, &worn_all, left_out)
        } else if let Some(looks) = crate::looks::now(self.index) {
            let on = looks.on(&pieces, &worn_all, whole, left_out);
            pieces.retain(|p| !on.gone.contains(&p.0));
            base.retain(|p| !on.off.contains(&p.0));
            off = on.off;
            on.style
        } else {
            style::chosen(&pieces, &worn_all, whole).into_iter().filter(|p| !left_out(p.0)).collect()
        };
        // What was picked and is in no table; what comes with another of her own looks is not that.
        let picks = if rebuilt && !another {
            let of_a_look = |c: u32| {
                if listed {
                    picked::of_another_look(c, &pieces, &worn_all)
                } else {
                    crate::looks::of(0, key_now).is_some_and(|l| l.part(c).is_some()) || crate::roster::own(key_now).contains(&c) || her_looks.iter().flatten().any(|p| p.0 == c)
                }
            };
            picked::chosen(&pieces, &worn_all, settings::lucia_hair(), |c| lucias(c) || lucia_alt(c) || left_out(c) || off.contains(&c) || of_a_look(c))
        } else {
            Vec::new()
        };
        let in_full = pieces.clone();
        let style: Pieces = style.into_iter().chain(picks.iter().copied()).collect();
        // Reset Outfit: the character's own look in place of the outfit's pieces, with the style above.
        if own_outfit {
            attire = false;
        }
        // With her own look the exercise piece stays on (before `states_of`, the last step).
        let pieces = if own_outfit && (mandy || self.trains()) { with_training(self.index, &worn_all, &pieces) } else if own_outfit { worn_all.clone() } else { pieces };
        // A story piece added on top of it (one, seen 2026-12-11: 8af27f50, ea3555eb) is kept.
        let pieces: Pieces = if attire {
            everyday(&pieces, &worn_all)
        } else {
            pieces
        };
        let pieces = as_the_story(pieces, attire || own_outfit && mandy, self.monitor());
        // Her pieces in no table are kept too, as Modmee does (keep_unknown): the prison jumpsuit
        // afbc682d and 6f49ee5a is in none (seen 2026-12-08). They go first, the character's
        // look over them (her eyes and skin, where Lucia's unknown pieces hold the same place),
        // then Lucia's clothing last: for one place, the game keeps the piece added last.
        let pieces = crate::sunburn::uncut(pieces, lucia_alt);
        let unknown: Pieces = pieces
            .iter()
            .filter(|p| {
                !zrox::is_wearable(p.0)
                    // A tattoo is theirs to wear, whatever the tables call it.
                    && (!zrox::is_identity(p.0) || picked::tattoo(p.0))
                    && !picks.iter().any(|t| t.0 == p.0)
                    && !left_out(p.0)
                    && !LUCIA_BODY.contains(&p.0)
                    && !LUCIA_FACE.contains(&p.0)
                    && !LUCIA_SKIN.contains(&p.0)
                    && !base.iter().any(|b| b.0 == p.0)
                    && !off.contains(&p.0)
                    && !lucia_alt(p.0)
                    && !unshown(self.index, self.trains(), p.0)
                    && if whole { style::part(p.0) } else { style::part_on(0, p.0) }.is_none()
            })
            .copied()
            .collect();
        let wearable: Pieces = pieces.iter().filter(|p| zrox::is_wearable(p.0)).copied().collect();
        let clothes: Pieces = unknown.iter().chain(wearable.iter()).copied().collect();
        if let Ok(mut b) = self.merge_base.lock() {
            *b = base.clone();
        }
        if base.is_empty() {
            return None;
        }
        if clothes.is_empty() {
            // A complete body is a valid scene outfit. A partial read still needs the usual fallback.
            if !whole_her(&asked, &base) {
                return None;
            }
            say(format_args!("{} wears: outfit id {id:#010x} filed {filed:#010x} has no garment in it: keeping the body without adding clothes", self.name));
        }
        if !picks.is_empty() {
            picked::make_room(&mut base, &picks, &in_full);
        }
        let all = put_together(&base, &unknown, &style, &wearable, listed);
        let lipstick = match (listed && base.iter().any(|p| p.0 == MANDY_LIPSTICK), all.iter().any(|p| p.0 == MANDY_LIPSTICK)) {
            (true, true) => "; her lipstick is on",
            (true, false) => "; her lipstick gives way to that make-up",
            _ => "",
        };
        // Her exercise at its current level, where it shows on who she is.
        let all = if listed {
            crate::fitness::levelled(0, all, rebuilt && composed_by_the_game(appearance))
        } else if self.trains() {
            crate::fitness::levelled(0, all, self.ruled(appearance))
        } else {
            all
        };
        let all = self.states_of(all, live.as_deref(), &asked, !rebuilt, attire || own_outfit);
        // The same pieces were put together before in this session, for another id of the game's:
        // that look again. Each one made takes a state (88 asked for in 22 minutes on 2026-12-15,
        // 36 of them different; past the 64th nothing could be made any more).
        // 1.3.3: on the character's own model, an outfit the game put together on her look (the
        // salon's and the wardrobe's: one for every option looked at) that already holds these very
        // pieces is left as it is, and no state is spent on it (48 to 96 a session; past them she
        // went back to her own look until a load).
        if rebuilt && self.body_theirs() && !REMAKING.with(|r| r.get()) && look_pieces(appearance).is_some_and(|asked| same_pieces(&all, &asked)) {
            NONE_WHY[self.index].store(NONE_SAME, Relaxed);
            if let Ok(mut seen) = SAME_SEEN[self.index].lock() {
                *seen = Some((all, filed, key, None));
            }
            return None;
        }
        let again = self.made_before(&all, direct && rebuilt);
        let (look, count) = match again {
            Some(look) => (Some(look), all.len() as u32),
            None => {
                let (made, count) = self.compose(&all, filed, rebuilt);
                match made {
                    // The same content as the game's own, though not told by its pieces: that one is
                    // left on her, and the state of ours is given back later (`RETIRED`).
                    Some(made) if direct && rebuilt && made.is_the_games(id, filed) => {
                        NONE_WHY[self.index].store(NONE_SAME, Relaxed);
                        if let Ok(mut seen) = SAME_SEEN[self.index].lock() {
                            *seen = Some((all, filed, key, Some(made)));
                        }
                        return None;
                    }
                    made => (made.map(Composed::keep), count),
                }
            }
        };
        if let (Some(look), None, Ok(mut c)) = (look, again, self.merge_content.lock()) {
            c.push((all.clone(), look));
        }
        let out = look.map_or([0u8; 12], |l| {
            let mut b = [0u8; 12];
            mem::bytes(l, &mut b);
            b
        });
        let made = look.is_some();
        let first = self.merge_said.lock().is_ok_and(|mut s| {
            let new = !s.contains(&(id, filed)) && s.len() < 4096;
            if new {
                s.push((id, filed));
            }
            new
        });
        if first && attire {
            say(format_args!("{} wears: her outfit id {id:#010x} filed {filed:#010x} is the character's own: Lucia's everyday clothes in its place", self.name));
        }
        if first && !gone.is_empty() {
            let shown: Vec<String> = gone.iter().map(|c| format!("{c:08x}")).collect();
            say(format_args!(
                "{} wears: her outfit id {id:#010x} filed {filed:#010x} holds someone else's body (a save made as another character): {} pieces left out, the character's own body kept: {}",
                self.name,
                gone.len(),
                shown.join(" ")
            ));
        }
        if first {
            say(format_args!(
                "{} wears: Lucia's clothes: her outfit id {id:#010x} filed {filed:#010x} has {} pieces, {} of them her body; {} of the worn look + {} clothes put together into {} pieces: {}; the clothes: {}; hair and make-up: {}{lipstick}",
                self.name,
                pieces.len(),
                pieces.len().saturating_sub(clothes.len()),
                base.len(),
                clothes.len(),
                count,
                if again.is_some() {
                    format!("the look made before of the same pieces, {:02x?}", &out[..])
                } else if made {
                    format!("the look made is {:02x?}", &out[..])
                } else {
                    "no look came of it, the worn look is put on".to_string()
                },
                shown(&clothes),
                if style.is_empty() { "her own".to_string() } else { shown(&style) }
            ));
        }
        let look = look?;
        if let Ok(mut m) = self.merge_made.lock() {
            m.push((key, look));
        }
        Some(look as u64)
    }

    /// The look made before in this session of these very pieces, in the same order. On the character's
    /// own model only for an outfit asked for her herself (`direct`), and only one she has worn: one
    /// made ahead for a scene is kept apart until the scene puts it on (`make_ahead`).
    /// By Guanzhw (pull request 9).
    fn made_before(&self, pieces: &[(u32, u32)], direct: bool) -> Option<usize> {
        if self.merge_stale.load(Relaxed) {
            return None;
        }
        let theirs = self.body_theirs();
        if theirs && !direct {
            return None;
        }
        let worn: Option<Vec<usize>> = if theirs { Some(self.merge_made.lock().ok()?.iter().map(|m| m.1).collect()) } else { None };
        let content = self.merge_content.lock().ok()?;
        content.iter().find(|(made, look)| made == pieces && worn.as_ref().is_none_or(|w| w.contains(look))).map(|c| c.1)
    }

    /// The third part of the key a look made of an outfit is kept under: the worn look, told apart by
    /// this lead's hair setting, by this lead's resets (`reset_key`; 0 until the first), by the game's current states,
    /// by the lead's level of exercise where it shows and, for Lucia's, by the ankle monitor.
    fn merge_worn(&self, worn: u64) -> u64 {
        let on = if self.index == 0 { settings::lucia_hair() } else { settings::jason_hair() };
        let hair = if on { worn } else { worn ^ (1 << 63) };
        let level = if self.trains() { crate::fitness::level_key(self.index) } else { 0 };
        let key = hair ^ reset_key(self.index) ^ crate::states::signature(&self.live_state().unwrap_or_default()) ^ level;
        let key = if settings::mandy(self.index) { key ^ reset_salt(u64::from(TATTOOS_OFF[self.index].load(Relaxed))).rotate_left(29) } else { key };
        if self.index != 0 {
            return key;
        }
        let key = match story_monitor() {
            Some(false) => key ^ (1 << 62),
            Some(true) => key ^ (1 << 60),
            None => key,
        };
        key
    }

    /// Whether this lead's outfits have the ankle monitor: Lucia's by the story, whoever she is. Not known, with
    /// anyone but Mandy, as in trial 10: her everyday clothes bring it, and what the game gives stays.
    fn monitor(&self) -> Option<bool> {
        match self.index {
            0 if settings::mandy(0) => story_monitor(),
            0 => story_monitor().or(Some(true)),
            _ => Some(true),
        }
    }

    /// The lead's current states. `None`: not readable, and the outfits are made of what they hold.
    fn live_state(&self) -> Option<Pieces> {
        crate::states::live(LEAD_IDENTITY[self.index], crate::states::is_state)
    }

    /// Adds the game's current states, then a scene's own dirt, to a list made without states.
    /// `fresh`: one of the lead's own outfits; `none_of_its_own`: replaced by other clothes.
    fn states_of(&self, all: Pieces, live: Option<&[(u32, u32)]>, asked: &[(u32, u32)], fresh: bool, none_of_its_own: bool) -> Pieces {
        let Some(live) = live else { return all };
        let is = crate::states::is_state;
        let scene = if none_of_its_own {
            Vec::new()
        } else if fresh {
            let mut scene = crate::states::scene_pieces(self.index, asked, is);
            // After a mend only the dirt the game itself made the outfit with stays.
            if CLEANING.with(|c| c.get()) {
                scene.retain(|p| crate::states::came_with(self.index, asked, p.0));
            }
            scene
        } else {
            SCENE[self.index].lock().map(|s| s.iter().filter(|p| asked.contains(p)).copied().collect()).unwrap_or_default()
        };
        if fresh && !MAKING_AHEAD.with(|m| m.get()) {
            if let Ok(mut s) = SCENE[self.index].lock() {
                if *s != scene {
                    say(format_args!("{} wears: the scene's own dirt now: {}", self.name, if scene.is_empty() { "none".to_string() } else { shown(&scene) }));
                }
                *s = scene.clone();
            }
        }
        crate::states::with_live_state(self.index, &all, live, &scene, is)
    }

    /// Whether a look made here still has the current states and exercise level.
    fn state_fresh(&self, look: usize, ruled: bool) -> bool {
        let made = self.merge_content.lock().ok().and_then(|c| c.iter().find(|c| c.1 == look).map(|c| c.0.clone()));
        let Some(made) = made else { return true };
        self.live_state().is_none_or(|live| crate::states::holds_live(self.index, &made, &live, crate::states::is_state))
            && (!self.trains() || crate::fitness::holds_level(self.index, &made, ruled))
    }

    /// Whether an outfit asked for is to be at the lead's current exercise level.
    fn ruled(&self, appearance: u64) -> bool {
        self.trains() && composed_by_the_game(appearance) && look_pieces(appearance).is_some_and(|p| !self.on_the_lead(&p))
    }

    /// Notes the exercise level from what the game itself asks for the lead, not from copies of ours.
    fn note_level(&self, appearance: u64, copy: bool) {
        if copy || !self.trains() || !composed_by_the_game(appearance) || IN_TICK.load(Relaxed) || for_the_shown(self.index) {
            return;
        }
        if let Some(pieces) = look_pieces(appearance) {
            crate::fitness::asked(self.index, &pieces, !self.on_the_lead(&pieces));
        }
    }

    /// Whether the lead's exercise is shown on who is in their place (`fitness`): Mandy, or anyone whose body was told.
    fn trains(&self) -> bool {
        self.other.load(Relaxed) == settings::character(self.index).key && !settings::restore() && crate::fitness::on(self.index)
    }

    /// Whether an outfit is on the lead's own body, not on that of who is in their place: one torso in the list of
    /// Lucia's parts (6675a3a8) is that of Andrea, Selina and seven more women too, and a few men have a piece of Jason's.
    fn on_the_lead(&self, pieces: &[(u32, u32)]) -> bool {
        if settings::mandy(self.index) {
            return self.own_body(pieces);
        }
        let worn = self.wearing_pieces.lock().map(|w| w.clone()).unwrap_or_default();
        pieces.iter().any(|p| (if self.index == 0 { LUCIA_BODY.contains(&p.0) } else { jasons(p.0) }) && !worn.iter().any(|w| w.0 == p.0))
    }

    /// Whether this lead's own outfits go on the character. Never on one of another kind than the
    /// lead, or one whose name does not tell (`settings::own_kind`, trial 3): there the character's
    /// own look is kept, as with the wardrobe off.
    fn clothes_on(&self) -> bool {
        settings::wardrobe(self.index) != Wardrobe::Off && (self.index != 0 || settings::lucia_clothes()) && settings::own_kind(self.index)
    }

    /// Whether an outfit asked for has what stands for a hairstyle, make-up or beard of the character's own.
    fn has_ours(&self, pieces: &[(u32, u32)]) -> bool {
        if self.index == 0 {
            return pieces.iter().any(|p| crate::mirror::is_ours_in(0, p.0));
        }
        let worn = self.wearing_pieces.lock().map(|w| w.clone()).unwrap_or_default();
        self.his_looks().is_some_and(|l| !jasons_body(pieces, &worn) && l.stands_in(pieces, &worn))
    }

    /// Whether `pieces` hold a part of this lead's own body.
    fn own_body(&self, pieces: &[(u32, u32)]) -> bool {
        if self.index == 0 { lucias_body(pieces) } else { jasons_body(pieces, &[]) }
    }

    /// The garments among `pieces`, in order.
    fn garments(&self, pieces: &[(u32, u32)]) -> Vec<u32> {
        if self.index == 0 {
            return garments(pieces);
        }
        let mut all: Vec<u32> = pieces.iter().map(|p| p.0).filter(|c| garment(*c)).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// What is known of the hair and beard of the man in Jason's place, when the barber's go on him.
    fn his_looks(&self) -> Option<&'static crate::looks::Looks> {
        let key = settings::character(self.index).key;
        if self.index != 1 || !settings::styled(1) || self.other.load(Relaxed) != key { None } else { crate::looks::of(1, key) }
    }

    /// Jason's clothes on the character: as `clothes_merged`, told by the game's own slots alone. Of
    /// the look the character was given, the person; of the outfit, the garments and (trial 12) what was
    /// chosen at the barber's or the mirror (`looks::Looks::on_him`). Any other piece of a person in the
    /// outfit (his own, or another character's a save was made with) is left out, and said.
    /// `direct` as in `merge_outfit`.
    fn his_clothes(&self, appearance: u64, (id, filed): (u32, u32), key: (u32, u32, u64), pieces: &[(u32, u32)], rebuilt: bool, direct: bool) -> Option<u64> {
        if self.wearing_pieces.lock().is_ok_and(|w| w.is_empty()) {
            self.note_pieces(self.look.load(Relaxed));
        }
        let worn_all: Pieces = self.wearing_pieces.lock().ok()?.clone();
        if crate::fitness::look_due(self.index) {
            crate::fitness::look_read(self.index, &worn_all);
        }
        // The game's states are its own, as in `merge_outfit`.
        let live = self.live_state();
        let asked = pieces;
        let (worn_all, pieces) = match live {
            Some(_) => (crate::states::without_state(&worn_all, crate::states::is_state), &crate::states::without_state(asked, crate::states::is_state)[..]),
            None => (worn_all, asked),
        };
        let who = settings::character(self.index).name;
        let (person, own): (Pieces, Pieces) = worn_all.iter().copied().partition(|p| !garment(p.0));
        let other = self.other.load(Relaxed) as usize;
        if !worn_all.is_empty() && self.person_said.swap(other, Relaxed) != other {
            say(format_args!("{who}: of the {} pieces of his look, his person ({}): {}; his clothes: {}", worn_all.len(), person.len(), shown(&person), shown(&own)));
        }
        // Trial 10: an outfit he wore at a Reset Outfit is made of the character's own outfit. In any other his own
        // clothes are his to wear as Jason's are, as a woman's (`own_stays`): Jason's everyday clothes are not put in
        // their place.
        let own_outfit = reset_outfit(self.index, filed);
        // An outfit with no garment is a scene's (the shower's): he is his own person in it, as Jason is himself. Until
        // 1.0.1 nothing was made of it, and he was put in his own street clothes. (On Jason's own model the game's own,
        // put together on him, stays.) The three with no torso or legs under their clothes keep them.
        let undressed = !own_outfit && (!rebuilt || self.body_theirs()) && no_garment_on(pieces, &person, garment) && whole_body(&person, slots::slot_of);
        let clothes: Pieces = if own_outfit {
            own.clone()
        } else {
            pieces.iter().filter(|p| garment(p.0)).copied().collect()
        };
        if let Ok(mut b) = self.merge_base.lock() {
            *b = person.clone();
        }
        if person.is_empty() || clothes.is_empty() && !undressed {
            say(format_args!("{} wears: nothing made of outfit id {id:#010x} filed {filed:#010x}: {} pieces of the person, {} garments of its {}", self.name, person.len(), clothes.len(), pieces.len()));
            return None;
        }
        let looks = self.his_looks();
        let on = looks.map(|l| l.on_him(pieces, &worn_all, jasons_body(pieces, &worn_all), |c| style_reset(self.index, c)));
        let mut style = on.as_ref().map_or(Vec::new(), |o| o.style.clone());
        // What was picked and no table has, on him alone, as in `merge_outfit`; of an outfit on Jason's own body only the
        // tattoos, but for Jason's own two.
        let on_jason = jasons_body(pieces, &worn_all);
        let key_now = other as u64;
        let picks: Pieces = if on_jason || !on_another(key_now, pieces, &worn_all, picked::personal) {
            let known = |c: u32| {
                JASON_BODY.contains(&c)
                    || garment(c)
                    || style_reset(self.index, c)
                    || on_jason && !picked::tattoo(c)
                    || crate::looks::of(self.index, key_now).is_some_and(|l| l.part_him(c).is_some())
                    || looks_of(key_now).iter().flatten().any(|p| p.0 == c)
            };
            picked::chosen(pieces, &worn_all, looks.is_some(), known)
        } else {
            Vec::new()
        };
        let mut body = person.clone();
        if !picks.is_empty() {
            picked::make_room(&mut body, &picks, pieces);
            style.extend(&picks);
        }
        let style = &style[..];
        // Jason's exercise, where it shows on him: the outfit's piece stays, at the level of now; also after a reset.
        let all = if self.trains() {
            crate::fitness::levelled(self.index, his_pieces(looks, &with_training(self.index, &body, pieces), style, &clothes), self.ruled(appearance))
        } else {
            his_pieces(looks, &body, style, &clothes)
        };
        let all = self.states_of(all, live.as_deref(), asked, !rebuilt, false);
        let made_of: Vec<u32> = all.iter().map(|p| p.0).filter(|c| crate::fitness::kept(self.index, *c)).collect();
        // As in `merge_outfit`: the game's own that already is this one stays on him, and the same pieces
        // put together before are that look again.
        if rebuilt && self.body_theirs() && !REMAKING.with(|r| r.get()) && same_pieces(&all, asked) {
            NONE_WHY[self.index].store(NONE_SAME, Relaxed);
            if let Ok(mut seen) = SAME_SEEN[self.index].lock() {
                *seen = Some((all, filed, key, None));
            }
            return None;
        }
        let again = self.made_before(&all, direct && rebuilt);
        let (look, count) = match again {
            Some(look) => (Some(look), all.len() as u32),
            None => match self.compose(&all, filed, rebuilt) {
                (Some(made), _) if direct && rebuilt && made.is_the_games(id, filed) => {
                    NONE_WHY[self.index].store(NONE_SAME, Relaxed);
                    if let Ok(mut seen) = SAME_SEEN[self.index].lock() {
                        *seen = Some((all, filed, key, Some(made)));
                    }
                    return None;
                }
                (made, count) => (made.map(Composed::keep), count),
            },
        };
        if let (Some(look), None, Ok(mut c)) = (look, again, self.merge_content.lock()) {
            c.push((all, look));
        }
        let first = self.merge_said.lock().is_ok_and(|mut s| {
            let new = !s.contains(&(id, filed)) && s.len() < 4096;
            if new {
                s.push((id, filed));
            }
            new
        });
        if first {
            let left: Pieces = pieces.iter().filter(|p| !garment(p.0) && !jasons(p.0) && !made_of.contains(&p.0) && !person.iter().any(|w| w.0 == p.0) && !style.iter().any(|s| s.0 == p.0)).copied().collect();
            let hair = match &on {
                None => format!("his own (the barber's do not go on him){}{}", if picks.is_empty() { "" } else { "; picked: " }, shown(&picks)),
                Some(o) => format!(
                    "{}{}",
                    if style.is_empty() { "his own".to_string() } else { shown(style) },
                    if matches!(o.beard, crate::looks::BeardOn::Unknown) { " (a beard no item of the barber's has: his own stays)" } else { "" }
                ),
            };
            say(format_args!(
                "{} wears: his clothes on {who}: outfit id {id:#010x} filed {filed:#010x} of {} pieces{}: {} of the person + {} garments, {count} taken: {}; the clothes: {}; hair and beard: {hair}; left out, of a person: {}",
                self.name,
                pieces.len(),
                if own_outfit { " was worn at a Reset Outfit, the character's own outfit in its place" } else if undressed { " has no garment in it (a scene's, the shower's), nor has he" } else if rebuilt { ", put together on the character" } else { "" },
                person.len(),
                clothes.len(),
                if look.is_some() { "made" } else { "no look came of it" },
                shown(&clothes),
                shown(&left)
            ));
        }
        let look = look?;
        if let Ok(mut m) = self.merge_made.lock() {
            m.push((key, look));
        }
        Some(look as u64)
    }

    /// The pool of composer states is full: gives back the older ones, so that the next look can
    /// still be made. Kept: the newest `KEEP` (scene outfits made ahead, what a ped was just
    /// dressed in), the look she wears now (`merge_current`) and the looks made ahead and not
    /// yet put on (`AHEAD`). What is given back is forgotten with its look (`merge_made`,
    /// `merge_content`), so that none of them is ever handed out again. Under the game's lock
    /// for the composer, as `compose` holds it. By tmntanno (issue 7, 2026-12-18).
    fn recycle(&self, c: &Composer, states: &mut Vec<u32>) {
        const KEEP: usize = 12;
        // Not waited for: if the list of looks made ahead is busy, nothing is given back now
        // (the look is not made this time, as before, and asked for again).
        let Ok(ahead) = AHEAD[self.index].try_lock() else { return };
        if states.len() <= KEEP {
            return;
        }
        let mut protect: Vec<u64> = Vec::new();
        protect.extend(mem::u64(self.merge_current.load(Relaxed)));
        protect.extend(mem::u64(ON_LEAD[self.index].load(Relaxed)));
        protect.extend(ahead.iter().filter_map(|a| mem::u64(a.2)));
        drop(ahead);
        // And the looks whose files are held, which a copy of her in a scene may still wear, the one
        // about to be put on again and the event's: freed, she would be Lucia again in that scene.
        let Ok(held) = HELD[self.index].try_lock() else { return };
        protect.extend(held.iter().filter_map(|l| mem::u64(*l)));
        drop(held);
        let Ok(redo) = self.merge_redo.try_lock() else { return };
        protect.extend(redo.iter().filter_map(|r| mem::u64(r.0)));
        drop(redo);
        let Ok(event) = self.event.try_lock() else { return };
        protect.extend(event.look().and_then(mem::u64));
        drop(event);
        // And the last ones she was dressed in: one used again has an old state (`made_before`).
        let Ok(made) = self.merge_made.try_lock() else { return };
        protect.extend(made.iter().rev().take(KEEP).filter_map(|m| mem::u64(m.1)));
        drop(made);
        // And the one of the game's outfit she wears: a copy of her may be given it yet (`settle`).
        let Ok(pending) = PENDING[self.index].try_lock() else { return };
        protect.extend(pending.iter().filter_map(|p| p.3.as_ref()).map(|m| u64::from_le_bytes(std::array::from_fn(|i| m.bytes[i]))));
        drop(pending);
        let older = states.len() - KEEP;
        let mut kept: Vec<u32> = Vec::with_capacity(states.len());
        let mut gone = 0usize;
        for (i, state) in states.iter().copied().enumerate() {
            // SAFETY: a state of ours, still given out; its entry's first 8 bytes are its look's.
            let entry = unsafe { (c.entry_of)(state) } as usize;
            let id = if entry >= 0x1_0000 { mem::u64(entry) } else { None };
            if i >= older || id.is_some_and(|id| protect.contains(&id)) {
                kept.push(state);
            } else {
                // SAFETY: emptied, then given back, as `compose` does with the states of a
                // session that is over.
                unsafe {
                    (c.clear)(state);
                    (c.release)(state);
                }
                gone += 1;
            }
        }
        if gone == 0 {
            return;
        }
        *states = kept.clone();
        // The looks still standing: by the first 8 bytes of their entries.
        let live: Vec<u64> = kept
            .iter()
            .filter_map(|s| {
                // SAFETY: as above.
                let entry = unsafe { (c.entry_of)(*s) } as usize;
                if entry >= 0x1_0000 { mem::u64(entry) } else { None }
            })
            .collect();
        if let Ok(mut made) = self.merge_made.lock() {
            made.retain(|m| {
                let stays = mem::u64(m.1).is_some_and(|id| live.contains(&id));
                if let (false, Some(filed), Ok(mut left)) = (stays, mem::u32(m.1 + 4), LEFT[self.index].lock()) {
                    left.insert(filed);
                }
                stays
            });
        }
        if let Ok(mut content) = self.merge_content.lock() {
            content.retain(|m| mem::u64(m.1).is_some_and(|id| live.contains(&id)));
        }
        let worn = mem::u64(self.merge_current.load(Relaxed)).is_some_and(|id| live.contains(&id));
        say(format_args!("{} wears: the composer's states were used up: {gone} of the older outfits given back, {} kept (what she wears among them: {})", self.name, kept.len(), if worn { "yes" } else { "no" }));
    }

    /// A look made by the game's composer from `pieces`, in that order (for one place, the
    /// game keeps the piece added last), and its count of pieces. `filed`: the hash given to
    /// a look the composer leaves without one.
    /// `spare`: not the last places, which are left for the story's outfits.
    fn compose(&self, pieces: &[(u32, u32)], filed: u32, spare: bool) -> (Option<Composed>, u32) {
        if self.merge_busy.swap(true, Relaxed) {
            NONE_WHY[self.index].store(NONE_FAILED, Relaxed);
            return (None, 0);
        }
        let c = composer();
        let mut out = Sixteen([0; 16]);
        let (place, blocks) = (Sixteen([0; 16]), [[0u8; 32]; 2]);
        let mut count = 0u32;
        let (mut fresh, mut retired, mut room) = (0u32, 0usize, (0usize, 0usize, 0usize));
        // SAFETY: on the game's own thread, under the game's lock for its
        // composer, with states that are ours.
        unsafe {
            (c.lock)(c.the_lock);
            // A state of its own for every outfit, kept for the session: emptying a state does
            // not take its pieces away (seen 2026-12-08: each outfit's clothes over the last's),
            // and giving one back unmakes the look a ped still wears (Lucia again in cutscenes).
            if let Ok(mut states) = self.merge_states.lock() {
                if self.merge_stale.swap(false, Relaxed) {
                    for s in states.drain(..) {
                        (c.clear)(s);
                        (c.release)(s);
                    }
                    if let Ok(mut made) = self.merge_made.lock() {
                        made.clear();
                    }
                    if let Ok(mut content) = self.merge_content.lock() {
                        content.clear();
                    }
                }
                still_ours(&RETIRED[self.index], &states);
                // Those of looks no ped was ever given, and no longer needed.
                let back = RETIRED[self.index].lock().map(|mut r| given_back(&mut r)).unwrap_or_default();
                for state in back {
                    if let Some(i) = states.iter().position(|s| *s == state) {
                        states.remove(i);
                        (c.clear)(state);
                        (c.release)(state);
                        retired += 1;
                    }
                }
                let mut reused = 0u8;
                let free = free_states();
                let most = if free >= 72 { 112 } else { 64 };
                // The two leads share what there is.
                let others: usize = LEADS.iter().filter(|l| l.index != self.index).map(|l| l.merge_states.lock().map_or(0, |s| s.len())).sum();
                let reserve = if spare { 16 } else { 0 };
                // Used up: the oldest are given back, where nothing was before the next session
                // (issue 7: after some 48 outfits in a shop no new one could be made).
                if states.len() + others + reserve >= most {
                    self.recycle(&c, &mut states);
                    still_ours(&RETIRED[self.index], &states);
                }
                room = (states.len() + others, most - reserve, free);
                if states.len() + others + reserve < most {
                    (c.alloc)(&mut fresh, &mut reused, 1);
                }
                // 1.3.5: the game's own places used up before ours: the oldest of ours are given back too.
                if (fresh == 0 || fresh == u32::MAX) && states.len() + others + reserve < most {
                    self.recycle(&c, &mut states);
                    still_ours(&RETIRED[self.index], &states);
                    (c.alloc)(&mut fresh, &mut reused, 1);
                }
                if fresh != 0 && fresh != u32::MAX {
                    states.push(fresh);
                    (c.clear)(fresh);
                    for piece in pieces {
                        let pair = [piece.0, piece.1];
                        (c.add)(pair.as_ptr(), fresh, 0, 0);
                    }
                    let entry = (c.entry_of)(fresh) as usize;
                    if entry >= 0x1_0000 && mem::u32(entry + 4).is_some() {
                        if mem::u32(entry + 4) == Some(0) {
                            ((entry + 4) as *mut u32).write_unaligned(filed ^ 0x5a5a_0016);
                        }
                        count = mem::u32(entry + 0x4c).unwrap_or(0);
                        (c.recompute)(entry as u64);
                        (c.make)(out.0.as_mut_ptr(), entry as u64, 1, place.0.as_ptr(), blocks[0].as_ptr(), blocks[1].as_ptr());
                    }
                }
            }
            (c.unlock)(c.the_lock);
        }
        self.merge_busy.store(false, Relaxed);
        if retired != 0 {
            static TOLD: AtomicU64 = AtomicU64::new(0);
            let all = TOLD.fetch_add(retired as u64, Relaxed) + retired as u64;
            // The first, then every 50.
            if all == retired as u64 || all / 50 != (all - retired as u64) / 50 {
                say(format_args!("{} wears: states of outfits the game had already put together given back: {all} so far", self.name));
            }
        }
        if out.0[..8] == [0u8; 8] {
            NONE_WHY[self.index].store(NONE_FAILED, Relaxed);
            let why = if room.0 >= room.1 { "no state left for the mod" } else if fresh == 0 || fresh == u32::MAX { "the game gave no state" } else { "the look came out empty" };
            static TOLD: AtomicU64 = AtomicU64::new(0);
            if TOLD.fetch_add(1, Relaxed) < 200 {
                say(format_args!("{} wears: nothing composed for filed {filed:#010x}: {why} (the mod's states {} of {}, the game's free ones {})", self.name, room.0, room.1, room.2));
            }
            return (None, count);
        }
        let mut bytes = Box::new([0u8; 16]);
        bytes[..12].copy_from_slice(&out.0[..12]);
        (Some(Composed { state: fresh, bytes }), count)
    }

    /// EXPERIMENTAL (alpha 1.5), "body: theirs": whether this lead is to be built from the
    /// character's own model, skeleton and all, where otherwise the lead keeps their own model
    /// and wears the character's look. Asked for the other kind (a man for Lucia, a woman for
    /// Jason): on the lead's own skeleton such a look has stretched hands (2026-12-07). What it
    /// costs is not known yet; expected: the game's wardrobe does not fit (every outfit it
    /// puts together is replaced by the look picked), and what the game does by the lead's
    /// model may not happen. Takes effect when the ped is next built (a load). No side effects.
    fn body_theirs(&self) -> bool {
        let key = settings::character(self.index).key;
        settings::body_theirs(self.index)
            && key != 0
            // Never the other lead's model: a ped of it is that lead's.
            && !settings::LEAD_KEYS.contains(&key)
            && !settings::restore()
            && self.other.load(Relaxed) == key
            && self.status.load(Relaxed) == READY
            && self.other_number.load(Relaxed) != NO_MODEL as usize
    }

    /// Whether a scene's outfit is made, and its files asked for, before the scene puts it on: with
    /// either body (until 2026-12-15 only on the character's own model, so that on Lucia's every
    /// outfit came late again).
    fn makes_ahead(&self) -> bool {
        self.clothes_on() && (self.body_theirs() || self.wearing())
    }

    /// "Body: theirs": the look to put on a ped of the character's model in place of
    /// `appearance`: the look picked, unless what is asked for is that look, one of the
    /// character's own ordinary looks (the game's own ped of that character keeps its looks),
    /// or a single piece the game adds.
    fn body_worn(&self, appearance: u64) -> Option<u64> {
        let look = self.look.load(Relaxed) as u64;
        if look == 0 || appearance < 0x1_0000 {
            return None;
        }
        if mem::u64(appearance as usize) == mem::u64(look as usize) {
            return None;
        }
        let kind = mem::u8(appearance as usize + 8)? & 0xf;
        let filed = mem::u32(appearance as usize + 4)?;
        if kind == 1 || (kind == 4 && filed as usize == self.filed.load(Relaxed)) {
            return None;
        }
        Some(look)
    }

    /// Whether `appearance` is a look made here: the same look by its content hash (the game
    /// keeps one look under several ids).
    fn made_here(&self, appearance: u64) -> bool {
        let Some(filed) = mem::u32(appearance as usize + 4) else { return false };
        !self.merge_stale.load(Relaxed) && self.merge_made.lock().is_ok_and(|m| m.iter().any(|l| mem::u32(l.1 + 4) == Some(filed)))
    }

    /// Version 16: the look of Lucia's clothes she wears now, for a copy asked for in a look made
    /// here. `None`: none yet, or the scene asks for another outfit.
    fn theirs_now(&self, appearance: u64) -> Option<u64> {
        if !self.clothes_on() || self.merge_stale.load(Relaxed) {
            return None;
        }
        let filed = mem::u32(appearance as usize + 4)?;
        self.worn_again();
        // The game's own outfit she wears: the copy has it already, and no state is spent.
        if self.left_is(filed) {
            return Some(appearance);
        }
        if !self.made_here(appearance) && !LEFT[self.index].lock().is_ok_and(|l| l.contains(&filed)) {
            return None;
        }
        self.settle();
        let now = self.merge_current.load(Relaxed) as u64;
        (now != 0).then_some(now)
    }

    /// After options were only looked at, what the lead really wears is again the look worn now: the outfit
    /// last asked for their own ped is taken as if the game asked for it again. Else a scene's copy of
    /// them had the last option looked at.
    fn worn_again(&self) {
        if self.merge_stale.load(Relaxed) || !self.clothes_on() || !self.body_theirs() || !LOOKED_AT[self.index].swap(false, Relaxed) {
            return;
        }
        let Some(b) = LAST_ASKED[self.index].lock().ok().and_then(|a| *a) else { return };
        let mut buf = Sixteen([0; 16]);
        buf.0[..12].copy_from_slice(&b);
        let asked = buf.0.as_ptr() as u64;
        if let Some(Some(look)) = self.theirs_clothes(asked, false) {
            self.merge_current.store(look as usize, Relaxed);
            hold_look(self.index, look as usize);
            let_go(self.index, look as usize, false);
        }
        say(format_args!("{} wears: what was only looked at is over: the outfit worn is the one filed {:#010x}", self.name, mem::u32(asked as usize + 4).unwrap_or(0)));
    }

    /// Whether what she wears now is the game's own outfit with the content `filed`, left on her.
    fn left_is(&self, filed: u32) -> bool {
        filed != 0 && PENDING[self.index].lock().is_ok_and(|p| p.as_ref().is_some_and(|p| p.1 == filed))
    }

    /// The game's own outfit left on her is now `next`; the state of the one before, if it has one,
    /// is not needed any more.
    fn leave(&self, next: Option<Pending>) {
        let Ok(mut pending) = PENDING[self.index].lock() else { return };
        let before = std::mem::replace(&mut *pending, next);
        drop(pending);
        self.retire(before);
    }

    /// What she wears could not be made ours: a copy asked for in it keeps it, the look before is not it.
    fn not_left(&self, filed: u32) {
        if let Ok(mut left) = LEFT[self.index].lock() {
            left.remove(&filed);
        }
    }

    fn retire(&self, left: Option<Pending>) {
        if let (Some((.., Some(made))), Ok(mut retired)) = (left, RETIRED[self.index].lock()) {
            retired.push(made.state);
        }
    }

    /// Version 15, "body: theirs" with "Lucia's clothes": for a ped of the character's own model,
    /// `Some(Some(look))` the outfit asked for made of the character's person and Lucia's
    /// clothes, `Some(None)` a look of ours (left as it is: asked again, it must not be replaced
    /// or the game asks for its outfit without end, seen 2026-12-14: 148 times in 3 minutes),
    /// `None` not such an outfit (the look picked, as before).
    fn theirs_clothes(&self, appearance: u64, copy: bool) -> Option<Option<u64>> {
        if !self.clothes_on() || appearance < 0x1_0000 {
            return None;
        }
        let kind = mem::u8(appearance as usize + 8)? & 0xf;
        let filed = mem::u32(appearance as usize + 4)?;
        // A piece the game adds, or one of the character's own ordinary looks: as before.
        if kind == 1 || (kind == 4 && filed as usize == self.filed.load(Relaxed)) {
            return None;
        }
        self.note_level(appearance, copy);
        // Trial 10: what the lead wore at a reset is made again, not taken as it was made.
        let renew = reset_again(self.index, filed);
        // 1.3.3: another outfit asked for her: the game's one left on her before is no longer worn.
        // The same one asked for again stays, unless the character or their hair was changed since.
        let key = self.merge_worn(mem::u64(self.look.load(Relaxed)).unwrap_or(0));
        let stays = kind == 3 && !renew && PENDING[self.index].lock().is_ok_and(|p| p.as_ref().is_some_and(|p| p.1 == filed && p.2.2 == key));
        if !copy && !stays {
            self.leave(None);
        }
        let asked = mem::u64(appearance as usize);
        if asked.is_some() && asked == mem::u64(self.look.load(Relaxed)) {
            return Some(None);
        }
        // Version 6: what she wore before the event's outfit, read by the game while that loads.
        if !copy && !self.merge_stale.load(Relaxed) {
            if let Some(look) = self.event_instead(appearance) {
                self.leave(None);
                return Some(Some(look));
            }
        }
        if stays {
            if !copy {
                note_asked(self.index, appearance);
            }
            return Some(None);
        }
        // `copy`: a copy of her for a scene; what it wears never becomes what she wears.
        let ruled = self.ruled(appearance);
        if let Some(ours) = self.same_content(filed, ruled).filter(|_| !renew) {
            // The look put on again by us is the one she wears already: its tries go on.
            let again = ours == self.merge_current.load(Relaxed) && mem::u64(ours) == asked;
            if !copy && !again {
                self.keep_asked(ours);
                self.event_dressed(appearance, ours);
            }
            return Some(None);
        }
        if !copy && !self.made_here(appearance) {
            note_asked(self.index, appearance);
        }
        let worn = mem::u64(self.look.load(Relaxed)).unwrap_or(0);
        let ahead = if self.merge_stale.load(Relaxed) || renew {
            None
        } else {
            // Not one made with outdated states.
            AHEAD[self.index].lock().ok().and_then(|mut a| a.iter().position(|x| x.0 == filed && x.1 == worn && self.state_fresh(x.2, ruled)).map(|i| a.remove(i).2))
        };
        let look = match ahead {
            Some(look) => {
                if let Ok(mut m) = self.merge_made.lock() {
                    m.push(((mem::u32(appearance as usize)?, filed, self.merge_worn(worn)), look));
                }
                say(format_args!("ahead: filed {filed:#010x} is put on: files {}", if mem::u32(look + 4) == Some(filed) { "the game's" } else if look_loaded(look) { "in" } else { "not in yet" }));
                look as u64
            }
            None => {
                let pieces = look_pieces(appearance)?;
                let rebuilt = !self.own_body(&pieces);
                let direct = !copy && kind == 3 && !renew;
                match self.merge_outfit(appearance, rebuilt, direct) {
                    Some(look) => look,
                    None => return self.game_look_left(appearance, &pieces, rebuilt, copy),
                }
            }
        };
        if !copy {
            self.event_dressed(appearance, look as usize);
        }
        // Version 20: the look made is the very one asked for (the game put it together on the
        // character's body itself, some four seconds ahead for a scene, its files loaded). Put
        // in its place, ours showed the outfit before until its own files were in.
        if mem::u32(look as usize + 4) == Some(filed) {
            if !copy {
                self.keep_asked(look as usize);
            }
            return Some(None);
        }
        Some(Some(look))
    }

    /// A scene's copy is dressed once and nothing repeats it: with the files of `wanted` not in, it
    /// has no body. What it is given (`wanted` when nothing else is in either), and what to write down.
    fn copy_wears(&self, wanted: u64) -> (u64, &'static str) {
        let ready = |look: u64| look_loaded(look as usize);
        let (mut games, mut worn, mut picked) = (0, 0, 0);
        if !ready(wanted) {
            // The game's own the lead wears: the content of `wanted`, or one left on them (`LEFT`), as
            // `ON_LEAD` may be the outfit before.
            if let Some(last) = LAST_ASKED[self.index].lock().ok().and_then(|a| *a) {
                let (mut low, mut high) = ([0u8; 8], [0u8; 4]);
                low.copy_from_slice(&last[..8]);
                high.copy_from_slice(&last[8..]);
                let filed = u32::from_le_bytes([last[4], last[5], last[6], last[7]]);
                let wanted_filed = mem::u32(wanted as usize + 4).unwrap_or(0);
                let left = LEFT[self.index].lock().is_ok_and(|l| l.contains(&filed));
                if games_serves(filed, wanted_filed, left) {
                    let given = &COPY_GIVEN[self.index];
                    given[0].store(u64::from_le_bytes(low), Relaxed);
                    given[1].store(u64::from(u32::from_le_bytes(high)), Relaxed);
                    let at = given.as_ptr() as u64;
                    // The game reuses outfit numbers: with the same content, the same pieces.
                    if look_pieces(at).is_some_and(|a| !a.is_empty() && (filed != wanted_filed || look_pieces(wanted).is_some_and(|b| same_pieces(&a, &b)))) {
                        games = at;
                    }
                }
            }
            let ours = ON_LEAD[self.index].load(Relaxed);
            // Never one of the lead's own body (the mod off): not for the character's model.
            if !self.merge_stale.load(Relaxed) && !self.is_way_back(ours) {
                worn = ours as u64;
            }
            picked = self.look.load(Relaxed) as u64;
        }
        match copy_choice([wanted, games, worn, picked], ready) {
            Some(0) => (wanted, "its files are in"),
            Some(1) => (games, "files not in: given the game's own outfit they wear"),
            Some(2) => (worn, "files not in: given the look of ours last on them"),
            Some(_) => (picked, "files not in: given the look picked"),
            None => (wanted, "files not in, nor any other's: left so"),
        }
    }

    /// 1.3.3: when no look of ours came of an outfit the game put together on the character's
    /// own model, the game's own is left on her (`Some(None)`) where it shows her as she should be:
    /// the character's body, none of Lucia's body or skin. `None`: as before, the look picked.
    /// Never an outfit with Lucia's own body in it (`rebuilt` false): on the character's model that
    /// would show Lucia's body.
    fn game_look_left(&self, appearance: u64, pieces: &[(u32, u32)], rebuilt: bool, copy: bool) -> Option<Option<u64>> {
        let why = NONE_WHY[self.index].load(Relaxed);
        if why == NONE_OTHER || !rebuilt {
            return None;
        }
        let (id, filed) = (mem::u32(appearance as usize).unwrap_or(0), mem::u32(appearance as usize + 4).unwrap_or(0));
        let first = LEFT_SAID.lock().is_ok_and(|mut s| {
            let new = !s.contains(&(self.index, id, filed)) && s.len() < 4096;
            if new {
                s.push((self.index, id, filed));
            }
            new
        });
        let base = self.merge_base.lock().map(|b| b.clone()).unwrap_or_default();
        let unfit = if why == NONE_SAME {
            None
        } else if self.wearing_pieces.lock().map_or(true, |w| !someone_elses(pieces, &w).is_empty()) {
            Some("someone else's body is in it")
        } else {
            game_look_unfit(pieces, &base, |c| self.index == 0 && lucia_alt(c))
        };
        if let Some(reason) = unfit {
            if first {
                say(format_args!(
                    "{} wears: no look of ours came of outfit id {id:#010x} filed {filed:#010x} and the game's own cannot stay ({reason}): the look picked is put on",
                    self.name
                ));
            }
            return None;
        }
        if !copy {
            // Nothing of ours is put on again over it.
            if let Ok(mut redo) = self.merge_redo.lock() {
                *redo = None;
            }
            let same = if why == NONE_SAME { SAME_SEEN[self.index].lock().ok().and_then(|mut s| s.take()) } else { None };
            if let Some((all, filed, ..)) = &same {
                if let Ok(mut left) = LEFT[self.index].lock() {
                    left.insert(*filed);
                }
                // What she wore before an event of the story is told by it. Never an event's itself.
                if let Ok(mut e) = self.event.lock() {
                    e.dressed(0, self.garments(pieces), self.garments(all), false, std::time::Instant::now());
                }
            }
            if same.is_none() {
                self.not_left(filed);
            }
            self.leave(same);
            // The first one after a load: made ours at once, or `merge_stale` stays up until another outfit is made
            // and nothing is prepared, kept or changed for her until then.
            if self.merge_stale.load(Relaxed) {
                self.settle();
            }
        }
        if first {
            let held = base.iter().filter(|b| pieces.contains(b)).count();
            say(format_args!(
                "{} wears: left the game's own look: outfit id {id:#010x} filed {filed:#010x}{}: {}",
                self.name,
                if copy { " (a copy for a scene)" } else { "" },
                if why == NONE_SAME {
                    format!("it already is what we would put together of its {} pieces, no state kept", pieces.len())
                } else {
                    format!("no look of ours could be made (the composer gave none: no state left, or busy), and it holds {held} of the {} pieces of {}'s body and none of Lucia's", base.len(), settings::character(self.index).name)
                }
            ));
        }
        Some(None)
    }

    /// 1.3.3: the game's own outfit left on her (`game_look_left`) is made into a look of ours, one
    /// state, when one is needed: a copy of her for a scene, or her clothes asked for again in the
    /// menu, are given what she wears now (`merge_current`).
    fn settle(&self) {
        let Some((all, filed, key, made)) = PENDING[self.index].lock().ok().and_then(|mut p| p.take()) else { return };
        // Not dropped for `merge_stale`: `PENDING` is emptied when a session starts, so this one is of
        // this session, and `compose` lets the old states go and lowers it.
        if !self.clothes_on() {
            return;
        }
        let look = made.or_else(|| self.compose(&all, filed, true).0).map(Composed::keep);
        let Some(look) = look else {
            self.not_left(filed);
            say(format_args!("{} wears: the game's own look she wears (filed {filed:#010x}) could not be made ours (no state left): a copy of her keeps the look before", self.name));
            return;
        };
        if let Ok(mut m) = self.merge_made.lock() {
            m.push((key, look));
        }
        if let Ok(mut c) = self.merge_content.lock() {
            c.push((all, look));
        }
        self.keep_asked(look);
        say(format_args!("{} wears: the game's own look she wears (filed {filed:#010x}) is made ours now, for a copy of her: {}", self.name, if mem::u32(look + 4) == Some(filed) { "the same look" } else { "the same pieces" }));
    }

    /// "Put her clothes on again" in the menu: what she wears is put on her once more, as soon as
    /// its files are in.
    fn menu(&self) {
        type Show = Mutex<Option<(usize, std::time::Instant)>>;
        static SHOW: [Show; settings::LEADS] = [const { Mutex::new(None) }; settings::LEADS];
        let Ok(mut show) = SHOW[self.index].lock() else { return };
        let worn = || {
            let now = self.merge_current.load(Relaxed);
            if now != 0 && !self.merge_stale.load(Relaxed) { now } else { self.look.load(Relaxed) }
        };
        if settings::take_redress(self.index) {
            self.worn_again();
            self.settle();
            let able = local_player() != 0 && self.wearing() && self.body_theirs();
            if able {
                let look = worn();
                if look == self.look.load(Relaxed) {
                    self.body_asked.store(false, Relaxed);
                    self.body_files();
                } else {
                    hold_look(self.index, look);
                }
                *show = Some((look, std::time::Instant::now()));
            }
            say(format_args!("menu: {}'s clothes are asked for again: {}", self.name, if able { "put on once their files are in" } else { "not now, themselves or not in the game" }));
        }
        let Some((look, since)) = *show else { return };
        if !look_loaded(look) && since.elapsed() < std::time::Duration::from_secs(10) {
            return;
        }
        *show = None;
        // Another outfit since: that one stays.
        if look == worn() && self.wearing() {
            self.dress_her(look, "the clothes she wears, asked for again in the menu");
        }
    }

    /// Whether the player is someone of another model than this lead's own.
    fn away(&self) -> bool {
        let (own, player) = (self.record.load(Relaxed) as u64, mem::u64(local_player() as usize + 0x20));
        own != 0 && player.is_some_and(|p| p != own)
    }

    /// Her ped is dressed in `look`, be she the player or not.
    fn dress_her(&self, look: usize, what: &str) {
        let hers = self.record.load(Relaxed) as u64;
        let model = mem::u64(local_player() as usize + 0x20);
        let theirs = self.body_theirs() && model == Some(self.other_record.load(Relaxed) as u64);
        if (hers != 0 && model == Some(hers)) || theirs {
            self.dress_player(look, what);
        } else {
            self.dress_away(look, what);
        }
    }

    /// The event's look, if `appearance` is the outfit she wore before it (see `event`).
    fn event_instead(&self, appearance: u64) -> Option<u64> {
        let pieces = look_pieces(appearance)?;
        let look = self.event.lock().ok()?.instead(&self.garments(&pieces), self.own_body(&pieces), std::time::Instant::now(), look_loaded)?;
        say(format_args!("{} wears: the outfit before the event's is asked for again: the event's is kept on", self.name));
        Some(look as u64)
    }

    /// She is dressed in `look`, made here of the outfit `appearance`.
    fn event_dressed(&self, appearance: u64, look: usize) {
        let Some(pieces) = look_pieces(appearance) else { return };
        let made = self.merge_content.lock().ok().and_then(|c| c.iter().find(|c| c.1 == look).map(|c| self.garments(&c.0)));
        let asked = self.garments(&pieces);
        if let Ok(mut e) = self.event.lock() {
            e.dressed(look, asked.clone(), made.unwrap_or(asked), self.own_body(&pieces), std::time::Instant::now());
        }
    }

    /// The look made here with the content hash `filed`, if any. Not one made before a reset of this
    /// lead (trial 10): an outfit the game puts together later still holds what was reset, and the
    /// look made of it then would leave that on.
    fn same_content(&self, filed: u32, ruled: bool) -> Option<usize> {
        if self.merge_stale.load(Relaxed) {
            return None;
        }
        let before = PRE_RESET[self.index].lock().map(|p| p.clone()).unwrap_or_default();
        let look = self.merge_made.lock().ok()?.iter().find(|m| mem::u32(m.1 + 4) == Some(filed) && !before.contains(&m.1)).map(|m| m.1)?;
        // Not one with outdated states.
        self.state_fresh(look, ruled).then_some(look)
    }

    /// Trial 10: "Reset Hair", "Reset Make-up" or "Reset Outfit" pressed in the menu for this lead
    /// (`orders`). Hair: the hairstyle, its colour and the brows of the salon, the mirror or the
    /// story that the character has now are no longer put on them, who has their own again. Make-up:
    /// the same for make-up, lipstick, eyeshadow, blush and lashes. Outfit: what the lead wears now is
    /// made of the character's own outfit (the look picked) in place of the lead's clothes, with the
    /// hair and make-up the character has. Made at once of the outfit the game last asked for the
    /// lead and put on as soon as its files are in; what the game asks for later that is new (the
    /// salon, the mirror, the wardrobe, a shop, the story) goes on as before.
    fn reset(&self, what: crate::orders::Asked) {
        let words = what.words();
        let who = settings::character(self.index).name;
        if !self.wearing() {
            say(format_args!("reset {words} for {}: nothing done, {} plays as themselves now", self.name, self.name));
            return;
        }
        if !self.clothes_on() {
            say(format_args!("reset {words} for {}: nothing to do, {who} wears their own look already (the wardrobe or {}'s clothes are off, or {who} is not of {}'s kind)", self.name, self.name, self.name));
            return;
        }
        // Lucia's style goes on who is in her place only with lucia_hair on (`clothes_merged`), and the
        // barber's hair and beard on the man in Jason's only where `styled` (`his_clothes`): no make-up.
        let his = self.his_looks();
        let style_on = if self.index == 0 { settings::lucia_hair() } else { his.is_some() };
        let (hair, makeup, outfit) = (what.hair && style_on, what.makeup && style_on && self.index == 0, what.outfit);
        if (what.hair || what.makeup) && !style_on {
            let why = match self.index {
                0 => "lucia_hair is off",
                _ if !settings::jason_hair() => "jason_hair is off",
                _ => "the barber's do not go on them",
            };
            say(format_args!("reset {words} for {}: {who} has their own hair and make-up already ({why})", self.name));
        } else if what.makeup && !makeup {
            say(format_args!("reset {words} for {}: {who} has their own make-up already (Jason has no menu of it)", self.name));
        }
        if !hair && !makeup && !outfit {
            return;
        }
        let words = crate::orders::Asked { hair, makeup, outfit }.words();
        // The salon, the mirror and the inventory go by the character's own hair from here on. Not Jason's:
        // nothing of his is written. What was chosen stays in his save, for himself too, and it is the default
        // of the barber's menu that takes it out of there.
        if hair && self.index == 0 && settings::styled(0) {
            crate::remembered::forget(BASE.load(Relaxed));
        }
        if self.wearing_pieces.lock().is_ok_and(|w| w.is_empty()) {
            self.note_pieces(self.look.load(Relaxed));
        }
        let worn_all: Pieces = self.wearing_pieces.lock().map(|w| w.clone()).unwrap_or_default();
        // The game's own outfit left on her is made ours first: it is the one that is reset, and what a
        // copy of her is given after it. Not what was only looked at.
        self.worn_again();
        self.settle();
        let current = if self.merge_stale.load(Relaxed) { 0 } else { self.merge_current.load(Relaxed) };
        // What the lead wears: the game's outfit (or, if none was asked for yet, the look of ours on
        // now) and the look made of it here.
        let mut asked = LAST_ASKED[self.index].lock().ok().and_then(|a| *a);
        if asked.is_none() && current != 0 {
            let mut b = [0u8; 12];
            if mem::bytes(current, &mut b) {
                asked = Some(b);
            }
        }
        let mut buf = Sixteen([0; 16]);
        if let Some(b) = asked {
            buf.0[..12].copy_from_slice(&b);
        }
        let asked_at = buf.0.as_ptr() as u64;
        let (mut hashes, mut styles) = (Vec::new(), Vec::new());
        for (look, there) in [(asked_at, asked.is_some()), (current as u64, current != 0)] {
            if !there {
                continue;
            }
            if let Some(filed) = mem::u32(look as usize + 4) {
                hashes.push(filed);
            }
            if hair || makeup {
                if let Some(pieces) = look_pieces(look) {
                    if let Some(looks) = his {
                        let whole = jasons_body(&pieces, &worn_all);
                        styles.extend(looks.reset_out_him(&pieces, &worn_all, whole));
                        if !whole {
                            styles.extend(picked::only_style(picked::chosen(&pieces, &worn_all, true, |c| JASON_BODY.contains(&c) || garment(c) || looks.part_him(c).is_some()), true, true));
                        }
                        continue;
                    }
                    let whole = lucias_body(&pieces);
                    styles.extend(match crate::looks::now(self.index).filter(|_| !settings::mandy(self.index)) {
                        Some(looks) => looks.reset_out(&pieces, &worn_all, whole, hair, makeup),
                        None => style::reset_out(&pieces, &worn_all, whole, hair, makeup),
                    });
                    if !whole {
                        let own = |c: u32| crate::looks::now(self.index).is_some_and(|l| l.part(c).is_some());
                        styles.extend(picked::only_style(picked::chosen(&pieces, &worn_all, true, |c| lucias(c) || lucia_alt(c) || own(c)), hair, makeup));
                    }
                }
            }
        }
        if his.is_some() && !styles.is_empty() {
            say(format_args!("reset {words} for {}: until the game is closed; to keep it, choose \"{who} Default\" at the barber's or the mirror (Jason's save still has what was chosen there)", self.name));
        }
        // Nothing of the salon's or the mirror's on them: no look is made (each takes one of the
        // composer's states, of which there are few).
        if !outfit && styles.is_empty() {
            say(format_args!("reset {words} for {} ({who}): nothing to reset, {who} has their own {words} already", self.name));
            return;
        }
        let left_out = with_reset(self.index, |r| {
            keep_last(&mut r.again, hashes.iter().copied());
            keep_last(&mut r.left_out, styles.iter().copied());
            if outfit {
                keep_last(&mut r.outfit, hashes.iter().copied());
                r.own_clothes = true;
            }
            // The save of this reset; what was reset in another one is not this one's.
            r.here = Some(true);
            r.last_shown = None;
            keep_last(&mut r.saves, hashes.iter().copied());
            r.count += 1;
            r.left_out.len()
        });
        // What was made before is not given again: the looks made so far, the scenes' outfits made
        // ahead, and the game's own left on her.
        if let (Ok(made), Ok(mut before)) = (self.merge_made.lock(), PRE_RESET[self.index].lock()) {
            keep_last_looks(&mut before, made.iter().map(|m| m.1));
        }
        if let Ok(mut a) = AHEAD[self.index].lock() {
            a.clear();
        }
        for of in [&PENDING[self.index], &SAME_SEEN[self.index]] {
            if let Ok(mut p) = of.lock() {
                let left = p.take();
                drop(p);
                self.retire(left);
            }
        }
        let shown: Vec<String> = styles.iter().map(|c| format!("{c:08x}")).collect();
        say(format_args!(
            "reset {words} for {} ({who}): pressed in the menu; the outfits of content {:08x?} are made again{}{}",
            self.name,
            hashes,
            if hair || makeup { format!("; the style pieces {who} had are left out ({}), {left_out} in all", if shown.is_empty() { "none of the salon's or the mirror's".to_string() } else { shown.join(" ") }) } else { String::new() },
            if outfit { format!("; those outfits are {who}'s own outfit, and {who}'s own clothes stay on in what the game puts together") } else { String::new() }
        ));
        if asked.is_none() {
            say(format_args!("reset {words} for {}: nothing asked for {} yet in this session: it shows when the game next dresses them", self.name, self.name));
            return;
        }
        let Some(pieces) = look_pieces(asked_at) else {
            say(format_args!("reset {words} for {}: the outfit worn could not be read: it shows when the game next dresses them", self.name));
            return;
        };
        let rebuilt = !self.own_body(&pieces);
        match self.clothes_merged(asked_at, rebuilt).map(|l| l as usize) {
            Some(look) if look != current => {
                self.merge_current.store(look, Relaxed);
                hold_look(self.index, look);
                let_go(self.index, look, false);
                // It is for the player, whatever was looked at before.
                if let Ok(mut last) = SHOWN_LAST[self.index].lock() {
                    *last = None;
                }
                if let Ok(mut redo) = self.merge_redo.lock() {
                    *redo = Some((look, std::time::Instant::now() + std::time::Duration::from_millis(300), 12));
                }
                say(format_args!("reset {words} for {}: made of the outfit worn (filed {:#010x}): put on as soon as its files are in", self.name, mem::u32(asked_at as usize + 4).unwrap_or(0)));
            }
            _ => say(format_args!("reset {words} for {}: no other look came of the outfit worn: it shows when the game next dresses them", self.name)),
        }
    }

    /// The test button's level of muscle (`trial`): the outfit worn made again with it, as a reset makes it again, and put
    /// on as soon as its files are in.
    #[cfg(feature = "trial")]
    fn train(&self) {
        if !self.wearing() || !self.clothes_on() || !self.trains() {
            say(format_args!("test: {}'s muscle: nothing done, not in {}'s clothes as someone else now", self.name, self.name));
            return;
        }
        self.settle();
        let current = if self.merge_stale.load(Relaxed) { 0 } else { self.merge_current.load(Relaxed) };
        let mut asked = LAST_ASKED[self.index].lock().ok().and_then(|a| *a);
        if asked.is_none() && current != 0 {
            let mut b = [0u8; 12];
            if mem::bytes(current, &mut b) {
                asked = Some(b);
            }
        }
        if let Ok(mut a) = AHEAD[self.index].lock() {
            a.clear();
        }
        for of in [&PENDING[self.index], &SAME_SEEN[self.index]] {
            if let Ok(mut p) = of.lock() {
                let left = p.take();
                drop(p);
                self.retire(left);
            }
        }
        let mut buf = Sixteen([0; 16]);
        if let Some(b) = asked {
            buf.0[..12].copy_from_slice(&b);
        }
        let asked_at = buf.0.as_ptr() as u64;
        let Some(pieces) = asked.and_then(|_| look_pieces(asked_at)) else {
            say(format_args!("test: {}'s muscle: the outfit worn is not known yet: it shows when the game next dresses them", self.name));
            return;
        };
        // Back at the game's own level it can be the game's own outfit, piece by piece: that one is made ours.
        let look = self.clothes_merged(asked_at, !self.own_body(&pieces)).map(|l| l as usize).or_else(|| {
            let same = SAME_SEEN[self.index].lock().ok()?.take().filter(|_| NONE_WHY[self.index].load(Relaxed) == NONE_SAME)?;
            *PENDING[self.index].lock().ok()? = Some(same);
            self.settle();
            (!self.merge_stale.load(Relaxed)).then(|| self.merge_current.load(Relaxed))
        });
        match look {
            Some(look) if look != current && look != 0 => {
                self.merge_current.store(look, Relaxed);
                hold_look(self.index, look);
                let_go(self.index, look, false);
                if let Ok(mut last) = SHOWN_LAST[self.index].lock() {
                    *last = None;
                }
                if let Ok(mut redo) = self.merge_redo.lock() {
                    *redo = Some((look, std::time::Instant::now() + std::time::Duration::from_millis(300), 12));
                }
                say(format_args!("test: {}'s muscle: made of the outfit worn: put on as soon as its files are in", self.name));
            }
            _ => say(format_args!("test: {}'s muscle: no other look came of the outfit worn: it shows when the game next dresses them", self.name)),
        }
    }

    /// Lets go of the looks made here whose content is `old`, those made ahead too: with its content gone, one of
    /// them would be taken for fresh (`state_fresh`). How many.
    fn forget(&self, old: impl Fn(usize, &[(u32, u32)]) -> bool) -> usize {
        let looks: Vec<usize> = self.merge_content.lock().map(|c| c.iter().filter(|c| old(c.1, &c.0)).map(|c| c.1).collect()).unwrap_or_default();
        if let Ok(mut m) = self.merge_made.lock() {
            m.retain(|m| !looks.contains(&m.1));
        }
        if let Ok(mut c) = self.merge_content.lock() {
            c.retain(|c| !looks.contains(&c.1));
        }
        if let Ok(mut a) = AHEAD[self.index].lock() {
            a.retain(|a| !looks.contains(&a.2));
        }
        looks.len()
    }

    /// The save was just mended of a scene's dirt: what was made with it is not given again, and what
    /// the lead wears is made again without it. Else the game copies it from them into the save again
    /// (seen 2026-12-23, at the mirror, 12 seconds after a mend).
    ///
    /// Also when "Training Shows" is turned (`turned`, `taken`: the exercise pieces): the game picks the relief when a
    /// look is made ready, so the same pieces take a look of their own. A scene's dirt stays then, and what they wear is
    /// made again only if it goes by the switch.
    fn mended(&self, taken: &[u32], turned: bool) {
        let dirty = |pieces: &[(u32, u32)]| pieces.iter().any(|p| taken.contains(&p.0));
        let (what, so) = if turned { ("fitness: Training Shows turned", "as set") } else { ("state: mend", "clean") };
        if !turned {
            if let Ok(mut s) = SCENE[self.index].lock() {
                s.clear();
            }
        }
        // At a turn, not those on the lead's own body; on Mandy the piece stays on and only what it gives changes, on anyone
        // else it comes and goes, so all are of before.
        let mandy = settings::mandy(self.index);
        let old = |pieces: &[(u32, u32)]| if turned { !self.own_body(pieces) && (dirty(pieces) || !mandy) } else { dirty(pieces) };
        // The game's own outfit left on them at a load, with nothing made here yet, is of this session (`settle`).
        let stale = self.merge_stale.load(Relaxed) && !(turned && PENDING[self.index].lock().is_ok_and(|p| p.is_some()));
        if !self.wearing() || !self.clothes_on() || stale || turned && !crate::fitness::can_show(self.index) {
            // Not given again once they can be.
            if turned {
                self.forget(|_, p| old(p));
            }
            return;
        }
        self.worn_again();
        // An event's look kept on: the last asked for may be the outfit before it (`event_instead`).
        let event = turned && self.event.lock().is_ok_and(|e| e.look().is_some_and(|l| l == self.merge_current.load(Relaxed)));
        let asked = LAST_ASKED[self.index].lock().ok().and_then(|a| *a).filter(|_| !event);
        let mut buf = Sixteen([0; 16]);
        if turned {
            // What they wear: the game's own outfit left on them (`settle` makes it ours below), or a look of ours.
            let of = asked.and_then(|b| {
                buf.0[..12].copy_from_slice(&b);
                look_pieces(buf.0.as_ptr() as u64)
            });
            let of_it = |pieces: &[(u32, u32)]| crate::fitness::of_the_switch(self.index, pieces, of.as_deref());
            let games = PENDING[self.index].lock().ok().and_then(|p| p.as_ref().map(|p| of_it(&p.0)));
            let now = self.merge_current.load(Relaxed);
            let again = games.unwrap_or_else(|| self.merge_content.lock().is_ok_and(|c| c.iter().any(|c| c.1 == now && of_it(&c.0))));
            if !again {
                let looks = self.forget(|look, p| look != now && old(p));
                say(format_args!("{what}: what {} wears needs no change ({looks} looks let go)", self.name));
                return;
            }
        }
        self.settle();
        let looks = self.forget(|_, p| old(p));
        for of in [&PENDING[self.index], &SAME_SEEN[self.index]] {
            if let Ok(mut p) = of.lock() {
                let left = p.take();
                drop(p);
                self.retire(left);
            }
        }
        let current = self.merge_current.load(Relaxed);
        if let Some(b) = asked {
            buf.0[..12].copy_from_slice(&b);
        } else if current == 0 || !mem::bytes(current, &mut buf.0[..12]) {
            say(format_args!("{what}: nothing asked for {} yet: {so} from the next outfit on", self.name));
            return;
        }
        let asked_at = buf.0.as_ptr() as u64;
        let Some(pieces) = look_pieces(asked_at) else {
            say(format_args!("{what}: what {} wears could not be read: {so} from the next outfit on", self.name));
            return;
        };
        let rebuilt = !self.own_body(&pieces);
        CLEANING.with(|c| c.set(!turned));
        REMAKING.with(|r| r.set(turned));
        let made = self.clothes_merged(asked_at, rebuilt).map(|l| l as usize);
        CLEANING.with(|c| c.set(false));
        REMAKING.with(|r| r.set(false));
        match made {
            Some(look) if look != current => {
                self.merge_current.store(look, Relaxed);
                hold_look(self.index, look);
                let_go(self.index, look, false);
                if let Ok(mut last) = SHOWN_LAST[self.index].lock() {
                    *last = None;
                }
                if let Ok(mut redo) = self.merge_redo.lock() {
                    *redo = Some((look, std::time::Instant::now() + std::time::Duration::from_millis(300), 12));
                }
                say(format_args!("{what}: what {} wears is made again ({looks} looks let go): put on as soon as its files are in", self.name));
            }
            _ => say(format_args!("{what}: what {} wears needs no change ({looks} looks let go)", self.name)),
        }
    }

    /// Version 20: the game's own outfit is left on her. `ours` (the same content, held by us: the
    /// game's ids are given to other looks later) is what she wears now, and no other look is put
    /// on again over it (seen 2026-12-14: an older one and the game's by turns).
    /// Asked for the ped shown, the same look still due stays due (`still_due`).
    fn keep_asked(&self, ours: usize) {
        self.merge_current.store(ours, Relaxed);
        let beside = with_reset(self.index, |r| r.beside);
        let kept = self.merge_redo.lock().is_ok_and(|mut redo| {
            let stays = still_due(redo.map(|r| r.0), ours, beside);
            if !stays {
                *redo = None;
            }
            stays
        });
        if kept {
            say(format_args!("  the ped shown asked for the same outfit: {} still gets it as soon as its files are in", self.name));
        }
        let_go(self.index, ours, false);
    }

    /// In the wardrobe, ours is refused while its files are not in and the pick is undone. So the
    /// game's own outfit goes on first, and `frame` puts ours over it.
    fn games_first(&self, ped: u64, appearance: u64, look: usize) -> bool {
        let open = BESIDE_LAST.lock().is_ok_and(|l| l.is_some_and(|l| l.elapsed() < BESIDE_MOST));
        if !open || ped != local_player() || IN_TICK.load(Relaxed) || with_reset(self.index, |r| r.shown) || mem::u8(appearance as usize + 8).is_none_or(|k| k & 0xf != 3) {
            return false;
        }
        let Some(filed) = mem::u32(appearance as usize + 4).filter(|f| !reset_outfit(self.index, *f)) else { return false };
        // An event's outfit kept on is not made of what is asked for.
        if !self.merge_made.lock().is_ok_and(|m| m.iter().any(|m| m.1 == look && m.0.1 == filed)) {
            return false;
        }
        let made = self.merge_content.lock().ok().and_then(|c| c.iter().find(|c| c.1 == look).map(|c| c.0.clone()));
        let (Some(made), Some(asked)) = (made, look_pieces(appearance)) else { return false };
        let base = self.merge_base.lock().map(|b| b.clone()).unwrap_or_default();
        // On him what stands for his own is told by his looks.
        if self.index != 0 && (self.has_ours(&asked) || self.his_looks().is_some_and(|l| l.stands_in(&asked, &base))) {
            return false;
        }
        // What stands for a hairstyle of their own that was reset is not theirs to show either.
        let stand = |c: u32| crate::looks::now(self.index).and_then(|l| l.stand_of(c)).filter(|_| !settings::mandy(self.index));
        let left = |c: u32| style_reset(self.index, c) || stand(c).is_some_and(|s| style_reset(self.index, s));
        let alien = |c: u32| if self.index == 0 { lucia_alt(c) } else { jasons(c) };
        games_goes_first(&asked, &made, &base, left, alien, |p| self.garments(p)) && look_loaded(appearance as usize)
    }

    /// "Body: theirs": has the game load the look's files for the character's own model, once
    /// a session.
    fn body_files(&self) {
        if self.body_asked.swap(true, Relaxed) {
            return;
        }
        ask_files(self.other_number.load(Relaxed) as u32, self.look.load(Relaxed));
        say(format_args!(
            "{} wears: body: theirs (experimental): the look's files were asked for, for {}'s own model {}",
            self.name,
            settings::character(self.index).name,
            self.other_number.load(Relaxed)
        ));
    }
    /// "Swap places" (alpha 1.3): whether peds of the character this lead plays as are to be
    /// shown as the lead. No side effects: the character is taken elsewhere. Seen working on
    /// 2026-12-06 for Vicki (chapter 2) and Mandy (chapter 1), also while Jason was played:
    /// the game built and dressed the character's ped in one of its ordinary looks, and with
    /// the lead's own default look in its place the ped showed as Lucia.
    fn played(&self) -> bool {
        let key = settings::character(self.index).key;
        settings::swap_places() && !settings::body_theirs(self.index) && key != 0 && !settings::restore() && self.other.load(Relaxed) == key && self.status.load(Relaxed) == READY && settings::own_kind(self.index)
    }

    /// "Swap places": the look to put on a ped of the character this lead plays as, in place of
    /// `appearance`: the lead's own default look. Only one of a model's ordinary looks (kind 4)
    /// is replaced, and never the lead's own look again; an outfit the game composed (kind 3)
    /// and a single piece it adds (kind 1) are left as they are.
    fn stand_in(&self, appearance: u64) -> Option<u64> {
        let own = self.own_look.load(Relaxed) as u64;
        if own == 0 || appearance < 0x1_0000 {
            return None;
        }
        if mem::u8(appearance as usize + 8)? & 0xf != 4 || mem::u32(appearance as usize + 4)? == mem::u32(own as usize + 4)? {
            return None;
        }
        Some(own)
    }

    /// "Swap places" with Lucia on the character's own model (7.6): the story's own peds of that
    /// character are to be shown as Lucia, on the model they have (the scenes ask for that one).
    fn stands_in(&self) -> bool {
        settings::swap_places() && self.body_theirs() && self.own_look.load(Relaxed) != 0 && settings::own_kind(self.index)
    }

    /// Whether a ped of the character's model asked for in `appearance` is the character as
    /// themselves: in one of the character's ordinary looks. Lucia's copies come in what she wears.
    /// Until she has clothes of her own on, the look picked may be hers.
    fn as_themselves(&self, appearance: u64) -> bool {
        if !self.stands_in() || appearance < 0x1_0000 {
            return false;
        }
        if mem::u8(appearance as usize + 8).is_none_or(|k| k & 0xf != 4) || mem::u32(appearance as usize + 4) != Some(self.filed.load(Relaxed) as u32) {
            return false;
        }
        mem::u64(appearance as usize) != mem::u64(self.look.load(Relaxed)) || self.merge_current.load(Relaxed) != 0
    }

    /// "Swap places": has the game load the lead's own look's files for the character's model,
    /// once a session.
    fn stand_in_files(&self) {
        let (number, own) = (self.other_number.load(Relaxed), self.own_look.load(Relaxed));
        if number == NO_MODEL as usize || own == 0 || self.stand_in_asked.swap(true, Relaxed) {
            return;
        }
        ask_files(number as u32, own);
        say(format_args!(
            "swap places: {}'s own look's files were asked for, for {}'s model {number}",
            self.name,
            settings::character(self.index).name
        ));
    }

    /// How many pieces of the look the lead wears `pieces` holds, and how many that look has.
    fn of_worn(&self, pieces: &[(u32, u32)]) -> (usize, usize) {
        match self.wearing_pieces.lock() {
            Ok(worn) => (worn.iter().filter(|p| pieces.contains(p)).count(), worn.len()),
            Err(_) => (0, 0),
        }
    }

    /// Reads the pieces of the look the lead now wears, for the guard, and writes them down.
    fn note_pieces(&self, look: usize) {
        let pieces = look_pieces(look as u64).unwrap_or_default();
        crate::fitness::look_read(self.index, &pieces);
        if let Ok(mut held) = self.wearing_pieces.lock() {
            *held = pieces;
        }
    }
}
/// The lead whose model record is `record`, if the game's map has that lead yet.
fn lead_of_record(record: u64) -> Option<&'static Lead> {
    LEADS.iter().find(|l| l.known() && l.record.load(Relaxed) as u64 == record)
}

static PLACES_SAID: AtomicU64 = AtomicU64::new(0);

/// "Swap places": a ped of the character a lead plays as is dressed (`ped` its address) or built
/// (`ped` 0): the appearance in `rdx` is replaced by the lead's own default look where
/// [`Lead::stand_in`] says so. Every request is written down, the first 3000 of a run.
fn swap_in(lead: &Lead, regs: &mut Regs, what: &str, ped: u64) {
    let appearance = regs.rdx;
    let stand_in = lead.stand_in(appearance);
    if stand_in.is_some() {
        lead.stand_in_files();
    }
    if PLACES_SAID.fetch_add(1, Relaxed) < 3000 {
        let who = settings::character(lead.index).name;
        if appearance < 0x1_0000 {
            say(format_args!("swap places: a ped of {who}'s model is {what} with no look given: left as it is (ped {ped:#x})"));
        } else {
            say(format_args!(
                "swap places: a ped of {who}'s model is {what} {} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x})",
                if stand_in.is_some() { format!("as {}, in {}'s own default look", lead.name, lead.name) } else { "in a look left as it is".to_string() },
                mem::u32(appearance as usize).unwrap_or(0),
                mem::u32(appearance as usize + 4).unwrap_or(0),
                mem::u32(appearance as usize + 8).unwrap_or(0),
                regs.ret.wrapping_sub(BASE.load(Relaxed) as u64)
            ));
        }
    }
    if let Some(own) = stand_in {
        regs.rdx = own;
    }
}

/// The story's peds of the character played that are shown as Lucia now.
static STAND_INS: [Mutex<Vec<u64>>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];
/// The list as held, mirrored to `anim` for its hook whenever it is released.
struct Mirrored<'a>(std::sync::MutexGuard<'a, Vec<u64>>, usize);
impl std::ops::Deref for Mirrored<'_> {
    type Target = Vec<u64>;
    fn deref(&self) -> &Vec<u64> {
        &self.0
    }
}
impl std::ops::DerefMut for Mirrored<'_> {
    fn deref_mut(&mut self) -> &mut Vec<u64> {
        &mut self.0
    }
}
impl Drop for Mirrored<'_> {
    fn drop(&mut self) {
        crate::anim::stand_ins(self.1, &self.0);
    }
}
/// One was just built so: the next copy dressed in Lucia's own look is that one.
static STAND_IN_BUILT: [Mutex<Option<std::time::Instant>>; settings::LEADS] = [const { Mutex::new(None) }; settings::LEADS];

/// A ped of the character's model (`ped`) is dressed while Lucia has that model: whether it is the
/// story's own character and has been seen to here, as Lucia in her own default look.
fn stand_in_dressed(lead: &Lead, regs: &mut Regs, copy: bool) -> bool {
    if !lead.stands_in() || regs.rdx < 0x1_0000 {
        return false;
    }
    let (ped, own) = (regs.rcx, lead.own_look.load(Relaxed) as u64);
    let Ok(all) = STAND_INS[lead.index].lock() else { return false };
    let mut all = Mirrored(all, lead.index);
    if copy {
        // A ped just built: whoever had this address before is gone.
        all.retain(|p| *p != ped);
        let built = STAND_IN_BUILT[lead.index].lock().ok().and_then(|mut b| if mem::u64(regs.rdx as usize) == mem::u64(own as usize) { b.take() } else { None });
        if built.is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(10)) {
            all.push(ped);
            wears_said(lead, "swap places: the story's own character, dressed as Lucia", regs.rdx, ped, regs.ret);
            return true;
        }
    } else if ped == lead.merge_ped.load(Relaxed) {
        all.retain(|p| *p != ped);
        return false;
    }
    if lead.as_themselves(regs.rdx) {
        lead.stand_in_files();
        if !all.contains(&ped) {
            all.push(ped);
        }
        wears_said(lead, "swap places: the story's own character, now dressed as Lucia", regs.rdx, ped, regs.ret);
        regs.rdx = own;
        return true;
    }
    let one = all.contains(&ped);
    if one {
        wears_said(lead, "swap places: the story's own character, in an outfit left as it is", regs.rdx, ped, regs.ret);
    }
    one
}

/// The looks of the character of `key`, each as its pieces. Read once; empty if one cannot be.
fn looks_of(key: u64) -> Vec<Pieces> {
    static READ: Mutex<Vec<(u64, Vec<Pieces>)>> = Mutex::new(Vec::new());
    if let Some(looks) = READ.lock().ok().and_then(|r| r.iter().find(|r| r.0 == key).map(|r| r.1.clone())) {
        return looks;
    }
    let Some(model) = lookup(key) else { return Vec::new() };
    let filed = mem::u32(model.record + RECORD_WARDROBE).unwrap_or(0);
    let (mut looks, mut first) = (Vec::new(), None);
    for i in 0..MOST_LOOKS {
        let (bytes, under) = look_of(model.number, i);
        if filed == 0 || under != filed || first == Some(bytes[..4].to_vec()) {
            break;
        }
        first.get_or_insert(bytes[..4].to_vec());
        let look = Sixteen(bytes);
        let Some(pieces) = look_pieces(look.0.as_ptr() as u64) else {
            say(format_args!("look {i} of the character {key:#x} could not be read"));
            return Vec::new();
        };
        // Its files are not in: nothing is known of it yet, and nothing is kept.
        if pieces.is_empty() {
            return Vec::new();
        }
        looks.push(pieces);
    }
    if let (Ok(mut r), false) = (READ.lock(), looks.is_empty()) {
        r.push((key, looks.clone()));
    }
    looks
}

/// Whether every one of `looks` holds `piece`: a part of the person, not of one look's clothes.
fn in_every(looks: &[Pieces], piece: u32) -> bool {
    !looks.is_empty() && looks.iter().all(|l| l.iter().any(|p| p.0 == piece))
}

/// For an outfit put together on the character of `looks`, another than the one worn now (`worn`):
/// that character's pieces that are no garments. `None`: not put together on them.
fn strangers(pieces: &[(u32, u32)], looks: &[Pieces], worn: &[(u32, u32)]) -> Option<Vec<u32>> {
    let theirs = |c: u32| {
        !zrox::is_wearable(c)
            && !worn.iter().any(|w| w.0 == c)
            && ![&LUCIA_BODY[..], &LUCIA_FACE[..], &LUCIA_SKIN[..]].iter().any(|l| l.contains(&c))
    };
    let body: Vec<u32> = looks.first()?.iter().map(|p| p.0).filter(|c| theirs(*c) && in_every(looks, *c)).collect();
    let held = body.iter().filter(|c| pieces.iter().any(|p| p.0 == **c)).count();
    if body.len() < 4 || held * 2 < body.len() {
        return None;
    }
    let mut all: Vec<u32> = looks.iter().flatten().map(|p| p.0).filter(|c| theirs(*c)).collect();
    all.sort_unstable();
    all.dedup();
    Some(all)
}

/// Of an outfit asked for as Lucia's, the pieces that are another character's body: a skin tone or
/// a body part of the game's catalogue (`body_parts`), none of Lucia's and none of the look worn
/// now. The game files with Lucia's outfit the body of whoever she was when it was saved, and once
/// another is picked that one's looks cannot be read: their skin and body went on the new character
/// as if clothes (Mia's on Mandy, 2026-12-17 21:11:33; Vicki's on Mandy, 2026-12-16 22:56; Andrea's
/// skin on Kat, 2026-12-16 02:08). Never a garment: no piece of the catalogue's clothing slots is
/// in it, so nothing she wears is taken off and the character keeps their own body. Nothing of an
/// outfit on Lucia's own body: what is in it is hers. Nor, where they show on her, the game's exercise
/// pieces: they are bodies in the catalogue, and the ones she is to keep (`fitness`).
fn someone_elses(pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> Vec<u32> {
    if lucias_body(pieces) {
        return Vec::new();
    }
    let mut out: Vec<u32> = pieces
        .iter()
        .map(|p| p.0)
        .filter(|c| !(0..settings::LEADS).any(|l| crate::fitness::on(l) && crate::fitness::is_piece(l, *c)))
        .filter(|c| body_parts::anyones(*c) && !lucias(*c) && !lucia_alt(*c) && !worn.iter().any(|w| w.0 == *c))
        .collect();
    out.dedup();
    out
}

/// Whether a piece is of Lucia's own body, face or skin.
pub fn lucias(piece: u32) -> bool {
    LUCIA_BODY.contains(&piece) || LUCIA_FACE.contains(&piece) || LUCIA_SKIN.contains(&piece)
}

/// Whether `pieces` hold one of Lucia's own body parts.
fn lucias_body(pieces: &[(u32, u32)]) -> bool {
    pieces.iter().any(|(component, _)| LUCIA_BODY.contains(component))
}

/// Whether `pieces` hold a part of Jason's own body that who is in his place, whose look is `worn`, has not
/// (12 men have one of those pieces too). A level of his exercise is no body: whoever played him brings it.
fn jasons_body(pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> bool {
    pieces.iter().any(|p| JASON_BODY.contains(&p.0) && !crate::fitness::kept(1, p.0) && !worn.iter().any(|w| w.0 == p.0))
}

/// Whether four or more of `pieces` are of Mandy's person alone (none is in any of the 279 outfits of
/// Lucia's own catalogue, checked 2026-12-19).
fn mandys_person(pieces: &[(u32, u32)]) -> bool {
    pieces.iter().filter(|p| MANDY_BODY.contains(&p.0) && !LUCIA_FACE.contains(&p.0)).count() >= 4
}

/// Whether the way back of `own_body_again` is for this outfit of a save: Mandy's person is in it, or it
/// is Mandy who is picked with the mod off, and no other character's body is in it.
fn way_back_from_mandy(pieces: &[(u32, u32)]) -> bool {
    let hers: Pieces = crate::roster::own(crate::roster::MANDY).iter().chain(&MANDY_BODY).map(|c| (*c, 0)).collect();
    let but_training: Pieces = pieces.iter().filter(|p| !crate::fitness::kept(0, p.0)).copied().collect();
    (mandys_person(pieces) || settings::mandy(0)) && someone_elses(&but_training, &hers).is_empty()
}

/// Who, of all that are offered, has their person in an outfit of a lead's (`others`). The game's exercise is
/// nobody's.
fn someones(lead: usize, pieces: &[(u32, u32)]) -> Option<&'static crate::others::Other> {
    let but_training: Pieces = pieces.iter().filter(|p| !crate::fitness::is_piece(lead, p.0)).copied().collect();
    crate::others::whose(&but_training, settings::character(lead).key)
}

fn name_of_key(key: u64) -> &'static str {
    crate::everyone::ALL.iter().find(|c| c.2 == key).map_or("someone else", |c| c.1)
}

/// As `on_her_body`, for either lead and an outfit put together on anyone (`garment`: by the game's slots): the
/// lead's person from their default look `own`, then what of the outfit is worn; if that is the character's own,
/// the lead's everyday clothes (and `true`). `None`: the lead's body is not in `own`, or too little is worn.
fn on_own_body(lead: usize, pieces: &[(u32, u32)], own: &[(u32, u32)], garment: impl Fn(u32) -> bool) -> Option<(Pieces, bool)> {
    let clothing = |c: u32| if lead == 0 { !lucias(c) && (zrox::is_wearable(c) || garment(c)) } else { garment(c) && !JASON_BODY.contains(&c) };
    let who = someones(lead, pieces).or_else(|| crate::others::ALL.iter().find(|o| o.key == settings::character(lead).key));
    // The lead's exercise stays; what who wore it has of their own in its place is no level of the lead's.
    let whose = who.map(|o| o.id);
    let level = |c: u32| crate::fitness::the_leads(lead, c, whose);
    let persons = |c: u32| !level(c) && (body_parts::anyones(c) || crate::others::a_persons(c) || crate::fitness::of_their_own(whose, c) || crate::looks::of_a_head(lead, c));
    let person: Pieces = own.iter().filter(|p| !clothing(p.0)).copied().collect();
    if !person.iter().any(|p| if lead == 0 { LUCIA_BODY.contains(&p.0) } else { JASON_BODY.contains(&p.0) }) {
        return None;
    }
    let worn: Vec<u32> = pieces.iter().map(|p| p.0).filter(|c| clothing(*c) && !persons(*c) && *c != ANKLE_MONITOR).collect();
    let daily = who.is_some_and(|o| o.attire(&worn));
    let look: Pieces = who.iter().flat_map(|o| o.person.iter().chain(o.clothes)).map(|c| (*c, 0)).collect();
    // The story's pieces in no table first, as `merge_outfit` does. A person's are not among them.
    let story = |c: u32| story_piece(c, &look) && style::part(c).is_none() && !persons(c) && (slots::garment(c) != Some(false) || level(c));
    let clothes: Pieces = match (lead, daily) {
        (0, true) => pieces.iter().filter(|p| p.0 == ANKLE_MONITOR || story(p.0)).chain(&LUCIA_DAILY).copied().collect(),
        (0, false) => pieces.iter().filter(|p| story(p.0) && !clothing(p.0)).chain(pieces.iter().filter(|p| clothing(p.0) && !persons(p.0))).copied().collect(),
        (_, true) => pieces.iter().filter(|p| level(p.0)).chain(&JASON_DAILY).copied().collect(),
        _ => pieces.iter().filter(|p| level(p.0) || clothing(p.0) && !persons(p.0)).copied().collect(),
    };
    if clothes.len() < 2 {
        return None;
    }
    Some((person.into_iter().filter(|p| !clothes.iter().any(|c| c.0 == p.0)).chain(clothes.iter().copied()).collect(), daily))
}

/// Whether an outfit is all Lucia's: her body, and not Mandy's.
fn clean(pieces: &[(u32, u32)]) -> bool {
    lucias_body(pieces) && !mandys_person(pieces)
}

/// Whether all that `pieces` hold of Lucia's body is the torso and the legs nine other women have too (Andrea and
/// Selina among them): a save made as one of them has those and no head of hers. Each outfit of Lucia's has more.
fn only_shared(pieces: &[(u32, u32)]) -> bool {
    lucias_body(pieces) && pieces.iter().all(|p| !LUCIA_BODY.contains(&p.0) || [0x6675_a3a8, 0x06be_d6f8].contains(&p.0))
}

/// What `tell_person` said last of each lead; 0 when a session starts.
static PERSON_TOLD: [AtomicU64; settings::LEADS] = [const { AtomicU64::new(0) }; settings::LEADS];

/// With the mod off, or the lead themselves again, says whose person the game has on record for a lead, when that
/// changes: a save made while it is another's shows the lead without a body once the mod is gone (issue #10). Only
/// reads.
fn tell_person(lead: &Lead) {
    let Some(pieces) = crate::states::person(LEAD_IDENTITY[lead.index]) else { return };
    let another = if lead.index == 0 && mandys_person(&pieces) { Some(crate::roster::MANDY) } else { someones(lead.index, &pieces).map(|o| o.key) };
    let own = lead.own_body(&pieces) && !(lead.index == 0 && only_shared(&pieces));
    let now = another.unwrap_or(2) ^ u64::from(own);
    if PERSON_TOLD[lead.index].swap(now, Relaxed) != now {
        if settings::restore() {
            crate::removal::person(lead.index, own && another.is_none());
        }
        say(format_args!("removal: the body the game has on record for {} ({} pieces) is {}", lead.name, pieces.len(), whose_body(lead.name, own, another.map(name_of_key))));
    }
}

fn whose_body(lead: &str, own: bool, another: Option<&str>) -> String {
    match (own, another) {
        (true, None) => format!("{lead}'s own: a save made now is clean, and the mod can be removed after it"),
        (false, Some(who)) => format!("still {who}'s: do not remove the mod yet; change {lead}'s clothes at the wardrobe"),
        (true, Some(who)) => format!("{lead}'s with {who}'s in it: do not remove the mod yet; change {lead}'s clothes at the wardrobe"),
        _ => format!("neither {lead}'s nor anyone's known"),
    }
}

/// The clothes of Mandy's own outfits (her catalogue and, the last two kinds, her first look as worn). Of
/// Lucia's 279 outfits none has more than one of them. A list, as with the mod off her looks may not be in
/// to be read.
const MANDY_CLOTHES: [u32; 29] = [
    0x00f9_06ae, 0x0578_91bc, 0x0f04_1bfd, 0x191c_995c, 0x255d_a35f, 0x2bef_8f94, 0x4c86_26cc, 0x515a_25c4,
    0x614c_ddf5, 0x61ad_21ef, 0x662d_9bf7, 0x7c6c_19e0, 0x808a_45fc, 0x8824_ce5a, 0x8871_00b9, 0x9690_a6d0,
    0x9a93_3fc0, 0x9ace_2691, 0xa285_e721, 0xa3d8_46fc, 0xaa7a_4bd8, 0xbcb9_eef9, 0xcb95_73b8, 0xd7fd_97fb,
    0xdfbf_3156, 0xe043_fc8f, 0xea10_17fb, 0xec48_7e52, 0xf7b4_7268,
];

/// Whether an outfit is Mandy's own.
fn mandys_attire(pieces: &[(u32, u32)]) -> bool {
    own_attire(pieces, &MANDY_CLOTHES.map(|c| (c, 0)))
}

/// An outfit on Lucia's own body: her person from her default look `own`, then what of the outfit is
/// worn. Mandy's own clothes give way to Lucia's everyday ones. `None`: her
/// body is not in `own`, or too little is worn in the outfit to be one.
fn on_her_body(pieces: &[(u32, u32)], own: &[(u32, u32)]) -> Option<Pieces> {
    let hers = |c: u32| LUCIA_BODY.contains(&c) || LUCIA_FACE.contains(&c) || LUCIA_SKIN.contains(&c) || zrox::is_identity(c) || slots::garment(c) != Some(true);
    let mut person: Pieces = own.iter().filter(|p| !zrox::is_wearable(p.0) && hers(p.0)).copied().collect();
    if !lucias_body(&person) {
        return None;
    }
    let look = MANDY_CLOTHES.map(|c| (c, 0));
    let clothes: Pieces = if mandys_attire(pieces) {
        everyday(pieces, &look)
    } else {
        // The story's pieces in no table first, as `merge_outfit` does.
        let story = pieces.iter().filter(|p| story_piece(p.0, &look) && style::part(p.0).is_none());
        story.chain(pieces.iter().filter(|p| zrox::is_wearable(p.0))).copied().collect()
    };
    if clothes.len() < 2 {
        return None;
    }
    picked::one_of_each(&mut person, &clothes);
    Some(person.into_iter().filter(|p| !clothes.iter().any(|c| c.0 == p.0)).chain(clothes.iter().copied()).collect())
}

/// Whether every one of `pieces` is in an outfit read this session that holds Lucia's own body:
/// a part of her own outfit (her head alone, for one), not an outfit made as someone else.
fn part_of_hers(pieces: &[(u32, u32)]) -> bool {
    let Ok(seen) = PIECES_SEEN.lock() else {
        return false;
    };
    seen.iter().any(|(_, whole)| whole.as_ref().is_some_and(|w| lucias_body(w) && pieces.iter().all(|p| w.contains(p))))
}

/// The garments among `pieces`, in order.
fn garments(pieces: &[(u32, u32)]) -> Vec<u32> {
    let mut all: Vec<u32> = pieces.iter().map(|p| p.0).filter(|c| zrox::is_wearable(*c)).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// 1.3.3: whether two lists hold the same pieces, whatever their order.
fn same_pieces(a: &[(u32, u32)], b: &[(u32, u32)]) -> bool {
    let sorted = |p: &[(u32, u32)]| {
        let mut v = p.to_vec();
        v.sort_unstable();
        v.dedup();
        v
    };
    !a.is_empty() && sorted(a) == sorted(b)
}

/// 1.3.3: why an outfit the game put together on the character's own model cannot be left on her
/// (`None`: it can). `base`: the character's person (body, head, hair) the last look of ours was
/// put together on; `alien`: Lucia's other skins. A piece of the salon's (hair, its colour, brows,
/// make-up) is never in the way, nor one the character's person holds too (some of Lucia's face
/// pieces are Mandy's as well).
fn game_look_unfit(pieces: &[(u32, u32)], base: &[(u32, u32)], alien: impl Fn(u32) -> bool) -> Option<&'static str> {
    if base.is_empty() {
        return Some("the character's body is not known yet");
    }
    if pieces.iter().any(|p| LUCIA_BODY.contains(&p.0)) {
        return Some("Lucia's body is in it");
    }
    if pieces.iter().any(|p| (lucias(p.0) || alien(p.0)) && style::part(p.0).is_none() && !base.iter().any(|b| b.0 == p.0)) {
        return Some("Lucia's face or skin is in it");
    }
    let held = base.iter().filter(|b| pieces.contains(b)).count();
    if held * 3 < base.len() * 2 {
        return Some("too little of the character's body is in it");
    }
    None
}

/// A look's pieces as text for the log: `component:wardrobe` in hex.
fn shown(pieces: &[(u32, u32)]) -> String {
    pieces.iter().map(|(c, w)| format!("{c:08x}:{w:08x}")).collect::<Vec<_>>().join(" ")
}

/// The pieces of the look at `asked` ({component, wardrobe} pairs), opened with the game's own
/// composer under its lock: a state of our own, emptied, the look added, its entry read (the
/// count at `+0x4c`, the pairs behind `+0x50`), the state emptied and given back. Kept for the
/// session by look id and filed hash, and written to the log the first time. `None`: the look
/// could not be read.
fn look_pieces(asked: u64) -> Option<Pieces> {
    let (Some(id), Some(filed)) = (mem::u32(asked as usize), mem::u32(asked as usize + 4)) else {
        return None;
    };
    if let Some(pieces) = PIECES_SEEN.lock().ok().and_then(|seen| kept(&seen, (id, filed))) {
        return pieces;
    }
    type Alloc = unsafe extern "win64" fn(*mut u32, *mut u8, u8);
    type OnState = unsafe extern "win64" fn(u32);
    type AddLook = unsafe extern "win64" fn(u32, *const u8, u8, u32) -> u8;
    type Get = unsafe extern "win64" fn(u32) -> u64;
    type Lock = unsafe extern "win64" fn(usize);
    // SAFETY: the game's routines (see playermodel.rs), with the arguments read for them.
    let (alloc, release, clear, add_look, get, lock, unlock): (Alloc, OnState, OnState, AddLook, Get, Lock, Lock) = unsafe {
        (
            std::mem::transmute(at(0x01ad_8d40)),
            std::mem::transmute(at(0x01ad_8a70)),
            std::mem::transmute(at(0x0277_50b0)),
            std::mem::transmute(at(0x0277_5560)),
            std::mem::transmute(at(0x0277_2490)),
            std::mem::transmute(at(0x0000_4b40)),
            std::mem::transmute(at(0x04d9_dab0)),
        )
    };
    let the_lock = at(0x0789_5ab8);
    let (mut state, mut reused) = (0u32, 0u8);
    let mut pieces: Option<Pieces> = None;
    // SAFETY: on the game's own thread, at a request to dress a lead; the lock is taken and
    // left as the game's composing routine does, and the state is ours until given back.
    unsafe {
        lock(the_lock);
        alloc(&mut state, &mut reused, 1);
        if state != 0 && state != u32::MAX {
            clear(state);
            add_look(state, asked as *const u8, 0, 0);
            let entry = get(state) as usize;
            if entry >= 0x1_0000 {
                if let (Some(count), Some(pairs)) = (mem::u32(entry + 0x4c).filter(|n| *n <= 128), mem::u64(entry + 0x50)) {
                    pieces = (0..count as usize)
                        .map(|i| Some((mem::u32(pairs as usize + i * 8)?, mem::u32(pairs as usize + i * 8 + 4)?)))
                        .collect();
                }
            }
            clear(state);
            release(state);
        }
        unlock(the_lock);
    }
    // Read empty before and again now: said once.
    let again = PIECES_SEEN.lock().is_ok_and(|seen| seen.iter().any(|s| s.0 == (id, filed) && s.1 == pieces));
    if !again {
        say(format_args!(
            "pieces of look id {id:#010x} filed {filed:#010x} kind {:#010x}: {}",
            mem::u32(asked as usize + 8).unwrap_or(0),
            match &pieces {
                Some(p) => format!("{} (Lucia's own body among them: {}): {}", p.len(), lucias_body(p), shown(p)),
                None => "could not be read".to_string(),
            }
        ));
    }
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        seen.retain(|s| s.0 != (id, filed));
        if seen.len() < 4096 {
            seen.push(((id, filed), pieces.clone()));
        }
    }
    pieces
}

/// What was read of a look before, if it holds anything. A character's look reads as empty while
/// their model is not loaded: kept, it left Mandy with no body when she was picked again (Vicki,
/// Mandy, Vicki, Mandy in one run, 2026-12-15 23:53: her own clothes, put on again without end).
/// Nor is one that could not be read (1.3.5): until a load, that outfit would give her the look picked.
fn kept(seen: &[((u32, u32), Option<Pieces>)], look: (u32, u32)) -> Option<Option<Pieces>> {
    seen.iter().find(|s| s.0 == look).map(|s| s.1.clone()).filter(|p| p.as_ref().is_some_and(|p| !p.is_empty()))
}

/// How many of the composer's 192 states nobody has (the two marks its `alloc` looks at, read
/// 2026-12-15). Called under the composer's lock.
fn free_states() -> usize {
    let first = at(0x078a_3552);
    let all = mem::u32(at(0x078a_34d4)).unwrap_or(0).min(192) as usize;
    (0..all).filter(|i| mem::u8(first + i * 0x80) == Some(0) && mem::u8(first + i * 0x80 + 4) == Some(0)).count()
}

/// The game's composer, as the base skin calls it (addresses read on 2026-12-02 and 03; the
/// test builds 0.5.3 to 0.5.6 made looks with it): a state is given (`alloc`) and given back
/// (`release`), emptied (`clear`), has one piece added (`add`); its entry (`entry_of`: the
/// look's 12 bytes at `+0`, the count of pieces at `+0x4c`, the pairs behind `+0x50`) is
/// recomputed (`recompute`) and made into a look (`make`). All under the game's lock for it.
struct Composer {
    alloc: unsafe extern "win64" fn(*mut u32, *mut u8, u8),
    release: unsafe extern "win64" fn(u32),
    clear: unsafe extern "win64" fn(u32),
    add: unsafe extern "win64" fn(*const u32, u32, u8, u8) -> u8,
    entry_of: unsafe extern "win64" fn(u32) -> u64,
    recompute: unsafe extern "win64" fn(u64),
    make: unsafe extern "win64" fn(*mut u8, u64, u8, *const u8, *const u8, *const u8),
    lock: unsafe extern "win64" fn(usize),
    unlock: unsafe extern "win64" fn(usize),
    the_lock: usize,
}

fn composer() -> Composer {
    // SAFETY: the game's routines named above, each with the signature read for it.
    unsafe {
        Composer {
            alloc: std::mem::transmute(at(0x01ad_8d40)),
            release: std::mem::transmute(at(0x01ad_8a70)),
            clear: std::mem::transmute(at(0x0277_50b0)),
            add: std::mem::transmute(at(0x01d8_e120)),
            entry_of: std::mem::transmute(at(0x0277_2490)),
            recompute: std::mem::transmute(at(0x0277_43b0)),
            make: std::mem::transmute(at(0x007a_0e80)),
            lock: std::mem::transmute(at(0x0000_4b40)),
            unlock: std::mem::transmute(at(0x04d9_dab0)),
            the_lock: at(0x0789_5ab8),
        }
    }
}

#[repr(C, align(16))]
struct Sixteen([u8; 16]);

fn wears_said(lead: &Lead, what: &str, appearance: u64, ped: u64, asker: u64) {
    let n = WEARS_SAID.fetch_add(1, Relaxed);
    if n >= 20_000 {
        return;
    }
    say(format_args!(
        "{} wears: {what} (look id {:#010x} filed {:#010x} kind {:#010x}; ped {ped:#x}; asked from game+{:#x}; time {})",
        lead.name,
        mem::u32(appearance as usize).unwrap_or(0),
        mem::u32(appearance as usize + 4).unwrap_or(0),
        mem::u32(appearance as usize + 8).unwrap_or(0),
        asker.wrapping_sub(BASE.load(Relaxed) as u64),
        n + 1
    ));
}

/// The characters the leads wear are taken, and their looks' files asked for, at the first
/// request to dress or build ANY ped, not only one of a lead's own model. The built-in mod and
/// alpha 4.0 did so (their `wears_ready` ran before the ped was looked at); 0.5.0 to alpha 1.0
/// took a character when the lead's own ped was first built, and the game then put the save's
/// outfit together half a second later from a look not loaded yet: 13, then 20 of Vicki's 35
/// pieces, no body, the wardrobe's things lost (own tests of 2026-12-05: the same save gave 37
/// pieces under the built-in mod and alpha 4.0, 22 under alpha 1.0).
fn ready_early() {
    if settings::restore() {
        return;
    }
    for lead in &LEADS {
        let key = settings::character(lead.index).key;
        // Only once both models are in the game's map: `take` gives a character up for good
        // when it is not found.
        if key != 0 && lead.other.load(Relaxed) != key && lead.known() && lookup(key).is_some() {
            let _ = lead.wearing();
        }
    }
}

/// Version 21 (2026-12-14, the user's idea): the mod's outfit is made and its files asked for as soon
/// as the game has its own ready (some four seconds before a scene shows it), not when it is
/// to be put on. The game refuses an outfit whose files are not in: the one before stayed on.
///
/// The game's own routines for any appearance, an outfit put together of pieces too (its
/// collections call it on theirs when made): not the model loader, which a composed look hung.
const HOLD_LOOK: usize = 0x007a_0e80;
const LET_GO_LOOK: usize = 0x00c3_c670;
const LOOK_LOADED: usize = 0x019e_4dd0;
const COLLECTION_OF: usize = 0x0277_2490;
/// A scene outfit being made ready, `rcx` the event: called until it is.
const SCENE_READY: usize = 0x04c3_8590;
const SCENE_READY_PROLOGUE: [u8; 5] = [0x41, 0x57, 0x41, 0x56, 0x56];

/// The collections scene events have asked for, to be looked at on the game's next frames.
static SCENE_ASKED: [Mutex<Vec<(u32, std::time::Instant)>>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];
/// The looks made ahead: (the content hash of the game's outfit, the worn look, ours).
static AHEAD: [Mutex<Vec<(u32, u64, usize)>>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];
/// The looks whose files we asked for and have not let go.
static HELD: [Mutex<Vec<usize>>; settings::LEADS] = [const { Mutex::new(Vec::new()) }; settings::LEADS];

fn look_loaded(look: usize) -> bool {
    // SAFETY: the game's own check, on a look of ours that lasts for the session.
    let of: unsafe extern "win64" fn(*const u8) -> u8 = unsafe { std::mem::transmute(at(LOOK_LOADED)) };
    unsafe { of(look as *const u8) != 0 }
}

fn hold_look(lead: usize, look: usize) {
    let Ok(mut held) = HELD[lead].lock() else { return };
    if held.contains(&look) {
        return;
    }
    held.push(look);
    drop(held);
    let (mut out, none) = (Sixteen([0; 16]), Sixteen([0; 16]));
    let calls = [[0u8; 32]; 2];
    // SAFETY: the arguments a scene event gives it (0x4c391db): no one to be told when done.
    let of: unsafe extern "win64" fn(*mut u8, *const u8, u8, *const u8, *const u8, *const u8) = unsafe { std::mem::transmute(at(HOLD_LOOK)) };
    unsafe { of(out.0.as_mut_ptr(), look as *const u8, 0x1d, none.0.as_ptr(), calls[0].as_ptr(), calls[1].as_ptr()) };
}

/// Lets go of every look held but `worn` and, unless `all`, the ones made ahead.
fn let_go(lead: usize, worn: usize, all: bool) {
    let ahead: Vec<usize> = if all { Vec::new() } else { AHEAD[lead].lock().map(|a| a.iter().map(|x| x.2).collect()).unwrap_or_default() };
    let gone: Vec<usize> = {
        let Ok(mut held) = HELD[lead].lock() else { return };
        let (stay, gone) = held.iter().partition(|l| stays_held(**l, worn, ON_LEAD[lead].load(Relaxed), &ahead));
        *held = stay;
        gone
    };
    for look in gone {
        // SAFETY: the routine that undoes `HOLD_LOOK`, once for each look held.
        let of: unsafe extern "win64" fn(*const u8) = unsafe { std::mem::transmute(at(LET_GO_LOOK)) };
        unsafe { of(look as *const u8) };
    }
}

unsafe extern "win64" fn scene_ready(regs: *mut Regs) {
    let regs = unsafe { &*regs };
    let event = regs.rcx as usize;
    if event < 0x1_0000 || !LEADS.iter().any(Lead::makes_ahead) {
        return;
    }
    // By collection, and asked for.
    if mem::u8(event + 0x98) != Some(1) || mem::u8(event + 0x99) != Some(1) {
        return;
    }
    let Some(handle) = mem::u32(event + 0x9c).filter(|h| h & 0xffff != 0xffff) else { return };
    let Some(actor) = mem::u64(event + 0x70).filter(|a| *a != 0).and_then(|a| mem::u32(a as usize + 0x110)) else { return };
    // SAFETY: the game's own lookup, with the argument its scene event gives it a moment later.
    let of: unsafe extern "win64" fn(u32) -> u64 = unsafe { std::mem::transmute(at(SCENE_ENTITY)) };
    let ped = unsafe { of(actor) };
    if ped == 0 {
        return;
    }
    let model = mem::u64(ped as usize + 0x20);
    let of_lead = |l: &&Lead| l.makes_ahead() && model == Some(if l.body_theirs() { &l.other_record } else { &l.record }.load(Relaxed) as u64);
    let Some(lead) = LEADS.iter().find(of_lead) else { return };
    if let Ok(mut asked) = SCENE_ASKED[lead.index].lock() {
        if !asked.iter().any(|a| a.0 == handle) && asked.len() < 16 {
            asked.push((handle, std::time::Instant::now()));
        }
    }
}

/// On the game's every frame: one outfit of those scenes have asked for, once the game has it.
fn make_ahead(lead: &Lead) {
    if !lead.makes_ahead() || lead.merge_stale.load(Relaxed) {
        return;
    }
    let ready = {
        let Ok(mut asked) = SCENE_ASKED[lead.index].lock() else { return };
        asked.retain(|a| a.1.elapsed() < std::time::Duration::from_secs(20));
        // SAFETY: the game's lookup of a collection by its handle, as its scene event calls it.
        let of: unsafe extern "win64" fn(u32) -> u64 = unsafe { std::mem::transmute(at(COLLECTION_OF)) };
        let found = asked.iter().enumerate().find_map(|(i, a)| {
            let c = unsafe { of(a.0) } as usize;
            (c != 0 && mem::u8(c + 0x7c) == Some(1) && mem::u8(c + 0x7d) == Some(1)).then_some((i, c))
        });
        let Some((i, c)) = found else { return };
        asked.remove(i);
        c
    };
    let mut look = Sixteen([0; 16]);
    if !mem::bytes(ready, &mut look.0[..12]) {
        return;
    }
    let filed = u32::from_le_bytes([look.0[4], look.0[5], look.0[6], look.0[7]]);
    let worn = mem::u64(lead.look.load(Relaxed)).unwrap_or(0);
    let asked = look.0.as_ptr() as u64;
    let ruled = lead.ruled(asked);
    if filed == 0 || lead.same_content(filed, ruled).is_some() || AHEAD[lead.index].lock().is_ok_and(|a| a.iter().any(|x| x.0 == filed && x.1 == worn && lead.state_fresh(x.2, ruled))) {
        return;
    }
    // Made before in this session (a scene's outfit again): only its files are asked for. (Under the key
    // `clothes_merged` keeps it by: not one made before a reset, trial 10.)
    let key = lead.merge_worn(worn);
    let before = lead.merge_made.lock().ok().and_then(|m| m.iter().find(|x| x.0.1 == filed && (x.0.2 == worn || x.0.2 == key)).map(|x| x.1));
    let before = before.filter(|l| lead.state_fresh(*l, ruled));
    if let Some(made) = before {
        if let Ok(mut a) = AHEAD[lead.index].lock() {
            a.push((filed, worn, made));
        }
        hold_look(lead.index, made);
        say(format_args!("ahead: {}'s scene outfit filed {filed:#010x}: ours made before, its files asked for", lead.name));
        return;
    }
    let Some(pieces) = look_pieces(asked) else { return };
    MAKING_AHEAD.with(|m| m.set(true));
    let made = lead.clothes_merged(asked, !lead.own_body(&pieces));
    MAKING_AHEAD.with(|m| m.set(false));
    let Some(made) = made else { return };
    let made = made as usize;
    // Not worn yet: kept apart, so that a copy of her for a scene does not take it for what she wears.
    // (On Lucia's own model a copy is always built in what she wears, and the look may be in use.)
    if lead.body_theirs() {
        if let Ok(mut m) = lead.merge_made.lock() {
            m.retain(|x| x.1 != made);
        }
    }
    let same = mem::u32(made + 4) == Some(filed);
    if let Ok(mut a) = AHEAD[lead.index].lock() {
        a.push((filed, worn, made));
        if a.len() > 12 {
            a.remove(0);
        }
    }
    if !same {
        hold_look(lead.index, made);
    }
    say(format_args!("ahead: {}'s scene outfit filed {filed:#010x}: {}", lead.name, if same { "the game's own serves as it is" } else { "ours made, its files asked for" }));
}

/// Version 19 (2026-12-14): a cutscene makes ready an actor's outfit as "outfit K of the model the
/// actor has now". With the character's own model on Lucia that outfit does not exist, the event
/// fails while it is made ready and is switched off (the formal, the sleep and other outfits of
/// the story never came). In the event's own calls only, the model's number is Lucia's where the
/// outfit is not one of the character's own looks (the character as herself in a scene is left).
const SCENE_LOOK_SITES: [(usize, hook::Before, &str); 2] =
    [(0x04c3_8ce4, scene_look_model, "scene outfit's look"), (0x04c3_916d, scene_look_model, "scene outfit's look, direct")];
const SCENE_LOOK_OF: usize = 0x0075_e940;
const SCENE_PARTS_SITES: [(usize, hook::Before, &str); 2] =
    [(0x04c3_8c1f, scene_parts_model, "scene outfit's parts"), (0x04c3_8d38, scene_parts_model, "scene outfit's parts, first")];
const SCENE_PARTS_OF: usize = 0x027a_56a0;

/// `look_of_model(out, model number, outfit)`.
unsafe extern "win64" fn scene_look_model(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if let Some(number) = scene_model(regs.rdx as u32, regs.r8 as u32) {
        regs.rdx = u64::from(number);
    }
}

/// `parts(collection, list, outfit, model number)`.
unsafe extern "win64" fn scene_parts_model(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if let Some(number) = scene_model(regs.r9 as u32, regs.r8 as u32) {
        regs.r9 = u64::from(number);
    }
}

/// Lucia's model number in the place of `model`, the character's own, for a scene's `outfit`.
fn scene_model(model: u32, outfit: u32) -> Option<u32> {
    if outfit == 0 {
        return None;
    }
    let lead = LEADS.iter().find(|l| l.clothes_on() && l.known() && l.body_theirs() && model & NO_MODEL == l.other_number.load(Relaxed) as u32)?;
    let number = lead.other_number.load(Relaxed) as u32;
    let hers = (0..lead.looks.load(Relaxed)).any(|i| {
        let look = look_of(number, i).0;
        u32::from_le_bytes([look[0], look[1], look[2], look[3]]) == outfit
    });
    static SAID: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    if SAID.lock().is_ok_and(|mut s| !s.contains(&outfit) && s.len() < 1024 && { s.push(outfit); true }) {
        say(format_args!("scene outfit {outfit:#010x} made ready for {}: {}", lead.name, if hers { "the character's own, left" } else { "asked of the lead's own model" }));
    }
    (!hers).then(|| (model & !NO_MODEL) | (lead.number.load(Relaxed) as u32 & NO_MODEL))
}

/// The entity of a scene actor's handle, as the event itself asks for it.
const SCENE_ENTITY: usize = 0x04ea_e890;

unsafe extern "win64" fn outfit_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    if regs.rcx < 0x1_0000 {
        return;
    }
    ready_early();
    let record = mem::u64(regs.rcx as usize + 0x20);
    let Some(lead) = record.and_then(lead_of_record) else {
        // "Body: theirs": a ped of the character's own model, which the lead is built from.
        if let Some(lead) = record.and_then(|r| LEADS.iter().find(|l| l.body_theirs() && r != 0 && l.other_record.load(Relaxed) as u64 == r)) {
            // Version 16: a copy for a scene (dressed from its building) wears what she wears
            // now. The game makes it from what she wore a moment before (seen 2026-12-14: the
            // everyday clothes, 0.15 s after the work clothes were put on her), and the copy's
            // look must not become the one she wears, nor be the one put on again.
            let copy = regs.ret as usize == at(COPY_DRESSED);
            if stand_in_dressed(lead, regs, copy) {
                return;
            }
            let _shown = Shown::of(lead.index, regs.rcx, copy);
            note_reset(lead, regs.rdx, copy);
            if copy {
                if let Some(now) = lead.theirs_now(regs.rdx) {
                    let other = mem::u32(now as usize + 4) != mem::u32(regs.rdx as usize + 4);
                    let (look, files) = lead.copy_wears(if other { now } else { regs.rdx });
                    let what = if other { "dressed in what they wear now" } else { "which has what they wear now" };
                    wears_said(lead, &format!("body: theirs: a copy for a scene, {what}; {files}"), regs.rdx, regs.rcx, regs.ret);
                    regs.rdx = look;
                    return;
                }
            }
            let asked = !copy && !IN_TICK.load(Relaxed);
            let looked_at = with_reset(lead.index, |r| r.beside);
            if looked_at {
                LOOKED_AT[lead.index].store(true, Relaxed);
            }
            // Version 15: an outfit of Lucia's on the character's own model: her clothes on it.
            match lead.theirs_clothes(regs.rdx, copy) {
                Some(Some(look)) if copy => {
                    hold_look(lead.index, look as usize);
                    let (look, files) = lead.copy_wears(look);
                    wears_said(lead, &format!("body: theirs: a copy for a scene, in the scene's own outfit; {files}"), regs.rdx, regs.rcx, regs.ret);
                    regs.rdx = look;
                    return;
                }
                Some(Some(look)) => {
                    lead.merge_current.store(look as usize, Relaxed);
                    if !looked_at {
                        lead.merge_ped.store(regs.rcx, Relaxed);
                    }
                    if asked && !looked_at {
                        LOOKED_AT[lead.index].store(false, Relaxed);
                        ON_LEAD[lead.index].store(look as usize, Relaxed);
                    }
                    hold_look(lead.index, look as usize);
                    let_go(lead.index, look as usize, false);
                    // With its files in it is taken now; else as soon as they are (`tick`).
                    // Once more in either case, in the next frame that has them.
                    let loaded = look_loaded(look as usize);
                    if let Ok(mut last) = SHOWN_LAST[lead.index].lock() {
                        *last = for_the_shown(lead.index).then(|| (look as usize, regs.rcx, std::time::Instant::now()));
                    }
                    if let Ok(mut redo) = lead.merge_redo.lock() {
                        *redo = Some((look as usize, std::time::Instant::now() + std::time::Duration::from_millis(300), 12));
                    }
                    // A refused look makes the pick be lost (`games_first`). Best is the same outfit from the ped
                    // shown, if already in.
                    if let Some(alike) = (!loaded).then(|| shown_alike(lead.index, regs.rcx, look as usize)).flatten() {
                        wears_said(lead, "body: theirs: dressed in the same outfit the ped shown has on, its files in; ours once its own are", regs.rdx, regs.rcx, regs.ret);
                        regs.rdx = alike;
                        return;
                    }
                    if !loaded && lead.games_first(regs.rcx, regs.rdx, look as usize) {
                        wears_said(lead, "body: theirs: the game's own outfit goes on first, ours over it once its files are in", regs.rdx, regs.rcx, regs.ret);
                        return;
                    }
                    wears_said(lead, if loaded { "body: theirs: dressed in the lead's clothes on the character's own model, files in" } else { "body: theirs: dressed in the lead's clothes on the character's own model, files not in yet" }, regs.rdx, regs.rcx, regs.ret);
                    regs.rdx = look;
                    return;
                }
                Some(None) => {
                    // Ours with the very content asked for is what is worn (`keep_asked`); any other is of before.
                    let ours = lead.merge_current.load(Relaxed);
                    if asked && !looked_at {
                        LOOKED_AT[lead.index].store(false, Relaxed);
                        if ours != 0 && mem::u32(ours + 4) == mem::u32(regs.rdx as usize + 4) {
                            ON_LEAD[lead.index].store(ours, Relaxed);
                        }
                    }
                    if asked && looked_at {
                        let mut b = [0u8; 12];
                        if let (true, Ok(mut left)) = (mem::bytes(regs.rdx as usize, &mut b), SHOWN_LEFT.lock()) {
                            *left = Some(b);
                        }
                    }
                    wears_said(lead, "body: theirs: left as it is", regs.rdx, regs.rcx, regs.ret);
                    return;
                }
                None => {}
            }
            if let Some(look) = lead.body_worn(regs.rdx) {
                lead.body_files();
                wears_said(lead, "body: theirs: dressed in the look picked", regs.rdx, regs.rcx, regs.ret);
                regs.rdx = look;
            }
            return;
        }
        // "Swap places": a ped of the character a lead plays as.
        if let Some(lead) = record.and_then(|r| LEADS.iter().find(|l| l.played() && r != 0 && l.other_record.load(Relaxed) as u64 == r)) {
            let ped = regs.rcx;
            swap_in(lead, regs, "dressed", ped);
        }
        return;
    };
    let wearing = lead.wearing();
    let copy = regs.ret as usize == at(COPY_DRESSED);
    let _shown = Shown::of(lead.index, regs.rcx, copy);
    note_reset(lead, regs.rdx, copy);
    match lead.worn(regs.rdx) {
        // 1.3.5: the mod off, her clothes on her own body.
        Some(look) if !wearing && lead.is_way_back(look as usize) => {
            // Only her default look's files are asked for by its number: asked for a look made here, the
            // game never ended loading.
            lead.files_this_session(lead.own_look.load(Relaxed) as u64);
            hold_look(lead.index, look as usize);
            // What is put on again is the player's own outfit, not that of a copy or of the ped shown.
            // While Jason is played, hers is the ped beside him: not put on again, the game refused it, read
            // her default clothes off her and took them for hers (seen 2026-12-19 21:29 and 21:40).
            if !copy && (regs.rcx == local_player() || lead.away()) && !IN_TICK.load(Relaxed) {
                lead.merge_current.store(look as usize, Relaxed);
                lead.merge_ped.store(regs.rcx, Relaxed);
                let_go(lead.index, look as usize, false);
                if let Ok(mut redo) = lead.merge_redo.lock() {
                    *redo = Some((look as usize, std::time::Instant::now() + std::time::Duration::from_millis(300), 12));
                }
            }
            wears_said(lead, "dressed in her clothes on her own body", regs.rdx, regs.rcx, regs.ret);
            regs.rdx = look;
        }
        Some(look) => {
            lead.files_this_session(look);
            if lead.merge_made.lock().is_ok_and(|m| m.iter().any(|l| l.1 as u64 == look)) {
                // The very pieces asked for (the wardrobe's and the salon's are, put together on
                // her body by the game): its own is left on, its files are the first in.
                if mem::u32(look as usize + 4) == mem::u32(regs.rdx as usize + 4) {
                    lead.merge_ped.store(regs.rcx, Relaxed);
                    lead.keep_asked(look as usize);
                    wears_said(lead, "left as it is, the game's own is what we would make", regs.rdx, regs.rcx, regs.ret);
                    return;
                }
                lead.merge_current.store(look as usize, Relaxed);
                lead.merge_ped.store(regs.rcx, Relaxed);
                let was_ahead = AHEAD[lead.index].lock().is_ok_and(|mut a| {
                    let n = a.len();
                    a.retain(|x| x.2 != look as usize);
                    a.len() != n
                });
                hold_look(lead.index, look as usize);
                let_go(lead.index, look as usize, false);
                say(format_args!("{} wears: that look was {}, its files are {}", lead.name, if was_ahead { "made ahead" } else { "made now" }, if look_loaded(look as usize) { "in" } else { "not in yet" }));
                if let Ok(mut last) = SHOWN_LAST[lead.index].lock() {
                    *last = for_the_shown(lead.index).then(|| (look as usize, regs.rcx, std::time::Instant::now()));
                }
                if let Ok(mut redo) = lead.merge_redo.lock() {
                    *redo = Some((look as usize, std::time::Instant::now() + std::time::Duration::from_millis(300), 12));
                }
            }
            wears_said(lead, if wearing { "dressed in the other look" } else { "dressed in their own default look" }, regs.rdx, regs.rcx, regs.ret);
            regs.rdx = look;
        }
        None if wearing => wears_said(lead, "dressed in a look left as it is", regs.rdx, regs.rcx, regs.ret),
        // An outfit of hers that is whole: the one before is not put on over it.
        None => {
            let composed = mem::u8(regs.rdx as usize + 8).is_some_and(|k| k & 0xf == 3);
            if composed && !copy && (regs.rcx == local_player() || regs.rcx == lead.merge_ped.load(Relaxed)) && !IN_TICK.load(Relaxed) && lead.is_way_back(lead.merge_current.load(Relaxed)) && !lead.still_waits(regs.rdx) {
                lead.way_back_over();
            }
        }
    }
}

/// Before the dress call in the game's wrapper: a repeat of the last replaced request for the
/// same ped within a second is answered "done" (`rax` = 1) and left out.
unsafe extern "win64" fn dress_called(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    regs.rax = 0;
    if regs.rcx < 0x1_0000 {
        return;
    }
    let Some(lead) = mem::u64(regs.rcx as usize + 0x20).and_then(lead_of_record) else {
        return;
    };
    let _shown = Shown::of(lead.index, regs.rcx, false);
    if lead.worn(regs.rdx).is_none() {
        return;
    }
    let mut look = [0u8; 12];
    if !mem::bytes(regs.rdx as usize, &mut look) {
        return;
    }
    let asked = (regs.rcx, look, regs.r8 as u8, regs.r9 as u32);
    let now = std::time::Instant::now();
    let Ok(mut last) = WEARS_LAST.lock() else {
        return;
    };
    // Never an outfit the game put together itself (kind 3: the wardrobe's, a shop's, a
    // save's). The filter was made for a look of kind 1 asked for 14 times a second without
    // end (after a grenade, 2026-12-02). Answered "done" without the call, the game waits for
    // an outfit that never comes: on 2026-12-05 one such answer in the wardrobe (as Mandy,
    // 22:36:22) was followed by a load that never finished, and the same answer given on
    // purpose in 0.5.6 left the quick menu dead.
    let composed = look[8] & 0xf == 3;
    if let Some((before, when)) = last.as_ref() {
        if !composed && *before == asked && now.duration_since(*when) < WEARS_RUN {
            regs.rax = 1;
            let n = WEARS_SKIPPED.fetch_add(1, Relaxed) + 1;
            if n == 1 || n % 1000 == 0 {
                say(format_args!("{} wears: a repeat of the last request for the same ped was left out ({n} so far)", lead.name));
            }
        }
    }
    *last = Some((asked, now));
}

/// From Protagonist Swap alpha 2.1 and 2.2 (Sweet-Victory). A lead built from a character's own
/// model had no voice, no punches and a red health bar, because the game reads who a ped is from
/// its model's record. So the words of the lead's record that say it are written into the
/// character's record while the lead is built from that model, and the character's own go back
/// when the lead is built otherwise.
/// `+0x174` is who this is (also the key the lead's outfits are filed under), `+0x25c` the
/// fighting style, `+0x1c0` the health bar; the others load safely with them.
const RECORD_IDENTITY: usize = 0x174;
/// The movement group (and voice) of a ped whose card and personality name none (game+0x4f8c44). Lent.
const RECORD_GROUP: usize = 0x1fc;
/// The model's 64-bit key in its record.
const RECORD_KEY: usize = 0x60;
/// 0x244 is the group a ped starts in, friend or foe to the others (read in the game 2026-12-16: Petra's
/// is the guards').
/// The last five came with dodging, which failed with any model but hers (tried by ini as Petra and as
/// Mandy, 2026-12-16): `+0x110`, `+0x114` and `+0x118` name her own set, `lucia`; `+0x11c` is
/// `defaultplayer` with the leads and `default` with everyone else; `+0x10c` is not known. Which of
/// them it takes was not looked for: all five together are what was seen to work.
const RECORD_LENT: [usize; 26] = [
    RECORD_IDENTITY, 0x25c, 0x170, 0x17c, RECORD_GROUP, 0x218, 0x228, 0x240, 0x244, 0x19c, 0x1c0, 0x1cc, 0x1d4, 0x1d8, 0x204, 0x208, 0x234, 0x268, 0x26c,
    0x288, 0x294, 0x10c, 0x110, 0x114, 0x118, 0x11c,
];
/// The identity each lead's own record must hold: checked before anything is written.
const LEAD_IDENTITY: [u32; 2] = [0xd058_819f, 0x072b_3ff4];
/// Per lead: the character's record and its own words (offset, word).
type Lent = Option<(usize, Vec<(usize, u32)>)>;
static LENT: Mutex<[Lent; 2]> = Mutex::new([None, None]);

/// The lead is about to be built from the character's own model.
fn body_lend(lead: &Lead) {
    let (own, other) = (lead.record.load(Relaxed), lead.other_record.load(Relaxed));
    if own < 0x1_0000 || other < 0x1_0000 || own == other {
        return;
    }
    let Ok(mut lent) = LENT.lock() else { return };
    if lent[1 - lead.index].as_ref().is_some_and(|l| l.0 == other) {
        return;
    }
    let skip = |off: &usize| lead.index == 0 && *off != RECORD_IDENTITY && settings::lucia_skip(*off);
    let offs: Vec<usize> = RECORD_LENT.into_iter().filter(|off| !skip(off)).chain(settings::lucia_more().filter(|off| lead.index == 0 && !RECORD_LENT.contains(off))).collect();
    // With the characters' own gestures wanted, that word stays theirs (still noted as lent).
    let own_gestures = crate::anim::gestures_own();
    // Version 5: every copy for a scene comes here too. What is lent already stays, where it
    // went back and was lent again under the game's other threads.
    if lent[lead.index].as_ref().is_some_and(|(record, words)| {
        *record == other && words.iter().map(|w| w.0).eq(offs.iter().copied()) && offs.iter().all(|off| own_gestures && *off == GESTURES || mem::u32(other + off) == mem::u32(own + off))
    }) {
        return;
    }
    // What this lead lent before goes back first (a load right after a load).
    if let Some((record, words)) = lent[lead.index].take() {
        for (off, word) in words {
            mem::write_u32(record + off, word);
        }
    }
    let identity = mem::u32(own + RECORD_IDENTITY);
    if identity != Some(LEAD_IDENTITY[lead.index]) {
        say(format_args!("{}: body: theirs: nothing lent: the lead's record holds {identity:08x?} (another game build?)", lead.name));
        return;
    }
    let mut kept = Vec::new();
    for off in offs.iter().copied() {
        let (Some(mine), Some(theirs)) = (mem::u32(own + off), mem::u32(other + off)) else { continue };
        if mem::write_u32(other + off, mine) {
            kept.push((off, theirs));
        }
    }
    let gestures = kept.iter().find(|w| own_gestures && w.0 == GESTURES && crate::donors::GESTURES.contains(&w.1));
    if let Some((_, theirs)) = gestures {
        mem::write_u32(other + GESTURES, *theirs);
    }
    say(format_args!(
        "{}: body: theirs: voice, fighting and health: {} of {} words lent to the character's record{}{}",
        lead.name,
        kept.len(),
        offs.len(),
        if offs.len() < RECORD_LENT.len() { format!(" (not lent, for a trial: {})", RECORD_LENT.iter().filter(|o| !offs.contains(o)).map(|o| format!("{o:x}")).collect::<Vec<_>>().join(" ")) } else { String::new() },
        if gestures.is_some() { " (the gestures' word left the character's own)" } else { "" }
    ));
    lent[lead.index] = Some((other, kept));
}

/// The record's gestures word, lent with the rest.
const GESTURES: usize = 0x110;

/// Puts the character's gestures word (`own`, and only one that is a set of the game's) or the lead's in the
/// record of a lead's character. Returns before and after if changed.
pub(crate) fn gestures_own(index: usize, own: bool) -> Option<(u32, u32)> {
    let lent = LENT.lock().ok()?;
    let (record, words) = lent[index].as_ref()?;
    let theirs = words.iter().find(|w| w.0 == GESTURES)?.1;
    let leads = mem::u32(LEADS[index].record.load(Relaxed) + GESTURES)?;
    let want = if own && crate::donors::GESTURES.contains(&theirs) { theirs } else { leads };
    let now = mem::u32(record + GESTURES)?;
    (now != want && mem::write_u32(record + GESTURES, want)).then_some((now, want))
}

/// Version 5 (`known`): the game is to take the character's model for Lucia's, or no longer.
fn body_known(lead: &Lead, on: bool) {
    let base = BASE.load(Relaxed);
    // The key as the game compares it: the one in the records themselves.
    let of = |record: usize| mem::u64(record + RECORD_KEY).unwrap_or(0);
    let (own, key) = (of(lead.record.load(Relaxed)), of(lead.other_record.load(Relaxed)));
    let lend = on && settings::lucia_known();
    if lend && (own != settings::LEAD_KEYS[lead.index] || key == 0) {
        say(format_args!("{}: body: theirs: the models' keys are not where they are looked for ({own:#x}, {key:#x}): nothing changed", lead.name));
        return;
    }
    let done = if lend { known::lend(base, lead.index, key) } else { known::give_back(base, lead.index) };
    match done {
        Ok(0) => {}
        Ok(n) if on => say(format_args!("{}: body: theirs: the game takes the character's model for the lead's now ({n} places of its code)", lead.name)),
        Ok(n) => say(format_args!("{}: the game knows the lead by their own model again ({n} places)", lead.name)),
        Err(e) => say(format_args!("{}: body: theirs: the game does not take the character's model for the lead's: {e}", lead.name)),
    }
}

/// Puts the character's own words back into its record.
fn body_give_back(lead: &Lead) {
    body_known(lead, false);
    let Ok(mut lent) = LENT.lock() else { return };
    if let Some((record, words)) = lent[lead.index].take() {
        let done = words.iter().filter(|(off, word)| mem::write_u32(record + off, *word)).count();
        say(format_args!("{}: body: theirs: {done} of {} words are the character's own again", lead.name, words.len()));
    }
}

/// What a lead built from the character's own model is given, for the log too: what they wear now (`current`), or else the
/// look picked and why.
fn built_in(clothes: bool, current: u64, stale: bool) -> &'static str {
    match (clothes, current) {
        (false, _) => "in the look picked: the lead's clothes do not go on them",
        (_, 0) => "in the look picked: nothing worn yet since the load",
        _ if stale => "in the look picked: what is worn is of the session before",
        _ => BUILT_IN_WORN,
    }
}
const BUILT_IN_WORN: &str = "in what they wear now";

/// Entry of the routine that builds a ped dressed: `ecx` the model number, `rdx` the appearance.
unsafe extern "win64" fn build_entered(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    ready_early();
    let number = (regs.rcx as u32 & NO_MODEL) as usize;
    let Some(lead) = LEADS.iter().find(|l| l.known() && l.number.load(Relaxed) == number) else {
        // Version 16, "body: theirs": a copy of her for a scene is of the character's model too.
        if let Some(lead) = LEADS.iter().find(|l| l.body_theirs() && number != NO_MODEL as usize && l.other_number.load(Relaxed) == number) {
            if lead.as_themselves(regs.rdx) {
                lead.stand_in_files();
                wears_said(lead, "swap places: the story's own character, built as Lucia", regs.rdx, 0, regs.ret);
                if let Ok(mut built) = STAND_IN_BUILT[lead.index].lock() {
                    *built = Some(std::time::Instant::now());
                }
                regs.rdx = lead.own_look.load(Relaxed) as u64;
                return;
            }
            if let Some(now) = lead.theirs_now(regs.rdx) {
                if mem::u32(now as usize + 4) != mem::u32(regs.rdx as usize + 4) {
                    wears_said(lead, "body: theirs: a copy for a scene, built in what she wears now", regs.rdx, 0, regs.ret);
                    regs.rdx = now;
                }
                return;
            }
        }
        // "Swap places": a ped of the character a lead plays as.
        if let Some(lead) = LEADS.iter().find(|l| l.played() && number != NO_MODEL as usize && l.other_number.load(Relaxed) == number) {
            swap_in(lead, regs, "built", 0);
        }
        return;
    };
    let wearing = lead.wearing();
    if !(wearing && lead.body_theirs()) {
        body_give_back(lead);
    }
    if wearing && lead.body_theirs() {
        // "Body: theirs": the model's number is the character's, the look the one picked.
        let (other, look) = (lead.other_number.load(Relaxed) as u64, lead.look.load(Relaxed) as u64);
        lead.body_files();
        body_lend(lead);
        body_known(lead, true);
        let asked = regs.rdx;
        regs.rcx = (regs.rcx & !u64::from(NO_MODEL)) | other;
        // Version 15: a copy for a cutscene in the look of Lucia's clothes she wears now.
        lead.worn_again();
        lead.settle();
        let current = lead.merge_current.load(Relaxed) as u64;
        let given = built_in(lead.clothes_on(), current, lead.merge_stale.load(Relaxed));
        if given == BUILT_IN_WORN {
            regs.rdx = current;
        } else if look != 0 {
            regs.rdx = look;
        }
        wears_said(lead, &format!("body: theirs (experimental): built from the character's own model, {given}"), asked, 0, regs.ret);
        return;
    }
    let current = lead.merge_current.load(Relaxed) as u64;
    if wearing && current != 0 && lead.clothes_on() && !lead.merge_stale.load(Relaxed) {
        wears_said(lead, "built in the Lucia's-clothes look she wears now (a copy of her, for a cutscene)", regs.rdx, 0, regs.ret);
        regs.rdx = current;
        return;
    }
    // With the mod off too: a look made on her own body is never given to a ped being built (`worn`).
    lead.merge_hold.store(current == 0 || !wearing, Relaxed);
    let worn = lead.worn(regs.rdx);
    lead.merge_hold.store(false, Relaxed);
    if let Some(look) = worn {
        lead.files_this_session(look);
        wears_said(lead, if wearing { "built in the other look" } else { "built in their own default look" }, regs.rdx, 0, regs.ret);
        regs.rdx = look;
    }
}

/// Entry of the make-the-player routine (a session starts): the looks' files are asked for anew.
unsafe extern "win64" fn create_entered(_regs: *mut Regs) {
    if IN_TICK.load(Relaxed) {
        return;
    }
    // Who the two are changes here; the every-frame hook has nothing to do about it.
    settings::session_starts();
    // A new load: its save is mended and no scene's dirt is kept.
    crate::states::session_starts();
    crate::fitness::session_starts();
    for s in &SCENE {
        if let Ok(mut s) = s.lock() {
            s.clear();
        }
    }
    PERSON_TOLD.iter().for_each(|t| t.store(0, Relaxed));
    crate::removal::starts();
    MONITOR_TOLD.store(0, Relaxed);
    TATTOOS_OFF.iter().for_each(|t| t.store(0, Relaxed));
    for lead in &LEADS {
        if let Ok(mut seen) = lead.seen.lock() {
            let key = settings::character(lead.index).key;
            *seen = Some((key, settings::look(lead.index), settings::restore() || key == 0));
        }
    }
    for lead in &LEADS {
        // Asked for at once, and again when the lead's ped is built (`files_this_session`):
        // the game puts the save's outfit together from what is loaded by then.
        if lead.wearing() {
            ask_files(lead.number.load(Relaxed) as u32, lead.look.load(Relaxed));
            say(format_args!("{} wears: a session starts: the look's files are asked for", lead.name));
        } else if settings::swapped(lead.index) && lead.known() && lead.own_look.load(Relaxed) != 0 {
            // A lead who is themselves again after playing as someone else: their own look's
            // files, asked for as early as a worn look's are, so that the game has them when it
            // puts the save's outfit together.
            ask_files(lead.number.load(Relaxed) as u32, lead.own_look.load(Relaxed));
            say(format_args!("{} is themselves again: a session starts: their own look's files are asked for", lead.name));
        }
        lead.loaded.store(false, Relaxed);
        ON_LEAD[lead.index].store(0, Relaxed);
        LOOKED_AT[lead.index].store(false, Relaxed);
        // Lucia's clothes: the made look went with the session before too.
        if !lead.merge_stale.load(Relaxed) {
            let_go(lead.index, 0, true);
            if let Ok(mut a) = AHEAD[lead.index].lock() {
                a.clear();
            }
            if let Ok(mut s) = SCENE_ASKED[lead.index].lock() {
                s.clear();
            }
            if let Ok(mut redo) = lead.merge_redo.lock() {
                *redo = None;
            }
        }
        lead.merge_stale.store(true, Relaxed);
        lead.merge_current.store(0, Relaxed);
        // Their states go with all the others of the session before (`compose`).
        for of in [&PENDING[lead.index], &SAME_SEEN[lead.index]] {
            if let Ok(mut p) = of.lock() {
                *p = None;
            }
        }
        if let Ok(mut retired) = RETIRED[lead.index].lock() {
            retired.clear();
        }
        if let Ok(mut left) = LEFT[lead.index].lock() {
            left.clear();
        }
        let picked = lead.wearing_pieces.lock().map(|p| lead.garments(&p)).unwrap_or_default();
        if let Ok(mut e) = lead.event.lock() {
            e.starts(picked);
        }
        // "Swap places": the lead's own look for the character's model, asked for at once too.
        lead.stand_in_asked.store(false, Relaxed);
        lead.body_asked.store(false, Relaxed);
        if lead.body_theirs() {
            lead.body_files();
        }
        if lead.played() || lead.stands_in() {
            lead.stand_in_files();
        }
    }
    if let Ok(mut last) = WEARS_LAST.lock() {
        *last = None;
    }
    // The save has yet to be told: a reset counts in its own.
    (0..settings::LEADS).for_each(|lead| with_reset(lead, |r| r.here = None));
    for last in &SHOWN_LAST {
        if let Ok(mut last) = last.lock() {
            *last = None;
        }
    }
    if let (Ok(mut left), Ok(mut last)) = (SHOWN_LEFT.lock(), BESIDE_LAST.lock()) {
        (*left, *last) = (None, None);
    }
    for lead in 0..settings::LEADS {
        if let Ok(mut last) = LAST_ASKED[lead].lock() {
            *last = None;
        }
        if let Ok(all) = STAND_INS[lead].lock() {
            Mirrored(all, lead).clear();
        }
        if let Ok(mut built) = STAND_IN_BUILT[lead].lock() {
            *built = None;
        }
    }
    if let Ok(mut seen) = PIECES_SEEN.lock() {
        seen.clear();
    }
    if let Ok(mut said) = GUARDED.lock() {
        said.clear();
    }
}

/// Every frame, on the game's script thread, from VISE: what the player waits for. The mod's own hook
/// (`tick`) runs only every 2 to 5 seconds (read in the log of 2026-12-18): make-up picked at the
/// mirror was seen that much after its files were in, and a reset that much after its press.
pub fn frame() {
    let ready = |lead: &Lead| {
        // Not one waited for (no tries left): `tick` looks at it, at its own pace.
        let waits = lead.merge_redo.try_lock().ok().and_then(|r| r.filter(|r| r.2 != 0).map(|r| r.0));
        waits.is_some_and(|look| (lead.body_theirs() || lead.is_way_back(look)) && look_loaded(look))
    };
    let due = BASE.load(Relaxed) != 0 && LEADS[0].known() && local_player() >= 0x1_0000;
    let waits = settings::reset_waits() || crate::fitness::turn_waits();
    #[cfg(feature = "trial")]
    let waits = waits || crate::trial::dress_waits();
    if !due || !(waits || LEADS.iter().any(ready)) || IN_TICK.swap(true, Relaxed) {
        return;
    }
    for lead in LEADS.iter().filter(|l| ready(l)) {
        let look = lead.merge_redo.lock().ok().and_then(|mut r| r.take()).map(|r| r.0);
        if let Some(look) = look {
            put_again(lead, look);
        }
    }
    for lead in &LEADS {
        let asked = settings::take_reset(lead.index);
        if asked.any() {
            lead.reset(asked);
        }
        if crate::fitness::turned(lead.index) {
            lead.mended(&crate::fitness::pieces(lead.index), true);
        }
        #[cfg(feature = "trial")]
        if crate::trial::take_dress(lead.index) {
            lead.train();
        }
    }
    IN_TICK.store(false, Relaxed);
}

/// A look made here, put on again now that its files are in, while it is still the one worn: on the
/// ped shown in the salon or at the mirror, if it was for that one, and on the lead.
fn put_again(lead: &Lead, look: usize) {
    if lead.merge_current.load(Relaxed) != look {
        return;
    }
    if !lead.wearing() {
        if lead.is_way_back(look) {
            lead.dress_her(look, "her clothes on her own body, again");
        }
        return;
    }
    let player = local_player();
    // While the files are not in, the ped shown keeps its turn.
    let loaded = look_loaded(look);
    let shown = SHOWN_LAST[lead.index].lock().ok().and_then(|mut l| shown_turn(&mut l, look, loaded, player));
    if loaded {
        if let Some((_, ped, since)) = shown.filter(|l| l.2.elapsed() < SHOWN_MOST) {
            say(format_args!("  shown {} ms after it was asked for", since.elapsed().as_millis()));
            lead.dress_shown(look, ped);
        }
    }
    if shown.is_some_and(|l| only_shown(l.1, player)) {
        if loaded {
            say(format_args!("  only looked at: the player keeps what they have on"));
        }
        return;
    }
    // Also one no outfit of the game's asked for (a reset's).
    ON_LEAD[lead.index].store(look, Relaxed);
    lead.dress_her(look, "the Lucia's-clothes look, again (its files loaded by now)");
}

/// Whether a delayed look stays due when `ours` is asked for: only the same one, for the ped shown.
fn still_due(due: Option<usize>, ours: usize, beside: bool) -> bool {
    beside && due == Some(ours)
}

/// What `put_again` takes of `SHOWN_LAST` for `look`. Without the files in, it is kept for the
/// next try.
fn shown_turn(last: &mut Option<ShownLast>, look: usize, loaded: bool, player: u64) -> Option<ShownLast> {
    let this = (*last).filter(|l| l.0 == look);
    if loaded || this.is_none() {
        *last = this.filter(|l| only_shown(l.1, player));
    }
    this
}

/// Before the game's every-frame removal of peds, on its own thread: acts on a change of a
/// lead's character or look, or of the mod on/off.
unsafe extern "win64" fn tick(_regs: *mut Regs) {
    if TICKS.fetch_add(1, Relaxed) == 0 {
        say(format_args!("the every-frame hook runs"));
    }
    if IN_TICK.swap(true, Relaxed) {
        return;
    }
    if local_player() >= 0x1_0000 {
        crate::remembered::keep_hers_now_and_then(BASE.load(Relaxed));
    }
    for lead in &LEADS {
        // Trial 10: a reset pressed in the menu for this lead.
        let asked = settings::take_reset(lead.index);
        if asked.any() {
            lead.reset(asked);
        }
        #[cfg(feature = "trial")]
        if crate::trial::take_dress(lead.index) {
            lead.train();
        }
        make_ahead(lead);
        // A Lucia's-clothes look, put on again while it is still the one she wears.
        let mut waited = false;
        let due = lead.merge_redo.lock().ok().and_then(|mut r| match *r {
            // Version 21: on the character's own model, in the first frame its files are in.
            Some((look, _, _)) if (lead.body_theirs() || lead.is_way_back(look)) && look_loaded(look) => {
                *r = None;
                Some(look)
            }
            // On Lucia's own model too, and once more a second later, as a last try.
            Some((look, _, left)) if left > 1 && lead.makes_ahead() && look_loaded(look) => {
                *r = Some((look, std::time::Instant::now() + std::time::Duration::from_millis(1000), 1));
                Some(look)
            }
            Some((look, at, left)) if std::time::Instant::now() >= at => {
                let wanted = || lead.merge_current.load(Relaxed) == look && (lead.wearing() || lead.is_way_back(look));
                match next_try(left, || look_loaded(look), wanted) {
                    Try::Put => {
                        // Version 8: every 0.3 s for the first nine tries (the files are often in within a
                        // second or two, seen 2026-12-14), then every 2.5 s as before.
                        let next = if left > 4 { 300 } else { 2500 };
                        *r = (left > 1).then(|| (look, at + std::time::Duration::from_millis(next), left - 1));
                        Some(look)
                    }
                    Try::Wait => {
                        *r = Some((look, std::time::Instant::now() + std::time::Duration::from_millis(2500), 0));
                        waited = left == 1;
                        None
                    }
                    Try::Drop => {
                        *r = None;
                        None
                    }
                }
            }
            _ => None,
        });
        if waited {
            say(format_args!("{} wears: its files are not in after 12 tries: waited for", lead.name));
        }
        if let Some(look) = due {
            put_again(lead, look);
        }
        let key = settings::character(lead.index).key;
        let now = (key, settings::look(lead.index), settings::restore() || key == 0);
        let before = {
            let Ok(mut seen) = lead.seen.lock() else { continue };
            seen.replace(now)
        };
        // What the run started with is no change.
        let Some(before) = before else { continue };
        if before == now {
            continue;
        }
        let who = settings::character(lead.index).name;
        // A look still due is of the choice before: not put over the new one.
        if let Ok(mut redo) = lead.merge_redo.lock() {
            *redo = None;
        }
        ON_LEAD[lead.index].store(0, Relaxed);
        LOOKED_AT[lead.index].store(false, Relaxed);
        if now.2 {
            if !before.2 {
                say(format_args!("{} is now as the game has them ({})", lead.name, if settings::restore() { "the mod is OFF" } else { "no character chosen" }));
                lead.take_off();
            }
        } else {
            say(format_args!("{} now plays as {who}, look {}", lead.name, now.1));
            if before.2 {
                lead.forget_way_back();
            }
            if lead.wearing() {
                lead.put_on();
            } else {
                // The character cannot be worn: not left in the one before.
                lead.take_off();
            }
        }
    }
    for lead in LEADS.iter().filter(|l| settings::swapped(l.index) && (settings::restore() || !settings::changed(l.index))) {
        tell_person(lead);
    }
    if settings::restore() {
        crate::removal::people(std::array::from_fn(|l| LEADS[l].away()));
    }
    LEADS.iter().for_each(Lead::menu);
    for lead in &LEADS {
        let taken = crate::states::taken(lead.index);
        if !taken.is_empty() {
            lead.mended(&taken, false);
        }
        if crate::fitness::turned(lead.index) {
            lead.mended(&crate::fitness::pieces(lead.index), true);
        }
    }
    crate::called::frame(false);
    crate::letters::frame();
    IN_TICK.store(false, Relaxed);
}

/// Places the hooks, all at once with the game's other threads held.
pub fn install(base: usize) -> Result<(), String> {
    BASE.store(base, Relaxed);
    #[cfg(windows)]
    crate::tile::frees(base);
    if !slots::install(base) {
        say(format_args!("the game's lookup of a piece is not as expected: only Mandy's body is known"));
    }
    let mut patches: Vec<Patch> = vec![
        hook::hook_entry(base + APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE, outfit_entered, "dress hook")?,
        hook::hook_entry(base + BUILD_PED, &BUILD_PED_PROLOGUE, build_entered, "build hook")?,
        // The call site is checked against the routine's address, so it is made before the
        // entry above is written (the call's bytes do not change).
        hook::redirect_call(base + WRAPPER_DRESS_SITE, base + APPLY_OUTFIT, dress_called, true, "repeat filter")?,
        hook::hook_entry(base + CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE, create_entered, "session hook")?,
        hook::redirect_call(base + EVERY_FRAME_SITE, base + EVERY_FRAME_TARGET, tick, false, "every-frame hook")?,
    ];
    for (site, before, what) in SCENE_LOOK_SITES {
        patches.push(hook::redirect_call(base + site, base + SCENE_LOOK_OF, before, false, what)?);
    }
    for (site, before, what) in SCENE_PARTS_SITES {
        patches.push(hook::redirect_call(base + site, base + SCENE_PARTS_OF, before, false, what)?);
    }
    patches.push(hook::hook_entry(base + SCENE_READY, &SCENE_READY_PROLOGUE, scene_ready, "scene outfit made ready")?);
    hook::write_live(&patches)?;
    say(format_args!("{} hooks placed (dress, build, repeat filter, session, every frame)", patches.len()));
    crate::called::install(base);
    known::install(base);
    crate::letters::install(base);
    crate::mirror::install(base);
    crate::removal::install(base);
    crate::states::install(base);
    Ok(())
}

/// Whether the bytes at every hook's place are as this game build has them (the runtime may
/// still be setting the code up right after the image appears).
pub fn code_ready(base: usize) -> bool {
    let check = |rva: usize, bytes: &[u8]| {
        let mut b = vec![0u8; bytes.len()];
        mem::bytes(base + rva, &mut b) && b == bytes
    };
    let call = |site: usize, target: usize| {
        let mut b = [0u8; 5];
        mem::bytes(base + site, &mut b) && hook::is_call_to(&b, base + site, base + target)
    };
    check(SCENE_READY, &SCENE_READY_PROLOGUE)
        && check(APPLY_OUTFIT, &APPLY_OUTFIT_PROLOGUE)
        && check(BUILD_PED, &BUILD_PED_PROLOGUE)
        && check(CREATE_PLAYER, &CREATE_PLAYER_PROLOGUE)
        && SCENE_LOOK_SITES.iter().all(|s| call(s.0, SCENE_LOOK_OF))
        && SCENE_PARTS_SITES.iter().all(|s| call(s.0, SCENE_PARTS_OF))
        && call(WRAPPER_DRESS_SITE, APPLY_OUTFIT)
        && call(EVERY_FRAME_SITE, EVERY_FRAME_TARGET)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(list: &[u32]) -> Pieces {
        list.iter().map(|c| (*c, 0x44e2_1c90)).collect()
    }

    /// Reset Outfit keeps the exercise piece of the outfit asked for, once, at the end.
    #[test]
    fn reset_outfit_keeps_her_training() {
        let own = of(&[0x806b_7d17, 0x2d33_8191, 0x4f8b_73eb, 0x9a93_3fc0]);
        let asked = of(&[0x492e_ee75, 0x07d2_7af3, 0x9d40_f390, 0x4f23_a9d1, 0x1234_5678, 0x0493_f95d]);
        assert_eq!(with_training(0, &own, &asked), of(&[0x806b_7d17, 0x2d33_8191, 0x4f8b_73eb, 0x9a93_3fc0, 0x4f23_a9d1, 0x0493_f95d]));
        // None in the outfit, or already there.
        assert_eq!(with_training(0, &own, &of(&[0x492e_ee75, 0x9d40_f390])), own);
        let trained = of(&[0x806b_7d17, 0x60b2_aa8f]);
        assert_eq!(with_training(0, &trained, &of(&[0x60b2_aa8f])), trained);
        // Exercise pieces are no state of the game's.
        assert!(!crate::states::is_state(0x4f23_a9d1) && !crate::states::is_state(0x0493_f95d));
    }

    /// Exercise pieces are never learned as another skin or left out.
    #[test]
    fn training_is_no_other_skin() {
        let training = [0xe321_3548, 0xd3dd_051d, 0x595d_fcfc, 0x7a9c_f563, 0x4f23_a9d1, 0x4eec_8703, 0x60b2_aa8f, 0x0493_f95d, 0x22a1_5897, 0x29a6_278b];
        if let Ok(mut l) = ALT_LEARNED.lock() {
            l.get_or_insert_with(Vec::new).extend([0x60b2_aa8f, 0x7e57_00ff]);
        }
        assert!(training.iter().all(|t| !lucia_alt(*t)));
        assert!(lucia_alt(0x7e57_00ff));
        let mut pieces = of(&[0x07d2_7af3, 0x492e_ee75, 0x9d40_f390, 0x7e57_0001, 0x7e57_0002, 0x7e57_0003, 0x7e57_0004]);
        pieces.extend(of(&training));
        learn_alt(&pieces, &[]);
        let learned = ALT_LEARNED.lock().unwrap().clone().unwrap();
        assert!([0x7e57_0001, 0x7e57_0002, 0x7e57_0003, 0x7e57_0004].iter().all(|c| learned.contains(c)));
        assert!(training.iter().all(|t| !lucia_alt(*t)));
        let few = of(&[0x07d2_7af3, 0x492e_ee75, 0x7e57_0011, 0x7e57_0012, 0x7e57_0013, 0xe321_3548, 0x22a1_5897]);
        learn_alt(&few, &[]);
        assert!(!lucia_alt(0x7e57_0011));
    }

    /// Only what goes where a skin or a hair does is learned as another one, whoever is in Lucia's place: not a tattoo,
    /// nor what the game cannot tell the slot of.
    #[test]
    fn a_tattoo_is_no_other_skin() {
        assert!(goes_where_skins_do(Some(7), &[7, 8]));
        assert!(!goes_where_skins_do(Some(9), &[7, 8]) && !goes_where_skins_do(None, &[7, 8]));
        // The game's lookup not there: as the tables alone tell.
        assert!(goes_where_skins_do(None, &[]));
    }

    /// A stand-in gives Mandy's hairstyle; a reset removes it.
    #[test]
    fn her_other_hairstyles() {
        let mandy = of(&[0x806b_7d17, 0x4f8b_73eb]);
        let salon = |hair: u32| of(&[0x492e_ee75, hair]);
        let none = |_: u32| false;
        assert_eq!(salon_style(&salon(0x0c51_7518), &mandy, none), of(&[0xf7d5_f3de]));
        assert_eq!(salon_style(&salon(0xf95f_2035), &mandy, none), of(&[0x87d0_59e0]));
        assert_eq!(salon_style(&salon(0x1a13_788b), &mandy, none), of(&[0xa039_49f3]));
        assert_eq!(salon_style(&salon(0xf2dd_4d8d), &mandy, none), of(&[0x8833_040c]));
        assert!(salon_style(&salon(crate::mirror::OURS), &mandy, none).is_empty());
        // Reset Hair removes it.
        assert!(salon_style(&salon(0x0c51_7518), &mandy, |c| c == 0x0c51_7518).is_empty());
        assert_eq!(salon_style(&salon(0x0c51_7518), &mandy, |c| c == 0xf7d5_f3de), of(&[0xf7d5_f3de]));
        // A game hairstyle: unchanged.
        assert_eq!(salon_style(&salon(0x1d01_3211), &mandy, none), of(&[0x1d01_3211]));
    }

    /// 1.1.1: a hairstyle picked that no table has takes the place of Mandy's; what is picked goes over her person.
    #[test]
    fn what_is_picked_goes_over_her_own() {
        let (own, afro, webs, butterfly, shirt) = (0x4f8b_73eb, 0x1883_ed22, 0x99d3_6c78, 0xa28d_f068, 0x4653_283c);
        assert!(style::part(afro).is_none() && !lucias(afro) && !lucia_alt(afro));
        let made = put_together(&of(&[0x806b_7d17, butterfly]), &[], &of(&[afro, webs]), &of(&[shirt]), true);
        assert_eq!(made, of(&[butterfly, 0x806b_7d17, afro, webs, shirt]));
        // Not picked: she is as ever.
        let base = of(&[0x806b_7d17, own, butterfly]);
        assert_eq!(put_together(&base, &[], &[], &of(&[shirt]), true), of(&[butterfly, 0x806b_7d17, own, shirt]));
    }

    /// A tattoo picked over one of Mandy's takes its place, as `merge_outfit` has it; one elsewhere does not.
    #[test]
    fn hers_gives_way_to_a_tattoo_over_it() {
        let ([large, small], own, shirt) = (picked::HERS, 0x4f8b_73eb, 0x4653_283c);
        let look = [0xda41_b1ae, 0x806b_7d17, own, large, small];
        let slot = |c: u32| match c {
            0x8ee7_147f => Some(0x089b_9d09),
            0x35be_83ca => Some(0x4a15_1301),
            0x5731_21bc => Some(0x04d1_72f6),
            0xa28d_f068 => Some(0x7fea_21f5),
            0xbdee_046e => Some(0xb302_4c9f),
            _ => None,
        };
        let made = |of_hers: &[u32], design: u32| {
            let asked = of(&[&look[..3], of_hers, &[design, shirt][..]].concat());
            let covered = picked::covered(&asked);
            let worn = picked::without_removed(of(&look), picked::removed(&asked).unwrap_or(0) | covered);
            let asked = picked::without_removed(asked, covered);
            let picks = picked::of_slots(&asked, &worn, true, |c| lucias(c) || lucia_alt(c), slot);
            let all = put_together(&worn, &[], &picks, &of(&[shirt]), true);
            [large, small, design, shirt].map(|c| all.iter().filter(|p| p.0 == c).count())
        };
        // Over both; over the larger one; elsewhere on that arm.
        assert_eq!(made(&[large, small], 0x8ee7_147f), [0, 0, 1, 1]);
        assert_eq!(made(&[large, small], 0x35be_83ca), [0, 1, 1, 1]);
        assert_eq!(made(&[large, small], 0x5731_21bc), [1, 1, 1, 1]);
        // One was removed before: it stays off, the other goes by the design.
        assert_eq!(made(&[large], 0x5731_21bc), [1, 0, 1, 1]);
        assert_eq!(made(&[large], 0x35be_83ca), [0, 0, 1, 1]);
    }

    /// 1.1.1: an outfit put together on someone else than who is picked now is told by the body, for every one offered,
    /// whatever tattoo, nails or hair another has were picked; the exercise tells nothing.
    #[test]
    fn whose_body_an_outfit_is_put_together_on() {
        let (webs, afro) = (0x99d3_6c78, 0x1883_ed22);
        let personal = |c: u32| [webs, afro].contains(&c);
        let all = &crate::others::ALL;
        for (i, o) in all.iter().enumerate() {
            let on = of(&[o.person, &[webs, afro][..]].concat());
            assert!(!on_another(o.key, &on, &of(o.person), personal), "{}", o.id);
            for other in [&all[(i + 1) % all.len()], &all[(i + 97) % all.len()]] {
                assert!(on_another(other.key, &on, &of(other.person), personal), "{} as {}", o.id, other.id);
            }
        }
        let mandy = of(&MANDY_LOOK);
        let with = |more: &[u32]| [mandy.clone(), of(more)].concat();
        assert!(!on_another(crate::roster::MANDY, &with(&[webs, afro]), &mandy, personal));
        assert!(on_another(crate::roster::VICKI, &with(&[webs]), &of(&[1]), personal));
        // One not in the list: only a body of the catalogue's tells.
        assert!(!on_another(1, &mandy, &mandy, personal));
        for lead in 0..settings::LEADS {
            for piece in crate::fitness::pieces(lead) {
                assert!(!on_another(crate::roster::MANDY, &with(&[piece]), &mandy, personal), "{piece:08x}");
            }
        }
    }

    /// 1.1.1: a tattoo on Cal, in place of his own there, over his person and under his clothes; Jason's own two never.
    #[test]
    fn a_tattoo_on_him() {
        let (own, there, elsewhere, shirt) = (0x7591_a980, 0x99d3_6c78, 0x5731_21bc, 0x6afb_626b);
        let slot = |c: u32| match c {
            0x7591_a980 | 0x99d3_6c78 => Some(0x69da_bb8b),
            0x5731_21bc | 0x32fe_9e34 | 0xb543_c553 => Some(0x04d1_72f6),
            _ => None,
        };
        let person = of(&[0x4fd4_2898, own]);
        let asked = of(&[0x4fd4_2898, there, elsewhere, 0x32fe_9e34, 0xb543_c553, shirt]);
        assert!(JASON_BODY.contains(&0x32fe_9e34) && JASON_BODY.contains(&0xb543_c553));
        let picks = picked::of_slots(&asked, &person, false, |c| JASON_BODY.contains(&c), slot);
        assert_eq!(picks, of(&[there, elsewhere]));
        let mut body = person.clone();
        picked::room(&mut body, &picks, &asked, slot);
        assert_eq!(his_pieces(None, &body, &picks, &of(&[shirt])), of(&[0x4fd4_2898, there, elsewhere, shirt]));
        // None: he is as he was.
        let mut body = person.clone();
        picked::room(&mut body, &[], &asked, slot);
        assert_eq!(body, person);
    }

    /// Trial 12: another woman's own hairstyle and make-up on her look, with anyone as Jason, and none of
    /// their pieces left out as somebody else's. Mandy's are as they were beside them.
    #[test]
    fn another_womans_own() {
        use crate::style::Part;
        for (lucia, jason) in [("kat", "jason"), ("kat", "cal"), ("andrea", "mandy"), ("andy", "kat"), ("lori", "raul")] {
            settings::PICKED.with(|p| p.set([Some(lucia), Some(jason)]));
            let key = settings::character(0).key;
            let looks = crate::looks::now(0).unwrap();
            let used = |c: u32| looks.hair.iter().any(|h| h.own == c || h.colour.iter().any(|o| o.0 == c)) || looks.makeup.iter().any(|m| m.own.iter().any(|o| o.0 == c));
            let mut base = of(&[0x7e57_0001, 0x7e57_0002]);
            for (c, p) in looks.pieces.iter().filter(|p| !used(p.0)) {
                if !base.iter().any(|b| looks.part(b.0) == Some(*p)) {
                    base.push((*c, 0x44e2_1c90));
                }
            }
            let clothes = of(&[0x4653_283c]);
            for h in looks.hair {
                let on = looks.on(&[base.clone(), of(&[h.stand])].concat(), &base, false, |_| false);
                let all = put_together(&base, &[], &on.style, &clothes, false);
                let hair: Vec<u32> = all.iter().map(|p| p.0).filter(|c| style::part_on(0, *c) == Some(Part::Hair)).collect();
                assert_eq!(hair, [h.own], "{lucia}");
                assert!(h.colour.iter().all(|c| all.iter().any(|p| p.0 == c.0)) && all.contains(&base[0]) && all.contains(&clothes[0]));
                // What the game puts together on it keeps them.
                assert!(someone_elses(&all, &base).is_empty() && all.iter().all(|p| !crate::looks::anothers(0, key, p.0)));
            }
        }
        settings::PICKED.with(|p| p.set([Some("mandy"), Some("cal")]));
        let mandy = of(&[0x806b_7d17, 0x4f8b_73eb]);
        assert_eq!(salon_style(&of(&[0x492e_ee75, 0x0c51_7518]), &mandy, |_| false), of(&[0xf7d5_f3de]));
        // The prison bun on her is the outfit's, as before.
        assert_eq!(salon_style(&of(&[LUCIA_BODY[0], 0xafbc_682d]), &mandy, |_| false), of(&[0xafbc_682d]));
        settings::PICKED.with(|p| p.set([None, None]));
    }

    /// Cal's look and an outfit of Jason's on him (log of 2026-12-16 22:19:36), with the barber's on him, who
    /// is Lucia's place and the resets of the other lead left alone.
    #[test]
    fn the_barbers_on_cal() {
        #[rustfmt::skip]
        let cal = of(&[
            0x4fd4_2898, 0x7333_67a8, 0x53a7_5c53, 0xbf43_d9dd, 0xead1_ed64, 0x83bc_fe34, 0x9bb2_92b4, 0x73c1_edb8, 0x95ca_904f, 0xa40e_9906, 0x2235_3b42,
            0xefd5_6aed, 0x7591_a980, 0x55c7_76ed, 0xe7a0_2faa, 0xa637_3898, 0xda04_4454, 0xa17d_42f0, 0x0ff1_d707, 0x1eb1_d72e, 0x01d6_7bf7, 0x900f_9e51,
            0xc411_ae2b, 0xe11d_cb82, 0x5815_7bcd, 0x4cb3_cefc, 0x1f79_cdae, 0x7788_59ce, 0x37bd_1cac, 0x722c_a710, 0x5fa9_4a74, 0x6681_da2c, 0xd101_d677,
            0x0326_6a09, 0xc5c3_ad9c, 0x776b_20b8, 0x72c8_3830, 0x87d4_4a2f, 0x8514_baa2, 0x0663_3054, 0xa9c3_587e, 0x3012_6b6f,
        ]);
        let clothes = of(&[0x6afb_626b, 0x000c_d6b6]);
        let barbers = of(&[0xc81a_2fcb, 0x0900_2d44, 0xbd52_7351, 0x922b_201d, 0x4f93_5c6b, 0xef63_7836, 0x515b_c092, 0x3821_c17d]);
        let left = of(&[0x1aa4_451f, 0xc8c7_3da0, 0x1542_86cd, 0xb628_537c, 0xdda9_6577, 0xf38c_4a3c, 0xaccd_9a3e, 0xd898_b3a0]);
        let jasons = of(&JASON_BODY);
        let asked = [&jasons[..], &left, &barbers, &clothes].concat();
        let his = |lucia| {
            settings::PICKED.with(|p| p.set([Some(lucia), Some("cal")]));
            let lead = Lead::new(1, "Jason", JASON_KEY);
            lead.other.store(settings::character(1).key, Relaxed);
            *lead.wearing_pieces.lock().unwrap() = cal.clone();
            let looks = lead.his_looks();
            settings::PICKED.with(|p| p.set([None, None]));
            looks
        };
        for lucia in ["lucia", "mandy", "kat"] {
            let looks = his(lucia).unwrap();
            assert!(jasons_body(&asked, &cal) && !jasons_body(&[&cal[..], &barbers].concat(), &cal));
            let made = |asked: &[(u32, u32)], reset: &[u32]| his_pieces(Some(looks), &cal, &looks.on_him(asked, &cal, jasons_body(asked, &cal), |c| reset.contains(&c)).style, &clothes);
            let person = |but: &[u32]| cal.iter().filter(|p| !but.contains(&p.0)).copied().collect::<Pieces>();
            let all = made(&asked, &[]);
            let own = [0x4fd4_2898, 0xa9c3_587e, 0x0663_3054, 0x3012_6b6f];
            assert!(same_pieces(&all, &[&person(&own)[..], &barbers, &clothes].concat()), "{all:08x?}");
            // What the game puts together on that is the same again, and can go on him before ours does.
            let first = |p: &Pieces| games_goes_first(p, p, &cal, |_| false, |c| JASON_BODY.contains(&c), |p| LEADS[1].garments(p));
            assert!(same_pieces(&made(&all, &[]), &all) && first(&all));
            // A Reset Hair: he is as with Jason's own hair and beard, which is as he was before the barber's.
            let out = looks.reset_out_him(&asked, &cal, true);
            let before = [&cal[..], &clothes].concat();
            assert_eq!((out.len(), made(&asked, &out)), (8, before.clone()));
            let everyday = [&jasons[..], &of(&[0x6324_c736, 0xca00_e972, 0x8580_b9d6, 0xb0d5_2151, 0xb202_4167]), &clothes].concat();
            assert_eq!(made(&everyday, &[]), before);
            // His clothes alone too, and nothing on Jason's own body.
            assert!(first(&before) && !first(&everyday));
        }
        // Jason himself, and one not known: nothing of this.
        assert_eq!(his_pieces(None, &cal, &[], &clothes), [&cal[..], &clothes].concat());
        // Jason's beard, its colour and his chest's hair alone are not his body: they may be the barber's.
        assert!(!jasons_body(&of(&[0x8580_b9d6, 0xb0d5_2151, 0xb202_4167]), &cal) && his_attire(&[&cal[..], &of(&[0x8580_b9d6, 0x7718_f5f5, 0xb984_d559, 0x0859_3512])].concat(), &[&cal[..], &of(&[0x7718_f5f5, 0xb984_d559, 0x0859_3512])].concat()));
    }

    /// A scene's outfit with no garment, on Lucia's body or put together on who is in her place: told from one read before
    /// all of it is in. The shower's is not one: its 7998a2d4 is in no table, and is kept as a garment is.
    #[test]
    fn a_woman_with_no_garment() {
        let lucia = of(&[0xadb2_06b7, 0x9b09_8d4e, 0x144e_6ee3, 0x9a20_772d, 0x343c_3d48, 0x07d2_7af3, 0x492e_ee75, 0x2e50_b2e8, 0x20b0_fcc8, 0x117d_2b10, 0x09ee_558b, 0x3556_a951]);
        let person = of(&[0x9342_c964, 0x7733_f39e, 0xbdee_046e, 0xa28d_f068, 0x14e0_819e, 0xe50b_1137]);
        assert!(whole_her(&lucia, &person) && whole_her(&person, &person) && whole_her(&person[..4], &person));
        assert!(!whole_her(&[], &person) && !whole_her(&person[..3], &person) && !whole_her(&lucia[..5], &person) && !whole_her(&[], &[]));
        let shower = 0x7998_a2d4;
        assert!(!zrox::is_wearable(shower) && !zrox::is_identity(shower) && !lucias(shower) && style::part(shower).is_none() && !crate::states::is_state(shower));
        assert_eq!(put_together(&person, &[], &[], &[], false), person);
        let hair = of(&[0x1234_5678]);
        assert_eq!(put_together(&person, &[], &hair, &[], false), [person, hair].concat());
    }

    /// The shower's outfit has no garment: a man was put in his own street clothes for it (reported 2026-12-24).
    #[test]
    fn a_man_in_the_shower() {
        // Cal's body and Jason's 4f29237b, whole.
        let cal = of(&[0x4fd4_2898, 0x7333_67a8, 0x53a7_5c53, 0xbf43_d9dd, 0xead1_ed64, 0x83bc_fe34]);
        let extra = of(&[0xb0d5_2151, 0x94e1_d394, 0x2f54_9bcf, 0xd237_ec00, 0x918f_3f51, 0xcce8_414e, 0xca00_e972]);
        let bare = [&of(&JASON_BODY)[..], &extra].concat();
        let (night, dressing, towel) = (0x6afb_626b, 0x000c_d6b6, 0x4a19_048d);
        let worn = [night, dressing, towel, JASON_DAILY[0].0];
        let no_garment_on = |pieces: &[(u32, u32)]| no_garment_on(pieces, &cal, |c| worn.contains(&c));
        // On Jason's body, and as the game puts it together on the man himself.
        assert!(no_garment_on(&bare) && no_garment_on(&[&cal[..], &extra].concat()));
        // With anything on it is as before: the nightwear, the dressing of a wound, the towel, his everyday clothes.
        for garment in worn {
            assert!(!no_garment_on(&[&bare[..], &of(&[garment])].concat()) && !no_garment_on(&[&cal[..], &of(&[garment])].concat()));
        }
        // And one read before it is all there is no undressed one.
        assert!(!no_garment_on(&[]) && !no_garment_on(&extra) && !no_garment_on(&[&cal[..2], &extra].concat()));
        // He is his own person in it, with nothing of Jason's body nor of his street clothes.
        assert_eq!(his_pieces(None, &cal, &[], &[]), cal);
        // Only who has a torso and legs: 733367a8 and 53a75c53 are Cal's.
        let place = |c: u32| match c {
            0x7333_67a8 => Some(0x3817_131d),
            0x53a7_5c53 => Some(0x4492_5bfd),
            _ => Some(1),
        };
        assert!(whole_body(&cal, place) && !whole_body(&cal[..2], place) && !whole_body(&[], place));
    }

    /// What is only looked at stays on the ped shown, whatever it is.
    #[test]
    fn a_hairstyle_only_looked_at() {
        let (player, shown) = (0x2_6268_86c0, 0x2_6269_46c0);
        assert!(only_shown(shown, player));
        assert!(!only_shown(player, player));
    }

    /// Mandy's look read while her model was not loaded is read again when she is picked.
    /// 1.3.3 (test d), as played on 2026-12-18: hair 7 reset in the save that asks for outfit 100.
    #[test]
    fn a_reset_is_not_for_ever() {
        let mut r = Reset::new();
        assert!(r.asked(100, &[7, 1]).is_empty() && r.here.is_none());
        (r.left_out, r.outfit, r.saves, r.again) = (vec![7], vec![100], vec![100], vec![100]);
        (r.here, r.count) = (Some(true), 1);
        // Loaded again: still left out. Another outfit on record with it is remembered as this save's.
        r.here = None;
        assert!(r.asked(100, &[7, 1]).is_empty() && r.on());
        assert!(r.asked(101, &[7, 2]).is_empty() && r.saves == vec![100, 101]);
        // Another save with the same hair: not touched.
        r.here = None;
        assert!(r.asked(200, &[7, 3]).is_empty() && !r.on());
        // Back in the first one, only looked at in the salon and another one taken: still left out.
        r.here = None;
        assert!(r.asked(101, &[7, 2]).is_empty() && r.on());
        r.shown = true;
        assert!(!r.on() && r.asked(102, &[7, 2]).is_empty() && r.asked(103, &[8, 2]).is_empty());
        r.shown = false;
        assert!(r.asked(103, &[8, 2]).is_empty() && r.on() && r.left_out == vec![7]);
        // Picked there and put on her: hers again, and so is the outfit.
        r.shown = true;
        r.asked(102, &[7, 2]);
        r.shown = false;
        assert_eq!(r.asked(102, &[7, 2]), vec![7]);
        assert!(r.left_out.is_empty() && r.count == 2);
        r.shown = true;
        r.asked(100, &[9]);
        r.shown = false;
        assert_eq!(r.asked(100, &[9]), vec![100]);
        assert!(r.outfit.is_empty());
    }

    /// The character's group is told from the words noted while the lead's are lent, else from the record;
    /// a lead's group is never taken for the character's.
    #[test]
    fn the_characters_own_group() {
        let (women, men, lucia, jason) = (crate::donors::WOMEN, crate::donors::MEN, crate::anim::LUCIA, crate::anim::JASON);
        let record = vec![0u32; 0x2a0 / 4];
        let at = record.as_ptr() as usize;
        let hold = |word: u32| assert!(mem::write_u32(at + RECORD_GROUP, word));
        // Not lent: the record's word, unless there is none or it is a lead's.
        hold(women);
        assert_eq!(own_group(at), Some(women));
        for word in [0, lucia, jason] {
            hold(word);
            assert_eq!(own_group(at), None);
        }
        // Lent, for either lead: the word noted, whatever is there now.
        for (lead, lent, own) in [(0, lucia, women), (1, jason, men)] {
            hold(lent);
            LENT.lock().unwrap()[lead] = Some((at, vec![(RECORD_IDENTITY, 1), (RECORD_GROUP, own)]));
            let told = own_group(at);
            LENT.lock().unwrap()[lead] = None;
            assert_eq!(told, Some(own));
        }
        // Noted without that word (`lucia_skip`): it was never changed.
        hold(men);
        LENT.lock().unwrap()[0] = Some((at, vec![(RECORD_IDENTITY, 1)]));
        let told = own_group(at);
        LENT.lock().unwrap()[0] = None;
        assert_eq!(told, Some(men));
        // Nobody is built from another's model here.
        assert!((0..settings::LEADS).all(|l| anim_lead(l).is_none()));
    }

    /// One lent twice would go back as Lucia's: the second time hers is what is found there.
    #[test]
    fn each_word_is_lent_once() {
        let all: Vec<usize> = RECORD_LENT.into_iter().chain(settings::MORE.into_iter().filter(|off| !RECORD_LENT.contains(off))).collect();
        let mut once = all.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), all.len());
        assert_eq!(all.len(), 27);
        // Her files are found by these two, and the third is the size she bumps into things with.
        assert!([RECORD_KEY, RECORD_WARDROBE, 0x22c].iter().all(|off| !all.contains(off)));
    }

    /// Trial 10: the resets' lists keep what is new, never 0, and their last ones; each reset gives
    /// other keys; and a reset of one lead's character is that lead's alone.
    #[test]
    fn the_reset_lists() {
        // What a look is kept under goes by the resets: not while another test asks for that.
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let mut list = vec![1, 2];
        keep_last(&mut list, [2, 0, 3]);
        assert_eq!(list, vec![1, 2, 3]);
        keep_last(&mut list, 10..10 + RESET_MOST as u32);
        assert_eq!(list.len(), RESET_MOST);
        assert_eq!(list[0], 10);
        assert_eq!(*list.last().unwrap(), 9 + RESET_MOST as u32);
        let mut looks = vec![0x1000usize];
        keep_last_looks(&mut looks, [0x1000, 0, 0x2000]);
        assert_eq!(looks, vec![0x1000, 0x2000]);
        keep_last_looks(&mut looks, (0..PRE_RESET_MOST).map(|i| 0x10_0000 + i * 16));
        assert_eq!(looks.len(), PRE_RESET_MOST);
        assert_eq!(looks[0], 0x10_0000);
        // No reset yet: the keys are as before; each reset gives other ones.
        assert_eq!(reset_salt(0), 0);
        assert_ne!(reset_salt(1), 0);
        assert_ne!(reset_salt(1), reset_salt(2));
        // Jason's place: an outfit reset, its make-up left out; Lucia's place untouched.
        with_reset(1, |r| {
            keep_last(&mut r.again, [0xabcd_0001]);
            keep_last(&mut r.outfit, [0xabcd_0001]);
            keep_last(&mut r.left_out, [0x5a8e_7e54]);
            r.own_clothes = true;
            r.here = Some(true);
            r.count += 1;
        });
        assert!(reset_again(1, 0xabcd_0001) && reset_outfit(1, 0xabcd_0001) && style_reset(1, 0x5a8e_7e54) && own_clothes_kept(1));
        assert!(!reset_again(0, 0xabcd_0001) && !reset_outfit(0, 0xabcd_0001) && !style_reset(0, 0x5a8e_7e54) && !own_clothes_kept(0));
        assert_eq!(with_reset(0, |r| r.count), 0);
        assert!(!reset_outfit(1, 0xabcd_0002));
        with_reset(1, |r| *r = Reset::new());
    }

    #[test]
    fn an_empty_read_is_not_kept() {
        let mandy = (0xefe7_506b, 0xd7c0_cdff);
        assert_eq!(kept(&[(mandy, Some(Vec::new()))], mandy), None);
        assert_eq!(kept(&[], mandy), None);
        assert_eq!(kept(&[(mandy, Some(of(&[0xda41_b1ae])))], mandy), Some(Some(of(&[0xda41_b1ae]))));
        assert_eq!(kept(&[(mandy, None)], mandy), None);
    }

    /// A save made as Mandy, loaded with another partner: Mandy's body is left out, the story's
    /// clothes stay; an outfit on the partner's own body, or on Lucia's, is nobody else's.
    #[test]
    fn another_partners_body() {
        let shared = 0x72c8_3830;
        let hair = 0x7733_f39e;
        let jeans = LUCIA_DAILY[1].0;
        let mut looks = vec![of(&MANDY_BODY), of(&MANDY_BODY)];
        looks[0].push((0x9a93_3fc0, 0x44e2_1c90));
        let worn = of(&[shared, 0x614a_8cef, 0xce4d_ee0e, 0xb6eb_5ca8]);
        let mut save = of(&MANDY_BODY);
        save.retain(|p| p.0 != hair);
        save.extend(of(&[jeans, 0x9a93_3fc0]));
        let person = strangers(&save, &looks, &worn).unwrap();
        // (Two of them are in Lucia's face too, left out with it.)
        save.retain(|p| !person.contains(&p.0) && !LUCIA_FACE.contains(&p.0) || p.0 == shared);
        assert_eq!(save.iter().map(|p| p.0).collect::<Vec<_>>(), [shared, jeans]);
        assert!(strangers(&of(&[shared, 0x614a_8cef, 0xce4d_ee0e, jeans]), &looks, &worn).is_none());
        assert!(strangers(&of(&LUCIA_BODY), &looks, &worn).is_none());
        assert!(strangers(&save, &[], &worn).is_none());
    }

    /// Mandy's look 0, as worn on 2026-12-17 21:11:31.
    #[rustfmt::skip]
    const MANDY_LOOK: [u32; 39] = [
        0xda41_b1ae, 0x9342_c964, 0xadb2_06b7, 0x9a20_772d, 0x806b_7d17, 0x2d33_8191, 0x7733_f39e, 0x8ee4_1e40,
        0xbdee_046e, 0xa28d_f068, 0x14e0_819e, 0xe50b_1137, 0xe2cf_81e3, 0x78db_dd55, 0x1959_e557, 0xa58d_2940,
        0xe989_04df, 0x75d9_6b01, 0xca9a_0cef, 0xba26_c63b, 0xe180_d739, 0x03ff_7512, 0x53f9_a174, 0x0a2d_00a2,
        0x72c8_3830, 0xf7b4_7268, 0xbcb9_eef9, 0x4c86_26cc, 0x2bef_8f94, 0x9a93_3fc0, 0x4f8b_73eb, 0x00f9_06ae,
        0xec48_7e52, 0xf239_9373, 0xe043_fc8f, 0x4ede_6da6, 0x5821_a41a, 0xb88e_9961, 0x5d78_8b10,
    ];

    /// A save made as Mia, Mandy picked (2026-12-17 21:11:33): Mia's skin and body pieces are left
    /// out, Lucia's clothes, her own skin details and hair stay. As Mia herself, nothing is.
    #[test]
    fn mias_body_on_mandy() {
        #[rustfmt::skip]
        let save = of(&[
            0x8ee4_1e40, 0xed03_0e9a, 0x9a20_772d, 0xadb2_06b7, 0x85de_0416, 0x776b_20b8, 0xae6a_496f, 0x72c8_3830,
            0xc867_9107, 0x1d78_62a3, 0x78db_dd55, 0x01f8_3d44, 0xabdc_539c, 0xf2a8_9be2, 0xe8ac_2e5d, 0xb0b0_c1e7,
            0x72a4_d26c, 0xf6e6_dfa5, 0xa187_dec1, 0x315c_9c28, 0xdc09_f658, 0x6539_db49, 0x5d85_91e7, 0x4f4a_1246,
            0x5c1f_a708,
        ]);
        let gone = someone_elses(&save, &of(&MANDY_LOOK));
        // (01f83d44 is Vicki's too, left out before by `roster::anothers`.)
        assert_eq!(gone, [0xae6a_496f, 0xc867_9107, 0x1d78_62a3, 0x01f8_3d44, 0xabdc_539c, 0xf2a8_9be2, 0xe8ac_2e5d]);
        // Every garment of the save stays.
        for c in [0xb0b0_c1e7, 0x72a4_d26c, 0xf6e6_dfa5, 0xa187_dec1, 0x315c_9c28, 0xdc09_f658, 0x6539_db49, 0x5d85_91e7, 0x4f4a_1246, 0x5c1f_a708] {
            assert!(!gone.contains(&c), "{c:08x}");
        }
        #[rustfmt::skip]
        let mia = of(&[
            0x4ad0_ff1c, 0x499d_a9b2, 0x09a9_d095, 0x8ee4_1e40, 0xed03_0e9a, 0x930e_7689, 0xb935_6d6d, 0x9a20_772d,
            0xadb2_06b7, 0x85de_0416, 0x776b_20b8, 0xae6a_496f, 0x72c8_3830, 0x1b77_6634, 0x602f_3982, 0xddd3_53a7,
            0xc3dc_2a0d, 0xbc84_b92e, 0x09c6_006f, 0x3a3e_4368, 0x9032_784c, 0x2380_ea17, 0xc867_9107, 0x1d78_62a3,
            0x78db_dd55, 0x01f8_3d44, 0xabdc_539c, 0xf2a8_9be2, 0xe8ac_2e5d,
        ]);
        assert!(someone_elses(&save, &mia).is_empty());
    }

    /// A save made as Vicki, Mandy picked (2026-12-16 22:56:18): Vicki's skin and body left out.
    #[test]
    fn vickis_body_on_mandy() {
        #[rustfmt::skip]
        let save = of(&[
            0xafea_d15f, 0xadb2_06b7, 0x9a20_772d, 0x1036_32d5, 0x3f39_c350, 0x535c_3858, 0x4a8d_f156, 0x3845_e72b,
            0x55bc_168d, 0x01f8_3d44, 0x9187_134f, 0x9c73_231c, 0xc16b_785b, 0x0a47_80c5, 0x72c8_3830, 0x843b_3916,
            0xc3a0_87dc, 0x4653_283c, 0x6539_db49, 0xdc09_f658,
        ]);
        let gone = someone_elses(&save, &of(&MANDY_LOOK));
        assert_eq!(gone, [0x3f39_c350, 0x535c_3858, 0x4a8d_f156, 0x3845_e72b, 0x55bc_168d, 0x01f8_3d44, 0x9187_134f, 0x9c73_231c, 0xc16b_785b, 0x0a47_80c5]);
    }

    /// Trial 11: what came from Mandy's ReLove runs while she is the one picked, and not with anyone else.
    #[test]
    fn only_with_mandy() {
        // Not while a test of `fitness` has another woman told.
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let (dirt, training) = (0xb0b0_c1e7, 0x4f23_a9d1);
        let lucia = &LEADS[0];
        let mut trained = of(&MANDY_LOOK);
        trained.push((training, 0x44e2_1c90));
        let vickis = of(&[0xadb2_06b7, 0x9a20_772d, 0x3f39_c350, 0x535c_3858, 0x4a8d_f156, 0x3845_e72b, 0x0a47_80c5, 0x72c8_3830, 0x4653_283c]);
        // Mandy: her own state pieces, exercise and way back.
        assert!(settings::mandy(0) && !settings::mandy(1));
        assert!(!story_piece(dirt, &[]) && someone_elses(&trained, &of(&MANDY_LOOK)).is_empty());
        assert!(way_back_from_mandy(&trained) && !way_back_from_mandy(&vickis));
        // Anyone else: what is Mandy's alone is not, the way back of a save made as Mandy is.
        settings::SOMEONE_ELSE.with(|s| s.set(true));
        assert!(!settings::mandy(0) && !styled_played(0) && worn_now(0).is_none() && !lucia.trains());
        assert_eq!((lucia.monitor(), lucia.merge_worn(5)), (Some(true), 5));
        assert_eq!(someone_elses(&trained, &of(&MANDY_LOOK)), [training]);
        assert!(way_back_from_mandy(&trained) && !way_back_from_mandy(&vickis) && !way_back_from_mandy(&of(&LUCIA_FACE)));
        let shown = Shown::of(0, 0x1_0000, false);
        assert!(with_reset(0, |r| !r.shown) && BESIDE_LAST.lock().unwrap().is_none());
        drop(shown);
        // Jason's place not until who is in it is told.
        assert_eq!(LEADS[1].monitor(), Some(true));
        assert!(!LEADS[1].trains());
    }

    /// Trial 11: the exercise on another woman's outfits, and in Jason's place once who is in it is told.
    #[test]
    fn another_woman_keeps_her_training() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let training = 0x4f23_a9d1;
        // Andrea's look (log of 2026-12-17): her torso is in the list of Lucia's parts too.
        #[rustfmt::skip]
        let andrea = of(&[
            0xec07_21bf, 0x6675_a3a8, 0x06be_d6f8, 0xadb2_06b7, 0x13d3_d1c8, 0x9ab7_ebb0, 0x9a20_772d, 0xdc8c_5595, 0xed03_0e9a, 0xedec_524e, 0xda9a_45cf,
            0x776b_20b8, 0x72c8_3830, 0x37de_f9b8, 0x58ed_26d1,
        ]);
        let vickis = of(&[0x0e90_6361, 0x322b_75c7, 0xd8e9_5667]);
        let with = |look: &Pieces| look.iter().copied().chain([(training, 0x44e2_1c90)]).collect::<Pieces>();
        let lead = |index: usize, look: &Pieces| {
            let lead = Lead::new(index, "Lucia", LUCIA_KEY);
            lead.other.store(settings::character(0).key, Relaxed);
            *lead.wearing_pieces.lock().unwrap() = look.clone();
            lead
        };
        settings::SOMEONE_ELSE.with(|s| s.set(true));
        // Not told of her yet: as in trial 10.
        assert!(!lead(0, &vickis).trains() && someone_elses(&with(&vickis), &vickis) == [training]);
        crate::fitness::tests::with_vicki(|| {
            let lucia = lead(0, &vickis);
            assert!(lucia.trains() && someone_elses(&with(&vickis), &vickis).is_empty() && !lucia_alt(training));
            // Someone else's body still goes, and the level is part of what a look is kept under only once known.
            let mixed: Pieces = with(&vickis).into_iter().chain(of(&[0x78db_dd55])).collect();
            assert_eq!(someone_elses(&mixed, &vickis), [0x78db_dd55]);
            assert_eq!(lucia.merge_worn(5), 5 ^ crate::fitness::level_key(0));
            assert!(!lucia.on_the_lead(&with(&vickis)) && lucia.on_the_lead(&of(&[0x492e_ee75, 0x07d2_7af3])));
            let of_andrea = lead(0, &andrea);
            assert!(of_andrea.own_body(&andrea) && !of_andrea.on_the_lead(&with(&andrea)));
            // Another one than whose body was told, and Jason's place.
            of_andrea.other.store(1, Relaxed);
            assert!(!of_andrea.trains() && !lead(1, &vickis).trains() && lead(1, &vickis).merge_worn(5) == 5);
        });
        assert!(!lead(0, &vickis).trains());
        // Mandy, as before.
        settings::SOMEONE_ELSE.with(|s| s.set(false));
        assert!(lead(0, &of(&MANDY_LOOK)).trains() && !lead(1, &vickis).trains());
    }

    /// With the switch off a story outfit's exercise piece does not go on another woman; with it on, and on Mandy, it stays.
    #[test]
    fn a_story_outfit_brings_no_training() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let jumpsuit = 0xafbc_682d;
        for piece in crate::fitness::pieces(0) {
            // Nothing else of `merge_outfit` leaves it out.
            assert!(!zrox::is_wearable(piece) && !zrox::is_identity(piece) && !lucias(piece), "{piece:08x}");
            assert!(!unshown(0, true, piece) && !unshown(0, false, piece) && !unshown(0, false, jumpsuit));
            settings::SOMEONE_ELSE.with(|s| s.set(true));
            assert!(unshown(0, false, piece) && !unshown(0, true, piece) && !unshown(0, false, jumpsuit));
            settings::SOMEONE_ELSE.with(|s| s.set(false));
        }
    }

    /// The exercise on a man in Jason's place: his outfits keep Jason's piece, at the level of now, and are told from one on
    /// Jason's own body.
    #[test]
    fn a_man_keeps_jasons_training() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        // The piece of muscle 2 is also in the list of Jason's own body.
        let (one, two, plain, jacket) = (0x1542_86cd, 0x8595_c4c1, 0x3d95_302f, 0x6afb_626b);
        let his = crate::fitness::tests::cals_look();
        let on_him = |more: &[u32]| his.iter().copied().chain(of(more)).collect::<Pieces>();
        let lead = || {
            let lead = Lead::new(1, "Jason", JASON_KEY);
            lead.other.store(settings::character(1).key, Relaxed);
            *lead.wearing_pieces.lock().unwrap() = his.clone();
            lead
        };
        crate::fitness::tests::with_cal(|| {
            let jason = lead();
            assert!(jason.trains() && !LEADS[0].trains());
            assert_eq!(jason.merge_worn(5), 5);
            crate::fitness::tests::at_level(1, two);
            assert_eq!(jason.merge_worn(5), 5 ^ crate::fitness::level_key(1));
            assert_ne!(jason.merge_worn(5), 5);
            // On his body, level and all; one on Jason's.
            assert!(!jason.on_the_lead(&on_him(&[two, jacket])) && !jason.own_body(&on_him(&[two, jacket])));
            assert!(jason.on_the_lead(&of(&[0xb9ba_b173, two])) && jason.own_body(&of(&[0xb9ba_b173])));
            // His person takes the outfit's piece, also at a reset, and it is made that of the level of now.
            let whole = with_training(1, &his, &of(&[jacket, one, plain]));
            assert_eq!(whole, on_him(&[one]));
            let made = crate::fitness::levelled(1, whole, true);
            assert!(crate::fitness::holds_level(1, &made, true) && made.iter().filter(|p| p.0 == two).count() == 1 && made.len() == his.len() + 1);
            crate::fitness::tests::at_level(1, plain);
            assert_eq!(crate::fitness::levelled(1, made, true), his);
            // Another one than whose body was told.
            jason.other.store(1, Relaxed);
            assert!(!jason.trains());
        });
        // No one told: as in trial 10, but a level alone is no body of Jason's.
        assert!(!lead().trains() && !lead().own_body(&of(&[two])) && lead().own_body(&of(&[two, 0xb9ba_b173])));
    }

    /// What worked stays as it was: Lucia's outfit on Mandy (2026-12-17 00:53:12), one with make-up
    /// picked in the salon (2026-12-15 11:51:58), and any outfit on Lucia's own body.
    #[test]
    fn nothing_else_is_left_out() {
        #[rustfmt::skip]
        let hers = of(&[
            0x9342_c964, 0xadb2_06b7, 0x9a20_772d, 0x7733_f39e, 0x8ee4_1e40, 0xbdee_046e, 0xa28d_f068, 0x14e0_819e,
            0xe50b_1137, 0xe2cf_81e3, 0x78db_dd55, 0x1959_e557, 0xa58d_2940, 0xe989_04df, 0x75d9_6b01, 0xca9a_0cef,
            0xba26_c63b, 0xe180_d739, 0x03ff_7512, 0x53f9_a174, 0x0a2d_00a2, 0x72c8_3830, 0x5d78_8b10, 0xb0b0_c1e7,
            0x72a4_d26c, 0xf6e6_dfa5, 0xda41_b1ae, 0x806b_7d17, 0x2d33_8191, 0xf239_9373, 0x4ede_6da6, 0x5821_a41a,
            0x334b_a74a, 0x499c_0205, 0xdc09_f658, 0xc3a0_87dc, 0x4f4a_1246, 0x6539_db49, 0x5d85_91e7,
        ]);
        assert!(someone_elses(&hers, &of(&MANDY_LOOK)).is_empty());
        #[rustfmt::skip]
        let salon = of(&[
            0x9342_c964, 0xadb2_06b7, 0x9a20_772d, 0xbdee_046e, 0xa28d_f068, 0x14e0_819e, 0xe50b_1137, 0xe2cf_81e3,
            0x78db_dd55, 0x1959_e557, 0xa58d_2940, 0xe989_04df, 0x75d9_6b01, 0xca9a_0cef, 0xba26_c63b, 0xe180_d739,
            0x03ff_7512, 0x53f9_a174, 0x72c8_3830, 0x5d78_8b10, 0xda41_b1ae, 0x806b_7d17, 0x2d33_8191, 0xf239_9373,
            0x4ede_6da6, 0x5821_a41a, 0x2e50_b2e8, 0x776b_20b8, 0x5305_781b, 0xcd31_8bac, 0x21bb_b052, 0x9d40_f390,
            0xa6be_b8f3, 0x0595_ad5a, 0xedb9_4a31, 0x843b_3916, 0x6539_db49, 0xdc09_f658,
        ]);
        assert!(someone_elses(&salon, &of(&MANDY_LOOK)).is_empty());
        // On her own body: hers, whatever else it holds (one of Mandy's body pieces here).
        let mut own = of(&LUCIA_BODY);
        own.extend(of(&[0x78db_dd55, 0xae6a_496f]));
        assert!(someone_elses(&own, &[]).is_empty());
    }

    /// The table: sorted, and none of Lucia's own body, her clothes, her hair and make-up.
    #[test]
    fn a_body_is_never_clothing() {
        assert!(body_parts::BODY.windows(2).all(|w| w[0] < w[1]));
        let lucias_own = LUCIA_BODY.iter().chain(&LUCIA_FACE).chain(&LUCIA_SKIN).chain(&LUCIA_ALT).chain(&LUCIA_KNOWN_CLOTHES);
        for c in lucias_own.copied().chain(LUCIA_DAILY.iter().map(|p| p.0)).chain(JASON_DAILY.iter().map(|p| p.0)) {
            assert!(!body_parts::anyones(c), "{c:08x}");
        }
        // Clothing by none of the tables either, but Jason's 6f26d753, which the tables, made for
        // Lucia, take for a garment (see `garment`): of his body by the game's own catalogue.
        for c in body_parts::BODY {
            assert!(style::part(c).is_none(), "{c:08x}");
            assert!(!zrox::is_wearable(c) || c == 0x6f26_d753 && JASON_BODY.contains(&c), "{c:08x}");
        }
    }

    /// 1.3.5: the everyday clothes bring no ankle monitor; one the game's outfit has stays, once.
    #[test]
    fn the_ankle_monitor_is_not_put_back() {
        let worn = of(&MANDY_BODY);
        let with = |p: &[(u32, u32)]| everyday(p, &worn).iter().filter(|p| p.0 == ANKLE_MONITOR).count();
        let mut own = of(&MANDY_BODY);
        assert_eq!(with(&own), 0);
        assert_eq!(everyday(&own, &worn).len(), LUCIA_DAILY.len());
        own.push((ANKLE_MONITOR, 0x44e2_1c90));
        assert_eq!(with(&own), 1);
        // `ankle_monitor = off`.
        let jeans = LUCIA_DAILY[1];
        assert_eq!(without_monitor(vec![(ANKLE_MONITOR, 0xa087_2cbe), jeans]), [jeans]);
        assert_eq!(without_monitor(vec![(ANKLE_MONITOR, 0x44e2_1c90)]).len(), 1);
        // By the story: the first stage, a later one, and one that is not known.
        let count = |p: Pieces| p.iter().filter(|p| p.0 == ANKLE_MONITOR).count();
        let daily = LUCIA_DAILY.to_vec();
        let had: Pieces = daily.iter().copied().chain([(ANKLE_MONITOR, 0xa087_2cbe)]).collect();
        assert_eq!((count(as_the_story(daily.clone(), true, Some(true))), count(as_the_story(had.clone(), true, Some(true)))), (1, 1));
        // A scene's own outfit without it stays so.
        assert_eq!(as_the_story(daily.clone(), false, Some(true)), daily);
        assert_eq!(as_the_story(had.clone(), false, Some(false)), daily);
        assert_eq!(as_the_story(had.clone(), false, None), had);
    }

    /// 1.3.5 (issue #10): a save made as Mandy, with the mod off.
    #[test]
    fn lucia_has_her_body_again() {
        let mut own = of(&LUCIA_BODY);
        own.extend(of(&LUCIA_SKIN));
        own.extend(of(&[0x4653_283c]));
        let clothes = of(&[0x843b_3916, 0xc3a0_87dc, 0x5d85_91e7, 0x6539_db49]);
        // Mandy's person with the clothes; the same with a part of Lucia's body, from a scene.
        let mut save = of(&MANDY_BODY);
        save.extend(clothes.iter().copied());
        let mut both = save.clone();
        both.extend(of(&LUCIA_BODY[..2]));
        assert!(mandys_person(&save) && mandys_person(&both) && !mandys_person(&own));
        for outfit in [&save, &both] {
            let made = on_her_body(outfit, &own).unwrap();
            assert!(!mandys_person(&made) && lucias_body(&made));
            assert!(clothes.iter().all(|c| made.contains(c)));
            assert!(!made.iter().any(|p| p.0 == 0x4653_283c));
            assert_eq!(made.len(), LUCIA_BODY.len() + LUCIA_SKIN.len() + clothes.len());
        }
        // Her body not known, or hardly anything worn: her default look, as before.
        assert!(on_her_body(&save, &clothes).is_none());
        assert!(on_her_body(&of(&MANDY_BODY), &own).is_none());
        // In Mandy's own clothes: Lucia's everyday ones.
        let hers = of(&[0xec48_7e52, 0x9a93_3fc0, 0xbcb9_eef9, 0x4c86_26cc, 0xe043_fc8f]);
        let mut attire = of(&MANDY_BODY);
        attire.extend(hers.iter().copied());
        assert!(mandys_attire(&attire) && !mandys_attire(&save) && !mandys_attire(&both));
        let made = on_her_body(&attire, &own).unwrap();
        assert!(LUCIA_DAILY.iter().all(|c| made.contains(c)) && !hers.iter().any(|c| made.contains(c)));
        // Few clothes, most in no table: kept (filed fe26b72f and the like, 2026-12-19).
        let few = of(&[0x9d40_0001, 0x9d40_0002]);
        let mut scene = of(&MANDY_BODY);
        scene.extend(few.iter().copied());
        assert!(few.iter().all(|c| on_her_body(&scene, &own).unwrap().contains(c)));
    }

    /// A save made as anyone, in either place: the lead has their own body again with the clothes of the save, or
    /// their everyday ones where those are the character's, and nothing of the character is left.
    #[test]
    fn everyone_goes_back() {
        let clothes = [of(&[0x843b_3916, 0xc3a0_87dc, 0x5d85_91e7, 0x6539_db49]), JASON_DAILY[..5].to_vec()];
        let own = [[of(&LUCIA_BODY), of(&LUCIA_SKIN), of(&[0x4653_283c])].concat(), [of(&JASON_BODY), of(&[JASON_DAILY[6].0])].concat()];
        let daily = [&LUCIA_DAILY[..], &JASON_DAILY[..]];
        assert_eq!(crate::others::ALL.len(), crate::roster::offered().count());
        assert!(crate::roster::offered().all(|c| crate::others::ALL.iter().any(|o| o.key == c.2)));
        for lead in 0..settings::LEADS {
            // The lead's own are nobody else's.
            for mine in [&own[lead], &clothes[lead], &daily[lead].to_vec()] {
                assert!(someones(lead, mine).is_none() && mine.iter().all(|p| !crate::others::a_persons(p.0)));
            }
            for o in &crate::others::ALL {
                let garment = |c: u32| daily[lead].iter().any(|p| p.0 == c) || o.clothes.contains(&c) && !zrox::is_identity(c);
                let person = of(o.person);
                let save = [person.clone(), clothes[lead].clone()].concat();
                assert_eq!(someones(lead, &save).map(|w| w.key), Some(o.key), "{}", o.id);
                let (made, everyday) = on_own_body(lead, &save, &own[lead], garment).unwrap();
                assert!(!everyday && someones(lead, &made).is_none(), "{}", o.id);
                assert!(clothes[lead].iter().all(|c| made.contains(c)) && made.iter().all(|p| own[lead].contains(p) || clothes[lead].contains(p)), "{} {made:08x?}", o.id);
                assert!(LEADS[lead].own_body(&made), "{}", o.id);
                // In their own clothes, after a Reset Outfit.
                let theirs: Pieces = of(o.clothes).into_iter().filter(|p| garment(p.0)).collect();
                if theirs.len() < 3 {
                    continue;
                }
                let (made, everyday) = on_own_body(lead, &[person, theirs].concat(), &own[lead], garment).unwrap();
                assert!(everyday && daily[lead].iter().all(|c| made.contains(c)), "{}", o.id);
                assert!(made.iter().all(|p| own[lead].contains(p) || daily[lead].contains(p)), "{}", o.id);
            }
            // The lead's body not known, or hardly anything worn: their default look.
            let person = of(crate::others::ALL[0].person);
            assert!(on_own_body(lead, &[person.clone(), clothes[lead].clone()].concat(), &clothes[lead], |_| false).is_none());
            assert!(on_own_body(lead, &person, &own[lead], |_| false).is_none());
        }
        assert_eq!(someones(0, &of(&MANDY_LOOK)).map(|o| o.id), Some("mandy"));
        assert_eq!(name_of_key(crate::roster::MANDY), settings::character(0).name);
    }

    /// A save made as Andrea, as the game had it in a test of 2026-12-30: Lucia came back without a head.
    #[test]
    fn a_torso_that_is_not_only_hers() {
        let left = of(&[0xadb2_06b7, 0x9a20_772d, 0xdc8c_5595, 0xed03_0e9a, 0xedec_524e, 0xda9a_45cf, 0x776b_20b8, 0x72c8_3830, 0x6675_a3a8, 0x06be_d6f8]);
        let clothes = of(&[0x2cb6_e427, 0x4c86_26cc, 0x5d85_91e7]);
        let own = [of(&LUCIA_BODY), of(&LUCIA_SKIN)].concat();
        assert!(someones(0, &left).is_none() && lucias_body(&left) && only_shared(&left));
        let (made, _) = on_own_body(0, &[left, clothes.clone()].concat(), &own, |c| clothes.iter().any(|p| p.0 == c)).unwrap();
        assert!(!only_shared(&made) && own.iter().chain(&clothes).all(|p| made.contains(p)), "{made:08x?}");
        // Hers, and one with nothing of hers.
        assert!(!only_shared(&own) && !only_shared(&of(&[0x6675_a3a8, 0x9b09_8d4e])) && !only_shared(&clothes));
    }

    /// The exercise in a save made as anyone: the lead's level stays on them, but not a piece who played them has of
    /// their own there, unless the game's stats bear it out.
    #[test]
    fn the_exercise_goes_back() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let who = |id: &str| crate::others::ALL.iter().find(|o| o.id == id).unwrap();
        let clothes = [of(&[0x843b_3916, 0xc3a0_87dc, 0x5d85_91e7, 0x6539_db49]), JASON_DAILY[..5].to_vec()];
        let own = [[of(&LUCIA_BODY), of(&LUCIA_SKIN)].concat(), of(&JASON_BODY)];
        let daily = [&LUCIA_DAILY[..], &JASON_DAILY[..]];
        let back = |lead: usize, id: &str, piece: u32| {
            let garment = |c: u32| daily[lead].iter().any(|p| p.0 == c);
            // Also with the clothes of theirs, given back as the everyday ones.
            let theirs: Pieces = of(who(id).clothes).into_iter().filter(|p| lead == 0 || !crate::fitness::is_piece(lead, p.0)).collect();
            [clothes[lead].clone(), theirs].map(|worn| {
                let save = [of(who(id).person), of(&[piece]), worn].concat();
                let made = on_own_body(lead, &save, &own[lead], |c| garment(c) || !zrox::is_identity(c) && who(id).clothes.contains(&c)).unwrap().0;
                assert!(LEADS[lead].own_body(&made) && someones(lead, &made).is_none(), "{id}");
                made.iter().any(|p| p.0 == piece)
            })
        };
        // Jason's weight 2 is Chart Bachelor's own, and his muscle 3 Liquid Wilson's; Lucia has no level that is anyone's.
        for (id, piece, stats) in [("chart_bachelor", 0xac77_002e, (40, 80)), ("liquid_wilson", 0x01b5_8f25, (100, 40))] {
            assert_eq!(back(1, id, piece), [false; 2], "{id}: the stats not read");
            crate::fitness::tests::with_stats(1, 40, 40, || assert_eq!(back(1, id, piece), [false; 2], "{id}"));
            crate::fitness::tests::with_stats(1, stats.0, stats.1, || assert_eq!(back(1, id, piece), [true; 2], "{id}"));
            // On anyone else it is Jason's level.
            assert_eq!((back(1, "cal", piece), back(1, id, 0x1542_86cd)), ([true; 2], [true; 2]), "{id}");
        }
        assert_eq!((back(1, "drequan", 0x4515_b980), back(1, "drequan", 0xac77_002e)), ([false; 2], [true; 2]));
        for piece in [0xc91c_e06d, 0xf8be_3faf] {
            assert_eq!((back(0, "kat", piece), back(0, "kat", 0xe321_3548)), ([false; 2], [true; 2]));
        }
    }

    /// Everyone offered, in the place of the lead of their kind: a hairstyle, make-up or beard of their own by what stands for
    /// it, or one of the game's, with a level of the lead's exercise and the game's dirt in the same outfit. None takes
    /// another away, also when the game puts the outfit together again on that look; and the lead goes back with none of it.
    #[test]
    fn everyone_with_all_of_it() {
        use crate::fitness::tests::{at_level, with_the_one_picked};
        const PLAIN: u32 = 0x44e2_1c90;
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let is = crate::states::known_state;
        let clothes = [of(&[0x843b_3916, 0x4653_283c, 0x5d85_91e7, 0x6539_db49]), JASON_DAILY[..5].to_vec()];
        let own = [[of(&LUCIA_BODY), of(&LUCIA_SKIN)].concat(), [of(&JASON_BODY), of(&[JASON_DAILY[6].0])].concat()];
        let live = [vec![(0xb4b6_6455, PLAIN), (0x21bb_b052, PLAIN)], vec![(0x5fd3_31b9, PLAIN)]];
        let (levels, plain, games_hair) = ([0xe321_3548, 0x8595_c4c1], [0x9d40_f390, 0x3d95_302f], [0x1d01_3211, 0x02a9_c05c]);
        let (mut each, mut on_them) = (0, 0);
        for c in crate::roster::offered() {
            let lead = usize::from(c.3 == b'm');
            settings::PICKED.with(|p| p.set(if lead == 0 { [Some(c.0), None] } else { [None, Some(c.0)] }));
            let (mandy, looks) = (settings::mandy(lead), crate::looks::of(lead, c.2).unwrap());
            let person = crate::others::ALL.iter().find(|o| o.key == c.2).unwrap().person;
            // Their default look: their body, and what of their hair, make-up and beard is of no other of theirs.
            let used = |p: u32| {
                looks.hair.iter().any(|h| h.own == p || h.colour.iter().any(|x| x.0 == p)) || looks.makeup.iter().any(|m| m.own.iter().any(|x| x.0 == p)) || looks.beard.iter().any(|b| b.own.iter().any(|x| x.0 == p))
            };
            let mut worn: Pieces = if mandy { of(&MANDY_LOOK) } else { person.iter().filter(|p| looks.part(**p).is_none() && !is(**p)).map(|p| (*p, PLAIN)).collect() };
            if !mandy {
                let mut has = Vec::new();
                for (p, part) in looks.pieces.iter().filter(|p| !used(p.0)) {
                    if !has.contains(part) {
                        has.push(*part);
                        worn.push((*p, PLAIN));
                    }
                }
            }
            with_the_one_picked(lead, c.0, |theirs| {
                worn.extend(of(&[theirs]).into_iter().filter(|p| p.0 != 0));
                let (level, clothes, live) = (levels[lead], &clothes[lead], &live[lead]);
                let garment = |p: u32| clothes.iter().any(|c| c.0 == p);
                // As `merge_outfit` and `his_clothes` do.
                let made = |asked: &[(u32, u32)], whole: bool| {
                    let pieces = crate::states::without_state(asked, is);
                    let all = if lead == 1 {
                        let style = looks.on_him(&pieces, &worn, whole, |_| false).style;
                        assert_eq!(jasons_body(&pieces, &worn), whole, "{}", c.0);
                        his_pieces(Some(looks), &with_training(1, &worn, &pieces), &style, clothes)
                    } else {
                        let unknown: Pieces = pieces.iter().filter(|p| crate::fitness::kept(0, p.0)).copied().collect();
                        let (style, off) = if mandy {
                            (salon_style(&pieces, &worn, |_| false), Vec::new())
                        } else {
                            let on = looks.on(&pieces, &worn, whole, |_| false);
                            (on.style, on.off)
                        };
                        let base: Pieces = worn.iter().filter(|p| !off.contains(&p.0) && !zrox::is_wearable(p.0) && (!mandy || mandys(p.0))).copied().collect();
                        put_together(&base, &unknown, &style, clothes, mandy)
                    };
                    crate::states::with_live_state(lead, &crate::fitness::levelled(lead, all, true), live, &[], is)
                };
                let count = |all: &Pieces, p: u32| all.iter().filter(|a| a.0 == p).count();
                // What is asked for, and the pieces it is to put on them.
                let mut choices: Vec<(Vec<u32>, Vec<u32>)> = vec![(vec![], vec![]), (vec![games_hair[lead]], vec![games_hair[lead]])];
                if mandy {
                    // `OURS` is as she comes.
                    choices.push((vec![crate::mirror::OURS], vec![]));
                    choices.extend([(0x0c51_7518, 0xf7d5_f3de), (0xf95f_2035, 0x87d0_59e0), (0x1a13_788b, 0xa039_49f3), (0xf2dd_4d8d, 0x8833_040c)].map(|h| (vec![h.0], vec![h.1])));
                } else {
                    choices.extend(looks.hair.iter().map(|h| (vec![h.stand], vec![h.own])));
                    choices.extend(looks.makeup.iter().map(|m| (vec![m.face], m.own.iter().map(|p| p.0).collect())));
                    choices.extend(looks.beard.iter().map(|b| (crate::looks::kit(b.stand).unwrap().pieces.to_vec(), b.own.iter().map(|p| p.0).collect())));
                    // A hairstyle and a make-up, or a beard, of their own together.
                    if let (Some(h), Some((face, own))) = (looks.hair.first(), looks.makeup.first().map(|m| (vec![m.face], m.own)).or(looks.beard.first().map(|b| (crate::looks::kit(b.stand).unwrap().pieces.to_vec(), b.own)))) {
                        choices.push(([vec![h.stand], face].concat(), [vec![h.own], own.iter().map(|p| p.0).collect()].concat()));
                    }
                }
                for (ask, want) in &choices {
                    for now in [level, plain[lead]] {
                        at_level(lead, now);
                        let body: &[u32] = if lead == 0 { &LUCIA_BODY } else { &JASON_BODY };
                        let body: Vec<u32> = body.iter().copied().filter(|p| *p != 0x8595_c4c1).collect();
                        // On the lead's own body, but for a hairstyle that is also of Jason's story: that one goes on by the barber's alone.
                        let whole = !ask.contains(&0xe2e1_e38b);
                        let on = if whole { of(&body) } else { worn.clone() };
                        let asked = [on, of(&[now]), of(ask), clothes.clone(), of(&[0xb0b0_c1e7])].concat();
                        let all = made(&asked, whole);
                        let said = format!("{} {ask:08x?} {now:08x}: {all:08x?}", c.0);
                        assert!(want.iter().all(|p| count(&all, *p) == 1), "{said}");
                        assert!(clothes.iter().chain(live).all(|p| all.contains(p)) && !all.iter().any(|p| body.contains(&p.0) && !worn.contains(p)), "{said}");
                        assert!(ask.iter().all(|p| want.contains(p) || worn.iter().any(|w| w.0 == *p) || count(&all, *p) == 0), "{said}");
                        // One level at most, and at the plain one what they have of their own there.
                        let shapes: Vec<u32> = all.iter().map(|p| p.0).filter(|p| crate::fitness::is_piece(lead, *p) || *p == theirs).collect();
                        assert_eq!(shapes, if now == level { vec![level] } else { [theirs].into_iter().filter(|p| *p != 0).collect() }, "{said}");
                        assert!(crate::states::holds_live(lead, &all, live, is) && crate::fitness::holds_level(lead, &all, true), "{said}");
                        // Put together by the game on that look: the same.
                        assert!(same_pieces(&made(&all, false), &all), "{said} then {:08x?}", made(&all, false));
                        // And back.
                        let back = on_own_body(lead, &crate::states::without_state(&all, is), &own[lead], garment).unwrap().0;
                        let back = crate::states::with_live_state(lead, &back, live, &[], is);
                        let mine = |p: &(u32, u32)| own[lead].contains(p) || clothes.contains(p) || live.contains(p) || p.0 == level && now == level;
                        assert!(own[lead].iter().chain(clothes).chain(live).filter(|p| p.0 != ANKLE_MONITOR).all(|p| back.contains(p)), "{said} back {back:08x?}");
                        assert!(back.iter().all(mine) && (now != level || count(&back, level) >= 1), "{said} back {back:08x?}");
                        each += 1;
                    }
                }
                on_them += 1;
            });
        }
        settings::PICKED.with(|p| p.set([None; settings::LEADS]));
        assert_eq!(on_them, 308);
        assert!(each > 1200, "{each}");
    }

    /// What a trained lead leaves on another body is no part of someone else: neither Lucia's exercise nor Jason's.
    #[test]
    fn the_exercise_is_nobodys() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        crate::fitness::tests::with_cal(|| {
            let cal = crate::fitness::tests::cals_look();
            for piece in [0x1542_86cd, 0x3d95_302f, 0x8595_c4c1, 0xac77_002e] {
                let on_him = [cal.clone(), of(&[piece])].concat();
                assert!(someone_elses(&on_him, &cal).is_empty() && !jasons_body(&on_him, &cal), "{piece:08x}");
            }
        });
    }

    /// The removal line, of either lead and anyone.
    #[test]
    fn whose_body_is_on_record() {
        assert_eq!(whose_body("Lucia", true, None), "Lucia's own: a save made now is clean, and the mod can be removed after it");
        assert_eq!(whose_body("Lucia", false, Some("Mandy")), "still Mandy's: do not remove the mod yet; change Lucia's clothes at the wardrobe");
        assert_eq!(whose_body("Jason", true, Some("Cal")), "Jason's with Cal's in it: do not remove the mod yet; change Jason's clothes at the wardrobe");
    }

    /// The game's dirt on whoever is in either place: each lead's own levels are the game's.
    #[test]
    fn the_dirt_of_both() {
        const PLAIN: u32 = 0x44e2_1c90;
        let is = crate::states::known_state;
        let look = of(&[0x1111_0001, 0x2222_0002]);
        for (index, name, key, hers, others) in [(0, "Lucia", LUCIA_KEY, 0xb4b6_6455, 0x5fd3_31b9), (1, "Jason", JASON_KEY, 0x5fd3_31b9, 0xb4b6_6455)] {
            let lead = Lead::new(index, name, key);
            let live = vec![(hers, PLAIN)];
            // Made ahead, so that the scene of the other tests is left alone.
            MAKING_AHEAD.with(|m| m.set(true));
            let all = lead.states_of(look.clone(), Some(&live), &[(0xb0b0_c1e7, PLAIN), (hers, PLAIN)], true, false);
            MAKING_AHEAD.with(|m| m.set(false));
            assert_eq!(all, [look.clone(), live.clone(), vec![(0xb0b0_c1e7, PLAIN)]].concat());
            assert!(crate::states::holds_live(index, &all, &live, is) && !crate::states::holds_live(index, &all, &[], is));
            assert!(crate::states::holds_live(index, &[look.clone(), vec![(others, PLAIN)]].concat(), &[], is));
        }
    }

    /// Her own clothes, picked one by one or worn with a shirt over her whole look: the rule of the character's
    /// own outfit holds for both, so it is not asked on her own body, and nothing else takes them off.
    #[test]
    fn her_own_clothes_stay_on() {
        let clothes = [0x00f9_06ae, 0xf7b4_7268, 0x2bef_8f94];
        let (nails, shirt) = (0xec48_7e52, 0x4653_283c);
        let look = of(&[&clothes[..], &[nails, 0xe043_fc8f, 0xbcb9_eef9, 0x4c86_26cc, 0x9a93_3fc0]].concat());
        let picked = of(&[&clothes[..], &[nails]].concat());
        let with_shirt = [look.clone(), of(&[shirt])].concat();
        for asked in [picked, with_shirt] {
            assert!(own_attire(&asked, &look) && own_stays(false, true));
            // Her garments are clothing by the tables, so there is something to put together.
            assert!(clothes.iter().all(|c| zrox::is_wearable(*c)));
            // No ankle monitor is added to it, and none of its pieces is lost with the story's one gone.
            for monitor in [None, Some(false), Some(true)] {
                assert_eq!(as_the_story(asked.clone(), false, monitor), asked);
            }
        }
        assert!(zrox::is_wearable(shirt));
        // On Lucia's own body it is still not hers to wear, but since a Reset Outfit.
        assert!(!own_stays(false, false) && own_stays(true, false));
        // Her nails are no person's, make-up's or state's piece: they go on with the clothes.
        assert!(!mandys(nails) && style::part(nails).is_none() && !crate::states::known_state(nails));
    }

    /// The same of a man: his own clothes are told (`his_attire`), and are garments as Jason's are, his person not among
    /// them.
    #[test]
    fn his_own_clothes_stay_on() {
        let cal = of(&[0x4fd4_2898, 0x7333_67a8, 0x53a7_5c53]);
        // Cal's, by the game's slots: a shirt, trousers and shoes.
        let clothes = of(&[0x7718_f5f5, 0xb984_d559, 0x0859_3512]);
        let look = [&cal[..], &clothes].concat();
        assert!(his_attire(&look, &look) && own_stays(false, true));
        assert_eq!(his_pieces(None, &cal, &[], &clothes), look);
    }

    /// Mandy's lipstick stays with Lucia's clothes unless a make-up has lips.
    #[test]
    fn her_lipstick_stays_with_lucias_clothes() {
        let mut worn = of(&MANDY_BODY);
        worn.extend(of(&[0x4f8b_73eb, 0x4ede_6da6, 0x5821_a41a, MANDY_LIPSTICK, 0x9a93_3fc0, 0xec48_7e52]));
        let base: Pieces = worn.iter().filter(|p| !zrox::is_wearable(p.0) && mandys(p.0)).copied().collect();
        assert_eq!(base.len(), worn.len() - 2);
        let clothes = of(&[0x4653_283c, 0x5d85_91e7]);
        let count = |all: &Pieces, c: u32| all.iter().filter(|p| p.0 == c).count();
        let make = |makeup: &[u32]| {
            let asked: Pieces = base.iter().chain(&clothes).copied().chain(of(makeup)).collect();
            let all = put_together(&base, &[], &salon_style(&asked, &worn, |_| false), &clothes, true);
            assert!([0x4ede_6da6, 0x5821_a41a, 0x8ee4_1e40].iter().all(|c| count(&all, *c) == 1));
            all
        };
        for hers in [&[][..], &[crate::mirror::MAKEUP], &[0xdd9c_f41b]] {
            assert_eq!(count(&make(hers), MANDY_LIPSTICK), 1, "{hers:08x?}");
        }
        assert!(same_pieces(&make(&[]), &[base.clone(), clothes.clone()].concat()));
        for makeup in [0xcd31_8bac, 0xf40e_f51f] {
            let all = make(&[makeup]);
            assert_eq!((count(&all, MANDY_LIPSTICK), count(&all, makeup)), (0, 1));
        }
        // Reset Hair leaves the make-up out.
        let asked = [base.clone(), of(&[0xcd31_8bac]), clothes.clone()].concat();
        let reset = salon_style(&asked, &worn, |c| c == 0xcd31_8bac);
        assert_eq!(count(&put_together(&base, &[], &reset, &clothes, true), MANDY_LIPSTICK), 1);
        // A story outfit's own lipstick wins.
        let story = put_together(&base, &[], &of(&[0x9880_cfa1, 0xf113_08d5]), &clothes, true);
        assert_eq!((count(&story, MANDY_LIPSTICK), count(&story, 0xf113_08d5)), (0, 1));
        // Another of her looks: not carried over.
        let other: Pieces = base.iter().filter(|p| p.0 != MANDY_LIPSTICK).copied().collect();
        assert_eq!(count(&put_together(&other, &[], &of(&[MANDY_LIPSTICK]), &clothes, true), MANDY_LIPSTICK), 0);
    }

    /// Her lipstick is make-up, not a state, garment or story piece.
    #[test]
    fn her_lipstick_is_not_lucias() {
        let garment = 0x4653_283c;
        assert_eq!(style::part(MANDY_LIPSTICK), Some(style::Part::Lipstick));
        assert!(!crate::states::known_state(MANDY_LIPSTICK) && !zrox::is_wearable(MANDY_LIPSTICK));
        assert!(!story_piece(MANDY_LIPSTICK, &[]) && !story_piece(MANDY_LIPSTICK, &of(&MANDY_CLOTHES)));
        assert_eq!(everyday(&of(&[MANDY_LIPSTICK, garment]), &[]), LUCIA_DAILY.to_vec());
        let live = of(&[0x21bb_b052, 0xb4b6_6455]);
        let is = crate::states::known_state;
        let all = crate::states::with_live_state(0, &of(&[MANDY_LIPSTICK, garment]), &live, &[], is);
        assert_eq!(all, [of(&[MANDY_LIPSTICK, garment]), live].concat());
        // With the mod off, Lucia on her own body has none of it.
        let own = [of(&LUCIA_BODY), of(&LUCIA_SKIN)].concat();
        let hers = [0xec48_7e52, 0x9a93_3fc0, 0xbcb9_eef9, 0x4c86_26cc, 0xe043_fc8f];
        for clothes in [&[garment, 0x5d85_91e7][..], &hers] {
            let save = [of(&MANDY_BODY), of(&[MANDY_LIPSTICK, 0x4ede_6da6, 0x5821_a41a]), of(clothes)].concat();
            let made = on_her_body(&save, &own).unwrap();
            assert!(lucias_body(&made) && made.iter().all(|p| style::part(p.0).is_none() || own.contains(p)), "{made:08x?}");
        }
        // Another partner: it is known as hers and left out.
        for c in crate::roster::ALL.iter().filter(|c| c.2 != crate::roster::MANDY) {
            assert!(crate::roster::anothers(c.2, MANDY_LIPSTICK), "{}", c.0);
        }
    }

    /// Other partners' lists are unchanged.
    #[test]
    fn the_others_lipsticks_are_as_before() {
        let clothes = of(&[0x4653_283c]);
        for p in &crate::people::ALL {
            let base = of(p.own);
            for style in [of(&[]), of(&[0xcd31_8bac]), of(&[0x1d01_3211, 0xf40e_f51f]), of(&[0xf113_08d5])] {
                let (person, rest): (Pieces, Pieces) = base.iter().copied().partition(|p| zrox::is_identity(p.0));
                let before: Pieces = rest.iter().chain(person.iter()).filter(|p| !style::gives_way(0, p.0, &style)).chain(style.iter()).chain(clothes.iter()).copied().collect();
                assert_eq!(put_together(&base, &[], &style, &clothes, false), before, "{}", p.id);
            }
        }
    }

    fn composed(state: u32, id: u32, filed: u32) -> Composed {
        let mut bytes = Box::new([0; 16]);
        bytes[..4].copy_from_slice(&id.to_le_bytes());
        bytes[4..8].copy_from_slice(&filed.to_le_bytes());
        bytes[8] = 3;
        Composed { state, bytes }
    }

    /// Only a look with the game's content under another id is not given to the game.
    #[test]
    fn which_look_is_the_games() {
        assert!(composed(1, 5, 10).is_the_games(101, 10));
        assert!(!composed(1, 101, 10).is_the_games(101, 10));
        assert!(!composed(1, 5, 10).is_the_games(101, 11));
        assert!(!composed(1, 5, 0).is_the_games(101, 0));
    }

    /// 200 outfits looked at, each with a copy of her: no more than three states are kept. Then a copy in
    /// an earlier one is given what she wears now, made ours once. (One test: the lists are shared.)
    #[test]
    fn looking_at_outfits_keeps_no_states() {
        let lead = Lead::new(0, "Lucia", LUCIA_KEY);
        let left = |i: u32| (of(&[i]), i + 1000, (i, i + 1000, 1), Some(composed(i, i + 5000, i + 1000)));
        let mut states: Vec<u32> = Vec::new();
        for i in 1..=200u32 {
            let back = given_back(&mut RETIRED[0].lock().unwrap());
            states.retain(|s| !back.contains(s));
            states.push(i);
            LEFT[0].lock().unwrap().insert(i + 1000);
            lead.leave(Some(left(i)));
            assert!(states.len() <= 3 && states.contains(&i));
            let copy = [i + 100, i + 1000, 3];
            assert_eq!(lead.theirs_now(copy.as_ptr() as u64), Some(copy.as_ptr() as u64));
        }
        assert!(lead.merge_made.lock().unwrap().is_empty());
        let earlier = [101u32, 1001, 3];
        let now = lead.theirs_now(earlier.as_ptr() as u64).unwrap() as usize;
        assert_eq!(mem::u32(now + 4), Some(1200));
        assert_eq!(lead.theirs_now(earlier.as_ptr() as u64), Some(now as u64));
        assert_eq!(lead.same_content(1200, false), Some(now));
        assert_eq!(lead.merge_made.lock().unwrap().len(), 1);
        // Given to the game: its state is never given back.
        lead.leave(None);
        assert!(!RETIRED[0].lock().unwrap().contains(&200));
        let other = [7u32, 77, 3];
        assert_eq!(lead.theirs_now(other.as_ptr() as u64), None);
    }

    /// State 4 was given back as one of the oldest: its number is another look's by the next time.
    #[test]
    fn a_state_given_back_is_forgotten() {
        let retired = Mutex::new(vec![4, 9]);
        still_ours(&retired, &[7, 8, 9]);
        assert_eq!(*retired.lock().unwrap(), [9]);
    }

    /// On Mandy's own model only an outfit she has worn is used again, for the same pieces in order.
    #[test]
    fn which_outfit_is_used_again() {
        let lead = Lead::new(0, "Lucia", LUCIA_KEY);
        lead.other.store(crate::roster::MANDY, Relaxed);
        lead.status.store(READY, Relaxed);
        lead.other_number.store(3853, Relaxed);
        assert!(lead.body_theirs());
        let pieces: Pieces = vec![(11, 1), (12, 2)];
        // Made ahead for a scene, not worn yet.
        lead.merge_content.lock().unwrap().push((pieces.clone(), 101));
        assert_eq!(lead.made_before(&pieces, true), None);
        lead.merge_content.lock().unwrap().push((pieces.clone(), 102));
        lead.merge_made.lock().unwrap().push(((1, 2, 3), 102));
        assert_eq!(lead.made_before(&pieces, true), Some(102));
        assert_eq!(lead.made_before(&pieces, false), None);
        assert_eq!(lead.made_before(&[(12, 2), (11, 1)], true), None);
        assert_eq!(lead.made_before(&[(11, 1), (12, 3)], true), None);
        lead.merge_stale.store(true, Relaxed);
        assert_eq!(lead.made_before(&pieces, true), None);
    }

    /// 1.3.3: what the game put together is compared as a set of pieces, not in order.
    #[test]
    fn the_same_pieces_in_any_order() {
        let a = of(&[0x9342_c964, 0xe0a5_3c0f, 0x843b_3916]);
        let b = of(&[0x843b_3916, 0x9342_c964, 0xe0a5_3c0f]);
        assert!(same_pieces(&a, &b));
        assert!(same_pieces(&a, &[b.clone(), of(&[0x843b_3916])].concat()));
        assert!(!same_pieces(&a, &b[..2]));
        assert!(!same_pieces(&a, &[(0x9342_c964, 0x44e2_1c90), (0xe0a5_3c0f, 0x44e2_1c90), (0x843b_3916, 0x1e2f_0834)]));
        assert!(!same_pieces(&[], &[]));
    }

    /// 1.3.3: the salon's outfit on Mandy's body stays; one with Lucia's body or skin, or without
    /// Mandy's body, does not.
    #[test]
    fn which_outfit_of_the_game_stays() {
        let base = of(&MANDY_BODY);
        let clothes = of(&[0xe0a5_3c0f, 0xca1f_c812, 0x843b_3916]);
        let none = |_: u32| false;
        // Lucia's clothes on Mandy's body, a new hair and the salon's dark brown (one of Lucia's
        // face pieces too) in place of three of hers.
        let mut salon: Pieces = base[3..].iter().chain(clothes.iter()).copied().collect();
        salon.extend(of(&[0x0060_fe0e, 0xafa8_b4c2]));
        assert!(style::part(0xafa8_b4c2).is_some() && LUCIA_FACE.contains(&0xafa8_b4c2));
        assert_eq!(game_look_unfit(&salon, &base, none), None);
        // Mandy's own pieces that are Lucia's face pieces too.
        assert!(base.iter().any(|b| LUCIA_FACE.contains(&b.0)));
        assert_eq!(game_look_unfit(&base, &base, none), None);
        // Lucia's body, her skin, her other skin.
        assert!(game_look_unfit(&[salon.clone(), of(&LUCIA_BODY[..1])].concat(), &base, none).is_some());
        assert!(game_look_unfit(&[salon.clone(), of(&LUCIA_SKIN[..1])].concat(), &base, none).is_some());
        assert!(game_look_unfit(&[salon.clone(), of(&[0x1234_5678])].concat(), &base, |c| c == 0x1234_5678).is_some());
        // Clothes with no body under them, and a body not known.
        assert!(game_look_unfit(&[base[..10].to_vec(), clothes.clone()].concat(), &base, none).is_some());
        assert!(game_look_unfit(&salon, &[], none).is_some());
    }

    const PLAIN: u32 = 0x44e2_1c90;
    const RUN: u32 = 0xa84f_7441;

    /// Every way of making a list ends with the game's current states; a scene's dirt stays on its
    /// outfit only.
    #[test]
    fn the_games_states_in_every_list() {
        let is = crate::states::is_state;
        let lucia = Lead::new(0, "Lucia", LUCIA_KEY);
        let person = of(&MANDY_BODY[..6]);
        let clothes = of(&[0xe0a5_3c0f, 0xca1f_c812, 0x843b_3916]);
        let live: Pieces = vec![(0xb4b6_6455, PLAIN), (0x0159_f203, PLAIN), (0x21bb_b052, RUN)];
        let made: Pieces = person.iter().chain(clothes.iter()).copied().collect();
        let with_live: Pieces = made.iter().chain(live.iter()).copied().collect();
        // A scene's outfit with its own dirt.
        let scene = vec![(0xb0b0_c1e7, PLAIN), (0xfcc0_71c8, PLAIN)];
        let mut asked: Pieces = of(&LUCIA_BODY[..2]).into_iter().chain(clothes.iter().copied()).collect();
        asked.extend(scene.iter().copied());
        asked.push((0xc043_efd4, PLAIN));
        assert!(crate::states::without_state(&asked, is).iter().all(|p| !is(p.0)));
        // The game's outfit: her states, then the scene's.
        let all = lucia.states_of(made.clone(), Some(&live), &asked, true, false);
        assert_eq!(all, [with_live.clone(), scene.clone()].concat());
        assert_eq!(*SCENE[0].lock().unwrap(), scene);
        // Put together during the scene: the scene's dirt stays; old levels do not.
        let rebuilt: Pieces = made.iter().chain(&[(0xb0b0_c1e7, PLAIN), (0xc043_efd4, PLAIN), (0x21bb_b052, PLAIN)]).copied().collect();
        let all = lucia.states_of(made.clone(), Some(&live), &rebuilt, false, false);
        assert_eq!(all, [with_live.clone(), vec![(0xb0b0_c1e7, PLAIN)]].concat());
        // Everyday clothes instead: none of the scene's.
        assert_eq!(lucia.states_of(made.clone(), Some(&live), &asked, true, true), with_live);
        assert!(SCENE[0].lock().unwrap().is_empty());
        // Another outfit without it: the scene is over.
        lucia.states_of(made.clone(), Some(&live), &clothes, true, false);
        assert_eq!(lucia.states_of(made.clone(), Some(&live), &rebuilt, false, false), with_live);
        // Made ahead: nothing changes.
        lucia.states_of(made.clone(), Some(&live), &asked, true, false);
        MAKING_AHEAD.with(|m| m.set(true));
        lucia.states_of(made.clone(), Some(&live), &clothes, true, false);
        MAKING_AHEAD.with(|m| m.set(false));
        assert_eq!(*SCENE[0].lock().unwrap(), scene);
        // Made again after a mend: none of the scene's, asked for with it or not.
        CLEANING.with(|c| c.set(true));
        assert_eq!(lucia.states_of(made.clone(), Some(&live), &asked, true, false), with_live);
        CLEANING.with(|c| c.set(false));
        assert!(SCENE[0].lock().unwrap().is_empty());
        lucia.states_of(made.clone(), Some(&live), &asked, true, false);
        // No states: no dirt.
        assert_eq!(lucia.states_of(made.clone(), Some(&[]), &clothes, true, false), made);
        // States not readable.
        assert_eq!(lucia.states_of(made.clone(), None, &asked, true, false), made);
        // Jason's states the same way.
        let jason = Lead::new(1, "Jason", JASON_KEY);
        let his = vec![(0x9920_ad2a, PLAIN)];
        assert_eq!(jason.states_of(made.clone(), Some(&his), &clothes, true, true), [made.clone(), his].concat());
        // The mod off.
        let mut own = of(&LUCIA_BODY);
        own.extend(of(&LUCIA_SKIN));
        let mut save = of(&MANDY_BODY);
        save.extend(clothes.iter().copied());
        save.push((0xc043_efd4, PLAIN));
        let body = on_her_body(&crate::states::without_state(&save, is), &own).unwrap();
        assert!(!body.iter().any(|p| is(p.0)));
        let all = lucia.states_of(body.clone(), Some(&live), &save, true, false);
        assert_eq!(all, [body, live.clone()].concat());
        // A look holds the current states, or not.
        assert!(crate::states::holds_live(0, &with_live, &live, is));
        assert!(!crate::states::holds_live(0, &with_live, &[], is));
        // Keys differ by states.
        assert_eq!(crate::states::signature(&[]), 0);
        assert_ne!(crate::states::signature(&live), crate::states::signature(&live[..2]));
    }

    /// Dirt and make-up are never taken as story pieces.
    #[test]
    fn dirt_is_no_story_piece() {
        let worn = of(&MANDY_BODY);
        let story = 0x8af2_7f50;
        assert!(story_piece(story, &worn));
        for p in [0xb0b0_c1e7, 0xfcc0_71c8, 0xc043_efd4, 0x21bb_b052] {
            assert!(!story_piece(p, &worn), "{p:08x}");
        }
        let outfit = of(&[story, 0xb0b0_c1e7, 0x21bb_b052]);
        let daily = everyday(&outfit, &worn);
        assert!(daily.iter().any(|p| p.0 == story) && !daily.iter().any(|p| crate::states::is_state(p.0)));
    }

    /// Without the files in, the ped shown keeps its turn.
    #[test]
    fn the_shown_ped_keeps_its_turn() {
        let (look, player, shown) = (0x7000, 0x2_6268_86c0u64, 0x2_6269_46c0u64);
        let at = std::time::Instant::now();
        // Only looked at: kept, its files in or not, and never the player's.
        for loaded in [false, true] {
            let mut last = Some((look, shown, at));
            assert!(shown_turn(&mut last, look, loaded, player).is_some_and(|l| only_shown(l.1, player)));
            assert_eq!(last, Some((look, shown, at)));
        }
        // The ped shown has become the player: hers, and used up once the files are in.
        let mut last = Some((look, player, at));
        assert!(shown_turn(&mut last, look, false, player).is_some_and(|l| !only_shown(l.1, player)));
        assert_eq!(last, Some((look, player, at)));
        assert!(shown_turn(&mut last, look, true, player).is_some());
        assert_eq!(last, None);
        // Another look's: dropped.
        for loaded in [false, true] {
            let mut last = Some((0x7100, shown, at));
            assert_eq!(shown_turn(&mut last, look, loaded, player), None);
            assert_eq!(last, None);
        }
        // Nothing shown.
        let mut last = None;
        assert_eq!(shown_turn(&mut last, look, false, player), None);
    }

    /// What she wears stays held while others are looked at, and goes once she wears another.
    #[test]
    fn what_she_wears_stays_held() {
        let (hers, seen, before, ahead) = (0x7000, 0x7100, 0x7200, [0x7300]);
        assert!(stays_held(hers, seen, hers, &ahead) && stays_held(seen, seen, hers, &ahead));
        assert!(stays_held(ahead[0], seen, hers, &ahead));
        assert!(!stays_held(before, seen, hers, &ahead));
        assert!(!stays_held(hers, seen, seen, &ahead));
    }

    /// What is let go of is not left among the looks made ahead, of that lead alone.
    #[test]
    fn a_look_let_go_is_not_kept_ahead() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let leads = [Lead::new(0, "Lucia", LUCIA_KEY), Lead::new(1, "Jason", JASON_KEY)];
        let (dirty, clean) = (0x00de_ad10, 0x00de_ad20);
        for lead in &leads {
            lead.merge_content.lock().unwrap().extend([(vec![(0x0bad_d127, 1)], dirty), (vec![(0x0c1e_a127, 1)], clean)]);
            AHEAD[lead.index].lock().unwrap().extend([(1, 1, dirty), (2, 1, clean)]);
        }
        let ahead = |lead: usize| AHEAD[lead].lock().unwrap().iter().map(|a| a.2).filter(|l| [dirty, clean].contains(l)).collect::<Vec<_>>();
        assert_eq!(leads[1].forget(|_, p| p.iter().any(|p| p.0 == 0x0bad_d127)), 1);
        assert_eq!((ahead(0), ahead(1)), (vec![dirty, clean], vec![clean]));
        for lead in &leads {
            AHEAD[lead.index].lock().unwrap().retain(|a| ![dirty, clean].contains(&a.2));
        }
    }

    /// The ped shown is told for whoever is in a lead's place, each lead's apart, also where the salon's style does not go
    /// on them: what is looked at there is not the lead's.
    #[test]
    fn the_ped_shown_is_told_for_each_lead() {
        let _held = crate::waist::SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!for_the_shown(0) && !for_the_shown(1));
        with_reset(1, |r| r.beside = true);
        assert!(for_the_shown(1) && !for_the_shown(0) && with_reset(1, |r| !r.shown));
        drop(Shown(1));
        assert!(!for_the_shown(1));
        with_reset(0, |r| r.shown = true);
        assert!(for_the_shown(0) && !for_the_shown(1));
        drop(Shown(0));
        assert!(!for_the_shown(0));
    }

    /// The ped shown does not take the player's turn.
    #[test]
    fn the_ped_shown_leaves_the_players_turn() {
        let ours = 0x7000;
        // The same outfit: still due.
        assert!(still_due(Some(ours), ours, true));
        // Another, or for the player: not.
        assert!(!still_due(Some(0x7100), ours, true));
        assert!(!still_due(Some(ours), ours, false));
        // Nothing due.
        assert!(!still_due(None, ours, true));
    }

    /// A scene's copy never gets a look without its files while another has them.
    #[test]
    fn a_copy_gets_a_look_with_its_files() {
        let looks = [0x7000, 0x7100, 0x7200, 0x7300];
        let with = |ready: &[u64]| copy_choice(looks, |l| ready.contains(&l));
        assert_eq!(with(&looks), Some(0));
        assert_eq!(with(&looks[1..]), Some(1));
        assert_eq!(with(&looks[2..]), Some(2));
        assert_eq!(with(&looks[3..]), Some(3));
        assert_eq!(with(&[]), None);
        // One that is not to be had is never asked about.
        assert_eq!(copy_choice([0x7000, 0, 0, 0x7300], |l| l != 0x7000), Some(3));
    }

    /// The game's own she wears goes before the look of ours last on her, also in another content
    /// when it was left on her.
    #[test]
    fn a_copy_gets_what_she_wears_before_an_older_look() {
        assert!(games_serves(8, 8, false));
        assert!(games_serves(7, 8, true));
        assert!(!games_serves(7, 8, false));
        assert!(!games_serves(0, 0, true));
        let (wanted, games, worn, picked) = (0x7000, 0x7100, 0x7200, 0x7300);
        assert_eq!(copy_choice([wanted, games, worn, picked], |l| l != wanted), Some(1));
    }

    /// The first outfit after a load left as the game's: a scene still gets it, `merge_stale` or not.
    #[test]
    fn what_was_left_on_her_after_a_load_is_not_dropped() {
        // Jason's lists, which no other test uses.
        let lead = Lead::new(1, "Jason", JASON_KEY);
        lead.merge_stale.store(true, Relaxed);
        let pieces = of(&[1]);
        lead.leave(Some((pieces, 1001, (1, 1001, 0), Some(composed(1, 5001, 1001)))));
        lead.settle();
        let now = lead.merge_current.load(Relaxed);
        assert_eq!(mem::u32(now + 4), Some(1001));
        // And it is made ours at once, without a scene asking for it; the next ones wait for that.
        let left = |filed: u32| {
            NONE_WHY[1].store(NONE_SAME, Relaxed);
            *SAME_SEEN[1].lock().unwrap() = Some((of(&[filed]), filed, (filed, filed, 0), Some(composed(filed, filed + 4000, filed))));
            let asked = [filed + 5000, filed, 3];
            assert!(lead.game_look_left(asked.as_ptr() as u64, &of(&[filed]), true, false).is_some_and(|l| l.is_none()));
            mem::u32(lead.merge_current.load(Relaxed) + 4)
        };
        assert_eq!(left(1002), Some(1002));
        lead.merge_stale.store(false, Relaxed);
        assert_eq!(left(1003), Some(1002));
    }

    /// A lead is said to be built in what they are given.
    #[test]
    fn what_a_lead_is_built_in() {
        assert_eq!(built_in(true, 0x7000, false), BUILT_IN_WORN);
        for (clothes, current, stale) in [(false, 0x7000, false), (true, 0, false), (true, 0x7000, true)] {
            assert!(built_in(clothes, current, stale).starts_with("in the look picked: "));
        }
    }

    /// The last try without files is waited for, until they are in or another look is worn.
    #[test]
    fn a_look_without_its_files_is_waited_for() {
        assert_eq!(next_try(12, || false, || true), Try::Put);
        assert_eq!(next_try(2, || false, || true), Try::Put);
        for left in [1, 0] {
            assert_eq!(next_try(left, || false, || true), Try::Wait);
            assert_eq!(next_try(left, || true, || true), Try::Put);
            // Another look, another session or the mod off: the game is not even asked.
            assert_eq!(next_try(left, || unreachable!(), || false), Try::Drop);
        }
    }

    /// The same outfit on the ped shown, whoever put it together.
    #[test]
    fn the_same_outfit_from_the_ped_shown() {
        let look = |id: u32, filed: u32| {
            let mut b = [0u8; 12];
            b[..4].copy_from_slice(&id.to_le_bytes());
            b[4..8].copy_from_slice(&filed.to_le_bytes());
            b[8..].copy_from_slice(&0xff0f_0403u32.to_le_bytes());
            b
        };
        // Same content, other number.
        assert!(same_but_for_id(&look(0x4c4e_183c, 0x8d88_248f), &look(0x0bf8_0d0d, 0x8d88_248f)));
        // Another outfit, and none.
        assert!(!same_but_for_id(&look(0x4c4e_183c, 0x3210_691e), &look(0x4c4e_183c, 0x8d88_248f)));
        assert!(!same_but_for_id(&[0; 12], &[0; 12]));
    }

    /// The game's outfit goes on first while ours has no files.
    #[test]
    fn the_games_outfit_goes_on_first() {
        const PLAIN: u32 = 0x44e2_1c90;
        let of = |c: &[u32]| c.iter().map(|c| (*c, PLAIN)).collect::<Pieces>();
        let with = |p: &Pieces, more: &[u32]| p.iter().copied().chain(of(more)).collect::<Pieces>();
        let base = of(&MANDY_BODY[..6]);
        let garment = LUCIA_DAILY.iter().map(|p| p.0).find(|c| zrox::is_wearable(*c)).unwrap();
        let other = LUCIA_DAILY.iter().map(|p| p.0).filter(|c| zrox::is_wearable(*c)).nth(1).unwrap();
        let none = |_: u32| false;
        let asked = with(&base, &[garment]);
        // Ours is the game's plus her training.
        let made = with(&asked, &[0x595d_fcfc]);
        assert!(games_goes_first(&asked, &made, &base, none, none, garments));
        // The ankle monitor and order do not matter.
        assert!(games_goes_first(&with(&asked, &[ANKLE_MONITOR]), &made, &base, none, none, garments));
        assert!(games_goes_first(&asked, &made.iter().rev().copied().collect::<Pieces>(), &base, none, none, garments));
        // Other clothes: no.
        assert!(!games_goes_first(&asked, &with(&base, &[other]), &base, none, none, garments));
        // Lucia's own body, or none: no.
        assert!(!games_goes_first(&with(&asked, &[LUCIA_BODY[0]]), &made, &base, none, none, garments));
        assert!(!games_goes_first(&asked, &made, &[], none, none, garments));
        assert!(!games_goes_first(&of(&[garment]), &made, &base, none, none, garments));
        // "Mandy Default" and reset pieces stay as they were.
        assert!(!games_goes_first(&with(&asked, &[crate::mirror::OURS]), &made, &base, none, none, garments));
        assert!(!games_goes_first(&with(&asked, &[0x1234_5678]), &made, &base, |c| c == 0x1234_5678, none, garments));
    }
}
