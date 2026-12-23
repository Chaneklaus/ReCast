//! Written by tools/gen-looks.py from the game's own looks of each character and Lucia's salon (1.0.2.1).
//! Do not edit by hand.
//!
//! 84 women. Besides the default: 60 hairstyles of 35 of them and 108 make-ups of
//! 37, 9 of them none at all; 0 hairstyles and 1 make-ups are left out.

use crate::looks::{Hair, Looks, Makeup};
use crate::style::Part;

/// The hairstyles that stand for one of somebody's own. Sorted.
#[rustfmt::skip]
pub static STANDS: [u32; 37] = [
    0x0497_8c49, 0x0532_d9d4, 0x090c_cd62, 0x0a04_cd26, 0x0c51_7518, 0x1435_edb4, 0x1a13_788b, 0x1b4d_bfc8, 0x36da_eace, 0x59a0_5b59,
    0x59a5_8b7f, 0x75e3_010b, 0x79c7_07cf, 0x8092_d98e, 0x877b_a630, 0x89a8_d826, 0x9121_fb18, 0x935c_3e48, 0xae35_55cf, 0xb213_371a,
    0xb82f_e78d, 0xb85b_7b98, 0xbd5d_e29f, 0xbf6f_f707, 0xcc19_8669, 0xcfae_f1ba, 0xd037_834b, 0xdeea_2f5c, 0xe2fd_c745, 0xe5b0_81a3,
    0xe8cb_50f5, 0xeac5_4d48, 0xf1cc_5e21, 0xf2dd_4d8d, 0xf95f_2035, 0xfa00_b62e, 0xfe4a_da00,
];

/// The hairstyles of Lucia's menus, the mirror's and the salon's. Sorted.
#[rustfmt::skip]
pub static SALON_HAIR: [u32; 74] = [
    0x0099_fbbc, 0x0497_8c49, 0x0532_d9d4, 0x07f3_877b, 0x090c_cd62, 0x0a04_cd26, 0x0c51_7518, 0x1435_edb4, 0x1a13_788b, 0x1b4d_bfc8,
    0x1d01_3211, 0x2f59_d6c2, 0x32e4_d122, 0x36da_eace, 0x419f_fb4e, 0x4c94_0760, 0x5063_c02a, 0x57dc_a7c7, 0x59a0_5b59, 0x59a5_8b7f,
    0x61ad_ddbe, 0x655e_f880, 0x69d7_cbbd, 0x75e3_010b, 0x78a9_6960, 0x79c7_07cf, 0x8092_d98e, 0x877b_a630, 0x89a8_d826, 0x8bfe_8fc2,
    0x8f1e_a0da, 0x8fa0_94ef, 0x9121_fb18, 0x9321_322f, 0x935c_3e48, 0x96aa_2f0d, 0x9908_17b3, 0x9ab9_45d0, 0xa6be_b8f3, 0xacbf_2958,
    0xae35_55cf, 0xb213_371a, 0xb82f_e78d, 0xb85b_7b98, 0xbd0e_e48c, 0xbd5d_e29f, 0xbf6f_f707, 0xbf9d_1d54, 0xc0c1_78e0, 0xc803_c0b1,
    0xcad7_df59, 0xcc19_8669, 0xcdb1_18a2, 0xcfae_f1ba, 0xd037_834b, 0xd3ec_9fe9, 0xd5ce_1398, 0xdb36_e947, 0xdeea_2f5c, 0xe177_ac06,
    0xe279_6878, 0xe2fd_c745, 0xe5b0_81a3, 0xe8cb_50f5, 0xeac5_4d48, 0xf1cc_5e21, 0xf2dd_4d8d, 0xf37f_3a4b, 0xf627_ee5c, 0xfa00_b62e,
    0xfbe0_74e4, 0xfc0b_f729, 0xfdc4_22d2, 0xfe4a_da00,
];

/// The style pieces that outfits of Lucia's own hold, and those that the game sells. Sorted.
#[rustfmt::skip]
pub static LUCIAS_TOO: [u32; 194] = [
    0x0043_6a15, 0x0114_26ff, 0x01a4_d742, 0x0255_3cfc, 0x02b8_4ee7, 0x0505_8722, 0x050c_999f, 0x0625_b177, 0x063e_4c97, 0x07ba_c6e5,
    0x07f7_4897, 0x0808_fda8, 0x09b3_8f1f, 0x0bba_4e83, 0x0c27_3862, 0x0c88_e1b8, 0x0ee5_4b75, 0x1032_ee67, 0x1219_10cd, 0x135e_a001,
    0x151a_2141, 0x1589_d1b8, 0x15a1_6cb0, 0x1740_1627, 0x180f_5310, 0x187f_7119, 0x18a8_5cc1, 0x18c4_12d7, 0x1b4a_8b04, 0x1ca3_d813,
    0x1f1a_8745, 0x1fb2_996c, 0x20ea_ffa6, 0x2181_86e5, 0x21bb_b052, 0x268d_b9ea, 0x2809_b9f3, 0x28ad_fccc, 0x290d_a382, 0x291d_a2db,
    0x2a47_de63, 0x2b13_d4be, 0x2e50_b2e8, 0x2fce_d12b, 0x30d9_e40e, 0x3227_0447, 0x334b_a74a, 0x3497_8b80, 0x369e_64ee, 0x3afb_6f3a,
    0x3cbf_dcfc, 0x3f07_60e8, 0x4183_c2dd, 0x42a9_a6b5, 0x458f_aec5, 0x45cb_d48b, 0x4a06_4c7a, 0x4a07_27dc, 0x4ab7_f9f2, 0x4ad2_ff9b,
    0x4ad5_82bc, 0x4b38_b7d1, 0x4d84_22af, 0x4e47_6405, 0x4ee3_a763, 0x50c9_2797, 0x5146_e147, 0x51e2_a7c5, 0x5305_781b, 0x5549_e0bc,
    0x55e6_1e4b, 0x5639_3bba, 0x577b_b608, 0x5a8e_7e54, 0x6680_f06e, 0x669a_a7fe, 0x687b_2021, 0x6e3c_12fe, 0x6fc9_c623, 0x746e_a53d,
    0x776b_20b8, 0x7934_99e8, 0x79c7_1a69, 0x7a65_047d, 0x7b30_aa2f, 0x7fb4_51c2, 0x83c8_a1b9, 0x8431_df99, 0x8833_040c, 0x8a72_e57a,
    0x8ae7_8abf, 0x8cb2_9668, 0x8d50_e3b0, 0x91dc_a003, 0x930e_edf0, 0x935c_3e48, 0x9429_1e7c, 0x979f_39ea, 0x9880_cfa1, 0x998e_97a4,
    0x9a85_c238, 0x9bd7_726a, 0x9c83_7923, 0x9ee3_58b2, 0xa187_dec1, 0xa1d9_59d6, 0xa211_f099, 0xa250_ba49, 0xa2aa_60b9, 0xa2ab_3f17,
    0xa366_545e, 0xa3ca_1a98, 0xa544_de32, 0xa5b4_2fb1, 0xa882_71bb, 0xa8df_d85d, 0xa8f6_4e35, 0xa91a_1d63, 0xac65_829e, 0xadab_7142,
    0xade2_84b5, 0xafa8_b4c2, 0xafbc_682d, 0xb0b3_d8e9, 0xb222_cd75, 0xb289_99cf, 0xb7ec_f59a, 0xb82f_e78d, 0xb8ac_9d96, 0xb8ae_c07a,
    0xb95d_98cb, 0xb969_1420, 0xb9c6_708f, 0xba1b_7378, 0xbb0a_7fd4, 0xbb93_5f49, 0xc179_5585, 0xc1b0_5a8b, 0xc2fc_ad77, 0xc370_5dc9,
    0xc58b_fce1, 0xc681_0323, 0xc6e0_b933, 0xc74b_d792, 0xc7b7_6657, 0xc875_0a2f, 0xc9a9_a5c6, 0xca00_e972, 0xcd31_8bac, 0xcd41_be34,
    0xcd4e_c2e1, 0xcd89_167a, 0xcd97_c2ad, 0xcedb_ecc2, 0xcfae_f1ba, 0xcfcc_675d, 0xd0d7_b628, 0xd0f6_9da2, 0xd13b_8187, 0xd154_e44a,
    0xd207_8489, 0xd2f0_c8dc, 0xd3f8_3be7, 0xd879_86e8, 0xda4d_2c04, 0xdc1f_c815, 0xdc8c_5595, 0xdd9c_f41b, 0xde1a_a885, 0xdf80_14a3,
    0xdf9b_2872, 0xe148_be6f, 0xe273_557a, 0xe33e_98d9, 0xe985_3333, 0xe9e1_bbcd, 0xebe7_c1e6, 0xed03_0e9a, 0xef25_2e09, 0xf0ab_a826,
    0xf113_08d5, 0xf30a_9768, 0xf40e_f51f, 0xf4e5_3c26, 0xf52b_0314, 0xf554_eaf0, 0xf5a5_bef7, 0xf7d5_f3de, 0xf7ed_5f35, 0xfcb2_2a2f,
    0xfd68_785c, 0xfea1_9074, 0xff5d_50b5, 0xffcb_d49f,
];

