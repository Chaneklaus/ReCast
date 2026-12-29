//! 1.4.0, GitHub issue #6: the game's exercise shows on Mandy's body as it does on Lucia's.
//! No data of the game's is written: only what the game reads is answered otherwise, for Mandy's own lists.
//! In ReCast on whoever is in Lucia's place or in Jason's (`Seat`: each lead's own body, level and stats). Mandy
//! keeps what was made for her (`GROWN`). Anyone else has their own shape at the plain level, and with a level that
//! same shape grown by as much as the exercise grows Lucia or Jason (`shapes`, worked out from what is worn), with
//! the skin relief of Lucia's or Jason's skins, whichever the body is of. No zone goes under their own value.
//!
//! The hooks run on whatever thread makes an outfit ready or shapes a ped: no lock, no allocation, no log in
//! them. Each knows its list by a mark of its own thread, kept in a fixed table (`Marks`) and not in thread
//! locals, which may allocate here. `step` writes to the log on the mod's thread.

use std::ptr::{read_volatile, write_volatile};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicI8, AtomicU16, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

use crate::hook::{self, Patch, Regs};
use crate::shapes::{self, NONE, WIDTH, ZONES};
use crate::{hipwear, mem, settings, slots, waist};

/// The muscle pieces of the game's exercise, by level.
const MUSCLE: [u32; 7] = [0xe321_3548, 0xd3dd_051d, 0x595d_fcfc, 0x7a9c_f563, 0x4f23_a9d1, 0x4eec_8703, 0x60b2_aa8f];
/// Their skin relief names, in the same order.
const MUSCLE_RELIEF: [u32; 7] = [0x16e8_4506, 0x5b2c_9644, 0xad22_b2c5, 0x68fc_27fb, 0xb81f_a1e0, 0x0b4d_677a, 0x88b3_7d85];
/// Lucia's pieces of weight alone, by level, and their relief names.
const WEIGHT: [u32; 3] = [0x0493_f95d, 0x22a1_5897, 0x29a6_278b];
const WEIGHT_RELIEF: [u32; 3] = [0x14ef_97da, 0x4d52_e4c1, 0x4527_95e0];
/// The plain piece of each lead's exercise.
const PLAIN: [u32; settings::LEADS] = [0x9d40_f390, 0x3d95_302f];

/// A piece of the exercise: its level of muscle (5: level 4 with steroids) and of weight, and its relief's name.
struct Step {
    piece: u32,
    muscle: u8,
    weight: u8,
    relief: u32,
}
const fn step_of(piece: u32, muscle: u8, weight: u8, relief: u32) -> Step {
    Step { piece, muscle, weight, relief }
}
const LUCIAS: [Step; 10] = [
    step_of(0xe321_3548, 1, 0, 0x16e8_4506),
    step_of(0x595d_fcfc, 2, 0, 0xad22_b2c5),
    step_of(0x4f23_a9d1, 3, 0, 0xb81f_a1e0),
    step_of(LEVEL_4, 4, 0, 0x0b4d_677a),
    step_of(LEVEL_4_STEROIDS, 5, 0, 0x88b3_7d85),
    step_of(0xd3dd_051d, 1, 1, 0x5b2c_9644),
    step_of(0x7a9c_f563, 2, 1, 0x68fc_27fb),
    step_of(0x0493_f95d, 0, 1, 0x14ef_97da),
    step_of(0x22a1_5897, 0, 2, 0x4d52_e4c1),
    step_of(0x29a6_278b, 0, 3, 0x4527_95e0),
];
const JASONS: [Step; 8] = [
    step_of(0x1542_86cd, 1, 0, 0x16e8_4506),
    step_of(0x8595_c4c1, 2, 0, 0xad22_b2c5),
    step_of(0x01b5_8f25, 3, 0, 0xb81f_a1e0),
    step_of(0xbe09_7ca3, 1, 1, 0x5b2c_9644),
    step_of(0xd630_4f1e, 2, 1, 0x68fc_27fb),
    step_of(0xbe86_72b5, 0, 1, 0x14ef_97da),
    step_of(0xac77_002e, 0, 2, 0x4d52_e4c1),
    step_of(0xd88f_e72d, 0, 3, 0x4527_95e0),
];
/// Each lead's.
const STEPS: [&[Step]; settings::LEADS] = [&LUCIAS, &JASONS];

/// Lucia's and Jason's piece `piece`, not the plain ones.
fn step_for(lead: usize, piece: u32) -> Option<&'static Step> {
    STEPS[lead].iter().find(|s| s.piece == piece)
}

const MANDY_TORSO: u32 = 0x806b_7d17;
const MANDY_LEGS: u32 = 0x2d33_8191;
const LUCIA_TORSO: u32 = 0x492e_ee75;
const LUCIA_LEGS: u32 = 0x07d2_7af3;
const JASON_TORSO: u32 = 0xb9ba_b173;
const JASON_LEGS: u32 = 0x2578_9079;
/// The reliefs Jason's skins have none of (level 4 is Lucia's alone), and that of level 3, in their place on a man's body.
const NOT_JASONS: [u32; 2] = [0x0b4d_677a, 0x88b3_7d85];
const LEVEL_3_RELIEF: u32 = 0xb81f_a1e0;
/// Mandy's shape pieces that give way to the exercise.
const MANDY_SHAPE: [u32; 4] = [0x75d9_6b01, 0xca9a_0cef, 0xba26_c63b, 0xe180_d739];
/// Her weight pieces that `GROWN` takes the place of.
const MANDY_WEIGHT: [u32; 3] = [0xe50b_1137, 0x78db_dd55, 0x1959_e557];
/// The weight of her calves: gives way only where weight is gained (`HEAVIER`).
const MANDY_CALVES: u32 = 0xe2cf_81e3;

/// The piece of her hip width, and her head, which tells her body from others.
const MANDY_HIPS: u32 = 0xe989_04df;
const MANDY_HEAD: u32 = 0x9342_c964;

/// The rest of what shapes her: the weight of her calves, and three zones more.
const MANDY_REST: [u32; 4] = [MANDY_CALVES, 0x53f9_a174, 0xa58d_2940, 0x03ff_7512];

// What tells a body. Read in the kits of the 308 characters (2026-12-22): every torso and pair of legs is made, two
// steps up, from one of these, a woman's or a man's, and its skin is laid out as Lucia's or Jason's.
const TORSO_SLOT: u32 = 0x3817_131d;
const LEGS_SLOT: u32 = 0x4492_5bfd;
const HEAD_SLOT: u32 = 0xea24_b45e;
const WOMANS: [u32; 2] = [0xfa71_3808, 0xd53a_1198];
const MANS: [u32; 2] = [0x2dfa_d671, 0xe13a_2b84];
/// What Mandy's own are made from.
const TORSO_FROM: u32 = 0xb52b_167e;
const LEGS_FROM: u32 = 0x8b28_959c;
/// Where the exercise pieces go. Kat, Dre'Quan, Chart Bachelor and Liquid Wilson have a piece of their own there.
const EXERCISE_SLOT: u32 = 0x1e04_7664;

/// Her hip width with a garment of `hipwear` on.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
enum Width {
    /// 0.3: where the waistband does not follow her hips.
    Three,
    Two,
    /// Hers: where it does (`waist`).
    Hers,
}

impl Width {
    /// The preset and its value in tenths. `None`: her piece's own.
    fn preset(self) -> Option<(u32, u8)> {
        match self {
            Width::Three => Some((0xda96_af65, 3)),
            Width::Two => Some((0xc66c_8a4d, 2)),
            Width::Hers => None,
        }
    }
}
/// Pieces that would tell a width in the list itself: none.
const WIDTH_PIECES: [(u32, Width); 0] = [];

/// A zone of her body as she trains: its value untrained and at each of the five levels, in tenths, with the
/// preset that gives it.
struct Grown {
    #[cfg_attr(not(test), allow(dead_code))]
    zone: &'static str,
    list: usize,
    #[cfg_attr(not(test), allow(dead_code))]
    hers: u8,
    to: [(u8, u32); 5],
}
/// The preset lists written: the whole body's, a zone's, which wins over it, and that of the variants, which gives way to both.
const WHOLE: usize = 0;
const ZONE: usize = 2;
const VARIANT: usize = 3;
/// Her own shape, trained: no zone goes under hers, nor down from a level to the next.
#[rustfmt::skip]
const GROWN: [Grown; 14] = [
    Grown { zone: "whole body", list: WHOLE, hers: 2, to: [(3, 0x6303_652c), (3, 0x6303_652c), (4, 0x1c44_51df), (4, 0x1c44_51df), (4, 0x1c44_51df)] },
    Grown { zone: "glutes, weight", list: ZONE, hers: 2, to: [(3, 0x9a72_b1d0), (3, 0x9a72_b1d0), (4, 0x92f8_9fb4), (4, 0x92f8_9fb4), (4, 0x92f8_9fb4)] },
    Grown { zone: "hips, weight", list: ZONE, hers: 2, to: [(2, 0xb73b_eee7), (2, 0xb73b_eee7), (2, 0xb73b_eee7), (2, 0xb73b_eee7), (2, 0xb73b_eee7)] },
    Grown { zone: "thighs, weight", list: ZONE, hers: 4, to: [(4, 0x3434_799d), (4, 0x3434_799d), (4, 0x3434_799d), (4, 0x3434_799d), (4, 0x3434_799d)] },
    Grown { zone: "glutes", list: ZONE, hers: 4, to: [(4, 0xe71b_9547), (6, 0xc277_ceac), (6, 0xc277_ceac), (6, 0xc277_ceac), (6, 0xc277_ceac)] },
    Grown { zone: "thighs", list: ZONE, hers: 0, to: [(0, 0xa693_fe91), (0, 0xa693_fe91), (2, 0x4cd0_9327), (2, 0x4cd0_9327), (2, 0x4cd0_9327)] },
    Grown { zone: "calves", list: ZONE, hers: 0, to: [(2, 0x3624_5ea4), (4, 0x8434_767a), (4, 0x8434_767a), (6, 0xf20e_4ff8), (6, 0xf20e_4ff8)] },
    Grown { zone: "hips", list: ZONE, hers: 2, to: [(2, 0x57bb_624b), (2, 0x57bb_624b), (2, 0x57bb_624b), (2, 0x57bb_624b), (2, 0x57bb_624b)] },
    Grown { zone: "chest", list: ZONE, hers: 2, to: [(2, 0xaec6_95ea), (2, 0xaec6_95ea), (2, 0xaec6_95ea), (2, 0xaec6_95ea), (2, 0xaec6_95ea)] },
    Grown { zone: "back", list: ZONE, hers: 2, to: [(4, 0x4689_3506), (4, 0x4689_3506), (6, 0xdbbf_7438), (6, 0xdbbf_7438), (8, 0x09bc_522d)] },
    Grown { zone: "shoulders", list: ZONE, hers: 2, to: [(2, 0x7a47_5b44), (4, 0xde76_25d0), (4, 0xde76_25d0), (6, 0xfaaf_f2bb), (6, 0xfaaf_f2bb)] },
    Grown { zone: "upper arms", list: ZONE, hers: 2, to: [(2, 0x8ee4_c26f), (4, 0xeb49_075f), (4, 0xeb49_075f), (4, 0xeb49_075f), (6, 0x7ae9_9fe2)] },
    Grown { zone: "forearms", list: ZONE, hers: 2, to: [(2, 0x57ce_caa5), (2, 0x57ce_caa5), (4, 0x015c_9bc2), (4, 0x015c_9bc2), (6, 0xdb3a_1eea)] },
    Grown { zone: "triceps", list: ZONE, hers: 0, to: [(0, 0xcd4a_be0e), (0, 0xcd4a_be0e), (4, 0x4f01_f94b), (6, 0xa8fd_2b0c), (6, 0xa8fd_2b0c)] },
];
/// The rows of `GROWN` that `HEAVIER` takes the place of.
const GROWN_WEIGHT: std::ops::Range<usize> = 1..4;
/// Her weight where Lucia gains some: with muscle 1 and 2, and weight alone 1 to 3. What Lucia's pieces add to her own
/// plain one is added to Mandy's, zone by zone; her muscle, bust and hip width stay as they are.
#[rustfmt::skip]
const HEAVIER: [Grown; 12] = [
    Grown { zone: "back, weight", list: ZONE, hers: 0, to: [(1, 0x653b_05d9), (1, 0x653b_05d9), (1, 0x653b_05d9), (2, 0x0d0f_56ab), (3, 0xdc9b_6ddc)] },
    Grown { zone: "belly, weight", list: ZONE, hers: 0, to: [(1, 0x8171_66de), (1, 0x8171_66de), (1, 0x8171_66de), (2, 0x0d30_7d0a), (3, 0x4d38_7c45)] },
    Grown { zone: "glutes, weight", list: ZONE, hers: 2, to: [(4, 0x92f8_9fb4), (4, 0x92f8_9fb4), (4, 0x92f8_9fb4), (4, 0x92f8_9fb4), (5, 0xed98_5612)] },
    Grown { zone: "calves, weight", list: ZONE, hers: 2, to: [(3, 0xce78_e060), (3, 0xce78_e060), (3, 0xce78_e060), (4, 0xc5c0_500f), (6, 0x5438_eaee)] },
    Grown { zone: "chest, weight", list: ZONE, hers: 0, to: [(1, 0xddea_5017), (1, 0xddea_5017), (1, 0xddea_5017), (1, 0xddea_5017), (2, 0xaa52_eaf1)] },
    Grown { zone: "forearms, weight", list: ZONE, hers: 0, to: [(1, 0xa232_feca), (1, 0xa232_feca), (1, 0xa232_feca), (2, 0x77ca_a8f6), (3, 0xd13b_6a87)] },
    Grown { zone: "hips, weight", list: ZONE, hers: 2, to: [(4, 0x4522_8d3e), (4, 0x4522_8d3e), (4, 0x4522_8d3e), (4, 0x4522_8d3e), (5, 0xb722_6fd4)] },
    Grown { zone: "muffin, weight", list: ZONE, hers: 0, to: [(1, 0xf446_cf61), (1, 0xf446_cf61), (1, 0xf446_cf61), (2, 0xc798_7519), (3, 0x9597_0faf)] },
    Grown { zone: "neck, weight", list: ZONE, hers: 0, to: [(1, 0xea78_baee), (1, 0xea78_baee), (1, 0xea78_baee), (2, 0x1c48_1fb4), (3, 0x5bd0_96cc)] },
    Grown { zone: "shoulders, weight", list: ZONE, hers: 0, to: [(0, 0x1976_4f3c), (0, 0x1976_4f3c), (1, 0xa1b6_7d31), (2, 0x959c_eae6), (3, 0x6af0_11e5)] },
    Grown { zone: "thighs, weight", list: ZONE, hers: 4, to: [(5, 0x4201_9ab7), (5, 0x4201_9ab7), (5, 0x4201_9ab7), (6, 0xcbd8_2b22), (7, 0xbe0a_0c26)] },
    Grown { zone: "upper arms, weight", list: ZONE, hers: 0, to: [(2, 0xd9d0_e120), (2, 0xd9d0_e120), (1, 0x8f63_4aee), (2, 0xd9d0_e120), (3, 0x355d_94ac)] },
];
/// The column of `HEAVIER` of a piece that brings weight.
fn weight_of(piece: u32) -> Option<usize> {
    [MUSCLE[1], MUSCLE[3], WEIGHT[0], WEIGHT[1], WEIGHT[2]].iter().position(|w| *w == piece)
}

/// The level (0 to 4) of a muscle piece.
fn level_of(piece: u32) -> Option<usize> {
    MUSCLE.iter().position(|m| *m == piece).map(|i| [0, 0, 1, 1, 2, 3, 4][i])
}

/// What a trained Mandy's shape is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    /// Her own, grown (`GROWN`).
    Hers,
    /// Lucia's muscle as it is: the fallback without the game's lists as expected.
    Lucias,
    /// Untrained: the exercise piece gives no shape. Hers with the switch off, where no relief shows either.
    Relief,
}
/// Pieces that would tell a shape in the list itself: none.
const SHAPE_PIECES: [(u32, Shape); 0] = [];

/// The bytes the three hooked entries start with.
const ENTRY: [u8; 7] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55];
/// The routine that makes an outfit ready.
const READY: usize = 0x0279_1fa0;
/// The hooked calls for the relief's name and for its maps.
const NAME_SITE: usize = 0x0279_2cef;
const NAME_OF: usize = 0x0087_4560;
const NAME_SITE_BYTES: [u8; 5] = [0xe8, 0x6c, 0x18, 0x0e, 0xfe];
const MAPS_SITE: usize = 0x0279_0733;
const MAPS_OF: usize = 0x03e4_95e0;
const MAPS_SITE_BYTES: [u8; 5] = [0xe8, 0xa8, 0x8e, 0x6b, 0x01];
/// The routines that put a ped's shape on and take it off, and their calls for a piece's presets.
const SHAPE_ON: usize = 0x0118_3650;
const SHAPE_OFF: usize = 0x00fe_8930;
const PRESETS_OF: usize = 0x03e4_7f90;
/// The preset lists, one for each of these tags, in this order.
const PRESET_TAGS: usize = 0x0909_7298;
const TAGS: [u32; 5] = [0x3631_3cc7, 0x0248_4ea6, 0x6b3f_b5a6, 0x179c_8d5c, 0x63d3_733d];
const PRESET_LIST: usize = 0x10;
const ON_SITE: usize = 0x0118_3baa;
const ON_SITE_BYTES: [u8; 5] = [0xe8, 0xe1, 0x43, 0xcc, 0x02];
const OFF_SITE: usize = 0x00fe_8d3b;
const OFF_SITE_BYTES: [u8; 5] = [0xe8, 0x50, 0xf2, 0xe5, 0x02];

/// The list of an outfit made ready.
const LIST_COUNT: usize = 0x114;
const LIST_PIECES: usize = 0x118;
const LIST_EACH: usize = 24;
/// The pieces a ped's component wears.
const WORN_COUNT: usize = 0x160;
const WORN_BLOCKS: usize = 0x168;
const WORN_EACH: usize = 40;
const RECORD_PIECE: usize = 0x50;
/// The variant worn.
const WORN_VARIANT: usize = 8;
const VARIANT_HASH: usize = 8;
/// The most pieces a list has.
const MOST: usize = 128;

/// The marks of a thread, set at the entry of a routine for the calls inside it: G1 for G2 and G3, G4 and G5
/// for G6 and G7.
const READY_TRAINED: u16 = 1;
const SHAPE_TRAINED: u16 = 2;
/// With `SHAPE_TRAINED`: another shape than her own (`Shape`).
const SHAPE_LUCIAS: u16 = 4;
const SHAPE_RELIEF: u16 = 8;
/// Her own body is shaped, and with which hip width.
const HIPS_HERS: u16 = 16;
const HIPS_THREE: u16 = 32;
const HIPS_TWO: u16 = 64;
/// `HIPS_THREE` only because the waistband did not follow her hips by then (`HIPS_NOT_YET`).
const HIPS_EARLY: u16 = 128;
/// As `READY_TRAINED` and `SHAPE_TRAINED`, for anyone who is not Mandy: the piece is in `NOTED`, and the values their
/// zones are to have in `GROWN_TO`. `READY_OWN`: their own relief is still the stronger.
const READY_THEIRS: u16 = 256;
const READY_OWN: u16 = 512;
const READY_MANS: u16 = 1024;
const SHAPE_THEIRS: u16 = 2048;

static PLACED: AtomicBool = AtomicBool::new(false);
/// The switch as `step` saw it last (0: not yet), and whether it was turned since `turned` was asked for each lead.
static SWITCH: AtomicU8 = AtomicU8::new(0);
static TURNED: [AtomicBool; settings::LEADS] = [const { AtomicBool::new(false) }; settings::LEADS];
/// The mod is on and Lucia is Mandy, or has the very shape Mandy has: her hip width goes by what she wears, with the training switched off too.
static HIPS: AtomicBool = AtomicBool::new(false);
/// The game's lists are as `TAGS` says (`lists_as_read`): without that, `Shape::Lucias` and her own hip width.
static LISTS: AtomicBool = AtomicBool::new(false);
/// What the hooks did, said by `step`.
static READIED: AtomicU64 = AtomicU64::new(0);
static NAMES_SKIPPED: AtomicU64 = AtomicU64::new(0);
static MAPS_LENT: AtomicU64 = AtomicU64::new(0);
static SHAPES_LET_GO: AtomicU64 = AtomicU64::new(0);
static SHAPES_GROWN: AtomicU64 = AtomicU64::new(0);
/// The hip width last given to her body, for the log: the garment (0: none) and its tenths under it, with
/// `HIPS_FOLLOWED` or `HIPS_NOT_YET`.
static HIPS_NOW: AtomicU64 = AtomicU64::new(HIPS_OWN);
const HIPS_OWN: u64 = 6;
const HIPS_FOLLOWED: u64 = 0x10;
const HIPS_NOT_YET: u64 = 0x20;
/// What is known of whoever is in a lead's place. Lucia's holds Mandy's body until another's is told (`body_of`); all 0 for one
/// it cannot be told of.
struct Seat {
    /// The exercise shows on them now: written by `switches` only.
    active: AtomicBool,
    torso: AtomicU32,
    legs: AtomicU32,
    head: AtomicU32,
    /// A piece of their own where the exercise's goes (0: none).
    own: AtomicU32,
    /// A man's body, by what it is made from.
    man: AtomicBool,
    /// Their shape is Mandy's, piece by piece, in Lucia's place: `GROWN` and `hipwear` are theirs too.
    as_mandy: AtomicBool,
    /// Up to which level of muscle and of weight their own relief stays.
    keeps: [AtomicU8; 2],
    wide: AtomicBool,
    trains: AtomicBool,
    /// All the game's records of their look were in when it was told.
    whole: AtomicBool,
    /// Whose these are, by the key of the model (0: Mandy's, or none).
    told: AtomicU64,
    /// The piece the game last put on the lead for their level, and the one before it, which an outfit the game kept from then
    /// may still bring (0: none known since the load).
    level: AtomicU32,
    level_before: AtomicU32,
    /// The lead's place in the game's table of characters and their id, once what is read there is what the natives say (0: not so).
    place: AtomicUsize,
    place_id: AtomicU32,
    /// The lead's exercise stats (`frame`); `i64::MIN`: not read.
    muscle: AtomicI64,
    weight: AtomicI64,
    /// `watch`: two in a row not at their level.
    lost: AtomicU8,
    /// The last exercise piece of the lead's seen on their skin and on another body (0: none).
    on_skin: AtomicU32,
    elsewhere: AtomicU32,
}

