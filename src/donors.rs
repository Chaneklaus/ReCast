//! Whose movement group each character has: what `anim` puts in the copy of the lead's group.
//!
//! The game takes a ped's group from the ped's card (`[component 0x12 +0x88]+0x64`) if that names one,
//! else from the personality, else from the model's record (`+0x1fc`), in game+0x4f8c00. While a lead is
//! built from a character's model the card (`+0x218`, found in game+0xb4aad0) and that word are the
//! lead's own, lent (`wears::RECORD_LENT`), and the leads' cards name no group: it is then `lucia` or
//! `jason`, and the character's is looked up here. (A ped may be made with a card given for it alone; if a
//! lead ever is, the log's line on the player tells, and the copy is not put.)
//!
//! The record's word is read as the game runs; the cards' groups, the personalities' and the draws are not,
//! and are written down here from the game's files (1.0.2.1: data.rpf #574, #397 and #546, packs.rpf #59).

/// Women's and men's common groups. They are draws, not groups: see [`LISTS`].
pub const WOMEN: u32 = 0x4847_b903;
pub const MEN: u32 = 0x54a8_d17b;

/// The walks Mandy can use, with their weights in the draw: those of every woman without a group of her own.
#[rustfmt::skip]
pub const STYLES: [(u32, u32); 14] = [
    (0x3c5c_31c6, 2), (0x513b_5bac, 2), (0x62f5_ff21, 2), (0x2ca0_9277, 2), (0x4062_b9fb, 2), (0x0861_c9fa, 2), (0x1a20_6d77, 2),
    (0xe3b5_00a1, 2), (0x7d00_4694, 1), (0xcf99_ebc6, 1), (0x99df_8052, 1), (0x43a5_45a3, 1), (0x8f29_dccb, 1), (0x9a67_f347, 1),
];
/// The men's.
#[rustfmt::skip]
pub const MENS: [(u32, u32); 13] = [
    (0xfe7a_53ca, 2), (0x0cc7_f065, 2), (0x9e2a_9300, 2), (0xe3ec_1e86, 2), (0xf788_c5bf, 2), (0x0552_6152, 2), (0x8b0e_6ccc, 2),
    (0xb5d1_4d80, 1), (0x8f61_00a0, 1), (0x830e_67fb, 1), (0x0e2a_418b, 1), (0x1fff_e536, 1), (0x68a8_f683, 1),
];

/// The names that are a draw among several groups, or that stand for another. Any other name is one group.
#[rustfmt::skip]
pub const LISTS: [(u32, &[(u32, u32)]); 15] = [
    (WOMEN, &STYLES),
    (MEN, &MENS),
    (0x467f_4fb8, &[(0x4c34_65f3, 1), (0x399a_c0c0, 1)]),
    (0x4278_f508, &[(0x0e2a_418b, 1), (0x1fff_e536, 1), (0x68a8_f683, 1)]),
    (0x35a6_933d, &[(0xbb04_1774, 1), (0xc949_b3ff, 1), (0xfe7a_53ca, 1), (0xe3ec_1e86, 1), (0xf1be_ba2b, 1)]), // elderly_male
    (0x54cc_52eb, &[(0x0a8f_7df3, 1), (0xebbc_404d, 1), (0x3c5c_31c6, 1), (0x513b_5bac, 1), (0x62f5_ff21, 1)]), // elderly_female
    (0x45ef_fad7, &[(0xc45c_456a, 1), (0x1621_e8f4, 1), (0xe367_8380, 1)]), // women, refined
    (0x5d5e_b52b, &[(0xf9b5_c42a, 1), (0x18c5_826d, 1), (0x0b08_e6f8, 1)]), // men, refined
    (0x6b0f_920f, &[(0x6b0f_920f, 1), (0x0e20_0e7b, 1), (0xf8c9_e3cf, 1)]), // cop_male
    (0xe520_eb44, &[(0x0e20_0e7b, 1), (0xf8c9_e3cf, 1)]), // security_guard_male
    (0x3f7a_4b15, &[(0x1df9_92bb, 1)]), // stripper_female
    (0x53ac_7707, &[(0xbf10_1673, 2), (0x0e2a_418b, 1), (0x1fff_e536, 1), (0x68a8_f683, 1)]), // stripper_male
    (0x6caf_20a8, &[(0xb1ed_80cc, 2), (0xae35_7954, 2), (0xa06f_ddc9, 2), (0x43a5_45a3, 1), (0x8f29_dccb, 1), (0x9a67_f347, 1)]), // young_sexy_female
    (0x6053_8b09, &[(0x97ae_04a8, 1), (0xa57f_a04b, 1), (0x258c_2062, 1), (0x7c1d_cd84, 1)]), // men, a gang
    (0xb3f2_f611, &[(0xe3dd_c509, 1), (0xf223_6194, 1)]), // homeless_male
];

