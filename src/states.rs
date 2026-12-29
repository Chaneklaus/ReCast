//! The game's own states of the leads (dirt and make-up that has run) stay the game's.
//!
//! Every list of pieces the mod makes leaves out the state pieces of what it is made of, and gets
//! at its end those the game has on the lead at that moment. Saves that already have such pieces
//! out of place are mended once per load, on the game's script thread. Dirt is never taken away
//! without being given back to the game.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::{mem, wears::say};

type Pieces = Vec<(u32, u32)>;

/// The game's records of the persistent characters.
const PEOPLE: usize = 0x78a_ba10;
const PERSON_EACH: usize = 0x948;
/// The leads' records, Lucia's and Jason's.
pub const LEADS: [u32; crate::settings::LEADS] = [0xd058_819f, 0x072b_3ff4];
const NAMES: [&str; crate::settings::LEADS] = ["Lucia", "Jason"];
/// Offsets in a character's record: outfits, dirt zones and make-up.
const OUTFITS: usize = 0x10;
const OUTFITS_N: usize = 0x18;
const ZONES: usize = 0x50;
const ZONES_N: usize = 0x58;
const ZONE_EACH: usize = 20;
const MAKEUP: usize = 0x34;
/// The game's lists of pieces in use.
const LISTS: usize = 0x78a_34d0;
/// The person outfit.
pub const PERSON: u32 = 0x3db5_f65a;

/// The slots of the game's states.
pub const STATE_SLOTS: [u32; 5] = [0x4ba9_9566, 0x372b_a880, 0x0f93_a781, 0x1c7c_d7f5, 0xa9b1_6c2e];

/// The natives called and what they call.
const EVOLVE: usize = 0x3e8_3fa0;
const ZONE_LEVEL: usize = 0x3e9_0ee0;
/// The zones' clock.
const NOW: usize = 0x27c_2f60;
/// `_RESET_PERSCHAR_DIRT`, whole, and the jump it calls: what a shower does. The test build's alone.
#[cfg(feature = "trial")]
const RESET: usize = 0x3e8_f8b0;
#[cfg(feature = "trial")]
#[rustfmt::skip]
const RESET_CODE: [u8; 72] = [
    0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x27, 0x48, 0x8d, 0x3d, 0x1a, 0x4c,
    0xc4, 0x06, 0x48, 0x89, 0xf9, 0xe8, 0x72, 0x52, 0x17, 0xfc, 0x48, 0x8b, 0x06, 0x8b, 0x08, 0xe8, 0xb8, 0x7b, 0x00, 0x00,
    0x48, 0x89, 0xf9, 0x48, 0x83, 0xc4, 0x28, 0x5f, 0x5e, 0xe9, 0xca, 0xe1, 0xf0, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0x47,
    0xcf, 0xbf, 0x24, 0xc7, 0xfb, 0x7d, 0xb9, 0x48, 0x89, 0x08, 0xeb, 0xc7,
];
#[cfg(feature = "trial")]
const RESET_STEP: (usize, [u8; 7]) = (0x3e9_7490, [0x31, 0xd2, 0xe9, 0x39, 0x22, 0x93, 0xfe]);
/// Takes a piece out of a list, under the lists' own lock.
const REMOVE: usize = 0x277_7040;

/// Code of the natives, checked whole before any is called.
#[rustfmt::skip]
const EVOLVE_CODE: [u8; 89] = [
    0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x38, 0x48, 0x8d, 0x3d, 0x2a, 0x05,
    0xc5, 0x06, 0x48, 0x89, 0xf9, 0xe8, 0x82, 0x0b, 0x18, 0xfc, 0x48, 0x8b, 0x06, 0x44, 0x8b, 0x40, 0x10, 0x8b, 0x08, 0x8b,
    0x50, 0x08, 0xe8, 0xe1, 0x20, 0x03, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0x0f, 0xb6, 0xc0, 0x48, 0x89, 0x01, 0x48, 0x89, 0xf9,
    0x48, 0x83, 0xc4, 0x28, 0x5f, 0x5e, 0xe9, 0xc9, 0x9a, 0xf1, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0x65, 0x16, 0xaa, 0x0a,
    0x03, 0x58, 0x1c, 0x1c, 0x48, 0x89, 0x08, 0xeb, 0xb6,
];
#[rustfmt::skip]
const ZONE_LEVEL_CODE: [u8; 80] = [
    0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x2f, 0x48, 0x8d, 0x3d, 0xea, 0x35,
    0xc4, 0x06, 0x48, 0x89, 0xf9, 0xe8, 0x42, 0x3c, 0x17, 0xfc, 0x48, 0x8b, 0x06, 0xc5, 0xfa, 0x10, 0x50, 0x10, 0x8b, 0x08,
    0x8b, 0x50, 0x08, 0xe8, 0xa0, 0x4e, 0x00, 0x00, 0x48, 0x89, 0xf9, 0x48, 0x83, 0xc4, 0x28, 0x5f, 0x5e, 0xe9, 0x92, 0xcb,
    0xf0, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0xc7, 0xf0, 0x37, 0x25, 0xaa, 0xf0, 0x99, 0x55, 0x48, 0x89, 0x08, 0xeb, 0xbf,
];
/// What each native calls.
const STEPS: [(usize, [u8; 7]); 2] = [(0x3eb_60b0, [0xe9, 0xbb, 0x3a, 0x91, 0xfe, 0xcc, 0xcc]), (0x3e9_5db0, [0xe9, 0x8b, 0xc1, 0x8d, 0xfe, 0xcc, 0xcc])];
/// The clock's code.
#[rustfmt::skip]
const NOW_CODE: [u8; 80] = [
    0x56, 0x57, 0x48, 0x83, 0xec, 0x38, 0x89, 0xcf, 0x31, 0xf6, 0xe8, 0xd1, 0xe5, 0x1e, 0xfe, 0x84, 0xc0, 0x74, 0x34, 0x48,
    0x8d, 0x74, 0x24, 0x2c, 0x81, 0xff, 0x9f, 0x81, 0x58, 0xd0, 0xb8, 0x85, 0x4b, 0x63, 0xb3, 0x41, 0xb9, 0x5c, 0x0e, 0x35,
    0x25, 0xba, 0x40, 0x99, 0x73, 0x90, 0x44, 0x0f, 0x44, 0xc8, 0x48, 0x89, 0xf1, 0x45, 0x31, 0xc0, 0xe8, 0x33, 0xd8, 0x9b,
    0xfd, 0x48, 0x89, 0xf1, 0xe8, 0x6b, 0x1f, 0x2e, 0xfe, 0x89, 0xc6, 0x89, 0xf0, 0x48, 0x83, 0xc4, 0x38, 0x5f, 0x5e, 0xc3,
];
/// The start of the removal routine.
#[rustfmt::skip]
const REMOVE_CODE: [u8; 30] = [
    0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20, 0x89, 0xce, 0x48, 0x8d, 0x0d, 0x68, 0xea, 0x11, 0x05, 0x89, 0xd7, 0xe8, 0xe9,
    0xda, 0x88, 0xfd, 0x89, 0xf9, 0xe8, 0x32, 0xb4, 0xff, 0xff,
];

/// The dirt zones: hash, name for the log, slot, and Lucia's and Jason's piece for each level (from the game's
/// own table of them, 57919727).
#[rustfmt::skip]
pub const ZONE_TABLE: [(u32, &str, u32, [[u32; 6]; crate::settings::LEADS]); 4] = [
    (0x186c_51d3, "legs", 0x4ba9_9566, [
        [0x9920_ad2a, 0xa2f2_c0ce, 0xb4b6_6455, 0x7743_cd8b, 0x61d9_3e9c, 0x6ba7_5238],
        [0x821a_7647, 0x5058_92c4, 0x5fd3_31b9, 0x2d0c_cc2d, 0x3b4e_68b0, 0x0a8b_072a],
    ]),
    (0x6b15_10e2, "body", 0x372b_a880, [
        [0xf83f_dfcf, 0x0159_f203, 0x1398_9680, 0x9cd0_a8ee, 0xaf26_4d99, 0xc043_efd4],
        [0x69e0_602b, 0x4091_0d8d, 0x4e82_a970, 0x4162_0f33, 0x4fb7_abde, 0x23d5_541a],
    ]),
    (0xa40c_2ad1, "head", 0x0f93_a781, [
        [0xef7b_c63e, 0xdf3a_25bb, 0xccec_8120, 0xd6e0_14eb, 0xf418_4f5b, 0x0255_ebd6],
        [0x1842_4d55, 0x28ae_ee2e, 0xf6ed_0aab, 0x2773_ebbc, 0xf3b1_8438, 0x01a3_201b],
    ]),
    (0xba9d_bd81, "fourth", 0x1c7c_d7f5, [
        [0xdd88_de40, 0xebe7_7afd, 0xb6c8_10bf, 0xc7f9_b322, 0xa361_69f2, 0x706b_0406],
        [0x5118_1400, 0x435c_f886, 0xfcb5_eb5d, 0xee96_4f1e, 0x1854_a29a, 0x0a12_0615],
    ]),
];