impl Seat {
    const fn new(b: Body) -> Seat {
        Seat {
            active: AtomicBool::new(false),
            torso: AtomicU32::new(b.torso),
            legs: AtomicU32::new(b.legs),
            head: AtomicU32::new(b.head),
            own: AtomicU32::new(b.own),
            man: AtomicBool::new(b.man),
            as_mandy: AtomicBool::new(b.as_mandy),
            keeps: [AtomicU8::new(b.keeps.0), AtomicU8::new(b.keeps.1)],
            wide: AtomicBool::new(false),
            trains: AtomicBool::new(false),
            whole: AtomicBool::new(false),
            told: AtomicU64::new(0),
            level: AtomicU32::new(0),
            level_before: AtomicU32::new(0),
            place: AtomicUsize::new(0),
            place_id: AtomicU32::new(0),
            muscle: AtomicI64::new(i64::MIN),
            weight: AtomicI64::new(i64::MIN),
            lost: AtomicU8::new(0),
            on_skin: AtomicU32::new(0),
            elsewhere: AtomicU32::new(0),
        }
    }
    fn active(&self) -> bool {
        self.active.load(Relaxed)
    }
    fn as_mandy(&self) -> bool {
        self.as_mandy.load(Relaxed)
    }
    fn own(&self) -> u32 {
        self.own.load(Relaxed)
    }
    /// Whether their own relief stays with this piece on.
    fn keeps(&self, step: &Step) -> bool {
        step.muscle.min(4) <= self.keeps[0].load(Relaxed) && step.weight <= self.keeps[1].load(Relaxed)
    }
}
static SEATS: [Seat; settings::LEADS] = [Seat::new(MANDYS), Seat::new(NOBODYS)];

/// What was said last of a body.
static BODY_SAID: [Mutex<String>; settings::LEADS] = [const { Mutex::new(String::new()) }; settings::LEADS];

/// What the exercise needs to know of a body.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Body {
    /// 0: none in the look.
    torso: u32,
    legs: u32,
    head: u32,
    own: u32,
    man: bool,
    as_mandy: bool,
    wide: bool,
    keeps: (u8, u8),
    whole: bool,
}
const NOBODYS: Body = Body { torso: 0, legs: 0, head: 0, own: 0, man: false, as_mandy: false, wide: false, keeps: (0, 0), whole: false };
const MANDYS: Body = Body { torso: MANDY_TORSO, legs: MANDY_LEGS, head: MANDY_HEAD, as_mandy: true, wide: true, whole: true, ..NOBODYS };

/// The body in the look someone wears, by the game's own records: `slot` and `parent` of a piece. `man`: what they are taken for
/// where neither torso nor legs show. An error: why it cannot be told.
fn body_of(look: &[(u32, u32)], man: bool, slot: impl Fn(u32) -> Option<u32>, parent: impl Fn(u32) -> Option<u32>) -> Result<Body, String> {
    let there: Vec<(u32, Option<u32>)> = look.iter().map(|p| (p.0, slot(p.0))).collect();
    let of = |wanted: u32| there.iter().find(|p| p.1 == Some(wanted)).map_or(0, |p| p.0);
    let (torso, legs, head) = (of(TORSO_SLOT), of(LEGS_SLOT), of(HEAD_SLOT));
    let whole = there.iter().all(|p| p.1.is_some());
    // What a piece is made from, step by step.
    let made_from = |piece: u32| std::iter::successors(Some(piece), |p| parent(*p).filter(|q| *q != 0 && q != p)).skip(1).take(6).collect::<Vec<u32>>();
    let mut told = None;
    for piece in [torso, legs].into_iter().filter(|p| *p != 0) {
        let from = made_from(piece);
        let is = match (from.iter().any(|p| WOMANS.contains(p)), from.iter().any(|p| MANS.contains(p))) {
            (true, false) => false,
            (false, true) => true,
            _ => return Err(format!("{piece:08x} is made from neither a woman's body nor a man's")),
        };
        if told.replace(is).is_some_and(|before| before != is) {
            return Err(format!("the torso {torso:08x} and the legs {legs:08x} are not of the same body"));
        }
    }
    if told.is_none() && (head == 0 || !whole) {
        return Err(if whole { "no body is in the look" } else { "the game's records of the look are not in yet" }.into());
    }
    let man = told.unwrap_or(man);
    let has = |p: &u32| look.iter().any(|l| l.0 == *p);
    let from = if torso == 0 { 0 } else { parent(torso).unwrap_or(0) };
    Ok(Body {
        torso,
        legs,
        head,
        own: of(EXERCISE_SLOT),
        man,
        as_mandy: from == TORSO_FROM && legs != 0 && parent(legs) == Some(LEGS_FROM) && MANDY_SHAPE.iter().chain(&MANDY_WEIGHT).chain(&MANDY_REST).chain([&MANDY_HIPS]).all(has),
        // Nothing a man wears goes by the width of the hips.
        wide: !man && look.iter().any(|p| zone_of(p.0).is_some_and(|(zone, value)| zone == WIDTH && value > 0)),
        keeps: shapes::KEEPS.iter().find(|k| k.0 == from).map_or((0, 0), |k| (k.1, k.2)),
        whole,
    })
}

/// The look of whoever is in a lead's place was read (`wears`), on the game's thread: from it, what their body is.
/// Mandy's needs no telling. Empty: not in yet, read again later.
pub fn look_read(lead: usize, look: &[(u32, u32)]) {
    look_read_as(lead, look, settings::character(lead), slots::slot_of, slots::parent_of);
}

fn look_read_as(lead: usize, look: &[(u32, u32)], who: &settings::Character, slot: impl Fn(u32) -> Option<u32>, parent: impl Fn(u32) -> Option<u32>) {
    if settings::mandy(lead) {
        body_is(lead, MANDYS, 0);
        return;
    }
    if look.is_empty() {
        return;
    }
    let man = match who.kind {
        b'f' => false,
        b'm' => true,
        _ => lead == 1,
    };
    let told = if crate::roster::excluded(who.id) { Err("not one of the characters offered".into()) } else { body_of(look, man, slot, parent) };
    // What was made for Mandy is for Lucia's place alone.
    let told = told.map(|b| Body { as_mandy: b.as_mandy && lead == 0, ..b });
    body_is(lead, told.as_ref().map_or(NOBODYS, |b| *b), who.key);
    let line = match told {
        Err(why) => format!("fitness: the game's exercise is NOT shown on {}: {why}", who.name),
        Ok(b) => format!(
            "fitness: the game's exercise can show on {} in {}'s place: torso {:08x}, legs {:08x}, head {:08x}, a {}'s body, {}{}{}{}",
            who.name,
            LEADS[lead],
            b.torso,
            b.legs,
            b.head,
            if b.man { "man" } else { "woman" },
            if b.as_mandy { "the shape grown as Mandy's (it is the same)" } else { "their own shape, grown zone by zone" },
            if b.keeps == (0, 0) { String::new() } else { format!("; their own relief stays up to muscle {} and weight {}", b.keeps.0, b.keeps.1) },
            if b.own != 0 { format!("; {:08x} of their own is where the exercise goes, and gives way to a level", b.own) } else { String::new() },
            if b.wide { "; waistbands are to follow her hips" } else { "" }
        ),
    };
    if let Ok(mut said) = BODY_SAID[lead].lock() {
        if *said != line {
            crate::log(&line);
            *said = line;
        }
    }
}
/// The leads as the log names them.
const LEADS: [&str; settings::LEADS] = ["Lucia", "Jason"];

fn body_is(lead: usize, b: Body, whose: u64) {
    let seat = &SEATS[lead];
    seat.told.store(0, Relaxed);
    seat.torso.store(b.torso, Relaxed);
    seat.legs.store(b.legs, Relaxed);
    seat.head.store(b.head, Relaxed);
    seat.own.store(b.own, Relaxed);
    seat.man.store(b.man, Relaxed);
    seat.as_mandy.store(b.as_mandy, Relaxed);
    seat.keeps[0].store(b.keeps.0, Relaxed);
    seat.keeps[1].store(b.keeps.1, Relaxed);
    seat.wide.store(b.wide, Relaxed);
    seat.trains.store(b != NOBODYS, Relaxed);
    seat.whole.store(b.whole, Relaxed);
    seat.told.store(whose, Relaxed);
    switches();
}

/// Whether `what` was told of the one, not Mandy, who is in the lead's place now.
fn told(lead: usize, what: impl Fn(&Seat) -> &AtomicBool) -> bool {
    let whose = SEATS[lead].told.load(Relaxed);
    whose != 0 && !settings::mandy(lead) && whose == settings::character(lead).key && what(&SEATS[lead]).load(Relaxed)
}

/// Whether the look of the one in the lead's place is to be read again: nothing of their body could be told yet, or
/// some of the game's records of its pieces were not in.
pub fn look_due(lead: usize) -> bool {
    !settings::mandy(lead) && !told(lead, |s| &s.whole)
}

fn switches() {
    let on = PLACED.load(Relaxed) && !settings::restore();
    for (lead, seat) in SEATS.iter().enumerate() {
        seat.active.store(on && settings::fitness() && (settings::mandy(lead) || told(lead, |s| &s.trains)), Relaxed);
    }
    HIPS.store(on && (settings::mandy(0) || told(0, |s| &s.as_mandy)), Relaxed);
}

/// Whether the exercise pieces are to stay on whoever is in the lead's place: Mandy's always, anyone else's while
/// the exercise is shown on them.
pub fn on(lead: usize) -> bool {
    settings::mandy(lead) || SEATS[lead].active() && told(lead, |s| &s.trains)
}

/// Whether a woman not Mandy has hips as wide as `waist` is for.
pub fn wide_hips() -> bool {
    told(0, |s| &s.wide)
}

/// A piece of the game's exercise of the lead's: never another skin of theirs to learn, nor anyone's body.
pub fn is_piece(lead: usize, c: u32) -> bool {
    kept(lead, c) || c == PLAIN[lead] || lead == 0 && (SHAPE_PIECES.iter().any(|s| s.0 == c) || WIDTH_PIECES.iter().any(|w| w.0 == c))
}

/// Who has a piece of their own where the exercise goes (all of `shapes::OF_THEIR_OWN`): two of them are levels of Jason's too.
const HAVE_THEIR_OWN: [(&str, u32); 5] =
    [("liquid_wilson", 0x01b5_8f25), ("drequan", 0x4515_b980), ("chart_bachelor", 0xac77_002e), ("kat", 0xc91c_e06d), ("kat", 0xf8be_3faf)];

/// Whether a piece is of the exercise as `who` has one of their own: in an outfit of a save it need not be the lead's.
pub fn of_their_own(who: Option<&str>, c: u32) -> bool {
    HAVE_THEIR_OWN.iter().any(|o| o.1 == c && who == Some(o.0))
}

/// Whether a piece of an outfit put together on `who` is the lead's own exercise, to stay on the lead themselves: one that is
/// also of `who`'s look only if the game's stats bear it out.
pub fn the_leads(lead: usize, c: u32, who: Option<&str>) -> bool {
    kept(lead, c) && (!of_their_own(who, c) || stats_of(lead, c) == Some(true))
}

/// A piece of the lead's exercise that is to stay on who is in their place (never the plain one).
pub fn kept(lead: usize, c: u32) -> bool {
    step_for(lead, c).is_some()
}

/// Every piece that is `kept`.
pub fn pieces(lead: usize) -> Vec<u32> {
    STEPS[lead].iter().map(|s| s.piece).collect()
}

/// Whether the exercise is for whoever is in the lead's place, with the switch on or off.
pub fn can_show(lead: usize) -> bool {
    settings::mandy(lead) || told(lead, |s| &s.trains)
}

/// Whether "Training Shows" was turned, on or off, since this was last asked for this lead: the outfits made before are
/// as it was.
pub fn turned(lead: usize) -> bool {
    TURNED[lead].swap(false, Acquire)
}

/// Whether `turned` would say so of either lead. Takes nothing.
pub fn turn_waits() -> bool {
    TURNED.iter().any(|t| t.load(Relaxed))
}

/// Whether the switch, `on` now, is not as it was seen `before`. What the run started with is no change.
fn is_turn(before: u8, on: bool) -> bool {
    before != 0 && before != 1 + u8::from(on)
}

/// Whether what a lead has on (`made`), of the outfit `asked`, is to be made again once the switch is turned: it has a
/// piece of the exercise, or has not the one it is due.
pub fn of_the_switch(lead: usize, made: &[(u32, u32)], asked: Option<&[(u32, u32)]>) -> bool {
    let has = |pieces: &[(u32, u32)]| pieces.iter().any(|p| kept(lead, p.0));
    has(made) || !holds_level(lead, made, true) || on(lead) && asked.is_some_and(has)
}

fn plausible(a: u64) -> bool {
    (0x1_0000..0x8000_0000_0000).contains(&a)
}

/// The marks of the threads that run the hooks, by their id: a fixed table, never freed, no lock. A thread
/// only writes its own slot; a slot once taken stays that id's. Past `THREADS` threads a new one gets no
/// slot and its lists are taken as untrained (`FULL` counts it).
const THREADS: usize = 256;
static TIDS: [AtomicU32; THREADS] = [const { AtomicU32::new(0) }; THREADS];
static MARKS: [AtomicU16; THREADS] = [const { AtomicU16::new(0) }; THREADS];
/// The garment the hip width of `HIPS_THREE` or `HIPS_TWO` is for, by the same slot.
static GARMENTS: [AtomicU32; THREADS] = [const { AtomicU32::new(0) }; THREADS];
/// The exercise piece of `READY_THEIRS` and that of `SHAPE_THEIRS`, by the same slot; and the value each zone is to have (`NONE`: as
/// their own pieces give it).
static NOTED: [[AtomicU32; 2]; THREADS] = [const { [const { AtomicU32::new(0) }; 2] }; THREADS];
static GROWN_TO: [[AtomicI8; ZONES]; THREADS] = [const { [const { AtomicI8::new(NONE) }; ZONES] }; THREADS];
static USED: AtomicUsize = AtomicUsize::new(0);
static FULL: AtomicU64 = AtomicU64::new(0);

struct Marks;

impl Marks {
    fn me() -> u32 {
        #[cfg(not(windows))]
        return crate::pengvin::thread();
        // SAFETY: reads the calling thread's id, nothing else.
        #[cfg(windows)]
        unsafe { GetCurrentThreadId() }
    }

    fn slot(me: u32, make: bool) -> Option<usize> {
        let n = USED.load(Relaxed).min(THREADS);
        if let Some(i) = (0..n).find(|i| TIDS[*i].load(Relaxed) == me) {
            return Some(i);
        }
        if !make {
            return None;
        }
        let i = USED.fetch_add(1, Relaxed);
        if i >= THREADS {
            FULL.fetch_add(1, Relaxed);
            return None;
        }
        TIDS[i].store(me, Relaxed);
        Some(i)
    }

    fn set(mark: u16, on: bool) {
        let me = Self::me();
        if let Some(i) = Self::slot(me, on) {
            if on {
                MARKS[i].fetch_or(mark, Relaxed);
            } else {
                MARKS[i].fetch_and(!mark, Relaxed);
            }
        }
    }

    fn get(mark: u16) -> bool {
        Self::all() & mark != 0
    }

    fn all() -> u16 {
        Self::slot(Self::me(), false).map_or(0, |i| MARKS[i].load(Relaxed))
    }

    fn set_garment(garment: u32) {
        if let Some(i) = Self::slot(Self::me(), true) {
            GARMENTS[i].store(garment, Relaxed);
        }
    }

    fn garment() -> u32 {
        Self::slot(Self::me(), false).map_or(0, |i| GARMENTS[i].load(Relaxed))
    }

    /// `which`: 0 an outfit made ready, 1 a shape.
    fn note(which: usize, piece: u32) {
        if let Some(i) = Self::slot(Self::me(), true) {
            NOTED[i][which].store(piece, Relaxed);
        }
    }

    fn noted(which: usize) -> u32 {
        Self::slot(Self::me(), false).map_or(0, |i| NOTED[i][which].load(Relaxed))
    }

    fn set_zones(to: &Zones) {
        if let Some(i) = Self::slot(Self::me(), true) {
            GROWN_TO[i].iter().zip(to).for_each(|(g, v)| g.store(*v, Relaxed));
        }
    }

    fn zones() -> Zones {
        Self::slot(Self::me(), false).map_or([NONE; ZONES], |i| std::array::from_fn(|z| GROWN_TO[i][z].load(Relaxed)))
    }
}

/// The value of each zone, in hundredths (`NONE`: none).
type Zones = [i8; ZONES];
/// The same with the width of the hips.
type Own = [i8; ZONES + 1];

/// The zone a piece of a single zone gives a value to.
fn zone_of(piece: u32) -> Option<(usize, i8)> {
    let at = shapes::OF_A_ZONE.binary_search_by_key(&piece, |p| p.0).ok()?;
    Some((usize::from(shapes::OF_A_ZONE[at].1), shapes::OF_A_ZONE[at].2))
}

/// Adds what a piece gives to the values of the body: of two of a kind the last counts, and one of a zone (`by_zone`) over one of
/// the whole body.
fn shaped_by(piece: u32, own: &mut Own, by_zone: &mut [bool; ZONES + 1]) {
    if let Some((zone, value)) = zone_of(piece) {
        (own[zone], by_zone[zone]) = (value, true);
    } else if let Ok(at) = shapes::OF_THE_WHOLE.binary_search_by_key(&piece, |p| p.0) {
        for (zone, value) in shapes::OF_THE_WHOLE[at].1.iter().enumerate() {
            if *value != NONE && !by_zone[zone] {
                own[zone] = *value;
            }
        }
    }
}

/// The zones of muscle.
const OF_MUSCLE: usize = shapes::MUSCLES.len();
/// The width from which the hips count as wide: the hips, belly and muffin of those are held back.
const WIDE_FROM: i8 = 20;
const HELD_BACK: [usize; 3] = [6, 1, 7];

/// What a level adds to a body's own values, on the steps the game has presets for: each zone of muscle is taken nearer to the
/// full by a part of what it lacks, each of weight gets as much more. Only the zones that go up.
fn raised(own: &Own, gain: &shapes::Gain, wide: bool) -> Zones {
    let mut out = [NONE; ZONES];
    for (z, g) in gain.muscle.iter().enumerate() {
        let a = i32::from(own[z].max(0));
        let mut v = ((a * 10_000 + (100 - a) * g) * 5 + 500_000) / 1_000_000 * 20;
        if wide && z == HELD_BACK[0] {
            v = v.min(a);
        } else if wide && HELD_BACK.contains(&z) {
            v = v.min(a.max(40));
        }
        if *g != 0 && v > a {
            out[z] = v as i8;
        }
    }
    for (z, g) in gain.weight.iter().enumerate() {
        let a = i32::from(if own[OF_MUSCLE + z] == NONE { 0 } else { own[OF_MUSCLE + z] });
        let v = (((a * 100 + g).min(10_000) + 500).div_euclid(1_000) * 10).min(100);
        if *g != 0 && v > a {
            out[OF_MUSCLE + z] = v as i8;
        }
    }
    out
}

/// Never less than the level before.
fn at_least(mut now: Zones, before: &Zones) -> Zones {
    now.iter_mut().zip(before).for_each(|(n, b)| *n = (*n).max(*b));
    now
}

/// The values the zones of a body are to have at a level (`NONE`: their own). No level gives less than the one before it, and each
/// of muscle shows: where the steps leave it the same, the two zones it does most for go one step up.
fn grown_from(own: &Own, man: bool, muscle: u8, weight: u8) -> Zones {
    // Where the levels are in the tables: muscle, muscle with weight, weight.
    let (gains, most, steroids): (&[shapes::Gain], u8, usize) = if man { (&shapes::MANS, 3, usize::MAX) } else { (&shapes::WOMANS, 5, 4) };
    let wide = !man && own[WIDTH] >= WIDE_FROM;
    let (muscle, weight) = (muscle.min(most), weight.min(3));
    let with_weight = usize::from(most);
    if muscle == 0 {
        return if weight == 0 { [NONE; ZONES] } else { raised(own, &gains[with_weight + 2 + usize::from(weight) - 1], wide) };
    }
    let mut out = [NONE; ZONES];
    for level in 0..if weight == 0 { usize::from(muscle) } else { 1 } {
        let gain = &gains[level];
        let mut now = at_least(raised(own, gain, wide), &out);
        if now == out && level != steroids {
            let value = |now: &Zones, z: usize| if now[z] != NONE { now[z] } else { own[z].max(0) };
            let can = |z: usize| gain.muscle[z] != 0 && value(&now, z) <= 80 && !(wide && HELD_BACK.contains(&z));
            let best = |but: usize| (0..OF_MUSCLE).filter(|z| *z != but && can(*z)).min_by_key(|z| -gain.muscle[*z]);
            let first = best(usize::MAX);
            let second = first.and_then(best);
            for z in [first, second].into_iter().flatten() {
                now[z] = (((i32::from(value(&now, z)) + 20) * 5 + 50) / 100 * 20) as i8;
            }
        }
        out = now;
    }
    if weight != 0 {
        for gain in &gains[with_weight..with_weight + usize::from(muscle.min(2))] {
            out = at_least(raised(own, gain, wide), &out);
        }
    }
    out
}