/// The characters whose card names a group: model key, group. It goes before the record's.
#[rustfmt::skip]
pub const CARDS: [(u64, u32); 30] = [
    (0xf9b2_513a_fa3d_b54c, 0xbea8_3ab0), // abel
    (0xd373_0322_0d88_ba9f, 0xdb6a_7863), // alvan_west
    (0xe964_8a99_e287_0f62, 0x8619_9a43), // andrea
    (0x8a7a_70e9_6c6f_56a8, 0x8f0d_f28c), // andres_deleon
    (0xff74_081f_cec5_d72f, 0x23d7_cc38), // arnold_rubio
    (0x83b2_f7d6_6155_d398, 0x2068_e5a2), // baeluxe
    (0xa104_9361_f5e5_884c, 0xeae1_a516), // beefslap
    (0xd688_3f21_19d3_cf93, 0x6daf_447e), // billy
    (0x1ac3_3233_2a7e_7c3f, 0x1f65_9468), // boobie
    (0xb691_2a80_ed6c_91a8, 0x2913_c629), // brian
    (0x78b2_6fde_4636_0cd8, 0xf755_0e55), // cal
    (0x83f6_7ab7_9345_8094, 0x715d_2c95), // donnie
    (0x89a8_c70f_dd15_86b4, 0xf594_7b23), // dr_bill
    (0x7bec_e054_2858_499b, 0x1fef_187b), // drequan
    (0x9778_d525_1724_f0bc, 0x7031_448e), // dunk
    (0x07f3_03f5_6853_e280, 0xa697_3250), // dylan_mac
    (0xa09a_5736_adfb_f1cc, 0x3a5a_51d5), // francisco_delgado
    (0xfc9a_0835_7559_795f, 0x0f45_0ed3), // giorgio_gallo
    (0xd52b_14ab_471f_5eb6, 0xb4e5_fe07), // kai
    (0x0e60_896e_7de0_2d39, 0x873c_07c8), // kordell_grant
    (0xf096_e6b4_aad3_0ec3, 0x9b8d_3735), // kyle
    (0x76c9_1ba0_f537_9a32, 0x9c8c_b2dc), // moses_watkins
    (0x51bb_15fe_7648_13b4, 0x3ca5_712a), // nate_bozer
    (0x8f45_2476_fe52_d30e, 0x2a1f_61b7), // papa_audacity
    (0x95fd_e926_9319_160e, 0xfaef_0407), // raina_koleva
    (0x0520_920f_df95_1443, 0x8576_521b), // raul
    (0x607d_06da_3e30_8a2c, 0x4840_ca37), // roxy
    (0x93c2_cf38_3849_8dd7, 0x5819_7a18), // valentina
    (0x7659_6606_902d_a9b0, 0x01d2_7a98), // wyman
    (0x045a_c109_d956_7a91, 0xe39d_5458), // zach
];

