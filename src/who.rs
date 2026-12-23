//! What is known of everyone offered who is not in `roster.rs`: the name shown for theirs, the texts of the
//! game that name them, their pictures in the phone and their letters on the map. Written by tools/gen-who.py
//! from the game's own files (1.0.2.1), read 2026-12-22; what was told by eye is listed there.

/// Their letters on the map, by the name of our pictures of them in the game's lettering (`recast_ambient_<name>`,
/// `recast_overlay_<name>`). A mission's is the game's own picture (`letters::LETTERS`), or ours too
/// (`recast_mission_<name>`), and till that one is in, another's of the game with the very same letters (0: it has none).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Letter {
    Game(&'static str),
    Own(&'static str, u32),
}

pub struct Who {
    pub id: &'static str,
    /// Their name, as the game's own text of it has it, else as the menu shows it.
    pub name: &'static str,
    pub spanish: &'static str,
    /// For each of `people::LUCIA_ELSEWHERE`.
    pub elsewhere: [&'static str; 5],
    /// Their contact's picture, and their other one (0: none that shows them).
    pub pictures: [u64; 2],
    pub letter: Letter,
    /// The texts that name them for certain.
    pub named: &'static [u32],
}

pub fn of(id: &str) -> Option<&'static Who> {
    ALL.iter().find(|w| w.id == id)
}

impl Who {
    /// Their name in the language Lucia's is in.
    pub fn called(&self, lucia: &str) -> &'static str {
        match crate::people::LUCIA_ELSEWHERE.iter().position(|l| *l == lucia) {
            Some(i) => self.elsewhere[i],
            None => if lucia == "Lucía" { self.spanish } else { self.name },
        }
    }
}