/// The style pieces of Lucia's own outfits, each combination there is of them once.
#[rustfmt::skip]
pub static STORY: &[&[(u32, Part)]] = &[
    &[(0x02b8_4ee7, Part::Hair), (0x063e_4c97, Part::Eyeshadow), (0x135e_a001, Part::Eyeliner), (0x6fc9_c623, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x7fb4_51c2, Part::Blush), (0xafa8_b4c2, Part::HairColor), (0xc6e0_b933, Part::Lipstick), (0xed03_0e9a, Part::Brows)],
    &[(0x02b8_4ee7, Part::Hair), (0x187f_7119, Part::Eyeshadow), (0x18a8_5cc1, Part::Lipstick), (0x6fc9_c623, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc875_0a2f, Part::Eyeliner), (0xed03_0e9a, Part::Brows), (0xf4e5_3c26, Part::Blush)],
    &[(0x02b8_4ee7, Part::Hair), (0x28ad_fccc, Part::Lipstick), (0x3afb_6f3a, Part::Eyeliner), (0x6fc9_c623, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x9c83_7923, Part::Eyeshadow), (0xafa8_b4c2, Part::HairColor), (0xe33e_98d9, Part::Blush), (0xed03_0e9a, Part::Brows)],
    &[(0x02b8_4ee7, Part::Hair), (0x290d_a382, Part::Blush), (0x6fc9_c623, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x930e_edf0, Part::Lipstick), (0xafa8_b4c2, Part::HairColor), (0xc681_0323, Part::Eyeliner), (0xed03_0e9a, Part::Brows), (0xf30a_9768, Part::Eyeshadow)],
    &[(0x02b8_4ee7, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x02b8_4ee7, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor)],
    &[(0x050c_999f, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x07ba_c6e5, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor)],
    &[(0x07ba_c6e5, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor), (0xdd9c_f41b, Part::Makeup)],
    &[(0x09b3_8f1f, Part::Eyeshadow), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc179_5585, Part::Hair), (0xcd4e_c2e1, Part::Lipstick)],
    &[(0x09b3_8f1f, Part::Eyeshadow), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair), (0xe273_557a, Part::Lipstick)],
    &[(0x15a1_6cb0, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x15a1_6cb0, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor)],
    &[(0x1b4a_8b04, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor)],
    &[(0x1f1a_8745, Part::Makeup), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair)],
    &[(0x1fb2_996c, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x3497_8b80, Part::HairColor), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x1fb2_996c, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x20ea_ffa6, Part::Brows), (0xb969_1420, Part::HairColor), (0xd3f8_3be7, Part::Hair), (0xdc8c_5595, Part::Lashes)],
    &[(0x291d_a2db, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x291d_a2db, Part::Hair), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor)],
    &[(0x2a47_de63, Part::HairColor), (0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafbc_682d, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x334b_a74a, Part::Hair), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x334b_a74a, Part::Hair), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x45cb_d48b, Part::Hair), (0x4ad5_82bc, Part::HairColor), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa91a_1d63, Part::Makeup)],
    &[(0x2e50_b2e8, Part::Brows), (0x4ad2_ff9b, Part::Blush), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb222_cd75, Part::Lipstick), (0xdf80_14a3, Part::Hair), (0xe9e1_bbcd, Part::Eyeliner)],
    &[(0x2e50_b2e8, Part::Brows), (0x4b38_b7d1, Part::HairColor), (0x5305_781b, Part::Lashes), (0x669a_a7fe, Part::Makeup), (0x6e3c_12fe, Part::Hair), (0x776b_20b8, Part::BrowsColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x4b38_b7d1, Part::HairColor), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xc1b0_5a8b, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x4d84_22af, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0xa8f6_4e35, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x6680_f06e, Part::Hair), (0x776b_20b8, Part::BrowsColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x6680_f06e, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x7934_99e8, Part::Makeup), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x79c7_1a69, Part::Hair), (0xafa8_b4c2, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x79c7_1a69, Part::Hair), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x83c8_a1b9, Part::Makeup), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x8833_040c, Part::Hair), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x8a72_e57a, Part::HairColor), (0x979f_39ea, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x8cb2_9668, Part::Makeup), (0xa187_dec1, Part::Hair), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x8d50_e3b0, Part::Makeup), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x935c_3e48, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x979f_39ea, Part::Hair), (0xafa8_b4c2, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x979f_39ea, Part::Hair), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x998e_97a4, Part::Eyeliner), (0xb82f_e78d, Part::Hair), (0xebe7_c1e6, Part::Lipstick), (0xf7ed_5f35, Part::Blush)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x9bd7_726a, Part::Hair), (0xafa8_b4c2, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x9bd7_726a, Part::Hair), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x9bd7_726a, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x9ee3_58b2, Part::Hair), (0xafa8_b4c2, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa187_dec1, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa187_dec1, Part::Hair), (0xa91a_1d63, Part::Makeup), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa187_dec1, Part::Hair), (0xb969_1420, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa187_dec1, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa1d9_59d6, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa1d9_59d6, Part::Hair), (0xafa8_b4c2, Part::HairColor)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa2ab_3f17, Part::Makeup), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa3ca_1a98, Part::Blush), (0xade2_84b5, Part::Lipstick), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair), (0xd0f6_9da2, Part::Eyeshadow), (0xd2f0_c8dc, Part::Eyeliner)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa8f6_4e35, Part::HairColor), (0xf7d5_f3de, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xa8f6_4e35, Part::HairColor), (0xffcb_d49f, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xafbc_682d, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xb289_99cf, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xb9c6_708f, Part::Makeup), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc2fc_ad77, Part::Makeup), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc370_5dc9, Part::Hair), (0xcd97_c2ad, Part::Makeup)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc7b7_6657, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xc9a9_a5c6, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xf7d5_f3de, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xffcb_d49f, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb82f_e78d, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor), (0xc1b0_5a8b, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor), (0xd3f8_3be7, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xb969_1420, Part::HairColor), (0xf7d5_f3de, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xc370_5dc9, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x5305_781b, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0xcfae_f1ba, Part::Hair)],
    &[(0x2e50_b2e8, Part::Brows), (0x776b_20b8, Part::BrowsColor), (0xa91a_1d63, Part::Makeup), (0xb8ac_9d96, Part::Hair), (0xb969_1420, Part::HairColor), (0xda4d_2c04, Part::Lashes)],
    &[(0x2fce_d12b, Part::Makeup), (0x50c9_2797, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xda4d_2c04, Part::Lashes), (0xed03_0e9a, Part::Brows)],
    &[(0x45cb_d48b, Part::Hair), (0x4ad5_82bc, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0xa91a_1d63, Part::Makeup), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows)],
    &[(0x50c9_2797, Part::Hair), (0x577b_b608, Part::Makeup), (0x776b_20b8, Part::BrowsColor), (0xafa8_b4c2, Part::HairColor), (0xda4d_2c04, Part::Lashes), (0xed03_0e9a, Part::Brows)],
    &[(0x687b_2021, Part::HairColor), (0x9880_cfa1, Part::Makeup), (0xa5b4_2fb1, Part::Hair), (0xf113_08d5, Part::Lipstick)],
];