/// The characters whose personality names a group other than their record's: model key, group. It goes after
/// the card's and before the record's. The personality's style (data.rpf #397) gives it by sex, by age (Old or
/// Young, taken from the tag of the character's own outfits) and by the personality's tags.
///
/// Not here, as the files do not settle it, and so by their record's word: with outfits of two ages that give
/// two groups, buck_wilder, cass, freddie, jaylah, jordan, lucia_dad, mangrove_hunter, marissa_tercio, mattia,
/// nancy_buchanan and tal_sr; with a personality that is not in the table, bianca_celestino,
/// delights_bartender, sam_the_bookie, shane, the_destroyer and theimmigrator.
#[rustfmt::skip]
pub const PERSONALITIES: [(u64, u32); 103] = [
    (0xe7e0_14d4_8297_4e05, 0x467f_4fb8), // anchor_bartender
    (0x479c_8a2e_accf_ea5b, 0x35a6_933d), // andrew_node
    (0xf2e1_4bd4_fceb_b54f, 0x45ef_fad7), // andy
    (0x0870_a89d_fbaa_8de1, 0x54cc_52eb), // annabelle
    (0x3e0f_b176_76e5_6192, 0x9b8b_72e0), // artim
    (0x78b5_0373_8907_ce36, 0x35a6_933d), // aussie
    (0x34e7_08a2_3009_ddb6, 0x45ef_fad7), // bailey
    (0x7591_e369_2bc9_a4f6, 0x53ac_7707), // bar_dancer
    (0xea6f_af33_f6c8_2d0c, 0x5d5e_b52b), // benedict_halifax
    (0x2b7c_732f_aac1_d224, 0x35a6_933d), // bert
    (0x40be_76d2_b392_2bdb, 0x9b8b_72e0), // bledar
    (0x80a5_a1f3_95cf_db51, 0x9bb1_9236), // bones
    (0x9e6e_a7cb_5629_a1d7, 0x35a6_933d), // brian_bradley
    (0xb288_3d6f_ed95_68b5, 0x35a6_933d), // buddy_krever
    (0x1f43_afcf_42af_58b2, 0x9b8b_72e0), // burim
    (0xae4a_ccbf_8394_6854, 0x6b0f_920f), // castro
    (0x5e8e_3f07_b896_5f5a, 0x45ef_fad7), // cellerica_cassie
    (0x7f84_2b00_70d1_575e, 0x45ef_fad7), // cellerica_jenna
    (0x1a27_d838_33e2_3b98, 0x45ef_fad7), // cellerica_lauren
    (0x852e_7064_e03c_2d7f, 0x45ef_fad7), // cellerica_megan
    (0xd0bd_2689_fb60_cc6e, 0x45ef_fad7), // cellerica_natalie
    (0xe587_1d63_e028_03c6, 0x35a6_933d), // cesar_navarro
    (0x9791_40b5_4d3c_357b, 0x35a6_933d), // chester_fuller
    (0xbe3d_fbe5_e49a_3b8d, 0x35a6_933d), // chuck
    (0x1132_1b77_96de_d18d, 0x467f_4fb8), // cordite_brown
    (0xff46_43a0_ddd8_fa46, 0x35a6_933d), // dante_fresh
    (0xf865_25c8_b70a_3672, 0x9b8b_72e0), // dardan
    (0x16ef_8d8f_bb7f_364e, 0x9b8b_72e0), // dealergoon_joe
    (0x9f1e_a99d_7003_7edb, 0x9b8b_72e0), // dealergoon_milton
    (0x96d9_2d9f_2d39_d637, 0xe520_eb44), // delights_bouncer
    (0x4a7d_c1c2_2168_6fa7, 0x35a6_933d), // delights_dj
    (0xdfd6_736e_ae43_be37, 0x6b0f_920f), // dirtycop_01
    (0x1bea_588a_cacf_75ad, 0x6b0f_920f), // dirtycop_02
    (0x2b0c_04be_04a7_8598, 0x5d5e_b52b), // dodo_steve
    (0x3294_430c_a07d_09df, 0xcc92_7547), // dorean
    (0xed44_5a06_2884_53de, 0x35a6_933d), // dr_merle
    (0x0f5d_0647_38f8_c03e, 0xb3f2_f611), // dumpster: the game draws it for him 3 times in 4
    (0xd326_3019_b60a_28d1, 0x9b8b_72e0), // ej_billysgang
    (0x76ea_8fae_9274_d7cb, 0x54cc_52eb), // emelda
    (0x5678_8e20_5efa_6c5b, 0x35a6_933d), // enrique_romero
    (0x8d5d_af70_f32c_ac46, 0x9b8b_72e0), // erjon
    (0xa783_2c67_cbfb_22de, 0x95ba_49b2), // ernesto
    (0x0f44_9c92_0c32_c876, 0x45ef_fad7), // evelyn_andrews
    (0xc0e7_588f_4ebe_c5f4, 0x35a6_933d), // farmer_ronny
    (0xb530_f1d8_bea1_bb96, 0x9b8b_72e0), // felipe
    (0xa1e0_ca17_9609_4e61, 0x54cc_52eb), // firewitch
    (0x89a8_12a4_b73a_f802, 0x6b0f_920f), // gustavo_herrera
    (0xc5d1_fa60_ff5a_277f, 0x35a6_933d), // herbert_watson
    (0x7412_52ef_7531_1613, 0x35a6_933d), // hotel_playboy
    (0xd873_1427_ebea_e732, 0x54cc_52eb), // hotel_widow
    (0x2b08_683b_1676_08fb, 0x54cc_52eb), // iris
    (0xffc7_a298_fa5e_0088, 0x3f7a_4b15), // jada_watts
    (0xfcf7_7edd_7160_46eb, 0x3eb4_0806), // jalen_wang
    (0xc8ad_1209_85b7_8ed9, 0x9b8b_72e0), // jasir
    (0x8d8e_ad86_5b4f_77ad, 0x35a6_933d), // jeff
    (0x90c2_e567_5897_ee6a, 0x467f_4fb8), // joe_lannuzzi
    (0x6a56_2fc9_f367_4628, 0x35a6_933d), // jose_bermudez
    (0x96d3_ea1d_9b86_6484, 0x35a6_933d), // kenny_brewster
    (0xb42a_05c2_2f1b_c892, 0x35a6_933d), // kent_andrews
    (0xa27c_3730_945b_0c1c, 0x35a6_933d), // kenton_rees
    (0xc9aa_e113_15f5_9002, 0x349c_e188), // kevin_kueh
    (0x5d69_5ad7_fa3b_d255, 0x9b8b_72e0), // lavaughn
    (0xef81_c48f_4bd4_0add, 0x3f7a_4b15), // lexy_campbell
    (0xda3d_607f_0cd5_5424, 0x54cc_52eb), // linda
    (0x4cb4_5e27_5795_d02a, 0xc54d_f5fa), // liz_jackson
    (0x02df_496e_0482_eb58, 0x54cc_52eb), // lori
    (0x6fbc_d378_1c5f_d4d0, 0x95ba_49b2), // manuel
    (0x9e28_4887_cdd9_4a13, 0x9b8b_72e0), // marcel
    (0x05e3_4e14_2a69_ab81, 0x6b0f_920f), // mendez
    (0xac32_2d97_811b_1901, 0x54cc_52eb), // mia
    (0x3e7b_2bd3_47f8_ebc5, 0x54cc_52eb), // mommy
    (0x2d01_873c_887f_0976, 0x45ef_fad7), // nicole
    (0x8137_9303_f4ec_add1, 0x35a6_933d), // omar_dawoud
    (0xce2c_08b1_3d84_309f, 0x35a6_933d), // parole_officer
    (0x6e4e_ef2f_33f4_1eeb, 0xcc92_7547), // party_exassist
    (0x643c_be8a_dddc_9c02, 0x35a6_933d), // percy
    (0xb39a_6081_10a5_6c9d, 0x6b0f_920f), // pete_galecki
    (0xb1f3_7f6d_a0f3_b21d, 0x35a6_933d), // pilot_pete
    (0x229f_c8ca_df67_2d36, 0x35a6_933d), // pool_shark
    (0x60c2_ed33_168c_a0ab, 0x3f7a_4b15), // pricilla_pace
    (0x802a_4242_f589_99e5, 0x6053_8b09), // raymond
    (0x8e62_d235_5b08_25dd, 0x54cc_52eb), // rhonda
    (0xccff_c6ca_24ec_3de3, 0x9b8b_72e0), // ricky_billysgang
    (0x86a6_f855_9532_c11b, 0x54cc_52eb), // rita
    (0xf21b_7db3_c98f_9a00, 0x467f_4fb8), // rob_car_salesman
    (0x0067_870d_2444_5e05, 0x35a6_933d), // royce
    (0x5d04_0bc4_a4cf_ce56, 0x6705_e748), // sam_billysgang
    (0x3746_f6d0_a9f1_51e2, 0x4278_f508), // sandy
    (0x30f6_02cd_4a50_2db8, 0x54cc_52eb), // scarlet_sun
    (0x138d_0fad_85de_3de1, 0x6caf_20a8), // selina: the game draws it for her 4 times in 5
    (0xf46e_b42f_183d_d48b, 0x54cc_52eb), // shirley_baker
    (0x6231_8d82_e988_9b89, 0x9bb1_9236), // skinny
    (0x8b25_fb11_bca9_0835, 0x54cc_52eb), // stefanie
    (0x4568_0105_01d9_60a9, 0x9bb1_9236), // terro
    (0x8a44_009e_1f11_2be0, 0x35a6_933d), // the_president
    (0x44b2_f41f_ddb4_734b, 0x35a6_933d), // todd_bancroft
    (0xe105_5876_7ec5_39c2, 0x5d5e_b52b), // tyler
    (0x6205_2ce2_a2e0_8b1c, 0x9b8b_72e0), // tyrone_russo
    (0xd399_3191_eab0_1790, 0x349c_e188), // vinny_capsik
    (0x18cf_e8de_eb84_6f47, 0x6c41_a583), // viper
    (0x4578_6d24_edab_10d3, 0x467f_4fb8), // y_valet_svr
    (0x8382_622e_1338_4057, 0x3f7a_4b15), // zaria_luckett
    (0xe83f_8530_3d56_c1d2, 0x9b8b_72e0), // zeek
];