/// Every dirt piece of the game, sorted.
#[rustfmt::skip]
const DIRT_PIECES: [u32; 89] = [
    0x0159f203, 0x01a3201b, 0x0255ebd6, 0x0a120615, 0x0a713a0e, 0x0a8b072a, 0x0ea48fb6, 0x12ca5d27, 0x13989680, 0x18424d55,
    0x1854a29a, 0x18b9a387, 0x1b1f1d90, 0x215bfa4a, 0x23d5541a, 0x2773ebbc, 0x28aeee2e, 0x28d9a201, 0x2a6ca905, 0x2a7eb219,
    0x2d0ccc2d, 0x2d54d00f, 0x303e4104, 0x3223f0b7, 0x357f7e0e, 0x3b4e68b0, 0x40910d8d, 0x4117ed34, 0x41620f33, 0x435cf886,
    0x4e82a970, 0x4fb7abde, 0x505892c4, 0x51181400, 0x5cd31a2d, 0x5fd331b9, 0x61d93e9c, 0x627433b4, 0x69e0602b, 0x6ba75238,
    0x706b0406, 0x7743cd8b, 0x7906e772, 0x7fa375b7, 0x821a7647, 0x92b19dac, 0x93db083c, 0x9707e264, 0x9920ad2a, 0x9cd0a8ee,
    0xa2f2c0ce, 0xa36169f2, 0xa63cacff, 0xa821a77e, 0xaf264d99, 0xb0b0c1e7, 0xb4b66455, 0xb6c810bf, 0xbd11cb9c, 0xc043efd4,
    0xc2096498, 0xc2777b62, 0xc41a7a03, 0xc70e5cfc, 0xc7f9b322, 0xccec8120, 0xd4e6f92f, 0xd6e014eb, 0xd834a8b1, 0xda362adf,
    0xdd88de40, 0xdf3a25bb, 0xdfe3dc9d, 0xe127c61f, 0xe972c958, 0xebe77afd, 0xec2db18e, 0xee964f1e, 0xef7bc63e, 0xf3b18438,
    0xf4184f5b, 0xf688e384, 0xf6ed0aab, 0xf83fdfcf, 0xfb62b7e3, 0xfc13d54c, 0xfcb5eb5d, 0xfcc071c8, 0xffb7f626,
];
#[rustfmt::skip]
const DIRT_ZONE: [u8; 89] = [
    1, 2, 2, 3, 2, 0, 1, 1, 1, 2, 3, 0, 1, 1, 1, 2, 2, 1, 2, 1, 0, 0, 1, 1, 1, 0, 1, 3, 1, 3,
    1, 1, 0, 3, 1, 0, 0, 1, 1, 0, 3, 0, 0, 0, 0, 2, 1, 1, 0, 1, 0, 3, 1, 2, 1, 1, 0, 3, 2, 1,
    1, 0, 3, 1, 3, 2, 2, 2, 2, 0, 3, 2, 2, 2, 0, 3, 0, 3, 2, 2, 2, 0, 2, 1, 1, 1, 3, 2, 1,
];
/// Jason's outfits that have dirt of their own in the game's catalogue (10 of his 248, by their names there): that dirt,
/// and the rest of the outfit but for its exercise piece, sorted. Read 2026-12-22.
#[rustfmt::skip]
const JASONS_DIRTY: [(&[u32], &[u32]); 10] = [
    // 695b4a1d
    (&[0x0a71_3a0e, 0xc70e_5cfc], &[
        0x025f_155a, 0x0a10_293e, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x32fe_9e34, 0x38c9_2bd2, 0x4043_69b4, 0x4763_f298, 0x55a0_8b23,
        0x5871_bdc2, 0x5d08_bce5, 0x6324_c736, 0x6f26_d753, 0x7697_8833, 0x7d49_e472, 0x8580_b9d6, 0x8797_57f2, 0x9035_5d25, 0x9617_8be5,
        0x97ce_a2b6, 0x9b35_5f82, 0x9bb2_92b4, 0xaf03_009b, 0xaf85_056d, 0xb0d5_2151, 0xb202_4167, 0xb543_c553, 0xb9ba_b173, 0xbb79_5106,
        0xbdbf_ef4d, 0xbf43_d9dd, 0xc8c7_3da0, 0xca00_e972, 0xf03e_f4fc, 0xfd3a_4de7,
    ]),
    // 3cf12270
    (&[0x92b1_9dac, 0xc209_6498], &[
        0x025f_155a, 0x0a10_293e, 0x14e0_819e, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x2d02_589d, 0x3023_c5cd, 0x32fe_9e34, 0x38c9_2bd2,
        0x3d08_7751, 0x4043_69b4, 0x4763_f298, 0x4d7f_8602, 0x55a0_8b23, 0x5d08_bce5, 0x622d_e3b0, 0x6324_c736, 0x659c_eb3e, 0x6f26_d753,
        0x7697_8833, 0x7d49_e472, 0x82c4_094b, 0x8580_b9d6, 0x8797_57f2, 0x8f35_d980, 0x9035_5d25, 0x9232_927d, 0x97ce_a2b6, 0x9b35_5f82,
        0x9bb2_92b4, 0x9c80_f3da, 0x9d22_33ff, 0xaf03_009b, 0xaf85_056d, 0xb03c_9257, 0xb0d5_2151, 0xb202_4167, 0xb543_c553, 0xb9ba_b173,
        0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc613_4de3, 0xc8c7_3da0, 0xca00_e972, 0xcbab_7572, 0xdb28_e96f, 0xdd10_f442, 0xfbe5_4587,
    ]),
    // 745420d6
    (&[0xb0b0_c1e7, 0xfcc0_71c8], &[
        0x025f_155a, 0x0a10_293e, 0x14e0_819e, 0x18b7_2f3a, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x2d02_589d, 0x3023_c5cd, 0x32fe_9e34,
        0x38c9_2bd2, 0x3d08_7751, 0x4043_69b4, 0x4763_f298, 0x4d7f_8602, 0x55a0_8b23, 0x5d08_bce5, 0x6324_c736, 0x659c_eb3e, 0x6f26_d753,
        0x73bc_86d5, 0x7697_8833, 0x79be_8cc8, 0x7d49_e472, 0x82c4_094b, 0x8459_f6c8, 0x8580_b9d6, 0x8797_57f2, 0x8f35_d980, 0x9035_5d25,
        0x97ce_a2b6, 0x9b35_5f82, 0x9bb2_92b4, 0x9c80_f3da, 0xaf03_009b, 0xaf85_056d, 0xb03c_9257, 0xb0d5_2151, 0xb202_4167, 0xb543_c553,
        0xb9ba_b173, 0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc8c7_3da0, 0xca00_e972, 0xcbab_7572, 0xdb28_e96f, 0xdd10_f442, 0xfbe5_4587,
    ]),
    // 97ca5fe4
    (&[0x6274_33b4, 0xd4e6_f92f], &[
        0x025f_155a, 0x0a10_293e, 0x1aa4_451f, 0x1d54_c182, 0x1ffa_54dc, 0x2578_9079, 0x2be6_afc3, 0x32fe_9e34, 0x38c9_2bd2, 0x4043_69b4,
        0x4109_6158, 0x4763_f298, 0x55a0_8b23, 0x5d08_bce5, 0x6324_c736, 0x6dca_166d, 0x6f26_d753, 0x7697_8833, 0x7d49_e472, 0x8459_f6c8,
        0x8580_b9d6, 0x8797_57f2, 0x9035_5d25, 0x97ce_a2b6, 0x9b35_5f82, 0x9bb2_92b4, 0x9c80_f3da, 0x9e2f_7319, 0xaf03_009b, 0xaf85_056d,
        0xb0d5_2151, 0xb202_4167, 0xb543_c553, 0xb9ba_b173, 0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc8c7_3da0, 0xca00_e972, 0xe801_bee6,
        0xf661_a732, 0xfbb4_1b17,
    ]),
    // 8f7dc3ae
    (&[0x215b_fa4a, 0x4117_ed34, 0xa821_a77e], &[
        0x025f_155a, 0x0516_a00e, 0x0956_1c2f, 0x0a10_293e, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x32fe_9e34, 0x38c9_2bd2, 0x4043_69b4,
        0x4763_f298, 0x55a0_8b23, 0x5d08_bce5, 0x5eea_fd66, 0x60da_3578, 0x6f26_d753, 0x7697_8833, 0x7d49_e472, 0x8797_57f2, 0x9035_5d25,
        0x97ce_a2b6, 0x984f_a1ba, 0x9b35_5f82, 0x9bb2_92b4, 0xa0fb_660a, 0xaf03_009b, 0xaf85_056d, 0xb202_4167, 0xb543_c553, 0xb9ba_b173,
        0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc595_65e5, 0xc8c7_3da0, 0xc989_9e70, 0xd50a_d07c, 0xfbe5_4587,
    ]),
    // 41bb282a
    (&[0x01a3_201b, 0x12ca_5d27, 0x4117_ed34], &[
        0x0125_8dab, 0x025f_155a, 0x0516_a00e, 0x0956_1c2f, 0x098e_4f2d, 0x0a10_293e, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x32fe_9e34,
        0x38c9_2bd2, 0x3d44_b98b, 0x4043_69b4, 0x4763_f298, 0x55a0_8b23, 0x5d08_bce5, 0x5eea_fd66, 0x6f26_d753, 0x7697_8833, 0x7d49_e472,
        0x8797_57f2, 0x9035_5d25, 0x9405_db29, 0x97ce_a2b6, 0x984f_a1ba, 0x9b35_5f82, 0x9bb2_92b4, 0xa0fb_660a, 0xaf03_009b, 0xaf85_056d,
        0xb03c_9257, 0xb202_4167, 0xb543_c553, 0xb83b_6662, 0xb9ba_b173, 0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc595_65e5, 0xc8c7_3da0,
        0xca00_e972, 0xcc27_4b6c, 0xd1dd_d802, 0xe330_5e00, 0xfbe5_4587,
    ]),
    // 6ff08494
    (&[0x357f_7e0e], &[
        0x025f_155a, 0x0956_1c2f, 0x0a10_293e, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x2f08_6970, 0x32fe_9e34, 0x349c_8d36, 0x38c9_2bd2,
        0x3966_7161, 0x4043_69b4, 0x4763_f298, 0x4e9d_3f8e, 0x55a0_8b23, 0x5d08_bce5, 0x6f26_d753, 0x7697_8833, 0x7d49_e472, 0x8797_57f2,
        0x9035_5d25, 0x97ce_a2b6, 0x984f_a1ba, 0x9b35_5f82, 0x9bb2_92b4, 0xa0fb_660a, 0xad97_b320, 0xaf03_009b, 0xaf85_056d, 0xb03c_9257,
        0xb202_4167, 0xb543_c553, 0xb9ba_b173, 0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc8c7_3da0, 0xca00_e972, 0xd045_1c78, 0xd35e_fd97,
        0xd3c0_783e,
    ]),
    // 390b1a4e
    (&[0xb0b0_c1e7, 0xfcc0_71c8], &[
        0x025f_155a, 0x0a10_293e, 0x1aa4_451f, 0x1ffa_54dc, 0x2578_9079, 0x2d02_589d, 0x3023_c5cd, 0x32fe_9e34, 0x38c9_2bd2, 0x3d08_7751,
        0x4043_69b4, 0x4763_f298, 0x4d7f_8602, 0x55a0_8b23, 0x5d08_bce5, 0x6324_c736, 0x659c_eb3e, 0x6f26_d753, 0x73bc_86d5, 0x7697_8833,
        0x7d49_e472, 0x82c4_094b, 0x8459_f6c8, 0x8580_b9d6, 0x8797_57f2, 0x8f35_d980, 0x9035_5d25, 0x97ce_a2b6, 0x9b35_5f82, 0x9bb2_92b4,
        0xaf03_009b, 0xaf85_056d, 0xb03c_9257, 0xb0d5_2151, 0xb202_4167, 0xb543_c553, 0xb9ba_b173, 0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd,
        0xc8c7_3da0, 0xca00_e972, 0xcbab_7572, 0xdd10_f442, 0xe39f_e320, 0xfbe5_4587,
    ]),
    // 59735d5e
    (&[0x3223_f0b7], &[
        0x01f7_14f7, 0x025f_155a, 0x0a10_293e, 0x0ee1_c578, 0x1aa4_451f, 0x1ffa_54dc, 0x2484_4eac, 0x2578_9079, 0x2a46_224c, 0x3023_c5cd,
        0x32fe_9e34, 0x38c9_2bd2, 0x4043_69b4, 0x4109_6158, 0x4497_7cef, 0x4763_f298, 0x5399_c690, 0x55a0_8b23, 0x5d08_bce5, 0x6324_c736,
        0x6ae6_ac93, 0x6f26_d753, 0x7697_8833, 0x7b3d_c03d, 0x7d49_e472, 0x8580_b9d6, 0x8797_57f2, 0x9035_5d25, 0x97ce_a2b6, 0x9b35_5f82,
        0x9bb2_92b4, 0xac6b_0b9b, 0xaf03_009b, 0xaf85_056d, 0xb202_4167, 0xb543_c553, 0xb9ba_b173, 0xb9cc_5f2c, 0xbb79_5106, 0xbdbf_ef4d,
        0xbf43_d9dd, 0xc8c7_3da0, 0xdd1d_e611, 0xde84_6765, 0xdfef_7e78,
    ]),
    // f85ff7cc
    (&[0x3223_f0b7], &[
        0x01f7_14f7, 0x025f_155a, 0x0a10_293e, 0x1aa4_451f, 0x1ae6_bdb3, 0x1ffa_54dc, 0x2484_4eac, 0x2578_9079, 0x2a46_224c, 0x3023_c5cd,
        0x32fe_9e34, 0x38c9_2bd2, 0x4043_69b4, 0x4109_6158, 0x4763_f298, 0x5399_c690, 0x55a0_8b23, 0x5d08_bce5, 0x6324_c736, 0x6ae6_ac93,
        0x6f26_d753, 0x7697_8833, 0x7b3d_c03d, 0x7d49_e472, 0x8580_b9d6, 0x8797_57f2, 0x9035_5d25, 0x97ce_a2b6, 0x9b35_5f82, 0x9bb2_92b4,
        0xaf03_009b, 0xaf85_056d, 0xb202_4167, 0xb543_c553, 0xb9ba_b173, 0xb9cc_5f2c, 0xbb79_5106, 0xbdbf_ef4d, 0xbf43_d9dd, 0xc413_2fdc,
        0xc8c7_3da0, 0xdd1d_e611, 0xfdc8_a871,
    ]),
];