#[rustfmt::skip]
pub const ALL: &[Who] = &[
    Who { id: "abe_gonzales", name: "Abe", spanish: "Abe", elsewhere: ["Эйб", "エイブ", "에이브", "亞伯", "亚伯"], pictures: [0x0d84_8287_7bfd_37c2, 0], letter: Letter::Game("ag"), named: &[
        0x0104_4934, 0x0411_d884, 0x0f9b_fbaa, 0x10d7_c704, 0x166a_0437, 0x1c6f_68e9, 0x22bb_89a0, 0x23cf_e122, 0x25ae_5f92, 0x2638_9e55, 0x2c9a_c660, 0x2d29_36c4,
        0x2fa7_0714, 0x388f_8ca4, 0x3b86_a19a, 0x4430_ee68, 0x4668_f488, 0x4940_94ab, 0x4f92_94ca, 0x6373_cbac, 0x63ef_ce86, 0x66cb_5d67, 0x6ceb_8449, 0x6d78_ee4d,
        0x701f_dbdc, 0x7342_dfd8, 0x75db_8c53, 0x77ef_717d, 0x85ff_2df2, 0x8783_c54d, 0x88b5_1d0a, 0x8990_0c27, 0x8f1d_e1d5, 0x9103_0874, 0xab58_9405, 0xb556_19a6,
        0xb59c_5139, 0xb6c8_f141, 0xb73c_0cb1, 0xbbb4_9ce4, 0xbbbd_e049, 0xcaae_8aa1, 0xd4d2_51cc, 0xd7c7_b56b, 0xdb3b_9f44, 0xe18a_e9f8, 0xe25b_e894, 0xe3d2_55f4,
        0xe70d_435e, 0xede5_8b03, 0xf21d_ea3d, 0xfa37_5633,
    ] },
    Who { id: "abel", name: "Abel", spanish: "Abel", elsewhere: ["Abel", "Abel", "Abel", "Abel", "Abel"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
    ] },
    Who { id: "alex", name: "Alex", spanish: "Alex", elsewhere: ["Алекс", "アレックス", "알렉스", "亞歷克斯", "亚历克斯"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
        0x0786_3e15, 0x33db_9f76,
    ] },
    Who { id: "ali", name: "Ali", spanish: "Ali", elsewhere: ["Ali", "Ali", "Ali", "Ali", "Ali"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
    ] },
    Who { id: "alicia", name: "Alicia", spanish: "Alicia", elsewhere: ["Alicia", "Alicia", "Alicia", "Alicia", "Alicia"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
    ] },
    Who { id: "alvan_west", name: "Alvan", spanish: "Alvan", elsewhere: ["Алван", "アルバン", "앨번", "艾爾文", "阿尔万"], pictures: [0, 0], letter: Letter::Own("aw", 0), named: &[
        0x49aa_bf42, 0xa832_40bc, 0xc88e_0d18, 0xccb0_09b7, 0xe0fe_67bb,
    ] },
    Who { id: "anchor_bartender", name: "Anchor Bartender", spanish: "Anchor Bartender", elsewhere: ["Anchor Bartender", "Anchor Bartender", "Anchor Bartender", "Anchor Bartender", "Anchor Bartender"], pictures: [0, 0], letter: Letter::Own("ab", 0), named: &[
    ] },
    Who { id: "hotel_playboy", name: "Andre", spanish: "Andre", elsewhere: ["Андре", "アンドレ", "안드레", "安德列", "安楚"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
        0x0e7a_ff6a, 0x4551_8f1a, 0x4824_b700, 0x7eab_9c85, 0xbfce_c6bb, 0xcdfd_6318, 0xf0ac_e287, 0xfa9c_0ddb,
    ] },
    Who { id: "andres_deleon", name: "Andrés", spanish: "Andrés", elsewhere: ["Андрес", "アンドレス", "안드레스", "安德列斯", "安德烈斯"], pictures: [0x8718_d2e7_fc0d_5072, 0], letter: Letter::Game("al"), named: &[
        0x0388_3cf6, 0x1915_062c, 0x1b61_31ac, 0x1f5c_67d6, 0x22ab_5584, 0x2acc_9caa, 0x2afd_4067, 0x33bd_5902, 0x353b_55c8, 0x39e2_1824, 0x3c09_4979, 0x3d56_3ff4,
        0x414b_35b2, 0x4365_f90b, 0x43dc_09e8, 0x484a_d897, 0x4c4d_d2c0, 0x4d3b_5d0f, 0x4f92_94ca, 0x5773_08d9, 0x57ca_d699, 0x59dd_7836, 0x5d49_bc4b, 0x5ef9_5fa0,
        0x653a_48f1, 0x6d88_c2ac, 0x7569_d44a, 0x7e7d_13fb, 0x8561_8565, 0x85b4_0fa1, 0x927f_82c7, 0x931d_0bb5, 0x9b0e_d778, 0x9cbe_c1e8, 0x9df4_fdb7, 0xa491_1b36,
        0xa609_5a39, 0xa746_d67d, 0xa7de_e58f, 0xa968_46c3, 0xaced_e2d0, 0xb2ac_be7c, 0xbb41_0134, 0xbe32_f5bf, 0xc05f_63d5, 0xcaba_e119, 0xcb17_50dc, 0xd0bb_a3ea,
        0xd56f_8128, 0xd832_ab5e, 0xd9e9_9b1e, 0xdbf2_c130, 0xe0bd_82df, 0xe47e_82ca, 0xeefd_5c44, 0xf0ae_cd45, 0xf30a_ad3a, 0xf3aa_49a7, 0xf5a0_604f, 0xf84a_8bc6,
        0xf932_90d8, 0xfa19_0408, 0xfdc5_6345, 0xfdd2_4e53, 0xfe95_dc41,
    ] },
    Who { id: "hollow_earther", name: "Andrew", spanish: "Andrew", elsewhere: ["Эндрю", "アンドリュー", "앤드류", "安德魯", "安德鲁"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
    ] },
    Who { id: "andrew_node", name: "Andrew", spanish: "Andrew", elsewhere: ["Эндрю", "アンドリュー", "앤드류", "安德魯", "安德鲁"], pictures: [0, 0], letter: Letter::Own("an", 0), named: &[
        0x01d8_16a5, 0x027b_a94c, 0x05b9_617f, 0x06bb_ce73, 0x07a7_c074, 0x0b80_ff52, 0x104b_0c0a, 0x118c_c846, 0x1651_8058, 0x1ca4_cbb3, 0x21a7_0874, 0x35fe_de85,
        0x3862_fa68, 0x3b6d_2257, 0x4125_09cb, 0x44af_b7d0, 0x466b_ed63, 0x4a99_d8cc, 0x5052_de71, 0x5259_51b6, 0x526c_b9fb, 0x58c1_dcfc, 0x5fc7_eb0c, 0x72a6_9027,
        0x7339_fccb, 0x77ab_ad0d, 0x7a64_a9ef, 0x7ba7_fed0, 0x7dde_b9dc, 0x8328_95ff, 0x8db1_46e2, 0x927d_4c8b, 0x9b92_0e80, 0xa541_0647, 0xa5d3_5ef2, 0xb4cb_69c1,
        0xb50c_dcde, 0xb8d8_c196, 0xc6a3_56d1, 0xc79e_ff38, 0xc803_6f03, 0xca41_31cb, 0xcbe6_a1f8, 0xce08_31b3, 0xd060_2d65, 0xd140_e060, 0xd53d_e19b, 0xd6b0_1337,
        0xd8ae_1555, 0xe3c0_c6d7, 0xe3c8_a2f4, 0xe721_c24d, 0xec5a_bc0e, 0xf247_9465,
    ] },
    Who { id: "andy", name: "Andy", spanish: "Andy", elsewhere: ["Энди", "アンディ", "앤디", "安蒂", "安迪"], pictures: [0xbf9c_1cdc_b633_fb24, 0x2f20_37b5_26a2_5368], letter: Letter::Game("a_y"), named: &[
        0x00b7_dcfd, 0x00d8_0419, 0x0336_9b3d, 0x05aa_fbac, 0x062a_1cd0, 0x0e08_0b62, 0x0fb4_663e, 0x0fed_53c5, 0x1acd_9166, 0x1f78_6862, 0x2763_a264, 0x2888_c6ae,
        0x34ef_51a1, 0x3c8d_f520, 0x4d39_3b7d, 0x4f03_5358, 0x51f2_2cb3, 0x544f_f079, 0x55c7_41d6, 0x5772_cec4, 0x57b1_653c, 0x5847_24da, 0x5911_b504, 0x5b65_65f1,
        0x5c61_c5c3, 0x5c98_b5ee, 0x610a_ed09, 0x61bd_56f9, 0x6212_df9e, 0x66a5_f405, 0x68a5_a212, 0x6c75_c8be, 0x6deb_9bbd, 0x6dff_2370, 0x7462_a85a, 0x7705_61bb,
        0x831d_9352, 0x8740_b791, 0x87eb_8d69, 0x8992_ed07, 0x8e7b_849c, 0x8fc5_4427, 0x917f_1047, 0x937c_4b24, 0x9ae6_9219, 0xa090_4cdd, 0xa4f7_f275, 0xa96c_364d,
        0xaf1f_df23, 0xb758_1777, 0xc71f_b6c4, 0xcdbf_785f, 0xdfd3_7bec, 0xe258_3ee7, 0xeefa_a13e, 0xf51b_be8d, 0xf6a9_2498, 0xf8a3_499b, 0xfe77_1b8c,
    ] },
    Who { id: "annabelle", name: "Annabelle", spanish: "Annabelle", elsewhere: ["Аннабель", "アナベル", "애나벨", "安娜貝爾", "安娜贝尔"], pictures: [0x2e38_6073_c6f9_b83a, 0], letter: Letter::Game("a_n"), named: &[
        0x105b_f018, 0x2491_f5ec, 0x3e5a_68a3, 0x6aa8_5e61, 0x7718_6b31, 0x9c6f_5dac, 0xfaf1_0e3f,
    ] },
    Who { id: "arnold_rubio", name: "Arnold", spanish: "Arnold", elsewhere: ["Арнольд", "アーノルド", "아놀드", "阿諾", "阿诺德"], pictures: [0, 0], letter: Letter::Own("ar", 0), named: &[
        0x1823_ab86, 0x21d0_3e4f, 0x318e_af5c, 0x3e20_d231, 0x3f8f_9a2a, 0x441d_dfd6, 0x554f_e51c, 0x7e1d_e40b, 0x902b_9aee, 0x9a45_8967, 0x9c64_0c2f, 0x9fc6_2d8c,
        0xabe8_7dfd, 0xb2ff_b4a8, 0xb786_dc69, 0xdbdf_e553,
    ] },
    Who { id: "artim", name: "Artim", spanish: "Artim", elsewhere: ["Artim", "Artim", "Artim", "Artim", "Artim"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
    ] },
    Who { id: "aussie", name: "Aussie", spanish: "Australiano", elsewhere: ["Австралиец", "オーストラリア人", "호주인", "澳洲人", "澳洲佬"], pictures: [0, 0], letter: Letter::Own("a", 0x78b3_dd65), named: &[
        0xc148_0f65,
    ] },
    Who { id: "bailey", name: "Bailey", spanish: "Bailey", elsewhere: ["Бэйли", "ベイリー", "베일리", "貝利", "贝利"], pictures: [0, 0], letter: Letter::Game("b_a"), named: &[
        0x1c53_1151, 0x32cc_2034, 0x5331_d80f, 0x7158_aa8f,
    ] },
    Who { id: "bailey_moore", name: "Bailey Moore", spanish: "Bailey Moore", elsewhere: ["Бэйли Мур", "ベイリー・ムーア", "베일리 무어", "貝利．摩爾", "贝利·摩尔"], pictures: [0, 0], letter: Letter::Own("bm", 0), named: &[
        0x2c0e_bc98,
    ] },
    Who { id: "bar_aviator1", name: "Bar Aviator", spanish: "Bar Aviator", elsewhere: ["Bar Aviator", "Bar Aviator", "Bar Aviator", "Bar Aviator", "Bar Aviator"], pictures: [0, 0], letter: Letter::Own("ba", 0), named: &[
    ] },
    Who { id: "bar_aviator2", name: "Bar Aviator", spanish: "Bar Aviator", elsewhere: ["Bar Aviator", "Bar Aviator", "Bar Aviator", "Bar Aviator", "Bar Aviator"], pictures: [0, 0], letter: Letter::Own("ba", 0), named: &[
    ] },
    Who { id: "bar_aviator4", name: "Bar Aviator", spanish: "Bar Aviator", elsewhere: ["Bar Aviator", "Bar Aviator", "Bar Aviator", "Bar Aviator", "Bar Aviator"], pictures: [0, 0], letter: Letter::Own("ba", 0), named: &[
    ] },
    Who { id: "bar_dancer", name: "Bar Dancer", spanish: "Bar Dancer", elsewhere: ["Bar Dancer", "Bar Dancer", "Bar Dancer", "Bar Dancer", "Bar Dancer"], pictures: [0, 0], letter: Letter::Own("bd", 0xbcfa_520a), named: &[
    ] },
    Who { id: "beau_carson", name: "Beau", spanish: "Beau", elsewhere: ["Бо", "ボー", "보", "鮑", "博欧"], pictures: [0, 0], letter: Letter::Own("bc", 0), named: &[
        0x1c53_36f4, 0x419c_4755, 0x5578_beb1, 0xb4b5_296c, 0xd39a_d840, 0xe7af_3e9b,
    ] },
    Who { id: "beefslap", name: "Beefslap", spanish: "Beefslap", elsewhere: ["Мясошлеп", "ビーフスラップ", "비프슬랩", "牛拍", "撸牛牛"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0x095b_6a5c, 0x0eb8_2fab, 0x1593_e915, 0x1d56_cf10, 0x206a_5b02, 0x257e_df38, 0x2764_9c01, 0x38e2_be7d, 0x49be_a7fb, 0x52c3_1dce, 0x5678_64e5, 0x5ca7_0b85,
        0x63d5_d05c, 0x64e7_8642, 0x682e_3623, 0x7718_1506, 0x7eb3_57a3, 0x848b_1476, 0x91c4_afd4, 0x9240_8a47, 0x93f4_2392, 0x9b3a_2125, 0x9f64_75dd, 0x9f93_83ab,
        0xa83e_d590, 0xa91a_197c, 0xac6d_3095, 0xb261_c4a5, 0xc0e6_69b2, 0xc1f5_88fd, 0xd0e7_f98a, 0xd6d8_8d92, 0xda83_4a6d, 0xdfa4_0bfd,
    ] },
    Who { id: "beelzebub", name: "Beelzebub", spanish: "Belcebú", elsewhere: ["Вельзевул", "ベルゼブブ", "벨제붑", "別西卜", "别西卜"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0x34b7_ee61,
    ] },
    Who { id: "benicio_banda", name: "Benicio", spanish: "Benicio", elsewhere: ["Бенисио", "ベニシオ", "베니시오", "班尼西歐", "贝尼西奥"], pictures: [0xe9fe_854a_71e5_44d8, 0], letter: Letter::Own("bb", 0), named: &[
        0x2695_72d9, 0x8206_10cb, 0xc21c_946e,
    ] },
    Who { id: "bert", name: "Bert", spanish: "Bert", elsewhere: ["Берт", "バート", "버트", "伯特", "伯特"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0x9039_7da7, 0xfae5_53ef,
    ] },
    Who { id: "bianca_celestino", name: "Bianca", spanish: "Bianca", elsewhere: ["Бьянка", "ビアンカ", "비앙카", "碧安卡", "比安卡"], pictures: [0, 0], letter: Letter::Own("bc", 0), named: &[
        0x0118_89b1, 0x1fc0_e148, 0x33d9_026f, 0x84eb_b51e, 0x9394_3865, 0x9f40_2ff8, 0xaced_e2d0, 0xe48d_f68f,
    ] },
    Who { id: "big_mike", name: "Big Mike", spanish: "Big Mike", elsewhere: ["Большой Майк", "ビッグ・マイク", "빅 마이크", "大邁克", "大麦克"], pictures: [0, 0], letter: Letter::Own("bm", 0), named: &[
        0x4560_bb31, 0x9e97_ea1f, 0xa8c5_23ae, 0xe539_a973,
    ] },
    Who { id: "billy", name: "Billy", spanish: "Billy", elsewhere: ["Билли", "ビリー", "빌리", "比利", "比利"], pictures: [0x1813_f076_9973_a9ab, 0], letter: Letter::Game("bd"), named: &[
        0x0120_34df, 0x0416_7de1, 0x059b_780a, 0x0865_e267, 0x0c28_e85e, 0x0d09_7f0b, 0x0f31_7569, 0x1747_0db9, 0x1a20_e4de, 0x1a34_715d, 0x1ad5_9487, 0x22ae_add9,
        0x2538_eb35, 0x2ef9_30c5, 0x3048_c183, 0x31f1_b1be, 0x329b_7b56, 0x32c5_5215, 0x34a1_057f, 0x367b_3263, 0x3727_aeb8, 0x3a6f_8a42, 0x3bc7_dae0, 0x3cf7_49d5,
        0x3f37_f6db, 0x516b_2057, 0x534d_f054, 0x55e3_41d8, 0x56fb_4359, 0x5b1a_a9d5, 0x5ec9_2466, 0x5ef0_0992, 0x5ff6_d1bb, 0x6551_683e, 0x6a2d_2aab, 0x6aee_a3bb,
        0x70f1_6cad, 0x7193_856c, 0x7438_f878, 0x7975_eae4, 0x7b1e_9c45, 0x86c4_3897, 0x8bc0_eeac, 0x8c18_f36b, 0x9036_26b6, 0x9994_7fbe, 0x9cc8_bb0b, 0xa062_25be,
        0xa0da_4ca4, 0xa47f_53cc, 0xa64d_475d, 0xa848_6fe5, 0xa84d_ec93, 0xad42_7c64, 0xb460_49b0, 0xb5e3_ed2d, 0xb709_0dd7, 0xbcfa_520a, 0xbd47_9bb1, 0xbdf0_fb9c,
        0xc70a_d9c6, 0xcb68_2c20, 0xccda_b3c1, 0xcd07_7062, 0xd616_989f, 0xd6d1_f848, 0xdcc2_8761, 0xe036_e106, 0xe814_1f22, 0xe89c_8ebc, 0xebb9_9b76, 0xeccd_33fa,
        0xed80_972e, 0xf060_b069, 0xf5ea_5226, 0xf9e6_d88d, 0xfada_e715, 0xfc2d_15f3, 0xff1f_4c1a,
    ] },
    Who { id: "bj", name: "BJ", spanish: "BJ", elsewhere: ["BJ", "BJ", "BJ", "BJ", "BJ"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
    ] },
    Who { id: "bledar", name: "Bledar", spanish: "Bledar", elsewhere: ["Бледар", "ブレダー", "블레다", "布雷德", "布莱达尔"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0xf951_e634,
    ] },
    Who { id: "bones", name: "Bones", spanish: "Bones", elsewhere: ["Скелет", "ボーンズ", "본즈", "骨仔", "骨头"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0xae85_b944,
    ] },
    Who { id: "boobie_driver", name: "Boobie's Driver", spanish: "Boobie's Driver", elsewhere: ["Boobie's Driver", "Boobie's Driver", "Boobie's Driver", "Boobie's Driver", "Boobie's Driver"], pictures: [0, 0], letter: Letter::Own("bd", 0xbcfa_520a), named: &[
    ] },
    Who { id: "bret_vogel", name: "Bret Vogel", spanish: "Bret Vogel", elsewhere: ["Брет Вогель", "ブレット・ヴォーゲル", "브렛 보겔", "布列特．福格爾", "布雷特·沃格尔"], pictures: [0xabd7_c36a_9ca5_1033, 0], letter: Letter::Own("bv", 0x338a_29b8), named: &[
        0x085d_431a, 0x175c_8286, 0x4ba3_3da0, 0x7ecd_563f, 0x80bf_745b, 0x8487_94d3, 0x99ab_6f50,
    ] },
    Who { id: "brian_bradley", name: "Brian", spanish: "Brian", elsewhere: ["Брайан", "ブライアン", "브라이언", "布萊恩", "布莱恩"], pictures: [0, 0], letter: Letter::Own("bb", 0), named: &[
    ] },
    Who { id: "brian", name: "Brian", spanish: "Brian", elsewhere: ["Брайан", "ブライアン", "브라이언", "布萊恩", "布莱恩"], pictures: [0x52c5_8681_45f2_89af, 0], letter: Letter::Game("b"), named: &[
        0x041f_dc9d, 0x059f_08fa, 0x060b_1ed8, 0x0656_5c2b, 0x06c3_827a, 0x06e8_c64a, 0x075c_9a8e, 0x0b8b_caa4, 0x0c0c_5dc3, 0x0e1f_f0b8, 0x1035_6152, 0x12cf_d88b,
        0x1306_440c, 0x14a9_7c60, 0x155e_d24a, 0x1564_6da8, 0x16a7_3d19, 0x16fe_e73b, 0x1801_09ff, 0x18ed_0054, 0x18f6_5764, 0x196a_5211, 0x1ab6_c733, 0x1e77_2ea1,
        0x1ea0_1f3c, 0x2145_4a03, 0x2278_aecd, 0x2293_12cc, 0x2426_21ca, 0x2522_a57e, 0x2550_af02, 0x27f3_ad3b, 0x2878_57ce, 0x2ad8_30b4, 0x2c2a_2cb1, 0x2d19_8204,
        0x2d78_6e49, 0x2e04_9488, 0x2fd0_266b, 0x33e4_cb82, 0x346b_1f00, 0x394a_e6e1, 0x3b4c_bdb3, 0x3c1b_3112, 0x3dad_a528, 0x4110_6837, 0x4178_42d0, 0x4588_bc86,
        0x47ea_2de5, 0x48ba_64a5, 0x4e46_46c5, 0x4f3e_8416, 0x4f5b_3a9a, 0x5072_3569, 0x5142_221f, 0x5202_ca95, 0x554f_e51c, 0x5d93_e886, 0x5ea1_8283, 0x5f1d_57a4,
        0x5f72_a76a, 0x609e_427c, 0x61da_dd66, 0x61eb_6975, 0x6568_9888, 0x667d_10a6, 0x67c4_e223, 0x681f_5682, 0x6832_b5f0, 0x6c95_7554, 0x702b_3bc2, 0x727e_4c2f,
        0x76dd_c669, 0x7894_8bca, 0x7bb5_6dc7, 0x7df9_cdca, 0x7f4c_b760, 0x82a8_e477, 0x8652_bc84, 0x86a5_dd2b, 0x88bc_c1cb, 0x8b1a_9076, 0x8d46_d2a4, 0x8d6d_b1a3,
        0x9019_01b4, 0x9236_2f3d, 0x92a2_637a, 0x9598_c8c3, 0x965c_46fa, 0x992c_5f30, 0x999e_95fb, 0x9a2d_642e, 0x9a35_a8f5, 0x9b8e_c05e, 0x9d15_4a0b, 0x9d2a_2c1c,
        0x9e5f_e730, 0x9f8a_ce1c, 0xa1c1_f527, 0xa2ca_da87, 0xa7fc_e88c, 0xadd2_6caf, 0xafb4_7cad, 0xafe7_24f0, 0xb03c_f56b, 0xb0bc_9f34, 0xb194_b60c, 0xb2b6_7d90,
        0xb61c_67d2, 0xb786_dc69, 0xb7c2_e43e, 0xb982_d1c9, 0xba78_4ebd, 0xbafe_bfb5, 0xbe0d_cf3f, 0xbf08_b126, 0xbf3a_929b, 0xbf44_788a, 0xbf97_f3b9, 0xc043_bd3b,
        0xc12f_d083, 0xc2c0_e013, 0xc42a_fc1b, 0xc4ac_a0fe, 0xc682_021f, 0xc6b5_dafa, 0xc9dc_0808, 0xcb3d_4fd0, 0xcc00_9838, 0xcc73_0b88, 0xd089_685d, 0xd266_bf7b,
        0xd469_f8d8, 0xd7c8_7d8c, 0xd895_0e7d, 0xda24_8785, 0xdb1c_424f, 0xdb48_2afb, 0xdd2b_da2f, 0xde65_9b91, 0xde96_c162, 0xe057_e02f, 0xe528_a831, 0xe6db_6abc,
        0xe7e6_91f9, 0xe868_17eb, 0xe99c_1fee, 0xeace_33ce, 0xeb3e_636e, 0xebcc_3ff7, 0xebcd_90c7, 0xec22_9ed3, 0xec3d_5ded, 0xec63_2eb7, 0xeec3_bf8e, 0xf090_7ea9,
        0xf128_af88, 0xf27d_3921, 0xf755_6551, 0xf773_4d18, 0xf91e_5ec4, 0xf98f_4098, 0xfbf5_3ba3, 0xff0b_2fef,
    ] },
    Who { id: "briana", name: "Briana", spanish: "Briana", elsewhere: ["Бриана", "ブリアーナ", "브리아나", "布莉安娜", "布里安娜"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0x3a78_467d, 0x6868_a438, 0xc1f0_6ed8,
    ] },
    Who { id: "buck_wilder", name: "Buck Wilder", spanish: "Buck Wilder", elsewhere: ["Buck Wilder", "Buck Wilder", "Buck Wilder", "Buck Wilder", "Buck Wilder"], pictures: [0, 0], letter: Letter::Own("bw", 0), named: &[
    ] },
    Who { id: "bud", name: "Bud", spanish: "Bud", elsewhere: ["Бад", "バド", "버드", "巴德", "巴德"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0x7967_1b6c, 0xadec_ede4,
    ] },
    Who { id: "buddy_krever", name: "Buddy Krever", spanish: "Buddy Krever", elsewhere: ["Buddy Krever", "Buddy Krever", "Buddy Krever", "Buddy Krever", "Buddy Krever"], pictures: [0, 0], letter: Letter::Own("bk", 0), named: &[
        0xc05f_cc21, 0xe6fa_3740,
    ] },
    Who { id: "burim", name: "Burim", spanish: "Burim", elsewhere: ["Бурим", "ブリム", "부림", "布里姆", "布瑞姆"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
        0x4bd6_2472, 0x8a06_e33a,
    ] },
    Who { id: "bush", name: "Bush", spanish: "Bush", elsewhere: ["Bush", "Bush", "Bush", "Bush", "Bush"], pictures: [0, 0], letter: Letter::Own("b", 0x2d19_8204), named: &[
    ] },
    Who { id: "cal_brother_in_law", name: "Cal Brother In Law", spanish: "Cal Brother In Law", elsewhere: ["Cal Brother In Law", "Cal Brother In Law", "Cal Brother In Law", "Cal Brother In Law", "Cal Brother In Law"], pictures: [0, 0], letter: Letter::Own("cl", 0), named: &[
    ] },
    Who { id: "cal_sister", name: "Cal Sister", spanish: "Cal Sister", elsewhere: ["Cal Sister", "Cal Sister", "Cal Sister", "Cal Sister", "Cal Sister"], pictures: [0, 0], letter: Letter::Own("cs", 0), named: &[
    ] },
    Who { id: "cameron", name: "Cameron", spanish: "Cameron", elsewhere: ["Камерон", "キャメロン", "캐머런", "卡麥隆", "卡梅伦"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
        0x8dc2_cc46, 0xd9fa_4bcd,
    ] },
    Who { id: "camila_fuentes", name: "Camila", spanish: "Camila", elsewhere: ["Камила", "カミラ", "카밀라", "卡蜜拉", "卡米拉"], pictures: [0xa961_5f46_39ed_9484, 0], letter: Letter::Own("cf", 0), named: &[
        0x03fd_b644, 0x04f5_12d6, 0x08d0_b5fa, 0x161d_011a, 0x1651_8058, 0x17ea_1205, 0x25c7_494e, 0x2704_0d41, 0x30e6_5a17, 0x388f_8ca4, 0x3bcc_4972, 0x3e10_da91,
        0x547d_9d3d, 0x6373_cbac, 0x7578_7adf, 0x7c2a_ec69, 0x8240_79c4, 0x83b1_5aab, 0x9493_4b51, 0x952f_1a63, 0xa860_14ce, 0xa87e_3186, 0xab32_9d64, 0xd255_e3b2,
        0xd438_614d, 0xf1ee_9b20, 0xfbfa_459f,
    ] },
    Who { id: "carter_abbott", name: "Carter", spanish: "Carter", elsewhere: ["Картер", "カーター", "카터", "卡特", "卡特"], pictures: [0x6317_4530_035d_8e6d, 0], letter: Letter::Own("ca", 0), named: &[
        0xa99a_8d29, 0xe3aa_c744,
    ] },
    Who { id: "cass", name: "Cass", spanish: "Cass", elsewhere: ["Cass", "Cass", "Cass", "Cass", "Cass"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
    ] },
    Who { id: "castro", name: "Castro", spanish: "Castro", elsewhere: ["Кастро", "カストロ", "카스트로", "卡斯楚", "卡斯特罗"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
        0x0760_8f2a,
    ] },
    Who { id: "catfish", name: "Catfish", spanish: "Catfish", elsewhere: ["Кэтфиш", "キャットフィッシュ", "캣피시", "「鯰魚」", "“鲇鱼”"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
        0x7f60_f3dd,
    ] },
    Who { id: "cecilia_richardson", name: "Cecilia", spanish: "Cecilia", elsewhere: ["Сесилия", "セシリア", "세실리아", "塞西莉亞", "塞西莉娅"], pictures: [0xb78e_2251_5d30_4986, 0], letter: Letter::Own("cr", 0), named: &[
        0x0012_a7d9, 0x0160_df55, 0x024d_c2c9, 0x0612_9027, 0x1a00_77c6, 0x2004_653c, 0x2117_e2d9, 0x2238_8b0f, 0x22bb_70a7, 0x25b9_859d, 0x290f_ea48, 0x35c1_95e8,
        0x3734_1e56, 0x3db1_88ce, 0x40e6_5d65, 0x452c_3018, 0x508e_5f65, 0x5911_b504, 0x61b2_18d0, 0x761a_130a, 0x7bdd_3d54, 0x7e9e_29ca, 0x88ff_27de, 0x8aca_50b7,
        0x8b12_d8a1, 0x8ec9_3da3, 0x94c6_7021, 0xa254_0c2d, 0xa4ad_7af2, 0xa500_cc3c, 0xaca4_bff5, 0xb650_0cf6, 0xbaf2_6e91, 0xc000_7609, 0xc554_1068, 0xc6a3_9312,
        0xce46_c39a, 0xd1af_f953, 0xd794_5b2b, 0xd9b6_20b5, 0xde34_fb4a, 0xe2fb_5d5f, 0xe54d_4ff7, 0xeb9a_9dd4, 0xf1fe_2275, 0xfcc9_17b3,
    ] },
    Who { id: "hotel_widow", name: "Celine", spanish: "Celine", elsewhere: ["Селин", "セリーン", "셀린", "席琳", "席琳"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
        0xe0eb_ae08,
    ] },
    Who { id: "cellerica_cassie", name: "Cassie", spanish: "Cassie", elsewhere: ["Cassie", "Cassie", "Cassie", "Cassie", "Cassie"], pictures: [0, 0], letter: Letter::Own("cc", 0), named: &[
    ] },
    Who { id: "cellerica_jenna", name: "Jenna", spanish: "Jenna", elsewhere: ["Jenna", "Jenna", "Jenna", "Jenna", "Jenna"], pictures: [0, 0], letter: Letter::Own("cj", 0), named: &[
    ] },
    Who { id: "cellerica_lauren", name: "Lauren", spanish: "Lauren", elsewhere: ["Lauren", "Lauren", "Lauren", "Lauren", "Lauren"], pictures: [0, 0], letter: Letter::Own("cl", 0), named: &[
    ] },
    Who { id: "cellerica_megan", name: "Megan", spanish: "Megan", elsewhere: ["Megan", "Megan", "Megan", "Megan", "Megan"], pictures: [0, 0], letter: Letter::Own("cm", 0), named: &[
    ] },
    Who { id: "cellerica_natalie", name: "Natalie", spanish: "Natalie", elsewhere: ["Natalie", "Natalie", "Natalie", "Natalie", "Natalie"], pictures: [0, 0], letter: Letter::Own("cn", 0), named: &[
    ] },
    Who { id: "cerise", name: "Cerise", spanish: "Cerise", elsewhere: ["Cerise", "Cerise", "Cerise", "Cerise", "Cerise"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
    ] },
    Who { id: "cesar_navarro", name: "César", spanish: "César", elsewhere: ["Сесар", "シーザー", "세사르", "塞薩爾", "塞萨尔"], pictures: [0xc19c_356a_95cf_b8ec, 0], letter: Letter::Own("cn", 0), named: &[
        0x0c50_aac6, 0x1540_aa85, 0x16ae_d71a, 0x1fc0_e148, 0x2acc_9caa, 0x2eb4_4ba4, 0x33bd_5902, 0x33d9_026f, 0x39e2_1824, 0x5773_08d9, 0xa0ea_8cbb, 0xa543_5fcc,
        0xb81f_f3eb, 0xbe32_f5bf, 0xd0bb_a3ea, 0xfe95_dc41, 0xfffc_ae79,
    ] },
    Who { id: "chester", name: "Chester", spanish: "Chester", elsewhere: ["Честер", "チェスター", "체스터", "切斯特", "切斯特"], pictures: [0xeeea_feae_da76_1883, 0], letter: Letter::Game("cd"), named: &[
        0x18af_1826, 0x2042_8b76, 0xa647_9f2a, 0xc0db_2f81,
    ] },
    Who { id: "chester_fuller", name: "Chester", spanish: "Chester", elsewhere: ["Честер", "チェスター", "체스터", "切斯特", "切斯特"], pictures: [0, 0], letter: Letter::Own("cf", 0), named: &[
        0x18af_1826, 0x2042_8b76, 0xa647_9f2a, 0xb003_bc2d, 0xc0db_2f81, 0xf0b6_d955,
    ] },
    Who { id: "chuck", name: "Chuck", spanish: "Chuck", elsewhere: ["Chuck", "Chuck", "Chuck", "Chuck", "Chuck"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
    ] },
    Who { id: "club_vip_guest", name: "Club VIP Guest", spanish: "Club VIP Guest", elsewhere: ["Club VIP Guest", "Club VIP Guest", "Club VIP Guest", "Club VIP Guest", "Club VIP Guest"], pictures: [0, 0], letter: Letter::Own("cg", 0), named: &[
    ] },
    Who { id: "construction_boss", name: "Construction Boss", spanish: "Construction Boss", elsewhere: ["Construction Boss", "Construction Boss", "Construction Boss", "Construction Boss", "Construction Boss"], pictures: [0, 0], letter: Letter::Own("cb", 0), named: &[
    ] },
    Who { id: "cordite_brown", name: "Cordite Brown", spanish: "Cordite Brown", elsewhere: ["Cordite Brown", "Cordite Brown", "Cordite Brown", "Cordite Brown", "Cordite Brown"], pictures: [0, 0], letter: Letter::Own("cb", 0), named: &[
    ] },
    Who { id: "courtney", name: "Courtney", spanish: "Courtney", elsewhere: ["Courtney", "Courtney", "Courtney", "Courtney", "Courtney"], pictures: [0x6185_3668_a730_95b7, 0], letter: Letter::Game("c_o"), named: &[
        0x6f78_3956, 0x8447_f614,
    ] },
    Who { id: "courtney_maypole", name: "Courtney Maypole", spanish: "Courtney Maypole", elsewhere: ["Courtney Maypole", "Courtney Maypole", "Courtney Maypole", "Courtney Maypole", "Courtney Maypole"], pictures: [0, 0], letter: Letter::Own("cm", 0), named: &[
    ] },
    Who { id: "cryptonut", name: "Cryptonut", spanish: "Cryptonut", elsewhere: ["Cryptonut", "Cryptonut", "Cryptonut", "Cryptonut", "Cryptonut"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
    ] },
    Who { id: "cullen", name: "Cullen", spanish: "Cullen", elsewhere: ["Каллен", "カレン", "컬런", "卡倫", "卡伦"], pictures: [0, 0], letter: Letter::Own("c", 0xab2c_9799), named: &[
        0x260b_c13f, 0x37ae_f208, 0x6083_9c68, 0xc686_a31b, 0xefcb_47ca,
    ] },
    Who { id: "danny", name: "Danny", spanish: "Danny", elsewhere: ["Дэнни", "ダニー", "대니", "丹尼", "丹尼"], pictures: [0x0d99_3ce6_8188_a297, 0], letter: Letter::Game("da"), named: &[
        0x160b_cff5, 0x1a5d_16f4, 0x3cc3_aafb, 0x6a65_df76, 0xc88e_5aa7, 0xd98e_343c, 0xecae_779f,
    ] },
    Who { id: "dante_fresh", name: "Dante Fresh", spanish: "Dante Fresh", elsewhere: ["Dante Fresh", "Dante Fresh", "Dante Fresh", "Dante Fresh", "Dante Fresh"], pictures: [0, 0], letter: Letter::Own("df", 0), named: &[
        0x291f_d7b7, 0x35ee_3e3b, 0x4fbd_417c, 0x5ffa_5d78, 0x9011_bccc, 0xd6d6_aa78,
    ] },
    Who { id: "dardan", name: "Dardan", spanish: "Dardan", elsewhere: ["Дардан", "ダーダン", "다르단", "達爾丹", "达尔丹"], pictures: [0xbe2e_3934_82f6_b86c, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
        0x0ebf_4bb1, 0x1b2e_0ff2, 0x3e47_6f26, 0x45d9_5750, 0x4efb_625e, 0x87ec_91f9, 0xa241_3c5f, 0xb713_3b58, 0xf98f_e8f1, 0xfe0b_651f,
    ] },
    Who { id: "darianna", name: "Darianna", spanish: "Darianna", elsewhere: ["Darianna", "Darianna", "Darianna", "Darianna", "Darianna"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
    ] },
    Who { id: "dave", name: "Dave", spanish: "Dave", elsewhere: ["Дейв", "デイブ", "데이브", "戴夫", "戴夫"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
        0x0409_0d04, 0x0b00_3e04,
    ] },
    Who { id: "dealergoon_joe", name: "Dealergoon Joe", spanish: "Dealergoon Joe", elsewhere: ["Dealergoon Joe", "Dealergoon Joe", "Dealergoon Joe", "Dealergoon Joe", "Dealergoon Joe"], pictures: [0, 0], letter: Letter::Own("dj", 0), named: &[
    ] },
    Who { id: "dealergoon_milton", name: "Dealergoon Milton", spanish: "Dealergoon Milton", elsewhere: ["Dealergoon Milton", "Dealergoon Milton", "Dealergoon Milton", "Dealergoon Milton", "Dealergoon Milton"], pictures: [0, 0], letter: Letter::Own("dm", 0x2cbc_3412), named: &[
    ] },
    Who { id: "debora", name: "Debora", spanish: "Debora", elsewhere: ["Debora", "Debora", "Debora", "Debora", "Debora"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
    ] },
    Who { id: "delights_bartender", name: "Delights Bartender", spanish: "Delights Bartender", elsewhere: ["Delights Bartender", "Delights Bartender", "Delights Bartender", "Delights Bartender", "Delights Bartender"], pictures: [0, 0], letter: Letter::Own("db", 0), named: &[
    ] },
    Who { id: "delights_bouncer", name: "Delights Bouncer", spanish: "Delights Bouncer", elsewhere: ["Delights Bouncer", "Delights Bouncer", "Delights Bouncer", "Delights Bouncer", "Delights Bouncer"], pictures: [0, 0], letter: Letter::Own("db", 0), named: &[
    ] },
    Who { id: "delights_dj", name: "Delights Club DJ", spanish: "Delights Club DJ", elsewhere: ["Delights Club DJ", "Delights Club DJ", "Delights Club DJ", "Delights Club DJ", "Delights Club DJ"], pictures: [0, 0], letter: Letter::Own("dd", 0), named: &[
    ] },
    Who { id: "dirtycop_01", name: "Dirtycop", spanish: "Dirtycop", elsewhere: ["Dirtycop", "Dirtycop", "Dirtycop", "Dirtycop", "Dirtycop"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
    ] },
    Who { id: "dirtycop_02", name: "Dirtycop", spanish: "Dirtycop", elsewhere: ["Dirtycop", "Dirtycop", "Dirtycop", "Dirtycop", "Dirtycop"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
    ] },
    Who { id: "dj_pretzel", name: "DJ Pretzel", spanish: "DJ Pretzel", elsewhere: ["Диджей Крендель", "DJプレッツェル", "DJ 프레첼", "DJ 普雷結", "DJ饼子哥"], pictures: [0, 0], letter: Letter::Own("dp", 0x4e77_b697), named: &[
        0x40a3_23b1, 0x4f37_bd7c, 0x7326_5eb2, 0xef2d_e631,
    ] },
    Who { id: "dj_sj_manager", name: "DJ Sj Manager", spanish: "DJ Sj Manager", elsewhere: ["DJ Sj Manager", "DJ Sj Manager", "DJ Sj Manager", "DJ Sj Manager", "DJ Sj Manager"], pictures: [0, 0], letter: Letter::Own("dm", 0x2cbc_3412), named: &[
    ] },
    Who { id: "dj_tipdollaz", name: "DJ TipDollaz", spanish: "DJ TipDollaz", elsewhere: ["Диджей Тип Доллаз", "DJチップ・ドラーズ", "DJ 팁달라즈", "DJ 小費多", "DJ钱多乐"], pictures: [0, 0], letter: Letter::Own("dt", 0), named: &[
        0xf9b6_d75c,
    ] },
    Who { id: "chart_bestman", name: "Dobbs", spanish: "Dobbs", elsewhere: ["Доббс", "ドブズ", "돕스", "多布斯", "多布斯"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
        0x1512_bc2d, 0x24f2_6c3d, 0x33a1_511f, 0x636a_7774, 0xb672_eea1,
    ] },
    Who { id: "dodo_steve", name: "Dodo Steve", spanish: "Dodo Steve", elsewhere: ["Dodo Steve", "Dodo Steve", "Dodo Steve", "Dodo Steve", "Dodo Steve"], pictures: [0, 0], letter: Letter::Own("ds", 0), named: &[
    ] },
    Who { id: "donatello_assistant", name: "Donatello Assistant", spanish: "Donatello Assistant", elsewhere: ["Donatello Assistant", "Donatello Assistant", "Donatello Assistant", "Donatello Assistant", "Donatello Assistant"], pictures: [0, 0], letter: Letter::Own("da", 0xc88e_5aa7), named: &[
    ] },
    Who { id: "donatello_lambrini", name: "Donatello Lambrini", spanish: "Donatello Lambrini", elsewhere: ["Донателло Ламбрини", "ドナテロ・ランブリーニ", "도나텔로 람브리니", "多納泰羅．藍布里尼", "多纳泰罗·兰布里尼"], pictures: [0, 0], letter: Letter::Own("dl", 0), named: &[
        0x0fdd_1602, 0x43dc_09e8, 0x4641_ce18, 0x4ef6_0307, 0x54d9_5eeb, 0x5b9b_98fa, 0x668f_c3a2, 0x7713_2411, 0x8513_d5d1, 0x9f40_2ff8, 0xbe88_a2c2, 0xeade_5cdd,
        0xec90_448b,
    ] },
    Who { id: "donnie", name: "Donnie", spanish: "Donnie", elsewhere: ["Донни", "ドニー", "도니", "唐尼", "唐尼"], pictures: [0x7415_127f_a306_cc4f, 0xba6a_19a8_db9c_5673], letter: Letter::Game("d"), named: &[
        0x0014_5f5c, 0x0094_c57a, 0x032a_38a0, 0x0435_f339, 0x063d_968f, 0x0889_e9ea, 0x0b4a_ddfd, 0x0b51_a8c5, 0x0ba3_f905, 0x0d59_67ee, 0x0d92_3f9d, 0x13e9_3a5b,
        0x1490_1155, 0x1549_a55f, 0x1815_b15c, 0x196e_2294, 0x1a10_96c1, 0x1c59_a7b4, 0x1d3c_5802, 0x1db0_e77d, 0x1f87_70b4, 0x2145_4a03, 0x2636_df01, 0x26ac_66a4,
        0x271d_e46e, 0x291c_d9e7, 0x2a4b_121f, 0x2a4d_7b46, 0x2acf_9578, 0x2b2f_dd42, 0x2e88_8d3d, 0x313f_e962, 0x338d_0003, 0x3679_1abd, 0x3859_038c, 0x3c9b_7a67,
        0x421e_78cb, 0x438b_3803, 0x4395_348e, 0x462a_4fa7, 0x464b_b186, 0x48e3_58e0, 0x49bd_6b25, 0x4b2c_aa9c, 0x4b91_acce, 0x4ecd_2b17, 0x4f6e_89bb, 0x4fc4_17bf,
        0x50f8_8a6e, 0x50fb_c268, 0x5231_6e3f, 0x571f_9933, 0x588a_09bc, 0x5b16_b539, 0x5c39_46a0, 0x5dea_fdfc, 0x5f90_4ded, 0x6179_8420, 0x61da_dd66, 0x6261_64bc,
        0x6390_1cb6, 0x6394_7fa8, 0x63f0_7dee, 0x6832_b5f0, 0x6c65_74f0, 0x6c78_4dce, 0x6e86_1e35, 0x7165_2eab, 0x7501_5f5f, 0x771b_f4a0, 0x783a_6ef4, 0x78a1_6cc8,
        0x7f95_f9d2, 0x7fc5_19fd, 0x8049_9c7c, 0x8304_0b8e, 0x83f4_a773, 0x850a_380d, 0x8645_2896, 0x8962_9791, 0x8af0_f9ae, 0x8d6d_b1a3, 0x9073_90e5, 0x915d_3d91,
        0x92a2_637a, 0x92f2_43b7, 0x92f3_550d, 0x949d_c024, 0x956c_e4dd, 0x9598_c8c3, 0x9d29_23ca, 0x9da1_6f19, 0x9dab_2cd7, 0xa08f_bc6e, 0xa3f5_7af9, 0xa65b_f5c4,
        0xa89b_06f9, 0xaf50_df76, 0xb194_b60c, 0xb399_d69a, 0xbddd_d45b, 0xbf3a_929b, 0xc2c0_e013, 0xc42a_fc1b, 0xc56d_2dda, 0xc682_021f, 0xc7f9_6680, 0xcc55_9d00,
        0xce1d_db43, 0xce4c_9768, 0xceb5_b579, 0xd003_fc4f, 0xd041_f471, 0xd072_d7c0, 0xd0b4_8b3f, 0xd0d4_fe31, 0xd186_092d, 0xd658_7a06, 0xd79f_36a0, 0xda59_93ad,
        0xdad1_1a78, 0xdb72_229d, 0xdda6_db12, 0xe11e_4359, 0xe3c4_e48b, 0xe4fc_b4ed, 0xe670_4c17, 0xe706_70e4, 0xe796_89f0, 0xe868_17eb, 0xe8b7_0369, 0xe8cd_b33e,
        0xe90e_499d, 0xe9a1_f4c5, 0xeab8_42ac, 0xec68_edb2, 0xee10_7ad5, 0xefef_d798, 0xf128_af88, 0xf4a4_149a, 0xf512_e1b6, 0xf6bb_b6ee, 0xf6c7_bf3c, 0xfb73_e143,
        0xfbb0_a2bb, 0xfd9f_846f, 0xffc1_0775, 0xffca_7a0d,
    ] },
    Who { id: "dook", name: "Dook", spanish: "Dook", elsewhere: ["Дук", "ドゥーク", "두크", "鬥克", "杜克"], pictures: [0x0668_7937_d59c_28cf, 0], letter: Letter::Game("dk"), named: &[
        0x034f_2ead, 0x04c5_f454, 0x0af6_5a0e, 0x245d_282f, 0x350c_0012, 0x36d1_350f, 0x446f_313d, 0x713d_53b9, 0x7203_99e0, 0x7e99_67f9, 0x9918_9b2b, 0xb757_74e2,
        0xbd6b_7da2, 0xc60b_fffa, 0xc699_de44, 0xcd7c_89e0, 0xd60a_a65f, 0xf387_29bf,
    ] },
    Who { id: "dorean", name: "Dorean", spanish: "Dorean", elsewhere: ["Дорин", "ドリーン", "도린", "多琳", "多里安"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
        0x417a_8ccf, 0x81eb_0851, 0xa458_4d2b, 0xa69e_b441, 0xc821_eba5,
    ] },
    Who { id: "douche", name: "Douche", spanish: "Douche", elsewhere: ["Douche", "Douche", "Douche", "Douche", "Douche"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
    ] },
    Who { id: "doug", name: "Doug", spanish: "Doug", elsewhere: ["Дуг", "ダグ", "더그", "道格", "道格"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
        0xbb8b_788f, 0xf6d8_3176,
    ] },
    Who { id: "dr_merle", name: "Dr Merle", spanish: "Dr Merle", elsewhere: ["Dr Merle", "Dr Merle", "Dr Merle", "Dr Merle", "Dr Merle"], pictures: [0x7697_0853_0353_ed75, 0], letter: Letter::Game("dm"), named: &[
    ] },
    Who { id: "dr_ray_dangelo", name: "Dr Ray Dangelo", spanish: "Dr Ray Dangelo", elsewhere: ["Dr Ray Dangelo", "Dr Ray Dangelo", "Dr Ray Dangelo", "Dr Ray Dangelo", "Dr Ray Dangelo"], pictures: [0, 0], letter: Letter::Own("dd", 0), named: &[
    ] },
    Who { id: "dr_bill", name: "Dr. Bill", spanish: "Dr. Bill", elsewhere: ["Доктор Билл", "ドクター・ビル", "닥터 빌", "比爾醫生", "比尔医生"], pictures: [0, 0], letter: Letter::Own("db", 0), named: &[
        0x0ef6_579a, 0x3e59_97b5, 0xa9e5_1f4f, 0xb81e_3a69, 0xe308_8033, 0xf68e_c485,
    ] },
    Who { id: "dumpster", name: "Dumpster", spanish: "Dumpster", elsewhere: ["Dumpster", "Dumpster", "Dumpster", "Dumpster", "Dumpster"], pictures: [0, 0], letter: Letter::Own("d", 0xe8b7_0369), named: &[
    ] },
    Who { id: "dunk", name: "Dunk", spanish: "Dunk", elsewhere: ["Данк", "ダンク", "덩크", "阿鄧", "邓"], pictures: [0x66aa_9206_5c99_2d64, 0], letter: Letter::Game("d"), named: &[
        0x0485_a5f6, 0x0910_286f, 0x0cc6_f552, 0x11d9_bd93, 0x1251_b2da, 0x1a2b_d835, 0x24da_10fd, 0x2503_266b, 0x2791_6c0d, 0x2c7e_f6cd, 0x2ed6_660d, 0x387c_ded3,
        0x3a0d_0930, 0x483d_d1fe, 0x4c0c_19b3, 0x4e81_7ef4, 0x55e2_5205, 0x60ac_7d1c, 0x6a68_1988, 0x7128_90ad, 0x801f_c68a, 0x8196_1f83, 0x82ac_bf7d, 0x887f_6020,
        0x8b85_227c, 0x8f8b_fd0a, 0x90a7_59e4, 0x9317_952a, 0x9463_3e51, 0x982f_513d, 0xa0ac_cd26, 0xa1e2_0624, 0xa260_3a9c, 0xa784_e755, 0xadf0_b9f3, 0xae05_1d53,
        0xb0a1_6c40, 0xb958_715c, 0xbfcf_28a8, 0xc240_8304, 0xcaa2_5ad3, 0xd1e9_0a8a, 0xd4b5_c41a, 0xd59a_9422, 0xd789_863f, 0xdaef_4aaa, 0xe722_b5b7, 0xe894_6fec,
        0xea3d_faac, 0xed89_25b1, 0xf010_4f47, 0xf0a4_b08c, 0xf220_2f3c, 0xf4dc_c0e5, 0xf7e4_9b84, 0xfc5f_b26d, 0xff3a_d666, 0xff71_39db,
    ] },
    Who { id: "dwnply", name: "DWNPLY", spanish: "DWNPLY", elsewhere: ["DWNPLY", "DWNPLY", "DWNPLY", "淡霹靂", "DWNPLY"], pictures: [0x3073_4042_3310_cf4a, 0xe675_0eb2_821f_6294], letter: Letter::Game("dp"), named: &[
        0x0531_280e, 0x0892_fd28, 0x089d_f7d7, 0x0fdd_1602, 0x140a_dc3e, 0x1607_48bb, 0x1fce_86ea, 0x206a_274a, 0x2181_3bc3, 0x3f0e_18b8, 0x4e77_b697, 0x5502_216c,
        0x5c3f_f011, 0x5f45_21f5, 0x61d0_6123, 0x6ca7_1d61, 0x6cbc_e268, 0x725f_cb40, 0x7b30_d96f, 0x80eb_b5de, 0x8cb5_4add, 0x8f6c_02df, 0x9546_c985, 0x9ede_5977,
        0xa206_c0d8, 0xa3e0_cb2f, 0xa3f1_196d, 0xadf8_ca81, 0xb958_a1cd, 0xbdb2_fced, 0xbe53_903a, 0xbebc_771e, 0xc051_158e, 0xc948_8138, 0xd0f1_2bf1, 0xd48a_f60f,
        0xe15d_1f58, 0xe54e_3d1a, 0xf17c_ccbc, 0xf6e7_b891, 0xff7c_2862,
    ] },
    Who { id: "dylan_mac", name: "Dylan Mac", spanish: "Dylan Mac", elsewhere: ["Dylan Mac", "Dylan Mac", "Dylan Mac", "Dylan Mac", "Dylan Mac"], pictures: [0, 0], letter: Letter::Own("dm", 0x2cbc_3412), named: &[
    ] },
    Who { id: "ej_billysgang", name: "Ej Billysgang", spanish: "Ej Billysgang", elsewhere: ["Ej Billysgang", "Ej Billysgang", "Ej Billysgang", "Ej Billysgang", "Ej Billysgang"], pictures: [0, 0], letter: Letter::Own("eb", 0), named: &[
    ] },
    Who { id: "elonzo", name: "Elonzo", spanish: "Elonzo", elsewhere: ["Элонсо", "エロンゾ", "엘론조", "埃隆索", "埃隆佐"], pictures: [0, 0], letter: Letter::Own("e", 0), named: &[
        0x6c74_ff1a, 0x6dd0_2880, 0x8a8f_52c7, 0xa7de_e58f, 0xde50_b04f,
    ] },
    Who { id: "emelda", name: "Emelda", spanish: "Emelda", elsewhere: ["Emelda", "Emelda", "Emelda", "Emelda", "Emelda"], pictures: [0, 0], letter: Letter::Own("e", 0), named: &[
    ] },
    Who { id: "emilio_rayos", name: "Emilio", spanish: "Emilio", elsewhere: ["Эмилио", "エミリオ", "에밀리오", "艾米里歐", "艾米利欧"], pictures: [0xfc82_b7a1_70f5_ecc7, 0], letter: Letter::Own("er", 0), named: &[
        0x264d_37cc, 0x4041_7382, 0x4b35_731d, 0x6960_3069, 0x6e42_f79b, 0x8571_7aa9, 0x8da3_f4c3, 0x9adf_da57, 0xa6a3_a5da, 0xb7d8_aa06, 0xc34d_420a, 0xc979_0135,
        0xe32e_48e3, 0xea88_aef9, 0xf70d_4cd7,
    ] },
    Who { id: "enrique_romero", name: "Enrique Romero", spanish: "Enrique Romero", elsewhere: ["Enrique Romero", "Enrique Romero", "Enrique Romero", "Enrique Romero", "Enrique Romero"], pictures: [0, 0], letter: Letter::Own("er", 0), named: &[
        0xaced_e2d0,
    ] },
    Who { id: "erin_henshaw", name: "Erin Henshaw", spanish: "Erin Henshaw", elsewhere: ["Erin Henshaw", "Erin Henshaw", "Erin Henshaw", "Erin Henshaw", "Erin Henshaw"], pictures: [0, 0], letter: Letter::Own("eh", 0), named: &[
        0x027f_5fa8, 0x33ae_be38, 0x8c47_cadb, 0xc05f_cc21, 0xe6fa_3740, 0xed72_83bb, 0xf1e2_7756,
    ] },
    Who { id: "erjon", name: "Erjon", spanish: "Erjon", elsewhere: ["Эрьон", "エルヨン", "에르욘", "艾里昂", "埃尔洪"], pictures: [0, 0], letter: Letter::Own("e", 0), named: &[
        0x03da_74a9, 0xb557_ba93, 0xde4f_4898,
    ] },
    Who { id: "ernesto", name: "Ernesto", spanish: "Ernesto", elsewhere: ["Ernesto", "Ernesto", "Ernesto", "Ernesto", "Ernesto"], pictures: [0, 0], letter: Letter::Own("e", 0), named: &[
    ] },
    Who { id: "evelyn_andrews", name: "Evelyn", spanish: "Evelyn", elsewhere: ["Эвелин", "エブリン", "에블린", "艾芙琳", "伊芙琳"], pictures: [0xa8a5_d831_0f5a_239e, 0], letter: Letter::Own("ea", 0x910b_d5c6), named: &[
        0x02ac_22df, 0x0478_50c5, 0x1349_1c08, 0x3395_8aad, 0x3bcc_4972, 0x5267_dd32, 0x94c0_433c, 0x9c52_fe17, 0xb08d_02cc, 0xb4b2_027c, 0xb835_f29c, 0xbffb_a745,
        0xd545_853e, 0xdf60_fe7b, 0xf00d_3b91,
    ] },
    Who { id: "fabi", name: "Fabi", spanish: "Fabi", elsewhere: ["Fabi", "Fabi", "Fabi", "Fabi", "Fabi"], pictures: [0, 0], letter: Letter::Own("f", 0x1990_addc), named: &[
    ] },
    Who { id: "fabien_larouche", name: "Fabien Larouche", spanish: "Fabien Larouche", elsewhere: ["Fabien Larouche", "Fabien Larouche", "Fabien Larouche", "Fabien Larouche", "Fabien Larouche"], pictures: [0, 0], letter: Letter::Own("fl", 0), named: &[
        0xaf0d_0aed, 0xbf0c_8783,
    ] },
    Who { id: "facetat", name: "Facetat", spanish: "Facetat", elsewhere: ["Facetat", "Facetat", "Facetat", "Facetat", "Facetat"], pictures: [0, 0], letter: Letter::Own("f", 0x1990_addc), named: &[
    ] },
    Who { id: "farmer_ronny", name: "Farmer Ronny", spanish: "Farmer Ronny", elsewhere: ["Farmer Ronny", "Farmer Ronny", "Farmer Ronny", "Farmer Ronny", "Farmer Ronny"], pictures: [0, 0], letter: Letter::Own("fr", 0x024e_f764), named: &[
    ] },
    Who { id: "farmer_wendy", name: "Farmer Wendy", spanish: "Farmer Wendy", elsewhere: ["Farmer Wendy", "Farmer Wendy", "Farmer Wendy", "Farmer Wendy", "Farmer Wendy"], pictures: [0, 0], letter: Letter::Own("fw", 0), named: &[
    ] },
    Who { id: "felipe", name: "Felipe", spanish: "Felipe", elsewhere: ["Фелипе", "フェリペ", "펠리페", "菲利佩", "菲利佩"], pictures: [0x3ce4_33a1_447f_badd, 0], letter: Letter::Game("f"), named: &[
        0x0a4e_7bca, 0x1012_e45f, 0x1306_440c, 0x1990_addc, 0x1a15_0993, 0x1e32_61f0, 0x2c36_91d0, 0x33ae_15eb, 0x3577_d4c1, 0x365c_59fc, 0x36fb_84df, 0x4d41_c9ff,
        0x4dc7_dc7d, 0x568f_3b7a, 0x60b7_fa92, 0x7548_8e24, 0x7d49_5244, 0x7da1_af41, 0x84a4_77b4, 0x850b_4ca7, 0x8965_53df, 0x8be7_3aca, 0x93da_9baa, 0xb588_cabb,
        0xc758_e58a, 0xd3c8_9fbb, 0xdb61_f8c4, 0xe4d3_e506, 0xe573_df69, 0xe830_6d4a, 0xec5c_f9aa, 0xf7e5_85e1,
    ] },
    Who { id: "felixtheten", name: "Felixtheten", spanish: "Felixtheten", elsewhere: ["Felixtheten", "Felixtheten", "Felixtheten", "Felixtheten", "Felixtheten"], pictures: [0, 0], letter: Letter::Own("f", 0x1990_addc), named: &[
    ] },
    Who { id: "fire_marshal", name: "Fire Marshal", spanish: "Fire Marshal", elsewhere: ["Fire Marshal", "Fire Marshal", "Fire Marshal", "Fire Marshal", "Fire Marshal"], pictures: [0, 0], letter: Letter::Own("fm", 0), named: &[
    ] },
    Who { id: "firewitch", name: "Firewitch", spanish: "Firewitch", elsewhere: ["Firewitch", "Firewitch", "Firewitch", "Firewitch", "Firewitch"], pictures: [0, 0], letter: Letter::Own("f", 0x1990_addc), named: &[
    ] },
    Who { id: "florencio", name: "Florencio", spanish: "Florencio", elsewhere: ["Florencio", "Florencio", "Florencio", "Florencio", "Florencio"], pictures: [0, 0], letter: Letter::Own("f", 0x1990_addc), named: &[
    ] },
    Who { id: "floyd_martin", name: "Floyd", spanish: "Floyd", elsewhere: ["Флойд", "フロイド", "플로이드", "弗洛伊德", "弗洛伊德"], pictures: [0, 0], letter: Letter::Own("fm", 0), named: &[
        0x1c61_41ea, 0x59c1_a00f, 0xf057_ddce,
    ] },
    Who { id: "francisco_delgado", name: "Francisco", spanish: "Francisco", elsewhere: ["Франсиско", "フランシスコ", "프란시스코", "法蘭西斯科", "弗朗西斯科"], pictures: [0x346b_25e0_545a_543f, 0], letter: Letter::Game("fd"), named: &[
        0x17ac_8378, 0x17f3_fd1e, 0x2401_c31d, 0x3717_ba6d, 0x3fd5_e759, 0x406c_2102, 0x4d5d_0cfe, 0x4d5d_90c0, 0x4da2_fed0, 0x5eb7_9338, 0x66a1_1157, 0x7ca2_cecf,
        0x9209_09e6, 0x9c1b_f672, 0x9f67_d212, 0xa331_9f6e, 0xa33c_ed3b, 0xa5fe_3195, 0xa8fb_739d, 0xb4a5_2050, 0xbe89_fcbb, 0xd2bd_b246, 0xd5ed_43eb, 0xd972_189e,
        0xdfa7_97ce, 0xe3b0_6758, 0xe6f4_1ada, 0xed98_6a74, 0xfb3c_a50c, 0xfd34_5993,
    ] },
    Who { id: "frank", name: "Frank", spanish: "Frank", elsewhere: ["Frank", "Frank", "Frank", "Frank", "Frank"], pictures: [0, 0], letter: Letter::Game("fp"), named: &[
        0x2e78_7893, 0x3666_990e, 0x3c84_f585, 0xd31c_b9bd,
    ] },
    Who { id: "frankie_delight", name: "Frankie", spanish: "Frankie", elsewhere: ["Фрэнки", "フランキー", "프랭키", "法蘭基", "弗兰奇"], pictures: [0, 0], letter: Letter::Own("fd", 0x7ca2_cecf), named: &[
        0x32d4_452a, 0x57b5_f7fa, 0x59db_27c6, 0x6703_869d, 0x8057_bb57, 0x81d2_27e3, 0x9908_bc4e, 0xac34_7ca7, 0xba6e_8737, 0xc37a_b562, 0xd7c7_6c79, 0xe5a4_3bd4,
    ] },
    Who { id: "freddie", name: "Freddie", spanish: "Freddie", elsewhere: ["Фредди", "フレディ", "프레디", "佛萊迪", "弗雷迪"], pictures: [0x84a5_2a8c_40c3_fbe2, 0], letter: Letter::Game("fr"), named: &[
        0x024e_f764, 0x08ff_883e, 0x0dda_c988, 0x177b_7582, 0x22ac_b333, 0x23cc_8175, 0x2929_915b, 0x2d7d_ed0c, 0x3ec7_bf1b, 0x4448_0374, 0x6eb6_2d5d, 0x7381_2e2d,
        0x8427_fe79, 0xae78_e2c5, 0xb5fd_57df, 0xb74b_3291, 0xbdde_c79d, 0xc00e_bb49, 0xd801_ff69, 0xdc47_81ce, 0xe0fa_032c, 0xe234_dd99, 0xe939_1ce1, 0xf3fa_49fe,
    ] },
    Who { id: "gabriel", name: "Gabriel", spanish: "Gabriel", elsewhere: ["Габриэль", "ガブリエル", "가브리엘", "加百列", "加布里埃尔"], pictures: [0, 0], letter: Letter::Own("g", 0xd41d_7ce9), named: &[
        0xda80_c954,
    ] },
    Who { id: "gil_reynolds", name: "Gil", spanish: "Gil", elsewhere: ["Гил", "ギル", "길", "吉爾", "吉尔"], pictures: [0, 0], letter: Letter::Own("gr", 0), named: &[
        0x087c_63f3, 0x0cf9_b3e3, 0x0d63_416e, 0x1216_1f8f, 0x1f95_7f02, 0x2692_6292, 0x2df3_8bf6, 0x421b_b5a9, 0x5920_5dd9, 0x6457_2c77, 0x6fbd_50aa, 0x7834_ec4f,
        0x87cd_e6d2, 0x8faf_3bb9, 0x9f54_4f5c, 0xca8a_c5e3, 0xe100_a8bc, 0xe87b_ce41, 0xe8d9_9042, 0xea56_ead9, 0xffc7_be1e,
    ] },
    Who { id: "giorgio_gallo", name: "Giorgio", spanish: "Giorgio", elsewhere: ["Джорджо", "ジョルジオ", "조르지오", "喬治歐", "乔吉奥"], pictures: [0x5c26_749d_6e6e_4e7f, 0x414c_3c2a_59ff_57ec], letter: Letter::Own("gg", 0), named: &[
        0x045a_7297, 0x0a5b_f346, 0x17fe_08c5, 0x1c76_07ed, 0x2166_9bba, 0x2b83_f1a0, 0x388f_8ca4, 0x40de_f0ba, 0x4748_12db, 0x4757_181c, 0x4aa3_553b, 0x5164_b805,
        0x5724_7eb1, 0x59d4_8002, 0x6373_cbac, 0x657a_1959, 0x66cb_5d67, 0x7497_b1de, 0x7609_f9ef, 0x76b0_9325, 0x8072_9c12, 0x8b5e_e12d, 0x8f2d_8fc3, 0x9103_0874,
        0x9129_dbec, 0x93d9_0ed3, 0x9510_5bf0, 0x9afd_7026, 0x9cc2_349a, 0x9cdd_72d4, 0xa37b_cb44, 0xa748_eb91, 0xa750_2e6c, 0xa942_6ca8, 0xbfab_5b6f, 0xc179_0f1d,
        0xc680_5846, 0xcecf_ac55, 0xd345_8387, 0xd41d_7ce9, 0xd9e4_65e9, 0xe196_2bfb, 0xe267_94e7, 0xf89b_dcfd, 0xfbfa_459f,
    ] },
    Who { id: "gustavo_herrera", name: "Gustavo", spanish: "Gustavo", elsewhere: ["Густаво", "グスターヴォ", "구스타보", "蓋茲塔沃", "古斯塔沃"], pictures: [0x4bea_ef34_34a3_ba4d, 0], letter: Letter::Own("gh", 0), named: &[
        0x0ef1_6c90, 0x4f92_94ca, 0x6937_a44f, 0x6ba8_1206, 0x704a_39c3, 0x7d0a_e750, 0x86ef_be7a, 0xa994_a751, 0xbaee_38fd,
    ] },
    Who { id: "benedict_halifax", name: "Halifax", spanish: "Halifax", elsewhere: ["Галифакс", "ハリファックス", "핼리팩스", "哈利法克斯", "哈利法克斯"], pictures: [0xedef_6d4d_c4db_917c, 0], letter: Letter::Game("bh"), named: &[
        0x02ac_22df, 0x10e5_8122, 0x1ba6_b73d, 0x1d94_ad6c, 0x1f22_c2b5, 0x34f0_4860, 0x37f7_2615, 0x3a9c_cedf, 0x3b15_6235, 0x3e22_de1c, 0x3f81_8392, 0x4676_b8a3,
        0x4df6_37b3, 0x5ed4_309e, 0x5f94_fff9, 0x5fd6_0f1e, 0x606d_eeb2, 0x6827_1b5f, 0x6943_6b8f, 0x69b1_23b9, 0x6ad1_3d2a, 0x6d2b_cdec, 0x7637_e88e, 0x7774_8403,
        0x8390_78e2, 0x83ff_ce07, 0x9966_1ba6, 0x9c52_fe17, 0x9cd9_5a5a, 0xaa17_ef99, 0xab4d_c6c4, 0xbfe5_043b, 0xc0e6_4847, 0xc3bd_0e94, 0xcf92_0ac6, 0xd13a_253e,
        0xd545_853e, 0xd7b4_0383, 0xdc46_83f0, 0xdd81_d5a2, 0xdf60_fe7b, 0xdf65_dfcb, 0xe4a2_7725, 0xeb46_e57f, 0xec60_e213, 0xed34_34ef, 0xf91d_6b17, 0xffd2_83d0,
    ] },
    Who { id: "hammerlady", name: "Hammerlady", spanish: "Hammerlady", elsewhere: ["Hammerlady", "Hammerlady", "Hammerlady", "Hammerlady", "Hammerlady"], pictures: [0, 0], letter: Letter::Own("h", 0xc5b8_90ef), named: &[
    ] },
    Who { id: "hank", name: "Hank", spanish: "Hank", elsewhere: ["Хэнк", "ハンク", "행크", "漢克", "汉克"], pictures: [0, 0], letter: Letter::Own("h", 0xc5b8_90ef), named: &[
        0x4a09_9b02, 0x6f6b_d4df, 0x7a51_5814, 0xa56f_d1cd, 0xb6e4_74b6, 0xd085_27f7,
    ] },
    Who { id: "hector_bookie", name: "Hector", spanish: "Héctor", elsewhere: ["Гектор", "ヘクター", "엑토르", "赫克托", "赫克特"], pictures: [0, 0], letter: Letter::Own("hb", 0), named: &[
        0x5d37_b8bf, 0x9dd6_42f1, 0xd999_ed9c,
    ] },
    Who { id: "herbert_watson", name: "Herbert", spanish: "Herbert", elsewhere: ["Герберт", "ハーバート", "허버트", "賀伯特", "赫伯特"], pictures: [0, 0], letter: Letter::Own("hw", 0), named: &[
        0xaf6f_9ee0,
    ] },
    Who { id: "hitman", name: "Hitman", spanish: "Hitman", elsewhere: ["Hitman", "Hitman", "Hitman", "Hitman", "Hitman"], pictures: [0, 0], letter: Letter::Own("h", 0xc5b8_90ef), named: &[
    ] },
    Who { id: "homeowner", name: "Homeowner", spanish: "Homeowner", elsewhere: ["Homeowner", "Homeowner", "Homeowner", "Homeowner", "Homeowner"], pictures: [0, 0], letter: Letter::Own("h", 0xc5b8_90ef), named: &[
    ] },
    Who { id: "hotel_bartender", name: "Hotel Bartender", spanish: "Hotel Bartender", elsewhere: ["Hotel Bartender", "Hotel Bartender", "Hotel Bartender", "Hotel Bartender", "Hotel Bartender"], pictures: [0, 0], letter: Letter::Own("hb", 0), named: &[
    ] },
    Who { id: "hotelwoman", name: "Hotelwoman", spanish: "Hotelwoman", elsewhere: ["Hotelwoman", "Hotelwoman", "Hotelwoman", "Hotelwoman", "Hotelwoman"], pictures: [0, 0], letter: Letter::Own("h", 0xc5b8_90ef), named: &[
    ] },
    Who { id: "iris", name: "Iris", spanish: "Iris", elsewhere: ["Iris", "Iris", "Iris", "Iris", "Iris"], pictures: [0, 0], letter: Letter::Game("if"), named: &[
        0x787b_7875,
    ] },
    Who { id: "isabella", name: "Isabella", spanish: "Isabella", elsewhere: ["Isabella", "Isabella", "Isabella", "Isabella", "Isabella"], pictures: [0, 0], letter: Letter::Own("i", 0), named: &[
    ] },
    Who { id: "jacki", name: "Jacki", spanish: "Jacki", elsewhere: ["Джеки", "ジャッキー", "재키", "賈姬", "杰琪"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x03dd_9319, 0x86c1_0b81, 0xd5f3_39a2, 0xfa2f_2036,
    ] },
    Who { id: "jackson_strap", name: "Jackson Strap", spanish: "Jackson Strap", elsewhere: ["Джексон Стрэп", "ジャクソン・ストラップ", "잭슨 스트랩", "傑克森固定帶", "杰克逊·斯特拉普"], pictures: [0, 0], letter: Letter::Own("js", 0), named: &[
        0x8e6c_694e,
    ] },
    Who { id: "jada_watts", name: "Jada Watts", spanish: "Jada Watts", elsewhere: ["Джада Уоттс", "ジェイダ・ワッツ", "제이다 와츠", "潔達．華茲", "贾达·瓦茨"], pictures: [0, 0], letter: Letter::Own("jw", 0x6e11_23b3), named: &[
        0x1bd3_e8bc, 0x22f3_5e6d, 0x4f15_8f84, 0x6738_8e14, 0x693a_f781, 0xb7cf_75ed,
    ] },
    Who { id: "jalen_wang", name: "Jalen", spanish: "Jalen", elsewhere: ["Джейлен", "ジェイレン", "제일런", "杰倫", "杰伦"], pictures: [0x8354_75d2_46c0_d639, 0x3c5d_d036_e185_699c], letter: Letter::Game("jw"), named: &[
        0x72d3_5879, 0x97f9_8708, 0xbdad_84c9,
    ] },
    Who { id: "janet", name: "Janet", spanish: "Janet", elsewhere: ["Дженет", "ジャネット", "재닛", "珍妮特", "简妮特"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x1887_28ad, 0x91e3_acac, 0xed1d_a930, 0xf3ff_6219,
    ] },
    Who { id: "janice", name: "Janice", spanish: "Janice", elsewhere: ["Дженис", "ジャニス", "재니스", "珍妮絲", "珍妮丝"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x0252_08e6, 0x0512_6215, 0x0d2d_357a, 0x44da_935d, 0x74ee_1c5c, 0xe6c6_4507, 0xea8a_03ec,
    ] },
    Who { id: "jasir", name: "Jasir", spanish: "Jasir", elsewhere: ["Ясир", "ヤシル", "야시르", "賈西爾", "贾西尔"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x5a37_acfd,
    ] },
    Who { id: "jaylah", name: "Jaylah", spanish: "Jaylah", elsewhere: ["Джейла", "ジェイラー", "제일라", "潔拉", "婕拉"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x1d67_4b5b,
    ] },
    Who { id: "jeff", name: "Jeff", spanish: "Jeff", elsewhere: ["Джефф", "ジェフ", "제프", "傑夫", "杰夫"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x1f34_39e5, 0x4734_8c14, 0x56c9_0331, 0x5c09_d592, 0x6c9a_8774, 0x7729_b781, 0x82f0_87fe, 0x91c5_7650, 0xe496_43a8,
    ] },
    Who { id: "chart_bachelor", name: "Jeremy", spanish: "Jeremy", elsewhere: ["Джереми", "ジェレミー", "제레미", "傑瑞米", "杰里米"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
    ] },
    Who { id: "jeremy", name: "Jeremy", spanish: "Jeremy", elsewhere: ["Джереми", "ジェレミー", "제레미", "傑瑞米", "杰里米"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x17f0_9902, 0x20fd_298a, 0x2fb8_acef, 0x6c9e_98a6, 0xbf7e_390a, 0xceb0_3c99, 0xd482_3abd, 0xd9f6_0109, 0xe253_064e,
    ] },
    Who { id: "jerry_turner", name: "Jerry", spanish: "Jerry", elsewhere: ["Джерри", "ジェリー", "제리", "傑瑞", "杰瑞"], pictures: [0, 0], letter: Letter::Own("jt", 0), named: &[
        0xbdb1_60e5,
    ] },
    Who { id: "jess", name: "Jess", spanish: "Jess", elsewhere: ["Джесс", "ジェス", "제스", "潔西", "洁西"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x1e5d_bc21, 0x7691_5ae0, 0xa84e_b55e,
    ] },
    Who { id: "jimmy_de_santa", name: "Jimmy De Santa", spanish: "Jimmy De Santa", elsewhere: ["Джимми Де Санта", "ジミー・デサンタ", "지미 드 산타", "吉米．迪聖塔", "吉米·迪圣塔"], pictures: [0x2177_0c78_9146_c629, 0], letter: Letter::Own("js", 0), named: &[
        0x0fdd_1602, 0x642a_b5f5, 0x6c81_225c, 0x7efd_f41e, 0xc1f0_6ed8, 0xdecc_7751,
    ] },
    Who { id: "jimmy_speargunguy", name: "Jimmy", spanish: "Jimmy", elsewhere: ["Джимми", "ジミー", "지미", "吉米", "吉米"], pictures: [0, 0], letter: Letter::Own("js", 0), named: &[
    ] },
    Who { id: "joe_lannuzzi", name: "Joe Lannuzzi", spanish: "Joe Lannuzzi", elsewhere: ["Joe Lannuzzi", "Joe Lannuzzi", "Joe Lannuzzi", "Joe Lannuzzi", "Joe Lannuzzi"], pictures: [0, 0], letter: Letter::Own("jl", 0), named: &[
    ] },
    Who { id: "joey", name: "Joey", spanish: "Joey", elsewhere: ["Джоуи", "ジョーイ", "조이", "喬伊", "乔伊"], pictures: [0x13e8_6f77_8f0c_87f4, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x03f7_26c6, 0x11d5_1105, 0x25c4_5e20, 0x34cd_ec35, 0x3569_d4b3, 0x3715_377e, 0x460a_1456, 0x49e9_4c7f, 0x608f_8786, 0x6146_dfc3, 0x8141_5fda, 0x8d5a_5cbf,
        0x9596_aff5, 0x9755_3638, 0x97d1_139a, 0x9acb_1db5, 0xaf8d_4948, 0xbe8c_1251, 0xc1cf_23c9, 0xc889_5c73, 0xc88e_430a, 0xcd9b_dbf0, 0xd2d0_8f7e, 0xe1f6_fbf3,
        0xe2c8_58fa, 0xe4d9_17af, 0xe9bf_e9f6, 0xec1b_c5b6, 0xf22c_2ff3,
    ] },
    Who { id: "jordan", name: "Jordan", spanish: "Jordan", elsewhere: ["Джордан", "ジョーダン", "조던", "喬登", "乔丹"], pictures: [0, 0], letter: Letter::Own("j", 0x3fa6_ded3), named: &[
        0x3830_f322,
    ] },
    Who { id: "jose_bermudez", name: "Jose Bermudez", spanish: "Jose Bermudez", elsewhere: ["Jose Bermudez", "Jose Bermudez", "Jose Bermudez", "Jose Bermudez", "Jose Bermudez"], pictures: [0, 0], letter: Letter::Own("jb", 0), named: &[
    ] },
    Who { id: "judd_beavan", name: "Judd", spanish: "Judd", elsewhere: ["Джадд", "ジャド", "저드", "賈德", "贾德"], pictures: [0xb1ad_48ce_4ddd_808e, 0], letter: Letter::Own("jb", 0), named: &[
        0x3d52_5a82, 0x3fca_aab1, 0x47b9_e9a5, 0x7371_9854, 0x791c_0e4f, 0x7988_a6e4, 0x9b82_34ca,
    ] },
    Who { id: "justin_tipman", name: "Justin Tipman", spanish: "Justin Tipman", elsewhere: ["Justin Tipman", "Justin Tipman", "Justin Tipman", "Justin Tipman", "Justin Tipman"], pictures: [0, 0], letter: Letter::Own("jt", 0), named: &[
    ] },
    Who { id: "kai", name: "Kai", spanish: "Kai", elsewhere: ["Kai", "Kai", "Kai", "Kai", "Kai"], pictures: [0x7e42_37a6_ea01_b407, 0], letter: Letter::Own("k", 0x0235_7cfa), named: &[
        0x2906_1aa0,
    ] },
    Who { id: "kamal", name: "Kamal", spanish: "Kamal", elsewhere: ["Камаль", "カマル", "카말", "卡茂爾", "卡迈"], pictures: [0, 0], letter: Letter::Own("k", 0x0235_7cfa), named: &[
        0xb7c3_8ef0, 0xd856_5bd6, 0xf207_4098,
    ] },
    Who { id: "karim", name: "Karim", spanish: "Karim", elsewhere: ["Карим", "カリム", "카림", "卡里姆", "卡里姆"], pictures: [0x23b6_670b_cc44_84d0, 0], letter: Letter::Game("k"), named: &[
        0x0235_7cfa, 0x0392_bdb8, 0x03ff_1802, 0x0615_2e6d, 0x07f3_5891, 0x09db_076e, 0x0ec9_bc84, 0x160e_2c1e, 0x17f3_fd1e, 0x1d9f_502a, 0x2383_8d6c, 0x2938_f4b4,
        0x2b4b_c464, 0x30d4_183a, 0x3522_579e, 0x3661_7b8b, 0x388f_8ca4, 0x4d05_2042, 0x5fc3_7a7a, 0x654a_3e4b, 0x6643_4039, 0x66e2_fae1, 0x6b79_caaa, 0x7609_f9ef,
        0x77ad_05d7, 0x7ada_7bf9, 0x84a4_77b4, 0x8c6b_92c3, 0x988d_fcf0, 0x9da4_fb30, 0xa376_5a59, 0xa666_187f, 0xa860_14ce, 0xaa19_2fbf, 0xaf3f_b8d2, 0xb29e_af46,
        0xb424_79ef, 0xbaad_4e4a, 0xbb2d_35e9, 0xc56f_be54, 0xc9db_bb34, 0xcae6_2586, 0xcfa1_30e4, 0xcfbc_a177, 0xd05a_c2f9, 0xde69_06f5, 0xdfe1_ef01, 0xe208_ae58,
        0xf8fd_98a5,
    ] },
    Who { id: "kd", name: "KD", spanish: "KD", elsewhere: ["KD", "KD", "KD", "KD", "KD"], pictures: [0, 0], letter: Letter::Own("k", 0x0235_7cfa), named: &[
        0x1205_d55a, 0x1246_5fc8, 0x224e_9a8c, 0x26de_2d08, 0x53f2_1ef1, 0x8523_b5f8, 0x852b_d335, 0x9039_08bd, 0x93a6_e886, 0x9db9_3baf, 0xc18d_5cfb, 0xcb62_de41,
        0xe3aa_21df, 0xf6d2_cfd4, 0xff21_aa84,
    ] },
    Who { id: "kenny_brewster", name: "Kenny", spanish: "Kenny", elsewhere: ["Кенни", "ケニー", "케니", "肯尼", "肯尼"], pictures: [0, 0], letter: Letter::Own("kb", 0), named: &[
        0x3b51_5b03, 0x4237_83b4, 0x4554_4d7d, 0x4ef3_1cb0, 0x9541_37a3, 0xa4e2_cfc9, 0xb2b9_6b76, 0xd452_a7e8, 0xd89b_1da9, 0xff85_7e4d,
    ] },
    Who { id: "kent_andrews", name: "Kent Andrews", spanish: "Kent Andrews", elsewhere: ["Kent Andrews", "Kent Andrews", "Kent Andrews", "Kent Andrews", "Kent Andrews"], pictures: [0, 0], letter: Letter::Own("ka", 0), named: &[
    ] },
    Who { id: "kent_paul", name: "Kent Paul", spanish: "Kent Paul", elsewhere: ["Кент Пол", "ケント・ポール", "켄트 폴", "肯特．保羅", "肯特·保罗"], pictures: [0, 0], letter: Letter::Own("kp", 0), named: &[
        0xb7a9_dd78, 0xc5ee_579b, 0xdf8e_9727,
    ] },
    Who { id: "kenton_rees", name: "Kenton", spanish: "Kenton", elsewhere: ["Кентон", "ケントン", "켄튼", "肯頓", "肯顿"], pictures: [0x9e49_a858_bb91_2cd4, 0xac6e_807f_6719_d1c3], letter: Letter::Game("kr"), named: &[
        0x020f_6b85, 0x0297_479d, 0x06d9_a115, 0x06e6_6ac0, 0x07ba_b3cd, 0x08be_1dfd, 0x0988_49dc, 0x0aac_cb38, 0x15c9_c95e, 0x18bf_6420, 0x1b3f_d66e, 0x1d69_3ffd,
        0x266b_dd8d, 0x2ce2_18c2, 0x2faf_21cc, 0x35e3_084b, 0x3aef_6343, 0x49f5_f057, 0x4ab2_6b5a, 0x549c_1fd5, 0x56ef_51a7, 0x579c_84e4, 0x5eab_7264, 0x6225_4329,
        0x6453_4cfd, 0x652f_d75f, 0x6d7b_eeb7, 0x6eae_8e43, 0x7743_ffb0, 0x7baa_1474, 0x7f2a_dfab, 0x8164_bab0, 0x831d_2a06, 0x8371_fe9e, 0x8514_e071, 0x86b2_c98c,
        0x897c_87ae, 0x89cb_f4a4, 0x8c2e_0379, 0x8cf6_dfc9, 0x8e9b_2c92, 0x9dbb_d941, 0xa55c_e1a8, 0xaa16_1841, 0xb3ed_519f, 0xb48b_2230, 0xb629_800d, 0xbe33_b6ea,
        0xc299_d716, 0xc3b7_cb28, 0xc42b_8014, 0xc59f_e2d9, 0xc62a_e8fe, 0xc69d_b4c2, 0xc7c7_59e4, 0xccf7_7573, 0xcdc2_121f, 0xce43_13a9, 0xd0c1_0fa2, 0xd0f7_b5fe,
        0xd1b0_b1da, 0xd247_42bb, 0xd2db_4582, 0xd758_00fc, 0xda95_ace8, 0xdb5a_4b88, 0xe181_f2b5, 0xe85a_9d4d, 0xe915_733b, 0xe9d1_2687, 0xedc1_127d, 0xedd4_d0e7,
        0xeeeb_1955, 0xf06a_8d38, 0xf746_2558, 0xf755_6551, 0xf989_60cb, 0xfb5b_4baf, 0xfcfd_6753, 0xfec8_6c7a, 0xff89_caa9,
    ] },
    Who { id: "kevin_kueh", name: "Kevin", spanish: "Kevin", elsewhere: ["Кевин", "ケビン", "케빈", "凱文", "凯文"], pictures: [0, 0], letter: Letter::Own("kk", 0), named: &[
        0x031d_7109, 0x0fc1_56a4, 0x1918_6c9d, 0x95d3_5567, 0xa174_d07f, 0xa400_fee6, 0xb0cc_19ac, 0xbc27_cbaa, 0xfbfa_459f,
    ] },
    Who { id: "kordell_grant", name: "Kordell", spanish: "Kordell", elsewhere: ["Корделл", "コーデル", "코델", "科德爾", "科德尔"], pictures: [0x8a7e_bb31_a66f_5013, 0], letter: Letter::Game("kg"), named: &[
        0x0ce0_d434, 0x23ed_33e6, 0x2ad3_8f85, 0x388f_8ca4, 0x3998_95c1, 0x427d_5d2d, 0x48dc_f677, 0x4ebc_8ffc, 0x5c51_aca2, 0x5db4_fe17, 0x601c_6ca1, 0x699e_a5dd,
        0x6b7c_dbe5, 0x6cc9_e876, 0x6eb4_3a8d, 0x6efd_6b0e, 0x6f7f_f99f, 0x71a4_c870, 0x7609_f9ef, 0x7686_e216, 0x7901_c2fd, 0x79d3_52e0, 0x8040_c62f, 0x84a6_26cd,
        0x887c_7d03, 0x9faa_bab9, 0x9ff7_784f, 0xa9b4_6940, 0xad13_354d, 0xae99_9917, 0xaf9a_1874, 0xaff5_1ef2, 0xb0a5_9cb6, 0xb29e_af46, 0xba8e_107c, 0xbd7d_4595,
        0xc215_3d6a, 0xc217_f7f4, 0xcb33_f5a5, 0xd101_4b6e, 0xd1db_2e62, 0xd537_00f5, 0xd5cc_0f15, 0xd6a0_ba79, 0xd876_e586, 0xd8fa_d7c6, 0xe6e3_e7ee, 0xe839_6ae3,
        0xf1b7_9ac4, 0xf752_f3ab, 0xfea3_627d, 0xff43_3f8f,
    ] },
    Who { id: "chart_friend", name: "Kyle", spanish: "Kyle", elsewhere: ["Кайл", "カイル", "카일", "凱爾", "凯尔"], pictures: [0, 0], letter: Letter::Own("k", 0x0235_7cfa), named: &[
    ] },
    Who { id: "kyle", name: "Kyle", spanish: "Kyle", elsewhere: ["Кайл", "カイル", "카일", "凱爾", "凯尔"], pictures: [0, 0], letter: Letter::Game("km"), named: &[
        0x0065_0c04, 0x05a8_e2bd, 0x05ce_030f, 0x0d0f_d4fe, 0x0f1e_73b0, 0x1193_2d93, 0x1c3b_0596, 0x1cc2_2bae, 0x1e84_ccc3, 0x1fda_14a5, 0x339e_1c48, 0x35c9_2e9b,
        0x3af0_5aa6, 0x3b02_8d0c, 0x3cb4_ba66, 0x47d5_7697, 0x4e27_0a97, 0x5053_d5b3, 0x50e0_cbf4, 0x5c03_c7dc, 0x7146_1e2e, 0x7758_c5a0, 0x7d05_20e7, 0x853f_b4bd,
        0x85bd_8a44, 0x8a33_cce9, 0x97bf_a02e, 0x98cb_1fe8, 0xb0be_1ab8, 0xb909_0b36, 0xc4a0_43fc, 0xc52f_a6c4, 0xcb5f_de49, 0xccef_81e1, 0xccf4_3d9d, 0xce0f_0441,
        0xcf58_89b5, 0xd4e0_8abc, 0xda2f_88ab, 0xdc30_673a, 0xe4a8_87de, 0xe7e2_262c, 0xe911_1a4d, 0xeaf3_db8e, 0xeeb5_7bb4, 0xf606_38ec, 0xf6d2_41f0, 0xfbbc_cc2c,
        0xfd00_ae14, 0xfff6_9c87,
    ] },
    Who { id: "lance_the_dancer", name: "Lance", spanish: "Lance", elsewhere: ["Лэнс", "ランス", "랜스", "蘭斯", "兰斯"], pictures: [0, 0], letter: Letter::Own("ld", 0), named: &[
        0x4915_7170, 0x9039_87e0, 0xfaa6_69ae,
    ] },
    Who { id: "lavaughn", name: "Lavaughn", spanish: "Lavaughn", elsewhere: ["Lavaughn", "Lavaughn", "Lavaughn", "Lavaughn", "Lavaughn"], pictures: [0, 0], letter: Letter::Own("l", 0xfe3d_c9b5), named: &[
    ] },
    Who { id: "levi", name: "Levi", spanish: "Levi", elsewhere: ["Леви", "リーヴァイ", "리바이", "李維", "列维"], pictures: [0xd5d1_4631_0be1_155c, 0], letter: Letter::Game("l_v"), named: &[
        0x31d9_e4e0,
    ] },
    Who { id: "lexy_campbell", name: "Lexy", spanish: "Lexy", elsewhere: ["Лекси", "レクシー", "렉시", "蕾希", "莱克西"], pictures: [0, 0], letter: Letter::Own("lc", 0), named: &[
        0x2b7e_1b5b,
    ] },
    Who { id: "linda", name: "Linda", spanish: "Linda", elsewhere: ["Линда", "リンダ", "린다", "琳達", "琳达"], pictures: [0x6220_a2d4_5c51_a247, 0], letter: Letter::Game("ls"), named: &[
        0x16dd_f9dd, 0x1a7b_8239, 0x2f99_b1e8, 0x3e30_4f15, 0x40ed_9e15, 0x4704_c4a8, 0x5390_7627, 0x57be_027b, 0x5c88_b8e4, 0x66f3_8ded, 0x77d4_7550, 0x7ca9_429d,
        0x8310_a800, 0x8331_d962, 0x956f_7ddd, 0xa59b_7f2f, 0xb078_4947, 0xb0b4_7ef6, 0xb0de_34b6, 0xb7cf_b838, 0xc852_a7d4, 0xc856_68d3, 0xd080_5d7b, 0xd857_79ca,
        0xe19e_023c, 0xeb52_34d7,
    ] },
    Who { id: "liquid_wilson", name: "Liquid Wilson", spanish: "Liquid Wilson", elsewhere: ["Liquid Wilson", "Liquid Wilson", "Liquid Wilson", "Liquid Wilson", "Liquid Wilson"], pictures: [0xfe9f_d8f3_ec58_3b4f, 0], letter: Letter::Own("lw", 0), named: &[
        0x1bdf_64b8, 0x6082_bd2d, 0xe62a_c87f, 0xe79e_3827,
    ] },
    Who { id: "little_sal", name: "Little Sal", spanish: "Little Sal", elsewhere: ["Little Sal", "Little Sal", "Little Sal", "Little Sal", "Little Sal"], pictures: [0, 0], letter: Letter::Own("ls", 0x5c88_b8e4), named: &[
    ] },
    Who { id: "liz_jackson", name: "Liz", spanish: "Liz", elsewhere: ["Лиз", "リズ", "리즈", "莉茲", "丽兹"], pictures: [0xd31d_0375_993d_94d7, 0], letter: Letter::Own("lj", 0), named: &[
        0x1918_6c9d, 0x6373_cbac, 0x6ffc_52dd, 0x72da_ff7b, 0xb276_b4dc, 0xd2ce_cd1f, 0xfbfa_459f,
    ] },
    Who { id: "lorena_caminos", name: "Lorena", spanish: "Lorena", elsewhere: ["Лорена", "ロレーナ", "로레나", "洛蕾娜", "洛瑞娜"], pictures: [0x8bef_bf9a_d7fe_5a5f, 0], letter: Letter::Own("lc", 0), named: &[
        0x000b_10b3, 0x2650_9418, 0x38a7_5bc3, 0x6368_e74c, 0x735e_3031, 0x7805_0e74, 0x86f3_7efc, 0xa68e_d6a6, 0xc031_3074, 0xe9ad_a323, 0xf740_7683,
    ] },
    Who { id: "lori", name: "Lori", spanish: "Lori", elsewhere: ["Лори", "ロリ", "로리", "洛莉", "洛莉"], pictures: [0x9e6b_c0cb_62e9_b4a1, 0], letter: Letter::Game("lh"), named: &[
        0x0235_5130, 0x0ded_deb1, 0x14a9_7c60, 0x1801_09ff, 0x1c5f_d97d, 0x2066_0474, 0x2c78_829b, 0x3018_a3d9, 0x3737_6e45, 0x3dad_a528, 0x440d_ca26, 0x48ba_64a5,
        0x4f3e_8416, 0x5cfd_0ee8, 0x6832_b5f0, 0x6c6c_b2cd, 0x702b_3bc2, 0x77cb_4ea2, 0x7866_b6d2, 0x86a5_dd2b, 0x88c0_94ca, 0x9598_c8c3, 0x965c_46fa, 0x9b8e_c05e,
        0xc9a4_9627, 0xcae7_4919, 0xd1b8_cdfb, 0xdd2b_da2f, 0xde96_c162, 0xea70_959a, 0xeb74_43f7, 0xf543_0445,
    ] },
    Who { id: "lucia_dad", name: "Lucia Dad", spanish: "Lucia Dad", elsewhere: ["Lucia Dad", "Lucia Dad", "Lucia Dad", "Lucia Dad", "Lucia Dad"], pictures: [0, 0], letter: Letter::Own("ld", 0), named: &[
    ] },
    Who { id: "lucky_the_dancer", name: "Lucky", spanish: "Lucky", elsewhere: ["Лаки", "ラッキー", "럭키", "幸運", "拉奇"], pictures: [0, 0], letter: Letter::Own("ld", 0), named: &[
        0x0c63_473b, 0x138c_a1c7, 0x3a0a_ddf3, 0x5fff_0f2b, 0x6171_aa51, 0xc558_b923, 0xf6e4_f890, 0xfcb6_fbb6,
    ] },
    Who { id: "luis", name: "Luis", spanish: "Luis", elsewhere: ["Луис", "ルイス", "루이스", "路易斯", "路易斯"], pictures: [0, 0], letter: Letter::Own("l", 0xfe3d_c9b5), named: &[
        0x5f62_13fc,
    ] },
    Who { id: "maleek_rivers", name: "Maleek Rivers", spanish: "Maleek Rivers", elsewhere: ["Малик Риверс", "マリーク・リバーズ", "말릭 리버스", "馬利克．里弗斯", "马利克·瑞弗斯"], pictures: [0x021b_b38d_e60f_c8ba, 0], letter: Letter::Own("mr", 0), named: &[
        0x0561_e105, 0x0d2a_b78b, 0x0fdd_1602, 0x1db2_1e23, 0x24e9_689a, 0x2556_422a, 0x2689_e307, 0x3f9d_055f, 0x4ef6_0307, 0x4f0c_1804, 0x6b94_a008, 0x8616_3d34,
        0x9383_ab27, 0x9964_aa63, 0x99c6_25fc, 0x9f40_2ff8, 0xb404_7c70, 0xbacc_41ce, 0xd014_157b, 0xdb1f_7485, 0xdd01_54c3, 0xdd0f_eb4e, 0xe458_b5be, 0xe662_9e96,
        0xeaa3_4a99, 0xeee3_0d40, 0xf496_b841,
    ] },
    Who { id: "mam_matthews", name: "Mam", spanish: "Mam", elsewhere: ["Мэм", "マム", "마담", "老馬", "玛姆"], pictures: [0, 0], letter: Letter::Game("mm"), named: &[
        0x7aec_78ab, 0xa042_1706, 0xdddb_e814,
    ] },
    Who { id: "mangrove_hunter", name: "Mangrove Hunter", spanish: "Mangrove Hunter", elsewhere: ["Mangrove Hunter", "Mangrove Hunter", "Mangrove Hunter", "Mangrove Hunter", "Mangrove Hunter"], pictures: [0, 0], letter: Letter::Own("mh", 0), named: &[
    ] },
    Who { id: "manny_muscles", name: "Manny", spanish: "Manny", elsewhere: ["Мэнни", "マニー", "매니", "曼尼", "曼尼"], pictures: [0, 0], letter: Letter::Own("mm", 0xd160_296c), named: &[
        0x03e3_da05, 0x04b1_33e8, 0x2c38_27cb, 0x45c1_0ac8, 0x9807_afcc, 0xa7df_048e, 0xb0a3_6324, 0xf089_1764,
    ] },
    Who { id: "manuel", name: "Manuel", spanish: "Manuel", elsewhere: ["Мануэль", "マニュエル", "마누엘", "曼努爾", "曼纽尔"], pictures: [0x6d1b_0d9b_66c4_9943, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
        0x0a01_4fc0, 0x2a39_b17c, 0x2d0b_553a, 0x9870_419a, 0x9c08_f5f2, 0xb2b3_a1e8, 0xc483_49ea,
    ] },
    Who { id: "marcel", name: "Marcel", spanish: "Marcel", elsewhere: ["Marcel", "Marcel", "Marcel", "Marcel", "Marcel"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
    ] },
    Who { id: "marco", name: "Marco", spanish: "Marco", elsewhere: ["Марко", "マルコ", "마르코", "馬可", "马可"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
        0x3c01_0318, 0x798d_2108,
    ] },
    Who { id: "mario_the_dancer", name: "Mario", spanish: "Mario", elsewhere: ["Марио", "マリオ", "마리오", "瑪利歐", "马里奥"], pictures: [0, 0], letter: Letter::Own("md", 0), named: &[
        0x2f9d_6390, 0x31ce_20a5, 0x4897_4c8a, 0x53da_6310, 0x577a_a912, 0x7320_588e, 0x93f3_f360, 0xbd2a_5a49, 0xbf48_8a1e, 0xf89a_15fe, 0xfc97_e083,
    ] },
    Who { id: "marissa_tercio", name: "Marissa", spanish: "Marissa", elsewhere: ["Марисса", "マリッサ", "마리사", "瑪麗薩", "玛丽莎"], pictures: [0, 0], letter: Letter::Own("mt", 0), named: &[
        0xaa2d_f55a,
    ] },
    Who { id: "marta_ruiz", name: "Marta", spanish: "Marta", elsewhere: ["Марта", "マルタ", "마르타", "瑪塔", "玛塔"], pictures: [0x431b_6166_c322_b9c2, 0], letter: Letter::Own("mr", 0), named: &[
        0x2db5_f597, 0x7680_b2d0, 0x8035_758c, 0xaf9a_e9b1, 0xd069_af81, 0xef3c_954f,
    ] },
    Who { id: "marv_carpenter", name: "Marv", spanish: "Marv", elsewhere: ["Марв", "マーヴ", "마브", "馬文", "马夫"], pictures: [0, 0], letter: Letter::Own("mc", 0xa611_938c), named: &[
        0x6bba_fa3a, 0x86da_b0b1, 0xe4c9_390e,
    ] },
    Who { id: "maryam_ansari", name: "Maryam Ansari", spanish: "Maryam Ansari", elsewhere: ["Maryam Ansari", "Maryam Ansari", "Maryam Ansari", "Maryam Ansari", "Maryam Ansari"], pictures: [0, 0], letter: Letter::Own("ma", 0), named: &[
    ] },
    Who { id: "mattia", name: "Mattia", spanish: "Mattia", elsewhere: ["Маттиа", "マティア", "마티아", "馬蒂亞", "马蒂亚"], pictures: [0xa626_b444_5a94_76a5, 0], letter: Letter::Game("m"), named: &[
        0x11b1_84b3, 0x136a_a7b9, 0x15e8_8e73, 0x17d1_3f75, 0x1cbe_e19f, 0x2216_163e, 0x23d4_d9d8, 0x25fa_e865, 0x2662_9ada, 0x270a_2cd3, 0x2cc7_6fec, 0x33a7_eb65,
        0x38f7_545a, 0x39fb_6052, 0x4379_a92a, 0x454b_680f, 0x46f1_b127, 0x483d_bc9b, 0x4b57_4e8c, 0x4d69_40d9, 0x4dfe_bf5e, 0x5001_35e0, 0x50e6_f132, 0x5204_5781,
        0x521a_f464, 0x5608_2e2d, 0x5877_6f9b, 0x5b16_816b, 0x5ba3_e764, 0x6332_219b, 0x63ca_ae00, 0x640c_07a7, 0x6633_eed2, 0x67d4_2f07, 0x6c0f_7df1, 0x6fdc_4dce,
        0x70bd_b8e8, 0x7270_2a48, 0x73d0_8906, 0x7546_6dc7, 0x7632_1373, 0x7907_b5da, 0x796c_8310, 0x7a6e_9f5f, 0x7c63_9b80, 0x8068_b311, 0x80af_f463, 0x8500_cb92,
        0x8625_1e6f, 0x88a5_ed70, 0x9640_6176, 0x97b7_e082, 0x98b8_73b5, 0x9c00_2b97, 0x9c1c_e8e0, 0x9e4d_7d12, 0x9fb1_1241, 0xa100_80d3, 0xab26_ec51, 0xadea_b07b,
        0xaded_28d1, 0xb0d3_a70e, 0xb8fd_cf89, 0xbdd3_b41d, 0xbe9f_efef, 0xbec5_44b2, 0xc12b_c8f9, 0xc7cb_5afd, 0xc94e_6b3a, 0xd1e0_42fe, 0xd345_8387, 0xd41a_6cce,
        0xd9c0_6b0a, 0xdead_b287, 0xeb22_e4f8, 0xee05_aab5, 0xf043_c616, 0xf3a9_475a, 0xf690_a7e9, 0xf75a_cfa3, 0xf835_821a, 0xf89b_dcfd, 0xf8a8_ae29,
    ] },
    Who { id: "mendez", name: "Méndez", spanish: "Méndez", elsewhere: ["Мендес", "メンデス", "멘데즈", "門德茲", "门德斯"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
        0x0190_5f4e, 0x060a_a9c9, 0x1437_3be9, 0x1a8c_5b6a, 0x1e1e_0e94, 0x258d_92d8, 0x2d73_6e56, 0x30a3_4a5b, 0x60a7_52be, 0x62f7_6496, 0x63c5_dda1, 0x66cb_5d67,
        0x78fa_023c, 0x8039_39dd, 0x8240_79c4, 0x8d67_e51c, 0x910b_adfc, 0x9903_ea67, 0xa158_dd8b, 0xadcc_f76f, 0xb516_ba4c, 0xc6f2_1ebc, 0xc90e_9da6, 0xcb4d_11af,
        0xd65e_da04, 0xe636_87c2, 0xe928_c317, 0xf5fb_6078,
    ] },
    Who { id: "merman", name: "Merman", spanish: "Tritón", elsewhere: ["Русал", "マーマン", "머맨", "人魚男", "美男鱼"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
        0x340c_b0ad, 0xee1a_b8dc,
    ] },
    Who { id: "mia", name: "Mia", spanish: "Mía", elsewhere: ["Мия", "ミア", "미아", "米婭", "米娅"], pictures: [0x354d_df10_a489_9818, 0], letter: Letter::Game("mc"), named: &[
        0x0d3d_28db, 0x1a1d_c6ed, 0x2f2f_de05, 0x40d9_c376, 0x4276_4708, 0x49b1_59a2, 0x4a05_c2bf, 0x518e_4523, 0x5939_e8c3, 0x5a2a_4e09, 0x5bf7_b10f, 0x6f0a_136a,
        0x761a_2554, 0x7c29_b9f3, 0x8ac9_6628, 0x8c65_8d80, 0x90df_b351, 0xa611_938c, 0xb36a_a767, 0xb676_0c8f, 0xb94e_8efb, 0xbc50_1f6e, 0xbe1a_12cf, 0xc69e_2218,
        0xccd6_8423, 0xd01d_7e05, 0xd1c1_07b1, 0xd377_020a, 0xd3b1_423a, 0xd50a_efa8, 0xe4fc_7461, 0xeb40_e4b7, 0xef69_459d, 0xf605_42f4, 0xfe0d_7bd2,
    ] },
    Who { id: "mike_jimenez", name: "Mike", spanish: "Mike", elsewhere: ["Майк", "マイク", "마이크", "麥可", "麦克"], pictures: [0, 0], letter: Letter::Own("mj", 0), named: &[
        0x1bd0_729f, 0x2925_ba3e, 0x38da_df71, 0x4c72_8fce, 0x9283_3bee, 0xd1ad_6121, 0xf6d9_ae8d, 0xff9e_e223,
    ] },
    Who { id: "missy", name: "Missy", spanish: "Señorita", elsewhere: ["Мисси", "ミッシー", "아가씨", "小姐", "小姐"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
        0xc415_4bd0,
    ] },
    Who { id: "mommy", name: "Mommy", spanish: "Mami", elsewhere: ["Мамочка", "マミー", "Mommy", "媽咪", "妈咪"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
        0x66b9_ba3d,
    ] },
    Who { id: "monalisa", name: "Monalisa", spanish: "Monalisa", elsewhere: ["Monalisa", "Monalisa", "Monalisa", "Monalisa", "Monalisa"], pictures: [0, 0], letter: Letter::Own("m", 0x5608_2e2d), named: &[
    ] },
    Who { id: "moses_watkins", name: "Moses Watkins", spanish: "Moses Watkins", elsewhere: ["Мозес Уоткинс", "モーゼス・ワトキンス", "모제스 왓킨스", "摩西．沃特金斯", "摩西·沃金斯"], pictures: [0, 0], letter: Letter::Game("mw"), named: &[
        0x0dfe_213d, 0x4898_d91d, 0x4c9b_2f52, 0x6803_1568, 0x828d_6e9c, 0xf075_bf48, 0xf781_5ed8,
    ] },
    Who { id: "nancy_buchanan", name: "Nancy", spanish: "Nancy", elsewhere: ["Нэнси", "ナンシー", "낸시", "南茜", "南希"], pictures: [0, 0], letter: Letter::Own("nb", 0x3912_5cae), named: &[
        0x0b99_bfbe, 0x14c7_d21a, 0x1ebc_3a8e, 0x2747_7719, 0x785f_9948, 0x7b6c_350c, 0x8ba1_d5a2, 0xa2c8_56f8, 0xbf10_0068, 0xd81d_3d56, 0xde2e_64e8, 0xf95b_1b41,
    ] },
    Who { id: "nate_bozer", name: "Nate", spanish: "Nate", elsewhere: ["Нейт", "ネイト", "네이트", "內森", "内特"], pictures: [0x51b3_dbf8_d213_d580, 0x9c9c_bf8b_024b_78e3], letter: Letter::Game("nb"), named: &[
        0x0033_6f6b, 0x06e8_2d6e, 0x17f3_fd1e, 0x18d4_f645, 0x18f8_7f90, 0x1a9f_ace5, 0x1eb8_7d97, 0x233a_244e, 0x23de_64e6, 0x2ad3_8f85, 0x2dac_358f, 0x318d_7fc5,
        0x3646_8775, 0x3912_5cae, 0x3ca7_7167, 0x44ba_3784, 0x51c4_beb3, 0x52a4_973b, 0x5c5b_841f, 0x5eb2_f3d9, 0x601c_6ca1, 0x6058_72cb, 0x677f_b77e, 0x7901_c2fd,
        0x7b91_8c2a, 0x7cbd_abe7, 0x7f01_9410, 0x833e_3d88, 0x8c24_98c5, 0x91a6_8178, 0x9261_a886, 0x98cb_0153, 0x9d96_1f19, 0xa417_9543, 0xa860_14ce, 0xa94d_1d98,
        0xae8b_9add, 0xb58c_c5b5, 0xbbb8_618d, 0xbbb8_f6a7, 0xbd7d_4595, 0xbf0c_df1a, 0xc60a_8655, 0xc929_da02, 0xd627_c93e, 0xde53_3b67, 0xdfc9_bc48, 0xe0be_fabb,
        0xe6f4_1ada, 0xe7a7_356d, 0xe85d_005e, 0xe8e9_ff89, 0xecf7_eacf, 0xed34_6215, 0xf02b_c1db, 0xf18f_0c87, 0xfaa6_6709, 0xfd51_34d1, 0xfecb_9e8e,
    ] },
    Who { id: "noah", name: "Noah", spanish: "Noah", elsewhere: ["Ноа", "ノア", "노아", "諾亞", "诺亚"], pictures: [0, 0], letter: Letter::Own("n", 0x9527_eb45), named: &[
        0x0083_812c, 0x1560_baa2, 0x2fb8_acef, 0x2fd4_8615, 0x4ea4_797e, 0x50b4_2c51, 0x5373_0e89, 0x5549_c442, 0x5b06_e251, 0x64cc_ae8e, 0x652a_f0c1, 0x7f29_bff1,
        0x82b7_2bd9, 0x977c_a875, 0x9adc_36f3, 0x9e95_63c9, 0xb541_a30b, 0xbc5c_089a, 0xc30c_5ed9, 0xccb5_19ad, 0xceb0_3c99, 0xd63c_6cff, 0xeba5_b4dc, 0xf16a_f672,
    ] },
    Who { id: "nolan_crockett", name: "Nolan Crockett", spanish: "Nolan Crockett", elsewhere: ["Nolan Crockett", "Nolan Crockett", "Nolan Crockett", "Nolan Crockett", "Nolan Crockett"], pictures: [0, 0], letter: Letter::Own("nc", 0), named: &[
        0x1513_23a8, 0x2b26_dfb6, 0xaafd_ecfd, 0xc1ff_ea4b,
    ] },
    Who { id: "omar_dawoud", name: "Omar", spanish: "Omar", elsewhere: ["Омар", "オマー", "오마르", "歐瑪", "奥马尔"], pictures: [0, 0], letter: Letter::Own("od", 0), named: &[
        0x0342_a700, 0x3cc1_8b90, 0x46e3_1dcb, 0x4da2_0e25, 0x5957_b97e, 0x5fc3_7a7a, 0x7659_7a70, 0x7c79_6ca5, 0x7e37_df31, 0x80ae_f514, 0xa860_14ce, 0xa927_1335,
        0xbec5_3d47, 0xccc6_dea1, 0xef23_9221,
    ] },
    Who { id: "out_of_towner", name: "Out Of Towner", spanish: "Out Of Towner", elsewhere: ["Out Of Towner", "Out Of Towner", "Out Of Towner", "Out Of Towner", "Out Of Towner"], pictures: [0, 0], letter: Letter::Own("ot", 0), named: &[
    ] },
    Who { id: "papa_audacity", name: "Papa Audacity", spanish: "Papa Audacity", elsewhere: ["Папа Аван-град", "パパ・オーダシティ", "파파 오다시티", "超勇老爹", "大胆爸爸"], pictures: [0x839a_85fe_1789_05b2, 0], letter: Letter::Game("pa"), named: &[
        0x0380_a21b, 0x06c5_4631, 0x0e41_1ccf, 0x23d5_aac3, 0x25ea_532a, 0x2b16_8176, 0x345d_f1e6, 0x34c5_5753, 0x359c_8eb5, 0x3939_112c, 0x3a59_a46e, 0x3f9d_055f,
        0x487a_03fe, 0x49e1_f05c, 0x4c70_ba19, 0x4e17_afb3, 0x4ef6_0307, 0x55f3_5a8c, 0x57c8_787e, 0x5931_1002, 0x6cb7_3d28, 0x704f_d66b, 0x71de_6529, 0x738c_a3d0,
        0x7b0b_41fa, 0x8382_7e94, 0x8bdf_0734, 0x8db0_b334, 0x9320_c2a3, 0x94bd_df73, 0x989f_5422, 0x98fc_906c, 0x9ccd_e8b4, 0x9f87_124c, 0xa311_4621, 0xa78f_7287,
        0xac1e_1843, 0xaee4_061f, 0xb744_129e, 0xbdec_1f60, 0xc26d_4b83, 0xc347_f840, 0xc791_3c79, 0xcc94_2e6d, 0xd852_a196, 0xde86_f7bc, 0xe557_9d90, 0xe68b_85b7,
        0xe9b9_61d0, 0xeab4_8702, 0xed37_9e3a, 0xedb9_5845, 0xee71_198c, 0xf965_e7c3, 0xfc6a_6e4b, 0xfd90_94a2,
    ] },
    Who { id: "parole_officer", name: "Parole Officer", spanish: "Agente de la condicional", elsewhere: ["Инспектор по УДО", "保護観察官", "가석방 담당자", "假釋官", "假释官"], pictures: [0xc1dc_dee5_d65e_9389, 0], letter: Letter::Own("po", 0), named: &[
        0x1008_1d1f, 0x24c2_d3f5, 0x6197_08bc, 0x6a7f_9da7, 0x811c_e82d, 0xa2da_1012, 0xd462_142f,
    ] },
    Who { id: "party_exassist", name: "Party Exassist", spanish: "Party Exassist", elsewhere: ["Party Exassist", "Party Exassist", "Party Exassist", "Party Exassist", "Party Exassist"], pictures: [0, 0], letter: Letter::Own("pe", 0), named: &[
    ] },
    Who { id: "percy", name: "Percy", spanish: "Percy", elsewhere: ["Перси", "パーシー", "퍼시", "波西", "珀西"], pictures: [0, 0], letter: Letter::Own("p", 0x2537_425a), named: &[
        0x211e_f650,
    ] },
    Who { id: "pilot_pete", name: "Pete", spanish: "Pete", elsewhere: ["Пит", "ピート", "피트", "彼特", "皮特"], pictures: [0x4395_6d19_fb2e_feb9, 0], letter: Letter::Game("p"), named: &[
        0x002b_ea8f, 0x0c3e_efc1, 0x1489_bd6c, 0x160e_2c1e, 0x1721_8f50, 0x174a_ce55, 0x1bb4_dd76, 0x1fa0_2aea, 0x221c_9b39, 0x2435_438e, 0x2537_425a, 0x2970_8cbc,
        0x2c65_966e, 0x3473_8a00, 0x4d6b_fac4, 0x54f6_6e2b, 0x5738_2aeb, 0x5de8_dca0, 0x6129_eac6, 0x62b1_4bbd, 0x73f5_4ba2, 0x7cd4_c35d, 0x7ec8_127a, 0x84c0_162a,
        0x85ba_a4fd, 0x8cb4_5d10, 0x8eea_48b9, 0x8f52_cf0f, 0x9608_2a54, 0xaf47_0be0, 0xbbd7_a039, 0xbf08_b126, 0xccc3_a586, 0xcd2c_84ae, 0xd266_bf7b, 0xd748_5260,
        0xd8b3_e91a, 0xd8de_28fd, 0xdb48_2afb, 0xe7c3_bce8, 0xe8e5_2f8d, 0xe9c4_66c3, 0xf6b2_51c7, 0xf91e_5ec4, 0xf950_9793, 0xfbd5_c6a3,
    ] },
    Who { id: "pete_galecki", name: "Pete", spanish: "Pete", elsewhere: ["Пит", "ピート", "피트", "彼特", "皮特"], pictures: [0, 0], letter: Letter::Own("pg", 0), named: &[
    ] },
    Who { id: "phil_cassidy", name: "Phil Cassidy", spanish: "Phil Cassidy", elsewhere: ["Phil Cassidy", "Phil Cassidy", "Phil Cassidy", "Phil Cassidy", "Phil Cassidy"], pictures: [0, 0], letter: Letter::Own("pc", 0), named: &[
    ] },
    Who { id: "phil_jr", name: "Phil Jr", spanish: "Phil Jr", elsewhere: ["Phil Jr", "Phil Jr", "Phil Jr", "Phil Jr", "Phil Jr"], pictures: [0, 0], letter: Letter::Own("pj", 0), named: &[
    ] },
    Who { id: "pisswasser_nein", name: "Pisswasser Nein", spanish: "Pisswasser Nein", elsewhere: ["Pisswasser Nein", "Pisswasser Nein", "Pisswasser Nein", "Pisswasser Nein", "Pisswasser Nein"], pictures: [0, 0], letter: Letter::Own("pn", 0), named: &[
    ] },
    Who { id: "pooch", name: "Pooch", spanish: "Pooch", elsewhere: ["Пёсель", "プーチ", "푸치", "阿狗", "普曲"], pictures: [0x99c8_20be_187c_a743, 0], letter: Letter::Own("p", 0x2537_425a), named: &[
        0x0a19_f121,
    ] },
    Who { id: "pool_shark", name: "Pool Shark", spanish: "As del billar", elsewhere: ["Акула бильярда", "ビリヤードの達人", "당구 고수", "撞球高手", "台球行家"], pictures: [0, 0], letter: Letter::Own("ps", 0), named: &[
        0x3a5a_b8c1,
    ] },
    Who { id: "president_russo", name: "President Russo", spanish: "Presidente Russo", elsewhere: ["Президент Руссо", "ルッソ大統領", "루소 대통령", "魯索總統", "鲁索总统"], pictures: [0, 0], letter: Letter::Own("pr", 0), named: &[
        0x152c_8461, 0x187e_14d2, 0x20c0_b906, 0x2e80_4e00, 0x335f_dda9, 0x3548_0206, 0x42b3_b8b2, 0x9b4b_d44d, 0xb7a6_a296, 0xbaf7_b33c, 0xcb70_383b, 0xe1dc_ddcb,
        0xe223_e396,
    ] },
    Who { id: "pricilla_pace", name: "Pricilla", spanish: "Pricilla", elsewhere: ["Присцилла", "プリシラ", "프리실라", "普莉希拉", "普莉希拉"], pictures: [0, 0], letter: Letter::Own("pp", 0), named: &[
        0x2a28_5262, 0x83bb_6743, 0x8b3e_956b, 0xa590_d170, 0xc766_d3c5, 0xf8d0_5a54,
    ] },
    Who { id: "raina_koleva", name: "Raina", spanish: "Raina", elsewhere: ["Райна", "レイナ", "레이나", "蕾娜", "雷娜"], pictures: [0xc26c_b441_803a_60e1, 0], letter: Letter::Own("rk", 0x0d26_c6c3), named: &[
        0x10d6_72c7, 0x1ad2_1c3d, 0x3e2a_65fb, 0x427d_5d2d, 0x4e28_951e, 0x6291_cce1, 0x76d1_7896, 0x8dbe_75ff, 0x919a_a199, 0x9d75_b42d, 0xbbb8_f6a7, 0xbd7d_4595,
        0xd357_2952, 0xf509_5255, 0xf78c_fa23, 0xf80a_6ecd,
    ] },
    Who { id: "randy_kozlov", name: "Randy", spanish: "Randy", elsewhere: ["Рэнди", "ランディ", "랜디", "蘭迪", "兰迪"], pictures: [0x870f_1a45_267e_a8b7, 0], letter: Letter::Game("rk"), named: &[
        0x031f_8238, 0x06f0_9203, 0x087a_b740, 0x0888_8620, 0x0d26_c6c3, 0x0d8e_30f4, 0x10e4_f0c9, 0x15f3_043f, 0x17a0_e182, 0x1902_51c8, 0x191f_6dd8, 0x1e1b_d359,
        0x1f55_fa1e, 0x1f7f_b903, 0x1fdf_9198, 0x206b_a900, 0x22ab_4d3d, 0x2534_58f6, 0x2610_5a75, 0x2b28_3510, 0x3032_ad29, 0x3436_169a, 0x350d_9a85, 0x354b_d599,
        0x35e5_2647, 0x374f_0763, 0x3799_9d11, 0x3a49_c625, 0x3a4b_0f42, 0x3c0b_1549, 0x3cea_123a, 0x3e3f_d1b4, 0x3f38_a415, 0x401c_1630, 0x4119_7e78, 0x4295_14ce,
        0x431e_d9df, 0x4973_029c, 0x4d84_ef95, 0x4fdb_eff7, 0x51df_07af, 0x52b4_b7ba, 0x54d7_c5d2, 0x576c_684f, 0x5c02_5a88, 0x5e17_4b05, 0x6377_10cb, 0x6584_d899,
        0x694b_640f, 0x6a1b_639c, 0x6bea_33af, 0x74a1_24ba, 0x751b_2413, 0x7550_0307, 0x757c_39fe, 0x75b5_4ec8, 0x7761_af83, 0x793d_1da7, 0x7be4_449a, 0x7d9c_2a97,
        0x7dc8_b666, 0x7f20_70ea, 0x8155_5779, 0x82d2_ba7a, 0x83f1_d5c1, 0x870c_bf56, 0x8afb_7ed8, 0x8e60_3c73, 0x9074_490f, 0x95ae_6ec4, 0x9a65_d04c, 0xa131_00d4,
        0xa299_c92d, 0xa5f4_0786, 0xa995_cd67, 0xaa36_9fcc, 0xabc7_b275, 0xb59d_7fb5, 0xba69_ccb0, 0xbcc3_8d91, 0xbf8f_d70c, 0xc036_0932, 0xc16b_c4bc, 0xc2db_210c,
        0xc378_c629, 0xce50_b514, 0xd5f1_7508, 0xd88a_eb77, 0xda78_a0ba, 0xde8b_ad43, 0xe00b_991d, 0xe1d2_d3c2, 0xe4be_fbcb, 0xe4d2_cba6, 0xe67a_a5a5, 0xe6c1_0623,
        0xe90a_6a88, 0xf04e_8134, 0xf1cd_8486, 0xf3f1_64eb, 0xf542_5582, 0xf61b_b49f, 0xf6a8_7a9a, 0xf729_4c44, 0xfb23_52a8, 0xfb74_609e, 0xfbe5_2e6b, 0xfe55_1513,
    ] },
    Who { id: "raymond", name: "Raymond", spanish: "Raymond", elsewhere: ["Реймонд", "レイモンド", "레이먼드", "雷蒙", "雷蒙德"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0x4357_6003, 0x6f4e_3aeb, 0x7341_9ab4, 0xcf3f_27ff,
    ] },
    Who { id: "rhonda", name: "Rhonda", spanish: "Rhonda", elsewhere: ["Ронда", "ロンダ", "론다", "朗達", "朗达"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0x125b_ce83, 0x1373_7686, 0x210e_389a, 0x2a43_b4c1, 0x5cfb_42f7, 0x69b1_2fd7, 0xbfe4_0175, 0xe4c9_a9ce, 0xee0e_3da8, 0xf567_4b09,
    ] },
    Who { id: "ricky_miller", name: "Ricky", spanish: "Ricky", elsewhere: ["Рики", "リッキー", "리키", "里奇", "里奇"], pictures: [0x278b_fe2b_39d5_fd95, 0], letter: Letter::Own("rm", 0), named: &[
        0x2344_10b4, 0x286a_f12b, 0x2e85_6f50, 0x3d90_e9ec, 0x658b_77ef, 0x6610_96ef, 0x995f_5a02, 0xceda_6afd,
    ] },
    Who { id: "ricky_billysgang", name: "Ricky", spanish: "Ricky", elsewhere: ["Рики", "リッキー", "리키", "里奇", "里奇"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0x3d90_e9ec, 0x587e_86c9, 0x6610_96ef, 0xc088_f46f, 0xceda_6afd,
    ] },
    Who { id: "rita", name: "Rita", spanish: "Rita", elsewhere: ["Рита", "リタ", "리타", "麗塔", "丽塔"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0x670e_ab67, 0x6e9d_ac8e, 0x7190_cded, 0xdc50_cbfb,
    ] },
    Who { id: "rob_car_salesman", name: "Rob", spanish: "Rob", elsewhere: ["Rob", "Rob", "Rob", "Rob", "Rob"], pictures: [0, 0], letter: Letter::Own("rs", 0), named: &[
    ] },
    Who { id: "rocky_chavez", name: "Rocky", spanish: "Rocky", elsewhere: ["Рокки", "ロッキー", "록키", "洛基", "洛基"], pictures: [0x0508_cf64_12ed_d016, 0], letter: Letter::Own("rc", 0), named: &[
        0x04cf_cd94, 0x1b15_39db, 0x3120_fd59, 0x6cc1_2b1a, 0x6cd6_e409, 0x7dab_526d, 0x7e02_7cfa, 0xad45_ab4c, 0xc4de_b79d, 0xc8a5_8017, 0xd050_ff95, 0xdcea_e2d0,
        0xe618_c18b,
    ] },
    Who { id: "roman_olson", name: "Roman Olson", spanish: "Roman Olson", elsewhere: ["Roman Olson", "Roman Olson", "Roman Olson", "Roman Olson", "Roman Olson"], pictures: [0, 0], letter: Letter::Own("ro", 0), named: &[
    ] },
    Who { id: "rosebud", name: "Rosebud", spanish: "Rosebud", elsewhere: ["Розочка", "ローズバッド", "로즈버드", "蘿絲巴德", "小玫"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0x0f8f_f28f, 0x1e5d_bc21, 0x29c4_2b64, 0x2fb8_acef, 0x2fec_f3e8, 0x3158_9626, 0x3443_eecc, 0x6720_e5b4, 0x6f40_65fe, 0x7e27_7121, 0x871d_70cf, 0x9058_3935,
        0x9e08_0aa7, 0xa9ba_9764, 0xaaeb_3ac5, 0xb653_14de, 0xbcaa_438a, 0xc57d_aabe, 0xd779_72e1, 0xd7f4_123f, 0xd83b_664b, 0xdfe5_7a17, 0xec02_52f3, 0xf0f1_7c21,
        0xfb68_d928,
    ] },
    Who { id: "rosella_gallo", name: "Rosella Gallo", spanish: "Rosella Gallo", elsewhere: ["Rosella Gallo", "Rosella Gallo", "Rosella Gallo", "Rosella Gallo", "Rosella Gallo"], pictures: [0, 0], letter: Letter::Own("rg", 0), named: &[
    ] },
    Who { id: "royce", name: "Royce", spanish: "Royce", elsewhere: ["Ройс", "ロイス", "로이스", "羅伊斯", "罗伊斯"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0x1205_d55a, 0x13c3_2d4d, 0x224e_9a8c, 0x291f_d7b7, 0x2f4d_4be6, 0x33be_ef07, 0x3a78_467d, 0x4422_bc61, 0x46f6_c1bd, 0x62dc_e135, 0x69b5_d74d, 0x70b0_0887,
        0x83bd_da49, 0xa686_0e7e, 0xbc2b_8f6f, 0xd958_8ec1, 0xdc66_b3b8,
    ] },
    Who { id: "roscoe", name: "Rudy", spanish: "Rudy", elsewhere: ["Руди", "ルディ", "루디", "魯迪", "鲁迪"], pictures: [0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0xa21d_107b,
    ] },
    Who { id: "runthagauntlet", name: "RunThaGauntlet", spanish: "RunThaGauntlet", elsewhere: ["RunThaGauntlet", "ラン・ザ・ガントレット", "런다건틀릿", "夾縫求生", "飞车侠"], pictures: [0xd4b5_d5c1_9bc4_46f0, 0], letter: Letter::Own("r", 0x8110_c5dc), named: &[
        0xe8f3_4cab,
    ] },
    Who { id: "sam_billysgang", name: "Sam", spanish: "Sam", elsewhere: ["Сэм", "サム", "샘", "小莎", "萨玛"], pictures: [0, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
        0x026c_bfdf, 0x0b20_42fb, 0x1ad5_9487, 0x429a_36e8, 0x6b9b_4582, 0xa4c6_da4f, 0xd12e_b97b,
    ] },
    Who { id: "sam_the_bookie", name: "Sam the Bookie", spanish: "Sam, el corredor de apuestas", elsewhere: ["Букмекер Сэм", "サム・ザ・ブッキー", "샘 더 부키", "莊家山姆", "做账人山姆"], pictures: [0, 0], letter: Letter::Own("sb", 0x1d42_6e55), named: &[
        0xcf17_b687,
    ] },
    Who { id: "sandy", name: "Sandy", spanish: "Sandy", elsewhere: ["Сэнди", "サンディ", "샌디", "山迪", "桑迪"], pictures: [0, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
        0xf60f_7f72,
    ] },
    Who { id: "diego_lamora", name: "Santiago", spanish: "Santiago", elsewhere: ["Сантьяго", "サンティアゴ", "산티아고", "聖迪亞哥", "圣地亚哥"], pictures: [0xd3e4_1dd5_51e7_bfad, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
        0x0750_da0e, 0x4896_69f4, 0x4aff_9f9b, 0x88eb_24d3, 0xb62f_6f79,
    ] },
    Who { id: "santiago_lamora", name: "Santiago", spanish: "Santiago", elsewhere: ["Сантьяго", "サンティアゴ", "산티아고", "聖迪亞哥", "圣地亚哥"], pictures: [0xd3e4_1dd5_51e7_bfad, 0], letter: Letter::Own("sl", 0), named: &[
        0x0750_da0e, 0x4896_69f4, 0x4aff_9f9b, 0x88eb_24d3, 0xb62f_6f79,
    ] },
    Who { id: "santino", name: "Santino", spanish: "Santino", elsewhere: ["Сантино", "サンティーノ", "산티노", "桑提諾", "桑迪诺"], pictures: [0x6a59_47f1_f51d_2737, 0], letter: Letter::Game("s"), named: &[
        0x1442_e0ee, 0x1491_1c41, 0x215e_df8d, 0x2638_d09a, 0x3aa4_0a09, 0x5166_fb17, 0x590a_881e, 0x595e_90ef, 0x6f41_5d71, 0x7524_8811, 0xab3d_621f,
    ] },
    Who { id: "savon", name: "Savon", spanish: "Savon", elsewhere: ["Савон", "サボン", "세이본", "薩文", "萨冯"], pictures: [0, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
        0xa134_4869,
    ] },
    Who { id: "scarlet_sun", name: "Scarlet Sun", spanish: "Sol Escarlata", elsewhere: ["Скарлет Сан", "スカーレット・サン", "스칼렛 선", "緋紅太陽", "绯红太阳"], pictures: [0xe29f_e0c5_ddee_185a, 0], letter: Letter::Game("s_c"), named: &[
        0x228a_3b7f,
    ] },
    Who { id: "shane", name: "Shane", spanish: "Shane", elsewhere: ["Shane", "Shane", "Shane", "Shane", "Shane"], pictures: [0, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
    ] },
    Who { id: "shanese", name: "Shanese", spanish: "Shanese", elsewhere: ["Шанис", "シャニース", "샤니스", "珊妮絲", "姗妮丝"], pictures: [0xfec0_fead_1223_c282, 0], letter: Letter::Game("sd"), named: &[
        0xa695_0a60, 0xa77d_cb5f, 0xfb3b_859c,
    ] },
    Who { id: "shirley_baker", name: "Shirley", spanish: "Shirley", elsewhere: ["Ширли", "シャーリー", "셜리", "雪莉", "雪莉"], pictures: [0xf551_c369_6789_2f89, 0], letter: Letter::Game("sb"), named: &[
        0x02e8_7471, 0x07e7_4843, 0x0a93_29e2, 0x0eb9_c7e8, 0x13c8_001e, 0x1d42_6e55, 0x212e_8547, 0x2bf7_afe3, 0x3425_aad4, 0x3727_3b12, 0x3868_5f3a, 0x3cf8_339f,
        0x43f6_f729, 0x4d50_503b, 0x53e3_59c2, 0x54d8_9c5b, 0x7a0e_c52d, 0x8c95_8d63, 0x906b_8d31, 0x938d_c279, 0x97b9_29b5, 0x9d0c_4865, 0xa0d5_a71a, 0xa3fd_e802,
        0xb27e_723c, 0xbb71_4338, 0xd9f3_bf2c, 0xdd52_e98c, 0xf30f_4c3b,
    ] },
    Who { id: "skinny", name: "Skinny", spanish: "Skinny", elsewhere: ["Skinny", "Skinny", "Skinny", "Skinny", "Skinny"], pictures: [0, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
    ] },
    Who { id: "sparky", name: "Sparky", spanish: "Sparky", elsewhere: ["Свечка", "スパーキー", "스파키", "史帕奇", "小火花"], pictures: [0x1eff_1a13_033a_39be, 0], letter: Letter::Game("s_p"), named: &[
        0x18d0_0c37, 0x1ea1_6d5d, 0x29f0_dbcf, 0x4ab6_71ac, 0x55e3_41d8, 0x572b_b89e, 0x6d51_8877, 0x6efd_82ae, 0x849a_bd36, 0x9a4f_6a08, 0xb284_2caa, 0xc554_118c,
    ] },
    Who { id: "statewide_attorney", name: "Statewide Attorney", spanish: "Statewide Attorney", elsewhere: ["Statewide Attorney", "Statewide Attorney", "Statewide Attorney", "Statewide Attorney", "Statewide Attorney"], pictures: [0, 0], letter: Letter::Own("sa", 0), named: &[
    ] },
    Who { id: "stefanie", name: "Stefanie", spanish: "Stefanie", elsewhere: ["Стефани", "ステファニー", "스테파니", "史蒂芬妮", "斯蒂芬妮"], pictures: [0xec24_bcfc_c1df_9917, 0], letter: Letter::Own("s", 0x215e_df8d), named: &[
        0x0593_7ffe, 0x525a_4345, 0x5885_5eb4, 0xd9f2_0ffb,
    ] },
    Who { id: "swamp_witch", name: "Swamp Witch", spanish: "Bruja del pantano", elsewhere: ["Болотная ведьма", "沼地の魔女", "늪지 마녀", "沼澤女巫", "沼泽女巫"], pictures: [0, 0], letter: Letter::Own("sw", 0), named: &[
        0xfe16_2ceb,
    ] },
    Who { id: "sweat_juicy", name: "Sweat Juicy", spanish: "Sweat Juicy", elsewhere: ["Потогон", "スウェット・ジューシー", "스웨트 쥬시", "汗汁", "汗淋漓"], pictures: [0, 0], letter: Letter::Own("sj", 0), named: &[
        0x006d_b7f2, 0x0ba1_0ea7, 0x13aa_5b35, 0x1a16_54d9, 0x1fc0_6029, 0x2764_9c01, 0x27cd_6360, 0x2dcd_e66e, 0x2dd8_d56e, 0x2f49_6959, 0x470f_98f5, 0x5806_6c80,
        0x5ec0_3cd5, 0x635a_518a, 0x64e7_8642, 0x680c_1e6c, 0x710e_b309, 0x8380_4383, 0x9f64_75dd, 0xa136_39d3, 0xb261_c4a5, 0xc0e6_69b2, 0xd053_3038, 0xd6d8_8d92,
        0xee8f_6898, 0xeee7_5610,
    ] },
    Who { id: "tal_bu", name: "Tal Bu", spanish: "Tal Bu", elsewhere: ["Tal Bu", "Tal Bu", "Tal Bu", "Tal Bu", "Tal Bu"], pictures: [0, 0], letter: Letter::Own("tb", 0), named: &[
    ] },
    Who { id: "tal_dj_bd", name: "Tal DJ Bd", spanish: "Tal DJ Bd", elsewhere: ["Tal DJ Bd", "Tal DJ Bd", "Tal DJ Bd", "Tal DJ Bd", "Tal DJ Bd"], pictures: [0, 0], letter: Letter::Own("tb", 0), named: &[
    ] },
    Who { id: "tal_dj_sj", name: "Tal DJ Sj", spanish: "Tal DJ Sj", elsewhere: ["Tal DJ Sj", "Tal DJ Sj", "Tal DJ Sj", "Tal DJ Sj", "Tal DJ Sj"], pictures: [0, 0], letter: Letter::Own("ts", 0), named: &[
    ] },
    Who { id: "tal_kb", name: "Tal Kb", spanish: "Tal Kb", elsewhere: ["Tal Kb", "Tal Kb", "Tal Kb", "Tal Kb", "Tal Kb"], pictures: [0, 0], letter: Letter::Own("tk", 0), named: &[
    ] },
    Who { id: "tal_sk", name: "Tal Sk", spanish: "Tal Sk", elsewhere: ["Tal Sk", "Tal Sk", "Tal Sk", "Tal Sk", "Tal Sk"], pictures: [0, 0], letter: Letter::Own("ts", 0), named: &[
    ] },
    Who { id: "tal_sr", name: "Tal Sr", spanish: "Tal Sr", elsewhere: ["Tal Sr", "Tal Sr", "Tal Sr", "Tal Sr", "Tal Sr"], pictures: [0, 0], letter: Letter::Own("ts", 0), named: &[
    ] },
    Who { id: "terro", name: "Terro", spanish: "Terro", elsewhere: ["Терро", "テッロ", "테로", "泰羅", "恐太罗"], pictures: [0, 0], letter: Letter::Own("t", 0), named: &[
        0x7322_f3a2, 0xd3b1_423a,
    ] },
    Who { id: "the_destroyer", name: "The Destroyer", spanish: "The Destroyer", elsewhere: ["The Destroyer", "The Destroyer", "The Destroyer", "The Destroyer", "The Destroyer"], pictures: [0, 0], letter: Letter::Own("td", 0), named: &[
    ] },
    Who { id: "the_hitman", name: "The Hitman", spanish: "The Hitman", elsewhere: ["The Hitman", "The Hitman", "The Hitman", "The Hitman", "The Hitman"], pictures: [0, 0], letter: Letter::Own("th", 0), named: &[
    ] },
    Who { id: "the_president", name: "The President", spanish: "The President", elsewhere: ["The President", "The President", "The President", "The President", "The President"], pictures: [0, 0], letter: Letter::Own("tp", 0), named: &[
    ] },
    Who { id: "theimmigrator", name: "Theimmigrator", spanish: "Theimmigrator", elsewhere: ["Theimmigrator", "Theimmigrator", "Theimmigrator", "Theimmigrator", "Theimmigrator"], pictures: [0, 0], letter: Letter::Own("t", 0), named: &[
    ] },
    Who { id: "theo", name: "Theo", spanish: "Theo", elsewhere: ["Тео", "テオ", "시오", "西奧", "西奥"], pictures: [0, 0], letter: Letter::Own("t", 0), named: &[
        0xed69_ce68,
    ] },
    Who { id: "thiago", name: "Thiago", spanish: "Thiago", elsewhere: ["Тьяго", "ティアゴ", "티아고", "席亞哥", "蒂亚戈"], pictures: [0, 0], letter: Letter::Own("t", 0), named: &[
        0x5746_0782,
    ] },
    Who { id: "todd_bancroft", name: "Todd Bancroft", spanish: "Todd Bancroft", elsewhere: ["Тодд Банкрофт", "トッド・バンクロフト", "토드 밴크로프트", "托德．班克羅夫特", "托德·班克罗夫特"], pictures: [0, 0], letter: Letter::Own("tb", 0), named: &[
        0x1980_eb21, 0x75d5_7a03, 0xa535_b051, 0xcf12_a36a, 0xdaa9_7790,
    ] },
    Who { id: "tub_drummer", name: "Tub Drummer", spanish: "Tub Drummer", elsewhere: ["Tub Drummer", "Tub Drummer", "Tub Drummer", "Tub Drummer", "Tub Drummer"], pictures: [0, 0], letter: Letter::Own("td", 0), named: &[
    ] },
    Who { id: "tyler", name: "Tyler", spanish: "Tyler", elsewhere: ["Тайлер", "タイラー", "타일러", "泰勒", "泰勒"], pictures: [0, 0], letter: Letter::Own("t", 0), named: &[
        0x1fd0_bdea, 0x2891_2f3c, 0x3308_9455, 0x3b01_f8c4, 0x4bbe_7a5f, 0x527b_9351, 0x52f7_7997, 0x69b7_5500, 0x6ac0_6647, 0x6e1e_a23b, 0x6e9a_7711, 0x790f_e1f8,
        0x83b7_d80e, 0x8d54_58c0, 0xa08b_f54a, 0xa283_5c1c, 0xe36c_887f, 0xf531_3164, 0xf76d_1d8b, 0xfdd4_cf53,
    ] },
    Who { id: "tyrone_havenall", name: "Tyrone", spanish: "Tyrone", elsewhere: ["Тайрон", "タイローン", "타이론", "泰朗", "泰龙"], pictures: [0, 0], letter: Letter::Own("th", 0), named: &[
    ] },
    Who { id: "tyrone_russo", name: "Tyrone", spanish: "Tyrone", elsewhere: ["Тайрон", "タイローン", "타이론", "泰朗", "泰龙"], pictures: [0x9c05_25b9_1669_3bea, 0], letter: Letter::Game("tr"), named: &[
        0x034f_2ead, 0x0412_b74a, 0x04cf_cd94, 0x0a1f_8c3a, 0x0cae_3f18, 0x11ef_85d4, 0x157e_165a, 0x17f0_1b29, 0x1965_e5d1, 0x1ebe_e5ea, 0x1f0f_e576, 0x26aa_a504,
        0x2879_2a5e, 0x2bbb_d4d1, 0x2c09_f7b5, 0x3120_fd59, 0x357b_52db, 0x3603_cf48, 0x38e6_cc98, 0x3a2b_5bcc, 0x3cb3_7199, 0x3e60_6778, 0x40e0_4e29, 0x43be_a876,
        0x446f_313d, 0x47ea_2de5, 0x4c40_deda, 0x4edf_5abe, 0x4f23_5ee9, 0x5740_18be, 0x5b8a_b536, 0x634d_f5d9, 0x65d5_6147, 0x6679_2907, 0x68d2_0557, 0x694c_92dd,
        0x6a02_fc0e, 0x6c1e_ddaa, 0x6c9d_e953, 0x71ce_2f14, 0x740b_03b6, 0x7cfe_dad9, 0x7e99_67f9, 0x8038_d457, 0x80cf_3a8e, 0x81ab_bfc7, 0x85ab_7d0c, 0x8865_cbd1,
        0x8abc_d36d, 0x9252_f43c, 0x930a_89c5, 0x949d_800a, 0x9843_ea86, 0x9a5a_36be, 0x9aa9_f92d, 0x9eb0_c6e9, 0x9ec7_bc35, 0xa260_3a9c, 0xae39_9a66, 0xaf59_d53c,
        0xc0da_9b9d, 0xd028_0faa, 0xd4b6_58d9, 0xd4da_5927, 0xd60a_a65f, 0xe266_39c1, 0xe5c8_c348, 0xe8ae_9c3e, 0xeba4_bc74, 0xec67_93ee, 0xf387_29bf, 0xf81b_5e97,
        0xfa6e_9451, 0xfbc6_8663,
    ] },
    Who { id: "vanessa", name: "Vanessa", spanish: "Vanessa", elsewhere: ["Ванесса", "ヴァネッサ", "바네사", "Vanessa", "Vanessa"], pictures: [0, 0], letter: Letter::Own("v", 0), named: &[
        0x0bfd_4c71, 0x0fee_fa6c, 0x25dd_a35e, 0x2a48_ea2b, 0x38ca_5762, 0x8a63_092c, 0x928e_34da, 0x9b15_bc7a, 0xb404_52e6, 0xb659_1f17, 0xe0be_a0fa, 0xf15a_972c,
        0xff9d_33b1,
    ] },
    Who { id: "vinny_capsik", name: "Vinny", spanish: "Vinny", elsewhere: ["Винни", "ヴィニー", "비니", "文尼", "文尼"], pictures: [0xaae0_f496_7225_2fdd, 0], letter: Letter::Own("vc", 0), named: &[
        0x0c28_85ed, 0x1335_61e9, 0x1918_6c9d, 0x1eeb_3c42, 0x21d4_d8a8, 0x27da_acd5, 0x3aea_9b15, 0x403f_4b5e, 0x4b89_a18d, 0x4c18_cade, 0x561b_1517, 0x56bb_42eb,
        0x6373_cbac, 0x6a3c_7373, 0x9129_dbec, 0xa779_ebed, 0xbebe_db2f, 0xc0f0_7b5e, 0xc680_5846, 0xdd9a_ca29, 0xe777_8ff5, 0xe95a_5b38, 0xfbfa_459f, 0xff93_37a3,
    ] },
    Who { id: "viper", name: "Viper", spanish: "Viper", elsewhere: ["Гадюка", "ヴァイパー", "바이퍼", "蔚蝮", "毒蛇"], pictures: [0, 0], letter: Letter::Own("v", 0), named: &[
        0x1231_2d12, 0x1807_fd2c, 0xa31a_662e, 0xb5f0_ac78, 0xd3b1_423a,
    ] },
    Who { id: "vypertec", name: "Vypertec", spanish: "Vypertec", elsewhere: ["Vypertec", "Vypertec", "Vypertec", "Vypertec", "Vypertec"], pictures: [0, 0], letter: Letter::Own("v", 0), named: &[
    ] },
    Who { id: "wade_howard", name: "Wade", spanish: "Wade", elsewhere: ["Уэйд", "ウェイド", "웨이드", "偉德", "韦德"], pictures: [0x2d4d_d4a2_2983_6b61, 0], letter: Letter::Own("wh", 0), named: &[
        0x201a_e0bd, 0x22a1_8a7a, 0x9cdc_fae3,
    ] },
    Who { id: "watchdealer", name: "Watchdealer", spanish: "Watchdealer", elsewhere: ["Watchdealer", "Watchdealer", "Watchdealer", "Watchdealer", "Watchdealer"], pictures: [0, 0], letter: Letter::Own("w", 0x1786_3f9e), named: &[
    ] },
    Who { id: "wax", name: "Wax", spanish: "Wax", elsewhere: ["Вакс", "ワックス", "왁스", "韋克斯", "韦克斯"], pictures: [0x19b0_0f9d_67d8_4b59, 0], letter: Letter::Own("w", 0x1786_3f9e), named: &[
        0x6507_2a02, 0xf3ba_0b22,
    ] },
    Who { id: "wesley_simmons", name: "Wesley Simmons", spanish: "Wesley Simmons", elsewhere: ["Уэсли Симмонс", "ウェスリー・シモンズ", "웨즐리 시몬스", "衛斯理．西蒙", "韦斯利·西蒙斯"], pictures: [0, 0], letter: Letter::Own("ws", 0), named: &[
        0x03ff_2006, 0x1ab6_35a8, 0x60ba_f66a,
    ] },
    Who { id: "wyman", name: "Wyman", spanish: "Wyman", elsewhere: ["Уайман", "ワイマン", "와이먼", "威曼", "怀曼"], pictures: [0x91ec_1e01_a708_6cdd, 0xad16_6a8f_66fc_77c6], letter: Letter::Game("w"), named: &[
        0x011e_0641, 0x025e_6fcf, 0x041c_8c42, 0x077f_8c07, 0x07e5_fb46, 0x0992_c6a9, 0x0c28_e85e, 0x0d1b_6e7e, 0x0e87_7b20, 0x0f31_7569, 0x0f59_b7a3, 0x11c3_900e,
        0x12cc_31ed, 0x1453_9383, 0x1786_3f9e, 0x1cf5_6071, 0x1e88_c859, 0x1f47_429b, 0x2046_4928, 0x226d_cbbe, 0x230b_f398, 0x2c5f_483d, 0x2db9_33ac, 0x37ac_68aa,
        0x38a8_95d6, 0x3eae_173c, 0x43d3_7b01, 0x4a8b_6011, 0x4ade_afce, 0x4d8e_cfc5, 0x4fa4_77ab, 0x503d_eed3, 0x51c1_d508, 0x523f_392d, 0x52a7_b095, 0x534e_d1e4,
        0x5986_963b, 0x5a4d_d250, 0x5b1a_a9d5, 0x5bf7_76cd, 0x5c70_2b61, 0x5e19_dbb6, 0x600f_ea54, 0x6637_7a53, 0x67cb_8090, 0x688f_9aa9, 0x6a2a_60a8, 0x6ddf_ca7b,
        0x6fde_5368, 0x720c_ae77, 0x7654_42df, 0x7eca_6974, 0x7f10_0ca9, 0x810c_8620, 0x823a_6abe, 0x8337_1640, 0x95dc_b724, 0x9907_2a9e, 0x9a9c_2349, 0x9f4d_6b5a,
        0xa5c8_052c, 0xaaae_8998, 0xb062_f069, 0xb63d_b2c2, 0xb6a0_a31e, 0xba33_c540, 0xbf3d_7c2d, 0xbfd4_164d, 0xc039_ad29, 0xc22f_f35b, 0xc286_36b4, 0xc3d4_d93f,
        0xc7c2_d1ca, 0xcb9f_3179, 0xcbfc_f854, 0xcd89_3227, 0xcdfc_6ec0, 0xd12f_41fe, 0xd31d_75c1, 0xd4c1_03da, 0xd661_e6ba, 0xd7cf_1098, 0xd868_eab4, 0xe4cd_954b,
        0xe861_54c8, 0xe8ad_5bba, 0xeba4_f8e1, 0xf637_6f91, 0xf7ac_85c4, 0xfac4_87e4, 0xfacd_2bd5, 0xfc0a_8328,
    ] },
    Who { id: "y_valet_svr", name: "Y Valet Svr", spanish: "Y Valet Svr", elsewhere: ["Y Valet Svr", "Y Valet Svr", "Y Valet Svr", "Y Valet Svr", "Y Valet Svr"], pictures: [0, 0], letter: Letter::Own("ys", 0), named: &[
    ] },
    Who { id: "yago_jimenez", name: "Yago", spanish: "Yago", elsewhere: ["Яго", "ヤーゴ", "야고", "雅高", "亚戈"], pictures: [0xd182_b8f6_821f_be9b, 0], letter: Letter::Game("yj"), named: &[
        0x0589_2165, 0x067e_3a49, 0x081a_d33c, 0x0a62_6622, 0x0af7_9cd4, 0x12b5_b8d1, 0x2004_ae30, 0x2989_5487, 0x2a6d_2c8a, 0x2ebc_b999, 0x2fff_804e, 0x300c_8269,
        0x31e9_d2b1, 0x34d9_b0bf, 0x3da3_b82c, 0x476f_0fe8, 0x547c_8326, 0x5e1a_2656, 0x6274_7d02, 0x664f_2db9, 0x6cde_11e5, 0x73c1_eac1, 0x79d7_011e, 0x7b40_318f,
        0x7f8b_fb19, 0x9528_5c2e, 0x9895_685a, 0x9bd9_1845, 0xa068_6ed1, 0xa207_64cb, 0xae49_4c1a, 0xc207_9e83, 0xc3ab_3f76, 0xd8ad_aa37, 0xdf5e_3414, 0xe0c2_bf2b,
        0xe31e_0baf, 0xeb7b_ec50, 0xed93_e34d, 0xf4f6_b404, 0xf920_d898, 0xfa1e_1139,
    ] },
    Who { id: "yasmani_cabrera", name: "Yasmani Cabrera", spanish: "Yasmani Cabrera", elsewhere: ["Ясмани Кабрера", "ヤスマニ・カブレラ", "야스마니 카브레라", "亞斯馬尼．卡布雷拉", "亚斯马尼·卡布雷拉"], pictures: [0x81c8_5242_7d94_6e6c, 0], letter: Letter::Game("yc"), named: &[
        0xd24f_4898,
    ] },
    Who { id: "yolanda", name: "Yolanda", spanish: "Yolanda", elsewhere: ["Иоланда", "ヨランダ", "욜란다", "約蘭達", "约兰达"], pictures: [0x4603_9a97_4a4d_3ec1, 0], letter: Letter::Game("y_o"), named: &[
        0x8320_f5e1, 0x8589_70b5, 0xe6ec_fdde,
    ] },
    Who { id: "yvonne", name: "Yvonne", spanish: "Yvonne", elsewhere: ["Ивонн", "イヴォンヌ", "이본", "伊馮", "伊冯"], pictures: [0x4ea0_5805_74d3_9c00, 0], letter: Letter::Own("y", 0), named: &[
        0x39a9_92e4, 0x489d_9df5, 0x492f_178d, 0x522f_f13f, 0x6188_946a, 0x83d1_075f, 0x8776_fd96, 0xb227_5833, 0xc30c_5ed9, 0xe723_3cf9, 0xeb37_6b84,
    ] },
    Who { id: "zach", name: "Zach", spanish: "Zach", elsewhere: ["Зак", "ザック", "잭", "札克", "扎克"], pictures: [0x4a8e_76c1_7338_cf83, 0], letter: Letter::Game("zf"), named: &[
        0x1c60_125f, 0x2b03_4a0c, 0x3401_6006, 0x3765_c86a, 0x5333_59c7, 0x595a_58ea, 0x978d_429f, 0xa94a_1766, 0xe9fb_f35c, 0xf86f_9716, 0xfc16_6007,
    ] },
    Who { id: "zaria_luckett", name: "Zaria", spanish: "Zaria", elsewhere: ["Зария", "ザリア", "자리아", "扎蕾亞", "扎莉亚"], pictures: [0, 0], letter: Letter::Own("zl", 0), named: &[
        0x0c33_476e, 0x39cc_766d, 0x6d5e_5e82, 0x71a8_3de1, 0x7d8b_5cb5, 0x872d_75e0,
    ] },
    Who { id: "zeek", name: "Zeek", spanish: "Zeek", elsewhere: ["Зик", "ジーク", "지크", "齊克", "吉克"], pictures: [0, 0], letter: Letter::Own("z", 0), named: &[
        0xbe6a_35e0,
    ] },
];
