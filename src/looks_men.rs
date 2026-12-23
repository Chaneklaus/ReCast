//! Written by tools/gen-looks.py from the game's own looks of each character and Jason's barber (1.0.2.1).
//! Do not edit by hand.
//!
//! 224 men. Besides the default: 40 hairstyles of 27 of them and 25 beards of
//! 19; 0 hairstyles and 10 beards are left out (`LEFT_OUT`).

use crate::looks::{Beard, Hair, Kit, Looks};
use crate::style::Part;

/// The hairstyles of Jason's menus, the mirror's and the barber's. Sorted.
#[rustfmt::skip]
pub static BARBER_HAIR: [u32; 130] = [
    0x02a9_c05c, 0x0666_cda6, 0x0776_d216, 0x07ac_3411, 0x08b6_4701, 0x0ad3_d798, 0x1037_c777, 0x16c2_6e5d, 0x19d1_5847, 0x1a89_f2ea,
    0x1db8_7671, 0x1df8_fc92, 0x1fd1_2783, 0x2049_fb9c, 0x211e_c1b3, 0x2410_0908, 0x25c8_8d91, 0x2800_ef5a, 0x282b_1106, 0x28d0_14d8,
    0x29c6_bda7, 0x2ee7_4408, 0x30d3_1103, 0x30e2_175c, 0x317d_a28b, 0x3454_0d68, 0x3697_b067, 0x3a9d_2ad2, 0x3b76_e107, 0x3cf0_7332,
    0x3f0a_22d4, 0x4337_6406, 0x4340_4776, 0x4471_cc0f, 0x448d_8e9b, 0x450d_4aca, 0x481c_cfc9, 0x4942_4d94, 0x4bcc_dd45, 0x4c4e_cae2,
    0x4d45_ddc3, 0x4dc4_5c70, 0x4fb4_048f, 0x4fdc_ecf8, 0x5042_810f, 0x52aa_6880, 0x5437_de07, 0x55ea_8b7b, 0x56d3_ee57, 0x597b_4e72,
    0x5b0c_7950, 0x5b6e_6ff1, 0x5ff9_f58b, 0x6291_e9e3, 0x6324_c736, 0x63b9_62ee, 0x645a_a814, 0x684b_d597, 0x685f_13e9, 0x6a8a_0aab,
    0x6d1e_e72f, 0x6dec_e159, 0x73dc_9fb7, 0x755e_af1b, 0x78a8_f1d5, 0x7c47_ae26, 0x7d4f_9f5e, 0x89d3_bd7c, 0x8b49_eecc, 0x8bb2_3c23,
    0x8efb_448a, 0x8f30_9024, 0x8fed_d572, 0x90c2_4643, 0x963f_2722, 0x9883_4a42, 0x99b2_e8fc, 0x99f3_dad5, 0x9a08_ddde, 0x9a1f_f76a,
    0xa080_3a27, 0xa0fb_660a, 0xa16f_66bc, 0xa21a_9b35, 0xa405_8799, 0xa4c2_048e, 0xa5b5_0d5c, 0xa5e3_0dc0, 0xab8f_7bdd, 0xab94_5cbe,
    0xae3d_0233, 0xae89_3a57, 0xaef8_b93e, 0xb3d8_a9a3, 0xb54c_9127, 0xb5c4_cb2a, 0xc095_a5d1, 0xc128_c443, 0xc176_c4e7, 0xc254_87c9,
    0xc3ae_c1fa, 0xc3b5_5dbd, 0xc81a_2fcb, 0xc8c8_b6d7, 0xc973_cdf1, 0xcc9f_8ab2, 0xcce8_414e, 0xcf1d_6034, 0xcf53_6098, 0xd4d9_b2d2,
    0xd6b0_b4d1, 0xd710_692a, 0xd7c5_362a, 0xd86e_d7cb, 0xd8c4_d7b9, 0xdb48_8b59, 0xdbf7_cd16, 0xe104_0419, 0xe13b_8318, 0xe2e1_e38b,
    0xe5ac_8e82, 0xe6a5_5669, 0xe77f_53fc, 0xe815_9104, 0xebf1_92e4, 0xedf7_96f8, 0xf002_201b, 0xfbbf_3287, 0xfc9e_bb2e, 0xff09_2f84,
];

/// The hair colours of the barber's. Sorted.
#[rustfmt::skip]
pub static BARBER_COLOR: [u32; 63] = [
    0x0285_1771, 0x02f4_5b60, 0x088f_6611, 0x0900_2d44, 0x1121_b4aa, 0x1184_d696, 0x1264_7b3d, 0x1866_1102, 0x1f08_05bf, 0x22d3_d80e,
    0x2637_07e6, 0x2944_b2bf, 0x3022_59c5, 0x3094_0296, 0x338d_8b6a, 0x36b0_94f3, 0x3cbf_d9b5, 0x41db_fd38, 0x42a9_a6b5, 0x46d9_58d3,
    0x474b_29d9, 0x4807_37a0, 0x4df1_7c18, 0x4ef3_4235, 0x580e_fb3e, 0x58af_07f4, 0x5a3e_1ae1, 0x5a95_76b6, 0x69e7_9daa, 0x6b32_2b61,
    0x6b5d_21de, 0x6e62_4bb7, 0x6eb6_a199, 0x74bf_ad8b, 0x800a_ef08, 0x88f3_b695, 0x8f2d_6608, 0x8f63_638e, 0x9cee_fe09, 0x9eb9_01a1,
    0xa215_192a, 0xb8e9_c6d3, 0xc070_c50c, 0xc8a2_dc68, 0xca00_e972, 0xcab3_fbd3, 0xcbb6_10ee, 0xccf9_5e21, 0xd042_80bc, 0xd085_bcc8,
    0xd682_827d, 0xde12_559e, 0xde15_f555, 0xde67_b66d, 0xe49d_6de7, 0xe6b4_33d3, 0xe82d_c9f9, 0xec17_ada7, 0xec21_f1bd, 0xf173_9e53,
    0xf9eb_6d74, 0xfb56_4b9f, 0xfc48_b3fd,
];

/// The pieces of the barber's beard colours. Sorted.
#[rustfmt::skip]
pub static BARBER_BEARD_COLOR: [u32; 25] = [
    0x10a3_78ae, 0x11ab_0a19, 0x17ac_4f72, 0x1ca0_b427, 0x3097_9494, 0x3821_c17d, 0x458f_434e, 0x4f93_5c6b, 0x515b_c092, 0x55df_024b,
    0x5ac7_2b90, 0x5c4b_22e5, 0x60f8_5e8e, 0x7e92_6c2d, 0x7f23_2e65, 0x83aa_2aea, 0x8997_6e69, 0x8d12_9233, 0x922b_201d, 0x95d3_58b0,
    0xaa2d_3930, 0xcc90_b7fd, 0xd78b_3d56, 0xef63_7836, 0xfe27_ba29,
];

/// The beards of Jason's menus, by item: the pieces of each, and what its length is asked by. Sorted.
#[rustfmt::skip]
pub static BARBER_BEARDS: [Kit; 43] = [
    Kit { item: 0x013d_77f8, main: 0x9ce0_fb76, pieces: &[0x9ce0_fb76] }, // Pencil Mustache
    Kit { item: 0x04bc_fef3, main: 0x77c1_f232, pieces: &[0x5bb6_15ac, 0x77c1_f232, 0xb7b0_70c5] }, // Circle Beard & Goatee
    Kit { item: 0x078c_943a, main: 0x078c_943a, pieces: &[0x5bb6_15ac, 0x7bf3_9ba2] }, // Half Horseshoe Mustache
    Kit { item: 0x0cb6_8ee6, main: 0xc845_a4df, pieces: &[0xc845_a4df] }, // Full Beard & Chin Puff
    Kit { item: 0x1139_9dac, main: 0x046e_b6da, pieces: &[0x046e_b6da, 0xb7b0_70c5] }, // Chevron Woodsprite
    Kit { item: 0x195a_26f5, main: 0xeac6_dd23, pieces: &[0xeac6_dd23] }, // Heavy Growth
    Kit { item: 0x24cd_c4d4, main: 0x77c1_f232, pieces: &[0x5bb6_15ac, 0x6f45_4faf, 0x77c1_f232] }, // Boxed Beard
    Kit { item: 0x33f2_e31e, main: 0x54c2_f03c, pieces: &[0x54c2_f03c] }, // Royale
    Kit { item: 0x34af_6b37, main: 0x34af_6b37, pieces: &[0x5bb6_15ac, 0xdcaa_d31f, 0xdeac_2eb8, 0xe8e5_5d0e] }, // Unkempt Full Beard
    Kit { item: 0x35c8_dfd6, main: 0x29cc_4614, pieces: &[0x29cc_4614] }, // Short Stubble
    Kit { item: 0x4136_07ac, main: 0x24ad_b8c0, pieces: &[0x24ad_b8c0, 0xdeac_2eb8] }, // Unkempt Circle Beard
    Kit { item: 0x4398_7b75, main: 0x6ce0_ddaa, pieces: &[0x6ce0_ddaa] }, // Heavy Stubble
    Kit { item: 0x4f72_20bc, main: 0x4f72_20bc, pieces: &[0x5bb6_15ac, 0x8e22_1f6b] }, // Mutton Chops
    Kit { item: 0x5245_9a07, main: 0xbd52_7351, pieces: &[0xb7b0_70c5, 0xbd52_7351] }, // Chevron Beardstache
    Kit { item: 0x5278_2a30, main: 0x77c1_f232, pieces: &[0x5bb6_15ac, 0x77c1_f232, 0x8e22_1f6b, 0xe8e5_5d0e] }, // Shaped Full Beard
    Kit { item: 0x55b8_3094, main: 0x046e_b6da, pieces: &[0x046e_b6da, 0x5bb6_15ac, 0xe8e5_5d0e] }, // Horseshoe Woodsprite
    Kit { item: 0x6731_42a6, main: 0xca49_803a, pieces: &[0xca49_803a] }, // Chevron Mustache
    Kit { item: 0x699a_d875, main: 0xe771_b938, pieces: &[0x5bb6_15ac, 0xe771_b938, 0xe8e5_5d0e] }, // Lumberjack
    Kit { item: 0x6ee5_e30b, main: 0xaea9_5cf0, pieces: &[0xaea9_5cf0] }, // Tapered Beard
    Kit { item: 0x6f65_5a02, main: 0xbb27_86a7, pieces: &[0xbb27_86a7] }, // Garibaldi
    Kit { item: 0x7b48_71c8, main: 0x24ad_b8c0, pieces: &[0x24ad_b8c0, 0xdcaa_d31f, 0xdeac_2eb8] }, // Woolly Boxed Beard
    Kit { item: 0x7da2_7d1c, main: 0x282c_f3df, pieces: &[0x282c_f3df] }, // Square Goatee
    Kit { item: 0x8806_044f, main: 0x1f9f_4954, pieces: &[0x1f9f_4954] }, // 5 O'Clock Shadow
    Kit { item: 0x8b57_0c29, main: 0xd4d4_a60c, pieces: &[0xd4d4_a60c] }, // Wispy Horseshoe & Growth
    Kit { item: 0x8bf3_19bd, main: 0x8bf3_19bd, pieces: &[0x3afa_90d1, 0x5bb6_15ac] }, // Hipster Mustache
    Kit { item: 0x8c5b_9dda, main: 0x8c5b_9dda, pieces: &[0x5bb6_15ac, 0xdcaa_d31f, 0xe8e5_5d0e] }, // Friendly Mutton Chops
    Kit { item: 0x96ca_28cb, main: 0x96ca_28cb, pieces: &[0x083f_6dc5, 0x5bb6_15ac, 0x7bf3_9ba2] }, // Half Horseshoe & Chin Patch
    Kit { item: 0x96d6_a1f0, main: 0x6527_af78, pieces: &[0x6527_af78] }, // Smart Stubble
    Kit { item: 0x9c1f_ba16, main: 0xf7ca_2b30, pieces: &[0xf7ca_2b30] }, // Van Dyke
    Kit { item: 0xaa57_d686, main: 0x8580_b9d6, pieces: &[0x8580_b9d6] }, // Shaped Stubble
    Kit { item: 0xb0af_6339, main: 0xec4b_d2de, pieces: &[0xcb70_30aa, 0xec4b_d2de] }, // Designer Stubble
    Kit { item: 0xb5a1_60bd, main: 0xa279_3f3a, pieces: &[0xa279_3f3a] }, // Patchy Chevron & Goatee
    Kit { item: 0xb909_73e9, main: 0x6bfb_dc1a, pieces: &[0x6bfb_dc1a] }, // Untrimmed Growth
    Kit { item: 0xba1e_795f, main: 0x223f_669e, pieces: &[0x223f_669e, 0xe8e5_5d0e] }, // Door Knocker
    Kit { item: 0xca30_0f9a, main: 0x8591_ffc8, pieces: &[0x8591_ffc8] }, // ?
    Kit { item: 0xd09f_1c74, main: 0x9ce0_fb76, pieces: &[0x9ce0_fb76, 0xb41b_2c39] }, // Pencil Mustache & Chin Apron
    Kit { item: 0xd125_9691, main: 0xbd52_7351, pieces: &[0xbd52_7351] }, // Light Growth
    Kit { item: 0xd34b_1c10, main: 0x24ad_b8c0, pieces: &[0x24ad_b8c0] }, // Horseshoe & Growth
    Kit { item: 0xd76d_aa15, main: 0x2bae_f245, pieces: &[0x2bae_f245] }, // Yeard
    Kit { item: 0xdf1c_327e, main: 0x7b5b_5658, pieces: &[0x7b5b_5658] }, // Medium Growth
    Kit { item: 0xe219_b9ad, main: 0xe219_b9ad, pieces: &[0x5bb6_15ac, 0x7bf3_9ba2, 0xb41b_2c39] }, // Circle Beard & Growth
    Kit { item: 0xe4eb_c50d, main: 0x6ce0_ddaa, pieces: &[0x6ce0_ddaa, 0xdcaa_d31f, 0xdeac_2eb8] }, // Woolly Full Beard
    Kit { item: 0xeffa_d56f, main: 0x9690_ea0f, pieces: &[0x9690_ea0f] }, // Patchy Horseshoe & Goatee
];