/// Whether a dirt piece came with an outfit of a lead's as the game made it. Lucia has such outfits too (10 of 279); hers are
/// mended as before.
pub fn came_with(lead: usize, pieces: &[(u32, u32)], piece: u32) -> bool {
    lead == 1 && JASONS_DIRTY.iter().any(|(dirt, rest)| dirt.contains(&piece) && rest.iter().all(|r| pieces.iter().any(|p| p.0 == *r)))
}

/// The characters with dirt of their own in some of their looks (never the first), by the game's catalogue: 31 of the 308.
/// Read 2026-12-23.
#[rustfmt::skip]
const THEIR_DIRT: [(&str, &[u32]); 31] = [
    ("andrea", &[0xb0b0_c1e7, 0xc209_6498, 0xfcc0_71c8]), ("andres_deleon", &[0x92b1_9dac, 0xb0b0_c1e7, 0xc209_6498, 0xd834_a8b1, 0xfcc0_71c8]), ("andy", &[0xb0b0_c1e7]),
    ("beefslap", &[0xb0b0_c1e7, 0xc209_6498, 0xf688_e384, 0xfcc0_71c8]), ("billy", &[0xb0b0_c1e7]), ("cesar_navarro", &[0xd834_a8b1]),
    ("donnie", &[0xb0b0_c1e7, 0xfcc0_71c8]), ("doug", &[0xc209_6498, 0xfcc0_71c8]), ("dr_bill", &[0x92b1_9dac, 0xb0b0_c1e7]), ("dunk", &[0xc209_6498, 0xe972_c958]),
    ("ej_billysgang", &[0xb0b0_c1e7, 0xfcc0_71c8]), ("felipe", &[0xc209_6498, 0xfcc0_71c8]), ("giorgio_gallo", &[0xfcc0_71c8]), ("gustavo_herrera", &[0xc209_6498]),
    ("jimmy_speargunguy", &[0x92b1_9dac, 0xc209_6498, 0xe972_c958]), ("joey", &[0x18b9_a387, 0x4117_ed34, 0xc209_6498, 0xfcc0_71c8]),
    ("karim", &[0x92b1_9dac, 0xb0b0_c1e7, 0xf688_e384]), ("lori", &[0xb0b0_c1e7, 0xfcc0_71c8]), ("nicole", &[0xb0b0_c1e7, 0xc043_efd4, 0xf6ed_0aab, 0xfcc0_71c8]),
    ("omar_dawoud", &[0xc209_6498, 0xd834_a8b1]), ("out_of_towner", &[0x2d0c_cc2d, 0xb0b0_c1e7, 0xd834_a8b1]),
    ("raul", &[0x92b1_9dac, 0xb0b0_c1e7, 0xc209_6498, 0xd834_a8b1, 0xfcc0_71c8]), ("ricky_billysgang", &[0xb0b0_c1e7, 0xd834_a8b1]),
    ("rita", &[0xb0b0_c1e7, 0xd834_a8b1, 0xe972_c958, 0xfcc0_71c8]), ("rosebud", &[0x92b1_9dac, 0xc209_6498, 0xe972_c958]), ("sam_billysgang", &[0xd834_a8b1]),
    ("sparky", &[0xb0b0_c1e7, 0xc209_6498, 0xfcc0_71c8]), ("sweat_juicy", &[0x92b1_9dac, 0xb0b0_c1e7, 0xc209_6498, 0xe972_c958]), ("valentina", &[0xf688_e384]),
    ("wyman", &[0xb0b0_c1e7, 0xf688_e384, 0xfcc0_71c8]), ("yago_jimenez", &[0xfcc0_71c8]),
];

/// Whether a dirt piece is of a look of that character's: no dirt of the lead's.
fn theirs(who: &str, piece: u32) -> bool {
    THEIR_DIRT.iter().any(|t| t.0 == who && t.1.contains(&piece))
}