/// The game's preset for a value of a zone.
fn preset_of(zone: usize, value: i8) -> u32 {
    if zone < OF_MUSCLE {
        shapes::MUSCLE_PRESETS[zone][(value.clamp(0, 100) / 20) as usize]
    } else {
        shapes::WEIGHT_PRESETS[zone - OF_MUSCLE][((i32::from(value.max(-100)) + 100) / 10) as usize]
    }
}

#[derive(Default)]
struct Held {
    muscle: u32,
    skin: bool,
    /// By lead, for anyone but Mandy: the exercise piece of theirs in the list (0: none), and whether the list is of their body.
    exercise: [u32; settings::LEADS],
    body: [bool; settings::LEADS],
    shape: Option<Shape>,
    hips: bool,
    head: bool,
    width: Option<Width>,
    /// The garment of `hipwear` she wears (`worn_held` alone tells), 0: none.
    garment: u32,
    /// The rigs that garment's waistband takes to follow her hips, and that it does so by now.
    rigs: u8,
    following: bool,
}

/// Whether a garment is in `hipwear`; its variant is only asked for where that matters.
fn failing(piece: u32, variant: impl FnOnce() -> Option<u32>) -> bool {
    if hipwear::FAILING.binary_search(&piece).is_ok() {
        return true;
    }
    let at = hipwear::FAILING_BUT.partition_point(|b| b.0 < piece);
    let mut but = hipwear::FAILING_BUT[at..].iter().take_while(|b| b.0 == piece).peekable();
    but.peek().is_some() && variant().is_some_and(|v| but.all(|b| b.1 != v))
}

/// The rigs that make the waistband of such a garment follow her hips once corrected (`waist::following`), 0: none.
fn follows(piece: u32) -> u8 {
    hipwear::FOLLOWING.binary_search_by_key(&piece, |f| f.0).map_or(0, |i| hipwear::FOLLOWING[i].1)
}

impl Held {
    fn add(&mut self, piece: u32) {
        if MUSCLE.contains(&piece) || WEIGHT.contains(&piece) {
            self.muscle = piece;
        }
        let hers = &SEATS[0];
        self.skin |= piece != 0 && (piece == hers.torso.load(Relaxed) || piece == hers.legs.load(Relaxed));
        for (lead, seat) in SEATS.iter().enumerate() {
            // Their own piece is their shape, but where the game has just that level on them.
            if kept(lead, piece) && (piece != seat.own() || piece == seat.level.load(Relaxed)) {
                self.exercise[lead] = piece;
            }
            self.body[lead] |= piece != 0 && [&seat.torso, &seat.legs, &seat.head].iter().any(|p| p.load(Relaxed) == piece);
        }
        if let Some((_, shape)) = SHAPE_PIECES.iter().find(|s| s.0 == piece) {
            self.shape = Some(*shape);
        }
        self.hips |= piece == MANDY_HIPS;
        self.head |= piece != 0 && piece == hers.head.load(Relaxed);
        if let Some((_, width)) = WIDTH_PIECES.iter().find(|w| w.0 == piece) {
            self.width = Some(*width);
        }
    }
    /// Her own body, trained or not: her hip width, her skin and her head.
    fn her(&self) -> bool {
        self.hips && self.skin && self.head
    }
    /// Takes a garment of `hipwear`; of two, the one whose waistband does not follow her hips.
    fn wear(&mut self, garment: u32) {
        if self.garment == 0 || self.following {
            let rigs = follows(garment);
            (self.garment, self.rigs, self.following) = (garment, rigs, waist::following(rigs));
        }
    }
    /// Her own hip width stays with this garment on, for its waistband follows it.
    fn followed(&self) -> bool {
        self.following && self.width.is_none()
    }
    /// The hip width it is to have, and the garment it is for. `None`: her own.
    fn narrowed(&self) -> Option<(Width, u32)> {
        let width = self.width.unwrap_or(if self.following { Width::Hers } else { Width::Three });
        (self.her() && self.garment != 0 && width != Width::Hers).then_some((width, self.garment))
    }
    /// The rule of the mark: a piece of muscle or weight and her torso or legs, in the same list.
    fn trained(&self) -> bool {
        self.muscle != 0 && self.skin && SEATS[0].as_mandy()
    }
    /// The same for anyone else, any piece of the exercise: whose place, and the piece.
    fn theirs(&self) -> Option<(usize, &'static Step)> {
        (0..settings::LEADS).filter(|l| self.body[*l] && !SEATS[*l].as_mandy()).find_map(|l| Some((l, step_for(l, self.exercise[l])?)))
    }
}

/// What the list of an outfit about to be made ready holds.
unsafe fn list_held(list: u64) -> Held {
    let mut held = Held::default();
    if !plausible(list) {
        return held;
    }
    let list = list as usize;
    // SAFETY: the list the routine reads next, under the outfit's own lock.
    let (n, pieces) = unsafe { (read_volatile((list + LIST_COUNT) as *const u32) as usize, read_volatile((list + LIST_PIECES) as *const u64)) };
    if n == 0 || n > MOST || !plausible(pieces) {
        return held;
    }
    for i in 0..n {
        // SAFETY: as above, below its count.
        held.add(unsafe { read_volatile((pieces as usize + i * LIST_EACH) as *const u32) });
    }
    held
}

/// Each piece a ped's component wears, with where its entry is.
unsafe fn worn_each(component: u64, mut each: impl FnMut(u32, usize)) {
    if !plausible(component) {
        return;
    }
    let c = component as usize;
    // SAFETY: the component the routine reads next, the same words in the same order.
    let n = unsafe { read_volatile((c + WORN_COUNT) as *const u32) } as usize;
    if n == 0 || n > MOST {
        return;
    }
    for i in 0..n {
        // SAFETY: as above.
        let block = unsafe { read_volatile((c + WORN_BLOCKS + i / 3 * 8) as *const u64) };
        if !plausible(block) {
            continue;
        }
        let entry = block as usize + i % 3 * WORN_EACH;
        // SAFETY: as above.
        let record = unsafe { read_volatile(entry as *const u64) };
        if !plausible(record) {
            continue;
        }
        // SAFETY: as above.
        each(unsafe { read_volatile((record as usize + RECORD_PIECE) as *const u32) }, entry);
    }
}

/// The same as `list_held` for the pieces a ped's component wears.
unsafe fn worn_held(component: u64) -> Held {
    let mut held = Held::default();
    let add = |piece: u32, entry: usize| {
        held.add(piece);
        // SAFETY: the variant's own record, which both routines read right after the piece's.
        let variant = || unsafe {
            let of = read_volatile((entry + WORN_VARIANT) as *const u64);
            plausible(of).then(|| read_volatile((of as usize + VARIANT_HASH) as *const u32))
        };
        if failing(piece, variant) {
            held.wear(piece);
        }
    };
    // SAFETY: the caller's.
    unsafe { worn_each(component, add) };
    held
}

/// The values the body has of its own in what a component wears, the exercise left out. `own`: their own piece where that goes,
/// counted also where the exercise's took its place.
unsafe fn own_shape(component: u64, lead: usize) -> Own {
    let own = SEATS[lead].own();
    let (mut values, mut by_zone) = ([NONE; ZONES + 1], [false; ZONES + 1]);
    shaped_by(own, &mut values, &mut by_zone);
    // SAFETY: the caller's.
    unsafe {
        worn_each(component, |piece, _| {
            if piece != own && !kept(lead, piece) && piece != PLAIN[lead] {
                shaped_by(piece, &mut values, &mut by_zone);
            }
        });
    }
    values
}

/// G1, an outfit made ready: whether this outfit is Mandy's skin with a muscle piece, or that of another with a piece of the exercise.
unsafe extern "win64" fn ready_entered(regs: *mut Regs) {
    // SAFETY: the registers the thunk saved; rcx is the outfit's list.
    let list = unsafe { (*regs).rcx };
    // SAFETY: as above.
    let held = if SEATS.iter().any(Seat::active) { unsafe { list_held(list) } } else { Held::default() };
    for (lead, seat) in SEATS.iter().enumerate().filter(|s| s.1.active()) {
        let (piece, skin) = if seat.as_mandy() { (held.muscle, held.skin) } else { (held.exercise[lead], held.body[lead]) };
        if piece != 0 {
            if skin { &seat.on_skin } else { &seat.elsewhere }.store(piece, Relaxed);
        }
    }
    let trained = SEATS[0].active() && held.trained();
    let theirs = held.theirs().filter(|t| !trained && SEATS[t.0].active());
    if trained || theirs.is_some() {
        READIED.fetch_add(1, Relaxed);
    }
    Marks::set(READY_TRAINED, trained);
    Marks::set(READY_THEIRS, theirs.is_some());
    if let Some((lead, step)) = theirs {
        Marks::note(0, step.piece);
        Marks::set(READY_OWN, SEATS[lead].keeps(step));
        Marks::set(READY_MANS, SEATS[lead].man.load(Relaxed));
    }
}

/// G2: on such an outfit Mandy's skins and Lucia's plain piece name no relief, so the muscle piece's is taken. On another's,
/// none but the exercise piece names one, or it alone does not where their own is to stay.
unsafe extern "win64" fn name_asked(regs: *mut Regs) {
    // SAFETY: as above.
    let r = unsafe { &mut *regs };
    r.rax = 0;
    let (piece, marks) = (r.r8 as u32, Marks::all());
    let silent = if marks & READY_THEIRS != 0 {
        (piece == Marks::noted(0)) == (marks & READY_OWN != 0)
    } else {
        marks & READY_TRAINED != 0 && (piece == SEATS[0].torso.load(Relaxed) || piece == SEATS[0].legs.load(Relaxed) || piece == PLAIN[0])
    };
    if silent {
        // SAFETY: where the routine writes the name it finds: a u32 of its caller's.
        unsafe { write_volatile(r.rcx as *mut u32, 0) };
        r.rax = 1;
        NAMES_SKIPPED.fetch_add(1, Relaxed);
    }
}

fn of_exercise(relief: u32) -> bool {
    MUSCLE_RELIEF.contains(&relief) || WEIGHT_RELIEF.contains(&relief)
}

/// G3: the maps of an exercise relief on their torso or legs are looked for from Lucia's, or from Jason's on a man's body.
unsafe extern "win64" fn maps_asked(regs: *mut Regs) {
    // SAFETY: as above.
    let r = unsafe { &mut *regs };
    let (piece, relief, marks) = (r.rdx as u32, r.r8 as u32, Marks::all());
    if piece == 0 || marks & (READY_TRAINED | READY_THEIRS) == 0 {
        return;
    }
    let is = |of: fn(&Seat) -> &AtomicU32, lead: usize| of(&SEATS[lead]).load(Relaxed) == piece;
    let lent = if marks & READY_THEIRS != 0 {
        let Some((lead, step)) = (0..settings::LEADS).find_map(|l| Some((l, step_for(l, Marks::noted(0))?))) else { return };
        if marks & READY_OWN != 0 || relief != step.relief {
            return;
        }
        let man = marks & READY_MANS != 0;
        let lent = match (is(|s| &s.torso, lead), is(|s| &s.legs, lead)) {
            (true, _) => if man { JASON_TORSO } else { LUCIA_TORSO },
            (_, true) => if man { JASON_LEGS } else { LUCIA_LEGS },
            _ => return,
        };
        if man && NOT_JASONS.contains(&relief) {
            r.r8 = (r.r8 & !0xffff_ffff) | u64::from(LEVEL_3_RELIEF);
        }
        lent
    } else {
        match (is(|s| &s.torso, 0), is(|s| &s.legs, 0)) {
            (true, _) if of_exercise(relief) => LUCIA_TORSO,
            (_, true) if of_exercise(relief) => LUCIA_LEGS,
            _ => return,
        }
    };
    r.rdx = (r.rdx & !0xffff_ffff) | u64::from(lent);
    MAPS_LENT.fetch_add(1, Relaxed);
}

/// G5, a list's shape taken off: marked also with the switch off, for what was put on before.
unsafe extern "win64" fn taken_off_entered(regs: *mut Regs) {
    // SAFETY: as above.
    let component = unsafe { (*regs).rcx };
    // SAFETY: as above.
    let held = unsafe { worn_held(component) };
    let theirs = held.theirs().filter(|_| !held.trained());
    Marks::set(SHAPE_TRAINED, held.trained());
    Marks::set(SHAPE_THEIRS, theirs.is_some());
    if let Some((_, step)) = theirs {
        Marks::note(1, step.piece);
    }
}

/// G4, a list's shape put on.
unsafe extern "win64" fn shape_entered(regs: *mut Regs) {
    // SAFETY: as above.
    let component = unsafe { (*regs).rcx };
    let (training, hips) = (SEATS[0].active(), HIPS.load(Relaxed));
    // SAFETY: as above.
    let held = if training || hips || SEATS[1].active() { unsafe { worn_held(component) } } else { Held::default() };
    let trained = (training || hips) && held.trained();
    let shape = match LISTS.load(Relaxed) {
        // The switch off: the exercise piece is still in what the game puts on her, so it gives no shape and hers stays
        // whole. Without this it gave Lucia's muscle.
        _ if !training => Shape::Relief,
        true => held.shape.unwrap_or(Shape::Hers),
        false => Shape::Lucias,
    };
    Marks::set(SHAPE_LUCIAS, trained && shape == Shape::Lucias);
    Marks::set(SHAPE_RELIEF, trained && shape == Shape::Relief);
    Marks::set(SHAPE_TRAINED, trained);
    if trained {
        Marks::note(1, held.muscle);
    }
    let theirs = held.theirs().filter(|t| !trained && SEATS[t.0].active());
    Marks::set(SHAPE_THEIRS, theirs.is_some());
    if let Some((lead, step)) = theirs {
        // SAFETY: as above.
        let own = unsafe { own_shape(component, lead) };
        Marks::note(1, step.piece);
        // Without the game's lists as expected their shape is left alone.
        Marks::set_zones(&if LISTS.load(Relaxed) { grown_from(&own, SEATS[lead].man.load(Relaxed), step.muscle, step.weight) } else { [NONE; ZONES] });
    }
    // The hip width of her own body, trained or not. Without the game's lists as expected: hers.
    let her = hips && held.her();
    let narrowed = held.narrowed().filter(|_| her && LISTS.load(Relaxed));
    Marks::set(HIPS_HERS, her);
    Marks::set(HIPS_THREE, narrowed.is_some_and(|n| n.0 == Width::Three));
    Marks::set(HIPS_TWO, narrowed.is_some_and(|n| n.0 == Width::Two));
    Marks::set(HIPS_EARLY, narrowed.is_some() && held.width.is_none() && held.rigs != 0);
    match narrowed {
        Some((_, garment)) => Marks::set_garment(garment),
        None if her => HIPS_NOW.store(u64::from(held.garment) << 8 | HIPS_OWN | if held.followed() { HIPS_FOLLOWED } else { 0 }, Relaxed),
        None => {}
    }
}

/// The hip width the body being shaped is to have, by the marks of G4. `None`: her piece's own, or not her body.
fn hips_marked() -> Option<(u32, u8)> {
    match Marks::all() {
        m if m & HIPS_THREE != 0 => Width::Three.preset(),
        m if m & HIPS_TWO != 0 => Width::Two.preset(),
        _ => None,
    }
}

/// The shape the list being read is to have; `None`: not a trained Mandy's.
fn shape_marked() -> Option<Shape> {
    let marks = Marks::all();
    (marks & SHAPE_TRAINED != 0).then_some(match marks {
        m if m & SHAPE_LUCIAS != 0 => Shape::Lucias,
        m if m & SHAPE_RELIEF != 0 => Shape::Relief,
        _ => Shape::Hers,
    })
}

/// Puts the presets of an exercise piece (`GROWN`, `HEAVIER`) in the preset lists (`given`).
unsafe fn grown(lists: u64, piece: u32) -> bool {
    let (mut all, mut n) = ([(ZONE, 0u32); GROWN.len() + HEAVIER.len()], 0);
    let (level, weight) = (level_of(piece), weight_of(piece));
    let muscle = GROWN.iter().enumerate().filter(|(i, _)| weight.is_none() || !GROWN_WEIGHT.contains(i)).filter_map(|(_, g)| Some((g.list, g.to[level?].1)));
    for preset in muscle.chain(HEAVIER.iter().filter_map(|g| Some((g.list, g.to[weight?].1)))) {
        all[n] = preset;
        n += 1;
    }
    // SAFETY: the caller's.
    n != 0 && unsafe { given(lists, &all[..n]) }
}

/// Puts presets in the preset lists, each after what is there. `false`: they are not as expected or there is no
/// room for all, and nothing is written.
unsafe fn given(lists: u64, all: &[(usize, u32)]) -> bool {
    if !plausible(lists) {
        return false;
    }
    // SAFETY: the lists the hooked routine's caller made, in its own frame.
    let (many, at) = unsafe { (read_volatile((lists as usize + 4) as *const u32), read_volatile((lists as usize + 8) as *const u64)) };
    if many as usize != TAGS.len() || !plausible(at) {
        return false;
    }
    for list in [WHOLE, ZONE, VARIANT] {
        let list_at = at as usize + list * PRESET_LIST;
        let wanted = all.iter().filter(|p| p.0 == list).count();
        // SAFETY: one of the five lists: how many fit, how many there are, where.
        let (fit, n, to) = unsafe { (read_volatile(list_at as *const u32), read_volatile((list_at + 4) as *const u32), read_volatile((list_at + 8) as *const u64)) };
        if !plausible(to) || fit > 0x1000 || (n as usize + wanted) > fit as usize {
            return false;
        }
    }
    for (list, preset) in all {
        let list_at = at as usize + list * PRESET_LIST;
        // SAFETY: checked just above, below how many fit.
        unsafe {
            let n = read_volatile((list_at + 4) as *const u32);
            let to = read_volatile((list_at + 8) as *const u64) as usize;
            write_volatile((to + n as usize * 4) as *mut u32, *preset);
            write_volatile((list_at + 4) as *mut u32, n + 1);
        }
    }
    true
}

/// G6, a piece's presets where a shape is put on: by the marks of G4, the piece gives its own, others or none.
/// The answer's low byte is what the caller sees: 0 goes on to the next piece, 1 reads the lists.
unsafe extern "win64" fn put_on_asked(regs: *mut Regs) {
    // SAFETY: as above.
    let r = unsafe { &mut *regs };
    r.rax = 0;
    let piece = r.rdx as u32;
    if piece == MANDY_HIPS {
        if let Some((preset, tenths)) = hips_marked() {
            // SAFETY: r8 is the caller's lists.
            if unsafe { given(r.r8, &[(ZONE, preset)]) } {
                r.rax = 0x101;
                HIPS_NOW.store(u64::from(Marks::garment()) << 8 | u64::from(tenths) | if Marks::get(HIPS_EARLY) { HIPS_NOT_YET } else { 0 }, Relaxed);
            }
        }
        return;
    }
    if WIDTH_PIECES.iter().any(|w| w.0 == piece) {
        if Marks::get(HIPS_HERS) {
            r.rax = 0x100;
        }
        return;
    }
    if Marks::get(SHAPE_THEIRS) {
        // SAFETY: r8 is the caller's lists.
        r.rax = unsafe { theirs_put_on(piece, r.r8) };
        return;
    }
    let exercise = level_of(piece).is_some() || weight_of(piece).is_some();
    let (hers, weight, calves) = (MANDY_SHAPE.contains(&piece), MANDY_WEIGHT.contains(&piece), piece == MANDY_CALVES);
    let told = SHAPE_PIECES.iter().any(|s| s.0 == piece);
    if !exercise && !hers && !weight && !calves && !told {
        return;
    }
    let Some(shape) = shape_marked() else { return };
    if exercise && shape == Shape::Hers {
        // SAFETY: r8 is the caller's lists.
        if unsafe { grown(r.r8, piece) } {
            r.rax = 0x101;
            SHAPES_GROWN.fetch_add(1, Relaxed);
        }
        return;
    }
    // With weight alone her muscle stays her own.
    let gains = weight_of(Marks::noted(1));
    let hers = hers && (gains.is_none() || level_of(Marks::noted(1)).is_some());
    let gone = told
        || match shape {
            Shape::Hers => hers || weight || (calves && gains.is_some()),
            Shape::Lucias => hers,
            Shape::Relief => exercise,
        };
    if gone {
        r.rax = 0x100;
        SHAPES_LET_GO.fetch_add(1, Relaxed);
    }
}

/// The most presets the exercise piece gives on anyone but Mandy: a zone's each, and those of a piece of their own.
const MOST_GIVEN: usize = ZONES + 3;

/// Gives those of the zones in `zones`, after the presets of `own`, their own piece where the exercise's goes: it gave way in the
/// list, and what it gives to the rest of the body is to stay.
unsafe fn theirs_given(lists: u64, own: u32, zones: impl Iterator<Item = (usize, i8)>) -> bool {
    let (mut all, mut n) = ([(ZONE, 0u32); MOST_GIVEN], 0);
    if let Some((_, whole, variants)) = shapes::OF_THEIR_OWN.iter().find(|p| p.0 == own) {
        for (list, preset) in [(WHOLE, *whole), (VARIANT, variants[0]), (VARIANT, variants[1])] {
            if preset != 0 {
                all[n] = (list, preset);
                n += 1;
            }
        }
    }
    for (zone, value) in zones {
        all[n].1 = preset_of(zone, value);
        n += 1;
    }
    // SAFETY: the caller's.
    n != 0 && unsafe { given(lists, &all[..n]) }
}

/// Whose exercise piece the marks of this thread noted.
fn noted_lead(piece: u32) -> usize {
    usize::from(!kept(0, piece))
}

/// G6 on anyone but Mandy: the exercise piece gives the presets of the zones that grow and nothing of its own, and what they
/// have of their own for those zones gives way. The answer as in `put_on_asked`.
unsafe fn theirs_put_on(piece: u32, lists: u64) -> u64 {
    let (noted, zones) = (Marks::noted(1), Marks::zones());
    if piece == noted {
        let to = zones.iter().copied().enumerate().filter(|z| z.1 != NONE);
        // SAFETY: the caller's.
        let put = unsafe { theirs_given(lists, SEATS[noted_lead(piece)].own(), to) };
        if put {
            SHAPES_GROWN.fetch_add(1, Relaxed);
        }
        return if put { 0x101 } else { 0x100 };
    }
    let gone = (0..settings::LEADS).any(|l| PLAIN[l] == piece || kept(l, piece)) || zone_of(piece).is_some_and(|(zone, _)| zone < ZONES && zones[zone] != NONE);
    if !gone {
        return 0;
    }
    SHAPES_LET_GO.fetch_add(1, Relaxed);
    0x100
}