/// The colours of hair and beard that outfits of Jason's own hold. Sorted.
#[rustfmt::skip]
pub static JASONS_COLORS: &[(u32, Part)] = &[
    (0x1d12_3324, Part::BeardColor),
    (0x1e94_0a37, Part::BeardColor),
    (0x24c6_eae6, Part::HairColor),
    (0x8975_fffc, Part::HairColor),
    (0xa25e_b6e9, Part::BeardColor),
    (0xb0d5_2151, Part::BeardColor),
    (0xca00_e972, Part::HairColor),
    (0xdd9a_a7cd, Part::HairColor),
    (0xe323_4c19, Part::HairColor),
    (0xe8c8_0d71, Part::BeardColor),
    (0xeb2b_15fc, Part::BeardColor),
    (0xf9bf_c9be, Part::HairColor),
];

/// The style pieces of Jason's own outfits, each combination there is of them once.
#[rustfmt::skip]
pub static STORY: &[&[(u32, Part)]] = &[
    &[(0x1d12_3324, Part::BeardColor), (0xaa65_0a4e, Part::Beard), (0xca00_e972, Part::HairColor), (0xe2e1_e38b, Part::Hair)],
    &[(0x1e94_0a37, Part::BeardColor), (0x61ee_de34, Part::Beard), (0xa0fb_660a, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x1e94_0a37, Part::BeardColor), (0xa0fb_660a, Part::Hair), (0xca00_e972, Part::HairColor), (0xf96e_f537, Part::Beard)],
    &[(0x1f9f_4954, Part::Beard), (0x6324_c736, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x1f9f_4954, Part::Beard), (0xa0fb_660a, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x1f9f_4954, Part::Beard), (0xca00_e972, Part::HairColor), (0xcce8_414e, Part::Hair)],
    &[(0x24c6_eae6, Part::HairColor), (0xa25e_b6e9, Part::BeardColor), (0xa5d7_a767, Part::Beard), (0xc81a_2fcb, Part::Hair)],
    &[(0x4c4e_cae2, Part::Hair), (0xdd23_6196, Part::Beard)],
    &[(0x6324_c736, Part::Hair), (0x6bfb_dc1a, Part::Beard), (0xca00_e972, Part::HairColor)],
    &[(0x6324_c736, Part::Hair), (0x8580_b9d6, Part::Beard)],
    &[(0x6324_c736, Part::Hair), (0x8580_b9d6, Part::Beard), (0xb0d5_2151, Part::BeardColor), (0xca00_e972, Part::HairColor)],
    &[(0x6324_c736, Part::Hair), (0x8580_b9d6, Part::Beard), (0xca00_e972, Part::HairColor)],
    &[(0x6324_c736, Part::Hair), (0xca00_e972, Part::HairColor), (0xe8c8_0d71, Part::BeardColor), (0xf96e_f537, Part::Beard)],
    &[(0x6bfb_dc1a, Part::Beard), (0xa0fb_660a, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x6bfb_dc1a, Part::Beard), (0xca00_e972, Part::HairColor), (0xe2e1_e38b, Part::Hair)],
    &[(0x84bd_05a4, Part::Hair), (0xe323_4c19, Part::HairColor)],
    &[(0x8580_b9d6, Part::Beard), (0x8e45_b3e6, Part::Hair)],
    &[(0x8580_b9d6, Part::Beard), (0xa0fb_660a, Part::Hair), (0xb0d5_2151, Part::BeardColor), (0xca00_e972, Part::HairColor)],
    &[(0x8580_b9d6, Part::Beard), (0xb0d5_2151, Part::BeardColor)],
    &[(0x8580_b9d6, Part::Beard), (0xb0d5_2151, Part::BeardColor), (0xc81a_2fcb, Part::Hair)],
    &[(0x8580_b9d6, Part::Beard), (0xb0d5_2151, Part::BeardColor), (0xc81a_2fcb, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0x8580_b9d6, Part::Beard), (0xb0d5_2151, Part::BeardColor), (0xc81a_2fcb, Part::Hair), (0xe323_4c19, Part::HairColor)],
    &[(0x8580_b9d6, Part::Beard), (0xb0d5_2151, Part::BeardColor), (0xca00_e972, Part::HairColor), (0xe2e1_e38b, Part::Hair)],
    &[(0x8975_fffc, Part::HairColor), (0x8e45_b3e6, Part::Hair)],
    &[(0xa0fb_660a, Part::Hair)],
    &[(0xa0fb_660a, Part::Hair), (0xca00_e972, Part::HairColor)],
    &[(0xa0fb_660a, Part::Hair), (0xca00_e972, Part::HairColor), (0xe8c8_0d71, Part::BeardColor), (0xf96e_f537, Part::Beard)],
    &[(0xaa65_0a4e, Part::Beard), (0xc81a_2fcb, Part::Hair), (0xca00_e972, Part::HairColor), (0xe8c8_0d71, Part::BeardColor)],
    &[(0xaa65_0a4e, Part::Beard), (0xc81a_2fcb, Part::Hair), (0xca00_e972, Part::HairColor), (0xeb2b_15fc, Part::BeardColor)],
    &[(0xaa65_0a4e, Part::Beard), (0xc81a_2fcb, Part::Hair), (0xeb2b_15fc, Part::BeardColor)],
    &[(0xaa65_0a4e, Part::Beard), (0xca00_e972, Part::HairColor), (0xd03f_4354, Part::Hair), (0xeb2b_15fc, Part::BeardColor)],
    &[(0xaa65_0a4e, Part::Beard), (0xca00_e972, Part::HairColor), (0xe2e1_e38b, Part::Hair), (0xe8c8_0d71, Part::BeardColor)],
    &[(0xb0d5_2151, Part::BeardColor), (0xca00_e972, Part::HairColor), (0xcce8_414e, Part::Hair)],
    &[(0xb0d5_2151, Part::BeardColor), (0xf9b3_548c, Part::Hair), (0xf9bf_c9be, Part::HairColor)],
    &[(0xca00_e972, Part::HairColor), (0xcce8_414e, Part::Hair)],
    &[(0xca00_e972, Part::HairColor), (0xf9b3_548c, Part::Hair)],
    &[(0xdd9a_a7cd, Part::HairColor), (0xee6f_675b, Part::Hair)],
];

/// What of each man's own is not offered, and why, for the log. By key.
#[rustfmt::skip]
pub static LEFT_OUT: [(u64, &str); 16] = [
    (0x1f43afcf42af58b2, "look 1 without a beard (the barber has no such option)"), // burim
    (0x34171362b670a572, "make-up (Jason has no menu of it)"), // justin_tipman
    (0x416789c687bfc390, "look 1 2 without a beard (the barber has no such option)"), // ricky_miller
    (0x62f4988dc9e3215f, "look 10 without a beard (the barber has no such option)"), // yago_jimenez
    (0x78b26fde46360cd8, "make-up (Jason has no menu of it)"), // cal
    (0x7993f6d07473025a, "look 1 without a beard (the barber has no such option)"), // hector_bookie
    (0x7bece0542858499b, "look 28 33 without a beard (the barber has no such option)"), // drequan
    (0x7d5c1964d94f2d9d, "make-up (Jason has no menu of it)"), // abe_gonzales
    (0x7eac36debe2a9a58, "look 1 without a beard (the barber has no such option)"), // savon
    (0xbb8132d80f85861b, "beard 97901d39 (the default's shape in another shade, and the barber has none like it)"), // dj_tipdollaz
    (0xc1719acf71254022, "look 2 without a beard (the barber has no such option)"), // carter_abbott
    (0xc9aae11315f59002, "make-up (Jason has no menu of it)"), // kevin_kueh
    (0xd1bdd587d901b9c0, "look 2 without a beard (the barber has no such option)"), // emilio_rayos
    (0xd3993191eab01790, "make-up (Jason has no menu of it)"), // vinny_capsik
    (0xf096e6b4aad30ec3, "make-up (Jason has no menu of it)"), // kyle
    (0xf912fe88a463c443, "look 1 without a beard (the barber has no such option)"), // thiago
];