/// The states of an outfit made as that character, for the lead's own body: without the dirt of the character's looks.
pub fn but_theirs(lead: usize, who: Option<&str>, pieces: &[(u32, u32)]) -> Pieces {
    pieces.iter().filter(|p| the_games_own(lead, p.0) || !who.is_some_and(|w| theirs(w, p.0))).copied().collect()
}

/// The make-up's degradation pieces.
const MAKEUP_PIECES: [u32; 3] = [0x21bb_b052, 0x2b13_d4be, 0x1740_1627];
const MAKEUP_CLEAN: u32 = 0x44e2_1c90;
const MAKEUP_RUN: [u32; 4] = [0xa84f_7441, 0xfc10_4078, 0x7af3_da26, 0x509a_bb46];
/// The level given back for a dirt piece that has none.
const NO_LEVEL: i32 = 3;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The natives and routines called are as expected.
static CALLS: AtomicBool = AtomicBool::new(false);
/// The records and lists read are as expected.
static READS: AtomicBool = AtomicBool::new(false);
/// The mend of this load for each lead, until it is done.
static MEND: [Mutex<Option<Mend>>; crate::settings::LEADS] = [const { Mutex::new(None) }; crate::settings::LEADS];
/// Dirt of no level just taken out of each lead's save: what they wear is to be made again without it.
static TAKEN: [Mutex<Vec<u32>>; crate::settings::LEADS] = [const { Mutex::new(Vec::new()) }; crate::settings::LEADS];
/// What the `state:` line said last of each lead.
static SAID: [Mutex<Option<String>>; crate::settings::LEADS] = [const { Mutex::new(None) }; crate::settings::LEADS];

/// Called once the hooks are in.
pub fn install(base: usize) {
    let same = |at: usize, code: &[u8]| {
        let mut b = vec![0u8; code.len()];
        mem::bytes(base + at, &mut b) && b == code
    };
    let reads = crate::remembered::readers_ok(base);
    let calls = reads
        && same(EVOLVE, &EVOLVE_CODE)
        && same(ZONE_LEVEL, &ZONE_LEVEL_CODE)
        && STEPS.iter().all(|(at, code)| same(*at, code))
        && same(NOW, &NOW_CODE)
        && same(REMOVE, &REMOVE_CODE);
    BASE.store(base, Relaxed);
    READS.store(reads, Relaxed);
    CALLS.store(calls, Relaxed);
    say(format_args!(
        "states: the game's dirt and make-up {}; saves mended at each load {}",
        if reads { "kept the game's in every outfit made" } else { "NOT read (the game's reads are not as this build has them): outfits as in 1.3.5" },
        if calls { "yes" } else { "NO (the game's dirt routines are not as this build has them)" }
    ));
}

/// A new load: its save is mended once, a little after.
pub fn session_starts() {
    for of in &MEND {
        if let Ok(mut m) = of.lock() {
            *m = Some(Mend::default());
        }
    }
    for of in &TAKEN {
        if let Ok(mut t) = of.lock() {
            t.clear();
        }
    }
}

/// The dirt taken out of a lead's save since the last call (`wears` then dresses them without it).
pub fn taken(lead: usize) -> Vec<u32> {
    TAKEN[lead].try_lock().map(|mut t| std::mem::take(&mut *t)).unwrap_or_default()
}

/// Dirt that is no level of the lead's: a scene's, or someone else's.
pub fn stray(lead: usize, piece: u32, is: impl Fn(u32) -> bool) -> bool {
    is(piece) && !the_games_own(lead, piece)
}

/// Whether a piece is a known state piece. Any thread.
pub fn known_state(piece: u32) -> bool {
    DIRT_PIECES.binary_search(&piece).is_ok() || MAKEUP_PIECES.contains(&piece)
}

/// Whether a piece is of a state slot (game's threads only when not known).
pub fn is_state(piece: u32) -> bool {
    known_state(piece) || crate::slots::slot_of(piece).is_some_and(|s| STATE_SLOTS.contains(&s))
}

/// Whether a piece is one the game itself puts on a lead and takes off.
pub fn the_games_own(lead: usize, piece: u32) -> bool {
    level_of(lead, piece).is_some() || MAKEUP_PIECES.contains(&piece)
}

/// Zone and level of one of a lead's dirt pieces.
fn level_of(lead: usize, piece: u32) -> Option<(usize, i32)> {
    ZONE_TABLE.iter().enumerate().find_map(|(z, t)| t.3[lead].iter().position(|p| *p == piece).map(|l| (z, l as i32)))
}

/// The zone of a dirt piece, if known.
fn zone_known(piece: u32) -> Option<usize> {
    DIRT_PIECES.binary_search(&piece).ok().map(|i| DIRT_ZONE[i] as usize)
}

/// As `zone_known`, else asks the game (game's threads only).
fn zone_of(piece: u32) -> Option<usize> {
    zone_known(piece).or_else(|| {
        let slot = crate::slots::slot_of(piece)?;
        ZONE_TABLE.iter().position(|z| z.2 == slot)
    })
}

/// A list without its state pieces.
pub fn without_state(pieces: &[(u32, u32)], is: impl Fn(u32) -> bool) -> Pieces {
    pieces.iter().filter(|p| !is(p.0)).copied().collect()
}

/// The list to make: its pieces without states, then the game's current ones (`live`), then a
/// scene's own (`scene`). Order matters: the last of a slot is the one shown.
pub fn with_live_state(lead: usize, pieces: &[(u32, u32)], live: &[(u32, u32)], scene: &[(u32, u32)], is: impl Fn(u32) -> bool) -> Pieces {
    let mut out = without_state(pieces, &is);
    out.extend(live.iter().filter(|p| is(p.0)));
    out.extend(scene.iter().filter(|p| is(p.0) && !the_games_own(lead, p.0) && !live.iter().any(|l| l.0 == p.0)));
    out
}

/// A scene's own state pieces, which stay on its outfit only.
pub fn scene_pieces(lead: usize, pieces: &[(u32, u32)], is: impl Fn(u32) -> bool) -> Pieces {
    pieces.iter().filter(|p| is(p.0) && !the_games_own(lead, p.0)).copied().collect()
}

/// Whether a look holds the game's current states.
pub fn holds_live(lead: usize, made: &[(u32, u32)], live: &[(u32, u32)], is: impl Fn(u32) -> bool) -> bool {
    live.iter().filter(|p| is(p.0)).all(|p| made.contains(p)) && made.iter().filter(|p| the_games_own(lead, p.0)).all(|p| live.contains(p))
}

/// A short signature of a list of states, for the looks' keys (0: none).
pub fn signature(live: &[(u32, u32)]) -> u64 {
    let mut v = live.to_vec();
    v.sort_unstable();
    v.iter().fold(if v.is_empty() { 0 } else { 0xcbf2_9ce4_8422_2325 }, |h, (p, w)| (h ^ (u64::from(*p) << 32 | u64::from(*w))).wrapping_mul(0x0100_0000_01b3))
}

/// A lead's current state pieces. Reads only, any thread. `None`: not readable now.
pub fn live(identity: u32, is: impl Fn(u32) -> bool) -> Option<Pieces> {
    // A scene's dirt left in a lead's person is no state of theirs: the mend gives it back as a level.
    let lead = LEADS.iter().position(|l| *l == identity).filter(|_| CALLS.load(Relaxed));
    Some(person(identity)?.into_iter().filter(|p| is(p.0) && !lead.is_some_and(|l| stray(l, p.0, &is))).collect())
}

/// The pieces of a lead's person as the game has it on record now. As `live`.
pub fn person(identity: u32) -> Option<Pieces> {
    let base = BASE.load(Relaxed);
    if base == 0 || !READS.load(Relaxed) {
        return None;
    }
    person_of(sheet_of(base + PEOPLE, identity)?, base + LISTS)
}

/// The pieces of a character's person outfit.
fn person_of(sheet: usize, lists: usize) -> Option<Pieces> {
    let (outfits, n) = (mem::u64(sheet + OUTFITS)? as usize, u16_at(sheet + OUTFITS_N)?);
    let entry = (0..n.min(128)).map(|i| outfits + i * 16).find(|e| mem::u32(*e) == Some(PERSON))?;
    list_of(lists, mem::u32(lists + 4)?, mem::u32(entry + 4)?)
}

fn u16_at(at: usize) -> Option<usize> {
    let mut b = [0; 2];
    mem::bytes(at, &mut b).then(|| u16::from_le_bytes(b) as usize)
}