/// G7, the same where a shape is taken off: nothing is left out, and `GROWN` goes with the muscle piece's own,
/// so that all that was put on comes off. On anyone but Mandy, every zone that may have been written.
unsafe extern "win64" fn taken_off_asked(regs: *mut Regs) {
    // SAFETY: as above.
    let r = unsafe { &mut *regs };
    r.rax = 0;
    if Marks::get(SHAPE_THEIRS) {
        if LISTS.load(Relaxed) && r.rdx as u32 == Marks::noted(1) {
            // One of each zone: only which zone it is of counts here.
            // SAFETY: as in G6; the call then goes on as below.
            unsafe { theirs_given(r.r8, SEATS[noted_lead(r.rdx as u32)].own(), (0..ZONES).map(|z| (z, 0))) };
        }
        return;
    }
    if LISTS.load(Relaxed) && Marks::get(SHAPE_TRAINED) {
        // SAFETY: as in G6, nothing for any other piece; the call then goes on and puts the piece's own after them.
        unsafe { grown(r.r8, r.rdx as u32) };
    }
}

/// Whether the game's lists are in the order of `TAGS`.
fn lists_as_read(base: usize) -> bool {
    (0..TAGS.len()).all(|i| mem::u32(base + PRESET_TAGS + 4 * i) == Some(TAGS[i]))
}

/// The seven, each checked against its bytes; none at all if one is not as this build has it.
fn patches(base: usize) -> Result<Vec<Patch>, String> {
    let site = |p: Patch, bytes: [u8; 5]| if p.expected == bytes { Ok(p) } else { Err(format!("{}: the call is {:02x?}", p.what, p.expected)) };
    Ok(vec![
        hook::hook_entry(base + READY, &ENTRY, ready_entered, "fitness: an outfit made ready (G1)")?,
        site(hook::redirect_call(base + NAME_SITE, base + NAME_OF, name_asked, true, "fitness: the relief's name (G2)")?, NAME_SITE_BYTES)?,
        site(hook::redirect_call(base + MAPS_SITE, base + MAPS_OF, maps_asked, false, "fitness: the relief's maps (G3)")?, MAPS_SITE_BYTES)?,
        hook::hook_entry(base + SHAPE_ON, &ENTRY, shape_entered, "fitness: the shape, put on (G4)")?,
        hook::hook_entry(base + SHAPE_OFF, &ENTRY, taken_off_entered, "fitness: the shape, taken off (G5)")?,
        site(hook::redirect_call(base + ON_SITE, base + PRESETS_OF, put_on_asked, true, "fitness: shape pieces, put on (G6)")?, ON_SITE_BYTES)?,
        site(hook::redirect_call(base + OFF_SITE, base + PRESETS_OF, taken_off_asked, true, "fitness: shape pieces, taken off (G7)")?, OFF_SITE_BYTES)?,
    ])
}

/// Right after `wears::install`, before a save is loaded.
pub fn install(base: usize) {
    BASE.store(base, Relaxed);
    STATS.store(stats_as_read(base), Relaxed);
    match patches(base).and_then(|p| hook::write_live(&p).map(|()| p.len())) {
        Ok(n) => {
            PLACED.store(true, Relaxed);
            crate::log(&format!("fitness: hooks placed: {n} of 7 (G1 to G7): the game's exercise shows on who is in Lucia's place and in Jason's"));
        }
        Err(e) => crate::log(&format!("fitness: the hooks were NOT placed (none of the 7), no one but Lucia and Jason themselves shows the exercise: {e}")),
    }
    LISTS.store(lists_as_read(base), Relaxed);
    crate::log(&format!(
        "fitness: the stats of exercise {}",
        if STATS.load(Relaxed) { "read every 2 s with the game's natives" } else { "NOT read (the game's natives are not as this build has them)" }
    ));
}

/// What `step` said last, and when.
struct Said {
    counts: (u64, u64, u64, u64, u64, u64),
    seen: [Seen; settings::LEADS],
    hips: u64,
    at: Option<Instant>,
}
/// The exercise pieces seen on a lead's skin and elsewhere, and the lead's two stats.
type Seen = (u32, u32, i64, i64);
static SAID: Mutex<Said> = Mutex::new(Said { counts: (0, 0, 0, 0, 0, 0), seen: [(0, 0, i64::MIN, i64::MIN); settings::LEADS], hips: HIPS_OWN, at: None });

/// Her hip width as the log says it.
fn hips_said(now: u64) -> String {
    match (now >> 8, now & 0xf) {
        (0, _) => "fitness: her hip width is her own, 0.6".into(),
        (garment, HIPS_OWN) if now & HIPS_FOLLOWED != 0 => format!("fitness: her hip width is her own, 0.6, with the garment {garment:08x} on: its waistband follows her hips"),
        (garment, HIPS_OWN) => format!("fitness: her hip width is her own, 0.6, with the garment {garment:08x} on"),
        (garment, tenths) => {
            let rigs = follows(garment as u32);
            let why = match (now & HIPS_NOT_YET != 0, waist::following(rigs)) {
                (false, _) => String::new(),
                (true, false) => format!(" ({})", waist::why_not(rigs)),
                (true, true) => " (its waistband was corrected just after she was dressed: 0.6 when she is next dressed)".into(),
            };
            format!("fitness: her hip width is 0.{tenths} in place of 0.6, for the garment {garment:08x}{why}")
        }
    }
}

fn piece_said(lead: usize, p: u32) -> String {
    match step_for(lead, p) {
        None => "none seen".into(),
        Some(s) => format!("{p:08x} (muscle {}{}, weight {})", s.muscle.min(4), if s.muscle == 5 { " with steroids" } else { "" }, s.weight),
    }
}

fn stat_said(v: i64) -> String {
    if v == i64::MIN { "not read".into() } else { v.to_string() }
}

/// Ten times a second, on the mod's thread.
pub fn step() {
    switches();
    // The switch itself, not who it shows on: the mod turned off is no turn of it. Told after `switches`.
    let now = settings::fitness();
    if is_turn(SWITCH.swap(1 + u8::from(now), Relaxed), now) && PLACED.load(Relaxed) {
        TURNED.iter().for_each(|t| t.store(true, Release));
    }
    let Ok(mut said) = SAID.lock() else { return };
    if said.at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
        return;
    }
    said.at = Some(Instant::now());
    let base = BASE.load(Relaxed);
    if PLACED.load(Relaxed) && !LISTS.load(Relaxed) && lists_as_read(base) {
        LISTS.store(true, Relaxed);
        crate::log("fitness: the game's lists of shape presets are as this build has them: who trains has their own shape");
    }
    let counts = (READIED.load(Relaxed), NAMES_SKIPPED.load(Relaxed), MAPS_LENT.load(Relaxed), SHAPES_LET_GO.load(Relaxed), FULL.load(Relaxed), SHAPES_GROWN.load(Relaxed));
    if counts != said.counts {
        crate::log(&format!(
            "fitness: outfits with an exercise piece on the skin of who shows it ({} / {}) made ready {} (+{}); names of relief skipped {}; maps from Lucia's or Jason's skins {}; shape pieces let go {}; their own shape grown {}{}",
            settings::character(0).name,
            settings::character(1).name,
            counts.0,
            counts.0 - said.counts.0,
            counts.1,
            counts.2,
            counts.3,
            counts.5,
            if counts.4 != 0 { format!("; threads without a mark: {}", counts.4) } else { String::new() }
        ));
        said.counts = counts;
    }
    for (lead, seat) in SEATS.iter().enumerate() {
        let seen = (seat.on_skin.load(Relaxed), seat.elsewhere.load(Relaxed), seat.muscle.load(Relaxed), seat.weight.load(Relaxed));
        if seen != said.seen[lead] {
            crate::log(&format!(
                "fitness: exercise piece on {}'s skin {}; on another body {}; {}'s stats: muscle (29) {}, weight (14) {}",
                settings::character(lead).name,
                piece_said(lead, seen.0),
                piece_said(lead, seen.1),
                LEADS[lead],
                stat_said(seen.2),
                stat_said(seen.3)
            ));
            said.seen[lead] = seen;
        }
    }
    let hips = HIPS_NOW.load(Relaxed);
    if hips != said.hips {
        crate::log(&hips_said(hips));
        said.hips = hips;
    }
}

// The leads' exercise stats: read only, with the game's own natives, on its script thread.

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The natives and what they call are as this build has them.
static STATS: AtomicBool = AtomicBool::new(false);
static READ_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// The native that gives a character's id, and its bytes.
const PLAYER_ID: usize = 0x450_11f0;
#[rustfmt::skip]
const PLAYER_ID_CODE: [u8; 101] = [
    0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x43, 0x48, 0x8d, 0x3d, 0xd9,
    0x32, 0x5d, 0x06, 0x48, 0x89, 0xf9, 0xe8, 0x31, 0x39, 0xb0, 0xfb, 0x48, 0x8b, 0x06, 0x48, 0x8d, 0x5c, 0x24, 0x2c, 0x48,
    0x89, 0xd9, 0x8b, 0x10, 0xe8, 0x4f, 0x5b, 0x01, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0x8b, 0x03, 0x48, 0xc7, 0x01, 0x00, 0x00,
    0x00, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0x89, 0x01, 0x48, 0x89, 0xf9, 0x48, 0x83, 0xc4, 0x30, 0x5b, 0x5f, 0x5e, 0xe9, 0x6d,
    0xc8, 0x89, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0x6d, 0x73, 0x22, 0x5d, 0xcb, 0x8a, 0xde, 0x0c, 0x48, 0x89, 0x08, 0xeb,
    0xab,
];
/// The native that reads a stat, and its bytes.
const STAT: usize = 0x4bf_3c60;
#[rustfmt::skip]
const STAT_CODE: [u8; 84] = [
    0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x33, 0x48, 0x8d, 0x3d, 0x6a, 0x08,
    0xee, 0x05, 0x48, 0x89, 0xf9, 0xe8, 0xc2, 0x0e, 0x41, 0xfb, 0x48, 0x8b, 0x06, 0x8b, 0x08, 0x8b, 0x50, 0x08, 0xe8, 0x35,
    0x53, 0x01, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0x48, 0x98, 0x48, 0x89, 0x01, 0x48, 0x89, 0xf9, 0x48, 0x83, 0xc4, 0x28, 0x5f,
    0x5e, 0xe9, 0x0e, 0x9e, 0x1a, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0x5a, 0x1f, 0x57, 0x99, 0x0b, 0x2e, 0xea, 0x5b, 0x48,
    0x89, 0x08, 0xeb, 0xbb,
];
/// What they call, checked too before they are used.
#[rustfmt::skip]
const CALLED: [(usize, &[u8]); 5] = [
    (0x451_6d70, &[0x56, 0x48, 0x83, 0xec, 0x20, 0x48, 0x89, 0xce, 0x89, 0xd1, 0xe8, 0xd1, 0x15, 0x70, 0xfc, 0x48, 0x85, 0xc0, 0x74, 0x0b,
        0x8b, 0x40, 0x04, 0x89, 0x06, 0x48, 0x83, 0xc4, 0x20, 0x5e, 0xc3, 0x31, 0xc0, 0xeb, 0xf4]),
    (0x4c0_8fc0, &[0x56, 0x48, 0x83, 0xec, 0x20, 0x89, 0xd6, 0xe8, 0x54, 0xdc, 0xf2, 0xfc, 0x48, 0x85, 0xc0, 0x74, 0x15, 0x48, 0x05, 0xa8,
        0x00, 0x00, 0x00, 0x89, 0xf2, 0x48, 0x89, 0xc1, 0x48, 0x83, 0xc4, 0x20, 0x5e, 0xe9, 0xda, 0x44, 0x2b, 0x01, 0x31, 0xc0, 0x48, 0x83,
        0xc4, 0x20, 0x5e, 0xc3]),
    (0x5eb_d4c0, &[0x83, 0xfa, 0x24, 0x7f, 0x07, 0x48, 0x63, 0xc2, 0x8b, 0x04, 0x81, 0xc3, 0x31, 0xc0, 0xc3]),
    (0x0c1_8350, &[0x56, 0x48, 0x8b, 0x15, 0x50, 0x34, 0xd3, 0x09, 0x8b, 0x82, 0x48, 0x01, 0x00, 0x00, 0x48, 0x8b, 0x92, 0x50, 0x01, 0x00, 0x00]),
    (0x1b3_6c20, &[0x56, 0x57, 0x48, 0x8b, 0x15, 0x7f, 0x4b, 0xe1, 0x08, 0x8b, 0x82, 0x48, 0x01, 0x00, 0x00, 0x48, 0x85, 0xc0, 0x0f, 0x84, 0xb5]),
];
/// The game's table of characters: must be there before the natives are called.
const CHARACTERS: usize = 0xa94_b7a8;
/// Lucia and Jason, and their two exercise stats.
const IDENTITY: [u32; settings::LEADS] = [0xd058_819f, 0x072b_3ff4];
const MUSCLE_STAT: u64 = 29;
const WEIGHT_STAT: u64 = 14;
const EVERY: Duration = Duration::from_secs(2);

fn stats_as_read(base: usize) -> bool {
    let same = |at: usize, code: &[u8]| {
        let mut b = vec![0u8; code.len()];
        mem::bytes(base + at, &mut b) && b == code
    };
    same(PLAYER_ID, &PLAYER_ID_CODE) && same(STAT, &STAT_CODE) && CALLED.iter().all(|(at, code)| same(*at, code))
}

// The level of now, and what an outfit put together for whoever is in the lead's place is to hold of it.

/// The game's exercise tables: muscle, weight and the piece of each row.
#[rustfmt::skip]
const LUCIAS_TABLE: [(u32, u32, u32); 17] = [
    (40, 40, PLAIN[0]), (40, 60, 0x0493_f95d), (40, 80, 0x22a1_5897), (40, 100, 0x29a6_278b),
    (60, 40, 0xe321_3548), (60, 60, 0xd3dd_051d), (60, 80, 0xd3dd_051d), (60, 100, 0xd3dd_051d),
    (80, 40, 0x595d_fcfc), (80, 60, 0x7a9c_f563), (80, 80, 0xd3dd_051d), (80, 100, 0xd3dd_051d),
    (90, 40, 0x4f23_a9d1), (90, 60, 0x7a9c_f563), (90, 80, 0x7a9c_f563), (90, 100, 0x7a9c_f563),
    (100, 40, LEVEL_4),
];
#[rustfmt::skip]
const JASONS_TABLE: [(u32, u32, u32); 16] = [
    (40, 40, PLAIN[1]), (40, 60, 0xbe86_72b5), (40, 80, 0xac77_002e), (40, 100, 0xd88f_e72d),
    (60, 40, 0x1542_86cd), (60, 60, 0xbe09_7ca3), (60, 80, 0xbe09_7ca3), (60, 100, 0xbe09_7ca3),
    (80, 40, 0x8595_c4c1), (80, 60, 0xd630_4f1e), (80, 80, 0xbe09_7ca3), (80, 100, 0xbe09_7ca3),
    (100, 40, 0x01b5_8f25), (100, 60, 0xd630_4f1e), (100, 80, 0xd630_4f1e), (100, 100, 0xd630_4f1e),
];
const TABLES: [&[(u32, u32, u32)]; settings::LEADS] = [&LUCIAS_TABLE, &JASONS_TABLE];
/// Lucia's level 4, and the piece in its place with steroids: the same stats.
const LEVEL_4: u32 = 0x4eec_8703;
const LEVEL_4_STEROIDS: u32 = 0x60b2_aa8f;

/// The layout of the table of characters.
const GROUPS_N: usize = 0x148;
const GROUPS: usize = 0x150;
const GROUP_EACH: usize = 0x1710;
const PLACE_EACH: usize = 0x170;
const PLACE_STATS: usize = 0xb0;

/// The place of the character `id`. Reads only.
fn place_of(table: usize, id: u32) -> Option<usize> {
    let (groups, n) = (mem::u64(table + GROUPS)? as usize, mem::u32(table + GROUPS_N)? as usize);
    (0..n.min(64)).map(|g| groups + g * GROUP_EACH).find_map(|group| {
        let mut marks = [0x80u8; 16];
        mem::bytes(group, &mut marks);
        (0..16).filter(|i| marks[*i] < 0x80).map(|i| group + 16 + i * PLACE_EACH).find(|p| mem::u32(*p) == Some(id))
    })
}

/// The two stats as they are at this moment. Reads only, any thread.
fn stats_at(place: usize, id: u32) -> Option<(u32, u32)> {
    let stat = |which: u64| mem::u32(place + PLACE_STATS + 4 * which as usize);
    let now = (stat(MUSCLE_STAT)?, stat(WEIGHT_STAT)?);
    (place >= 0x1_0000 && mem::u32(place) == Some(id)).then_some(now)
}

/// Whether the game's two stats of a lead are those of `piece`, if they can be told.
fn stats_of(lead: usize, piece: u32) -> Option<bool> {
    let place = SEATS[lead].place.load(Relaxed);
    if place == 0 {
        return None;
    }
    let now = stats_at(place, SEATS[lead].place_id.load(Relaxed))?;
    let row = TABLES[lead].iter().find(|t| (t.0, t.1) == now)?.2;
    Some(row == piece || (row == LEVEL_4 && piece == LEVEL_4_STEROIDS))
}

/// A session starts: the game puts each lead's piece on them again, so what was known is dropped.
pub fn session_starts() {
    for seat in &SEATS {
        seat.level.store(0, Relaxed);
        seat.level_before.store(0, Relaxed);
    }
    #[cfg(feature = "trial")]
    crate::trial::session_starts();
}

/// The levels of muscle alone that the test button goes through.
#[cfg(feature = "trial")]
pub fn trial_levels(lead: usize) -> Vec<u32> {
    STEPS[lead].iter().filter(|s| s.weight == 0).map(|s| s.piece).collect()
}
/// The piece of the level chosen with the button.
#[cfg(feature = "trial")]
fn trial_piece(lead: usize) -> Option<u32> {
    trial_levels(lead).get(crate::trial::level(lead).checked_sub(1)?).copied()
}
/// The pieces the button has put on, a bit for each level: the game puts its next outfits together on what is worn,
/// so one can come back in them.
#[cfg(feature = "trial")]
static TRIAL_PUT: [AtomicU8; settings::LEADS] = [const { AtomicU8::new(0) }; settings::LEADS];
#[cfg(feature = "trial")]
fn put_by_the_button(lead: usize, piece: u32) -> bool {
    let put = TRIAL_PUT[lead].load(Relaxed);
    piece != 0 && piece != SEATS[lead].own() && trial_levels(lead).iter().enumerate().any(|(i, p)| *p == piece && put & 1 << i != 0) && stats_of(lead, piece) != Some(true)
}

/// The level and the one before after an outfit that brings `brought` (its exercise pieces, in order) is asked
/// for the lead. An outfit with none tells nothing.
fn after((level, before): (u32, u32), brought: &[u32], stats_of: impl Fn(u32) -> Option<bool>) -> (u32, u32) {
    let Some((&last, others)) = brought.split_last() else { return (level, before) };
    let old = others.iter().rev().copied().find(|p| *p != last);
    if last == level {
        return (level, old.unwrap_or(before));
    }
    if level != 0 && last == before && stats_of(last) == Some(false) {
        return (level, before);
    }
    (last, old.unwrap_or(level))
}

/// An outfit the game put together is asked for the lead (`wears`). `theirs`: on the body of who is in their place; one on the
/// lead's own that brings the plain piece tells nothing.
pub fn asked(lead: usize, pieces: &[(u32, u32)], theirs: bool) {
    let seat = &SEATS[lead];
    // A piece of the character's own is no level, unless the stats say so.
    let tells = |p: u32| (kept(lead, p) || p == PLAIN[lead]) && (p != seat.own() || stats_of(lead, p) == Some(true));
    let brought: Vec<u32> = pieces.iter().map(|p| p.0).filter(|p| tells(*p)).collect();
    if !theirs && brought.contains(&PLAIN[lead]) {
        return;
    }
    // What the test button put on comes back in the game's outfits: not a level of the game's.
    #[cfg(feature = "trial")]
    let brought: Vec<u32> = brought.into_iter().filter(|p| *p == seat.level.load(Relaxed) || !put_by_the_button(lead, *p)).collect();
    let was = (seat.level.load(Relaxed), seat.level_before.load(Relaxed));
    let now = after(was, &brought, |p| stats_of(lead, p));
    if now != was {
        seat.level.store(now.0, Relaxed);
        seat.level_before.store(now.1, Relaxed);
    }
    if now.0 != was.0 {
        crate::log(&format!("fitness: the game puts the piece of {}'s level on {}: {}", LEADS[lead], settings::character(lead).name, level_said(lead, now.0)));
    }
}

/// The piece of the lead's level (`PLAIN`: none for who is in their place). `None`: not known, or the exercise is off: outfits
/// keep what they bring.
fn level_now(lead: usize) -> Option<u32> {
    Some(SEATS[lead].level.load(Relaxed)).filter(|p| *p != 0 && SEATS[lead].active())
}

/// The exercise piece of a list that counts: the last (0: none, as at the plain level), the character's own only if there is no other.
fn exercise_of(lead: usize, pieces: &[(u32, u32)]) -> u32 {
    let own = SEATS[lead].own();
    let last = |but: u32| pieces.iter().rev().map(|p| p.0).find(|p| kept(lead, *p) && *p != but);
    last(own).or_else(|| last(0)).unwrap_or(0)
}