/// The slots of the walks by build.
pub const THIN: u32 = 0x3241_6ff3;
pub const HEAVY: u32 = 0xb1ae_be06;
pub const MUSCLE: u32 = 0xba36_579a;

/// The characters whose build changes their walk: model key, slot. The game asks for that slot in place of
/// Normal when the shape of the body passes a limit (data.rpf #62), but never for the groups `lucia` and
/// `jason`, whose names the copies keep. The shape is that of the pieces of the character's own outfits, the
/// same in all of them; the limits: thin, buttocks and hips at -0.5 or less; heavy, those and the belly at 0.7
/// or more; muscle, chest and shoulders at 0.5 or more.
///
/// Not here: burim, cecilia_richardson, jeff, kevin_kueh, liquid_wilson, phil_cassidy and swamp_witch, whose
/// outfits do not agree; lucia_dad, who passes two limits.
#[rustfmt::skip]
pub const BUILDS: [(u64, u32); 67] = [
    (0x82c9_b129_7f82_b78f, MUSCLE), // alex
    (0xdcd7_99a2_2742_14c5, MUSCLE), // bar_aviator1
    (0xcde8_de02_c10f_3125, MUSCLE), // bar_aviator4
    (0x9a81_fc51_9733_4865, MUSCLE), // benicio_banda
    (0x0feb_4e18_559a_ab0e, MUSCLE), // big_mike
    (0x40be_76d2_b392_2bdb, MUSCLE), // bledar
    (0x80a5_a1f3_95cf_db51, MUSCLE), // bones
    (0xf7ba_1474_2e80_440a, MUSCLE), // boobie_driver
    (0xda41_2f9f_9201_73bc, MUSCLE), // bret_vogel
    (0x665a_a079_7736_0262, HEAVY), // buck_wilder
    (0x9395_3b7a_0799_9c07, MUSCLE), // bush
    (0xae4a_ccbf_8394_6854, MUSCLE), // castro
    (0x0273_b686_1bee_4f7b, THIN), // chester
    (0x2beb_cc7a_03e6_177a, MUSCLE), // construction_boss
    (0x1132_1b77_96de_d18d, MUSCLE), // cordite_brown
    (0xf865_25c8_b70a_3672, MUSCLE), // dardan
    (0xda51_d9d7_6a9c_8cb1, THIN), // dave
    (0x9f1e_a99d_7003_7edb, MUSCLE), // dealergoon_milton
    (0x1210_d94b_bfef_7b56, MUSCLE), // diego_lamora
    (0xdfd6_736e_ae43_be37, MUSCLE), // dirtycop_01
    (0x1bea_588a_cacf_75ad, MUSCLE), // dirtycop_02
    (0x83f6_7ab7_9345_8094, THIN), // donnie
    (0x9778_d525_1724_f0bc, THIN), // dunk
    (0x8448_4aad_b4cd_7370, THIN), // erin_henshaw
    (0x8d5d_af70_f32c_ac46, MUSCLE), // erjon
    (0x8d60_4270_5e8a_dd98, MUSCLE), // fabi
    (0xb530_f1d8_bea1_bb96, MUSCLE), // felipe
    (0x0a68_95fe_9887_e668, THIN), // frankie_delight
    (0x078c_c801_9e6f_59cc, MUSCLE), // gabriel
    (0xfa11_175e_a847_539d, HEAVY), // gil_reynolds
    (0x7993_f6d0_7473_025a, HEAVY), // hector_bookie
    (0xfcf7_7edd_7160_46eb, MUSCLE), // jalen_wang
    (0xc8ad_1209_85b7_8ed9, MUSCLE), // jasir
    (0x4b71_4180_5efb_05e7, THIN), // jaylah
    (0x3540_f074_4e04_d1e1, THIN), // jeremy
    (0xceb6_a4f3_8c4b_2053, THIN), // joey
    (0x7fce_5acd_0ea9_27b3, MUSCLE), // kamal
    (0xa27c_3730_945b_0c1c, THIN), // kenton_rees
    (0x97eb_860b_08d7_bfb4, MUSCLE), // lance_the_dancer
    (0x4cb4_5e27_5795_d02a, MUSCLE), // liz_jackson
    (0x67bd_b9cc_6a2f_38bd, MUSCLE), // lucky_the_dancer
    (0x1624_e1a9_6e07_bb8e, MUSCLE), // maleek_rivers
    (0xcc12_cb6f_1bf6_4ee7, THIN), // mangrove_hunter
    (0xf1e4_4164_9d94_0c24, MUSCLE), // manny_muscles
    (0x0a23_1e3c_f60f_ec44, MUSCLE), // marco
    (0x3197_48de_90ce_237c, MUSCLE), // mario_the_dancer
    (0x514a_c8cd_0e5a_255b, HEAVY), // marv_carpenter
    (0x3f6f_7ec6_9874_889a, HEAVY), // merman
    (0x3e7b_2bd3_47f8_ebc5, THIN), // mommy
    (0x08e0_a12e_ad79_ff7f, MUSCLE), // nolan_crockett
    (0xce2c_08b1_3d84_309f, HEAVY), // parole_officer
    (0x862a_1f6f_a339_96df, HEAVY), // phil_jr
    (0x932f_1943_f1af_2247, MUSCLE), // pisswasser_nein
    (0xdc05_a04b_c981_f1f5, THIN), // pooch
    (0x802a_4242_f589_99e5, MUSCLE), // raymond
    (0xfc8b_0d7f_53e8_43cd, MUSCLE), // roscoe
    (0x4263_2003_5851_f59a, MUSCLE), // santiago_lamora
    (0xccc9_f72e_b8f1_7fbe, THIN), // sparky
    (0x866a_f8fd_d10e_b866, HEAVY), // sweat_juicy
    (0x6c08_84da_f00c_83f0, MUSCLE), // tal_dj_sj
    (0x4568_0105_01d9_60a9, MUSCLE), // terro
    (0x68eb_4cbe_3033_b00f, MUSCLE), // theimmigrator
    (0x5d4c_c92c_ff53_0693, THIN), // tub_drummer
    (0xe105_5876_7ec5_39c2, THIN), // tyler
    (0xd399_3191_eab0_1790, MUSCLE), // vinny_capsik
    (0x1099_8cca_d8ec_aa4c, HEAVY), // yolanda
    (0x8382_622e_1338_4057, HEAVY), // zaria_luckett
];