/// By key.
#[rustfmt::skip]
pub static ALL: [Looks; 84] = [
    // Lori
    Looks {
        key: 0x02df496e0482eb58,
        hair: &[
            Hair { stand: 0x1a13_788b, own: 0xa659_1179, colour: &[(0x1cdc_c9f7, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Straight Side Ponytail
            Hair { stand: 0xeac5_4d48, own: 0x50c9_2797, colour: &[(0x1cdc_c9f7, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Tousled Lob & Bangs
            Hair { stand: 0xf2dd_4d8d, own: 0x8833_040c, colour: &[(0x1cdc_c9f7, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Messy Ponytail & Bangs
        ],
        makeup: &[
            Makeup { stand: 0xea0c_e93c, face: 0x5146_e147, rest: &[0xdc1f_c815, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x1fd9_73ac, Part::Makeup), (0xb5d2_3a86, Part::Lashes)] }, // Peach Nude
            Makeup { stand: 0x0645_ce9d, face: 0x458f_aec5, rest: &[0x1740_1627, 0xef25_2e09, 0xbb0a_7fd4], own: &[(0x7f50_bdfa, Part::Makeup), (0xb5d2_3a86, Part::Lashes)] }, // Curled Vintage Glam
            Makeup { stand: 0xbbb2_ab2c, face: 0xd0d7_b628, rest: &[0x0505_8722, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x070b_c6b6, Part::Makeup), (0xb5d2_3a86, Part::Lashes)] }, // Icy Blue
        ],
        beard: &[],
        pieces: &[
            (0x070b_c6b6, Part::Makeup), (0x1cdc_c9f7, Part::HairColor), (0x1fd9_73ac, Part::Makeup), (0x3ae9_946c, Part::Makeup), (0x50c9_2797, Part::Hair), (0x6766_577f, Part::Hair),
            (0x776b_20b8, Part::BrowsColor), (0x7f50_bdfa, Part::Makeup), (0x8833_040c, Part::Hair), (0xa659_1179, Part::Hair), (0xb5d2_3a86, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Alicia
    Looks {
        key: 0x04531ad4b3db3b07,
        hair: &[],
        makeup: &[
            Makeup { stand: 0xea0c_e93c, face: 0x5146_e147, rest: &[0xdc1f_c815, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x130d_58ec, Part::Makeup), (0x2c95_832e, Part::Lashes)] }, // Peach Nude
        ],
        beard: &[],
        pieces: &[
            (0x130d_58ec, Part::Makeup), (0x2593_1df4, Part::BrowsColor), (0x2c95_832e, Part::Lashes), (0x3172_6cd6, Part::HairColor), (0x4511_408f, Part::Hair), (0xb233_fc57, Part::Brows),
        ],
    },
    // Petra
    Looks {
        key: 0x068490b0dff2cd9c,
        hair: &[
            Hair { stand: 0xbf6f_f707, own: 0x5a83_7217, colour: &[(0xf1b2_8a0a, Part::HairColor), (0x20ea_ffa6, Part::Brows)] }, // Sleek Bun
            Hair { stand: 0xfa00_b62e, own: 0xc43f_7e49, colour: &[(0xf1b2_8a0a, Part::HairColor), (0x20ea_ffa6, Part::Brows)] }, // Bun & Forehead Curl
        ],
        makeup: &[
            Makeup { stand: 0x116e_d6bf, face: 0xb0b3_d8e9, rest: &[0xfea1_9074, 0x18c4_12d7, 0x1740_1627], own: &[(0x64f4_9cf5, Part::Makeup), (0x8ee4_1e40, Part::Lashes)] }, // Celestial
            Makeup { stand: 0x1873_f409, face: 0x0bba_4e83, rest: &[0x1740_1627, 0xa211_f099, 0xadab_7142], own: &[(0x4f1d_7143, Part::Makeup), (0x8ee4_1e40, Part::Lashes)] }, // Metallic Multi-Tone
            Makeup { stand: 0x583e_f5fe, face: 0x4a06_4c7a, rest: &[0x21bb_b052, 0x4183_c2dd, 0xadab_7142], own: &[(0xe204_002a, Part::Eyeliner), (0x401a_a6e3, Part::Lipstick), (0x8ee4_1e40, Part::Lashes)] }, // 90s Gothic
        ],
        beard: &[],
        pieces: &[
            (0x20ea_ffa6, Part::Brows), (0x401a_a6e3, Part::Lipstick), (0x4432_5839, Part::Makeup), (0x4f1d_7143, Part::Makeup), (0x5a83_7217, Part::Hair), (0x6450_ef5d, Part::HairColor),
            (0x64f4_9cf5, Part::Makeup), (0x8ee4_1e40, Part::Lashes), (0xc43f_7e49, Part::Hair), (0xcdb1_358e, Part::Hair), (0xe204_002a, Part::Eyeliner), (0xf1b2_8a0a, Part::HairColor),
            (0xf9bf_c9be, Part::HairColor),
        ],
    },
    // Annabelle
    Looks {
        key: 0x0870a89dfbaa8de1,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1849_ac10, Part::HairColor), (0x2593_1df4, Part::BrowsColor), (0x3638_97d8, Part::Lashes), (0x4ddc_4266, Part::Lipstick), (0x7851_a5c3, Part::Makeup), (0xb233_fc57, Part::Brows),
            (0xffa3_7e50, Part::Hair),
        ],
    },
    // Rosebud
    Looks {
        key: 0x0c84aba1da98953e,
        hair: &[
            Hair { stand: 0xae35_55cf, own: 0x6447_8c1f, colour: &[(0x9c03_deee, Part::HairColor), (0xac0e_e7d7, Part::Brows)] }, // Cecilia Chop
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x10f8_fbb0, Part::Hair), (0x3638_97d8, Part::Lashes), (0x6447_8c1f, Part::Hair), (0x9c03_deee, Part::HairColor), (0xac0e_e7d7, Part::Brows),
        ],
    },
    // Evelyn
    Looks {
        key: 0x0f449c920c32c876,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3c8f_c909, Part::Blush), (0x4d15_6356, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x8b12_6dd9, Part::HairColor), (0xbf17_95af, Part::Hair), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Yolanda
    Looks {
        key: 0x10998ccad8ecaa4c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1883_ed22, Part::Hair), (0x4ad5_82bc, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0xab69_479f, Part::HairColor), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Selina
    Looks {
        key: 0x138d0fad85de3de1,
        hair: &[
            Hair { stand: 0x59a0_5b59, own: 0x9b3c_1601, colour: &[(0x3866_7aa0, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x0a2d_00a2, Part::BrowsColor)] }, // Straight Middle Part Clipped
        ],
        makeup: &[
            Makeup { stand: 0xea0c_e93c, face: 0x5146_e147, rest: &[0xdc1f_c815, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x6e02_125c, Part::Makeup), (0x81ba_8d7b, Part::Lashes)] }, // Peach Nude
            Makeup { stand: 0xb819_8556, face: 0x0114_26ff, rest: &[0xa544_de32, 0x1740_1627, 0xfea1_9074], own: &[(0x800b_b66f, Part::Makeup), (0x81ba_8d7b, Part::Lashes)] }, // Cortadito
            Makeup { stand: 0xeb88_8e63, face: 0x1ca3_d813, rest: &[0xa211_f099, 0x18c4_12d7, 0x21bb_b052], own: &[(0xd2d2_5bfb, Part::Makeup), (0x81ba_8d7b, Part::Lashes)] }, // Ethereal Diamond Dust
            Makeup { stand: 0x51eb_66f7, face: 0x2181_86e5, rest: &[0x1740_1627, 0xfea1_9074, 0x18c4_12d7], own: &[(0xe476_ff44, Part::Makeup), (0x81ba_8d7b, Part::Lashes)] }, // Bronzed Vamp
        ],
        beard: &[],
        pieces: &[
            (0x0a2d_00a2, Part::BrowsColor), (0x3866_7aa0, Part::HairColor), (0x6e02_125c, Part::Makeup), (0x800b_b66f, Part::Makeup), (0x81ba_8d7b, Part::Lashes), (0x838a_2ab4, Part::Hair),
            (0x9b3c_1601, Part::Hair), (0xd2d2_5bfb, Part::Makeup), (0xde24_6f27, Part::Makeup), (0xe476_ff44, Part::Makeup), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Janet
    Looks {
        key: 0x13d35083c674335a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2137_12d7, Part::HairColor), (0x248d_e582, Part::Lipstick), (0x776b_20b8, Part::BrowsColor), (0xa18d_b6f1, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
            (0xf7d5_f3de, Part::Hair),
        ],
    },
    // Maryam Ansari
    Looks {
        key: 0x16b8c33402f3ddc5,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2186_36e4, Part::Eyeshadow), (0x333f_7041, Part::Lipstick), (0x3638_97d8, Part::Lashes), (0x4119_3c50, Part::Hair), (0x47d6_e07b, Part::Blush), (0x5340_12c7, Part::BrowsColor),
            (0x8e80_0746, Part::Brows), (0xc439_a869, Part::HairColor),
        ],
    },
    // Viper
    Looks {
        key: 0x18cfe8deeb846f47,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x11d5_c4f0, Part::Lashes), (0x3e46_7cac, Part::Brows), (0x62fa_ac6d, Part::Hair), (0xfe40_7d9c, Part::HairColor),
        ],
    },
    // Cellerica Lauren
    Looks {
        key: 0x1a27d83833e23b98,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x10f8_fbb0, Part::Hair), (0x11d5_c4f0, Part::Lashes), (0x5d43_dcd8, Part::HairColor), (0x69c0_8029, Part::Blush), (0x75fa_dfc4, Part::BrowsColor), (0x827f_12ba, Part::Makeup),
            (0xb233_fc57, Part::Brows), (0xf10a_850f, Part::Eyeliner),
        ],
    },
    // Iris
    Looks {
        key: 0x2b08683b167608fb,
        hair: &[
            Hair { stand: 0x9121_fb18, own: 0x9bd7_726a, colour: &[(0x7d42_1a7b, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Wavy Topknot
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x07fa_cf5b, Part::Eyeliner), (0x776b_20b8, Part::BrowsColor), (0x7d42_1a7b, Part::HairColor), (0x82a9_c43f, Part::Hair), (0x9bd7_726a, Part::Hair), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows), (0xf113_08d5, Part::Lipstick),
        ],
    },
    // Nicole
    Looks {
        key: 0x2d01873c887f0976,
        hair: &[
            Hair { stand: 0xbd5d_e29f, own: 0x09ab_6f99, colour: &[(0xab69_479f, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Spiky Bun & Framing
        ],
        makeup: &[
            Makeup { stand: 0x9361_e8e3, face: 0xd207_8489, rest: &[0x21bb_b052], own: &[(0x3c8f_c909, Part::Blush), (0x3638_97d8, Part::Lashes)] }, // Subtle Sunkissed
            Makeup { stand: 0x912b_5882, face: 0xb8ae_c07a, rest: &[0x0ee5_4b75, 0xa544_de32, 0x21bb_b052], own: &[(0x10a2_5d66, Part::Eyeliner), (0x3638_97d8, Part::Lashes)] }, // Fresh Face
        ],
        beard: &[],
        pieces: &[
            (0x0586_7ad9, Part::Hair), (0x09ab_6f99, Part::Hair), (0x10a2_5d66, Part::Eyeliner), (0x3638_97d8, Part::Lashes), (0x3c8f_c909, Part::Blush), (0x776b_20b8, Part::BrowsColor),
            (0xab69_479f, Part::HairColor), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Cecilia
    Looks {
        key: 0x2fe64dea52dc13eb,
        hair: &[
            Hair { stand: 0xf1cc_5e21, own: 0x7716_ae35, colour: &[(0x5d78_8b10, Part::HairColor), (0xac0e_e7d7, Part::Brows), (0x11f8_9115, Part::BrowsColor)] }, // Straight Lob
        ],
        makeup: &[
            Makeup { stand: 0xee50_91b3, face: 0xf40e_f51f, rest: &[0x21bb_b052], own: &[(0xeb10_ff11, Part::Lipstick), (0x4a23_093d, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Everyday
            Makeup { stand: 0x84ac_4b78, face: 0xcd31_8bac, rest: &[0x21bb_b052], own: &[(0xcf02_f1a2, Part::Lipstick), (0x8ee4_1e40, Part::Lashes)] }, // Soft Dewy Neutral
        ],
        beard: &[],
        pieces: &[
            (0x11f8_9115, Part::BrowsColor), (0x4a23_093d, Part::Eyeshadow), (0x5d78_8b10, Part::HairColor), (0x6447_8c1f, Part::Hair), (0x7716_ae35, Part::Hair), (0x776b_20b8, Part::BrowsColor),
            (0x8ee4_1e40, Part::Lashes), (0x9edd_da1c, Part::Lipstick), (0xac0e_e7d7, Part::Brows), (0xcf02_f1a2, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0xeb10_ff11, Part::Lipstick),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Courtney
    Looks {
        key: 0x300908822906a50c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4995_8176, Part::BrowsColor), (0x6fb6_2f8b, Part::HairColor), (0xb233_fc57, Part::Brows), (0xb289_52ab, Part::Hair), (0xda4d_2c04, Part::Lashes),
        ],
    },
    // Scarlet Sun
    Looks {
        key: 0x30f602cd4a502db8,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5860_5294, Part::BrowsColor), (0x6572_bfd8, Part::Eyeshadow), (0x7160_2c43, Part::Hair), (0x8759_4e1a, Part::Eyeliner), (0xac0e_e7d7, Part::Brows), (0xd7a2_0425, Part::HairColor),
            (0xdc8c_5595, Part::Lashes), (0xf113_08d5, Part::Lipstick),
        ],
    },
    // Out Of Towner
    Looks {
        key: 0x312801a48b34c518,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x747a_2e80, face: 0x3227_0447, rest: &[], own: &[(0xbc1c_5c34, Part::Makeup), (0x10a2_5d66, Part::Eyeliner), (0xaad4_8660, Part::Lipstick), (0xfa40_f036, Part::Eyeshadow), (0x803b_ab3d, Part::Lashes)] }, // 80s Soft Smoky Glam
        ],
        beard: &[],
        pieces: &[
            (0x10a2_5d66, Part::Eyeliner), (0x13d8_b279, Part::Hair), (0x18ea_d98c, Part::Lipstick), (0x74aa_0218, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0x803b_ab3d, Part::Lashes),
            (0xaad4_8660, Part::Lipstick), (0xbc1c_5c34, Part::Makeup), (0xea6c_38d3, Part::Makeup), (0xed03_0e9a, Part::Brows), (0xfa40_f036, Part::Eyeshadow),
        ],
    },
    // Dorean
    Looks {
        key: 0x3294430ca07d09df,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0f4c_4dde, Part::Makeup), (0x9d70_208c, Part::HairColor), (0xda4d_2c04, Part::Lashes), (0xe0eb_f4d1, Part::Hair),
        ],
    },
    // Jordan
    Looks {
        key: 0x3476b4c63ccbbcfd,
        hair: &[],
        makeup: &[
            Makeup { stand: 0xbbb2_ab2c, face: 0xd0d7_b628, rest: &[0x0505_8722, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0xa5c6_7adc, Part::Makeup), (0x9083_1591, Part::Lashes)] }, // Icy Blue
        ],
        beard: &[],
        pieces: &[
            (0x0a2d_00a2, Part::BrowsColor), (0x7a55_d8ea, Part::Brows), (0x9083_1591, Part::Lashes), (0x9e2d_d625, Part::Hair), (0xa5c6_7adc, Part::Makeup), (0xab69_479f, Part::HairColor),
            (0xb224_b41c, Part::Makeup),
        ],
    },
    // Bailey
    Looks {
        key: 0x34e708a23009ddb6,
        hair: &[
            Hair { stand: 0x36da_eace, own: 0x5f4b_2c62, colour: &[(0xe763_a3a8, Part::HairColor), (0xac0e_e7d7, Part::Brows), (0xe506_5dd5, Part::BrowsColor)] }, // Top Knot & Twist Framing
            Hair { stand: 0xfe4a_da00, own: 0x62b3_7705, colour: &[(0xe763_a3a8, Part::HairColor), (0xac0e_e7d7, Part::Brows), (0xe506_5dd5, Part::BrowsColor)] }, // High Top Ponytail & Baby Hair
        ],
        makeup: &[
            Makeup { stand: 0x84ac_4b78, face: 0xcd31_8bac, rest: &[0x21bb_b052], own: &[(0x3c8f_c909, Part::Blush), (0xabbc_fe26, Part::Lipstick), (0x8615_fffe, Part::Eyeshadow), (0x4d15_6356, Part::Lashes)] }, // Soft Dewy Neutral
            Makeup { stand: 0xc45d_d88e, face: 0x0255_3cfc, rest: &[0x2b13_d4be, 0xdc1f_c815, 0x18c4_12d7], own: &[(0x3c8f_c909, Part::Blush), (0xabbc_fe26, Part::Lipstick), (0xbe04_08ea, Part::Eyeshadow), (0x4d15_6356, Part::Lashes)] }, // Smoky Blue
        ],
        beard: &[],
        pieces: &[
            (0x1b5c_b616, Part::Hair), (0x3c8f_c909, Part::Blush), (0x42a9_a6b5, Part::HairColor), (0x4d15_6356, Part::Lashes), (0x5f4b_2c62, Part::Hair), (0x62b3_7705, Part::Hair),
            (0x8615_fffe, Part::Eyeshadow), (0xabbc_fe26, Part::Lipstick), (0xac0e_e7d7, Part::Brows), (0xbe04_08ea, Part::Eyeshadow), (0xe506_5dd5, Part::BrowsColor), (0xe763_a3a8, Part::HairColor),
        ],
    },
    // Mommy
    Looks {
        key: 0x3e7b2bd347f8ebc5,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x101a_177f, Part::Hair), (0x32e6_191c, Part::Brows), (0x8764_2d5e, Part::HairColor), (0xafe3_24f1, Part::BrowsColor), (0xdc8c_5595, Part::Lashes),
        ],
    },
    // Jacki
    Looks {
        key: 0x40e0e49a387fcabb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1fd9_73ac, Part::Makeup), (0x4197_3f4f, Part::Eyeliner), (0x734f_5a71, Part::Eyeshadow), (0x776b_20b8, Part::BrowsColor), (0x8764_2d5e, Part::HairColor), (0xc356_f608, Part::Hair),
            (0xda4d_2c04, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Farmer Wendy
    Looks {
        key: 0x43192bccfbd93d93,
        hair: &[
            Hair { stand: 0x0a04_cd26, own: 0x2a7e_4760, colour: &[(0x3172_6cd6, Part::HairColor), (0x59ba_7f9e, Part::Brows), (0x1036_32d5, Part::BrowsColor)] }, // Flicked Bob & Top Braids
        ],
        makeup: &[
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0x3638_97d8, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x018e_c847, Part::BrowsColor), (0x1036_32d5, Part::BrowsColor), (0x291d_a2db, Part::Hair), (0x2a7e_4760, Part::Hair), (0x3172_6cd6, Part::HairColor), (0x3638_97d8, Part::Lashes),
            (0x59ba_7f9e, Part::Brows), (0xa3e5_0731, Part::Eyeliner), (0xe7bb_f61b, Part::Lipstick), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Jaylah
    Looks {
        key: 0x4b7141805efb05e7,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x32e6_191c, Part::Brows), (0x3638_97d8, Part::Lashes), (0x8d08_1316, Part::HairColor), (0xb33a_db6b, Part::Eyeshadow), (0xf5d9_b450, Part::Hair),
        ],
    },
    // Liz Jackson
    Looks {
        key: 0x4cb45e275795d02a,
        hair: &[
            Hair { stand: 0x090c_cd62, own: 0x2f68_ee6a, colour: &[(0x74aa_0218, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Sleek Braided Cornrows
            Hair { stand: 0xcfae_f1ba, own: 0xdfe9_5b88, colour: &[(0x74aa_0218, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Thick Cornrows & Low Bun
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2f68_ee6a, Part::Hair), (0x6450_ef5d, Part::HairColor), (0x74aa_0218, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0x8ee4_1e40, Part::Lashes), (0xdfe9_5b88, Part::Hair),
            (0xed03_0e9a, Part::Brows), (0xfb38_c36c, Part::Hair),
        ],
    },
    // Jess
    Looks {
        key: 0x522007f2e2d2e61d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ddd_0793, Part::Lipstick), (0x1036_32d5, Part::BrowsColor), (0x663d_49e2, Part::HairColor), (0x983a_3e28, Part::Eyeshadow), (0xa039_49f3, Part::Hair), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Marta
    Looks {
        key: 0x55d97bb83a6a9710,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x223e_94e7, Part::HairColor), (0x2596_46e4, Part::Eyeshadow), (0x560c_7c0e, Part::Blush), (0x776b_20b8, Part::BrowsColor), (0xab69_479f, Part::HairColor), (0xb876_656f, Part::Hair),
            (0xd631_48ca, Part::Lipstick), (0xd66c_cda3, Part::Lashes), (0xed03_0e9a, Part::Brows), (0xf162_2e88, Part::Lashes),
        ],
    },
    // Isabella
    Looks {
        key: 0x5759723834db9660,
        hair: &[
            Hair { stand: 0xe8cb_50f5, own: 0xaa07_a0fc, colour: &[(0x51d3_c597, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Braided Cornrows
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2137_12d7, Part::HairColor), (0x39ea_9a83, Part::Lipstick), (0x46c6_6ed7, Part::HairColor), (0x51d3_c597, Part::HairColor), (0x6a01_a3f8, Part::Blush), (0x776b_20b8, Part::BrowsColor),
            (0x9b19_2bf8, Part::Hair), (0xaa07_a0fc, Part::Hair), (0xc1f0_78d6, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Swamp Witch
    Looks {
        key: 0x5cd55589d7427c79,
        hair: &[
            Hair { stand: 0xcfae_f1ba, own: 0xdfe9_5b88, colour: &[(0xe763_a3a8, Part::HairColor), (0x59ba_7f9e, Part::Brows), (0x0a2d_00a2, Part::BrowsColor)] }, // Thick Cornrows & Low Bun
        ],
        makeup: &[
            Makeup { stand: 0x116e_d6bf, face: 0xb0b3_d8e9, rest: &[0xfea1_9074, 0x18c4_12d7, 0x1740_1627], own: &[(0xff1f_3350, Part::Makeup), (0x11d5_c4f0, Part::Lashes)] }, // Celestial
        ],
        beard: &[],
        pieces: &[
            (0x027f_d085, Part::HairColor), (0x0a2d_00a2, Part::BrowsColor), (0x11d5_c4f0, Part::Lashes), (0x59ba_7f9e, Part::Brows), (0x6fbe_2cdb, Part::Hair), (0x81ba_8d7b, Part::Lashes),
            (0xdfe9_5b88, Part::Hair), (0xe763_a3a8, Part::HairColor), (0xff1f_3350, Part::Makeup),
        ],
    },
    // Sam (Billy's Gang)
    Looks {
        key: 0x5d040bc4a4cfce56,
        hair: &[
            Hair { stand: 0xbf6f_f707, own: 0xc43f_7e49, colour: &[(0x7064_0fe9, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Sleek Bun
        ],
        makeup: &[
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0xdc8c_5595, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x7064_0fe9, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0x9b3c_1601, Part::Hair), (0xa18d_b6f1, Part::Eyeshadow), (0xc43f_7e49, Part::Hair), (0xdc8c_5595, Part::Lashes),
            (0xe204_002a, Part::Eyeliner), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Cellerica Cassie
    Looks {
        key: 0x5e8e3f07b8965f5a,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x747a_2e80, face: 0x3227_0447, rest: &[], own: &[(0x5349_f1b6, Part::Makeup), (0x6a01_a3f8, Part::Blush), (0xd631_48ca, Part::Lipstick), (0xc1f0_78d6, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // 80s Soft Smoky Glam
        ],
        beard: &[],
        pieces: &[
            (0x5349_f1b6, Part::Makeup), (0x5d78_8b10, Part::HairColor), (0x6a01_a3f8, Part::Blush), (0x75d0_b6c7, Part::Makeup), (0x776b_20b8, Part::BrowsColor), (0x8ee4_1e40, Part::Lashes),
            (0xb2da_a974, Part::Hair), (0xc1f0_78d6, Part::Eyeshadow), (0xd631_48ca, Part::Lipstick), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Roxy
    Looks {
        key: 0x607d06da3e308a2c,
        hair: &[
            Hair { stand: 0x89a8_d826, own: 0x1454_4470, colour: &[(0xab69_479f, Part::HairColor), (0x8e80_0746, Part::Brows), (0x5340_12c7, Part::BrowsColor)] }, // Voluminous Curly Lob
        ],
        makeup: &[
            Makeup { stand: 0x2173_8868, face: 0xac65_829e, rest: &[0x21bb_b052, 0x0043_6a15, 0xa544_de32], own: &[(0xf9c4_9714, Part::Makeup), (0xf162_2e88, Part::Lashes)] }, // Natural Glow
            Makeup { stand: 0x8c3d_4fda, face: 0xcd41_be34, rest: &[0xa211_f099, 0xadab_7142, 0x2b13_d4be], own: &[(0x236a_ea60, Part::Makeup), (0xf162_2e88, Part::Lashes)] }, // Smoky Blackberry
            Makeup { stand: 0x515a_57c5, face: 0xa91a_1d63, rest: &[0x1740_1627], own: &[(0x454d_aced, Part::Makeup), (0xf162_2e88, Part::Lashes)] }, // Smoke & Gloss
            Makeup { stand: 0xbbb2_ab2c, face: 0xd0d7_b628, rest: &[0x0505_8722, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x6a01_a3f8, Part::Blush), (0xe204_002a, Part::Eyeliner), (0x9edd_da1c, Part::Lipstick), (0xc1f0_78d6, Part::Eyeshadow), (0xf162_2e88, Part::Lashes)] }, // Icy Blue
            Makeup { stand: 0x84ac_4b78, face: 0xcd31_8bac, rest: &[0x21bb_b052], own: &[(0x401a_a6e3, Part::Lipstick), (0xf162_2e88, Part::Lashes)] }, // Soft Dewy Neutral
            Makeup { stand: 0x034e_ba97, face: 0xb7ec_f59a, rest: &[0x21bb_b052, 0x0043_6a15, 0x9a85_c238, 0xd879_86e8], own: &[(0x038a_a37c, Part::Lipstick), (0xf162_2e88, Part::Lashes)] }, // Orange-Purple Neon Cat Eye
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0xdc8c_5595, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x1454_4470, Part::Hair), (0x236a_ea60, Part::Makeup), (0x2593_1df4, Part::BrowsColor), (0x401a_a6e3, Part::Lipstick), (0x44cd_c064, Part::HairColor),
            (0x454d_aced, Part::Makeup), (0x5340_12c7, Part::BrowsColor), (0x6a01_a3f8, Part::Blush), (0x81ba_8d7b, Part::Lashes), (0x8e80_0746, Part::Brows), (0x9edd_da1c, Part::Lipstick),
            (0xab69_479f, Part::HairColor), (0xb224_b41c, Part::Makeup), (0xb233_fc57, Part::Brows), (0xb2d1_cedf, Part::Hair), (0xc1f0_78d6, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes),
            (0xe204_002a, Part::Eyeliner), (0xf162_2e88, Part::Lashes), (0xf9c4_9714, Part::Makeup),
        ],
    },
    // Pricilla
    Looks {
        key: 0x60c2ed33168ca0ab,
        hair: &[
            Hair { stand: 0x0497_8c49, own: 0xb876_656f, colour: &[(0xe763_a3a8, Part::HairColor), (0x8e80_0746, Part::Brows), (0x5340_12c7, Part::BrowsColor)] }, // Long Straight Ponytail
            Hair { stand: 0x877b_a630, own: 0x61ce_b816, colour: &[(0xe763_a3a8, Part::HairColor), (0x8e80_0746, Part::Brows), (0x5340_12c7, Part::BrowsColor)] }, // Dutch Braid Cornrows
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5340_12c7, Part::BrowsColor), (0x61ce_b816, Part::Hair), (0x6db0_f9fa, Part::Makeup), (0x803b_ab3d, Part::Lashes), (0x8e80_0746, Part::Brows), (0x9e2d_d625, Part::Hair),
            (0xb876_656f, Part::Hair), (0xe763_a3a8, Part::HairColor), (0xe7bb_f61b, Part::Lipstick),
        ],
    },
    // Vicki
    Looks {
        key: 0x63073d1ee4a0783a,
        hair: &[
            Hair { stand: 0x59a0_5b59, own: 0x1e21_faa6, colour: &[(0x2ad6_cf0d, Part::HairColor), (0xb233_fc57, Part::Brows), (0x1036_32d5, Part::BrowsColor)] }, // Straight Middle Part Clipped
        ],
        makeup: &[
            Makeup { stand: 0x1873_f409, face: 0x0bba_4e83, rest: &[0x1740_1627, 0xa211_f099, 0xadab_7142], own: &[(0x4ddc_4266, Part::Lipstick), (0xa18d_b6f1, Part::Eyeshadow), (0x4d15_6356, Part::Lashes)] }, // Metallic Multi-Tone
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0x4d15_6356, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x1e21_faa6, Part::Hair), (0x2ad6_cf0d, Part::HairColor), (0x49ac_91c5, Part::Hair), (0x4d15_6356, Part::Lashes), (0x4ddc_4266, Part::Lipstick),
            (0xa18d_b6f1, Part::Eyeshadow), (0xb233_fc57, Part::Brows),
        ],
    },
    // Briana
    Looks {
        key: 0x6a5a1e6a82d9b48c,
        hair: &[],
        makeup: &[
            Makeup { stand: 0xbb78_bc7c, face: 0x0c27_3862, rest: &[0x1740_1627], own: &[(0x1fd9_73ac, Part::Makeup), (0xf75d_2e20, Part::Eyeliner), (0x9edd_da1c, Part::Lipstick), (0x9083_1591, Part::Lashes), (0x6fc9_c623, Part::Lashes)] }, // Soft Taupe
        ],
        beard: &[],
        pieces: &[
            (0x1fd9_73ac, Part::Makeup), (0x6fc9_c623, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x9083_1591, Part::Lashes), (0x9edd_da1c, Part::Lipstick), (0xab69_479f, Part::HairColor),
            (0xb8ac_9d96, Part::Hair), (0xed03_0e9a, Part::Brows), (0xf75d_2e20, Part::Eyeliner),
        ],
    },
    // Cal Sister
    Looks {
        key: 0x6d38ac5fa336cdda,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3e46_7cac, Part::Brows), (0x63ca_e3f7, Part::Lipstick), (0x6447_8c1f, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0xd0f6_9da2, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes),
            (0xdc92_8f64, Part::HairColor),
        ],
    },
    // Party Exassist
    Looks {
        key: 0x6e4eef2f33f41eeb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2d52_f7e0, Part::Hair), (0x39ea_9a83, Part::Lipstick), (0x3c8f_c909, Part::Blush), (0x699e_8f41, Part::Eyeliner), (0x776b_20b8, Part::BrowsColor), (0x8ee4_1e40, Part::Lashes),
            (0xab69_479f, Part::HairColor), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Hammerlady
    Looks {
        key: 0x709ea845fc7b481c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x11f8_9115, Part::BrowsColor), (0x308d_35fe, Part::HairColor), (0xac0e_e7d7, Part::Brows), (0xdc8c_5595, Part::Lashes), (0xfe77_b0eb, Part::Hair),
        ],
    },
    // Marissa Tercio
    Looks {
        key: 0x74501e287a8c33da,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x391f_c25f, Part::HairColor), (0x3e46_7cac, Part::Brows), (0x81ba_8d7b, Part::Lashes), (0x8ec8_5aa7, Part::Hair), (0x928c_c706, Part::BrowsColor), (0x9df0_26db, Part::Makeup),
        ],
    },
    // Emelda
    Looks {
        key: 0x76ea8fae9274d7cb,
        hair: &[
            Hair { stand: 0x0c51_7518, own: 0xbb01_21e5, colour: &[(0x223e_94e7, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Wavy High Ponytail
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0503_d2e8, Part::Hair), (0x223e_94e7, Part::HairColor), (0x4ad5_82bc, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0xbb01_21e5, Part::Hair), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Monalisa
    Looks {
        key: 0x79e5a5477516f1e9,
        hair: &[
            Hair { stand: 0x1435_edb4, own: 0xa726_e171, colour: &[(0xf546_cf90, Part::HairColor), (0x3e46_7cac, Part::Brows), (0x1036_32d5, Part::BrowsColor)] }, // Undercut Pixie Cut
        ],
        makeup: &[
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0x2c8f_7fcd, Part::Lipstick), (0x46a9_8246, Part::Eyeshadow), (0xf162_2e88, Part::Lashes)] }, // Enhanced Everyday
            Makeup { stand: 0xeb88_8e63, face: 0x1ca3_d813, rest: &[0xa211_f099, 0x18c4_12d7, 0x21bb_b052], own: &[(0xd631_48ca, Part::Lipstick), (0x7bbf_ec76, Part::Eyeshadow), (0xf162_2e88, Part::Lashes)] }, // Ethereal Diamond Dust
            Makeup { stand: 0xb819_8556, face: 0x0114_26ff, rest: &[0xa544_de32, 0x1740_1627, 0xfea1_9074], own: &[(0x7bbf_ec76, Part::Eyeshadow), (0xf162_2e88, Part::Lashes)] }, // Cortadito
            Makeup { stand: 0x9361_e8e3, face: 0xd207_8489, rest: &[0x21bb_b052], own: &[(0xeb10_ff11, Part::Lipstick), (0xf162_2e88, Part::Lashes)] }, // Subtle Sunkissed
        ],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x2c8f_7fcd, Part::Lipstick), (0x3e46_7cac, Part::Brows), (0x46a9_8246, Part::Eyeshadow), (0x6821_88f3, Part::Hair), (0x7bbf_ec76, Part::Eyeshadow),
            (0xa726_e171, Part::Hair), (0xb0bb_1a7c, Part::HairColor), (0xd631_48ca, Part::Lipstick), (0xeb10_ff11, Part::Lipstick), (0xf162_2e88, Part::Lashes), (0xf546_cf90, Part::HairColor),
        ],
    },
    // Cerise
    Looks {
        key: 0x7d475b7131a025b2,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0x1b77_6634, Part::Makeup), (0xe5ab_8abd, Part::Eyeliner), (0x803b_ab3d, Part::Lashes)] }, // Enhanced Everyday
        ],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x1036_32d5, Part::BrowsColor), (0x1b77_6634, Part::Makeup), (0x2f68_ee6a, Part::Hair), (0x803b_ab3d, Part::Lashes), (0xe5ab_8abd, Part::Eyeliner),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Cellerica Jenna
    Looks {
        key: 0x7f842b0070d1575e,
        hair: &[
            Hair { stand: 0xdeea_2f5c, own: 0xebfa_ec96, colour: &[(0x3172_6cd6, Part::HairColor), (0x8e80_0746, Part::Brows), (0x5340_12c7, Part::BrowsColor)] }, // Straight Bob
        ],
        makeup: &[
            Makeup { stand: 0x8eae_ed31, face: 0x2809_b9f3, rest: &[0x0505_8722, 0xde1a_a885, 0x21bb_b052], own: &[(0xfcd6_d91b, Part::Makeup), (0x3c8f_c909, Part::Blush), (0x7b63_bd5b, Part::Lipstick), (0xf113_08d5, Part::Lipstick), (0xbc10_4b3e, Part::Eyeshadow), (0xfb74_738b, Part::Lashes)] }, // Silver Cut
        ],
        beard: &[],
        pieces: &[
            (0x3172_6cd6, Part::HairColor), (0x3c8f_c909, Part::Blush), (0x5340_12c7, Part::BrowsColor), (0x5fac_fc93, Part::Hair), (0x7b63_bd5b, Part::Lipstick), (0x8e80_0746, Part::Brows),
            (0xbc10_4b3e, Part::Eyeshadow), (0xebfa_ec96, Part::Hair), (0xf113_08d5, Part::Lipstick), (0xfb74_738b, Part::Lashes), (0xfcd6_d91b, Part::Makeup),
        ],
    },
    // Nancy
    Looks {
        key: 0x833a37c28af1c140,
        hair: &[
            Hair { stand: 0x1435_edb4, own: 0x8004_4519, colour: &[(0x3172_6cd6, Part::HairColor), (0xed03_0e9a, Part::Brows), (0xb49a_5d2b, Part::BrowsColor)] }, // Undercut Pixie Cut
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3172_6cd6, Part::HairColor), (0x8004_4519, Part::Hair), (0xb49a_5d2b, Part::BrowsColor), (0xc2f6_d435, Part::Hair), (0xc7db_88bc, Part::HairColor), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Zaria
    Looks {
        key: 0x8382622e13384057,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x401a_a6e3, Part::Lipstick), (0x6572_bfd8, Part::Eyeshadow), (0x6a01_a3f8, Part::Blush), (0x776b_20b8, Part::BrowsColor), (0x803b_ab3d, Part::Lashes), (0x873b_7657, Part::HairColor),
            (0xe1b8_af23, Part::Hair), (0xe204_002a, Part::Eyeliner), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Bae-Luxe
    Looks {
        key: 0x83b2f7d66155d398,
        hair: &[
            Hair { stand: 0xfe4a_da00, own: 0xcca9_38c6, colour: &[(0xe763_a3a8, Part::HairColor), (0x59ba_7f9e, Part::Brows), (0x1036_32d5, Part::BrowsColor)] }, // High Top Ponytail & Baby Hair
            Hair { stand: 0x8092_d98e, own: 0x7160_2c43, colour: &[(0xe064_abca, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x59ba_7f9e, Part::Brows), (0x1036_32d5, Part::BrowsColor), (0x776b_20b8, Part::BrowsColor)] }, // Goddess Box Braids
            Hair { stand: 0x59a5_8b7f, own: 0x3b65_629c, colour: &[(0xe064_abca, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x59ba_7f9e, Part::Brows), (0x1036_32d5, Part::BrowsColor), (0x776b_20b8, Part::BrowsColor)] }, // Long Wavy & Loose Bun
        ],
        makeup: &[
            Makeup { stand: 0x51eb_66f7, face: 0x2181_86e5, rest: &[0x1740_1627, 0xfea1_9074, 0x18c4_12d7], own: &[(0x521e_d5d2, Part::Makeup), (0xd909_4157, Part::Lipstick), (0x9083_1591, Part::Lashes)] }, // Bronzed Vamp
            Makeup { stand: 0x747a_2e80, face: 0x3227_0447, rest: &[], own: &[(0x521e_d5d2, Part::Makeup), (0x8fd9_96fd, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // 80s Soft Smoky Glam
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0xa99a_ca7f, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Enhanced Everyday
            Makeup { stand: 0xbb78_bc7c, face: 0x0c27_3862, rest: &[0x1740_1627], own: &[(0x521e_d5d2, Part::Makeup), (0x33b7_76b6, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Soft Taupe
            Makeup { stand: 0x85fd_4e0e, face: 0x4e47_6405, rest: &[0x21bb_b052, 0x4183_c2dd, 0xde1a_a885], own: &[(0x521e_d5d2, Part::Makeup), (0xfd18_f17a, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Sleepy Eyes
            Makeup { stand: 0x515a_57c5, face: 0xa91a_1d63, rest: &[0x1740_1627], own: &[(0x521e_d5d2, Part::Makeup), (0x064f_1be6, Part::Lipstick), (0x9083_1591, Part::Lashes), (0x81ba_8d7b, Part::Lashes)] }, // Smoke & Gloss
            Makeup { stand: 0xee50_91b3, face: 0xf40e_f51f, rest: &[0x21bb_b052], own: &[(0x6a01_a3f8, Part::Blush), (0xd2f0_c8dc, Part::Eyeliner), (0xeb10_ff11, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Everyday
            Makeup { stand: 0x583e_f5fe, face: 0x4a06_4c7a, rest: &[0x21bb_b052, 0x4183_c2dd, 0xadab_7142], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0xa6b6_5bde, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // 90s Gothic
            Makeup { stand: 0x3241_2a03, face: 0x4ab7_f9f2, rest: &[0x1740_1627, 0xef25_2e09, 0xde1a_a885, 0x3cbf_dcfc], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0xa889_4600, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Sparkly Messy Eye
            Makeup { stand: 0x912b_5882, face: 0xb8ae_c07a, rest: &[0x0ee5_4b75, 0xa544_de32, 0x21bb_b052], own: &[(0x521e_d5d2, Part::Makeup), (0x7051_558d, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Fresh Face
            Makeup { stand: 0xe698_835b, face: 0xa2aa_60b9, rest: &[0x180f_5310, 0x18c4_12d7, 0x2b13_d4be], own: &[(0x521e_d5d2, Part::Makeup), (0x4d09_43f5, Part::Lipstick), (0x81ba_8d7b, Part::Lashes), (0xdc8c_5595, Part::Lashes)] }, // Smoky Bronze
            Makeup { stand: 0x6e64_1428, face: 0xba1b_7378, rest: &[0xa211_f099, 0x9a85_c238, 0x1740_1627], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0xa1aa_3842, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Rock Star
            Makeup { stand: 0xa99b_18c1, face: 0xbb93_5f49, rest: &[0x1740_1627, 0x180f_5310, 0xbb0a_7fd4], own: &[(0x521e_d5d2, Part::Makeup), (0x3015_8a0e, Part::Lipstick), (0x9083_1591, Part::Lashes), (0x81ba_8d7b, Part::Lashes)] }, // Neutral Chola
            Makeup { stand: 0x86a9_a277, face: 0xe148_be6f, rest: &[0x21bb_b052, 0xadab_7142, 0x180f_5310], own: &[(0x521e_d5d2, Part::Makeup), (0xb73c_e367, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Smoky Raspberry
            Makeup { stand: 0xbbb2_ab2c, face: 0xd0d7_b628, rest: &[0x0505_8722, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0xb62d_163b, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Icy Blue
            Makeup { stand: 0xb2df_1d1d, face: 0xcd89_167a, rest: &[0xdc1f_c815, 0x18c4_12d7, 0x2b13_d4be], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0x6ff6_823f, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Classic Vinewood
            Makeup { stand: 0x2da2_116d, face: 0x91dc_a003, rest: &[0xf0ab_a826, 0x21bb_b052, 0xfea1_9074], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0x1a14_a925, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Smoky White Gold
            Makeup { stand: 0x6847_e5ec, face: 0x746e_a53d, rest: &[0xde1a_a885, 0x1740_1627, 0x0505_8722], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0x26a6_6fa0, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Fuchsia Glow
            Makeup { stand: 0xea0c_e93c, face: 0x5146_e147, rest: &[0xdc1f_c815, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0xd2f0_c8dc, Part::Eyeliner), (0x8ff8_40d6, Part::Lipstick), (0xdc8c_5595, Part::Lashes), (0x9083_1591, Part::Lashes)] }, // Peach Nude
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0xdc8c_5595, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x064f_1be6, Part::Lipstick), (0x1036_32d5, Part::BrowsColor), (0x1a14_a925, Part::Lipstick), (0x26a6_6fa0, Part::Lipstick), (0x3015_8a0e, Part::Lipstick), (0x33b7_76b6, Part::Lipstick),
            (0x3b65_629c, Part::Hair), (0x4d09_43f5, Part::Lipstick), (0x521e_d5d2, Part::Makeup), (0x59ba_7f9e, Part::Brows), (0x6a01_a3f8, Part::Blush), (0x6ff6_823f, Part::Lipstick),
            (0x7051_558d, Part::Lipstick), (0x7160_2c43, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0x81ba_8d7b, Part::Lashes), (0x8fd9_96fd, Part::Lipstick), (0x8ff8_40d6, Part::Lipstick),
            (0x9083_1591, Part::Lashes), (0xa1aa_3842, Part::Lipstick), (0xa6b6_5bde, Part::Lipstick), (0xa889_4600, Part::Lipstick), (0xa8b8_08bc, Part::Hair), (0xa99a_ca7f, Part::Lipstick),
            (0xb62d_163b, Part::Lipstick), (0xb73c_e367, Part::Lipstick), (0xcca9_38c6, Part::Hair), (0xd2f0_c8dc, Part::Eyeliner), (0xd909_4157, Part::Lipstick), (0xdc8c_5595, Part::Lashes),
            (0xe064_abca, Part::HairColor), (0xe763_a3a8, Part::HairColor), (0xeb10_ff11, Part::Lipstick), (0xed03_0e9a, Part::Brows), (0xfd18_f17a, Part::Lipstick),
        ],
    },
    // Erin Henshaw
    Looks {
        key: 0x84484aadb4cd7370,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x07f6_7d0d, Part::BrowsColor), (0x32e6_191c, Part::Brows), (0x3638_97d8, Part::Lashes), (0x391f_c25f, Part::HairColor), (0x4119_3c50, Part::Hair), (0x4ddc_4266, Part::Lipstick),
        ],
    },
    // Cellerica Megan
    Looks {
        key: 0x852e7064e03c2d7f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1e67_76eb, Part::Hair), (0x2e14_0e62, Part::HairColor), (0x3638_97d8, Part::Lashes), (0x8b8a_0134, Part::BrowsColor), (0xb233_fc57, Part::Brows), (0xfcd6_d91b, Part::Makeup),
        ],
    },
    // Rita
    Looks {
        key: 0x86a6f8559532c11b,
        hair: &[
            Hair { stand: 0xf1cc_5e21, own: 0x7716_ae35, colour: &[(0x25a6_a478, Part::HairColor), (0x20ea_ffa6, Part::Brows), (0x0a2d_00a2, Part::BrowsColor)] }, // Straight Lob
        ],
        makeup: &[
            Makeup { stand: 0xc45d_d88e, face: 0x0255_3cfc, rest: &[0x2b13_d4be, 0xdc1f_c815, 0x18c4_12d7], own: &[(0x5773_1e07, Part::Eyeliner), (0x80bf_e0d8, Part::Lipstick), (0x4b95_bef9, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Smoky Blue
            Makeup { stand: 0x7da6_4b20, face: 0x55e6_1e4b, rest: &[0x1740_1627, 0xfea1_9074, 0x18c4_12d7], own: &[(0x1de6_2aee, Part::Eyeliner), (0xd24e_25a6, Part::Lipstick), (0xc779_b6c3, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Tiger Eyes
            Makeup { stand: 0x747a_2e80, face: 0x3227_0447, rest: &[], own: &[(0x2c24_476a, Part::Eyeliner), (0xa1c1_6c6f, Part::Lipstick), (0xb53f_124e, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // 80s Soft Smoky Glam
            Makeup { stand: 0x3241_2a03, face: 0x4ab7_f9f2, rest: &[0x1740_1627, 0xef25_2e09, 0xde1a_a885, 0x3cbf_dcfc], own: &[(0x64e4_b8ee, Part::Eyeliner), (0x8729_373f, Part::Lipstick), (0x8615_fffe, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Sparkly Messy Eye
            Makeup { stand: 0xc016_435b, face: 0x3f07_60e8, rest: &[0x2b13_d4be, 0xdc1f_c815, 0xf0ab_a826], own: &[(0x7322_d56a, Part::Eyeliner), (0x3d68_da2b, Part::Lipstick), (0x12ce_4d6b, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Sultry Grunge
            Makeup { stand: 0xb2df_1d1d, face: 0xcd89_167a, rest: &[0xdc1f_c815, 0x18c4_12d7, 0x2b13_d4be], own: &[(0x3952_e1cb, Part::Eyeliner), (0x6a54_3401, Part::Lipstick), (0xc61b_b3ff, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Classic Vinewood
            Makeup { stand: 0x116e_d6bf, face: 0xb0b3_d8e9, rest: &[0xfea1_9074, 0x18c4_12d7, 0x1740_1627], own: &[(0x10a2_5d66, Part::Eyeliner), (0x58d1_90fc, Part::Lipstick), (0xb34c_8e61, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Celestial
        ],
        beard: &[],
        pieces: &[
            (0x0a2d_00a2, Part::BrowsColor), (0x10a2_5d66, Part::Eyeliner), (0x12ce_4d6b, Part::Eyeshadow), (0x1de6_2aee, Part::Eyeliner), (0x20ea_ffa6, Part::Brows), (0x25a6_a478, Part::HairColor),
            (0x2c24_476a, Part::Eyeliner), (0x3937_e191, Part::Eyeliner), (0x3952_e1cb, Part::Eyeliner), (0x3d68_da2b, Part::Lipstick), (0x4b95_bef9, Part::Eyeshadow), (0x50c9_2797, Part::Hair),
            (0x5540_4439, Part::HairColor), (0x5773_1e07, Part::Eyeliner), (0x58d1_90fc, Part::Lipstick), (0x5dd6_e37b, Part::Eyeshadow), (0x64e4_b8ee, Part::Eyeliner), (0x6a54_3401, Part::Lipstick),
            (0x7322_d56a, Part::Eyeliner), (0x7716_ae35, Part::Hair), (0x80bf_e0d8, Part::Lipstick), (0x8615_fffe, Part::Eyeshadow), (0x8729_373f, Part::Lipstick), (0x8ee4_1e40, Part::Lashes),
            (0x9256_840d, Part::Lipstick), (0xa1c1_6c6f, Part::Lipstick), (0xb34c_8e61, Part::Eyeshadow), (0xb53f_124e, Part::Eyeshadow), (0xc61b_b3ff, Part::Eyeshadow), (0xc779_b6c3, Part::Eyeshadow),
            (0xd24e_25a6, Part::Lipstick),
        ],
    },
    // Rosella Gallo
    Looks {
        key: 0x8845ac59a56697fa,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2a47_de63, Part::HairColor), (0x4d15_6356, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x95a4_6945, Part::Hair), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Stefanie
    Looks {
        key: 0x8b25fb11bca90835,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0xa3e0_4225, Part::Lipstick), (0x2ff1_8e1e, Part::Eyeshadow), (0xfd36_818c, Part::Lashes)] }, // Enhanced Everyday
        ],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x2ff1_8e1e, Part::Eyeshadow), (0x52e0_faa5, Part::HairColor), (0x5d3f_dd4c, Part::Hair), (0x6450_ef5d, Part::HairColor), (0xa3e0_4225, Part::Lipstick),
            (0xed03_0e9a, Part::Brows), (0xfd36_818c, Part::Lashes),
        ],
    },
    // Rhonda
    Looks {
        key: 0x8e62d2355b0825dd,
        hair: &[],
        makeup: &[
            Makeup { stand: 0xbbb2_ab2c, face: 0xd0d7_b628, rest: &[0x0505_8722, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x5b64_8b16, Part::Lipstick), (0x75e0_ccea, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Icy Blue
        ],
        beard: &[],
        pieces: &[
            (0x391f_c25f, Part::HairColor), (0x5720_a072, Part::Hair), (0x5b64_8b16, Part::Lipstick), (0x75e0_ccea, Part::Eyeshadow), (0x776b_20b8, Part::BrowsColor), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Janice
    Looks {
        key: 0x925d0fe954abf111,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x0b41_d9a5, face: 0x369e_64ee, rest: &[0x1740_1627, 0xdc1f_c815, 0xbb0a_7fd4], own: &[(0xfcd6_d91b, Part::Makeup), (0x3638_97d8, Part::Lashes)] }, // Bronzed Glossy
        ],
        beard: &[],
        pieces: &[
            (0x3638_97d8, Part::Lashes), (0x3e46_7cac, Part::Brows), (0x7ddd_4b92, Part::Makeup), (0xb607_cbc5, Part::HairColor), (0xdf0a_67d9, Part::Hair), (0xfcd6_d91b, Part::Makeup),
        ],
    },
    // Valentina
    Looks {
        key: 0x93c2cf3838498dd7,
        hair: &[
            Hair { stand: 0x0497_8c49, own: 0x2722_8947, colour: &[(0x51d3_c597, Part::HairColor), (0x32e6_191c, Part::Brows), (0x2593_1df4, Part::BrowsColor)] }, // Long Straight Ponytail
        ],
        makeup: &[
            Makeup { stand: 0x6e64_1428, face: 0xba1b_7378, rest: &[0xa211_f099, 0x9a85_c238, 0x1740_1627], own: &[(0x444f_d895, Part::Blush), (0xd86b_d72a, Part::Eyeliner), (0xed6a_773c, Part::Lipstick), (0x09b3_8f1f, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Rock Star
            Makeup { stand: 0x51eb_66f7, face: 0x2181_86e5, rest: &[0x1740_1627, 0xfea1_9074, 0x18c4_12d7], own: &[(0x3c8f_c909, Part::Blush), (0xd86b_d72a, Part::Eyeliner), (0xed6a_773c, Part::Lipstick), (0x09b3_8f1f, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Bronzed Vamp
            Makeup { stand: 0xea0c_e93c, face: 0x5146_e147, rest: &[0xdc1f_c815, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0xcd4e_c2e1, Part::Lipstick), (0x09b3_8f1f, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Peach Nude
            Makeup { stand: 0xbb78_bc7c, face: 0x0c27_3862, rest: &[0x1740_1627], own: &[(0xf450_1057, Part::Lipstick), (0x09b3_8f1f, Part::Eyeshadow), (0x8ee4_1e40, Part::Lashes)] }, // Soft Taupe
        ],
        beard: &[],
        pieces: &[
            (0x09b3_8f1f, Part::Eyeshadow), (0x1a39_85c4, Part::HairColor), (0x2593_1df4, Part::BrowsColor), (0x2722_8947, Part::Hair), (0x32e6_191c, Part::Brows), (0x391f_c25f, Part::HairColor),
            (0x3c8f_c909, Part::Blush), (0x444f_d895, Part::Blush), (0x51d3_c597, Part::HairColor), (0x8ee4_1e40, Part::Lashes), (0x999e_33c4, Part::Hair), (0xcd4e_c2e1, Part::Lipstick),
            (0xd86b_d72a, Part::Eyeliner), (0xed6a_773c, Part::Lipstick), (0xf450_1057, Part::Lipstick),
        ],
    },
    // Mandy
    Looks {
        key: 0x95460bfdb3907738,
        hair: &[
            Hair { stand: 0xf95f_2035, own: 0x87d0_59e0, colour: &[] }, // Curly Bun & Framing
            Hair { stand: 0x1a13_788b, own: 0xa039_49f3, colour: &[] }, // Straight Side Ponytail
            Hair { stand: 0x0c51_7518, own: 0xf7d5_f3de, colour: &[] }, // Wavy High Ponytail
            Hair { stand: 0xf2dd_4d8d, own: 0x8833_040c, colour: &[] }, // Messy Ponytail & Bangs
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x0a2d_00a2, Part::BrowsColor), (0x3e3c_bbde, Part::Eyeliner), (0x4ede_6da6, Part::Blush), (0x4f8b_73eb, Part::Hair), (0x5821_a41a, Part::Eyeshadow),
            (0x58ed_26d1, Part::Eyeshadow), (0x5d78_8b10, Part::HairColor), (0x7733_f39e, Part::Brows), (0x87d0_59e0, Part::Hair), (0x8833_040c, Part::Hair), (0x8ee4_1e40, Part::Lashes),
            (0xa039_49f3, Part::Hair), (0xb88e_9961, Part::Lipstick), (0xd7ec_ebfc, Part::Eyeliner), (0xf113_08d5, Part::Lipstick), (0xf7d5_f3de, Part::Hair),
        ],
    },
    // Raina
    Looks {
        key: 0x95fde9269319160e,
        hair: &[
            Hair { stand: 0xb213_371a, own: 0x0b2c_0dc1, colour: &[(0x33b7_6c1a, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Shoulder Length Wavy Side Part
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0b2c_0dc1, Part::Hair), (0x33b7_6c1a, Part::HairColor), (0x4f65_bc5c, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Statewide Attorney
    Looks {
        key: 0x9d23a0d3048b6bde,
        hair: &[],
        makeup: &[
            Makeup { stand: 0xbb78_bc7c, face: 0x0c27_3862, rest: &[0x1740_1627], own: &[(0x13df_260e, Part::Makeup), (0x3638_97d8, Part::Lashes)] }, // Soft Taupe
        ],
        beard: &[],
        pieces: &[
            (0x13df_260e, Part::Makeup), (0x3638_97d8, Part::Lashes), (0x3dbf_79ce, Part::Makeup), (0xa5a4_7d2a, Part::BrowsColor), (0xac0e_e7d7, Part::Brows), (0xd040_a5ab, Part::Hair),
            (0xe9cb_5824, Part::HairColor),
        ],
    },
    // Vanessa
    Looks {
        key: 0xa1cb1f3b634536da,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0x038a_a37c, Part::Lipstick), (0x6572_bfd8, Part::Eyeshadow), (0xfd36_818c, Part::Lashes)] }, // Enhanced Everyday
        ],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x1036_32d5, Part::BrowsColor), (0x59ba_7f9e, Part::Brows), (0x6572_bfd8, Part::Eyeshadow), (0x9c29_08bd, Part::HairColor), (0x9ee3_58b2, Part::Hair),
            (0xfd36_818c, Part::Lashes),
        ],
    },
    // Firewitch
    Looks {
        key: 0xa1e0ca1796094e61,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1c74_c008, Part::BrowsColor), (0x3e3c_bbde, Part::Eyeliner), (0x62fa_ac6d, Part::Hair), (0x6572_bfd8, Part::Eyeshadow), (0x7cf7_e4d7, Part::HairColor), (0xdc8c_5595, Part::Lashes),
            (0xed03_0e9a, Part::Brows), (0xf113_08d5, Part::Lipstick),
        ],
    },
    // Mia
    Looks {
        key: 0xac322d97811b1901,
        hair: &[
            Hair { stand: 0x75e3_010b, own: 0xafbc_682d, colour: &[(0x2380_ea17, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // High Loose Bun & Wavy Framing
            Hair { stand: 0x1b4d_bfc8, own: 0xb2da_a974, colour: &[(0x0f5a_6f23, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Long Wavy Side Part
        ],
        makeup: &[
            Makeup { stand: 0x912b_5882, face: 0xb8ae_c07a, rest: &[0x0ee5_4b75, 0xa544_de32, 0x21bb_b052], own: &[(0x84f6_ef89, Part::Eyeliner), (0x8ee4_1e40, Part::Lashes)] }, // Fresh Face
            Makeup { stand: 0x583e_f5fe, face: 0x4a06_4c7a, rest: &[0x21bb_b052, 0x4183_c2dd, 0xadab_7142], own: &[(0xa2ab_3f17, Part::Makeup), (0x8ee4_1e40, Part::Lashes)] }, // 90s Gothic
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0x8ee4_1e40, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x1b77_6634, Part::Makeup), (0x2380_ea17, Part::HairColor), (0x602f_3982, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0x84f6_ef89, Part::Eyeliner),
            (0x8ee4_1e40, Part::Lashes), (0xa2ab_3f17, Part::Makeup), (0xafbc_682d, Part::Hair), (0xb2da_a974, Part::Hair), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Tal Sr
    Looks {
        key: 0xb4f612524ed9e2fb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3360_e279, Part::Eyeshadow), (0x444f_d895, Part::Blush), (0x81ba_8d7b, Part::Lashes), (0x9edd_da1c, Part::Lipstick), (0xac69_2b37, Part::Hair), (0xb233_fc57, Part::Brows),
            (0xdb61_a55a, Part::HairColor),
        ],
    },
    // Kat
    Looks {
        key: 0xc109b0fcfa934ae2,
        hair: &[
            Hair { stand: 0x1a13_788b, own: 0xa039_49f3, colour: &[(0x5d78_8b10, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Straight Side Ponytail
            Hair { stand: 0xbd5d_e29f, own: 0x09ab_6f99, colour: &[(0x5d78_8b10, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Spiky Bun & Framing
            Hair { stand: 0x36da_eace, own: 0x5f4b_2c62, colour: &[(0xe064_abca, Part::HairColor), (0x5d78_8b10, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Top Knot & Twist Framing
            Hair { stand: 0x59a0_5b59, own: 0xe8c2_f32a, colour: &[(0x391f_c25f, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Straight Middle Part Clipped
        ],
        makeup: &[
            Makeup { stand: 0x84ac_4b78, face: 0xcd31_8bac, rest: &[0x21bb_b052], own: &[(0x3ddb_70c1, Part::Lipstick), (0xdc8c_5595, Part::Lashes)] }, // Soft Dewy Neutral
            Makeup { stand: 0x034e_ba97, face: 0xb7ec_f59a, rest: &[0x21bb_b052, 0x0043_6a15, 0x9a85_c238, 0xd879_86e8], own: &[(0x1340_1b8b, Part::Lipstick), (0xdc8c_5595, Part::Lashes)] }, // Orange-Purple Neon Cat Eye
            Makeup { stand: 0xbbb2_ab2c, face: 0xd0d7_b628, rest: &[0x0505_8722, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0xfae6_6aec, Part::Lipstick), (0xdc8c_5595, Part::Lashes)] }, // Icy Blue
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0xd48f_fc23, Part::Blush), (0xd86b_d72a, Part::Eyeliner), (0xe63e_f435, Part::Lipstick), (0x3360_e279, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Enhanced Everyday
            Makeup { stand: 0xb2df_1d1d, face: 0xcd89_167a, rest: &[0xdc1f_c815, 0x18c4_12d7, 0x2b13_d4be], own: &[(0xffc3_d28a, Part::Blush), (0xf450_1057, Part::Lipstick), (0x2186_36e4, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Classic Vinewood
            Makeup { stand: 0xbb78_bc7c, face: 0x0c27_3862, rest: &[0x1740_1627], own: &[(0x621a_2f60, Part::Eyeliner), (0xea89_cb77, Part::Lipstick), (0xdc8c_5595, Part::Lashes)] }, // Soft Taupe
            Makeup { stand: 0x7da6_4b20, face: 0x55e6_1e4b, rest: &[0x1740_1627, 0xfea1_9074, 0x18c4_12d7], own: &[(0xd48f_fc23, Part::Blush), (0x9fe0_e615, Part::Eyeliner), (0x9edd_da1c, Part::Lipstick), (0x2596_46e4, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Tiger Eyes
            Makeup { stand: 0x912b_5882, face: 0xb8ae_c07a, rest: &[0x0ee5_4b75, 0xa544_de32, 0x21bb_b052], own: &[(0xd48f_fc23, Part::Blush), (0xd86b_d72a, Part::Eyeliner), (0xe63e_f435, Part::Lipstick), (0xdf88_918f, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Fresh Face
            Makeup { stand: 0x2da2_116d, face: 0x91dc_a003, rest: &[0xf0ab_a826, 0x21bb_b052, 0xfea1_9074], own: &[(0xd48f_fc23, Part::Blush), (0x9fe0_e615, Part::Eyeliner), (0xe63e_f435, Part::Lipstick), (0x2596_46e4, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Smoky White Gold
            Makeup { stand: 0x747a_2e80, face: 0x3227_0447, rest: &[], own: &[(0xd48f_fc23, Part::Blush), (0xd86b_d72a, Part::Eyeliner), (0xe63e_f435, Part::Lipstick), (0xcea9_6fc5, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // 80s Soft Smoky Glam
            Makeup { stand: 0xee50_91b3, face: 0xf40e_f51f, rest: &[0x21bb_b052], own: &[(0x0e22_12c3, Part::Lipstick), (0xdc8c_5595, Part::Lashes)] }, // Everyday
            Makeup { stand: 0x5c00_fa12, face: 0xf5a5_bef7, rest: &[0x1740_1627, 0x0043_6a15, 0x18c4_12d7], own: &[(0xd48f_fc23, Part::Blush), (0x9fe0_e615, Part::Eyeliner), (0x662b_740c, Part::Lipstick), (0x2596_46e4, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Soft E-Girl
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0xdc8c_5595, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x09ab_6f99, Part::Hair), (0x0e22_12c3, Part::Lipstick), (0x1340_1b8b, Part::Lipstick), (0x2186_36e4, Part::Eyeshadow), (0x2596_46e4, Part::Eyeshadow), (0x291d_a2db, Part::Hair),
            (0x3360_e279, Part::Eyeshadow), (0x391f_c25f, Part::HairColor), (0x3ddb_70c1, Part::Lipstick), (0x5d78_8b10, Part::HairColor), (0x5f4b_2c62, Part::Hair), (0x621a_2f60, Part::Eyeliner),
            (0x662b_740c, Part::Lipstick), (0x776b_20b8, Part::BrowsColor), (0x9edd_da1c, Part::Lipstick), (0x9fe0_e615, Part::Eyeliner), (0xa039_49f3, Part::Hair), (0xcea9_6fc5, Part::Eyeshadow),
            (0xd48f_fc23, Part::Blush), (0xd86b_d72a, Part::Eyeliner), (0xdc8c_5595, Part::Lashes), (0xdf88_918f, Part::Eyeshadow), (0xe064_abca, Part::HairColor), (0xe63e_f435, Part::Lipstick),
            (0xe8c2_f32a, Part::Hair), (0xea89_cb77, Part::Lipstick), (0xed03_0e9a, Part::Brows), (0xf450_1057, Part::Lipstick), (0xf8ae_6668, Part::Lipstick), (0xfae6_6aec, Part::Lipstick),
            (0xffc3_d28a, Part::Blush),
        ],
    },
    // Yvonne
    Looks {
        key: 0xc4ea666d0ed24750,
        hair: &[
            Hair { stand: 0x1435_edb4, own: 0x79f7_66fb, colour: &[(0xf984_8852, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x91aa_6ca1, Part::BrowsColor)] }, // Undercut Pixie Cut
        ],
        makeup: &[
            Makeup { stand: 0x116e_d6bf, face: 0xb0b3_d8e9, rest: &[0xfea1_9074, 0x18c4_12d7, 0x1740_1627], own: &[(0xf113_08d5, Part::Lipstick), (0x5115_1de1, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Celestial
        ],
        beard: &[],
        pieces: &[
            (0x3ae9_946c, Part::Makeup), (0x5115_1de1, Part::Eyeshadow), (0x79f7_66fb, Part::Hair), (0x82a9_c43f, Part::Hair), (0x91aa_6ca1, Part::BrowsColor), (0xdc8c_5595, Part::Lashes),
            (0xe064_abca, Part::HairColor), (0xed03_0e9a, Part::Brows), (0xf113_08d5, Part::Lipstick), (0xf984_8852, Part::HairColor),
        ],
    },
    // Hotelwoman
    Looks {
        key: 0xca39e7145c2ec584,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x747a_2e80, face: 0x3227_0447, rest: &[], own: &[(0x7d60_6111, Part::Makeup), (0xf25d_0121, Part::Lipstick), (0x734f_5a71, Part::Eyeshadow)] }, // 80s Soft Smoky Glam
        ],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x1372_85ff, Part::Hair), (0x4e34_72a2, Part::HairColor), (0x734f_5a71, Part::Eyeshadow), (0x776b_20b8, Part::BrowsColor), (0x7d60_6111, Part::Makeup),
            (0xb233_fc57, Part::Brows), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows), (0xf25d_0121, Part::Lipstick),
        ],
    },
    // Cellerica Natalie
    Looks {
        key: 0xd0bd2689fb60cc6e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2722_8947, Part::Hair), (0x4ad5_82bc, Part::HairColor), (0x4d15_6356, Part::Lashes), (0x8639_7888, Part::Lipstick), (0xb233_fc57, Part::Brows),
        ],
    },
    // Mam
    Looks {
        key: 0xd7138b58d997bdb9,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x776b_20b8, Part::BrowsColor), (0xa632_6b8a, Part::HairColor), (0xd4c2_70b7, Part::Hair), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Celine
    Looks {
        key: 0xd8731427ebeae732,
        hair: &[
            Hair { stand: 0xb82f_e78d, own: 0x094c_ed3d, colour: &[(0x5d78_8b10, Part::HairColor), (0x3e46_7cac, Part::Brows), (0xcde0_6bd3, Part::BrowsColor)] }, // Curly High Bun & Center Part
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x094c_ed3d, Part::Hair), (0x1cb2_a969, Part::Hair), (0x3e46_7cac, Part::Brows), (0x5d78_8b10, Part::HairColor), (0xcde0_6bd3, Part::BrowsColor),
            (0xfd36_818c, Part::Lashes),
        ],
    },
    // Bailey Moore
    Looks {
        key: 0xda23469a7cd6714b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4a23_093d, Part::Eyeshadow), (0x776b_20b8, Part::BrowsColor), (0x8ee4_1e40, Part::Lashes), (0x9b19_2bf8, Part::Hair), (0xcd4e_c2e1, Part::Lipstick), (0xeb76_2d2b, Part::HairColor),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Linda
    Looks {
        key: 0xda3d607f0cd55424,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x22db_74fa, Part::Hair), (0x5fa3_2a4d, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Darianna
    Looks {
        key: 0xdb5b5948a15decea,
        hair: &[
            Hair { stand: 0x79c7_07cf, own: 0xe7f7_52cb, colour: &[(0xab69_479f, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Loose Bun & Stray Curls
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2a47_de63, Part::HairColor), (0x776b_20b8, Part::BrowsColor), (0xab69_479f, Part::HairColor), (0xdc8c_5595, Part::Lashes), (0xe1b8_af23, Part::Hair), (0xe7f7_52cb, Part::Hair),
            (0xed03_0e9a, Part::Brows),
        ],
    },
    // Debora
    Looks {
        key: 0xe0dc02f70672b1b0,
        hair: &[],
        makeup: &[
            Makeup { stand: 0x515a_57c5, face: 0xa91a_1d63, rest: &[0x1740_1627], own: &[(0xa91a_1d63, Part::Makeup), (0x803b_ab3d, Part::Lashes)] }, // Smoke & Gloss
        ],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x0a2d_00a2, Part::BrowsColor), (0x7851_a5c3, Part::Makeup), (0x803b_ab3d, Part::Lashes), (0x8975_fffc, Part::HairColor), (0x9b19_2bf8, Part::Hair),
            (0xa91a_1d63, Part::Makeup), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Shanese
    Looks {
        key: 0xe4d48e328ca57b92,
        hair: &[],
        makeup: &[
            Makeup { stand: 0xdcae_70bb, face: 0x7a65_047d, rest: &[0xa544_de32, 0x1740_1627, 0xdc1f_c815], own: &[(0x8ef8_839d, Part::Lipstick), (0x4a23_093d, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Cherry Cola
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0xdc8c_5595, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x1589_d1b8, Part::HairColor), (0x4a23_093d, Part::Eyeshadow), (0x6fba_1254, Part::Makeup), (0x776b_20b8, Part::BrowsColor), (0x8ef8_839d, Part::Lipstick), (0xcb11_2b33, Part::Hair),
            (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Courtney Maypole
    Looks {
        key: 0xe4e6c1229de1ff1f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x027f_d085, Part::HairColor), (0x3638_97d8, Part::Lashes), (0x9bd7_726a, Part::Hair), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Ali
    Looks {
        key: 0xe51c07d47574e857,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4357_7129, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0xdc8c_5595, Part::Lashes), (0xed03_0e9a, Part::Brows), (0xfe40_7d9c, Part::HairColor),
        ],
    },
    // Bianca
    Looks {
        key: 0xe80fccc0d913ff5f,
        hair: &[
            Hair { stand: 0x0c51_7518, own: 0x5402_6ad4, colour: &[(0x7059_2e5f, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x1036_32d5, Part::BrowsColor)] }, // Wavy High Ponytail
        ],
        makeup: &[
            Makeup { stand: 0xea0c_e93c, face: 0x5146_e147, rest: &[0xdc1f_c815, 0xbb0a_7fd4, 0x21bb_b052], own: &[(0x6022_baf3, Part::Makeup), (0x803b_ab3d, Part::Lashes)] }, // Peach Nude
        ],
        beard: &[],
        pieces: &[
            (0x1036_32d5, Part::BrowsColor), (0x39ea_9a83, Part::Lipstick), (0x46a9_8246, Part::Eyeshadow), (0x5402_6ad4, Part::Hair), (0x6022_baf3, Part::Makeup), (0x7059_2e5f, Part::HairColor),
            (0x803b_ab3d, Part::Lashes), (0x9b19_2bf8, Part::Hair), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Andrea
    Looks {
        key: 0xe9648a99e2870f62,
        hair: &[
            Hair { stand: 0xcc19_8669, own: 0x759d_a82d, colour: &[(0x37de_f9b8, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // High Ponytail & Loose Strands
            Hair { stand: 0x0532_d9d4, own: 0x062c_9306, colour: &[(0x37de_f9b8, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Wavy High Ponytail & Braids
            Hair { stand: 0xe5b0_81a3, own: 0x2746_07d2, colour: &[(0x37de_f9b8, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Straight Classic
            Hair { stand: 0xe2fd_c745, own: 0x3331_fb97, colour: &[(0x37de_f9b8, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // High Top Knot & Bangs
            Hair { stand: 0x79c7_07cf, own: 0xe7f7_52cb, colour: &[(0x37de_f9b8, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Loose Bun & Stray Curls
            Hair { stand: 0x75e3_010b, own: 0xbfd7_d489, colour: &[(0x37de_f9b8, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // High Loose Bun & Wavy Framing
        ],
        makeup: &[
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0x3c8f_c909, Part::Blush), (0x2b53_f96d, Part::Eyeliner), (0x038a_a37c, Part::Lipstick), (0x7bbf_ec76, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Enhanced Everyday
            Makeup { stand: 0x2da2_116d, face: 0x91dc_a003, rest: &[0xf0ab_a826, 0x21bb_b052, 0xfea1_9074], own: &[(0xae1a_ac2d, Part::Blush), (0x58ed_26d1, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Smoky White Gold
            Makeup { stand: 0xb2df_1d1d, face: 0xcd89_167a, rest: &[0xdc1f_c815, 0x18c4_12d7, 0x2b13_d4be], own: &[(0x521e_d5d2, Part::Makeup), (0x7b8d_470f, Part::Blush), (0xf113_08d5, Part::Lipstick), (0xb33a_db6b, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Classic Vinewood
            Makeup { stand: 0x912b_5882, face: 0xb8ae_c07a, rest: &[0x0ee5_4b75, 0xa544_de32, 0x21bb_b052], own: &[(0x3c8f_c909, Part::Blush), (0x2b53_f96d, Part::Eyeliner), (0x7bbf_ec76, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Fresh Face
            Makeup { stand: 0x6e64_1428, face: 0xba1b_7378, rest: &[0xa211_f099, 0x9a85_c238, 0x1740_1627], own: &[(0xb854_c3ad, Part::Blush), (0x083a_37e5, Part::Eyeliner), (0x4a1c_4664, Part::Lipstick), (0x4a23_093d, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Rock Star
            Makeup { stand: 0x84ac_4b78, face: 0xcd31_8bac, rest: &[0x21bb_b052], own: &[(0xbb8c_2008, Part::Lipstick), (0xdc8c_5595, Part::Lashes)] }, // Soft Dewy Neutral
            Makeup { stand: 0xee50_91b3, face: 0xf40e_f51f, rest: &[0x21bb_b052], own: &[(0x3e3c_bbde, Part::Eyeliner), (0xdc8c_5595, Part::Lashes)] }, // Everyday
            Makeup { stand: 0x5549_e0bc, face: 0x5549_e0bc, rest: &[], own: &[(0xdc8c_5595, Part::Lashes)] }, // No Makeup
        ],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x062c_9306, Part::Hair), (0x083a_37e5, Part::Eyeliner), (0x2746_07d2, Part::Hair), (0x2b53_f96d, Part::Eyeliner), (0x3331_fb97, Part::Hair),
            (0x3497_8b80, Part::HairColor), (0x37de_f9b8, Part::HairColor), (0x3c8f_c909, Part::Blush), (0x3e3c_bbde, Part::Eyeliner), (0x4a1c_4664, Part::Lipstick), (0x4a23_093d, Part::Eyeshadow),
            (0x521e_d5d2, Part::Makeup), (0x58ed_26d1, Part::Eyeshadow), (0x759d_a82d, Part::Hair), (0x776b_20b8, Part::BrowsColor), (0x7b8d_470f, Part::Blush), (0x7bbf_ec76, Part::Eyeshadow),
            (0xae1a_ac2d, Part::Blush), (0xb33a_db6b, Part::Eyeshadow), (0xb854_c3ad, Part::Blush), (0xbb8c_2008, Part::Lipstick), (0xbfd7_d489, Part::Hair), (0xdc8c_5595, Part::Lashes),
            (0xe7f7_52cb, Part::Hair), (0xec07_21bf, Part::Hair), (0xed03_0e9a, Part::Brows), (0xf113_08d5, Part::Lipstick),
        ],
    },
    // Camila Fuentes
    Looks {
        key: 0xebc26226a6ac6c9e,
        hair: &[
            Hair { stand: 0xd037_834b, own: 0x62fa_ac6d, colour: &[(0x5f9c_6128, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Long Wavy & Choppy Bangs
            Hair { stand: 0x935c_3e48, own: 0x4f8b_73eb, colour: &[(0x3172_6cd6, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Beachy Waves
            Hair { stand: 0x59a0_5b59, own: 0xd0ca_3df5, colour: &[(0x3172_6cd6, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Straight Middle Part Clipped
            Hair { stand: 0x1b4d_bfc8, own: 0x9b19_2bf8, colour: &[(0x8d08_1316, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Long Wavy Side Part
        ],
        makeup: &[
            Makeup { stand: 0x83d2_bdd1, face: 0xb95d_98cb, rest: &[0x1032_ee67, 0xa544_de32, 0x2b13_d4be], own: &[(0x3c8f_c909, Part::Blush), (0x038a_a37c, Part::Lipstick), (0xfc32_6d59, Part::Eyeshadow), (0x9083_1591, Part::Lashes), (0x3638_97d8, Part::Lashes)] }, // Enhanced Everyday
        ],
        beard: &[],
        pieces: &[
            (0x038a_a37c, Part::Lipstick), (0x3172_6cd6, Part::HairColor), (0x3638_97d8, Part::Lashes), (0x39ea_9a83, Part::Lipstick), (0x3c8f_c909, Part::Blush), (0x4a23_093d, Part::Eyeshadow),
            (0x4f8b_73eb, Part::Hair), (0x5f9c_6128, Part::HairColor), (0x62fa_ac6d, Part::Hair), (0x699e_8f41, Part::Eyeliner), (0x776b_20b8, Part::BrowsColor), (0x7b8d_470f, Part::Blush),
            (0x838a_2ab4, Part::Hair), (0x8d08_1316, Part::HairColor), (0x9083_1591, Part::Lashes), (0x9b19_2bf8, Part::Hair), (0xd0ca_3df5, Part::Hair), (0xed03_0e9a, Part::Brows),
            (0xfc32_6d59, Part::Eyeshadow),
        ],
    },
    // Missy
    Looks {
        key: 0xed6158d43a843656,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3638_97d8, Part::Lashes), (0x82a9_c43f, Part::Hair), (0x9d70_208c, Part::HairColor), (0xb233_fc57, Part::Brows),
        ],
    },
    // Lexy
    Looks {
        key: 0xef81c48f4bd40add,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2c95_832e, Part::Lashes), (0x39ea_9a83, Part::Lipstick), (0x4511_408f, Part::Hair), (0x7a55_d8ea, Part::Brows), (0x7b8e_3ec7, Part::HairColor), (0x9fe0_e615, Part::Eyeliner),
            (0xc0ac_8cfa, Part::BrowsColor), (0xebd8_a787, Part::Makeup),
        ],
    },
    // Andy
    Looks {
        key: 0xf2e14bd4fcebb54f,
        hair: &[
            Hair { stand: 0xfa00_b62e, own: 0xd67d_ccd1, colour: &[(0x7d77_9edb, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Bun & Forehead Curl
            Hair { stand: 0xae35_55cf, own: 0x6447_8c1f, colour: &[(0x6450_ef5d, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x776b_20b8, Part::BrowsColor)] }, // Cecilia Chop
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x6447_8c1f, Part::Hair), (0x6450_ef5d, Part::HairColor), (0x6fc9_c623, Part::Lashes), (0x776b_20b8, Part::BrowsColor), (0x7d77_9edb, Part::HairColor), (0x981a_cecb, Part::HairColor),
            (0xa226_ae63, Part::Hair), (0xd67d_ccd1, Part::Hair), (0xed03_0e9a, Part::Brows),
        ],
    },
    // Shirley Baker
    Looks {
        key: 0xf46eb42f183dd48b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4977_cf10, Part::Eyeliner), (0x51f0_8905, Part::Lashes), (0x5334_2544, Part::Hair), (0x7d04_aba1, Part::Makeup), (0x8764_2d5e, Part::HairColor), (0x8e80_0746, Part::Brows),
            (0xe755_93d5, Part::BrowsColor),
        ],
    },
    // Lorena
    Looks {
        key: 0xfa190cf18324a6f2,
        hair: &[
            Hair { stand: 0x79c7_07cf, own: 0xe7f7_52cb, colour: &[(0xc658_913f, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x0a2d_00a2, Part::BrowsColor)] }, // Loose Bun & Stray Curls
            Hair { stand: 0xb85b_7b98, own: 0xb72e_b9d1, colour: &[(0xc658_913f, Part::HairColor), (0xed03_0e9a, Part::Brows), (0x0a2d_00a2, Part::BrowsColor)] }, // Long Curly Ponytail
        ],
        makeup: &[
            Makeup { stand: 0x912b_5882, face: 0xb8ae_c07a, rest: &[0x0ee5_4b75, 0xa544_de32, 0x21bb_b052], own: &[(0x07fa_cf5b, Part::Eyeliner), (0x09b3_8f1f, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Fresh Face
            Makeup { stand: 0x85fd_4e0e, face: 0x4e47_6405, rest: &[0x21bb_b052, 0x4183_c2dd, 0xde1a_a885], own: &[(0x07fa_cf5b, Part::Eyeliner), (0xf68e_791d, Part::Lipstick), (0x09b3_8f1f, Part::Eyeshadow), (0xdc8c_5595, Part::Lashes)] }, // Sleepy Eyes
        ],
        beard: &[],
        pieces: &[
            (0x07fa_cf5b, Part::Eyeliner), (0x09b3_8f1f, Part::Eyeshadow), (0x0a2d_00a2, Part::BrowsColor), (0x1da6_4227, Part::HairColor), (0xb72e_b9d1, Part::Hair), (0xc658_913f, Part::HairColor),
            (0xd67d_ccd1, Part::Hair), (0xdc8c_5595, Part::Lashes), (0xe7f7_52cb, Part::Hair), (0xed03_0e9a, Part::Brows), (0xf68e_791d, Part::Lipstick),
        ],
    },
    // Jada Watts
    Looks {
        key: 0xffc7a298fa5e0088,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5340_12c7, Part::BrowsColor), (0x81ba_8d7b, Part::Lashes), (0x8764_2d5e, Part::HairColor), (0x8e80_0746, Part::Brows), (0xbc0d_6892, Part::Hair),
        ],
    },
];