/// Whether `held` is the piece of the level `now`; at the plain one also none, or one of the character's `own`.
fn of_level(now: u32, held: u32, own: u32) -> bool {
    if PLAIN.contains(&now) { held == 0 || held == own } else { held == now }
}

/// What a list is to hold in place of what it does (`PLAIN`: none). `None`: it stays as it is.
/// `ruled`: the outfit was put together by the game for the lead on the character's body (`wears`), not one of the story's.
fn due(lead: usize, held: u32, ruled: bool) -> Option<u32> {
    // The level of the test button stands for the game's, and none of the button's stays after it.
    #[cfg(feature = "trial")]
    if on(lead) {
        if let Some(piece) = trial_piece(lead) {
            return (held != piece).then_some(piece);
        }
        if put_by_the_button(lead, held) && level_now(lead) != Some(held) {
            return Some(level_now(lead).unwrap_or(PLAIN[lead]));
        }
    }
    if !ruled {
        return None;
    }
    // A piece the stats bear out is never taken away, even if its coming was missed.
    level_now(lead).filter(|now| !of_level(*now, held, SEATS[lead].own()) && !(held != 0 && stats_of(lead, held) == Some(true)))
}

/// A list with the exercise piece `now` where the game puts it, right after the torso, and no other. At the plain level only what the
/// character has of their own there.
fn with_level(lead: usize, all: Vec<(u32, u32)>, now: u32) -> Vec<(u32, u32)> {
    let seat = &SEATS[lead];
    let own = seat.own();
    let mut out: Vec<(u32, u32)> = all.into_iter().filter(|p| !kept(lead, p.0) && (own == 0 || p.0 != own)).collect();
    let goes = if now == PLAIN[lead] { own } else { now };
    if goes != 0 {
        let at = out.iter().position(|p| p.0 == seat.torso.load(Relaxed)).map_or(out.len(), |i| i + 1);
        out.insert(at, (goes, 0x44e2_1c90));
    }
    out
}

/// The pieces made of an outfit asked for, for who is in the lead's place, at the level of now. With a level's piece on, none of
/// their own beside it: which of the two the game would keep is not known, and what theirs gives is given with the level's (G6).
pub fn levelled(lead: usize, mut all: Vec<(u32, u32)>, ruled: bool) -> Vec<(u32, u32)> {
    let (held, own) = (exercise_of(lead, &all), SEATS[lead].own());
    #[cfg(feature = "trial")]
    if let Some(level) = crate::trial::level(lead).checked_sub(1) {
        TRIAL_PUT[lead].fetch_or(1 << level, Relaxed);
    }
    let Some(now) = due(lead, held, ruled) else {
        if own != 0 && held != 0 && held != own {
            all.retain(|p| p.0 != own);
        }
        return all;
    };
    if let Ok(mut said) = LEVELLED[lead].lock() {
        if *said != (held, now) {
            *said = (held, now);
            crate::log(&format!(
                "fitness: an outfit asked for {} has {}, {}'s level is {}: made with it (said once for each)",
                settings::character(lead).name,
                level_said(lead, held),
                LEADS[lead],
                level_said(lead, now)
            ));
        }
    }
    with_level(lead, all, now)
}
static LEVELLED: [Mutex<(u32, u32)>; settings::LEADS] = [const { Mutex::new((0, 0)) }; settings::LEADS];

/// Whether a look made here, asked for again, is at the game's level of now.
pub fn holds_level(lead: usize, made: &[(u32, u32)], ruled: bool) -> bool {
    due(lead, exercise_of(lead, made), ruled).is_none()
}

/// The part of a look's key for the level (0: the plain one, or not told): as `states::signature`.
pub fn level_key(lead: usize) -> u64 {
    #[cfg(feature = "trial")]
    if let Some(piece) = trial_piece(lead) {
        return u64::from(piece).wrapping_mul(0x5bd1_e995_7f4a_7c15);
    }
    level_now(lead).filter(|p| *p != PLAIN[lead]).map_or(0, |p| u64::from(p).wrapping_mul(0x9e37_79b9_7f4a_7c15))
}

fn level_said(lead: usize, p: u32) -> String {
    if kept(lead, p) { format!("the piece {p:08x}") } else { "no exercise piece".into() }
}

/// Whether what the one in the lead's place has on is at their level: told when it is not for two reads in a row, and once it is again.
fn watch(lead: usize) {
    let Some(worn) = crate::wears::worn_now(lead) else { return };
    let (held, lost, who) = (exercise_of(lead, &worn), &SEATS[lead].lost, settings::character(lead).name);
    match (due(lead, held, true), lost.load(Relaxed)) {
        (Some(now), n @ 0..=1) => {
            lost.store(n + 1, Relaxed);
            if n == 1 {
                crate::log(&format!("fitness: NOT at the level: what {who} has on has {}, {}'s level is {}", level_said(lead, held), LEADS[lead], level_said(lead, now)));
            }
        }
        (None, n) if n != 0 => {
            lost.store(0, Relaxed);
            if n == 2 {
                crate::log(&format!("fitness: what {who} has on is at the level again: {}", level_said(lead, held)));
            }
        }
        _ => {}
    }
}

/// Whether a lead's stats are read: while they show on who is in their place, and for who is to have their own look back (`the_leads`).
fn stats_told(lead: usize) -> bool {
    on(lead) || settings::swapped(lead) && (settings::restore() || !settings::changed(lead))
}

/// Every frame, on the game's script thread (VISE): the exercise stats of each lead, every 2 s (`stats_told`). Reads only.
pub fn frame() {
    let base = BASE.load(Relaxed);
    if base == 0 || !(0..settings::LEADS).any(stats_told) || !STATS.load(Relaxed) || crate::wears::player() < 0x1_0000 || crate::wears::busy() {
        return;
    }
    let Ok(mut at) = READ_AT.try_lock() else { return };
    if at.is_some_and(|t| t.elapsed() < EVERY) {
        return;
    }
    *at = Some(Instant::now());
    let Some(table) = mem::u64(base + CHARACTERS).filter(|t| *t >= 0x1_0000) else { return };
    for lead in (0..settings::LEADS).filter(|l| stats_told(*l)) {
        // SAFETY: the natives were checked whole with what they call (`install`); on the game's script
        // thread, with the arguments the scripts give them.
        unsafe { stats_read(base, table as usize, lead) };
        if on(lead) {
            watch(lead);
        }
    }
}