/// The slot of the walk by build of the character of `key`, if they have one.
pub fn build(key: u64) -> Option<u32> {
    BUILDS.iter().find(|b| b.0 == key).map(|b| b.1)
}

/// The sets of gestures the characters' records name (`+0x110`) that the game has (data.rpf #382). The others
/// hold `gen_male` or `gen_female`, which are none: their gestures come with their voice.
#[rustfmt::skip]
pub const GESTURES: [u32; 14] = [
    0x01d2_7a98, 0x0342_88c4, 0x25dd_20aa, 0x5476_436f, 0x7d44_1b46, 0x7e28_0129, 0x8806_5327,
    0x9007_43e9, 0x9181_b918, 0xb4e5_fe07, 0xc6dc_e8b5, 0xe3be_0cfc, 0xe434_c81a, 0xeb76_dbbf,
];

/// The groups of the character of `key`, with their weights in the draw; `file` is the word of their
/// model's record, if known. `None`: not known (yet).
pub fn of(key: u64, file: Option<u32>) -> Option<Vec<(u32, u32)>> {
    // Mandy has no group on her card, and her record's word is known.
    let known = if key == crate::roster::MANDY { Some(WOMEN) } else { CARDS.iter().chain(&PERSONALITIES).find(|c| c.0 == key).map(|c| c.1) };
    let name = known.or(file)?;
    Some(LISTS.iter().find(|l| l.0 == name).map_or_else(|| vec![(name, 1)], |l| l.1.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim::joaat, everyone, roster};

    #[test]
    fn whose_group() {
        let key = |id: &str| everyone::ALL.iter().find(|c| c.0 == id).unwrap().2;
        assert_eq!(MENS.iter().map(|s| s.1).sum::<u32>(), 20);
        assert_eq!((joaat("ambient_female"), joaat("ambient_male")), (WOMEN, MEN));
        // Mandy: the draw of 14, whatever her record holds by then.
        for file in [None, Some(WOMEN), Some(joaat("lucia"))] {
            assert_eq!(of(roster::MANDY, file).unwrap(), STYLES);
        }
        // The card first; else the record's word: a draw or a group.
        assert_eq!(of(key("andrea"), None).unwrap(), [(joaat("andrea"), 1)]);
        assert_eq!(of(key("roxy"), Some(WOMEN)).unwrap(), [(0x4840_ca37, 1)]);
        for id in ["cal", "raul", "drequan", "boobie"] {
            let group = joaat(if id == "boobie" { "boobie_ike" } else { id });
            assert_eq!(of(key(id), Some(MEN)).unwrap(), [(group, 1)], "{id}");
        }
        assert_eq!(of(key("vicki"), Some(WOMEN)).unwrap(), STYLES);
        assert_eq!(of(key("abe_gonzales"), Some(MEN)).unwrap(), MENS);
        assert_eq!(of(key("rosebud"), Some(joaat("rosebud"))).unwrap(), [(joaat("rosebud"), 1)]);
        assert_eq!(of(key("delights_bartender"), Some(0x467f_4fb8)).unwrap().len(), 2);
        assert_eq!(of(key("sandy"), Some(MEN)).unwrap().len(), 3);
        // Not known: said so, never guessed.
        assert_eq!(of(key("vicki"), None), None);
        // The personality between the two: a group, a draw, and a name that stands for a group.
        for file in [None, Some(MEN)] {
            assert_eq!(of(key("artim"), file).unwrap(), [(0x9b8b_72e0, 1)]);
            assert_eq!(of(key("pete_galecki"), file).unwrap(), [(joaat("cop_male"), 1), (0x0e20_0e7b, 1), (0xf8c9_e3cf, 1)]);
        }
        assert_eq!(of(key("jada_watts"), Some(WOMEN)).unwrap(), [(0x1df9_92bb, 1)]);
        assert_eq!(of(key("nicole"), Some(WOMEN)).unwrap().len(), 3);
        // Not settled by the files: the record's.
        for id in ["cass", "mattia", "sam_the_bookie"] {
            assert_eq!(of(key(id), Some(MEN)).unwrap(), MENS, "{id}");
        }
        assert_eq!([key("erin_henshaw"), key("yolanda"), key("big_mike"), key("vicki"), roster::MANDY].map(build), [Some(THIN), Some(HEAVY), Some(MUSCLE), None, None]);
    }

    #[test]
    fn the_cards() {
        assert_eq!([THIN, HEAVY, MUSCLE], ["thin", "heavy", "muscle"].map(joaat));
        for (i, (key, group)) in PERSONALITIES.iter().enumerate() {
            assert!(roster::offered().any(|c| c.2 == *key) && *key != roster::MANDY && *group != 0, "{key:#x}");
            assert!(CARDS.iter().chain(&PERSONALITIES[..i]).all(|c| c.0 != *key), "{key:#x}");
        }
        for (i, (key, slot)) in BUILDS.iter().enumerate() {
            assert!(roster::offered().any(|c| c.2 == *key) && *key != roster::MANDY && [THIN, HEAVY, MUSCLE].contains(slot), "{key:#x}");
            assert!(BUILDS[..i].iter().all(|b| b.0 != *key), "{key:#x}");
        }
        assert!(GESTURES.iter().all(|g| *g != joaat("gen_male") && *g != joaat("gen_female")));
        for (i, (key, group)) in CARDS.iter().enumerate() {
            assert!(roster::offered().any(|c| c.2 == *key), "{key:#x}");
            assert!(CARDS[..i].iter().all(|c| c.0 != *key) && *group != 0 && LISTS.iter().all(|l| l.0 != *group));
        }
        assert!(LISTS.iter().all(|l| !l.1.is_empty() && l.1.iter().all(|w| w.1 > 0)));
    }
}