/// A lead's record among the characters.
fn sheet_of(people: usize, identity: u32) -> Option<usize> {
    let (first, n) = (mem::u64(people)? as usize, u16_at(people + 8)?);
    let (mut lo, mut hi) = (0, n);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if mem::u32(first + mid * PERSON_EACH)? < identity {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    (lo < n && mem::u32(first + lo * PERSON_EACH) == Some(identity)).then_some(first + lo * PERSON_EACH)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Zone {
    hash: u32,
    level: i32,
    when: u32,
}

/// The dirt zones of a record.
fn zones_of(sheet: usize) -> Vec<(usize, Zone)> {
    let (Some(first), Some(n)) = (mem::u64(sheet + ZONES), u16_at(sheet + ZONES_N)) else { return Vec::new() };
    let mut b = vec![0u8; n.min(16) * ZONE_EACH];
    if !mem::bytes(first as usize, &mut b) {
        return Vec::new();
    }
    b.chunks_exact(ZONE_EACH)
        .enumerate()
        .map(|(i, z)| {
            let word = |at: usize| u32::from_le_bytes(z[at..at + 4].try_into().unwrap());
            (first as usize + i * ZONE_EACH, Zone { hash: word(0), level: word(4) as i32, when: word(8) })
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
struct Outfit {
    key: u32,
    handle: u32,
    pieces: Pieces,
}

/// The outfits of a record; those whose list was reused are left out.
fn outfits_of(sheet: usize, lists: usize) -> Vec<Outfit> {
    let mut out = Vec::new();
    let (Some(outfits), Some(n)) = (mem::u64(sheet + OUTFITS), u16_at(sheet + OUTFITS_N)) else { return out };
    let all = mem::u32(lists + 4).unwrap_or(0);
    for i in 0..n.min(128) {
        let entry = outfits as usize + i * 16;
        let (Some(key), Some(handle)) = (mem::u32(entry), mem::u32(entry + 4)) else { continue };
        let Some(pieces) = list_of(lists, all, handle) else { continue };
        out.push(Outfit { key, handle, pieces });
    }
    out
}

/// The pieces of a list, if the handle is still valid.
fn list_of(lists: usize, all: u32, handle: u32) -> Option<Pieces> {
    let index = handle & 0xffff;
    if index >= all {
        return None;
    }
    let list = lists + 8 + index as usize * 0x80;
    if u16_at(list + 0x78)? != (handle >> 16) as usize {
        return None;
    }
    let (count, pieces) = (mem::u32(list + 0x4c)?, mem::u64(list + 0x50)?);
    let mut b = vec![0u8; count.min(256) as usize * 8];
    if !mem::bytes(pieces as usize, &mut b) {
        return None;
    }
    Some(b.chunks_exact(8).map(|p| (u32::from_le_bytes(p[0..4].try_into().unwrap()), u32::from_le_bytes(p[4..8].try_into().unwrap()))).collect())
}

/// One step of a mend.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    Raise { zone: usize, to: i32 },
    Remove { key: u32, handle: u32, piece: u32, variant: u32 },
}

#[derive(Debug, Default, PartialEq)]
struct Plan {
    steps: Vec<Step>,
    /// What is out of place and left alone, and why.
    left: Vec<String>,
    /// Log lines, one per piece.
    said: Vec<String>,
}

/// What is out of place on a lead's record and the steps to mend it: each zone is raised first and
/// only then is the piece taken out. Make-up is only taken out, and so is the dirt of a look of `who` plays the lead.
fn plan(lead: usize, who: &str, zones: &[Zone], outfits: &[Outfit], is: impl Fn(u32) -> bool, zone_of: impl Fn(u32) -> Option<usize>) -> Plan {
    let mut out = Plan::default();
    let mut to: [Option<i32>; 4] = [None; 4];
    for o in outfits {
        for &(piece, variant) in &o.pieces {
            if !is(piece) {
                continue;
            }
            let ours = level_of(lead, piece);
            if o.key == PERSON && (ours.is_some() || MAKEUP_PIECES.contains(&piece)) || o.key != PERSON && came_with(lead, &o.pieces, piece) {
                continue;
            }
            let where_ = format!("{piece:08x}:{variant:08x} in {:08x}", o.key);
            if MAKEUP_PIECES.contains(&piece) {
                out.said.push(format!("{where_}: make-up out of {} person, taken out", ["her", "his"][lead]));
            } else if theirs(who, piece) {
                out.said.push(format!("{where_}: dirt of a look of {who}'s, taken out"));
            } else {
                let Some((zone, level)) = ours.or_else(|| zone_of(piece).map(|z| (z, NO_LEVEL))) else {
                    out.left.push(format!("{where_}: no zone known for it, left"));
                    continue;
                };
                let name = ZONE_TABLE[zone].1;
                out.said.push(format!(
                    "{where_}: {} {name} level {level}{}",
                    if ours.is_some() { ["Lucia's", "Jason's"][lead] } else { "dirt of no level, as" },
                    if o.key == PERSON { [", not hers, in her person", ", not his, in his person"][lead] } else { "" }
                ));
                to[zone] = Some(to[zone].map_or(level, |t| t.max(level)));
            }
            out.steps.push(Step::Remove { key: o.key, handle: o.handle, piece, variant });
        }
    }
    let raises: Vec<Step> = to
        .iter()
        .enumerate()
        .filter_map(|(zone, t)| {
            let t = (*t)?;
            let now = zones.iter().find(|z| z.hash == ZONE_TABLE[zone].0)?.level;
            (t > now).then_some(Step::Raise { zone, to: t })
        })
        .collect();
    out.steps.splice(..0, raises);
    out
}

/// The steps of a later look at the same load: what was given back once is only taken out.
fn not_given_twice(steps: Vec<Step>, given: &[u32], zone_of: impl Fn(u32) -> Option<usize>) -> Vec<Step> {
    let new: Vec<usize> = steps
        .iter()
        .filter_map(|s| if let Step::Remove { piece, .. } = s { (!given.contains(piece)).then(|| zone_of(*piece)).flatten() } else { None })
        .collect();
    steps.into_iter().filter(|s| !matches!(s, Step::Raise { zone, .. } if !new.contains(zone))).collect()
}

/// The mend of a load, one step per frame.
#[derive(Debug, Default)]
struct Mend {
    since: Option<Instant>,
    /// The save was mended already in this load: looked at again now and then.
    again: bool,
    /// The dirt given back in this load.
    given: Vec<u32>,
    planned: bool,
    /// The scene's dirt taken out by this mend.
    out: Vec<u32>,
    steps: VecDeque<Step>,
    tries: u8,
}

/// Wait before the save is read, once the player is there.
const MEND_AFTER: Duration = Duration::from_secs(10);
/// Wait between the later looks.
const MEND_AGAIN: Duration = Duration::from_secs(20);
/// Longest wait.
const MEND_MOST: Duration = Duration::from_secs(180);

/// The layout of a native's call.
#[repr(C)]
struct Call {
    args: *mut u64,
    answer: *mut u64,
    count: i32,
    rest: [u32; 13],
}

/// Calls a native. Game's script thread only, once `CALLS` is true.
pub(crate) unsafe fn native(base: usize, at: usize, args: &[u64]) -> u64 {
    let mut given = [0u64; 4];
    given[..args.len()].copy_from_slice(args);
    let mut answer = [0u64; 2];
    let mut call = Call { args: given.as_mut_ptr(), answer: answer.as_mut_ptr(), count: args.len() as i32, rest: [0; 13] };
    // SAFETY: the native's code was checked in `install`; the call has the shape it reads.
    let f: unsafe extern "win64" fn(*mut Call) = unsafe { std::mem::transmute(base + at) };
    unsafe { f(&mut call) };
    answer[0]
}


/// Every frame on the game's script thread: the mend of each lead someone else is picked for, one step a frame.
pub fn frame() {
    let base = BASE.load(Relaxed);
    if base == 0 || !CALLS.load(Relaxed) || crate::wears::player() < 0x1_0000 || crate::wears::busy() {
        return;
    }
    #[cfg(feature = "trial")]
    (0..crate::settings::LEADS).for_each(|lead| trial_now(base, lead));
    (0..crate::settings::LEADS).filter(|lead| crate::settings::changed(*lead)).for_each(|lead| mend(base, lead));
}

/// The highest level of a lead's zones, read on the mod's thread.
#[cfg(feature = "trial")]
pub fn trial_level(lead: usize) -> Option<i32> {
    let base = BASE.load(Relaxed);
    if base == 0 || !READS.load(Relaxed) {
        return None;
    }
    zones_of(sheet_of(base + PEOPLE, LEADS[lead])?).iter().map(|z| z.1.level).max()
}

/// The test buttons of dirt pressed for a lead (`trial`), on the game's script thread, once `CALLS` is true.
#[cfg(feature = "trial")]
fn trial_now(base: usize, lead: usize) {
    let (up, wash) = crate::trial::dirt_asked(lead);
    if up == 0 && !wash {
        return;
    }
    let who = u64::from(LEADS[lead]);
    let Some(sheet) = sheet_of(base + PEOPLE, LEADS[lead]).filter(|s| !zones_of(*s).is_empty()) else {
        say(format_args!("test: {}'s dirt zones are not there: nothing done", NAMES[lead]));
        return;
    };
    let levels = || zones_of(sheet).iter().map(|z| z.1.level.to_string()).collect::<Vec<_>>().join(" ");
    let before = levels();
    if wash {
        let same = |at: usize, code: &[u8]| {
            let mut b = vec![0u8; code.len()];
            mem::bytes(base + at, &mut b) && b == code
        };
        if !same(RESET, &RESET_CODE) || !same(RESET_STEP.0, &RESET_STEP.1) {
            say(format_args!("test: {} is NOT washed: the game's routine is not as this build has it", NAMES[lead]));
            return;
        }
        // SAFETY: on the game's script thread, with the native checked just now.
        unsafe { native(base, RESET, &[who]) };
    }
    for _ in 0..up.min(5) {
        if zones_of(sheet).iter().all(|z| z.1.level >= 5) {
            break;
        }
        // SAFETY: on the game's script thread, the native checked (`install`); no time to wait.
        unsafe { native(base, EVOLVE, &[who, 0, 0]) };
    }
    if up > 0 {
        for (at, z) in zones_of(sheet) {
            if let Some(float) = mem::u32(at + 0xc).map(f32::from_bits).filter(|f| (0.0..=1.0).contains(f)) {
                // SAFETY: as above, with the value the game itself keeps for the zone.
                unsafe { native(base, ZONE_LEVEL, &[who, u64::from(z.hash), u64::from(float.to_bits())]) };
            }
        }
    }
    say(format_args!("test: {}'s dirt from {before} to {}{}", NAMES[lead], levels(), if wash { ", washed by the game's _RESET_PERSCHAR_DIRT" } else { ", by the game's _EVOLVE_PERSCHAR_DIRT_LEVELS" }));
}

fn mend(base: usize, lead: usize) {
    let Ok(mut guard) = MEND[lead].try_lock() else { return };
    let Some(m) = guard.as_mut() else { return };
    let since = *m.since.get_or_insert_with(Instant::now);
    if !m.planned {
        if since.elapsed() < if m.again { MEND_AGAIN } else { MEND_AFTER } {
            return;
        }
        // A scene's own dirt is on them now: it is the scene's.
        if m.again && crate::wears::scene_dirt(lead) {
            m.since = None;
            return;
        }
        let sheet = sheet_of(base + PEOPLE, LEADS[lead]);
        let zones: Vec<Zone> = sheet.map(zones_of).unwrap_or_default().into_iter().map(|z| z.1).collect();
        let outfits = sheet.map(|s| outfits_of(s, base + LISTS)).unwrap_or_default();
        if zones.len() < 4 || !outfits.iter().any(|o| o.key == PERSON) {
            if m.again {
                m.since = None;
            } else if since.elapsed() >= MEND_MOST {
                say(format_args!("state: mend: {}'s sheet was not there to be read ({} zones, {} outfits): nothing mended this load", NAMES[lead], zones.len(), outfits.len()));
                *guard = None;
            }
            return;
        }
        let mut p = plan(lead, crate::settings::character(lead).id, &zones, &outfits, is_state, zone_of);
        if m.again {
            if p.steps.is_empty() {
                m.since = None;
                return;
            }
            p.steps = not_given_twice(p.steps, &m.given, zone_of);
            say(format_args!("state: mend: the game put dirt out of place on {} again", NAMES[lead]));
        }
        for line in p.said.iter().chain(&p.left) {
            say(format_args!("state: mend: {line}"));
        }
        if p.steps.is_empty() {
            say(format_args!("state: mend: nothing out of place in {}'s {} outfits", NAMES[lead], outfits.len()));
            *m = Mend { again: true, ..Mend::default() };
            return;
        }
        say(format_args!("state: mend: {} steps, given back to the game's own dirt before anything is taken out", p.steps.len()));
        m.planned = true;
        m.steps = p.steps.into();
        return;
    }
    let Some(step) = m.steps.front().cloned() else {
        say(format_args!("state: mend: done"));
        if let Ok(mut t) = TAKEN[lead].lock() {
            t.extend(m.out.iter().copied());
        }
        let given = std::mem::take(&mut m.given);
        *m = Mend { again: true, given, ..Mend::default() };
        return;
    };
    let done = match step {
        Step::Raise { zone, to } => raise(base, lead, zone, to),
        Step::Remove { key, handle, piece, variant } => remove(base, key, handle, piece, variant),
    };
    match done {
        Ok(true) => {
            if let Some(Step::Remove { piece, .. }) = m.steps.pop_front() {
                if stray(lead, piece, is_state) {
                    m.out.push(piece);
                    m.given.push(piece);
                }
            }
            m.tries = 0;
        }
        Ok(false) => {}
        Err(e) => {
            m.tries += 1;
            if m.tries >= 3 {
                say(format_args!("state: mend: {e}"));
                // A zone that could not be raised keeps its pieces, so no dirt is lost.
                if let Step::Raise { zone, .. } = step {
                    m.steps.retain(|s| !matches!(s, Step::Remove { piece, .. } if zone_of(*piece) == Some(zone)));
                    say(format_args!("state: mend: what is out of place in {} is left where it is", ZONE_TABLE[zone].1));
                }
                m.steps.pop_front();
                m.tries = 0;
            }
        }
    }
}

/// Raises one of a lead's zones by one level with the game's own native, leaving the others as
/// they are. `Ok(true)`: at the level asked for.
fn raise(base: usize, lead: usize, zone: usize, to: i32) -> Result<bool, String> {
    let (who, name) = (LEADS[lead], ZONE_TABLE[zone].1);
    let sheet = sheet_of(base + PEOPLE, who).ok_or(format!("{}'s sheet is not there", NAMES[lead]))?;
    let zones = zones_of(sheet);
    let (at, z) = *zones.iter().find(|z| z.1.hash == ZONE_TABLE[zone].0).ok_or(format!("the zone {name} is not on the sheet"))?;
    if z.level >= to || z.level >= 5 {
        return Ok(true);
    }
    // SAFETY: the clock's code was checked; on the game's script thread.
    let now = unsafe {
        let of: unsafe extern "win64" fn(u32) -> u32 = std::mem::transmute(base + NOW);
        of(who)
    };
    let longest = zones.iter().filter(|o| o.1.hash != z.hash && o.1.level < 5).map(|o| now.wrapping_sub(o.1.when)).max().unwrap_or(0);
    if longest >= 0xfff0_0000 {
        return Err(format!("{name} not raised: another zone's time is ahead of the clock ({now:#x})"));
    }
    let wait = longest + 0x8000;
    let back = now.wrapping_sub(longest + 0x1_0000);
    if !mem::write_u32(at + 8, back) {
        return Err(format!("{name} not raised: its time could not be written"));
    }
    // SAFETY: on the game's script thread, with the native checked.
    let raised = unsafe { native(base, EVOLVE, &[u64::from(who), u64::from(wait), 0]) } as u8 != 0;
    let after = zones_of(sheet);
    let level = |hash: u32| after.iter().find(|a| a.1.hash == hash).map(|a| a.1.level);
    let up = level(z.hash).unwrap_or(z.level);
    if up <= z.level {
        mem::write_u32(at + 8, z.when);
        return Err(format!("{name} not raised by the game (it said {raised}): left at {}", z.level));
    }
    let others: Vec<String> = zones
        .iter()
        .filter(|o| o.1.hash != z.hash && level(o.1.hash).is_some_and(|l| l != o.1.level))
        .map(|o| format!("{:08x} {} to {}", o.1.hash, o.1.level, level(o.1.hash).unwrap_or(0)))
        .collect();
    // Show it on the skin at once.
    if let Some(float) = mem::u32(at + 0xc).map(f32::from_bits).filter(|f| (0.0..=1.0).contains(f)) {
        // SAFETY: as above.
        unsafe { native(base, ZONE_LEVEL, &[u64::from(who), u64::from(z.hash), u64::from(float.to_bits())]) };
    }
    say(format_args!(
        "state: mend: {}'s {name} up from {} to {up} by the game's _EVOLVE_PERSCHAR_DIRT_LEVELS, its pieces put by the game{}",
        NAMES[lead],
        z.level,
        if others.is_empty() { String::new() } else { format!(" (ALSO changed: {})", others.join(", ")) }
    ));
    Ok(up >= to)
}

/// Takes a piece out of one of a lead's outfits with the game's routine, if it is still there.
fn remove(base: usize, key: u32, handle: u32, piece: u32, variant: u32) -> Result<bool, String> {
    let lists = base + LISTS;
    let all = mem::u32(lists + 4).unwrap_or(0);
    let Some(before) = list_of(lists, all, handle) else {
        say(format_args!("state: mend: {key:08x} is no longer there: {piece:08x} left to it"));
        return Ok(true);
    };
    if !before.iter().any(|p| p.0 == piece) {
        return Ok(true);
    }
    // SAFETY: the routine's start was checked; called on the game's script thread.
    let gone = unsafe {
        let of: unsafe extern "win64" fn(u32, u32) -> u8 = std::mem::transmute(base + REMOVE);
        of(piece, handle)
    };
    let after = list_of(lists, all, handle).unwrap_or_default();
    if after.iter().any(|p| p.0 == piece) {
        return Err(format!("{piece:08x} could not be taken out of {key:08x} (the game said {gone})"));
    }
    say(format_args!("state: mend: {piece:08x}:{variant:08x} taken out of {key:08x} ({} pieces now, {} before)", after.len(), before.len()));
    Ok(true)
}

/// The `state:` log line.
fn line(lead: usize, zones: &[Zone], makeup: u32, outfits: &[Outfit]) -> String {
    let levels: Vec<String> = ZONE_TABLE.iter().map(|t| format!("{} {}", t.1, zones.iter().find(|z| z.hash == t.0).map_or("?".to_string(), |z| z.level.to_string()))).collect();
    let how = if makeup == 0 || makeup == MAKEUP_CLEAN {
        "clean"
    } else if MAKEUP_RUN.contains(&makeup) {
        "run"
    } else {
        "?"
    };
    let p = plan(lead, crate::settings::character(lead).id, zones, outfits, known_state, zone_known);
    let out: Vec<String> = p.steps.iter().filter_map(|s| if let Step::Remove { key, piece, .. } = s { Some(format!("{piece:08x} in {key:08x}")) } else { None }).collect();
    format!(
        "state: {}'s dirt {}; make-up {how}; out of place: {}",
        NAMES[lead],
        levels.join(", "),
        if out.is_empty() { "none".to_string() } else { format!("{} ({})", out.len(), out.iter().take(8).cloned().collect::<Vec<_>>().join(", ")) }
    )
}

/// Once a second on the mod's thread: logs the states of each lead someone else is picked for when they
/// change. Reads only.
pub fn poll() {
    let base = BASE.load(Relaxed);
    if base == 0 || !READS.load(Relaxed) {
        return;
    }
    (0..crate::settings::LEADS).filter(|lead| crate::settings::changed(*lead)).for_each(|lead| tell(base, lead));
}

fn tell(base: usize, lead: usize) {
    let Some(sheet) = sheet_of(base + PEOPLE, LEADS[lead]) else { return };
    let zones: Vec<Zone> = zones_of(sheet).into_iter().map(|z| z.1).collect();
    if zones.is_empty() {
        return;
    }
    let now = line(lead, &zones, mem::u32(sheet + MAKEUP).unwrap_or(0), &outfits_of(sheet, base + LISTS));
    let Ok(mut said) = SAID[lead].lock() else { return };
    if said.as_deref() != Some(now.as_str()) {
        crate::log(&now);
        *said = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_pieces() {
        let mut sorted = DIRT_PIECES;
        sorted.sort_unstable();
        assert_eq!(sorted, DIRT_PIECES);
        for (z, (_, _, _, pieces)) in ZONE_TABLE.iter().enumerate() {
            for (lead, l, p) in pieces.iter().enumerate().flat_map(|(lead, all)| all.iter().enumerate().map(move |(l, p)| (lead, l, p))) {
                assert!(known_state(*p) && the_games_own(lead, *p) && !the_games_own(1 - lead, *p), "{p:08x}");
                assert_eq!(level_of(lead, *p), Some((z, l as i32)));
                assert_eq!(zone_known(*p), Some(z), "{p:08x}");
            }
        }
        assert_eq!(zone_known(0xb0b0_c1e7), Some(1));
        assert_eq!(zone_known(0xfcc0_71c8), Some(2));
        assert!(!the_games_own(0, 0xb0b0_c1e7) && !the_games_own(1, 0xb0b0_c1e7) && known_state(0xb0b0_c1e7));
        assert!(known_state(0x21bb_b052) && the_games_own(0, 0x21bb_b052) && zone_known(0x21bb_b052).is_none());
        assert!(!known_state(0x44e2_1c90));
        assert_eq!([0, 1].map(|lead| DIRT_PIECES.iter().filter(|p| level_of(lead, **p).is_some()).count()), [24, 24]);
    }

    const RUN: u32 = 0xa84f_7441;

    /// The game's current states go last; old ones are left out; a scene's own stays.
    #[test]
    fn the_live_state_goes_last() {
        let live = vec![(0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN)];
        let old = vec![(0x1111_0001, 1), (0xc043_efd4, MAKEUP_CLEAN), (0x2222_0002, 2), (0x21bb_b052, MAKEUP_CLEAN)];
        let all = with_live_state(0, &old, &live, &[], known_state);
        assert_eq!(all, [(0x1111_0001, 1), (0x2222_0002, 2), (0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN)]);
        // A scene's own dirt stays on its outfit.
        let scene_outfit = vec![(0x3333_0003, 3), (0xb0b0_c1e7, MAKEUP_CLEAN), (0xfcc0_71c8, MAKEUP_CLEAN), (0x6ba7_5238, MAKEUP_CLEAN)];
        let scene = scene_pieces(0, &scene_outfit, known_state);
        assert_eq!(scene, [(0xb0b0_c1e7, MAKEUP_CLEAN), (0xfcc0_71c8, MAKEUP_CLEAN)]);
        let all = with_live_state(0, &scene_outfit, &live, &scene, known_state);
        assert_eq!(all, [(0x3333_0003, 3), (0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN), (0xb0b0_c1e7, MAKEUP_CLEAN), (0xfcc0_71c8, MAKEUP_CLEAN)]);
        // No live states: no dirt at all.
        assert_eq!(with_live_state(0, &scene_outfit, &[], &[], known_state), [(0x3333_0003, 3)]);
        // A look holds the live state, or not.
        assert!(holds_live(0, &all, &live, known_state));
        assert!(!holds_live(0, &all, &[(0xb4b6_6455, MAKEUP_CLEAN)], known_state));
        assert!(!holds_live(0, &[(0x3333_0003, 3)], &live, known_state));
        assert!(holds_live(0, &[(0x3333_0003, 3), (0xb0b0_c1e7, 0)], &[], known_state));
        // The signature depends on content, not order.
        assert_eq!(signature(&[]), 0);
        assert_eq!(signature(&live), signature(&[live[1], live[0]]));
        assert_ne!(signature(&live), signature(&[(0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, MAKEUP_CLEAN)]));
    }

    fn zones(levels: [i32; 4]) -> Vec<Zone> {
        ZONE_TABLE.iter().zip(levels).map(|(z, l)| Zone { hash: z.0, level: l, when: 100 }).collect()
    }

    /// The mend: zones are raised only where below, then the pieces are taken out.
    #[test]
    fn a_mend_with_the_generic_level() {
        let outfits = vec![
            Outfit { key: 0xa9b3_5519, handle: 0x0001_0005, pieces: vec![(0x1234_5678, 1), (0xb0b0_c1e7, MAKEUP_CLEAN)] },
            Outfit { key: PERSON, handle: 0x0002_0007, pieces: vec![(0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN), (0xfcc0_71c8, MAKEUP_CLEAN)] },
            Outfit { key: 0xa714_bf1a, handle: 0x0003_0009, pieces: vec![(0x0255_ebd6, MAKEUP_CLEAN), (0x2b13_d4be, RUN), (0x9920_ad2a, MAKEUP_CLEAN)] },
            Outfit { key: 0x5555_5555, handle: 0x0004_000b, pieces: vec![(0x7777_7777, 7)] },
        ];
        let p = plan(0, "mandy", &zones([2, 4, 2, -1]), &outfits, known_state, zone_known);
        assert_eq!(
            p.steps,
            [
                Step::Raise { zone: 2, to: 5 },
                Step::Remove { key: 0xa9b3_5519, handle: 0x0001_0005, piece: 0xb0b0_c1e7, variant: MAKEUP_CLEAN },
                Step::Remove { key: PERSON, handle: 0x0002_0007, piece: 0xfcc0_71c8, variant: MAKEUP_CLEAN },
                Step::Remove { key: 0xa714_bf1a, handle: 0x0003_0009, piece: 0x0255_ebd6, variant: MAKEUP_CLEAN },
                Step::Remove { key: 0xa714_bf1a, handle: 0x0003_0009, piece: 0x2b13_d4be, variant: RUN },
                Step::Remove { key: 0xa714_bf1a, handle: 0x0003_0009, piece: 0x9920_ad2a, variant: MAKEUP_CLEAN },
            ]
        );
        assert!(p.said.contains(&"b0b0c1e7:44e21c90 in a9b35519: dirt of no level, as body level 3".to_string()));
        assert!(p.said.contains(&"fcc071c8:44e21c90 in 3db5f65a: dirt of no level, as head level 3, not hers, in her person".to_string()));
        assert!(p.said.contains(&"2b13d4be:a84f7441 in a714bf1a: make-up out of her person, taken out".to_string()));
        // Washed zones count as below.
        let one = vec![Outfit { key: 0xa9b3_5519, handle: 1, pieces: vec![(0xb0b0_c1e7, MAKEUP_CLEAN)] }];
        assert_eq!(plan(0, "mandy", &zones([0, -1, 0, 0]), &one, known_state, zone_known).steps[0], Step::Raise { zone: 1, to: NO_LEVEL });
        // A piece of unknown zone is never taken out.
        let odd = vec![Outfit { key: 0xa9b3_5519, handle: 1, pieces: vec![(0x0bad_0001, 0)] }];
        let p = plan(0, "mandy", &zones([0; 4]), &odd, |p| p == 0x0bad_0001, |_| None);
        assert!(p.steps.is_empty() && p.left.len() == 1);
        // A clean save: nothing.
        let clean = vec![Outfit { key: PERSON, handle: 1, pieces: vec![(0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, MAKEUP_CLEAN)] }];
        assert_eq!(plan(0, "mandy", &zones([2, 0, 0, 0]), &clean, known_state, zone_known), Plan::default());
    }

    /// The dirt of a character's own looks is no dirt of the lead's: taken out with no zone raised, and not put on the lead's
    /// own body. For anyone else the same pieces are as before.
    #[test]
    fn the_dirt_of_their_looks() {
        for (who, dirt) in THEIR_DIRT {
            let c = crate::roster::offered().find(|c| c.0 == who).unwrap();
            let lead = usize::from(c.3 == b'm');
            assert!(!dirt.is_empty() && dirt.is_sorted() && dirt.iter().all(|p| known_state(*p)), "{who}");
            let worn: Pieces = [0x1234_5678].iter().chain(dirt).map(|p| (*p, MAKEUP_CLEAN)).collect();
            let foreign = dirt.iter().filter(|p| !the_games_own(lead, **p)).count();
            for key in [PERSON, 0xa9b3_5519] {
                let save = [Outfit { key, handle: 1, pieces: worn.clone() }];
                let p = plan(lead, who, &zones([0; 4]), &save, known_state, zone_known);
                assert_eq!(p.steps.len(), if key == PERSON { foreign } else { dirt.len() }, "{who}");
                assert!(p.left.is_empty() && p.steps.iter().all(|s| matches!(s, Step::Remove { .. })), "{who}");
                let another = plan(lead, "mandy", &zones([0; 4]), &save, known_state, zone_known);
                assert_eq!(another.steps.iter().any(|s| matches!(s, Step::Raise { .. })), key != PERSON || foreign != 0, "{who}");
            }
            // The way back: the lead's own dirt of now stays, theirs goes.
            let level = (ZONE_TABLE[0].3[lead][2], MAKEUP_CLEAN);
            let live = but_theirs(lead, Some(who), &[&worn[1..], &[level]].concat());
            assert_eq!(live.len(), 1 + dirt.len() - foreign, "{who}");
            let asked = but_theirs(lead, Some(who), &worn);
            let back = with_live_state(lead, &worn, &live, &scene_pieces(lead, &asked, known_state), known_state);
            assert!(back.contains(&level) && back.iter().all(|p| !known_state(p.0) || the_games_own(lead, p.0)), "{who}");
            assert_eq!((but_theirs(lead, None, &worn), but_theirs(lead, Some("mandy"), &worn)), (worn.clone(), worn.clone()));
        }
    }

    /// The dirt an outfit of Jason's has in the game's own catalogue stays on it; the same pieces are taken out of any other.
    #[test]
    fn the_dirt_jasons_outfits_come_with() {
        for (dirt, rest) in JASONS_DIRTY {
            assert!(rest.len() >= 30 && rest.is_sorted() && dirt.iter().all(|p| known_state(*p)) && !rest.iter().any(|p| known_state(*p)));
            let of = |key: u32, pieces: Vec<u32>| [Outfit { key, handle: 1, pieces: pieces.into_iter().map(|p| (p, MAKEUP_CLEAN)).collect() }];
            let removed = |lead: usize, outfits: &[Outfit]| {
                let p = plan(lead, "mandy", &zones([5; 4]), outfits, known_state, zone_known);
                p.steps.iter().filter_map(|s| if let Step::Remove { piece, .. } = s { Some(*piece) } else { None }).collect::<Vec<_>>()
            };
            // With his exercise in it, and another's dirt, which goes.
            let whole = of(0xa9b3_5519, [rest, &[0x8595_c4c1, 0x5fd3_31b9, 0x9707_e264], dirt].concat());
            assert_eq!(removed(1, &whole), [0x5fd3_31b9, 0x9707_e264]);
            assert_eq!(removed(0, &whole).len(), 2 + dirt.len());
            // On someone else's body, or in his person: as any other.
            assert_eq!(removed(1, &of(0xa9b3_5519, [&rest[1..], dirt].concat())), dirt);
            assert_eq!(removed(1, &of(PERSON, [rest, dirt].concat())), dirt.iter().copied().filter(|p| level_of(1, *p).is_none()).collect::<Vec<_>>());
        }
    }

    /// A later look at the same load takes out what came back without raising its zone again.
    #[test]
    fn dirt_is_given_back_once() {
        let out = |piece| Step::Remove { key: PERSON, handle: 1, piece, variant: MAKEUP_CLEAN };
        let steps = vec![Step::Raise { zone: 1, to: 3 }, Step::Raise { zone: 2, to: 3 }, out(0xb0b0_c1e7), out(0xfcc0_71c8)];
        assert_eq!(not_given_twice(steps.clone(), &[], zone_known), steps);
        assert_eq!(not_given_twice(steps.clone(), &[0xb0b0_c1e7], zone_known), [steps[1].clone(), steps[2].clone(), steps[3].clone()]);
        assert_eq!(not_given_twice(steps.clone(), &[0xb0b0_c1e7, 0xfcc0_71c8], zone_known), steps[2..]);
        // Each lead's own levels are no stray dirt; the other's are.
        for lead in 0..2 {
            assert!(stray(lead, 0xb0b0_c1e7, known_state) && !stray(lead, 0x21bb_b052, known_state) && !stray(lead, 0x1234_5678, known_state));
            assert_eq!(stray(lead, 0xb4b6_6455, known_state), lead == 1);
            assert_eq!(stray(lead, 0x5fd3_31b9, known_state), lead == 0);
        }
    }

    /// The `state:` line.
    #[test]
    fn the_state_line() {
        let outfits = vec![Outfit { key: 0xa9b3_5519, handle: 1, pieces: vec![(0xb0b0_c1e7, MAKEUP_CLEAN)] }, Outfit { key: PERSON, handle: 2, pieces: vec![(0xb4b6_6455, 0)] }];
        assert_eq!(line(0, &zones([2, 2, 2, -1]), RUN, &outfits), "state: Lucia's dirt legs 2, body 2, head 2, fourth -1; make-up run; out of place: 1 (b0b0c1e7 in a9b35519)");
        assert_eq!(line(0, &zones([0; 4]), 0, &outfits[1..]), "state: Lucia's dirt legs 0, body 0, head 0, fourth 0; make-up clean; out of place: none");
    }

    /// Records and lists are read correctly (from the test's own memory).
    #[test]
    fn the_sheets_are_read() {
        let ids = [0x0100_0000u32, 0x072b_3ff4, 0x5000_0000, LEADS[0], 0xf000_0000];
        let mut sheets = vec![0u8; ids.len() * PERSON_EACH];
        for (i, id) in ids.iter().enumerate() {
            sheets[i * PERSON_EACH..][..4].copy_from_slice(&id.to_le_bytes());
        }
        let lucia = 3 * PERSON_EACH;
        let pairs: Vec<u8> = [(0x1111_1111u32, 1u32), (0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN)].iter().flat_map(|(p, v)| [p.to_le_bytes(), v.to_le_bytes()].concat()).collect();
        let mut lists = vec![0u8; 8 + 4 * 0x80];
        lists[4..8].copy_from_slice(&4u32.to_le_bytes());
        let list = 8 + 2 * 0x80;
        lists[list + 0x4c..][..4].copy_from_slice(&3u32.to_le_bytes());
        lists[list + 0x50..][..8].copy_from_slice(&(pairs.as_ptr() as u64).to_le_bytes());
        lists[list + 0x78..][..2].copy_from_slice(&7u16.to_le_bytes());
        let outfits: Vec<u8> = [[0xa9b3_5519u32, 0x0001_0001, 0, 0], [PERSON, 0x0007_0002, 0, 0]].iter().flatten().flat_map(|w| w.to_le_bytes()).collect();
        let sheets_at = sheets.as_ptr() as usize;
        sheets[lucia + OUTFITS..][..8].copy_from_slice(&(outfits.as_ptr() as u64).to_le_bytes());
        sheets[lucia + OUTFITS_N..][..2].copy_from_slice(&2u16.to_le_bytes());
        let mut people = [0u8; 16];
        people[..8].copy_from_slice(&(sheets_at as u64).to_le_bytes());
        people[8..10].copy_from_slice(&(ids.len() as u16).to_le_bytes());
        let people_at = people.as_ptr() as usize;
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(sheet_of(people_at, *id), Some(sheets_at + i * PERSON_EACH), "{id:08x}");
        }
        assert_eq!(sheet_of(people_at, 0x0200_0000), None);
        assert_eq!(sheet_of(people_at, 0xffff_ffff), None);
        let lists_at = lists.as_ptr() as usize;
        let person = person_of(sheets_at + lucia, lists_at).unwrap();
        assert_eq!(person, [(0x1111_1111, 1), (0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN)]);
        assert_eq!(person.into_iter().filter(|p| known_state(p.0)).collect::<Vec<_>>(), [(0xb4b6_6455, MAKEUP_CLEAN), (0x21bb_b052, RUN)]);
        // A reused list is left out.
        let all = outfits_of(sheets_at + lucia, lists_at);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].key, PERSON);
        lists[list + 0x78..][..2].copy_from_slice(&8u16.to_le_bytes());
        assert_eq!(person_of(sheets_at + lucia, lists_at), None);
        drop((sheets, lists, outfits, pairs, people));
    }

    /// What the test build's wash calls, in the game's file. `GAME_EXE=... cargo test --features trial`.
    #[cfg(feature = "trial")]
    #[test]
    fn the_wash_is_as_read() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        let code = |at: usize, n: usize| &exe[at - 0x1000 + 0x400..][..n];
        assert_eq!(code(RESET, RESET_CODE.len()), RESET_CODE);
        assert_eq!(code(RESET_STEP.0, 7), RESET_STEP.1);
    }

    /// The call's layout.
    #[test]
    fn the_calls_shape() {
        assert_eq!(std::mem::offset_of!(Call, args), 0);
        assert_eq!(std::mem::offset_of!(Call, answer), 8);
        assert_eq!(std::mem::offset_of!(Call, count), 0x10);
    }
}
