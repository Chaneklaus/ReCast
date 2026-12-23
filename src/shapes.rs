//! Data for `fitness`: what the game's pieces give the zones of a body, the game's presets for each value of a zone, and
//! how much of each the exercise adds. Read in the game's own files (1.0.2.1).
//! Generated: do not edit by hand. The tables are searched by binary search, so they stay sorted.

/// The zones of muscle, in the order of the tables.
pub const MUSCLES: [&str; 14] = ["back", "belly", "butt", "calf", "chest", "forearm", "hip", "muffin", "neck", "shoulder", "thigh", "upperarm", "triceps", "biceps"];
/// The zones of weight, after them.
pub const WEIGHTS: [&str; 12] = ["back", "belly", "butt", "calf", "chest", "forearm", "hip", "muffin", "neck", "shoulder", "thigh", "upperarm"];
/// All of them. The width of the hips goes after.
pub const ZONES: usize = MUSCLES.len() + WEIGHTS.len();
pub const WIDTH: usize = ZONES;
/// The value of a zone a piece gives none.
pub const NONE: i8 = i8::MIN;

/// The pieces of a single zone, which win over those of the whole body: piece, zone, hundredths.
#[rustfmt::skip]
pub const OF_A_ZONE: [(u32, u8, i8); 348] = [
    (0x00cc_cd13, 14, -10), (0x00fb_4013, 26, 50), (0x01d6_7bf7, 22, 30), (0x01f8_3d44, 16, 40), (0x02cc_f820, 22, 80), (0x0300_d05b, 14, -20), (0x041a_18ff, 23, -90), (0x042b_bbc9, 7, 20),
    (0x04e5_49d0, 14, -70), (0x05a9_6d9a, 15, -40), (0x066f_791f, 22, -90), (0x0716_8619, 1, 100), (0x0791_47b6, 18, -60), (0x07c1_795f, 22, -70), (0x07e4_a424, 23, -60), (0x08d8_9ab2, 22, 100),
    (0x0959_eaa2, 16, -30), (0x097e_9bd8, 19, 60), (0x0a28_7f71, 21, -20), (0x0b02_8595, 25, 30), (0x0b4b_4c93, 4, 60), (0x0c24_c77c, 5, 100), (0x0e43_ac21, 14, 90), (0x0f0d_ea89, 14, -40),
    (0x0f29_664d, 13, 100), (0x0fbb_db13, 18, -80), (0x0ff1_d707, 16, 60), (0x1020_b55d, 24, -40), (0x103e_6500, 17, 50), (0x10ab_62cb, 26, 40), (0x10bf_34e5, 23, -30), (0x111d_886e, 24, 10),
    (0x11c8_cc14, 18, 10), (0x128a_6180, 11, 100), (0x14d7_cb92, 10, 80), (0x16ea_241a, 15, 90), (0x172d_88ae, 17, -70), (0x1959_e557, 16, 20), (0x1a9d_67f6, 23, 100), (0x1d70_a417, 11, 40),
    (0x1d78_62a3, 18, 40), (0x1d93_6876, 16, 50), (0x1eb1_d72e, 23, -10), (0x1f79_cdae, 19, 30), (0x1fc7_e8ff, 16, 90), (0x20d5_bef1, 6, 20), (0x2295_229b, 25, -90), (0x22df_1f5d, 19, -40),
    (0x22fa_097d, 8, 0), (0x23cd_389c, 22, -100), (0x244d_4dde, 21, 100), (0x2484_bc76, 13, 20), (0x24f9_6806, 12, 60), (0x2538_6d04, 12, 20), (0x265a_4aba, 22, 20), (0x265c_ffcd, 4, 20),
    (0x27f1_35a5, 15, -70), (0x28ca_df0c, 1, 40), (0x28f2_d850, 3, 60), (0x2a64_ba2d, 22, -30), (0x2a81_9682, 17, 60), (0x2b7d_b278, 3, 100), (0x2d02_bc5c, 5, 40), (0x2d29_021d, 17, -30),
    (0x2d3c_0db5, 8, 20), (0x2d67_258e, 23, 80), (0x2de6_66db, 2, 100), (0x304b_6df1, 19, 20), (0x31e5_f95a, 19, 90), (0x3217_5688, 14, 20), (0x3270_41ea, 16, -80), (0x32d9_5948, 14, 30),
    (0x3318_5b2a, 14, 40), (0x3519_b9d9, 16, 0), (0x3530_5228, 22, -50), (0x363a_ba16, 14, -30), (0x36cd_affa, 17, 70), (0x37bd_1cac, 10, 20), (0x3845_e72b, 21, -40), (0x39ea_fc9b, 6, 40),
    (0x3b53_65db, 8, 100), (0x3c70_ef3c, 2, 20), (0x3c95_0c9c, 18, 100), (0x3da6_6ca2, 14, 10), (0x3e6c_15d6, 23, -20), (0x401c_acbf, 19, -60), (0x402e_6b6c, 25, 70), (0x4125_5628, 7, 100),
    (0x4216_af3c, 16, 70), (0x43bf_74aa, 25, 90), (0x448f_47e1, 18, -90), (0x44c4_dc7c, 5, 60), (0x4559_3dc4, 18, 70), (0x4637_0feb, 6, 80), (0x472b_74da, 22, -40), (0x4929_a8d5, 23, -80),
    (0x4968_3ef3, 4, 80), (0x49fa_faf7, 20, -80), (0x4a2e_f8e4, 15, -20), (0x4a8d_f156, 19, -20), (0x4ad6_ac1f, 2, 60), (0x4b5e_0aa5, 22, 70), (0x4c57_c780, 8, 60), (0x4cb3_cefc, 21, 70),
    (0x4ccf_78c9, 15, -50), (0x4cd9_4fab, 7, 80), (0x4db4_3c13, 10, 100), (0x4dbc_a9d5, 25, -50), (0x4e3d_cb9d, 19, -90), (0x4fcb_2f11, 17, 100), (0x5027_8e9a, 25, 80), (0x5075_02c0, 14, 100),
    (0x507d_342c, 15, 10), (0x50e9_5bc9, 18, -50), (0x51f8_fc3c, 18, -20), (0x5200_b37d, 25, -40), (0x52e8_88ed, 0, 40), (0x534a_1046, 24, 60), (0x535c_3858, 25, -20), (0x537b_1373, 20, -30),
    (0x54fb_4746, 4, 0), (0x550f_62c7, 25, -100), (0x55b3_4694, 23, -40), (0x55bc_168d, 20, -40), (0x55d4_5e0a, 19, -50), (0x5790_64ce, 11, 0), (0x57e6_185a, 9, 60), (0x5846_efea, 14, -80),
    (0x59a1_f2b7, 24, 100), (0x59d3_f793, 20, 50), (0x5af8_cfe8, 24, -80), (0x5bd2_5f27, 4, 40), (0x5c39_8b98, 12, 0), (0x5c73_2539, 21, -70), (0x5c7c_7244, 19, -100), (0x5d4a_9ff1, 0, 20),
    (0x5d6e_2763, 24, -10), (0x5e42_ac26, 15, 70), (0x5f8c_baf6, 17, 0), (0x5fc4_3ddb, 2, 0), (0x5fcb_936c, 24, 0), (0x609c_31b9, 15, 60), (0x60f2_30a5, 21, -100), (0x614a_7a97, 16, 30),
    (0x61a6_42b9, 22, 10), (0x62f1_a97c, 11, 80), (0x62fd_5f28, 19, 80), (0x6323_2aad, 22, -20), (0x65e9_6669, 24, -90), (0x6634_b4d2, 20, -70), (0x6659_2c6a, 25, -70), (0x6681_da2c, 14, 70),
    (0x66a1_3844, 9, 80), (0x67d1_240a, 20, 0), (0x68ac_2a29, 16, -40), (0x6968_9ccc, 23, 30), (0x6a27_64ea, 25, -30), (0x6b95_14fe, 14, -50), (0x6c15_d080, 14, 50), (0x6dd0_1854, 14, -60),
    (0x6ea4_3d5e, 5, 20), (0x6ea9_5c31, 17, 90), (0x6f17_21d8, 17, 40), (0x6f1b_9bc2, 23, 40), (0x6fbb_bde7, 25, -80), (0x715e_8f1f, 16, 80), (0x722c_a710, 20, 60), (0x7256_6ea5, 14, 80),
    (0x72f7_4860, 17, -20), (0x7304_2db1, 19, 0), (0x7407_76e6, 14, 0), (0x749e_c04d, 23, 10), (0x7788_59ce, 24, 50), (0x7835_c27c, 16, -20), (0x78db_dd55, 24, 40), (0x7961_f455, 18, -100),
    (0x7a00_3dd1, 24, 90), (0x7a8a_216c, 8, 40), (0x7ccd_beb2, 23, 70), (0x7e49_6ecb, 20, -20), (0x7e78_4350, 9, 0), (0x7ef8_3ef3, 0, 0), (0x7fab_696d, 21, -50), (0x8081_ee58, 20, -60),
    (0x822a_4874, 21, 60), (0x8304_41f3, 26, 30), (0x840e_bdce, 18, 90), (0x84e7_9dec, 15, 20), (0x86e0_be5c, 26, 90), (0x871c_7953, 22, -80), (0x8770_4992, 16, 10), (0x8869_9d38, 19, 50),
    (0x8a20_f7ef, 20, -100), (0x8a76_a35b, 24, -60), (0x8b93_8886, 13, 40), (0x8c15_bc00, 3, 40), (0x8cac_8378, 7, 0), (0x8d32_00df, 25, -10), (0x8f91_1918, 21, -30), (0x9010_6548, 21, 50),
    (0x9105_0550, 22, -10), (0x917f_47d3, 18, 20), (0x9329_c037, 20, 100), (0x946d_f4df, 21, 30), (0x94ba_9707, 24, -20), (0x951e_c607, 12, 80), (0x95bf_a0bf, 14, 60), (0x969e_1dea, 25, 20),
    (0x96f9_a79f, 22, 60), (0x97e8_810d, 16, -10), (0x9a17_2612, 15, 50), (0x9b2c_97b1, 20, -90), (0x9e84_01fe, 20, 80), (0xa029_25f9, 13, 60), (0xa0fc_5799, 23, -50), (0xa17d_42f0, 17, 80),
    (0xa263_2eda, 20, -10), (0xa271_3b0e, 22, 90), (0xa360_8563, 23, 50), (0xa3c6_0b08, 1, 60), (0xa3de_6d52, 17, -50), (0xa45c_fd31, 21, 80), (0xa595_fd5c, 18, 60), (0xa637_3898, 25, 60),
    (0xa74e_bb70, 12, 100), (0xa902_4134, 11, 20), (0xa927_382a, 20, -50), (0xa937_12f0, 26, 70), (0xa968_f6c6, 18, 50), (0xa994_9b0e, 16, 0), (0xaabe_d009, 22, 50), (0xab0c_e5d8, 6, 100),
    (0xab85_b1e4, 19, -10), (0xabdc_539c, 15, 40), (0xacea_30cd, 16, -100), (0xad27_17eb, 17, 30), (0xae40_7e41, 4, 100), (0xae5c_d45a, 24, -100), (0xafe7_c820, 24, 70), (0xb036_0bc4, 19, -70),
    (0xb0b8_830d, 18, 30), (0xb1d3_c7ec, 17, -80), (0xb323_aee6, 21, 20), (0xb491_4774, 6, 0), (0xb60e_8237, 25, -60), (0xb74d_436f, 5, 80), (0xb9f9_b723, 23, -100), (0xba26_c63b, 3, 0),
    (0xbb53_d042, 0, 100), (0xbc18_6131, 15, -60), (0xbc2d_2c58, 26, 80), (0xbcbd_c322, 21, 10), (0xbd7b_0612, 19, 40), (0xbe9f_f163, 17, -100), (0xbebc_752e, 21, -10), (0xbec1_5f6b, 9, 100),
    (0xbece_486b, 21, 40), (0xbff1_f698, 9, 20), (0xc1ab_5a6f, 18, 0), (0xc22b_b2bd, 20, 90), (0xc251_6e7d, 0, 60), (0xc275_d7b4, 21, 0), (0xc411_ae2b, 3, 20), (0xc441_e20c, 18, -10),
    (0xc4ae_7c26, 25, 40), (0xc4cd_3892, 19, -80), (0xc559_1e92, 1, 20), (0xc568_d313, 20, 10), (0xc5c3_ad9c, 15, 100), (0xc6c1_ef24, 15, -30), (0xc9d8_0c77, 6, 60), (0xca9a_0cef, 10, 0),
    (0xcb30_6246, 23, 90), (0xcb67_e3cd, 23, 60), (0xcc1b_e5c1, 22, 0), (0xcc6e_b932, 12, 40), (0xccab_89e0, 16, 100), (0xcd69_fc43, 8, 80), (0xcec4_4cd0, 10, 40), (0xcef8_4f6f, 7, 40),
    (0xcf2d_2ce2, 23, -70), (0xd085_7bc6, 24, 80), (0xd0b1_ddf4, 18, -70), (0xd101_d677, 18, 80), (0xd179_e3b2, 21, 90), (0xd19d_c1cf, 10, 60), (0xd24c_fe8d, 16, -90), (0xd39e_a025, 9, 40),
    (0xd450_919a, 21, -80), (0xd4b5_2569, 1, 0), (0xd5a2_6b69, 17, 10), (0xd72b_a480, 25, 10), (0xd760_c515, 3, 80), (0xd850_f1ac, 15, -100), (0xd8ff_1ffd, 16, -70), (0xda8a_2fc7, 15, 30),
    (0xdc31_9bf7, 15, -90), (0xdd46_57eb, 23, 0), (0xdd6b_31c0, 13, 0), (0xe056_587c, 19, 70), (0xe062_1b4c, 18, -40), (0xe06e_1984, 19, -30), (0xe0b6_a8d3, 0, 80), (0xe0ca_00f5, 26, 20),
    (0xe136_982c, 16, -50), (0xe16c_7c32, 26, 10), (0xe180_d739, 2, 40), (0xe1a1_9f27, 18, -30), (0xe2cf_81e3, 17, 20), (0xe3a5_2d1f, 24, -30), (0xe480_58f0, 2, 80), (0xe50b_1137, 20, 20),
    (0xe602_bd89, 15, 0), (0xe619_434a, 24, 20), (0xe634_3e11, 25, 50), (0xe661_280a, 15, -10), (0xe742_bd00, 15, 80), (0xe989_04df, 26, 60), (0xe9c3_8bc1, 7, 60), (0xeb20_cc79, 24, 30),
    (0xeb86_be41, 15, -80), (0xebd5_c74c, 21, -60), (0xebd6_2fc0, 17, -90), (0xec95_3a4a, 17, -10), (0xed69_6a27, 24, -70), (0xedd1_4c8a, 5, 0), (0xee37_91e9, 19, 100), (0xef25_13c3, 20, 30),
    (0xef4f_4a05, 11, 60), (0xef69_1e9f, 23, 20), (0xefc1_259f, 20, 70), (0xeff8_0fdd, 14, -100), (0xeffb_d5b5, 13, 80), (0xf088_78e9, 21, -90), (0xf10d_b4ee, 1, 80), (0xf2a8_9be2, 20, 40),
    (0xf40a_d0f6, 22, -60), (0xf4c4_09ac, 17, -40), (0xf7f3_b859, 14, -90), (0xf8cd_0eeb, 25, 0), (0xf8d7_e922, 22, 40), (0xf8f8_4887, 16, -60), (0xfb58_0cc8, 24, -50), (0xfb96_9d19, 25, 100),
    (0xfb97_1e2e, 17, -60), (0xfdc4_8c88, 19, 10), (0xfe02_9ee3, 26, 0), (0xff83_119d, 26, 100),
];
/// The pieces of the whole body, and those a few characters have of their own where the exercise goes: hundredths by zone.
#[rustfmt::skip]
pub const OF_THE_WHOLE: [(u32, [i8; ZONES + 1]); 37] = [
    (0x00cc_9f4b, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, NONE]),
    (0x01b5_8f25, [100, 20, NONE, 50, 30, 70, 30, 25, 80, 80, 40, 50, 75, 100, 0, 8, 0, NONE, -16, 1, NONE, -32, NONE, 20, -14, 0, NONE]),
    (0x029a_864c, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, NONE]),
    (0x14e8_a1e0, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, NONE]),
    (0x1682_8a7a, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -70, -70, -70, -70, -70, -70, -70, -70, -70, -70, -70, -70, NONE]),
    (0x1bd1_12a7, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -90, -90, -90, -90, -90, -90, -90, -90, -90, -90, -90, -90, NONE]),
    (0x271c_aca6, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -80, -80, -80, -80, -80, -80, -80, -80, -80, -80, -80, -80, NONE]),
    (0x2dbd_62d3, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -10, -10, -10, -10, -10, -10, -10, -10, -10, -10, -10, -10, NONE]),
    (0x31c1_e632, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, NONE]),
    (0x36fa_d0fe, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -40, -40, -40, -40, -40, -40, -40, -40, -40, -40, -40, -40, NONE]),
    (0x4515_b980, [90, 20, NONE, 35, 9, 55, NONE, 15, 70, 75, 29, 35, 55, 100, -26, 8, 0, NONE, 0, 0, NONE, -32, NONE, NONE, -19, 0, NONE]),
    (0x4f4d_fe20, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -50, -50, -50, -50, -50, -50, -50, -50, -50, -50, -50, -50, NONE]),
    (0x4f4e_a24f, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, NONE]),
    (0x53f4_f9b8, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0x5fa9_4a74, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, NONE]),
    (0x656a_50c6, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, NONE]),
    (0x6624_cb13, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, NONE]),
    (0x75d9_6b01, [20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0x810a_e21c, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -100, -100, -100, -100, -100, -100, -100, -100, -100, -100, -100, -100, NONE]),
    (0x87c3_7056, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -60, -60, -60, -60, -60, -60, -60, -60, -60, -60, -60, -60, NONE]),
    (0x900f_9e51, [10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0x9756_90c4, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -30, -30, -30, -30, -30, -30, -30, -30, -30, -30, -30, -30, NONE]),
    (0xa126_4612, [60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xac77_002e, [40, 20, NONE, NONE, 7, 20, NONE, NONE, 50, 40, 0, 0, 10, 20, 20, 25, 20, NONE, 0, 8, NONE, 15, NONE, NONE, 6, 50, NONE]),
    (0xb452_eb93, [50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xb49b_8869, [80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, 80, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xb94a_92df, [70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xc017_7e17, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, NONE]),
    (0xc867_9107, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, NONE]),
    (0xc91c_e06d, [NONE, 80, 20, NONE, NONE, NONE, NONE, NONE, NONE, 20, NONE, 20, NONE, NONE, -70, NONE, -20, -40, -40, -30, -40, -60, -40, -10, -40, NONE, NONE]),
    (0xc9e0_b64b, [90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xd181_2c67, [30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xdb2f_3af2, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, NONE]),
    (0xdbae_3055, [100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xedec_524e, [NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, -20, -20, -20, -20, -20, -20, -20, -20, -20, -20, -20, -20, NONE]),
    (0xf63c_6e35, [40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, 40, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE]),
    (0xf8be_3faf, [NONE, NONE, 20, NONE, NONE, NONE, NONE, NONE, NONE, 20, NONE, 20, NONE, NONE, -20, NONE, NONE, -40, NONE, -30, 20, 10, -40, -10, -20, NONE, NONE]),
];
/// The presets of a zone of muscle: 0, 0.2, 0.4, 0.6, 0.8 and 1.
#[rustfmt::skip]
pub const MUSCLE_PRESETS: [[u32; 6]; 14] = [
    [0x1389_bc0e, 0xaeac_831b, 0x4689_3506, 0xdbbf_7438, 0x09bc_522d, 0xbd8b_d8d4],
    [0x128e_a28e, 0x97fb_a101, 0x361e_e419, 0x6dcc_521b, 0x16bf_18b2, 0xe34f_18da],
    [0x1108_aaf9, 0x9c31_7d7c, 0xe71b_9547, 0xc277_ceac, 0xf57a_b685, 0xa00b_bbcf],
    [0x232e_2674, 0x3624_5ea4, 0x8434_767a, 0xf20e_4ff8, 0x1a7a_1e8f, 0x2019_fbee],
    [0xee48_d998, 0xaec6_95ea, 0x935f_84f8, 0x0ca4_fa45, 0xd776_11ac, 0x4986_1b79],
    [0xf2ea_c77a, 0x57ce_caa5, 0x015c_9bc2, 0xdb3a_1eea, 0x0216_6ed6, 0x0037_742d],
    [0xeb48_d8a2, 0x57bb_624b, 0xd21c_d4c0, 0x732d_94b3, 0x0a63_c0a9, 0xbe37_7f17],
    [0x8c53_2922, 0x783b_a46f, 0xd9b0_60bb, 0x99b4_e2bd, 0xb09d_7816, 0x9140_9a3e],
    [0x6083_8163, 0xe982_0f6a, 0xf82f_aaa9, 0xe7c2_fe4c, 0x61d9_f07c, 0xa49f_e0a0],
    [0xbc94_7d09, 0x7a47_5b44, 0xde76_25d0, 0xfaaf_f2bb, 0x0cbe_18e3, 0x90ee_d9e4],
    [0xa693_fe91, 0x4cd0_9327, 0x1d8c_174b, 0x36da_068a, 0xfbd4_179f, 0x731f_57cb],
    [0xe9a2_f4c5, 0x8ee4_c26f, 0xeb49_075f, 0x7ae9_9fe2, 0x5e4b_68e6, 0x6c8f_7bcc],
    [0xcd4a_be0e, 0x8e43_7119, 0x4f01_f94b, 0xa8fd_2b0c, 0xb0fc_a365, 0x8350_d8e8],
    [0xa161_ddf8, 0xf3b8_e4ce, 0xfc39_5437, 0xbaf7_d2f5, 0xdf80_9e1a, 0x78eb_830d],
];
/// The presets of a zone of weight: from -1 to 1, 0.1 each.
#[rustfmt::skip]
pub const WEIGHT_PRESETS: [[u32; 21]; 12] = [
    [0xd5f5_ef3a, 0xc7fd_3df7, 0x6a3b_1130, 0x057e_bfad, 0x66e8_7ed7, 0x8aaf_c7dd, 0x6fd4_8e8b, 0x73fe_a0cb, 0x6362_7c63, 0x5c90_701f, 0xfef7_9648, 0x653b_05d9, 0x0d0f_56ab, 0xdc9b_6ddc, 0x4d9f_d0fb, 0x4d08_59a8, 0x3be4_b885, 0x1313_df4c, 0x6377_00f5, 0x2ca2_f976, 0x4a8c_f076],
    [0x52c2_a147, 0xc6f8_71ee, 0x3342_0a4f, 0xaf55_83cc, 0xa1d4_ab13, 0xb8a4_d87f, 0x0480_e996, 0x8cb7_7b31, 0xebd1_e698, 0xaee2_ee3f, 0x7ea7_da01, 0x8171_66de, 0x0d30_7d0a, 0x4d38_7c45, 0x5992_9c91, 0x94a7_9192, 0x02f1_6d3c, 0xeda4_4182, 0xb370_7883, 0x262d_5cdb, 0xb850_89a1],
    [0xbe62_db55, 0x3f48_4fad, 0xf80b_bfd9, 0x31da_b27a, 0xb313_3ca9, 0x6d72_6c4c, 0xd770_bf3b, 0x3ee7_0866, 0xa894_5aa7, 0x2e99_7217, 0x49bf_f1fc, 0xd0f4_2142, 0x6139_be3f, 0x9a72_b1d0, 0x92f8_9fb4, 0xed98_5612, 0x4e61_140e, 0xb160_5b2b, 0x212d_3797, 0x2486_3f69, 0xf46b_7b3d],
    [0x3294_c145, 0x0797_1cc1, 0x87df_1eb3, 0xaa3f_602f, 0x375b_7ba5, 0x28f0_08c6, 0xc15c_3a80, 0x8253_14b3, 0xedf0_ed51, 0xe5d1_0711, 0xdcf6_ec0c, 0xe7af_2e78, 0xb505_c12e, 0xce78_e060, 0xc5c0_500f, 0x6b68_982d, 0x5438_eaee, 0x247e_f46f, 0xe2ae_71e7, 0xca6f_c732, 0x7711_1eba],
    [0x7304_5cce, 0xc42f_4363, 0x0fda_60ac, 0xa687_8a54, 0x3ba7_b17a, 0x1b66_edf5, 0x3672_a950, 0x2f92_988c, 0xe74c_0460, 0x83b5_3978, 0x8788_7b13, 0xddea_5017, 0xaa52_eaf1, 0x0d65_b005, 0x2736_6286, 0x5dad_4e27, 0x3faa_9102, 0xaa2c_f751, 0x243e_ea4f, 0xdff5_6e59, 0xcddb_835a],
    [0x1409_3e89, 0x7d24_af2d, 0xacba_0d67, 0x2449_76d8, 0xd965_68d9, 0xa88b_0b0d, 0xfc8c_b15b, 0xcfd3_d282, 0xe294_02d2, 0xdee2_fa80, 0x59d6_8116, 0xa232_feca, 0x77ca_a8f6, 0xd13b_6a87, 0x27f3_9962, 0x4a8f_df1a, 0x32b8_1aa2, 0x5bac_6b2a, 0x638b_7a08, 0x6487_faa1, 0xd416_d2f2],
    [0x2a1e_dcb4, 0x2bd1_9a94, 0xeb29_9a49, 0x5f45_faa8, 0xa400_853c, 0x42c0_43dd, 0x24b7_1bf0, 0x2ce6_b8ff, 0xf2b4_c33c, 0x8399_6877, 0x03a8_a0bd, 0x23fa_c527, 0xb73b_eee7, 0xe237_bb12, 0x4522_8d3e, 0xb722_6fd4, 0x814a_0784, 0x938d_fe8c, 0xa47c_9ae9, 0x54e1_fa81, 0xaf1c_fa27],
    [0x34a0_ce69, 0xf0b7_d1f0, 0xa9b4_c410, 0x113a_8fd2, 0x74c2_5334, 0x1b74_a65e, 0x52fb_121e, 0xb487_51ed, 0xb13e_d8bf, 0x262c_b3d9, 0xf994_31d3, 0xf446_cf61, 0xc798_7519, 0x9597_0faf, 0xfa3a_d825, 0x9236_feb7, 0x774a_c7ff, 0xaec7_b598, 0x83d0_decb, 0x03d1_6692, 0x7df6_ad63],
    [0x72ba_9cd7, 0xeb98_a560, 0xc3e3_54b2, 0x8db4_6ffd, 0xc600_5f9c, 0x6578_1d45, 0x343c_b9e7, 0x9ca4_9135, 0x3ad4_f5df, 0x98ff_07aa, 0x15d0_51ea, 0xea78_baee, 0x1c48_1fb4, 0x5bd0_96cc, 0x7627_cc9e, 0xfa9b_568f, 0x636c_2a33, 0xf8af_ba9c, 0x6c67_a336, 0x0e3e_e812, 0xd7a3_1ed2],
    [0xb10e_0f4b, 0x3b9c_bc77, 0x682a_144d, 0xf62a_b3d4, 0xb3da_2dcc, 0xfa39_3e31, 0x0e00_e4a8, 0xaafa_a1c1, 0xb7c2_3a70, 0x135f_4f0d, 0x1976_4f3c, 0xa1b6_7d31, 0x959c_eae6, 0x6af0_11e5, 0xf310_a800, 0xe76a_8d7c, 0x7918_2459, 0x4b9f_5828, 0x23c8_fc0c, 0x68fa_82ba, 0x73fb_1f4a],
    [0x0261_36cd, 0x070c_1a25, 0xba3e_82fb, 0x0ec2_2665, 0x0db8_a7ae, 0xe6e3_dd5d, 0x383c_8375, 0x9677_ba32, 0x09c0_a43a, 0xdd39_bd81, 0x3adf_a2d0, 0x2bb3_68cf, 0x6c8e_b1e1, 0x8582_6080, 0x3434_799d, 0x4201_9ab7, 0xcbd8_2b22, 0xbe0a_0c26, 0xcde7_309c, 0x289f_5a73, 0x34c3_f673],
    [0x567a_9fa6, 0xe9c7_cfd3, 0x853c_8a6a, 0xe207_42be, 0x74cf_8684, 0x4382_228a, 0x2a78_769c, 0xb2b6_85b6, 0x0c1e_332c, 0xf9af_8cef, 0x5b8a_0672, 0x8f63_4aee, 0xd9d0_e120, 0x355d_94ac, 0x2f21_894c, 0xb4cb_f4c2, 0xfbd7_81a0, 0x9a19_bd1e, 0x531d_2dc2, 0x8d79_1885, 0x41f0_2964],
];
/// What a level adds, in ten thousandths: to each zone of muscle that part of what it lacks, to each of weight just that.
pub struct Gain {
    pub muscle: [i32; 14],
    pub weight: [i32; 12],
}
/// A woman's body, from Lucia's pieces: muscle 1 to 4 and 4 with steroids; muscle 1 and 2 with weight; weight 1 to 3.
#[rustfmt::skip]
pub const WOMANS: [Gain; 10] = [
    Gain { muscle: [2500, 2500, 2444, 2500, 1200, 0, 0, 1200, 2000, 2500, 2500, 2000, 0, 0], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [5000, 5000, 5000, 5000, 2500, 0, 0, 2500, 3000, 5000, 5000, 3500, 0, 0], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [10000, 10000, 5556, 7500, 2500, 3000, 0, 10000, 5000, 5000, 7000, 3500, 7000, 0], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [10000, 10000, 5556, 10000, 2500, 4000, 0, 10000, 6000, 5000, 7000, 3500, 8000, 0], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [10000, 10000, 5556, 10000, 2500, 5000, 0, 10000, 6000, 5000, 7000, 6000, 8000, 0], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [3000, 2500, 2444, 2500, 1200, 2000, 0, 1200, 2000, 2500, 2500, 2000, 1000, 0], weight: [1300, 1000, 1600, 1300, 600, 1000, 1500, 1300, 1000, 0, 600, 2000] },
    Gain { muscle: [4000, 5000, 5000, 5000, 2500, 2000, 0, 1200, 2500, 2500, 5000, 2000, 1000, 0], weight: [1300, 1000, 1600, 1300, 600, 1000, 1500, 1300, 1000, 0, 600, 2000] },
    Gain { muscle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weight: [1300, 1000, 1600, 1300, 600, 1000, 1500, 1300, 1000, 1000, 600, 1000] },
    Gain { muscle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weight: [1500, 2000, 2000, 2300, 1200, 2000, 2000, 2000, 2000, 2000, 1500, 2000] },
    Gain { muscle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weight: [2500, 3000, 3000, 3500, 2400, 2500, 3000, 3000, 3000, 2500, 2500, 2500] },
];
/// A man's, from Jason's: muscle 1 to 3; muscle 1 and 2 with weight; weight 1 to 3.
#[rustfmt::skip]
pub const MANS: [Gain; 8] = [
    Gain { muscle: [2000, 0, 0, 2000, 217, 1667, 0, 1500, 0, 2326, 1753, 0, 2000, 2000], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [6000, 0, 0, 3500, 217, 2500, 0, 1500, 2500, 4186, 2784, 714, 4000, 4000], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [10000, 0, 0, 5000, 2391, 5000, 3000, 2500, 5000, 5349, 3814, 2857, 6667, 6667], weight: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    Gain { muscle: [2000, 0, 0, 3000, 3152, 5000, 0, 1500, 5000, 7674, 1753, 2857, 6667, 6667], weight: [5300, 2200, 2600, 0, 0, 100, 4400, 3400, 0, 2000, 2700, 900] },
    Gain { muscle: [2000, 0, 0, 3000, 3152, 5000, 0, 1500, 5000, 7674, 1753, 2857, 6667, 6667], weight: [5300, 2200, 2600, 0, 0, 100, 4400, 3400, 0, 2000, 2700, 900] },
    Gain { muscle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weight: [3600, 900, 1000, 0, 0, 800, 0, 3400, 0, 0, 1700, 2900] },
    Gain { muscle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weight: [4600, 1700, 2000, 0, 0, 800, 0, 3900, 0, 0, 2000, 5900] },
    Gain { muscle: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], weight: [5600, 2200, 3000, 0, 500, 1700, 4400, 5000, 3100, 4000, 2700, 7900] },
];
/// The pieces a few characters have of their own where the exercise goes: the preset of the whole body and those of their variant.
#[rustfmt::skip]
pub const OF_THEIR_OWN: [(u32, u32, [u32; 2]); 5] = [
    (0x01b5_8f25, 0x6bd4_3b17, [0x0000_0000, 0x0000_0000]),
    (0x4515_b980, 0x784a_f651, [0x0000_0000, 0x0000_0000]),
    (0xac77_002e, 0x22e9_9b30, [0x6f4a_6b54, 0x9283_58be]),
    (0xc91c_e06d, 0x0daf_569b, [0x0000_0000, 0x0000_0000]),
    (0xf8be_3faf, 0x1b93_f264, [0x0000_0000, 0x0000_0000]),
];
/// The torsos made from these have a relief of their own: up to which level of muscle and of weight it is kept.
#[rustfmt::skip]
pub const KEEPS: [(u32, u8, u8); 12] = [
    (0x0f61_95a2, 1, 1),
    (0x4a29_0db3, 1, 1),
    (0x54e5_6996, 1, 3),
    (0x5d8e_d1f5, 1, 3),
    (0x904b_9e7a, 1, 3),
    (0xa646_18da, 2, 1),
    (0xc4ff_7635, 4, 1),
    (0xcec4_2742, 1, 3),
    (0xd43f_473d, 1, 3),
    (0xe140_a6b3, 1, 3),
    (0xee1d_ee1c, 1, 3),
    (0xfae5_1b9c, 1, 3),
];