/// By key.
#[rustfmt::skip]
pub static ALL: [Looks; 224] = [
    // Royce
    Looks {
        key: 0x0067870d24445e05,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0b1f_610d, Part::BeardColor), (0x223e_94e7, Part::HairColor), (0x8972_64e3, Part::Hair), (0xab69_479f, Part::HairColor), (0xce2f_0e77, Part::Beard),
        ],
    },
    // Luis
    Looks {
        key: 0x014aef1483635512,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x42e0_cd68, Part::Hair), (0x6ce0_ddaa, Part::Beard), (0x8975_fffc, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Jeremy
    Looks {
        key: 0x01ff96cddaa6b347,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3182_b787, Part::Hair), (0xce2f_0e77, Part::Beard), (0xdc92_8f64, Part::HairColor), (0xf97b_b107, Part::BeardColor),
        ],
    },
    // Randy
    Looks {
        key: 0x021677e295606662,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x321b_ac2e, Part::Hair), (0x4e2e_16f1, Part::BeardColor), (0x9d70_208c, Part::HairColor), (0xa9fd_96f8, Part::Beard),
        ],
    },
    // Chester
    Looks {
        key: 0x0273b6861bee4f7b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xa0d7_4240, Part::Hair), (0xad53_2c3b, Part::BeardColor), (0xdc92_8f64, Part::HairColor), (0xf3f5_a5a6, Part::Beard),
        ],
    },
    // Zach
    Looks {
        key: 0x045ac109d9567a91,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x792d_5920, Part::Hair), (0x8764_2d5e, Part::HairColor), (0xe750_0cbd, Part::Beard), (0xf97b_b107, Part::BeardColor), (0xf9f8_13e5, Part::HairColor),
        ],
    },
    // Raul
    Looks {
        key: 0x0520920fdf951443,
        hair: &[
            Hair { stand: 0xab94_5cbe, own: 0x1b7e_8fee, colour: &[(0x87ff_d12c, Part::HairColor)] }, // Undercut Top Knot
            Hair { stand: 0xc8c8_b6d7, own: 0x3a4c_7c6d, colour: &[(0x87ff_d12c, Part::HairColor)] }, // Straight Rear Knot
            Hair { stand: 0x963f_2722, own: 0xc360_cf9a, colour: &[(0x87ff_d12c, Part::HairColor)] }, // Flowing Off-Center Part
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x7b48_71c8, own: &[(0x8b39_1746, Part::Beard), (0xc0b9_c835, Part::BeardColor)] }, // Woolly Boxed Beard
        ],
        pieces: &[
            (0x0721_e081, Part::Beard), (0x1b7e_8fee, Part::Hair), (0x3a4c_7c6d, Part::Hair), (0x87ff_d12c, Part::HairColor), (0x8b39_1746, Part::Beard), (0xc0b9_c835, Part::BeardColor),
            (0xc360_cf9a, Part::Hair), (0xf1ea_bab8, Part::Hair),
        ],
    },
    // Méndez
    Looks {
        key: 0x05e34e142a69ab81,
        hair: &[
            Hair { stand: 0xa21a_9b35, own: 0xc269_dc6e, colour: &[(0x502e_a6a1, Part::HairColor)] }, // Slick Back Ear Tuck
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x502e_a6a1, Part::HairColor), (0x77eb_a192, Part::Beard), (0xc269_dc6e, Part::Hair), (0xf6e8_3af8, Part::BeardColor), (0xfdde_ce5e, Part::Hair),
        ],
    },
    // Gabriel
    Looks {
        key: 0x078cc8019e6f59cc,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1cd0_b5cd, Part::Hair), (0x7c1c_edde, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Dylan Mac
    Looks {
        key: 0x07f303f56853e280,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x3b5f_82c5, Part::Beard), (0xab69_479f, Part::HairColor), (0xcf9d_aedc, Part::Hair), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Nolan Crockett
    Looks {
        key: 0x08e0a12ead79ff7f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1d12_3324, Part::BeardColor), (0x6527_af78, Part::Beard), (0xc51f_fff4, Part::Hair),
        ],
    },
    // Marco
    Looks {
        key: 0x0a231e3cf60fec44,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x03f5_25d9, Part::Beard), (0x0dcf_0488, Part::Hair), (0xab69_479f, Part::HairColor),
        ],
    },
    // Frankie Delight
    Looks {
        key: 0x0a6895fe9887e668,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x51d3_c597, Part::HairColor), (0x9ce0_fb76, Part::Beard), (0xf765_619b, Part::Hair),
        ],
    },
    // Cryptonut
    Looks {
        key: 0x0c11c6fba9c2772e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0387_2713, Part::Hair),
        ],
    },
    // Kordell
    Looks {
        key: 0x0e60896e7de02d39,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x017d_fa7f, Part::Beard), (0x2cfa_b83d, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Dumpster
    Looks {
        key: 0x0f5d064738f8c03e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x88d5_1887, Part::HairColor), (0xca9a_05cb, Part::Hair),
        ],
    },
    // Floyd
    Looks {
        key: 0x0fd35875f1e1407e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0060_72ef, Part::Beard), (0x35aa_3c2d, Part::Hair), (0x4e2e_16f1, Part::BeardColor), (0x9d70_208c, Part::HairColor), (0xf97b_b107, Part::BeardColor),
        ],
    },
    // Big Mike
    Looks {
        key: 0x0feb4e18559aab0e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0b1f_610d, Part::BeardColor), (0xf6da_3b55, Part::Beard),
        ],
    },
    // Cordite Brown
    Looks {
        key: 0x11321b7796ded18d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3da9_6383, Part::Beard), (0xc19c_ac13, Part::Hair),
        ],
    },
    // Santiago
    Looks {
        key: 0x1210d94bbfef7b56,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ac7_65dd, Part::Beard), (0x119f_64e5, Part::Hair), (0xbf66_e44a, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Hitman
    Looks {
        key: 0x1360ae277e105942,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0535_30ba, Part::Hair), (0x29cc_4614, Part::Beard), (0xa023_0adc, Part::HairColor),
        ],
    },
    // Maleek Rivers
    Looks {
        key: 0x1624e1a96e07bb8e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x62cf_44c4, Part::HairColor), (0x9690_ea0f, Part::Beard), (0xbd4f_0a59, Part::Hair), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Delights Bartender
    Looks {
        key: 0x1658efe04ffbad08,
        hair: &[
            Hair { stand: 0xc8c8_b6d7, own: 0x7514_62e3, colour: &[(0x4b81_ed1d, Part::HairColor)] }, // Straight Rear Knot
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1b8f_af37, Part::BeardColor), (0x1f3d_58e4, Part::Beard), (0x321b_ac2e, Part::Hair), (0x4b81_ed1d, Part::HairColor), (0x7514_62e3, Part::Hair),
        ],
    },
    // Dealergoon Joe
    Looks {
        key: 0x16ef8d8fbb7f364e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x223e_94e7, Part::HairColor), (0x8674_f995, Part::BeardColor), (0xab69_479f, Part::HairColor), (0xc51f_fff4, Part::Hair), (0xdf81_8bb1, Part::BeardColor), (0xf79c_3c72, Part::Beard),
        ],
    },
    // Andrew
    Looks {
        key: 0x17660b207fce35ba,
        hair: &[
            Hair { stand: 0x4bcc_dd45, own: 0x002d_51e3, colour: &[(0x9a4e_bb7a, Part::HairColor)] }, // Long Straightened
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x33f2_e31e, own: &[(0x54c2_f03c, Part::Beard), (0xee6d_4508, Part::BeardColor)] }, // Royale
        ],
        pieces: &[
            (0x002d_51e3, Part::Hair), (0x54c2_f03c, Part::Beard), (0x64dc_352e, Part::Hair), (0x9a4e_bb7a, Part::HairColor), (0xe273_2b43, Part::Beard), (0xee6d_4508, Part::BeardColor),
        ],
    },
    // Boobie Ike
    Looks {
        key: 0x1ac332332a7e7c3f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0e47_34dc, Part::HairColor), (0x6b7d_18f7, Part::BeardColor), (0xd151_e3d2, Part::Beard), (0xd31d_5851, Part::Hair),
        ],
    },
    // Jerry Turner
    Looks {
        key: 0x1b40cbe9b70a631b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1cd0_b5cd, Part::Hair), (0x3abd_f0e7, Part::Beard), (0x8674_f995, Part::BeardColor), (0xab69_479f, Part::HairColor),
        ],
    },
    // Dirtycop #2
    Looks {
        key: 0x1bea588acacf75ad,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x5456_16ca, Part::Beard), (0x6450_ef5d, Part::HairColor), (0xceb6_c040, Part::Hair),
        ],
    },
    // Donatello Assistant
    Looks {
        key: 0x1ea232f940b6ca08,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x6527_af78, Part::Beard), (0x944e_36d2, Part::Hair), (0x9a1e_d62c, Part::HairColor),
        ],
    },
    // Burim
    Looks {
        key: 0x1f43afcf42af58b2,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0060_72ef, Part::Beard), (0xce29_eabf, Part::Hair),
        ],
    },
    // Felixtheten
    Looks {
        key: 0x21e1b093672cb59c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x333c_fa2d, Part::Hair), (0xb525_6ed9, Part::HairColor),
        ],
    },
    // Pool Shark
    Looks {
        key: 0x229fc8cadf672d36,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x38e0_f1cd, Part::HairColor), (0x7c1c_edde, Part::Beard), (0x9587_be83, Part::Hair), (0xf0c8_e532, Part::BeardColor),
        ],
    },
    // Mike Jimenez
    Looks {
        key: 0x22ec86050bbf5e5d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4ad5_82bc, Part::HairColor), (0xb9f1_c1f6, Part::Hair),
        ],
    },
    // DJ Pretzel
    Looks {
        key: 0x23a7832683914ddc,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x29cc_4614, Part::Beard), (0x333c_fa2d, Part::Hair), (0x4b81_ed1d, Part::HairColor),
        ],
    },
    // Dodo Steve
    Looks {
        key: 0x2b0c04be04a78598,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5c92_b3ba, Part::BeardColor), (0x74aa_0218, Part::HairColor), (0x9690_ea0f, Part::Beard), (0xf124_efa8, Part::Hair),
        ],
    },
    // Bert
    Looks {
        key: 0x2b7c732faac1d224,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1d12_3324, Part::BeardColor), (0xa0d7_4240, Part::Hair), (0xc658_913f, Part::HairColor), (0xd4d4_a60c, Part::Beard), (0xef37_4419, Part::HairColor), (0xf97b_b107, Part::BeardColor),
        ],
    },
    // Construction Boss
    Looks {
        key: 0x2bebcc7a03e6177a,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0x195a_26f5, own: &[(0x282c_f3df, Part::Beard), (0x5f0f_249f, Part::Beard), (0xdf81_8bb1, Part::BeardColor), (0x357b_e307, Part::BeardColor)] }, // Heavy Growth
        ],
        pieces: &[
            (0x1bf8_68f5, Part::Hair), (0x282c_f3df, Part::Beard), (0x357b_e307, Part::BeardColor), (0x5f0f_249f, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Jackson Strap
    Looks {
        key: 0x2e4f667a9d1b7dfa,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4ad5_82bc, Part::HairColor), (0x7790_53ff, Part::Hair),
        ],
    },
    // The Destroyer
    Looks {
        key: 0x313134f362f52afe,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0796_bbb2, Part::Beard), (0x6d0c_d71a, Part::Hair),
        ],
    },
    // Mario The Dancer
    Looks {
        key: 0x319748de90ce237c,
        hair: &[
            Hair { stand: 0x755e_af1b, own: 0xa5c8_5c7e, colour: &[(0x0f5a_6f23, Part::HairColor)] }, // High Fade Side Swept
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x41d0_8eb7, Part::Hair), (0x8674_f995, Part::BeardColor), (0xa5c8_5c7e, Part::Hair), (0xce2f_0e77, Part::Beard),
        ],
    },
    // Cass
    Looks {
        key: 0x326c6b5ffbc242a2,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x7348_fd6e, Part::Hair), (0x74aa_0218, Part::HairColor),
        ],
    },
    // Justin Tipman
    Looks {
        key: 0x34171362b670a572,
        hair: &[
            Hair { stand: 0x8b49_eecc, own: 0x15be_4b4a, colour: &[(0x02f4_5b60, Part::HairColor)] }, // Light Blonde Wavy Spikes
            Hair { stand: 0x1db8_7671, own: 0x7e95_56c5, colour: &[] }, // Buzz Cut
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x02f4_5b60, Part::HairColor), (0x15be_4b4a, Part::Hair), (0x1a39_85c4, Part::HairColor), (0x1f9f_4954, Part::Beard), (0x328f_a8b8, Part::Hair), (0x7e95_56c5, Part::Hair),
            (0xe408_d649, Part::BeardColor),
        ],
    },
    // Jeremy #2
    Looks {
        key: 0x3540f0744e04d1e1,
        hair: &[
            Hair { stand: 0xa16f_66bc, own: 0x2e3c_75eb, colour: &[(0x52e0_faa5, Part::HairColor)] }, // Tied Box Braids
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2e3c_75eb, Part::Hair), (0x46f9_a75f, Part::Hair), (0x52e0_faa5, Part::HairColor), (0x8196_da4d, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Jimmy Speargunguy
    Looks {
        key: 0x35876c80fdfd1d3b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x7f43_cf2a, Part::Hair), (0x8c39_328b, Part::Beard), (0x9c29_08bd, Part::HairColor), (0xf887_f43c, Part::BeardColor),
        ],
    },
    // Sandy
    Looks {
        key: 0x3746f6d0a9f151e2,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x9d70_208c, Part::HairColor), (0xa26a_965b, Part::Hair),
        ],
    },
    // Facetat
    Looks {
        key: 0x3a0c8caa6d5f5243,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x9ce0_fb76, Part::Beard), (0xab69_479f, Part::HairColor), (0xb0d5_2151, Part::BeardColor), (0xf15c_7e3b, Part::Hair),
        ],
    },
    // Freddie
    Looks {
        key: 0x3c19dc56336ca738,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3b5f_82c5, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Jimmy De Santa
    Looks {
        key: 0x3c8873a0accdab46,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3abd_f0e7, Part::Beard), (0x9469_3412, Part::BeardColor), (0xee6f_675b, Part::Hair), (0xef37_4419, Part::HairColor),
        ],
    },
    // Artim
    Looks {
        key: 0x3e0fb17676e56192,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xac0c_f1b6, Part::Hair), (0xf5c7_4a48, Part::Beard),
        ],
    },
    // Merman
    Looks {
        key: 0x3f6f7ec69874889a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5eaa_442e, Part::Hair), (0x74aa_0218, Part::HairColor), (0x8c39_328b, Part::Beard), (0x993d_e1f4, Part::BeardColor),
        ],
    },
    // Bledar
    Looks {
        key: 0x40be76d2b3922bdb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2a47_de63, Part::HairColor), (0x589b_1de2, Part::BeardColor), (0x7c1c_edde, Part::Beard), (0xe461_8358, Part::Hair),
        ],
    },
    // Ricky
    Looks {
        key: 0x416789c687bfc390,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x121e_4c56, Part::Beard), (0x814e_4530, Part::Hair), (0xdf81_8bb1, Part::BeardColor), (0xeb76_2d2b, Part::HairColor),
        ],
    },
    // Santiago #2
    Looks {
        key: 0x426320035851f59a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ac7_65dd, Part::Beard), (0x119f_64e5, Part::Hair), (0xbf66_e44a, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Todd Bancroft
    Looks {
        key: 0x44b2f41fddb4734b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5eaa_442e, Part::Hair), (0x7d42_1a7b, Part::HairColor), (0xb5e4_7121, Part::BeardColor), (0xc51a_de75, Part::Beard),
        ],
    },
    // Terro
    Looks {
        key: 0x4568010501d960a9,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3182_b787, Part::Hair), (0xab69_479f, Part::HairColor),
        ],
    },
    // Y Valet Svr
    Looks {
        key: 0x45786d24edab10d3,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0387_2713, Part::Hair), (0x0b1f_610d, Part::BeardColor), (0x1071_ee71, Part::Beard), (0xab69_479f, Part::HairColor),
        ],
    },
    // Yasmani Cabrera
    Looks {
        key: 0x473b27cb891444ac,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f3d_58e4, Part::Beard), (0x589b_1de2, Part::BeardColor), (0xab69_479f, Part::HairColor), (0xc51f_fff4, Part::Hair),
        ],
    },
    // Club VIP Guest
    Looks {
        key: 0x4754418711b410c1,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xdf81_8bb1, Part::BeardColor), (0xec60_a18c, Part::Beard),
        ],
    },
    // The Hitman
    Looks {
        key: 0x47552309e06e00eb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[],
    },
    // Andrew Node
    Looks {
        key: 0x479c8a2eaccfea5b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5849_3b33, Part::HairColor), (0x64dc_352e, Part::Hair),
        ],
    },
    // Delights Club DJ
    Looks {
        key: 0x4a7dc1c221686fa7,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1d12_3324, Part::BeardColor), (0x24ad_b8c0, Part::Beard), (0xd2da_eed4, Part::Hair), (0xdc92_8f64, Part::HairColor),
        ],
    },
    // Tal Kb
    Looks {
        key: 0x4b5b3483dc519808,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x6527_af78, Part::Beard), (0xc19c_ac13, Part::Hair),
        ],
    },
    // Tal Bu
    Looks {
        key: 0x4c705a0ab29a91ff,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4f04_b723, Part::Hair), (0xb525_6ed9, Part::HairColor),
        ],
    },
    // Beau
    Looks {
        key: 0x4cbcefed00b8e852,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x28e2_2ab5, Part::Hair), (0x9a1e_d62c, Part::HairColor), (0xa48e_a7d8, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Elonzo
    Looks {
        key: 0x4fe4325a8e0ee0a4,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x589b_1de2, Part::BeardColor), (0xa5d7_a767, Part::Beard), (0xab69_479f, Part::HairColor), (0xc55c_4b62, Part::Hair),
        ],
    },
    // Marv
    Looks {
        key: 0x514ac8cd0e5a255b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x121e_4c56, Part::Beard), (0x529d_2795, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Nate
    Looks {
        key: 0x51bb15fe764813b4,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x20fd_bba2, Part::HairColor), (0x5c92_b3ba, Part::BeardColor), (0x77fa_5683, Part::Hair), (0xff9a_373b, Part::Beard),
        ],
    },
    // Enrique Romero
    Looks {
        key: 0x56788e205efa6c5b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x170d_3f15, Part::BeardColor), (0x321b_ac2e, Part::Hair), (0x6c82_6435, Part::HairColor), (0xf7ca_2b30, Part::Beard),
        ],
    },
    // Tal DJ Bd
    Looks {
        key: 0x5780abbeb2542bd8,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ca8_3c85, Part::Beard), (0x1b8f_af37, Part::BeardColor), (0x1cd0_b5cd, Part::Hair),
        ],
    },
    // RunThaGauntlet
    Looks {
        key: 0x584eaea2d799d824,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1210_7937, Part::Hair), (0xdf81_8bb1, Part::BeardColor), (0xe6fd_66bd, Part::HairColor), (0xec54_16fc, Part::Beard),
        ],
    },
    // Bar Aviator2
    Looks {
        key: 0x5c2b66c1bc284e40,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0d89_aa50, Part::Beard), (0x1cd0_b5cd, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Roman Olson
    Looks {
        key: 0x5c5d85649d68d72e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ac7_65dd, Part::Beard), (0x5f9c_6128, Part::HairColor), (0xc51f_fff4, Part::Hair), (0xf2be_73b4, Part::BeardColor),
        ],
    },
    // Tyrone Havenall
    Looks {
        key: 0x5cfafd8af4307f63,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1b8f_af37, Part::BeardColor), (0x2dcf_ac58, Part::Hair), (0x4ad5_82bc, Part::HairColor), (0x5397_e557, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Tub Drummer
    Looks {
        key: 0x5d4cc92cff530693,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x46f9_a75f, Part::Hair), (0x5397_e557, Part::Beard), (0x589b_1de2, Part::BeardColor), (0x8764_2d5e, Part::HairColor),
        ],
    },
    // Lavaughn
    Looks {
        key: 0x5d695ad7fa3bd255,
        hair: &[
            Hair { stand: 0xa16f_66bc, own: 0x72b5_a434, colour: &[(0xab69_479f, Part::HairColor)] }, // Tied Box Braids
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x72b5_a434, Part::Hair), (0x872f_1ef4, Part::Hair), (0xab69_479f, Part::HairColor),
        ],
    },
    // Homeowner
    Looks {
        key: 0x5ebd679a8f559a8b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1ecd_26a1, Part::Hair), (0x589b_1de2, Part::BeardColor), (0x6527_af78, Part::Beard), (0x8975_fffc, Part::HairColor),
        ],
    },
    // Tyrone Russo
    Looks {
        key: 0x62052ce2a2e08b1c,
        hair: &[
            Hair { stand: 0x99f3_dad5, own: 0xfa5f_9f65, colour: &[] }, // Shaggy Rock Star
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1e99_e61f, Part::BeardColor), (0x282c_f3df, Part::Beard), (0x94f0_6db8, Part::HairColor), (0xb431_271b, Part::BeardColor), (0xb5ac_433d, Part::Hair), (0xdc28_6886, Part::HairColor),
            (0xfa5f_9f65, Part::Hair),
        ],
    },
    // Skinny
    Looks {
        key: 0x62318d82e9889b89,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1474_72b5, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor), (0xe750_0cbd, Part::Beard),
        ],
    },
    // Lucia Dad
    Looks {
        key: 0x62c9fb89039f1429,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0b1f_610d, Part::BeardColor), (0x9a4e_bb7a, Part::HairColor), (0x9d63_a2c2, Part::Beard), (0xd0be_3137, Part::Hair),
        ],
    },
    // Yago
    Looks {
        key: 0x62f4988dc9e3215f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1bf8_68f5, Part::Hair), (0x54c2_f03c, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Percy
    Looks {
        key: 0x643cbe8adddc9c02,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x145d_423c, Part::Hair), (0x1da6_4227, Part::HairColor), (0x29cc_4614, Part::Beard), (0x4ade_7de9, Part::BeardColor),
        ],
    },
    // Buck Wilder
    Looks {
        key: 0x665aa07977360262,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x321b_ac2e, Part::Hair), (0x5fee_e44b, Part::Beard), (0xd070_f933, Part::BeardColor), (0xeb76_2d2b, Part::HairColor),
        ],
    },
    // Lucky The Dancer
    Looks {
        key: 0x67bdb9cc6a2f38bd,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0xe987_2b89, Part::Hair),
        ],
    },
    // Theimmigrator
    Looks {
        key: 0x68eb4cbe3033b00f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x119d_2204, Part::Beard), (0xdf81_8bb1, Part::BeardColor), (0xf8f5_eee7, Part::Hair),
        ],
    },
    // Theo
    Looks {
        key: 0x693d0f612e97a026,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0dcf_0488, Part::Hair), (0x5397_e557, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Jose Bermudez
    Looks {
        key: 0x6a562fc9f3674628,
        hair: &[
            Hair { stand: 0x5b6e_6ff1, own: 0x04c7_19b1, colour: &[(0x502e_a6a1, Part::HairColor)] }, // Undercut Slick Back
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x013d_77f8, own: &[(0x9ce0_fb76, Part::Beard), (0x1baf_0481, Part::BeardColor)] }, // Pencil Mustache
        ],
        pieces: &[
            (0x04c7_19b1, Part::Hair), (0x1baf_0481, Part::BeardColor), (0x502e_a6a1, Part::HairColor), (0x9ce0_fb76, Part::Beard), (0xa9fd_96f8, Part::Beard), (0xc749_fd49, Part::Hair),
        ],
    },
    // Sam the Bookie
    Looks {
        key: 0x6b9599b1bfd25c45,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3dba_822c, Part::Beard), (0x4db2_29af, Part::HairColor), (0x4e2e_16f1, Part::BeardColor), (0x6ced_0465, Part::Hair),
        ],
    },
    // Tal DJ Sj
    Looks {
        key: 0x6c0884daf00c83f0,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x52e0_faa5, Part::HairColor), (0x6405_df20, Part::Hair), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Manuel
    Looks {
        key: 0x6fbcd3781c5fd4d0,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x282c_f3df, Part::Beard), (0x5141_2d98, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Kd
    Looks {
        key: 0x73daf6954737f08f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x54c2_f03c, Part::Beard), (0x814e_4530, Part::Hair), (0x8674_f995, Part::BeardColor), (0xa8f6_4e35, Part::HairColor), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Andre
    Looks {
        key: 0x741252ef75311613,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x69e7_9daa, Part::HairColor), (0x6ca5_88c4, Part::BeardColor), (0xf378_c51c, Part::Hair),
        ],
    },
    // Florencio
    Looks {
        key: 0x74dc65cfc258be43,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x589b_1de2, Part::BeardColor), (0x74aa_0218, Part::HairColor), (0xc269_dc6e, Part::Hair),
        ],
    },
    // Bar Dancer
    Looks {
        key: 0x7591e3692bc9a4f6,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5c55_e5c7, Part::BeardColor), (0x9cbf_4241, Part::BeardColor), (0xc749_fd49, Part::Hair), (0xe572_51c0, Part::HairColor), (0xf79c_3c72, Part::Beard),
        ],
    },
    // Wyman
    Looks {
        key: 0x76596606902da9b0,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0xa76d_ef61, Part::Hair), (0xc45d_0502, Part::HairColor),
        ],
    },
    // Moses Watkins
    Looks {
        key: 0x76c91ba0f5379a32,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0dcf_0488, Part::Hair), (0x3b5f_82c5, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Kent Paul
    Looks {
        key: 0x7836e06db44b1c9a,
        hair: &[
            Hair { stand: 0xd7c5_362a, own: 0xee69_05b2, colour: &[(0x51d3_c597, Part::HairColor)] }, // Surf Center Part
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x51d3_c597, Part::HairColor), (0xee69_05b2, Part::Hair),
        ],
    },
    // Little Sal
    Looks {
        key: 0x78b204605ba13d15,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4a66_41bf, Part::HairColor), (0x4c31_d634, Part::BeardColor), (0x89c1_f325, Part::Beard), (0x9e06_ea51, Part::Hair),
        ],
    },
    // Cal
    Looks {
        key: 0x78b26fde46360cd8,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0x7b48_71c8, own: &[(0x505e_2cdc, Part::Beard), (0xeb2c_1468, Part::BeardColor)] }, // Woolly Boxed Beard
        ],
        pieces: &[
            (0x0663_3054, Part::Beard), (0x3012_6b6f, Part::BeardColor), (0x4fd4_2898, Part::Hair), (0x505e_2cdc, Part::Beard), (0xa9c3_587e, Part::HairColor), (0xeb2c_1468, Part::BeardColor),
        ],
    },
    // Aussie
    Looks {
        key: 0x78b503738907ce36,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x7d42_1a7b, Part::HairColor), (0xb5e4_7121, Part::BeardColor), (0xd7a7_c922, Part::Beard), (0xfdde_ce5e, Part::Hair),
        ],
    },
    // Hector Bookie
    Looks {
        key: 0x7993f6d07473025a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0060_72ef, Part::Beard), (0xab69_479f, Part::HairColor), (0xbd1d_88db, Part::Hair), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Dre'Quan
    Looks {
        key: 0x7bece0542858499b,
        hair: &[
            Hair { stand: 0x1037_c777, own: 0x6927_14cf, colour: &[(0xab69_479f, Part::HairColor)] }, // Beaded Cornrows Fade
            Hair { stand: 0x6d1e_e72f, own: 0x1baf_c1ee, colour: &[(0xab69_479f, Part::HairColor)] }, // Braided Cornrows
            Hair { stand: 0x8f30_9024, own: 0xdbdf_b089, colour: &[] }, // Tousled Caesar Cut
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1baf_c1ee, Part::Hair), (0x3866_7aa0, Part::HairColor), (0x589b_1de2, Part::BeardColor), (0x6927_14cf, Part::Hair), (0xab69_479f, Part::HairColor), (0xbfe8_c7d1, Part::Hair),
            (0xdbdf_b089, Part::Hair), (0xdf81_8bb1, Part::BeardColor), (0xf913_0397, Part::Beard),
        ],
    },
    // Abe
    Looks {
        key: 0x7d5c1964d94f2d9d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5397_e557, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor), (0xfae9_4647, Part::Hair),
        ],
    },
    // Savon
    Looks {
        key: 0x7eac36debe2a9a58,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x121e_4c56, Part::Beard), (0xab69_479f, Part::HairColor), (0xc51f_fff4, Part::Hair), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Danny
    Looks {
        key: 0x7fc4f554eaf56172,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x220b_c69c, Part::Hair), (0x502e_a6a1, Part::HairColor), (0xdf81_8bb1, Part::BeardColor), (0xf201_ec08, Part::Beard),
        ],
    },
    // Kamal
    Looks {
        key: 0x7fce5acd0ea927b3,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x223e_94e7, Part::HairColor), (0x589b_1de2, Part::BeardColor), (0x8674_f995, Part::BeardColor), (0x9d63_a2c2, Part::Beard), (0xdbdf_b089, Part::Hair), (0xdc92_8f64, Part::HairColor),
        ],
    },
    // Raymond
    Looks {
        key: 0x802a4242f58999e5,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x44d0_89db, Part::Hair), (0x8674_f995, Part::BeardColor), (0x9690_ea0f, Part::Beard), (0xdc92_8f64, Part::HairColor),
        ],
    },
    // Bones
    Looks {
        key: 0x80a5a1f395cfdb51,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[],
    },
    // Omar
    Looks {
        key: 0x81379303f4ecadd1,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x8975_fffc, Part::HairColor), (0xd818_47f9, Part::Hair),
        ],
    },
    // Catfish
    Looks {
        key: 0x81d06b37b96821f6,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x9790_1d39, Part::Beard), (0xaf88_3635, Part::Hair), (0xe064_abca, Part::HairColor), (0xec1c_d8a7, Part::BeardColor),
        ],
    },
    // Alex
    Looks {
        key: 0x82c9b1297f82b78f,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0xb5a1_60bd, own: &[(0x1f9f_4954, Part::Beard), (0xa279_3f3a, Part::Beard), (0xdf81_8bb1, Part::BeardColor), (0x357b_e307, Part::BeardColor)] }, // Patchy Chevron & Goatee
        ],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x28e2_2ab5, Part::Hair), (0x357b_e307, Part::BeardColor), (0x74aa_0218, Part::HairColor), (0xa279_3f3a, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Donnie
    Looks {
        key: 0x83f67ab793458094,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0x6731_42a6, own: &[(0x1283_fab9, Part::Beard)] }, // Chevron Mustache
        ],
        pieces: &[
            (0x0457_5e64, Part::Beard), (0x1283_fab9, Part::Beard), (0x18da_e6d3, Part::BeardColor), (0x6450_ef5d, Part::HairColor), (0xa05d_215a, Part::Hair), (0xf2be_73b4, Part::BeardColor),
        ],
    },
    // Phil Jr
    Looks {
        key: 0x862a1f6fa33996df,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5456_16ca, Part::Beard), (0x6450_ef5d, Part::HairColor), (0xceb6_c040, Part::Hair), (0xeb2c_1468, Part::BeardColor),
        ],
    },
    // Sweat Juicy
    Looks {
        key: 0x866af8fdd10eb866,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x09df_3d80, Part::BeardColor), (0x2994_fdeb, Part::Hair), (0xb525_6ed9, Part::HairColor), (0xeb82_4c42, Part::Beard),
        ],
    },
    // Gustavo
    Looks {
        key: 0x89a812a4b73af802,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3182_b787, Part::Hair), (0xab69_479f, Part::HairColor), (0xc51a_de75, Part::Beard), (0xf6e8_3af8, Part::BeardColor),
        ],
    },
    // Dr. Bill
    Looks {
        key: 0x89a8c70fdd1586b4,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x36dd_8a28, Part::Hair), (0x502e_a6a1, Part::HairColor), (0xa5d7_a767, Part::Beard), (0xf6e8_3af8, Part::BeardColor),
        ],
    },
    // The President
    Looks {
        key: 0x8a44009e1f112be0,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0a52_c3f4, Part::Hair), (0x502e_a6a1, Part::HairColor),
        ],
    },
    // Andrés
    Looks {
        key: 0x8a7a70e96c6f56a8,
        hair: &[
            Hair { stand: 0x4340_4776, own: 0xa0d7_4240, colour: &[(0x52e0_faa5, Part::HairColor)] }, // Shaggy Mullet
            Hair { stand: 0x3cf0_7332, own: 0xda05_112c, colour: &[(0x2a47_de63, Part::HairColor)] }, // Backswept Spiky
            Hair { stand: 0xc81a_2fcb, own: 0xb722_7256, colour: &[(0xc658_913f, Part::HairColor)] }, // Long Slick Back
            Hair { stand: 0x4bcc_dd45, own: 0x2a1b_b5e6, colour: &[(0xc658_913f, Part::HairColor)] }, // Long Straightened
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x013d_77f8, own: &[(0x0d89_aa50, Part::Beard)] }, // Pencil Mustache
            Beard { stand: 0x195a_26f5, own: &[(0xc768_ba2d, Part::Beard)] }, // Heavy Growth
            Beard { stand: 0x24cd_c4d4, own: &[(0x36e0_cee5, Part::Beard), (0x1b8f_af37, Part::BeardColor)] }, // Boxed Beard
            Beard { stand: 0x96d6_a1f0, own: &[(0xad47_cbfb, Part::Beard), (0x1b8f_af37, Part::BeardColor)] }, // Smart Stubble
        ],
        pieces: &[
            (0x0d89_aa50, Part::Beard), (0x1b8f_af37, Part::BeardColor), (0x28eb_ea90, Part::HairColor), (0x2a1b_b5e6, Part::Hair), (0x2a47_de63, Part::HairColor), (0x36e0_cee5, Part::Beard),
            (0x52e0_faa5, Part::HairColor), (0x860f_28c2, Part::Beard), (0xa0d7_4240, Part::Hair), (0xad47_cbfb, Part::Beard), (0xb722_7256, Part::Hair), (0xc658_913f, Part::HairColor),
            (0xc768_ba2d, Part::Beard), (0xd54e_7d3e, Part::Hair), (0xda05_112c, Part::Hair),
        ],
    },
    // Fabien Larouche
    Looks {
        key: 0x8af7967d74b6ec24,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3a4c_7c6d, Part::Hair), (0xdca4_8b1a, Part::HairColor),
        ],
    },
    // Rocky
    Looks {
        key: 0x8c3490ccb950faaf,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4a34_b485, Part::Hair),
        ],
    },
    // Dr Ray Dangelo
    Looks {
        key: 0x8d3c013202ae605d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x9aa1_c6e6, Part::Beard), (0xc51f_fff4, Part::Hair),
        ],
    },
    // Erjon
    Looks {
        key: 0x8d5daf70f32cac46,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1474_72b5, Part::Hair), (0x1f3d_58e4, Part::Beard), (0x589b_1de2, Part::BeardColor), (0x5d43_dcd8, Part::HairColor),
        ],
    },
    // Fabi
    Looks {
        key: 0x8d6042705e8add98,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4522_5f28, Part::HairColor), (0xe461_8358, Part::Hair),
        ],
    },
    // Jeff
    Looks {
        key: 0x8d8ead865b4f77ad,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0xd76d_aa15, own: &[(0x8430_6e5f, Part::Beard), (0xc421_bd5e, Part::BeardColor)] }, // Yeard
        ],
        pieces: &[
            (0x3a4c_7c6d, Part::Hair), (0x74d2_eeff, Part::BeardColor), (0x8430_6e5f, Part::Beard), (0xaea9_5cf0, Part::Beard), (0xc421_bd5e, Part::BeardColor), (0xc439_a869, Part::HairColor),
            (0xd66b_4ccc, Part::HairColor),
        ],
    },
    // Santino
    Looks {
        key: 0x8f229052dc6956c0,
        hair: &[
            Hair { stand: 0xab94_5cbe, own: 0x28e2_2ab5, colour: &[(0xb525_6ed9, Part::HairColor)] }, // Undercut Top Knot
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x28e2_2ab5, Part::Hair), (0x357b_e307, Part::BeardColor), (0x916a_c881, Part::Hair), (0xb525_6ed9, Part::HairColor),
        ],
    },
    // Papa Audacity
    Looks {
        key: 0x8f452476fe52d30e,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[],
    },
    // Hank
    Looks {
        key: 0x9011e026190e714d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x7775_4091, Part::BeardColor), (0x9643_4829, Part::Beard), (0xc70f_3682, Part::Hair), (0xdca4_8b1a, Part::HairColor),
        ],
    },
    // Joe Lannuzzi
    Looks {
        key: 0x90c2e5675897ee6a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xb354_5ff2, Part::Hair),
        ],
    },
    // Wax
    Looks {
        key: 0x91c022b6a00aaf95,
        hair: &[
            Hair { stand: 0xcce8_414e, own: 0x2dcf_ac58, colour: &[(0x0f5a_6f23, Part::HairColor)] }, // Induction Cut
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x6ee5_e30b, own: &[(0x3b5f_82c5, Part::Beard), (0x589b_1de2, Part::BeardColor)] }, // Tapered Beard
        ],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x180c_250c, Part::Beard), (0x2dcf_ac58, Part::Hair), (0x3b5f_82c5, Part::Beard), (0x589b_1de2, Part::BeardColor), (0x6464_86f0, Part::Beard),
            (0x6813_2566, Part::Hair), (0xab69_479f, Part::HairColor),
        ],
    },
    // Dobbs
    Looks {
        key: 0x92279ad0cdcf18f0,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1ada_c792, Part::Beard), (0x3a8a_3b0b, Part::Hair), (0x9144_0f9c, Part::BeardColor), (0xa8f6_4e35, Part::HairColor),
        ],
    },
    // Pisswasser Nein
    Looks {
        key: 0x932f1943f1af2247,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0387_2713, Part::Hair),
        ],
    },
    // Bush
    Looks {
        key: 0x93953b7a07999c07,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x5397_e557, Part::Beard), (0xc51f_fff4, Part::Hair),
        ],
    },
    // Kenny Brewster
    Looks {
        key: 0x96d3ea1d9b866484,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3a06_ad94, Part::BeardColor), (0x4b81_ed1d, Part::HairColor), (0x916a_c881, Part::Hair), (0xca49_803a, Part::Beard),
        ],
    },
    // Delights Bouncer
    Looks {
        key: 0x96d92d9f2d39d637,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3b58_6fb0, Part::BeardColor), (0x4935_95fe, Part::Hair), (0x4ad5_82bc, Part::HairColor), (0xc845_a4df, Part::Beard),
        ],
    },
    // Dunk
    Looks {
        key: 0x9778d5251724f0bc,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x54c2_f03c, Part::Beard), (0x5d6f_a9ce, Part::HairColor), (0x8674_f995, Part::BeardColor), (0xa2c5_be0e, Part::Hair),
        ],
    },
    // Chester #2
    Looks {
        key: 0x979140b54d3c357b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x04c7_19b1, Part::Hair), (0x38e0_f1cd, Part::HairColor), (0xc768_ba2d, Part::Beard), (0xe19e_46dd, Part::BeardColor),
        ],
    },
    // Lance The Dancer
    Looks {
        key: 0x97eb860b08d7bfb4,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x118a_c349, Part::Hair), (0x391f_c25f, Part::HairColor),
        ],
    },
    // Cameron
    Looks {
        key: 0x9848b1fdd0fe7391,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1589_d1b8, Part::HairColor), (0x357b_e307, Part::BeardColor), (0x4ad5_82bc, Part::HairColor), (0x9587_be83, Part::Hair), (0xa279_3f3a, Part::Beard), (0xec70_6d15, Part::BeardColor),
        ],
    },
    // Benicio
    Looks {
        key: 0x9a81fc5197334865,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xa1ad_efab, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor), (0xf62e_4ddb, Part::Beard),
        ],
    },
    // Cal Brother In Law
    Looks {
        key: 0x9c18ac3738b41760,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x36dd_8a28, Part::Hair), (0x5bb6_15ac, Part::Beard), (0xf747_aead, Part::HairColor),
        ],
    },
    // Beelzebub
    Looks {
        key: 0x9cba6e69c5500518,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x321b_ac2e, Part::Hair), (0x9690_ea0f, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Marcel
    Looks {
        key: 0x9e284887cdd94a13,
        hair: &[
            Hair { stand: 0xa16f_66bc, own: 0x2349_f3ac, colour: &[(0x74aa_0218, Part::HairColor)] }, // Tied Box Braids
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x6ee5_e30b, own: &[(0xf6da_3b55, Part::Beard), (0xdf81_8bb1, Part::BeardColor)] }, // Tapered Beard
        ],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x121e_4c56, Part::Beard), (0x2349_f3ac, Part::Hair), (0x589b_1de2, Part::BeardColor), (0x74aa_0218, Part::HairColor), (0x814e_4530, Part::Hair),
            (0xdf81_8bb1, Part::BeardColor), (0xf6da_3b55, Part::Beard),
        ],
    },
    // Brian Bradley
    Looks {
        key: 0x9e6ea7cb5629a1d7,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x04c7_19b1, Part::Hair), (0x18da_e6d3, Part::BeardColor), (0x1ada_c792, Part::Beard), (0xab69_479f, Part::HairColor),
        ],
    },
    // Dealergoon Milton
    Looks {
        key: 0x9f1ea99d70037edb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3182_b787, Part::Hair), (0xab69_479f, Part::HairColor),
        ],
    },
    // Donatello Lambrini
    Looks {
        key: 0x9fc8a0398122a316,
        hair: &[
            Hair { stand: 0xe2e1_e38b, own: 0x9b35_22ec, colour: &[(0x6450_ef5d, Part::HairColor)] }, // Shaggy Side Fringe
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x6450_ef5d, Part::HairColor), (0x9b35_22ec, Part::Hair), (0xa279_3f3a, Part::Beard), (0xb622_e0b0, Part::Hair), (0xf2be_73b4, Part::BeardColor),
        ],
    },
    // Francisco
    Looks {
        key: 0xa09a5736adfbf1cc,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3abd_f0e7, Part::Beard), (0xd109_b648, Part::BeardColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Beefslap
    Looks {
        key: 0xa1049361f5e5884c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2994_fdeb, Part::Hair), (0x3da9_6383, Part::Beard), (0x5f9c_6128, Part::HairColor), (0xc38d_5f6c, Part::BeardColor),
        ],
    },
    // Kenton
    Looks {
        key: 0xa27c3730945b0c1c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x63c9_746f, Part::Beard), (0xaa5c_38ca, Part::HairColor), (0xb8fa_306f, Part::Hair), (0xc678_59d7, Part::BeardColor),
        ],
    },
    // DJ Sj Manager
    Looks {
        key: 0xa35fa194c4f0eb23,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x3182_b787, Part::Hair), (0x8196_da4d, Part::Beard), (0xb99e_78ba, Part::BeardColor),
        ],
    },
    // Vypertec
    Looks {
        key: 0xa3747638cb2db98b,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0483_7a05, Part::Beard), (0x183f_beac, Part::Hair), (0x6914_2930, Part::BeardColor), (0x74aa_0218, Part::HairColor), (0x9697_ae25, Part::HairColor),
        ],
    },
    // Wesley Simmons
    Looks {
        key: 0xa4c56bec88263a0f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x4eec_3d1e, Part::Hair), (0x9aa1_c6e6, Part::Beard), (0xb525_6ed9, Part::HairColor), (0xe9cb_5824, Part::HairColor),
        ],
    },
    // Levi
    Looks {
        key: 0xa7424d94da17ba53,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5dd9_e335, Part::BeardColor), (0x69ae_39c9, Part::Hair), (0xad47_cbfb, Part::Beard), (0xdbee_e6ed, Part::BeardColor), (0xe761_aee4, Part::HairColor),
        ],
    },
    // Bud
    Looks {
        key: 0xa742d56542b22aea,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x92b4_5210, Part::BeardColor), (0xb894_d7ad, Part::HairColor), (0xd2da_eed4, Part::Hair), (0xf79c_3c72, Part::Beard),
        ],
    },
    // Ernesto
    Looks {
        key: 0xa7832c67cbfb22de,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xa237_5f54, Part::Hair), (0xa9fd_96f8, Part::Beard), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Castro
    Looks {
        key: 0xae4accbf83946854,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor), (0xf599_41ee, Part::Hair), (0xf5c7_4a48, Part::Beard),
        ],
    },
    // Douche
    Looks {
        key: 0xaec5db22dadb208d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x29cc_4614, Part::Beard), (0x3320_f1c0, Part::Hair), (0x6009_3346, Part::HairColor), (0xf2be_73b4, Part::BeardColor),
        ],
    },
    // Pete
    Looks {
        key: 0xb1f37f6da0f3b21d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0e87_1524, Part::BeardColor), (0x7f17_08d2, Part::HairColor), (0x8c39_328b, Part::Beard), (0xc749_fd49, Part::Hair),
        ],
    },
    // Buddy Krever
    Looks {
        key: 0xb2883d6fed9568b5,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2df8_576d, Part::HairColor), (0xb9b4_c5db, Part::Hair),
        ],
    },
    // Pete Galecki
    Looks {
        key: 0xb39a608110a56c9d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x09df_3d80, Part::BeardColor), (0x1f9f_4954, Part::Beard), (0x3497_8b80, Part::HairColor), (0x91e3_dbbb, Part::Hair), (0xb525_6ed9, Part::HairColor),
        ],
    },
    // Kent Andrews
    Looks {
        key: 0xb42a05c22f1bc892,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[],
    },
    // Felipe
    Looks {
        key: 0xb530f1d8bea1bb96,
        hair: &[
            Hair { stand: 0xc8c8_b6d7, own: 0x3a4c_7c6d, colour: &[(0xab69_479f, Part::HairColor)] }, // Straight Rear Knot
            Hair { stand: 0x1fd1_2783, own: 0xf850_f6f2, colour: &[(0xab69_479f, Part::HairColor)] }, // Flat Top Mullet
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0f5a_6f23, Part::HairColor), (0x3a4c_7c6d, Part::Hair), (0x74ea_983e, Part::Hair), (0xab69_479f, Part::HairColor), (0xc51a_de75, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
            (0xf850_f6f2, Part::Hair),
        ],
    },
    // Brian Heder
    Looks {
        key: 0xb6912a80ed6c91a8,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1e6a_9422, Part::BeardColor), (0x1ea7_2b26, Part::Hair), (0xb392_34fb, Part::HairColor), (0xbfa2_2839, Part::Beard),
        ],
    },
    // Tal Sk
    Looks {
        key: 0xb946cb1ae368e75f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2a47_de63, Part::HairColor), (0xa237_5f54, Part::Hair),
        ],
    },
    // Fire Marshal
    Looks {
        key: 0xbb49149e2d33cde9,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x9643_4829, Part::Beard), (0xc45d_0502, Part::HairColor), (0xcffc_053e, Part::BeardColor), (0xf0ad_9952, Part::Hair),
        ],
    },
    // DJ TipDollaz
    Looks {
        key: 0xbb8132d80f85861b,
        hair: &[
            Hair { stand: 0x6d1e_e72f, own: 0x52b3_50d7, colour: &[(0x6450_ef5d, Part::HairColor)] }, // Braided Cornrows
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x3da9_6383, Part::Beard), (0x52b3_50d7, Part::Hair), (0x6450_ef5d, Part::HairColor), (0x9790_1d39, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Chuck
    Looks {
        key: 0xbe3dfbe5e49a3b8d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x589b_1de2, Part::BeardColor), (0xf5c7_4a48, Part::Beard),
        ],
    },
    // Farmer Ronny
    Looks {
        key: 0xc0e7588f4ebec5f4,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x62cf_44c4, Part::HairColor), (0x7cf7_e4d7, Part::HairColor), (0xca9a_05cb, Part::Hair),
        ],
    },
    // Carter
    Looks {
        key: 0xc1719acf71254022,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1bf8_68f5, Part::Hair), (0x1f3d_58e4, Part::Beard), (0x22d3_d80e, Part::HairColor), (0xb561_7cb0, Part::BeardColor),
        ],
    },
    // Cullen
    Looks {
        key: 0xc2102a73ea3491b8,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4e34_72a2, Part::HairColor), (0xee6f_675b, Part::Hair),
        ],
    },
    // Dook
    Looks {
        key: 0xc2bdc94330ba6e27,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x890c_09a6, Part::Beard), (0xab69_479f, Part::HairColor), (0xc51f_fff4, Part::Hair), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Herbert Watson
    Looks {
        key: 0xc5d1fa60ff5a277f,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0x24cd_c4d4, own: &[(0x36e0_cee5, Part::Beard), (0xdf81_8bb1, Part::BeardColor)] }, // Boxed Beard
        ],
        pieces: &[
            (0x1baf_c1ee, Part::Hair), (0x223e_94e7, Part::HairColor), (0x36e0_cee5, Part::Beard), (0x9aa1_c6e6, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Jasir
    Looks {
        key: 0xc8ad120985b78ed9,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x4ad5_82bc, Part::HairColor), (0xbd1d_88db, Part::Hair), (0xd4d4_a60c, Part::Beard),
        ],
    },
    // Kyle
    Looks {
        key: 0xc943394e40491572,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x673d_53a3, Part::HairColor), (0x80f3_30ce, Part::Hair),
        ],
    },
    // Kevin Kueh
    Looks {
        key: 0xc9aae11315f59002,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xab69_479f, Part::HairColor), (0xfae9_4647, Part::Hair),
        ],
    },
    // Mangrove Hunter
    Looks {
        key: 0xcc12cb6f1bf64ee7,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[],
    },
    // Sparky
    Looks {
        key: 0xccc9f72eb8f17fbe,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0a3f_3267, Part::HairColor), (0x256c_e3f8, Part::BeardColor), (0x9469_3412, Part::BeardColor), (0x9d63_a2c2, Part::Beard), (0xd6e2_2df9, Part::Hair), (0xf1b2_8a0a, Part::HairColor),
        ],
    },
    // Ricky (Billy's Gang)
    Looks {
        key: 0xccffc6ca24ec3de3,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1941_b0f1, Part::HairColor), (0xdafb_5841, Part::Hair),
        ],
    },
    // Bar Aviator4
    Looks {
        key: 0xcde8de02c10f3125,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xc345_94c9, Part::Hair), (0xc45d_0502, Part::HairColor),
        ],
    },
    // Parole Officer
    Looks {
        key: 0xce2c08b13d84309f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x03f5_25d9, Part::Beard), (0x4225_67b9, Part::Hair), (0xc38d_5f6c, Part::BeardColor), (0xdc92_8f64, Part::HairColor),
        ],
    },
    // Joey
    Looks {
        key: 0xceb6a4f38c4b2053,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5e39_e634, Part::BeardColor), (0x8975_fffc, Part::HairColor), (0xc91e_99ca, Part::Hair), (0xf79c_3c72, Part::Beard),
        ],
    },
    // Emilio
    Looks {
        key: 0xd1bdd587d901b9c0,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xab69_479f, Part::HairColor), (0xdbdf_b089, Part::Hair), (0xdf81_8bb1, Part::BeardColor), (0xf7ca_2b30, Part::Beard),
        ],
    },
    // DWNPLY
    Looks {
        key: 0xd2be373aeca72031,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ca8_3c85, Part::Beard), (0x6523_ddd3, Part::HairColor), (0x8674_f995, Part::BeardColor), (0xdf81_8bb1, Part::BeardColor), (0xfe57_62d7, Part::Hair),
        ],
    },
    // Ej Billysgang
    Looks {
        key: 0xd3263019b60a28d1,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x17d9_d975, Part::BeardColor), (0x1bf8_68f5, Part::Hair), (0xc658_913f, Part::HairColor), (0xf201_ec08, Part::Beard),
        ],
    },
    // Alvan West
    Looks {
        key: 0xd37303220d88ba9f,
        hair: &[
            Hair { stand: 0x5042_810f, own: 0xecdd_83ec, colour: &[(0x5849_3b33, Part::HairColor)] }, // Textured Caesar Cut
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x36dd_8a28, Part::Hair), (0x5849_3b33, Part::HairColor), (0xecdd_83ec, Part::Hair),
        ],
    },
    // Vinny
    Looks {
        key: 0xd3993191eab01790,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x2a47_de63, Part::HairColor), (0x3b58_6fb0, Part::BeardColor), (0xbec4_3408, Part::Hair), (0xc845_a4df, Part::Beard),
        ],
    },
    // Kai
    Looks {
        key: 0xd52b14ab471f5eb6,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0x7da2_7d1c, own: &[(0x4259_7cf3, Part::Beard), (0xec70_6d15, Part::BeardColor)] }, // Square Goatee
        ],
        pieces: &[
            (0x119d_2204, Part::Beard), (0x4259_7cf3, Part::Beard), (0x4b6d_aa84, Part::Hair), (0xec70_6d15, Part::BeardColor), (0xf2be_73b4, Part::BeardColor),
        ],
    },
    // Billy
    Looks {
        key: 0xd6883f2119d3cf93,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0e44_a60a, Part::Beard), (0x1b8f_af37, Part::BeardColor), (0x3e3f_583f, Part::Hair), (0xdf81_8bb1, Part::BeardColor), (0xf125_372f, Part::HairColor),
        ],
    },
    // Bret Vogel
    Looks {
        key: 0xda412f9f920173bc,
        hair: &[
            Hair { stand: 0x9a08_ddde, own: 0x6b94_a3e7, colour: &[(0x8764_2d5e, Part::HairColor)] }, // Crew Cut & Light Spikes
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x8806_044f, own: &[(0x1f9f_4954, Part::Beard), (0x8bbd_4049, Part::BeardColor)] }, // 5 O'Clock Shadow
            Beard { stand: 0xd125_9691, own: &[(0xbd52_7351, Part::Beard), (0x8bbd_4049, Part::BeardColor)] }, // Light Growth
        ],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x6b94_a3e7, Part::Hair), (0x8764_2d5e, Part::HairColor), (0x8bbd_4049, Part::BeardColor), (0xac10_13aa, Part::HairColor), (0xbd52_7351, Part::Beard),
            (0xf3f5_a5a6, Part::Beard), (0xfae9_4647, Part::Hair),
        ],
    },
    // Dave
    Looks {
        key: 0xda51d9d76a9c8cb1,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0xab69_479f, Part::HairColor), (0xf765_619b, Part::Hair),
        ],
    },
    // Pooch
    Looks {
        key: 0xdc05a04bc981f1f5,
        hair: &[
            Hair { stand: 0x6d1e_e72f, own: 0xfdfe_4fb1, colour: &[(0x52e0_faa5, Part::HairColor)] }, // Braided Cornrows
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x7da2_7d1c, own: &[(0xd504_f07a, Part::Beard), (0xdf81_8bb1, Part::BeardColor)] }, // Square Goatee
        ],
        pieces: &[
            (0x0400_c305, Part::Hair), (0x52e0_faa5, Part::HairColor), (0x860f_28c2, Part::Beard), (0xd504_f07a, Part::Beard), (0xdf81_8bb1, Part::BeardColor), (0xe3b7_c8bf, Part::HairColor),
            (0xfdfe_4fb1, Part::Hair),
        ],
    },
    // Noah
    Looks {
        key: 0xdc81117a423193d2,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x465e_2f0d, Part::HairColor), (0x7cab_28cf, Part::BeardColor), (0x8764_2d5e, Part::HairColor), (0xbb27_86a7, Part::Beard), (0xbec4_3408, Part::Hair), (0xc38d_5f6c, Part::BeardColor),
        ],
    },
    // Bar Aviator1
    Looks {
        key: 0xdcd799a2274214c5,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x223e_94e7, Part::HairColor), (0x8e45_b3e6, Part::Hair),
        ],
    },
    // Dirtycop #1
    Looks {
        key: 0xdfd6736eae43be37,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x70bd_621e, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Watchdealer
    Looks {
        key: 0xe06f4c6c886baa9c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x5f9c_6128, Part::HairColor), (0xc55c_4b62, Part::Hair),
        ],
    },
    // Tyler
    Looks {
        key: 0xe10558767ec539c2,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x589b_1de2, Part::BeardColor), (0xdc92_8f64, Part::HairColor), (0xf124_efa8, Part::Hair), (0xf3b1_c4c8, Part::Beard), (0xf9bf_c9be, Part::HairColor),
        ],
    },
    // Mattia
    Looks {
        key: 0xe344f3e3ede0dc42,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x032e_02c8, Part::Hair), (0x1d12_3324, Part::BeardColor), (0xba45_5f95, Part::HairColor), (0xec60_a18c, Part::Beard),
        ],
    },
    // Frank
    Looks {
        key: 0xe4c1bf3f1bc25ab6,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x8adc_5827, Part::Hair), (0xa0f8_c74e, Part::BeardColor), (0xa9fd_96f8, Part::Beard), (0xab41_6126, Part::HairColor),
        ],
    },
    // César
    Looks {
        key: 0xe5871d63e02803c6,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0076_41f6, Part::Hair), (0x0d89_aa50, Part::Beard), (0x2137_12d7, Part::HairColor), (0x357b_e307, Part::BeardColor), (0x7d42_1a7b, Part::HairColor), (0xde14_a44f, Part::BeardColor),
        ],
    },
    // BJ
    Looks {
        key: 0xe6cba91c740faa34,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x6450_ef5d, Part::HairColor), (0x9109_ce55, Part::Hair),
        ],
    },
    // Anchor Bartender
    Looks {
        key: 0xe7e014d482974e05,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x8975_fffc, Part::HairColor), (0xac8f_1995, Part::Hair), (0xaea9_5cf0, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Zeek
    Looks {
        key: 0xe83f85303d56c1d2,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0e9a_abbe, Part::HairColor), (0x1b8f_af37, Part::BeardColor), (0x3b5f_82c5, Part::Beard), (0xdbdf_b089, Part::Hair),
        ],
    },
    // Doug
    Looks {
        key: 0xe9de170957de53d4,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x8b12_6dd9, Part::HairColor), (0xb722_7256, Part::Hair), (0xf3b1_c4c8, Part::Beard),
        ],
    },
    // Halifax
    Looks {
        key: 0xea6faf33f6c82d0c,
        hair: &[
            Hair { stand: 0x8f30_9024, own: 0x9bf0_87ac, colour: &[(0xb525_6ed9, Part::HairColor)] }, // Tousled Caesar Cut
            Hair { stand: 0xb54c_9127, own: 0x145d_423c, colour: &[(0xb525_6ed9, Part::HairColor)] }, // 90s Preppy
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x145d_423c, Part::Hair), (0x350d_3a44, Part::Beard), (0x6450_ef5d, Part::HairColor), (0x9bf0_87ac, Part::Hair), (0xb525_6ed9, Part::HairColor), (0xe0bd_4d3c, Part::Hair),
        ],
    },
    // President Russo
    Looks {
        key: 0xeac9ac776adc479a,
        hair: &[
            Hair { stand: 0x2800_ef5a, own: 0x0a52_c3f4, colour: &[(0x0f5a_6f23, Part::HairColor)] }, // Tousled Quiff
            Hair { stand: 0x8f30_9024, own: 0xa237_5f54, colour: &[(0x0f5a_6f23, Part::HairColor)] }, // Tousled Caesar Cut
        ],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0a52_c3f4, Part::Hair), (0x0f5a_6f23, Part::HairColor), (0xa237_5f54, Part::Hair), (0xa9c3_587e, Part::HairColor), (0xe607_5a5d, Part::Hair),
        ],
    },
    // Phil Cassidy
    Looks {
        key: 0xeb357e38621b8c2e,
        hair: &[
            Hair { stand: 0xc3b5_5dbd, own: 0xb9f1_c1f6, colour: &[(0x1f08_05bf, Part::HairColor)] }, // Spiky Fringe Flick
            Hair { stand: 0xb54c_9127, own: 0xb354_5ff2, colour: &[(0xfb56_4b9f, Part::HairColor)] }, // 90s Preppy
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0xb5a1_60bd, own: &[(0xa279_3f3a, Part::Beard), (0x9486_5faa, Part::BeardColor)] }, // Patchy Chevron & Goatee
            Beard { stand: 0xeffa_d56f, own: &[(0x9690_ea0f, Part::Beard), (0xa1a0_5ca2, Part::BeardColor)] }, // Patchy Horseshoe & Goatee
        ],
        pieces: &[
            (0x1f08_05bf, Part::HairColor), (0x5d43_dcd8, Part::HairColor), (0x9486_5faa, Part::BeardColor), (0x9690_ea0f, Part::Beard), (0xa1a0_5ca2, Part::BeardColor), (0xa279_3f3a, Part::Beard),
            (0xb354_5ff2, Part::Hair), (0xb9f1_c1f6, Part::Hair), (0xee69_05b2, Part::Hair), (0xfb56_4b9f, Part::HairColor),
        ],
    },
    // Dr Merle
    Looks {
        key: 0xed445a06288453de,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x62cf_44c4, Part::HairColor), (0x6d49_4977, Part::Hair), (0xce2f_0e77, Part::Beard), (0xdab9_63cb, Part::BeardColor),
        ],
    },
    // Hotel Bartender
    Looks {
        key: 0xee5dd294d2928521,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0483_7a05, Part::Beard), (0x3a4c_7c6d, Part::Hair),
        ],
    },
    // Liquid Wilson
    Looks {
        key: 0xefcfd42b948e15c3,
        hair: &[
            Hair { stand: 0x6dec_e159, own: 0x3bec_504f, colour: &[(0x74aa_0218, Part::HairColor)] }, // Flat Top
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x33f2_e31e, own: &[(0x5397_e557, Part::Beard), (0xdf81_8bb1, Part::BeardColor)] }, // Royale
        ],
        pieces: &[
            (0x3bec_504f, Part::Hair), (0x5397_e557, Part::Beard), (0x74aa_0218, Part::HairColor), (0x9d63_a2c2, Part::Beard), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Karim
    Looks {
        key: 0xf04e30c86aed4edb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x71fb_ad18, Part::Beard), (0x7b48_6ede, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Kyle #2
    Looks {
        key: 0xf096e6b4aad30ec3,
        hair: &[],
        makeup: &[],
        beard: &[
            Beard { stand: 0x0cb6_8ee6, own: &[(0xa82b_6467, Part::Beard), (0x256c_e3f8, Part::BeardColor)] }, // Full Beard & Chin Puff
        ],
        pieces: &[
            (0x256c_e3f8, Part::BeardColor), (0x35aa_3c2d, Part::Hair), (0x6b37_6f70, Part::BeardColor), (0x6fb6_2f8b, Part::HairColor), (0x7646_3c9f, Part::HairColor), (0x98b6_310a, Part::Beard),
            (0xa82b_6467, Part::Beard),
        ],
    },
    // Judd
    Looks {
        key: 0xf137511dfd7b98eb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1d12_3324, Part::BeardColor), (0x3866_7aa0, Part::HairColor), (0xa05d_215a, Part::Hair), (0xd4d4_a60c, Part::Beard),
        ],
    },
    // Manny
    Looks {
        key: 0xf1e441649d940c24,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x5f0f_249f, Part::Beard), (0xab69_479f, Part::HairColor), (0xae36_8101, Part::Hair),
        ],
    },
    // Rob Car Salesman
    Looks {
        key: 0xf21b7db3c98f9a00,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x6701_f054, Part::HairColor), (0xee6d_4508, Part::BeardColor), (0xeee6_b85e, Part::Hair),
        ],
    },
    // Boobie Driver
    Looks {
        key: 0xf7ba14742e80440a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1071_ee71, Part::Beard), (0x7348_fd6e, Part::Hair), (0xab69_479f, Part::HairColor), (0xdf81_8bb1, Part::BeardColor),
        ],
    },
    // Shane
    Looks {
        key: 0xf80f6f17b225274a,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ac7_65dd, Part::Beard), (0x0b1f_610d, Part::BeardColor), (0x74aa_0218, Part::HairColor), (0x8f98_48fa, Part::Hair),
        ],
    },
    // Dardan
    Looks {
        key: 0xf86525c8b70a3672,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x589b_1de2, Part::BeardColor), (0xc51a_de75, Part::Beard),
        ],
    },
    // Thiago
    Looks {
        key: 0xf912fe88a463c443,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x09df_3d80, Part::BeardColor), (0x282c_f3df, Part::Beard), (0xd6e2_2df9, Part::Hair), (0xeb76_2d2b, Part::HairColor),
        ],
    },
    // Abel
    Looks {
        key: 0xf9b2513afa3db54c,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x357b_e307, Part::BeardColor), (0x3da9_6383, Part::Beard), (0x82d9_2be1, Part::Hair), (0xf9bf_c9be, Part::HairColor),
        ],
    },
    // Gil Reynolds
    Looks {
        key: 0xfa11175ea847539d,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x1f9f_4954, Part::Beard), (0x4e34_72a2, Part::HairColor), (0x673d_53a3, Part::HairColor), (0x70f1_6d1f, Part::BeardColor), (0x80f3_30ce, Part::Hair), (0xe408_d649, Part::BeardColor),
        ],
    },
    // Rudy
    Looks {
        key: 0xfc8b0d7f53e843cd,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x4e34_72a2, Part::HairColor), (0x589b_1de2, Part::BeardColor), (0x79d6_6bb2, Part::Hair), (0xf3b1_c4c8, Part::Beard),
        ],
    },
    // Giorgio
    Looks {
        key: 0xfc9a08357559795f,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x6701_f054, Part::HairColor), (0xad53_2c3b, Part::BeardColor), (0xc269_dc6e, Part::Hair), (0xcdbe_665e, Part::Hair), (0xe70b_de7e, Part::HairColor), (0xf5c7_4a48, Part::Beard),
        ],
    },
    // Jalen
    Looks {
        key: 0xfcf77edd716046eb,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0d89_aa50, Part::Beard), (0x0f5a_6f23, Part::HairColor), (0x145d_423c, Part::Hair), (0x589b_1de2, Part::BeardColor),
        ],
    },
    // Wade
    Looks {
        key: 0xfe7a811a27ea69a5,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0afc_1a98, Part::Hair), (0x29cc_4614, Part::Beard), (0x357b_e307, Part::BeardColor), (0x5f9c_6128, Part::HairColor),
        ],
    },
    // Dante Fresh
    Looks {
        key: 0xff4643a0ddd8fa46,
        hair: &[],
        makeup: &[],
        beard: &[],
        pieces: &[
            (0x0ac7_65dd, Part::Beard), (0x1da6_4227, Part::HairColor), (0x4ade_7de9, Part::BeardColor), (0x7348_fd6e, Part::Hair),
        ],
    },
    // Arnold Rubio
    Looks {
        key: 0xff74081fcec5d72f,
        hair: &[
            Hair { stand: 0xa21a_9b35, own: 0x0076_41f6, colour: &[(0x5e3f_eadc, Part::HairColor)] }, // Slick Back Ear Tuck
            Hair { stand: 0x5b6e_6ff1, own: 0x04c7_19b1, colour: &[(0x5e3f_eadc, Part::HairColor)] }, // Undercut Slick Back
        ],
        makeup: &[],
        beard: &[
            Beard { stand: 0x4f72_20bc, own: &[(0xdcaa_d31f, Part::Beard), (0x4f9d_2c83, Part::BeardColor)] }, // Mutton Chops
            Beard { stand: 0x35c8_dfd6, own: &[(0x29cc_4614, Part::Beard), (0xb0d5_2151, Part::BeardColor)] }, // Short Stubble
        ],
        pieces: &[
            (0x0076_41f6, Part::Hair), (0x04c7_19b1, Part::Hair), (0x0557_5fdb, Part::Hair), (0x29cc_4614, Part::Beard), (0x4f9d_2c83, Part::BeardColor), (0x5e3f_eadc, Part::HairColor),
            (0xb0d5_2151, Part::BeardColor), (0xdcaa_d31f, Part::Beard), (0xe572_51c0, Part::HairColor),
        ],
    },
];