/// Reads a lead's two stats and finds their place in the game's table.
unsafe fn stats_read(base: usize, table: usize, lead: usize) {
    let seat = &SEATS[lead];
    // SAFETY: the caller's.
    let (id, muscle, weight) = unsafe {
        let id = crate::states::native(base, PLAYER_ID, &[u64::from(IDENTITY[lead])]) as u32;
        let stat = |which: u64| crate::states::native(base, STAT, &[u64::from(id), which]) as i64;
        (id, stat(MUSCLE_STAT), stat(WEIGHT_STAT))
    };
    seat.muscle.store(muscle, Relaxed);
    seat.weight.store(weight, Relaxed);
    // Their place, for `stats_of`: only while it says what the natives do.
    let place = place_of(table, id).filter(|p| stats_at(*p, id).is_some_and(|s| (i64::from(s.0), i64::from(s.1)) == (muscle, weight)));
    seat.place_id.store(id, Relaxed);
    if seat.place.swap(place.unwrap_or(0), Relaxed) == 0 && place.is_some() {
        crate::log(&format!("fitness: {}'s stats are found in the game's own table too: muscle {muscle}, weight {weight}", LEADS[lead]));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Held by each test that turns switches (they run at once).
    use crate::waist::SWITCHES;

    /// The bit of the first rig of `waistrigs`.
    const MID: u8 = 1;

    /// The hooks do something with Mandy picked, and nothing with anyone else.
    #[test]
    fn only_with_mandy() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let before = (PLACED.swap(true, Relaxed), SEATS[0].active(), HIPS.load(Relaxed));
        step();
        assert!(SEATS[0].active() && !SEATS[1].active() && HIPS.load(Relaxed));
        settings::SOMEONE_ELSE.with(|s| s.set(true));
        step();
        assert!(!SEATS[0].active() && !SEATS[1].active() && !HIPS.load(Relaxed));
        PLACED.store(before.0, Relaxed);
        SEATS[0].active.store(before.1, Relaxed);
        HIPS.store(before.2, Relaxed);
    }

    /// (piece, slot, what it is made from), as the kits of the game's models have them (2026-12-22). In the order of
    /// each look as the game gave it (logs of 2026-12-16 and 17), its body and what shapes it.
    const VICKI: &[(u32, u32, u32)] = &[(0x0e90_6361, TORSO_SLOT, TORSO_FROM), (0x322b_75c7, LEGS_SLOT, LEGS_FROM), (0xd8e9_5667, HEAD_SLOT, 0x7ba0_8190)];
    const VALENTINA: &[(u32, u32, u32)] = &[(MANDY_TORSO, TORSO_SLOT, TORSO_FROM), (MANDY_LEGS, LEGS_SLOT, LEGS_FROM), (0x58be_41ae, HEAD_SLOT, 0xca20_d9e7)];
    #[rustfmt::skip]
    const BAELUXE: &[(u32, u32, u32)] = &[
        (0x2735_6b9f, HEAD_SLOT, 0x3110_9eef), (0xd164_02d4, TORSO_SLOT, TORSO_FROM), (0x19c2_5032, LEGS_SLOT, LEGS_FROM), (0x029a_864c, 0x2f4a_4518, 0),
        (0xf63c_6e35, 0x0fb7_213c, 0), (0x84e7_9dec, 0x79e3_b7fc, 0), (0x6323_2aad, 0x455c_2057, 0), (0x614a_7a97, 0x7676_01ee, 0), (0xcef8_4f6f, 0xfec9_c3cd, 0),
        (0xbebc_752e, 0xaf40_1fa6, 0), (0xe180_d739, 0x127b_fc6a, 0), (0xe0ca_00f5, 0x1bf7_abf8, 0), (0xec95_3a4a, 0xb9cb_66e9, 0), (0x28f2_d850, 0x3d02_1a99, 0),
        (0x8d32_00df, 0x6a11_0f78, 0), (0x1eb1_d72e, 0xbd8b_3095, 0), (0x55d4_5e0a, 0x06ac_e83b, 0), (0x1d70_a417, 0x8908_2bae, 0), (0x2d02_bc5c, 0x209f_6d73, 0),
        (0x37bd_1cac, 0x90dc_c65a, 0), (0x78db_dd55, 0x5cd3_731a, 0), (0x917f_47d3, 0xa024_7e2d, 0),
    ];
    const MIA: &[(u32, u32, u32)] = &[(0x499d_a9b2, TORSO_SLOT, 0x904b_9e7a), (0x09a9_d095, LEGS_SLOT, 0x9e82_0110), (0xb935_6d6d, HEAD_SLOT, 0x3f5f_addc)];
    #[rustfmt::skip]
    const CAL: &[(u32, u32, u32)] = &[
        (0x7333_67a8, TORSO_SLOT, 0xee1d_ee1c), (0x53a7_5c53, LEGS_SLOT, 0xc2f6_6410), (0xead1_ed64, HEAD_SLOT, 0x5339_fb03), (0xa637_3898, 0x6a11_0f78, 0),
        (0xa17d_42f0, 0xb9cb_66e9, 0), (0x0ff1_d707, 0x7676_01ee, 0), (0x1eb1_d72e, 0xbd8b_3095, 0), (0x01d6_7bf7, 0x455c_2057, 0), (0x900f_9e51, 0x0fb7_213c, 0),
        (0xc411_ae2b, 0x3d02_1a99, 0), (0x4cb3_cefc, 0xaf40_1fa6, 0), (0x1f79_cdae, 0x06ac_e83b, 0), (0x7788_59ce, 0x5cd3_731a, 0), (0x37bd_1cac, 0x90dc_c65a, 0),
        (0x722c_a710, 0x6dd0_c267, 0), (0x5fa9_4a74, 0x2f4a_4518, 0), (0x6681_da2c, 0x472d_14af, 0), (0xd101_d677, 0xa024_7e2d, 0), (0xc5c3_ad9c, 0x79e3_b7fc, 0),
    ];
    /// Chart Bachelor, on whom one of Jason's own levels is part of the look.
    #[rustfmt::skip]
    const CHART: &[(u32, u32, u32)] = &[
        (0x7333_67a8, TORSO_SLOT, 0xee1d_ee1c), (0x53a7_5c53, LEGS_SLOT, 0xc2f6_6410), (0x5188_7a87, HEAD_SLOT, 0x3992_e4af), (0xac77_002e, EXERCISE_SLOT, 0),
    ];
    /// Kat, with a piece of her own in the exercise's slot, of a look other than her first.
    const KAT: &[(u32, u32, u32)] = &[(MANDY_TORSO, TORSO_SLOT, TORSO_FROM), (MANDY_LEGS, LEGS_SLOT, LEGS_FROM), (0xc1fe_4f6c, HEAD_SLOT, 0xf8c5_c265), (0xc91c_e06d, EXERCISE_SLOT, 0)];
    /// What those bodies are made from, in turn.
    #[rustfmt::skip]
    const ROOTS: [(u32, u32); 6] = [
        (TORSO_FROM, WOMANS[0]), (0x904b_9e7a, WOMANS[0]), (0xee1d_ee1c, MANS[0]), (LEGS_FROM, WOMANS[1]), (0x9e82_0110, WOMANS[1]), (0xc2f6_6410, MANS[1]),
    ];
    /// Mandy's body with the head of Debora, whose kit has the very same twelve shape pieces.
    #[rustfmt::skip]
    const DEBORA: &[(u32, u32, u32)] = &[
        (0x80b1_8013, HEAD_SLOT, 0xbb5a_1264), (MANDY_TORSO, TORSO_SLOT, TORSO_FROM), (MANDY_LEGS, LEGS_SLOT, LEGS_FROM), (0xe50b_1137, 0x6dd0_c267, 0),
        (0xe2cf_81e3, 0xb9cb_66e9, 0), (0x78db_dd55, 0x5cd3_731a, 0), (0x1959_e557, 0x7676_01ee, 0), (0xa58d_2940, 0xe52a_2d00, 0), (MANDY_HIPS, 0x1bf7_abf8, 0),
        (0x75d9_6b01, 0x0fb7_213c, 0), (0xca9a_0cef, 0x90dc_c65a, 0), (0xba26_c63b, 0x3d02_1a99, 0), (0xe180_d739, 0x127b_fc6a, 0), (0x03ff_7512, 0xe740_422f, 0), (0x53f9_a174, 0x7bea_1930, 0),
    ];

    fn look(of: &[(u32, u32, u32)]) -> Vec<(u32, u32)> {
        of.iter().map(|p| (p.0, 0x44e2_1c90)).collect()
    }
    fn pieces(of: &[(u32, u32, u32)]) -> Vec<u32> {
        of.iter().map(|p| p.0).collect()
    }
    fn slot(of: &[(u32, u32, u32)], p: u32) -> Option<u32> {
        of.iter().find(|o| o.0 == p).map(|o| o.1)
    }
    fn parent(of: &[(u32, u32, u32)], p: u32) -> Option<u32> {
        of.iter().find(|o| o.0 == p).map(|o| o.2).or_else(|| ROOTS.iter().find(|r| r.0 == p).map(|r| r.1))
    }
    fn body(of: &[(u32, u32, u32)]) -> Result<Body, String> {
        body_of(&look(of), false, |p| slot(of, p), |p| parent(of, p))
    }

    /// The look of someone other than Mandy is read, with the switches as in a game.
    fn read_as(lead: usize, id: &'static str, of: &[(u32, u32, u32)], kind: u8) {
        let who = settings::Character { id, name: "Other", key: settings::character(lead).key, kind };
        look_read_as(lead, &look(of), &who, |p| slot(of, p), |p| parent(of, p));
    }
    fn read(of: &[(u32, u32, u32)], kind: u8) {
        read_as(0, "other", of, kind);
    }

    /// Everything as it was before a test that reads another body, also if it fails.
    struct Restored(bool, bool);
    impl Drop for Restored {
        fn drop(&mut self) {
            PLACED.store(self.0, Relaxed);
            LISTS.store(self.1, Relaxed);
            session_starts();
            body_is(0, MANDYS, 0);
            body_is(1, NOBODYS, 0);
            SEATS.iter().for_each(|s| s.active.store(false, Relaxed));
            HIPS.store(false, Relaxed);
            settings::PICKED.with(|p| p.set([None; settings::LEADS]));
        }
    }
    /// Someone else in Lucia's place, and Cal in Jason's; nothing told of either yet.
    fn someone_else() -> Restored {
        let was = Restored(PLACED.swap(true, Relaxed), LISTS.swap(true, Relaxed));
        settings::SOMEONE_ELSE.with(|s| s.set(true));
        settings::PICKED.with(|p| p.set([None, Some("cal")]));
        session_starts();
        body_is(0, MANDYS, 0);
        body_is(1, NOBODYS, 0);
        was
    }
    /// For the tests of `wears`, with `SWITCHES` held: Vicki in Lucia's place meanwhile.
    pub(crate) fn with_vicki(test: impl FnOnce()) {
        let _was = someone_else();
        read(VICKI, b'f');
        test();
    }
    /// The same with Cal in Jason's, and no one told in Lucia's.
    pub(crate) fn with_cal(test: impl FnOnce()) {
        let _was = someone_else();
        read_as(1, "cal", CAL, b'm');
        test();
    }
    pub(crate) fn cals_look() -> Vec<(u32, u32)> {
        look(CAL)
    }
    /// The one picked for a lead's place shows the exercise meanwhile, on a body with a piece of their own there if `id` has one.
    pub(crate) fn with_the_one_picked(lead: usize, id: &str, test: impl FnOnce(u32)) {
        let was = (SEATS[lead].active(), SEATS[lead].level.load(Relaxed));
        let own = HAVE_THEIR_OWN.iter().find(|o| o.0 == id).map_or(0, |o| o.1);
        if !settings::mandy(lead) {
            body_is(lead, Body { own, man: lead == 1, whole: true, ..NOBODYS }, settings::character(lead).key);
            SEATS[lead].trains.store(true, Relaxed);
        }
        SEATS[lead].active.store(true, Relaxed);
        test(own);
        body_is(lead, if lead == 0 { MANDYS } else { NOBODYS }, 0);
        SEATS[lead].active.store(was.0, Relaxed);
        SEATS[lead].level.store(was.1, Relaxed);
    }
    /// The test button's levels in turn on Jason's place, and the game's own again, also when the game brings one back.
    #[cfg(feature = "trial")]
    #[test]
    fn the_test_buttons_level() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        with_cal(|| {
            let his = cals_look();
            let count = |l: &[(u32, u32)]| l.iter().filter(|p| kept(1, p.0)).map(|p| p.0).collect::<Vec<_>>();
            let own_key = level_key(1);
            assert_eq!((trial_levels(0).len(), trial_levels(1).len()), (5, 3));
            let mut keys = vec![own_key];
            for (i, piece) in trial_levels(1).into_iter().enumerate() {
                crate::trial::set_level(1, i as u8 + 1);
                let made = levelled(1, his.clone(), false);
                assert_eq!((count(&made), made.len()), (vec![piece], his.len() + 1));
                assert!(holds_level(1, &made, true) && !holds_level(1, &his, true));
                assert!(!keys.contains(&level_key(1)));
                keys.push(level_key(1));
                // The game's next outfit has it: no level of the game's.
                asked(1, &made, true);
                assert_eq!(level_now(1), None);
                crate::trial::set_level(1, 0);
                assert!(!holds_level(1, &made, true) && holds_level(1, &his, true));
                assert_eq!((levelled(1, made, true), level_key(1)), (his.clone(), own_key));
            }
            TRIAL_PUT[1].store(0, Relaxed);
        });
    }
    /// The game puts the piece of a level on a lead.
    pub(crate) fn at_level(lead: usize, piece: u32) {
        SEATS[lead].level.store(piece, Relaxed);
    }
    /// The game's stats of a lead read as these meanwhile. With `SWITCHES` held.
    pub(crate) fn with_stats(lead: usize, muscle: u32, weight: u32, test: impl FnOnce()) {
        let mut place = vec![0u32; PLACE_EACH / 4];
        place[0] = 77;
        place[PLACE_STATS / 4 + MUSCLE_STAT as usize] = muscle;
        place[PLACE_STATS / 4 + WEIGHT_STAT as usize] = weight;
        let seat = &SEATS[lead];
        let was = (seat.place_id.swap(77, Relaxed), seat.place.swap(place.as_ptr() as usize, Relaxed));
        test();
        seat.place_id.store(was.0, Relaxed);
        seat.place.store(was.1, Relaxed);
    }
    fn shaped(pieces: &[u32]) {
        let worn = worn_of(pieces);
        let mut r = Regs { rcx: worn.component.as_ptr() as u64, ..regs() };
        unsafe { shape_entered(&mut r) };
    }
    fn readied(pieces: &[u32]) -> bool {
        let (list, _items) = list_of(pieces);
        let mut r = Regs { rcx: list.as_ptr() as u64, ..regs() };
        unsafe { ready_entered(&mut r) };
        Marks::get(READY_TRAINED | READY_THEIRS)
    }
    /// The name the relief of a piece is taken from: whether it is silenced (G2).
    fn silent(piece: u32) -> bool {
        let mut name = 9u32;
        let mut r = Regs { rcx: &mut name as *mut u32 as u64, r8: u64::from(piece), ..regs() };
        unsafe { name_asked(&mut r) };
        assert_eq!((name, r.rax), if r.rax == 0 { (9, 0) } else { (0, 1) });
        r.rax == 1
    }
    /// Where the maps of a relief are looked for (G3), and under which name.
    fn maps(piece: u32, relief: u32) -> (u32, u32) {
        let mut r = Regs { rdx: u64::from(piece), r8: u64::from(relief), ..regs() };
        unsafe { maps_asked(&mut r) };
        (r.rdx as u32, r.r8 as u32)
    }
    /// What G6 gives for the exercise piece `piece` on a list just shaped: the presets by zone, those of a piece of their own first.
    fn given_by(piece: u32) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let l = lists_of(0x20);
        assert_eq!(put_on(piece, &l), 0x101, "{piece:08x}");
        assert!([1, 4].iter().all(|i| l.of(*i).is_empty()));
        (l.of(WHOLE), l.of(ZONE), l.of(VARIANT))
    }
    /// The presets of (zone, hundredths).
    fn presets(of: &[(usize, i8)]) -> Vec<u32> {
        of.iter().map(|p| preset_of(p.0, p.1)).collect()
    }

    /// Whose body can show the exercise, by the game's own records.
    #[test]
    fn the_bodies_told() {
        let vicki = body(VICKI).unwrap();
        assert_eq!(vicki, Body { torso: 0x0e90_6361, legs: 0x322b_75c7, head: 0xd8e9_5667, whole: true, ..NOBODYS });
        assert!(body(VALENTINA).is_ok_and(|b| (b.torso, b.legs, b.as_mandy, b.wide) == (MANDY_TORSO, MANDY_LEGS, false, false)));
        assert!(body(BAELUXE).is_ok_and(|b| !b.as_mandy && b.wide && !b.man && b.keeps == (0, 0)));
        // Debora is as Mandy in all but the head; with one piece less she is not.
        let debora = body(DEBORA).unwrap();
        assert!(debora.as_mandy && debora.wide && debora.head == 0x80b1_8013);
        for i in 3..DEBORA.len() {
            let less: Vec<_> = DEBORA.iter().enumerate().filter(|p| p.0 != i).map(|p| *p.1).collect();
            assert!(!body(&less).unwrap().as_mandy, "{:08x}", DEBORA[i].0);
        }
        // Another woman's kind of body, with a relief of its own, a man's, and those with a piece of their own there.
        assert!(body(MIA).is_ok_and(|b| !b.man && !b.wide && b.keeps == (1, 3)));
        assert!(body(CAL).is_ok_and(|b| b.man && !b.wide && b.keeps == (1, 3) && b.own == 0));
        assert_eq!((body(KAT).unwrap().own, body(CHART).unwrap().own), (0xc91c_e06d, 0xac77_002e));
        // Without legs, or without either: the head, and what the list says they are.
        assert!(body(&CAL[..1]).is_ok_and(|b| b.man && b.legs == 0));
        let bare = &CAL[2..];
        assert!(body(bare).is_ok_and(|b| !b.man && b.head == 0xead1_ed64) && body_of(&look(bare), true, |p| slot(bare, p), |p| parent(bare, p)).is_ok_and(|b| b.man));
        // Made of neither, of both, nothing of a body at all, or nothing known of the pieces yet.
        assert!(body(&[(1, TORSO_SLOT, 0)]).is_err() && body(&[CAL[0], VICKI[1]]).is_err() && body(&CAL[3..]).is_err());
        assert!(body_of(&[(MANDY_TORSO, 0), (MANDY_LEGS, 0)], false, |_| None, |_| None).is_err());
        assert!(body_of(&look(VICKI), false, |p| slot(VICKI, p).filter(|s| *s != HEAD_SLOT), |p| parent(VICKI, p)).is_ok_and(|b| !b.whole));
    }

    /// The pieces, tables and presets of the exercise agree with one another, and are the game's.
    #[test]
    fn the_shapes_tables() {
        assert!(shapes::OF_A_ZONE.is_sorted_by(|a, b| a.0 < b.0) && shapes::OF_THE_WHOLE.is_sorted_by(|a, b| a.0 < b.0));
        assert!(shapes::OF_A_ZONE.iter().all(|p| usize::from(p.1) <= WIDTH));
        // Mandy's own numbers are of the same presets: the back at 0.4, the glutes' weight at 0.4, the thighs' at 0.4.
        assert_eq!((preset_of(0, 40), preset_of(16, 40), preset_of(24, 40)), (0x4689_3506, 0x92f8_9fb4, 0x3434_799d));
        // Whose they are, by the catalogue: each has a preset, and is of someone offered.
        assert!(HAVE_THEIR_OWN.iter().map(|o| o.1).eq(shapes::OF_THEIR_OWN.iter().map(|o| o.0)));
        assert!(HAVE_THEIR_OWN.iter().all(|o| crate::roster::offered().any(|c| c.0 == o.0)));
        let mut all: Vec<u32> = shapes::MUSCLE_PRESETS.iter().flatten().chain(shapes::WEIGHT_PRESETS.iter().flatten()).copied().collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert!(all.len() == n && !all.contains(&0));
        assert_eq!(MUSCLE.map(|p| step_for(0, p).unwrap().relief), MUSCLE_RELIEF);
        assert_eq!(WEIGHT.map(|p| step_for(0, p).unwrap().relief), WEIGHT_RELIEF);
        assert!(MOST_GIVEN <= 0x20 && [shapes::WOMANS.len(), shapes::MANS.len()] == [LUCIAS.len(), JASONS.len()]);
        // What each level gives on any body of one value all over: nothing under their own, nor less than the level before.
        for man in [false, true] {
            for flat in (-100..=100).step_by(5) {
                let mut own = [flat as i8; ZONES + 1];
                own[WIDTH] = NONE;
                assert_eq!(grown_from(&own, man, 0, 0), [NONE; ZONES]);
                let of = |m: u8, w: u8| at_least(grown_from(&own, man, m, w), own[..ZONES].try_into().unwrap());
                for (less, more) in [((0, 0), (1, 0)), ((1, 0), (2, 0)), ((2, 0), (3, 0)), ((3, 0), (4, 0)), ((4, 0), (5, 0)), ((1, 0), (1, 1)), ((1, 1), (2, 1)), ((0, 1), (0, 2)), ((0, 2), (0, 3))] {
                    let (a, b) = (of(less.0, less.1), of(more.0, more.1));
                    assert!(a.iter().zip(&b).all(|(a, b)| a <= b && *b <= 100), "{man} {flat} {less:?}");
                }
            }
        }
    }

    /// Someone in a lead's place, trained: the relief and the shape, and all of it off again.
    fn trains(lead: usize, of: &[(u32, u32, u32)], piece: u32, want: &[(usize, i8)]) {
        let worn = [pieces(of), vec![piece]].concat();
        shaped(&worn);
        assert!(!Marks::get(SHAPE_TRAINED) && shape_marked().is_none() && hips_marked().is_none());
        let (whole, zone, _) = given_by(piece);
        assert_eq!((whole.len(), zone), (0, presets(want)), "{piece:08x}");
        // Of their own, only what the exercise takes the place of gives way.
        for p in pieces(of) {
            let gone = zone_of(p).is_some_and(|(z, _)| want.iter().any(|w| w.0 == z));
            assert_eq!(put_on(p, &lists_of(0x20)), if gone { 0x100 } else { 0 }, "{p:08x}");
        }
        // No room, or the game's lists not as expected: none of it, and nothing of Lucia's or Jason's either.
        assert_eq!(put_on(piece, &lists_of(4)), 0x100);
        LISTS.store(false, Relaxed);
        shaped(&worn);
        assert_eq!(put_on(piece, &lists_of(0x20)), 0x100);
        assert!(pieces(of).iter().all(|p| put_on(*p, &lists_of(0x20)) == 0));
        LISTS.store(true, Relaxed);
        // Taken off, with the switch off too: every zone, before the game's own.
        let was = SEATS[lead].active.swap(false, Relaxed);
        let worn = worn_of(&worn);
        unsafe { taken_off_entered(&mut Regs { rcx: worn.component.as_ptr() as u64, ..regs() }) };
        SEATS[lead].active.store(was, Relaxed);
        let l = lists_of(0x20);
        let mut r = Regs { rdx: u64::from(piece), r8: l.at(), ..regs() };
        unsafe { taken_off_asked(&mut r) };
        assert_eq!((r.rax, l.of(ZONE).len(), l.of(WHOLE).len()), (0, ZONES, 0));
        // The plain level: their own shape, as it is.
        shaped(&[pieces(of), vec![PLAIN[lead]]].concat());
        assert!(!Marks::get(SHAPE_THEIRS) && pieces(of).iter().all(|p| put_on(*p, &lists_of(0x20)) == 0));
    }

    /// A woman it already showed on (Bae-Luxe): from her own shape now, her hips held back; Mandy's numbers never.
    #[test]
    fn another_woman_trains() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        assert!(!on(0) && !wide_hips() && look_due(0));
        // The records of her pieces not in yet: asked again.
        look_read_as(0, &[(0xd164_02d4, 0)], settings::character(0), |_| None, |_| None);
        assert!(!on(0) && look_due(0));
        read(BAELUXE, b'f');
        assert!(!look_due(0) && on(0) && !on(1) && wide_hips() && !HIPS.load(Relaxed));
        let (torso, legs, level) = (0xd164_02d4, 0x19c2_5032, 0x4f23_a9d1);
        assert!(readied(&[torso, level, legs]));
        assert!([torso, legs, PLAIN[0]].iter().all(|p| silent(*p)) && !silent(level));
        assert_eq!((maps(torso, 0xb81f_a1e0), maps(legs, 0xb81f_a1e0)), ((LUCIA_TORSO, 0xb81f_a1e0), (LUCIA_LEGS, 0xb81f_a1e0)));
        assert_eq!((maps(MANDY_TORSO, 0xb81f_a1e0).0, maps(torso, 0xfa71_3808).0, maps(0, 0xb81f_a1e0).0), (MANDY_TORSO, torso, 0));
        trains(0, BAELUXE, 0xe321_3548, &[(0, 60), (2, 60), (3, 80), (8, 60), (9, 60), (10, 40), (11, 60)]);
        trains(0, BAELUXE, level, &[(0, 100), (2, 80), (3, 100), (4, 60), (5, 60), (8, 80), (9, 80), (10, 80), (11, 60), (12, 80)]);
        trains(0, BAELUXE, 0x0493_f95d, &[(14, 20), (15, 30), (16, 50), (17, 0), (18, 30), (19, -40), (20, 30), (21, 0), (22, -10), (23, 0), (24, 50), (25, 0)]);
        // Untrained, or Mandy's body: nothing.
        assert!(!readied(&[torso, legs, PLAIN[0]]) && !readied(&[MANDY_TORSO, level, MANDY_LEGS]));
        // Her level's piece goes after her own torso.
        let of = |l: &[u32]| l.iter().map(|c| (*c, 0x44e2_1c90)).collect::<Vec<_>>();
        assert_eq!(with_level(0, of(&[0x029a_864c, torso, legs]), level), of(&[0x029a_864c, torso, level, legs]));

        // One with Mandy's torso and legs but not her shape: from her own, never Mandy's numbers.
        read(VALENTINA, b'f');
        assert!(on(0) && !wide_hips() && readied(&[MANDY_TORSO, level]));
        shaped(&[MANDY_TORSO, level, MANDY_LEGS]);
        assert!(shape_marked().is_none() && Marks::get(SHAPE_THEIRS));
        // One with her very shape: hers, grown, and her hip width by the garment.
        read(DEBORA, b'f');
        assert!(on(0) && wide_hips() && HIPS.load(Relaxed));
        waist::set_following(0);
        shaped(&[0x80b1_8013, MANDY_TORSO, level, MANDY_LEGS, MANDY_HIPS, 0x5d85_91e7]);
        assert_eq!((shape_marked(), put_on(level, &lists_of(0x20)), hips_marked()), (Some(Shape::Hers), 0x101, Width::Three.preset()));
        shaped(&[MANDY_HEAD, MANDY_TORSO, MANDY_LEGS, MANDY_HIPS, 0x5d85_91e7]);
        assert_eq!(hips_marked(), None);
    }

    /// A woman it did not show on (Mia): her own relief, made heavier than Lucia's, stays while it is the stronger.
    #[test]
    fn a_woman_of_another_kind_trains() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        read(MIA, b'?');
        assert!(on(0) && !on(1) && !look_due(0));
        let (torso, legs) = (MIA[0].0, MIA[1].0);
        for (piece, own) in [(0xe321_3548, true), (0xd3dd_051d, true), (0x29a6_278b, true), (0x595d_fcfc, false), (0x7a9c_f563, false), (LEVEL_4_STEROIDS, false)] {
            let relief = step_for(0, piece).unwrap().relief;
            assert!(readied(&[torso, piece, legs]));
            assert_eq!((silent(torso), silent(legs), silent(piece)), (!own, !own, own), "{piece:08x}");
            assert_eq!((maps(torso, relief).0, maps(legs, relief).0), if own { (torso, legs) } else { (LUCIA_TORSO, LUCIA_LEGS) });
        }
        trains(0, MIA, 0xe321_3548, &[(0, 20), (1, 20), (2, 20), (3, 20), (4, 20), (7, 20), (8, 20), (9, 20), (10, 20), (11, 20)]);
        trains(0, MIA, 0x29a6_278b, &[(14, 30), (15, 30), (16, 30), (17, 40), (18, 20), (19, 30), (20, 30), (21, 30), (22, 30), (23, 30), (24, 30), (25, 30)]);
        // Kat's own piece gives way in the list to a level's, which gives what hers does to the rest of her.
        read(KAT, b'f');
        assert_eq!((SEATS[0].own(), on(0)), (0xc91c_e06d, true));
        at_level(0, 0xe321_3548);
        let of = |l: &[u32]| l.iter().map(|c| (*c, 0x44e2_1c90)).collect::<Vec<_>>();
        let bare = of(&[MANDY_TORSO, MANDY_LEGS, 0xc91c_e06d]);
        let levels = levelled(0, bare.clone(), true);
        assert_eq!(levels, of(&[MANDY_TORSO, 0xe321_3548, MANDY_LEGS]));
        assert_eq!(levelled(0, [bare.clone(), of(&[0xe321_3548])].concat(), false), of(&[MANDY_TORSO, MANDY_LEGS, 0xe321_3548]));
        shaped(&levels.iter().map(|p| p.0).collect::<Vec<_>>());
        let zones = presets(&[(0, 20), (2, 40), (3, 20), (4, 20), (7, 20), (8, 20), (9, 40), (10, 20), (11, 40)]);
        assert_eq!(given_by(0xe321_3548), (vec![0x0daf_569b], zones, vec![]));
        at_level(0, PLAIN[0]);
        assert_eq!(levelled(0, levels, true), of(&[MANDY_TORSO, 0xc91c_e06d, MANDY_LEGS]));
        assert!(holds_level(0, &bare, true) && level_key(0) == 0);
    }

    /// A man in Jason's place (Cal): Jason's pieces, a man's body, and Jason's skins for the relief.
    #[test]
    fn a_man_as_jason_trains() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        read_as(1, "cal", CAL, b'm');
        assert!(on(1) && !on(0) && !wide_hips() && !look_due(1));
        let (torso, legs) = (CAL[0].0, CAL[1].0);
        assert!(readied(&[torso, 0x01b5_8f25, legs]) && silent(torso) && silent(legs) && !silent(0x01b5_8f25));
        assert_eq!((maps(torso, 0xb81f_a1e0).0, maps(legs, 0xb81f_a1e0).0), (JASON_TORSO, JASON_LEGS));
        assert!(readied(&[torso, 0x1542_86cd, legs]) && !silent(torso) && silent(0x1542_86cd) && maps(torso, 0x16e8_4506).0 == torso);
        // Lucia's pieces are not his lead's.
        assert!(!readied(&[torso, 0x4f23_a9d1, legs]));
        trains(1, CAL, 0x1542_86cd, &[(0, 20), (3, 40), (4, 20), (5, 20), (7, 20), (9, 40), (10, 40), (12, 20), (13, 20)]);
        let three = [(0, 100), (3, 60), (4, 40), (5, 60), (6, 40), (7, 40), (8, 60), (9, 60), (10, 60), (11, 40), (12, 60), (13, 60)];
        trains(1, CAL, 0x01b5_8f25, &three);
        trains(1, CAL, 0xd88f_e72d, &[(14, 100), (16, 90), (18, 90), (19, 50), (20, 100), (21, 100), (22, 60), (23, 30), (24, 80), (25, 100)]);
        // The level by what the game puts on him.
        let of = |l: &[u32]| l.iter().map(|c| (*c, 0x44e2_1c90)).collect::<Vec<_>>();
        asked(1, &of(&[torso, legs, 0x1542_86cd]), true);
        assert_eq!((level_now(1), level_now(0), level_key(0)), (Some(0x1542_86cd), None, 0));
        assert_eq!(levelled(1, of(&[torso, legs, 0x8595_c4c1]), true), of(&[torso, 0x1542_86cd, legs]));
        // Not one of the story's own.
        assert_eq!(levelled(1, of(&[torso, legs]), false), of(&[torso, legs]));
        // A man on whom one of the levels is his own look: that is no level until the game says so.
        read_as(1, "chart_bachelor", CHART, b'm');
        session_starts();
        asked(1, &of(&[torso, 0xac77_002e, PLAIN[1]]), true);
        assert_eq!(level_now(1), Some(PLAIN[1]));
        let own = look(CHART);
        assert!(holds_level(1, &own, true) && !readied(&pieces(CHART)));
        shaped(&pieces(CHART));
        assert!(!Marks::get(SHAPE_THEIRS) && put_on(0xac77_002e, &lists_of(0x20)) == 0);
        asked(1, &of(&[torso, 0xac77_002e, 0x1542_86cd]), true);
        let trained = levelled(1, own.clone(), true);
        assert_eq!(trained.iter().map(|p| p.0).collect::<Vec<_>>(), [torso, 0x1542_86cd, legs, CHART[2].0]);
        shaped(&trained.iter().map(|p| p.0).collect::<Vec<_>>());
        let zones = presets(&[(0, 60), (3, 20), (5, 40), (7, 20), (9, 60), (10, 20), (12, 20), (13, 40)]);
        assert_eq!(given_by(0x1542_86cd), (vec![0x22e9_9b30], zones, vec![0x6f4a_6b54, 0x9283_58be]));
        at_level(1, PLAIN[1]);
        assert_eq!(levelled(1, trained, true).iter().map(|p| p.0).collect::<Vec<_>>(), [torso, 0xac77_002e, legs, CHART[2].0]);
    }

    /// The body, not the lead, says which skins and which numbers: a man's gets Lucia's level 4 as his 3, from Jason's skins.
    #[test]
    fn a_body_of_the_other_kind() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        read(CAL, b'm');
        assert!(on(0) && readied(&[CAL[0].0, LEVEL_4, CAL[1].0]));
        assert_eq!(maps(CAL[0].0, 0x0b4d_677a), (JASON_TORSO, LEVEL_3_RELIEF));
        let own = [NONE; ZONES + 1];
        assert_eq!(grown_from(&own, true, 4, 0), grown_from(&own, true, 3, 0));
        assert_eq!(grown_from(&own, false, 1, 1), grown_from(&own, false, 1, 3));
    }

    /// Both at once: each by their own pieces, body and level.
    #[test]
    fn both_at_once() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        read(MIA, b'f');
        read_as(1, "cal", CAL, b'm');
        assert!(on(0) && on(1));
        let (hers, his) = (0x595d_fcfc, 0x01b5_8f25);
        let of = |l: &[u32]| l.iter().map(|c| (*c, 0x44e2_1c90)).collect::<Vec<_>>();
        asked(0, &of(&[MIA[0].0, hers]), true);
        asked(1, &of(&[CAL[0].0, his]), true);
        assert_eq!((level_now(0), level_now(1)), (Some(hers), Some(his)));
        assert!(level_key(0) != level_key(1) && level_key(0) != 0 && level_key(1) != 0);
        for _ in 0..2 {
            assert!(readied(&[MIA[0].0, hers]) && maps(MIA[0].0, 0xad22_b2c5).0 == LUCIA_TORSO && !silent(hers));
            shaped(&[pieces(MIA), vec![hers]].concat());
            assert_eq!(given_by(hers).1, presets(&[(0, 60), (1, 60), (2, 60), (3, 60), (4, 20), (7, 20), (8, 40), (9, 60), (10, 60), (11, 40)]));
            assert!(readied(&[CAL[0].0, his]) && maps(CAL[0].0, 0xb81f_a1e0).0 == JASON_TORSO && !silent(his));
            shaped(&[pieces(CAL), vec![his]].concat());
            assert_eq!(given_by(his).1.len(), 12);
        }
        // Neither with the other's.
        assert!(!readied(&[MIA[0].0, his]) && !readied(&[CAL[0].0, hers]));
        // One goes, the other stays; and Mandy beside Cal has all of hers.
        body_is(0, NOBODYS, 0);
        assert!(!on(0) && on(1) && readied(&[CAL[0].0, his]) && !readied(&[MIA[0].0, hers]));
        settings::SOMEONE_ELSE.with(|s| s.set(false));
        look_read_as(0, &[], settings::character(0), |_| None, |_| None);
        assert!(on(0) && on(1) && SEATS[0].active() && SEATS[1].active());
        shaped(&[MANDY_TORSO, 0x4f23_a9d1]);
        assert_eq!((shape_marked(), put_on(0x4f23_a9d1, &lists_of(0x20))), (Some(Shape::Hers), 0x101));
        shaped(&[pieces(CAL), vec![his]].concat());
        assert_eq!((shape_marked(), given_by(his).1.len()), (None, 12));
        // A load: both levels are learned again.
        session_starts();
        assert_eq!((level_now(0), level_now(1)), (None, None));
    }

    /// Nobody changed, Lucia and Jason themselves, and whoever it cannot be told of: no hook answers otherwise.
    #[test]
    fn nothing_on_the_rest() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        let nothing = |torso: u32, legs: u32| {
            step();
            assert!(!(0..settings::LEADS).any(|l| on(l) || SEATS[l].active()) && !HIPS.load(Relaxed) && !wide_hips());
            for level in [0x4f23_a9d1, 0x01b5_8f25] {
                assert!(!readied(&[torso, level, legs]) && !readied(&[MANDY_TORSO, level, MANDY_LEGS]));
                assert!(!silent(torso) && !silent(level) && maps(torso, 0xb81f_a1e0) == (torso, 0xb81f_a1e0));
                shaped(&[MANDY_HEAD, torso, level, legs, MANDY_HIPS, 0x5d85_91e7]);
                assert_eq!((shape_marked(), hips_marked(), Marks::get(SHAPE_THEIRS)), (None, None, false));
                for p in MANDY_SHAPE.into_iter().chain(MANDY_WEIGHT).chain(MUSCLE).chain([MANDY_HIPS, 0, 0x01b5_8f25]) {
                    assert_eq!(put_on(p, &lists_of(0x20)), 0, "{p:08x}");
                }
                // Taken off, on the leads' own bodies: the game's own alone.
                let worn = worn_of(&[LUCIA_TORSO, JASON_TORSO, level]);
                unsafe { taken_off_entered(&mut Regs { rcx: worn.component.as_ptr() as u64, ..regs() }) };
                let l = lists_of(0x20);
                unsafe { taken_off_asked(&mut Regs { rdx: u64::from(level), r8: l.at(), ..regs() }) };
                assert!((0..5).all(|i| l.of(i).is_empty()));
            }
        };
        // The two as the game has them, no one in their places.
        settings::PICKED.with(|p| p.set([Some("lucia"), Some("jason")]));
        nothing(LUCIA_TORSO, LUCIA_LEGS);
        nothing(JASON_TORSO, JASON_LEGS);
        assert!(!look_read_nobody());
        settings::PICKED.with(|p| p.set([None, Some("cal")]));
        nothing(JASON_TORSO, JASON_LEGS);
        // A look not in yet changes nothing of what was told; one whose body is not to be told ends it.
        read(VICKI, b'f');
        assert!(on(0));
        read(&[], b'f');
        assert!(on(0));
        read(&CAL[3..], b'f');
        nothing(VICKI[0].0, VICKI[1].0);
        read_as(1, "rafanavarro", CAL, b'm');
        nothing(CAL[0].0, CAL[1].0);
        // Told of one, and another picked at a load: nothing until theirs is read.
        read(VICKI, b'f');
        read_as(1, "cal", CAL, b'm');
        assert!(on(0) && on(1));
        SEATS.iter().for_each(|s| s.told.store(1, Relaxed));
        nothing(VICKI[0].0, VICKI[1].0);
        nothing(CAL[0].0, CAL[1].0);
        // Mandy again: all hers.
        settings::SOMEONE_ELSE.with(|s| s.set(false));
        look_read_as(0, &[], settings::character(0), |_| None, |_| None);
        assert!(on(0) && !wide_hips() && SEATS[0].active() && HIPS.load(Relaxed) && readied(&[MANDY_TORSO, 0x4f23_a9d1]) && Marks::get(READY_TRAINED));
        shaped(&[MANDY_TORSO, 0x4f23_a9d1]);
        assert_eq!(shape_marked(), Some(Shape::Hers));
    }
    /// Whether anything is told of the leads as themselves.
    fn look_read_nobody() -> bool {
        (0..settings::LEADS).any(|l| told(l, |s| &s.trains))
    }

    /// "Training Shows", for both: off, nothing of the exercise goes on; on again, as before.
    #[test]
    fn the_switch_is_for_both() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let _was = someone_else();
        read(VICKI, b'f');
        read_as(1, "cal", CAL, b'm');
        let both = [(VICKI[0].0, 0x4f23_a9d1), (CAL[0].0, 0x01b5_8f25)];
        assert!(both.iter().all(|b| readied(&[b.0, b.1])));
        settings::set_fitness(false);
        step();
        let off = (0..settings::LEADS).all(|l| !on(l) && level_key(l) == 0) && !both.iter().any(|b| readied(&[b.0, b.1]));
        settings::set_fitness(true);
        step();
        assert!(off && on(0) && on(1) && both.iter().all(|b| readied(&[b.0, b.1])));
    }

    /// The exercise tables give each pair of stats one piece, all of them known here.
    #[test]
    fn the_levels_table() {
        for (lead, table) in TABLES.iter().enumerate() {
            for (i, a) in table.iter().enumerate() {
                assert!(a.2 == PLAIN[lead] || kept(lead, a.2), "{:08x}", a.2);
                assert!(!table[..i].iter().any(|b| (b.0, b.1) == (a.0, a.1)));
            }
            assert!(STEPS[lead].iter().all(|s| s.piece == LEVEL_4_STEROIDS || table.iter().any(|t| t.2 == s.piece)));
            assert!(STEPS[lead].iter().all(|s| !kept(1 - lead, s.piece)) && !kept(lead, PLAIN[lead]));
        }
        assert!(MUSCLE.contains(&LEVEL_4) && MUSCLE.contains(&LEVEL_4_STEROIDS));
    }

    /// The level is that of the piece the game last put on her, whatever the outfits it kept bring.
    #[test]
    fn the_level_the_game_put() {
        let (one, two, thin) = (0xe321_3548, 0x595d_fcfc, PLAIN[0]);
        let stats = |now: u32| move |p: u32| Some(p == now);
        // A load: the plain piece, or the level's; then nothing new in what she is asked to wear.
        assert_eq!(after((0, 0), &[thin], stats(thin)), (thin, 0));
        assert_eq!(after((0, 0), &[one, one], stats(one)), (one, 0));
        assert_eq!(after((thin, 0), &[], stats(thin)), (thin, 0));
        // A level reached: its stats come before its piece, and do not count alone.
        assert_eq!(after((thin, 0), &[], stats(one)), (thin, 0));
        assert_eq!(after((thin, 0), &[one], stats(one)), (one, thin));
        // The dress was refused and her outfit was kept without it: she still has it.
        assert_eq!(after((one, thin), &[], stats(one)), (one, thin));
        assert_eq!(after((one, thin), &[one, two], stats(two)), (two, one));
        // Refused with the old one kept: not hers any more; nor at the plain level.
        assert_eq!(after((two, one), &[one], stats(two)), (two, one));
        assert_eq!(after((two, one), &[two, thin], stats(thin)), (thin, two));
        assert_eq!(after((thin, two), &[two], stats(thin)), (thin, two));
        // Back at it for real, by its stats.
        assert_eq!(after((thin, two), &[two], stats(two)), (two, thin));
        // A save that kept one of a level gone: known by the plain piece put after it at the load.
        let kept_one = after((0, 0), &[LEVEL_4, thin], stats(thin));
        assert_eq!(after(kept_one, &[LEVEL_4], stats(thin)), (thin, LEVEL_4));
        // The stats not to be read: as the outfit says, as before.
        assert_eq!(after((thin, two), &[two], |_| None), (two, thin));
        assert!(of_level(thin, 0, 0) && of_level(one, one, 0) && !of_level(one, 0, 0) && !of_level(thin, one, 0) && of_level(thin, one, one));
    }

    /// The level's piece goes right after her torso, one alone; at the plain level none.
    #[test]
    fn the_levels_piece_in_its_place() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let of = |l: &[u32]| l.iter().map(|c| (*c, 0x44e2_1c90)).collect::<Vec<_>>();
        let worn = of(&[MANDY_HEAD, MANDY_TORSO, MANDY_LEGS, 0x5d85_91e7]);
        assert_eq!(with_level(0, worn.clone(), 0xe321_3548), of(&[MANDY_HEAD, MANDY_TORSO, 0xe321_3548, MANDY_LEGS, 0x5d85_91e7]));
        assert_eq!(with_level(0, with_level(0, worn.clone(), 0xe321_3548), 0x595d_fcfc), of(&[MANDY_HEAD, MANDY_TORSO, 0x595d_fcfc, MANDY_LEGS, 0x5d85_91e7]));
        assert_eq!(with_level(0, with_level(0, worn.clone(), 0xe321_3548), PLAIN[0]), worn);
        assert_eq!(exercise_of(0, &of(&[0xe321_3548, MANDY_TORSO, 0x595d_fcfc])), 0x595d_fcfc);
        assert_eq!(exercise_of(0, &worn), 0);
    }

    /// Her place in the table of characters is found by her id.
    #[test]
    fn her_place_among_the_characters() {
        let mut groups = vec![0u8; 2 * GROUP_EACH];
        let mut put = |at: usize, v: u32| groups[at..at + 4].copy_from_slice(&v.to_le_bytes());
        for m in 0..4 {
            put(4 * m, 0x8080_8080);
            put(GROUP_EACH + 4 * m, 0x8080_8080);
        }
        let her = GROUP_EACH + 16 + 5 * PLACE_EACH;
        // The same id in an empty place.
        put(16 + 2 * PLACE_EACH, 77);
        put(her, 77);
        put(her + PLACE_STATS + 4 * MUSCLE_STAT as usize, 60);
        put(her + PLACE_STATS + 4 * WEIGHT_STAT as usize, 40);
        groups[GROUP_EACH + 5] = 0x11;
        let mut table = vec![0u8; GROUPS + 8];
        table[GROUPS_N..][..4].copy_from_slice(&2u32.to_le_bytes());
        table[GROUPS..][..8].copy_from_slice(&(groups.as_ptr() as u64).to_le_bytes());
        let place = place_of(table.as_ptr() as usize, 77).unwrap();
        assert_eq!(place, groups.as_ptr() as usize + her);
        assert_eq!(stats_at(place, 77), Some((60, 40)));
        assert_eq!(stats_at(place, 78), None);
        assert_eq!(place_of(table.as_ptr() as usize, 78), None);
    }

    fn list_of(pieces: &[u32]) -> (Vec<u8>, Vec<u8>) {
        let mut items = vec![0u8; pieces.len() * LIST_EACH];
        for (i, p) in pieces.iter().enumerate() {
            items[i * LIST_EACH..][..4].copy_from_slice(&p.to_le_bytes());
        }
        let mut list = vec![0u8; LIST_PIECES + 8];
        list[LIST_COUNT..][..4].copy_from_slice(&(pieces.len() as u32).to_le_bytes());
        list[LIST_PIECES..][..8].copy_from_slice(&(items.as_ptr() as u64).to_le_bytes());
        (list, items)
    }

    struct Worn {
        component: Vec<u8>,
        _blocks: Vec<Vec<u8>>,
        _records: Vec<Vec<u8>>,
    }

    fn worn_of(pieces: &[u32]) -> Worn {
        worn_as(&pieces.iter().map(|p| (*p, 0x44e2_1c90)).collect::<Vec<_>>())
    }

    fn worn_as(pieces: &[(u32, u32)]) -> Worn {
        let records: Vec<Vec<u8>> = pieces
            .iter()
            .map(|p| {
                // One buffer stands for both the piece's record and the variant's.
                let mut r = vec![0u8; RECORD_PIECE + 8];
                r[RECORD_PIECE..][..4].copy_from_slice(&p.0.to_le_bytes());
                r[VARIANT_HASH..][..4].copy_from_slice(&p.1.to_le_bytes());
                r
            })
            .collect();
        let blocks: Vec<Vec<u8>> = records
            .chunks(3)
            .map(|three| {
                let mut b = vec![0u8; 3 * WORN_EACH];
                for (i, r) in three.iter().enumerate() {
                    b[i * WORN_EACH..][..8].copy_from_slice(&(r.as_ptr() as u64).to_le_bytes());
                    b[i * WORN_EACH + WORN_VARIANT..][..8].copy_from_slice(&(r.as_ptr() as u64).to_le_bytes());
                }
                b
            })
            .collect();
        let mut component = vec![0u8; WORN_BLOCKS + 8 * blocks.len().max(1)];
        component[WORN_COUNT..][..4].copy_from_slice(&(pieces.len() as u32).to_le_bytes());
        for (i, b) in blocks.iter().enumerate() {
            component[WORN_BLOCKS + i * 8..][..8].copy_from_slice(&(b.as_ptr() as u64).to_le_bytes());
        }
        Worn { component, _blocks: blocks, _records: records }
    }

    fn regs() -> Regs {
        Regs { r11: 0, r10: 0, r9: 0, r8: 0, rdx: 0, rcx: 0, rax: 0x77, flags: 0, ret: 0 }
    }

    /// The hooks answer otherwise only for a marked list, and with the switch off only take off.
    #[test]
    fn the_rule_of_the_mark() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let held = |pieces: &[u32]| {
            let mut h = Held::default();
            pieces.iter().for_each(|p| h.add(*p));
            h.trained()
        };
        assert!(held(&[0x1111_1111, MANDY_TORSO, 0x4f23_a9d1]));
        assert!(held(&[MANDY_LEGS, 0x60b2_aa8f]));
        assert!(!held(&[MANDY_TORSO, MANDY_LEGS, PLAIN[0]]));
        assert!(!held(&[LUCIA_TORSO, LUCIA_LEGS, 0x4f23_a9d1]));
        assert!(!held(&[0x0493_f95d, LUCIA_TORSO]));
        for m in MUSCLE.into_iter().chain(WEIGHT) {
            assert!(held(&[MANDY_TORSO, m]));
        }

        // The lists as the hooks read them.
        let (list, _items) = list_of(&[0x9342_c964, MANDY_TORSO, 0x4eec_8703, MANDY_LEGS]);
        let h = unsafe { list_held(list.as_ptr() as u64) };
        assert!(h.trained() && h.muscle == 0x4eec_8703);
        let (plain, _p) = list_of(&[MANDY_TORSO, MANDY_LEGS]);
        assert!(!unsafe { list_held(plain.as_ptr() as u64) }.trained());
        assert!(!unsafe { list_held(0) }.trained());
        let worn = worn_of(&[0x1, MANDY_LEGS, 0x2, 0x3, 0x595d_fcfc]);
        assert!(unsafe { worn_held(worn.component.as_ptr() as u64) }.trained());
        let lucia = worn_of(&[LUCIA_TORSO, 0x595d_fcfc]);
        assert!(!unsafe { worn_held(lucia.component.as_ptr() as u64) }.trained());

        // G1 and G4 with the switch on: marks of this thread only.
        SEATS[0].active.store(true, Relaxed);
        let mut r = Regs { rcx: list.as_ptr() as u64, ..regs() };
        unsafe { ready_entered(&mut r) };
        assert!(Marks::get(READY_TRAINED) && !Marks::get(SHAPE_TRAINED));
        assert_eq!(SEATS[0].on_skin.load(Relaxed), 0x4eec_8703);
        let mut r = Regs { rcx: worn.component.as_ptr() as u64, ..regs() };
        unsafe { shape_entered(&mut r) };
        assert!(Marks::get(SHAPE_TRAINED));
        let other = std::thread::spawn(|| (Marks::get(READY_TRAINED), Marks::get(SHAPE_TRAINED))).join().unwrap();
        assert_eq!(other, (false, false));

        // G2: her skins and the plain piece name nothing, and the call is left out; others go on.
        for piece in [MANDY_TORSO, MANDY_LEGS, PLAIN[0]] {
            let mut name = 0xfa71_3808u32;
            let mut r = Regs { rcx: &mut name as *mut u32 as u64, r8: u64::from(piece), ..regs() };
            unsafe { name_asked(&mut r) };
            assert_eq!((name, r.rax), (0, 1), "{piece:08x}");
        }
        for piece in [0x4eec_8703, LUCIA_TORSO, 0x9342_c964] {
            let mut name = 7u32;
            let mut r = Regs { rcx: &mut name as *mut u32 as u64, r8: u64::from(piece), ..regs() };
            unsafe { name_asked(&mut r) };
            assert_eq!((name, r.rax), (7, 0), "{piece:08x}");
        }
        // G3: her torso and legs to Lucia's for a muscle relief; the plain relief stays hers.
        for (mine, lucias) in [(MANDY_TORSO, LUCIA_TORSO), (MANDY_LEGS, LUCIA_LEGS)] {
            for relief in MUSCLE_RELIEF.into_iter().chain(WEIGHT_RELIEF) {
                let mut r = Regs { rdx: u64::from(mine), r8: u64::from(relief), ..regs() };
                unsafe { maps_asked(&mut r) };
                assert_eq!(r.rdx, u64::from(lucias));
            }
            let mut r = Regs { rdx: u64::from(mine), r8: 0xfa71_3808, ..regs() };
            unsafe { maps_asked(&mut r) };
            assert_eq!(r.rdx, u64::from(mine));
        }
        let mut r = Regs { rdx: 0x9342_c964, r8: u64::from(MUSCLE_RELIEF[0]), ..regs() };
        unsafe { maps_asked(&mut r) };
        assert_eq!(r.rdx, 0x9342_c964);

        // An untrained list after it: nothing more.
        let mut r = Regs { rcx: plain.as_ptr() as u64, ..regs() };
        unsafe { ready_entered(&mut r) };
        assert!(!Marks::get(READY_TRAINED));
        let mut name = 5u32;
        let mut r = Regs { rcx: &mut name as *mut u32 as u64, r8: u64::from(MANDY_TORSO), ..regs() };
        unsafe { name_asked(&mut r) };
        assert_eq!((name, r.rax), (5, 0));
        let mut r = Regs { rdx: u64::from(MANDY_TORSO), r8: u64::from(MUSCLE_RELIEF[3]), ..regs() };
        unsafe { maps_asked(&mut r) };
        assert_eq!(r.rdx, u64::from(MANDY_TORSO));

        // G5 marks a trained list with the switch off too: what it put on before is to come off.
        SEATS[0].active.store(false, Relaxed);
        let mut r = Regs { rcx: worn.component.as_ptr() as u64, ..regs() };
        unsafe { taken_off_entered(&mut r) };
        assert!(Marks::get(SHAPE_TRAINED));
        let mut r = Regs { rcx: lucia.component.as_ptr() as u64, ..regs() };
        unsafe { taken_off_entered(&mut r) };
        assert!(!Marks::get(SHAPE_TRAINED));

        // The switch off: no mark even for a trained list.
        let mut r = Regs { rcx: list.as_ptr() as u64, ..regs() };
        unsafe { ready_entered(&mut r) };
        let mut r = Regs { rcx: worn.component.as_ptr() as u64, ..regs() };
        unsafe { shape_entered(&mut r) };
        assert!(!Marks::get(READY_TRAINED) && !Marks::get(SHAPE_TRAINED));
    }

    /// The five preset lists, each with room for `fit`.
    struct Lists {
        head: Box<[u64; 2]>,
        _each: Box<[[u64; 2]; 5]>,
        room: Vec<Vec<u32>>,
    }

    fn lists_of(fit: u32) -> Lists {
        let mut room: Vec<Vec<u32>> = (0..5).map(|_| vec![0u32; fit as usize]).collect();
        let each: Box<[[u64; 2]; 5]> = Box::new(std::array::from_fn(|i| [u64::from(fit), room[i].as_mut_ptr() as u64]));
        Lists { head: Box::new([5 << 32, each.as_ptr() as u64]), _each: each, room }
    }

    impl Lists {
        fn at(&self) -> u64 {
            self.head.as_ptr() as u64
        }
        /// What the caller reads of list `i`.
        fn of(&self, i: usize) -> Vec<u32> {
            // SAFETY: the test's own list: how many there are, at +4.
            let n = unsafe { read_volatile((self.head[1] as usize + i * PRESET_LIST + 4) as *const u32) } as usize;
            (0..n).map(|k| unsafe { read_volatile(self.room[i].as_ptr().add(k)) }).collect()
        }
    }

    fn put_on(piece: u32, lists: &Lists) -> u64 {
        let mut r = Regs { rdx: u64::from(piece), r8: lists.at(), ..regs() };
        unsafe { put_on_asked(&mut r) };
        r.rax
    }

    /// What `GROWN` gives at a level, by zone of the game's: the whole body's value where no zone has its own.
    fn shape_at(level: Option<usize>) -> Vec<(&'static str, u8)> {
        let value = |g: &Grown| level.map_or(g.hers, |l| g.to[l].0);
        let whole = value(&GROWN[0]);
        let mut out: Vec<(&'static str, u8)> = GROWN[1..].iter().map(|g| (g.zone, value(g))).collect();
        out.extend(["belly", "muffin", "neck"].map(|z| (z, whole)));
        out
    }

    /// Her own shape only grows from her values, within its limits.
    #[test]
    fn her_shape_only_grows() {
        let hers = shape_at(None);
        let mut before = hers.clone();
        for level in 0..5 {
            let now = shape_at(Some(level));
            for ((zone, was), (z, is)) in before.iter().zip(&now) {
                assert!(zone == z && is >= was && *is <= 10, "{zone} at level {}: {was} to {is}", level + 1);
            }
            let of = |all: &[(&str, u8)], z: &str| all.iter().find(|a| a.0 == z).unwrap().1;
            assert!(of(&now, "glutes, weight") > of(&hers, "glutes, weight"));
            assert!(level == 0 || of(&now, "glutes") > of(&hers, "glutes"));
            assert!(of(&now, "glutes") <= 6 && of(&now, "glutes, weight") <= 4);
            assert!(of(&now, "thighs") <= 2 && of(&now, "thighs, weight") == 4);
            assert!(of(&now, "belly") <= 4 && of(&now, "muffin") <= 4);
            assert_eq!((of(&now, "hips"), of(&now, "chest"), of(&now, "hips, weight")), (2, 2, 2));
            before = now;
        }
        assert!((1..5).all(|l| shape_at(Some(l)) != shape_at(Some(l - 1))));
        let all: Vec<(&str, u8, u32)> = GROWN.iter().flat_map(|g| g.to.iter().map(|t| (g.zone, t.0, t.1))).collect();
        for a in &all {
            for b in &all {
                assert_eq!((a.0, a.1) == (b.0, b.1), a.2 == b.2, "{a:x?} {b:x?}");
            }
        }
        assert!(GROWN.iter().filter(|g| g.list == ZONE).count() <= 0x20);
        assert_eq!((TAGS[WHOLE], TAGS[ZONE]), (0x3631_3cc7, 0x6b3f_b5a6));
        assert_eq!(MUSCLE.map(|m| level_of(m).unwrap()), [0, 0, 1, 1, 2, 3, 4]);
        assert_eq!(level_of(PLAIN[0]), None);
    }

    /// Weight only adds to her own and to what the muscle beside it gives, and more at each level.
    #[test]
    fn her_weight_only_grows() {
        assert!(GROWN[GROWN_WEIGHT].iter().all(|g| g.zone.ends_with(", weight") && HEAVIER.iter().any(|h| h.zone == g.zone && h.hers == g.hers)));
        assert_eq!(GROWN.iter().filter(|g| g.zone.ends_with(", weight")).count(), GROWN_WEIGHT.len());
        for h in &HEAVIER {
            let v = h.to.map(|t| t.0);
            assert!(h.hers <= v[2] && v[2] <= v[3] && v[3] <= v[4] && v[0] >= h.hers && v[1] >= v[0], "{}", h.zone);
            assert!(v[4] <= h.hers + 4, "{}", h.zone);
            if let Some(g) = GROWN.iter().find(|g| g.zone == h.zone) {
                assert!(v[0] >= g.to[0].0 && v[1] >= g.to[1].0);
            }
            for (a, b) in h.to.iter().flat_map(|a| h.to.iter().map(move |b| (a, b))) {
                assert_eq!(a.0 == b.0, a.1 == b.1, "{}", h.zone);
            }
        }
        assert!(HEAVIER.iter().filter(|h| h.to[4].0 > h.hers).count() == 12);
        assert!(GROWN.len() + HEAVIER.len() < 0x20);
        assert_eq!(WEIGHT.map(|w| (weight_of(w), level_of(w))), [(Some(2), None), (Some(3), None), (Some(4), None)]);
        assert_eq!(weight_of(PLAIN[0]), None);
    }

    /// What each piece gives where a shape is put on (G6) and taken off (G7).
    #[test]
    fn the_pieces_that_give_way() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        assert!(MANDY_SHAPE.contains(&0x75d9_6b01));
        std::thread::spawn(|| {
            let (calves, others) = (0xe2cf_81e3, [MANDY_HEAD, PLAIN[0], 0xa58d_2940, MANDY_HIPS]);
            let mark = |lucias: bool, relief: bool| {
                Marks::set(SHAPE_TRAINED, true);
                Marks::set(SHAPE_LUCIAS, lucias);
                Marks::set(SHAPE_RELIEF, relief);
            };
            // Her own shape.
            mark(false, false);
            for p in MANDY_SHAPE.into_iter().chain(MANDY_WEIGHT) {
                let l = lists_of(0x20);
                assert_eq!(put_on(p, &l), 0x100, "{p:08x}");
                assert!((0..5).all(|i| l.of(i).is_empty()));
            }
            for p in others.into_iter().chain([calves]) {
                assert_eq!(put_on(p, &lists_of(0x20)), 0, "{p:08x}");
            }
            for m in MUSCLE.into_iter().filter(|m| weight_of(*m).is_none()) {
                let (l, level) = (lists_of(0x20), level_of(m).unwrap());
                assert_eq!(put_on(m, &l), 0x101, "{m:08x}");
                assert_eq!(l.of(WHOLE), [GROWN[0].to[level].1]);
                assert_eq!(l.of(ZONE), GROWN[1..].iter().map(|g| g.to[level].1).collect::<Vec<_>>());
                assert!([1, 3, 4].iter().all(|i| l.of(*i).is_empty()));
            }
            // With weight: every zone once, the muscle of its level if it has one, and what gives way is just what is given.
            for m in [MUSCLE[1], MUSCLE[3]].into_iter().chain(WEIGHT) {
                let (l, level, w) = (lists_of(0x20), level_of(m), weight_of(m).unwrap());
                Marks::note(1, m);
                assert_eq!(put_on(m, &l), 0x101, "{m:08x}");
                assert_eq!(l.of(WHOLE), level.map(|v| GROWN[0].to[v].1).into_iter().collect::<Vec<_>>());
                let muscle = GROWN[GROWN_WEIGHT.end..].iter().filter_map(|g| Some(g.to[level?].1));
                assert_eq!(l.of(ZONE), muscle.chain(HEAVIER.iter().map(|g| g.to[w].1)).collect::<Vec<_>>());
                assert!(MANDY_WEIGHT.into_iter().chain([calves]).all(|p| put_on(p, &lists_of(0x20)) == 0x100));
                assert!(MANDY_SHAPE.into_iter().all(|p| put_on(p, &lists_of(0x20)) == if level.is_some() { 0x100 } else { 0 }));
                assert!(others.into_iter().all(|p| put_on(p, &lists_of(0x20)) == 0));
            }
            Marks::note(1, MUSCLE[4]);
            // No room for all, or not the game's lists: nothing written, and the piece's own as before.
            let l = lists_of(12);
            assert_eq!(put_on(MUSCLE[4], &l), 0);
            assert!((0..5).all(|i| l.of(i).is_empty()));
            let mut l = lists_of(0x20);
            l.head[0] = 4 << 32;
            assert_eq!(put_on(MUSCLE[4], &l), 0);
            let mut r = Regs { rdx: u64::from(MUSCLE[4]), r8: 0, ..regs() };
            unsafe { put_on_asked(&mut r) };
            assert_eq!(r.rax, 0);

            // Lucia's muscle: her shape pieces alone give way.
            mark(true, false);
            for p in MANDY_SHAPE {
                assert_eq!(put_on(p, &lists_of(0x20)), 0x100, "{p:08x}");
            }
            for p in MANDY_WEIGHT.into_iter().chain(MUSCLE).chain(others).chain([calves]) {
                let l = lists_of(0x20);
                assert_eq!(put_on(p, &l), 0, "{p:08x}");
                assert!((0..5).all(|i| l.of(i).is_empty()));
            }
            // The relief alone: the muscle piece alone.
            mark(false, true);
            for p in MUSCLE {
                assert_eq!(put_on(p, &lists_of(0x20)), 0x100, "{p:08x}");
            }
            for p in MANDY_SHAPE.into_iter().chain(MANDY_WEIGHT).chain(others) {
                assert_eq!(put_on(p, &lists_of(0x20)), 0, "{p:08x}");
            }

            // Taken off: all goes on to the game's own, with hers before the muscle piece's own.
            LISTS.store(true, Relaxed);
            let off = |piece: u32| {
                let l = lists_of(0x20);
                let mut r = Regs { rdx: u64::from(piece), r8: l.at(), ..regs() };
                unsafe { taken_off_asked(&mut r) };
                assert_eq!(r.rax, 0, "{piece:08x}");
                l
            };
            for (lucias, relief) in [(false, false), (true, false), (false, true)] {
                mark(lucias, relief);
                for p in MANDY_SHAPE.into_iter().chain(MANDY_WEIGHT).chain(others) {
                    assert!((0..5).all(|i| off(p).of(i).is_empty()));
                }
                assert_eq!(off(MUSCLE[6]).of(ZONE).len(), GROWN.len() - 1);
                assert_eq!(off(WEIGHT[2]).of(ZONE).len(), HEAVIER.len());
                assert_eq!(off(MUSCLE[1]).of(ZONE).len(), GROWN.len() - 1 - GROWN_WEIGHT.len() + HEAVIER.len());
            }

            // Not a trained Mandy: nothing anywhere.
            mark(false, false);
            Marks::set(SHAPE_TRAINED, false);
            for p in MANDY_SHAPE.into_iter().chain(MANDY_WEIGHT).chain(MUSCLE).chain(others) {
                assert_eq!(put_on(p, &lists_of(0x20)), 0, "{p:08x}");
                assert!((0..5).all(|i| off(p).of(i).is_empty()));
            }
        })
        .join()
        .unwrap();
        // Of the exercise pieces, all are hers to keep but Lucia's plain one; none is a skin to learn.
        assert!(MUSCLE.iter().chain(&WEIGHT).all(|p| kept(0, *p) && is_piece(0, *p)));
        assert!(!kept(0, PLAIN[0]) && is_piece(0, PLAIN[0]));
        assert!(MANDY_WEIGHT.iter().chain(&MANDY_SHAPE).all(|p| !is_piece(0, *p)));
        // None of the exercise slot's pieces is a state of the game's (dirt, make-up).
        assert!(MUSCLE.iter().chain(&WEIGHT).all(|p| !crate::states::known_state(*p)));
    }

    /// The tables of `hipwear` are sorted and consistent, and `failing` and `follows` read them.
    #[test]
    fn the_garments_of_a_middle_waist() {
        assert!(hipwear::FAILING.is_sorted_by(|a, b| a < b) && hipwear::FAILING_BUT.is_sorted_by(|a, b| a < b));
        assert!(hipwear::FAILING_BUT.iter().all(|b| hipwear::FAILING.binary_search(&b.0).is_err()));
        let never = || -> Option<u32> { panic!("asked for") };
        assert!(failing(0x5d85_91e7, never) && failing(0xd41c_cd1c, never));
        let another = || Some(1);
        for (piece, but) in hipwear::FAILING_BUT {
            assert!(failing(piece, another) && !failing(piece, || Some(but)) && !failing(piece, || None));
        }
        // None is a piece the hooks look for.
        assert!(!hipwear::FAILING.iter().any(|p| is_piece(0, *p) || MANDY_SHAPE.contains(p) || MANDY_WEIGHT.contains(p)));
        assert!(hipwear::FOLLOWING.is_sorted_by_key(|f| f.0) && follows(0x5d85_91e7) == MID && follows(0) == 0);
        assert!(hipwear::FOLLOWING.iter().all(|f| failing(f.0, another) && f.1 != 0 && usize::from(f.1) < 1 << crate::waistrigs::RIGS.len()));
        // With all of them corrected none is left with 0.3.
        assert!(hipwear::FAILING.iter().chain(hipwear::FAILING_BUT.iter().map(|b| &b.0)).all(|p| follows(*p) != 0));
    }

    /// Her hip width stays with a garment whose waistband follows her hips; 0.3 with any other of `hipwear`.
    #[test]
    fn her_hips_where_the_waistband_follows() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let cargo = 0x5d85_91e7;
        // One of another rig.
        let &(loose, other) = hipwear::FOLLOWING.iter().find(|f| f.1 & MID == 0 && failing(f.0, || None)).unwrap();
        let held = |pieces: &[u32]| {
            let worn = worn_of(&[&[MANDY_HEAD, MANDY_HIPS, MANDY_TORSO, MANDY_LEGS], pieces].concat());
            unsafe { worn_held(worn.component.as_ptr() as u64) }
        };
        let three = |p: u32| Some((Width::Three, p));
        for rigs in [0, MID, other, MID | other, u8::MAX] {
            waist::set_following(rigs);
            // Each by its own rig alone.
            for (piece, of) in [(cargo, MID), (loose, other)] {
                let on = rigs & of == of;
                assert_eq!((held(&[piece]).narrowed(), held(&[piece]).followed()), (if on { None } else { three(piece) }, on));
                if !on {
                    for with in [cargo, loose].into_iter().filter(|w| rigs & follows(*w) != 0) {
                        assert_eq!((held(&[piece, with]).narrowed(), held(&[with, piece]).narrowed()), (three(piece), three(piece)));
                    }
                }
            }
            assert_eq!((held(&[]).narrowed(), held(&[]).followed()), (None, false));
        }
        // As the hook of the shape takes it, and what the log says.
        SEATS[0].active.store(false, Relaxed);
        HIPS.store(true, Relaxed);
        LISTS.store(true, Relaxed);
        for (on, piece, marked, now) in [
            (MID, cargo, None, u64::from(cargo) << 8 | 0x16),
            (0, cargo, Width::Three.preset(), HIPS_OWN),
            (other, cargo, Width::Three.preset(), HIPS_OWN),
            (other, loose, None, u64::from(loose) << 8 | 0x16),
            (MID, loose, Width::Three.preset(), HIPS_OWN),
        ] {
            waist::set_following(on);
            HIPS_NOW.store(HIPS_OWN, Relaxed);
            let worn = worn_of(&[MANDY_HEAD, MANDY_HIPS, MANDY_TORSO, MANDY_LEGS, piece]);
            let mut r = Regs { rcx: worn.component.as_ptr() as u64, ..regs() };
            unsafe { shape_entered(&mut r) };
            assert_eq!((hips_marked(), HIPS_NOW.load(Relaxed)), (marked, now));
        }
        waist::set_following(MID);
        assert_eq!(hips_said(u64::from(cargo) << 8 | 0x16), "fitness: her hip width is her own, 0.6, with the garment 5d8591e7 on: its waistband follows her hips");
        assert!(hips_said(u64::from(cargo) << 8 | 0x23).ends_with("0.6 when she is next dressed)"));
        assert_eq!(hips_said(u64::from(cargo) << 8 | 3), "fitness: her hip width is 0.3 in place of 0.6, for the garment 5d8591e7");
        waist::set_following(0);
        assert_eq!(
            hips_said(u64::from(cargo) << 8 | 0x23),
            "fitness: her hip width is 0.3 in place of 0.6, for the garment 5d8591e7 (the waistbands' hook is not placed)"
        );
        HIPS.store(false, Relaxed);
        LISTS.store(false, Relaxed);
    }

    /// With no waistband following: 0.3 with a garment of `hipwear` on, only on her own body and with the mod on.
    #[test]
    fn her_hips_by_what_she_wears() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        waist::set_following(0);
        const HER: [u32; 4] = [MANDY_HEAD, MANDY_HIPS, MANDY_TORSO, MANDY_LEGS];
        const THREE: u32 = 0xda96_af65;
        let set = |training: bool, hips: bool, lists: bool| {
            SEATS[0].active.store(training, Relaxed);
            HIPS.store(hips, Relaxed);
            LISTS.store(lists, Relaxed);
        };
        // What the piece of her hip width gives where a list's shape is put on: the answer, and the lists.
        let hips_of = |pieces: &[(u32, u32)], fit: u32| {
            let worn = worn_as(pieces);
            let mut r = Regs { rcx: worn.component.as_ptr() as u64, ..regs() };
            unsafe { shape_entered(&mut r) };
            let l = lists_of(fit);
            let rax = put_on(MANDY_HIPS, &l);
            assert!([0, 1, 3, 4].iter().all(|i| l.of(*i).is_empty()));
            (rax, l.of(ZONE))
        };
        let with = |more: &[u32]| HER.iter().chain(more).map(|p| (*p, 0x44e2_1c90)).collect::<Vec<_>>();
        let (cargo, shorts, high) = (0x5d85_91e7, 0xf7b4_7268, 0x0595_ad5a);
        let hers = (0, vec![]);
        let narrow = (0x101, vec![THREE]);
        // Untrained, and at every level, with the training shown or not.
        for training in [true, false] {
            set(training, true, true);
            assert_eq!(hips_of(&with(&[cargo]), 0x20), narrow);
            assert_eq!(HIPS_NOW.load(Relaxed), u64::from(cargo) << 8 | 3 | HIPS_NOT_YET);
            assert_eq!(shape_marked(), None);
            // Another pair of trousers: 0.6 again.
            assert_eq!(hips_of(&with(&[high]), 0x20), hers);
            assert_eq!(HIPS_NOW.load(Relaxed), HIPS_OWN);
            assert_eq!(hips_of(&with(&[shorts]), 0x20), hers);
            assert_eq!(hips_of(&with(&[]), 0x20), hers);
            for m in MUSCLE {
                assert_eq!(hips_of(&with(&[m, cargo]), 0x20), narrow);
                assert_eq!(shape_marked(), Some(if training { Shape::Hers } else { Shape::Relief }));
                assert_eq!(hips_of(&with(&[cargo, m]), 0x20), narrow);
                assert_eq!(hips_of(&with(&[m, high]), 0x20), hers);
            }
        }
        // The variant matters only for the pieces listed by exception.
        assert_eq!(hips_of(&[with(&[]), vec![(cargo, 0x0ca9_532a)]].concat(), 0x20), narrow);
        let (piece, but) = hipwear::FAILING_BUT[0];
        assert_eq!(hips_of(&[with(&[]), vec![(piece, but)]].concat(), 0x20), hers);
        assert_eq!(hips_of(&[with(&[]), vec![(piece, 0x44e2_1c90)]].concat(), 0x20), narrow);
        // Nothing on other bodies.
        for body in [vec![LUCIA_TORSO, LUCIA_LEGS, cargo], vec![MANDY_TORSO, MANDY_LEGS, MANDY_HIPS, cargo], vec![MANDY_HEAD, MANDY_HIPS, cargo], vec![MANDY_HEAD, MANDY_TORSO, cargo]] {
            let body: Vec<(u32, u32)> = body.into_iter().map(|p| (p, 0x44e2_1c90)).collect();
            HIPS_NOW.store(1, Relaxed);
            assert_eq!(hips_of(&body, 0x20), hers);
            assert_eq!(HIPS_NOW.load(Relaxed), 1);
        }
        // The mod off or Lucia not Mandy; the game's lists not as expected; no room in them.
        set(true, false, true);
        assert_eq!(hips_of(&with(&[cargo]), 0x20), hers);
        set(true, true, false);
        assert_eq!(hips_of(&with(&[cargo]), 0x20), hers);
        set(true, true, true);
        assert_eq!(hips_of(&with(&[cargo]), 0), hers);
        // Taken off, whatever is worn: her piece's own preset, of the same zone.
        assert_eq!(hips_of(&with(&[cargo]), 0x20), narrow);
        let l = lists_of(0x20);
        let mut r = Regs { rdx: u64::from(MANDY_HIPS), r8: l.at(), ..regs() };
        unsafe { taken_off_asked(&mut r) };
        assert_eq!((r.rax, l.of(ZONE).len()), (0, 0));
        // What the log says of it.
        assert_eq!(hips_said(0x00a1_2e9c << 8 | 3), "fitness: her hip width is 0.3 in place of 0.6, for the garment 00a12e9c");
        assert!(hips_said(HIPS_OWN).contains("her own, 0.6"));

        set(false, false, false);
    }

    /// Each lead is told of a turn of the switch once, and not of what the run started with.
    #[test]
    fn the_switch_turned() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!is_turn(0, true) && !is_turn(0, false));
        assert!(!is_turn(2, true) && !is_turn(1, false));
        assert!(is_turn(2, false) && is_turn(1, true));
        TURNED.iter().for_each(|t| t.store(true, Relaxed));
        assert!(turned(0) && !turned(0) && turn_waits() && turned(1) && !turned(1) && !turn_waits());
    }

    /// What is made again at a turn: with a piece of the exercise on, or without the one it is due, for each lead.
    #[test]
    fn what_goes_by_the_switch() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        with_cal(|| {
            let (his, two) = (cals_look(), 0x8595_c4c1);
            let with = |piece: u32| his.iter().copied().chain([(piece, 0x44e2_1c90)]).collect::<Vec<_>>();
            assert!(can_show(1) && !can_show(0));
            // On: the outfit asked for has the piece and what was made with the switch off has not; or the level is known.
            assert!(of_the_switch(1, &his, Some(&with(two))) && !of_the_switch(1, &his, Some(&his)) && !of_the_switch(1, &his, None));
            at_level(1, two);
            assert!(of_the_switch(1, &his, None));
            // Off: only what has one on.
            SEATS[1].active.store(false, Relaxed);
            assert!(!of_the_switch(1, &his, Some(&with(two))) && of_the_switch(1, &with(two), None) && can_show(1));
            // Lucia's are not his.
            assert!(!of_the_switch(1, &with(LEVEL_4), None));
        });
    }

    /// With the switch off, a trained Lucia's piece gives Mandy no shape and none of hers gives way. With the
    /// mod off, or on Lucia's own body, the piece gives its own as in the game.
    #[test]
    fn the_switch_off_leaves_her_own_body() {
        let _held = SWITCHES.lock().unwrap_or_else(|e| e.into_inner());
        let hers = || MANDY_SHAPE.into_iter().chain(MANDY_WEIGHT).chain([MANDY_CALVES]);
        SEATS[0].active.store(false, Relaxed);
        for lists in [true, false] {
            LISTS.store(lists, Relaxed);
            for piece in MUSCLE.into_iter().chain(WEIGHT) {
                HIPS.store(true, Relaxed);
                shaped(&[MANDY_HEAD, MANDY_HIPS, MANDY_TORSO, piece, MANDY_LEGS]);
                let l = lists_of(0x20);
                assert_eq!(put_on(piece, &l), 0x100, "{piece:08x}");
                assert!(hers().all(|p| put_on(p, &l) == 0));
                assert!((0..5).all(|i| l.of(i).is_empty()));
                // Lucia's own body, and the mod off.
                shaped(&[LUCIA_TORSO, piece, LUCIA_LEGS]);
                assert_eq!(put_on(piece, &l), 0);
                HIPS.store(false, Relaxed);
                shaped(&[MANDY_HEAD, MANDY_HIPS, MANDY_TORSO, piece, MANDY_LEGS]);
                assert_eq!(put_on(piece, &l), 0);
            }
        }
        // Turned on again: her own shape, grown.
        SEATS[0].active.store(true, Relaxed);
        LISTS.store(true, Relaxed);
        shaped(&[MANDY_HEAD, MANDY_HIPS, MANDY_TORSO, LEVEL_4, MANDY_LEGS]);
        let l = lists_of(0x20);
        assert_eq!((put_on(LEVEL_4, &l), put_on(MANDY_SHAPE[0], &l)), (0x101, 0x100));
        SEATS[0].active.store(false, Relaxed);
        LISTS.store(false, Relaxed);
    }

    /// The marks' table: each thread its own slot, kept, and none shared.
    #[test]
    fn the_marks_by_thread() {
        let all: Vec<_> = (0..8)
            .map(|i| {
                std::thread::spawn(move || {
                    let on = i % 2 == 0;
                    Marks::set(READY_TRAINED, on);
                    std::thread::yield_now();
                    let mine = Marks::get(READY_TRAINED);
                    Marks::set(READY_TRAINED, false);
                    (on, mine, Marks::get(READY_TRAINED))
                })
            })
            .collect();
        for t in all {
            let (on, mine, after) = t.join().unwrap();
            assert_eq!(mine, on);
            assert!(!after);
        }
        // Clearing a mark never takes a slot.
        let slot = std::thread::spawn(|| {
            Marks::set(SHAPE_TRAINED, false);
            Marks::slot(Marks::me(), false)
        });
        assert_eq!(slot.join().unwrap(), None);
    }
}
