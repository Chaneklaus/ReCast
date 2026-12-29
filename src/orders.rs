//! Trial 10: "Reset Hair", "Reset Make-up" and "Reset Outfit" on the Options tab of the mod's own menu
//! (`menu/recast.luau`), each for one lead: the one in Lucia's place or the one in Jason's,
//! as the menu asks. The menu counts each press in its own storage, the file the mod already reads
//! for the choices (`menu::file`, `scripts/.data/recast.json`), one count for each lead and
//! each reset (`"reset_lucia_hair":2`, `"reset_jason_outfit":1`). The mod reads them with its
//! settings, every second, and does each press once (`Orders::take`). What a reset does is in
//! `wears::Lead::reset`.

use crate::settings::LEADS;

/// The resets: hair, make-up, outfit.
pub const KINDS: usize = 3;
pub const HAIR: usize = 0;
pub const MAKEUP: usize = 1;
pub const OUTFIT: usize = 2;

/// The menu's names for them, by lead (Lucia, Jason) and reset.
const KEYS: [[&str; KINDS]; LEADS] = [
    ["reset_lucia_hair", "reset_lucia_makeup", "reset_lucia_outfit"],
    ["reset_jason_hair", "reset_jason_makeup", "reset_jason_outfit"],
];

/// How many times each reset has been pressed for each lead, as the file has it.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Counts(pub [[u64; KINDS]; LEADS]);

/// What is to be done now, for one lead.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Asked {
    pub hair: bool,
    pub makeup: bool,
    pub outfit: bool,
}

impl Asked {
    pub fn any(self) -> bool {
        self.hair || self.makeup || self.outfit
    }

    /// For the log: "hair", "make-up and outfit", ...
    pub fn words(self) -> String {
        let all: Vec<&str> = [(self.hair, "hair"), (self.makeup, "make-up"), (self.outfit, "outfit")].iter().filter(|w| w.0).map(|w| w.1).collect();
        match all.len() {
            0 => "nothing".to_string(),
            1 => all[0].to_string(),
            n => format!("{} and {}", all[..n - 1].join(", "), all[n - 1]),
        }
    }
}

/// What a read of the file gave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Read {
    Whole(Counts),
    /// No file (yet): nothing pressed, unless a whole one was read before (then it is being put in
    /// place, and the next read has it).
    Missing,
    /// Not a whole object (being written): left for the next read.
    Broken,
}

/// The counts seen last. The first read only says where they stand: what was pressed in an earlier
/// run of the game is not done again.
pub struct Orders {
    seen: Option<Counts>,
}

impl Orders {
    pub const fn new() -> Orders {
        Orders { seen: None }
    }

    /// What was pressed since the last read, by lead.
    pub fn take(&mut self, read: Read) -> [Asked; LEADS] {
        let none = [Asked::default(); LEADS];
        let now = match read {
            Read::Whole(c) => c,
            Read::Missing if self.seen.is_none() => Counts::default(),
            _ => return none,
        };
        let Some(before) = self.seen.replace(now) else { return none };
        let mut out = none;
        for (lead, asked) in out.iter_mut().enumerate() {
            let changed = |kind: usize| now.0[lead][kind] != before.0[lead][kind];
            *asked = Asked { hair: changed(HAIR), makeup: changed(MAKEUP), outfit: changed(OUTFIT) };
        }
        out
    }
}

/// The counts in the menu's file.
pub fn read() -> Read {
    #[cfg(any(not(windows), test))]
    if crate::pengvin::host().is_some() {
        return Read::Whole(crate::pengvin_menu::resets());
    }
    let Some(file) = crate::menu::file() else { return Read::Missing };
    match std::fs::read_to_string(file) {
        Ok(text) => parse(&text).map_or(Read::Broken, Read::Whole),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Read::Missing,
        Err(_) => Read::Broken,
    }
}

/// `None`: not a whole object.
fn parse(text: &str) -> Option<Counts> {
    let text = text.trim();
    if !text.starts_with('{') || !text.ends_with('}') {
        return None;
    }
    let number = |key| crate::menu::value(text, key).and_then(|v| v.parse::<f64>().ok()).filter(|n| *n >= 0.0 && *n < 1e15).map_or(0, |n| n as u64);
    let mut c = Counts::default();
    for (lead, keys) in KEYS.iter().enumerate() {
        for (kind, key) in keys.iter().enumerate() {
            c.0[lead][kind] = number(key);
        }
    }
    Some(c)
}

/// Trial 11: the switches on the Options tab of the mod's own menu, for the settings `names`,
/// `map_letter`, `fitness` and `anim_own` of protagonist-swap.ini, and (1.1.0) "Uninstall", for `mod`. They are in the file of the resets: what
/// each was turned to (`"sw_names":false`) and, written after it, how many times it was turned
/// (`"sw_names_n":3`). How the settings are is told to the menu in the mod's page of memory
/// (`tile::switches`), so the menu also shows what was written in the ini by hand.
pub mod switches {
    use super::page::Switch;

    pub const ALL: [(Switch, &str); 5] = [(Switch::Names, "names"), (Switch::MapLetter, "map_letter"), (Switch::Fitness, "fitness"), (Switch::AnimOwn, "anim_own"), (Switch::Mod, "mod")];

    /// How many times each was turned, and to what (`None`: never, or not told).
    pub type Turned = [(u64, Option<bool>); ALL.len()];

    /// What a read of the file gave: as `super::Read`.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Read {
        Whole(Turned),
        Missing,
        Broken,
    }

    /// The counts seen last. As with the resets, the first read only says where they stand: from one run
    /// of the game to the next it is the ini that keeps the settings.
    pub struct Orders {
        seen: Option<[u64; ALL.len()]>,
    }

    impl Orders {
        pub const fn new() -> Orders {
            Orders { seen: None }
        }

        /// The switches turned since the last read, and to what.
        pub fn take(&mut self, read: Read) -> Vec<(Switch, bool)> {
            let now = match read {
                Read::Whole(t) => t,
                Read::Missing if self.seen.is_none() => Turned::default(),
                _ => return Vec::new(),
            };
            let Some(before) = self.seen.replace(now.map(|t| t.0)) else { return Vec::new() };
            (0..ALL.len()).filter(|&i| now[i].0 != before[i]).filter_map(|i| Some((ALL[i].0, now[i].1?))).collect()
        }
    }

    pub fn read() -> Read {
        #[cfg(any(not(windows), test))]
        if crate::pengvin::host().is_some() {
            return Read::Whole(crate::pengvin_menu::turned());
        }
        let Some(file) = crate::menu::file() else { return Read::Missing };
        match std::fs::read_to_string(file) {
            Ok(text) => parse(&text).map_or(Read::Broken, Read::Whole),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Read::Missing,
            Err(_) => Read::Broken,
        }
    }

    /// `None`: not a whole object.
    fn parse(text: &str) -> Option<Turned> {
        let text = text.trim();
        if !text.starts_with('{') || !text.ends_with('}') {
            return None;
        }
        Some(ALL.map(|(_, name)| {
            let n = crate::menu::value(text, &format!("sw_{name}_n")).and_then(|v| v.parse::<f64>().ok()).filter(|n| *n >= 0.0 && *n < 1e15).map_or(0, |n| n as u64);
            (n, crate::menu::value(text, &format!("sw_{name}")).and_then(|v| v.parse().ok()))
        }))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn whole(text: &str) -> Read {
            Read::Whole(parse(text).unwrap())
        }

        /// The switches beside the choices and the resets; each name is told apart.
        #[test]
        fn what_the_menu_writes() {
            let text = r#"{"partner":"kat","reset_lucia_hair":3,"seq":17,"sw_map_letter":false,"sw_map_letter_n":2,"sw_names":true,"sw_names_n":1.0}"#;
            assert_eq!(parse(text), Some([(1, Some(true)), (2, Some(false)), (0, None), (0, None), (0, None)]));
            assert_eq!(parse(r#"{"partner":"kat","seq":1}"#), Some(Turned::default()));
            assert_eq!(parse(r#"{"sw_names":true,"#), None);
            assert_eq!(parse(r#"{"sw_mod":false,"sw_mod_n":1}"#).unwrap()[4], (1, Some(false)));
            // The menu has them by the same names, and nothing of Mandy's ReLove's page.
            assert!(!include_str!("../menu/recast.luau").contains("mandys_relove"));
            let script = include_str!("../menu/recast.luau");
            for (_, name) in ALL {
                assert!(script.contains(&format!("key = \"{name}\"")), "{name}");
            }
            assert!(script.contains("\"sw_\" .. ") && script.contains(".. \"_n\""));
        }

        #[test]
        fn each_turn_once() {
            let mut o = Orders::new();
            // An earlier run's are not done again: the ini has kept them, or was changed by hand since.
            assert!(o.take(whole(r#"{"sw_names":false,"sw_names_n":4}"#)).is_empty());
            assert_eq!(o.take(whole(r#"{"sw_names":true,"sw_names_n":5}"#)), [(Switch::Names, true)]);
            assert!(o.take(whole(r#"{"sw_names":true,"sw_names_n":5}"#)).is_empty());
            // The value is written before its count: until then nothing is done.
            assert!(o.take(whole(r#"{"sw_fitness":false,"sw_names":true,"sw_names_n":5}"#)).is_empty());
            assert!(o.take(Read::Broken).is_empty() && o.take(Read::Missing).is_empty());
            assert_eq!(
                o.take(whole(r#"{"sw_anim_own":false,"sw_anim_own_n":1,"sw_fitness":false,"sw_fitness_n":1,"sw_names":true,"sw_names_n":5}"#)),
                [(Switch::Fitness, false), (Switch::AnimOwn, false)]
            );
            // A count with no value it can be: nothing.
            assert!(o.take(whole(r#"{"sw_map_letter":"x","sw_map_letter_n":1,"sw_anim_own_n":1,"sw_fitness_n":1,"sw_names_n":5}"#)).is_empty());
            // No file at the start: the first turn makes it.
            let mut o = Orders::new();
            assert!(o.take(Read::Missing).is_empty());
            assert_eq!(o.take(whole(r#"{"sw_names":false,"sw_names_n":1}"#)), [(Switch::Names, false)]);
        }
    }
}

/// Mandy's ReLove's own page in VISE's menu, kept beside the counts above: its switches (`names`,
/// `map_letter`, `anim_own`, `fitness`) and its two resets, which are Mandy's in Lucia's place alone.
/// Without `menu/mandys-relove-reset.luau` in the scripts' folder nothing is ever pressed on it.
pub mod page {
    //! 1.3.3: "Reset Hair" and "Reset Outfit" (GitHub issue #5), the two actions of the mod's page
    //! "Mandy's RL" in VISE's own menu (vise-menu, Extensions & Custom Menus), put there by
    //! `menu/mandys-relove-reset.luau`. What is pressed is read here, from the file vise-menu writes at
    //! every press, `%LOCALAPPDATA%\VISE\custom_menu_cmd.json` (the last press only, of any script's page).
    //!
    //! Until test f the script took the presses through VISE's `menu_bridge`, which drops a press whose
    //! number is not above the last one's. vise-menu numbers them from 1 in every run of the game, and
    //! the file of the run before is still there: its last press was done again at every start, and
    //! after it as many presses did nothing as there had been in that run (44 of them on 2026-12-18).
    //! So a press is told here by when the file was written. What the two do is in `wears::Lead::reset`.
    //!
    //! 1.3.5: two switches on the same page, for the settings `names` and `map_letter` (`Switch`).
    //!
    //! 1.4.0: two more, for Mandy's own animations (`anim`) and the game's exercise on her (`fitness`).

    use std::time::SystemTime;

    /// What is to be done now.
    #[derive(Debug, Default, Clone, Copy, PartialEq)]
    pub struct Asked {
        pub hair: bool,
        pub outfit: bool,
        /// A switch of the page, and what it was turned to.
        pub switch: Option<(Switch, bool)>,
    }

    /// The settings that have a switch on the page.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Switch {
        Names,
        MapLetter,
        AnimOwn,
        Fitness,
        /// The mod itself, on the mod's own menu alone: from the next load (`removal`).
        Mod,
    }

    impl Asked {
        pub fn any(self) -> bool {
            self.hair || self.outfit
        }

        /// What of it is done: nothing while the mod is off or Lucia is not Mandy (the press is
        /// still taken, and not done later).
        pub fn able(self, mod_on: bool, mandy: bool) -> Asked {
            if mod_on && mandy { self } else { Asked::default() }
        }
    }

    /// The file now: not there, or when it was written and what it says (`None`: not a whole one).
    pub type Read = Option<(SystemTime, Option<Asked>)>;

    /// When the press seen last was written. The first read only says where things stand: what was
    /// pressed in an earlier run of the game is not done again.
    pub struct Orders {
        seen: Option<Option<SystemTime>>,
    }

    impl Orders {
        pub const fn new() -> Orders {
            Orders { seen: None }
        }

        /// When the file was last taken, for `read`.
        pub fn taken(&self) -> Option<SystemTime> {
            self.seen.flatten()
        }

        pub fn take(&mut self, read: Read) -> Asked {
            let Some(before) = self.seen else {
                self.seen = Some(read.map(|r| r.0));
                return Asked::default();
            };
            match read {
                // One not whole is left for the next read.
                Some((when, Some(asked))) if Some(when) != before => {
                    self.seen = Some(Some(when));
                    asked
                }
                _ => Asked::default(),
            }
        }
    }

    /// The file now. Its words are only read when it was not written at `taken`.
    pub fn read(taken: Option<SystemTime>) -> Read {
        static FILE: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        let file = FILE.get_or_init(|| Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("VISE").join("custom_menu_cmd.json"))).as_ref()?;
        let when = std::fs::metadata(file).and_then(|m| m.modified()).ok()?;
        if Some(when) == taken {
            return Some((when, None));
        }
        Some((when, std::fs::read_to_string(file).ok().and_then(|text| parse(&text))))
    }

    /// `None`: not a whole object. Another script's page, or another of its actions: nothing asked.
    fn parse(text: &str) -> Option<Asked> {
        let text = text.trim();
        if !text.starts_with('{') || !text.ends_with('}') {
            return None;
        }
        if crate::menu::value(text, "menu_id") != Some("mandys_relove") {
            return Some(Asked::default());
        }
        let item = crate::menu::value(text, "item_id");
        let on = crate::menu::value(text, "value").and_then(|v| v.parse().ok());
        let switch = match item {
            Some("names") => Some(Switch::Names),
            Some("map_letter") => Some(Switch::MapLetter),
            Some("anim_own") => Some(Switch::AnimOwn),
            Some("fitness") => Some(Switch::Fitness),
            _ => None,
        };
        Some(Asked { hair: item == Some("reset_hair"), outfit: item == Some("reset_outfit"), switch: switch.zip(on) })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::time::Duration;

        const HAIR: Asked = Asked { hair: true, ..NONE };
        const OUTFIT: Asked = Asked { outfit: true, ..NONE };
        const NONE: Asked = Asked { hair: false, outfit: false, switch: None };

        fn at(s: u64, asked: Asked) -> Read {
            Some((SystemTime::UNIX_EPOCH + Duration::from_secs(s), Some(asked)))
        }

        /// The file as vise-menu left it on 2026-12-18.
        #[test]
        fn what_vise_writes() {
            let file = "{\n  \"seq\": 44,\n  \"menu_id\": \"mandys_relove\",\n  \"item_id\": \"reset_outfit\",\n  \"type\": \"action\",\n  \"value\": false\n}\n";
            assert_eq!(parse(file), Some(OUTFIT));
            assert_eq!(parse(&file.replace("reset_outfit", "reset_hair")), Some(HAIR));
            assert_eq!(parse(&file.replace("mandys_relove", "another")), Some(NONE));
            assert_eq!(parse(&file[..40]), None);
            assert_eq!(parse(""), None);
        }

        /// The two switches: each with what it was turned to, and no reset with them.
        #[test]
        fn a_switch_is_turned() {
            let file = "{\n  \"seq\": 3,\n  \"menu_id\": \"mandys_relove\",\n  \"item_id\": \"names\",\n  \"type\": \"toggle\",\n  \"value\": false\n}\n";
            let turned = |which, on| Some(Asked { switch: Some((which, on)), ..NONE });
            assert_eq!(parse(file), turned(Switch::Names, false));
            assert_eq!(parse(&file.replace("false", "true")), turned(Switch::Names, true));
            assert_eq!(parse(&file.replace("names", "map_letter")), turned(Switch::MapLetter, false));
            assert_eq!(parse(&file.replace("mandys_relove", "another")), Some(NONE));
            assert!(!parse(file).unwrap().any());
            // The page has both, by the same names.
            let script = include_str!("../menu/mandys-relove-reset.luau");
            assert!(script.contains("\"names\"") && script.contains("\"map_letter\""));
        }

        /// 1.4.0: the page has six items, one switch for all the animations among them. A press of one it had
        /// in an earlier build asks for nothing.
        #[test]
        fn the_page_has_six_items() {
            let file = "{\n  \"seq\": 9,\n  \"menu_id\": \"mandys_relove\",\n  \"item_id\": \"ID\",\n  \"type\": \"toggle\",\n  \"value\": true\n}\n";
            for (id, which) in [("anim_own", Switch::AnimOwn), ("fitness", Switch::Fitness)] {
                assert_eq!(parse(&file.replace("ID", id)), Some(Asked { switch: Some((which, true)), ..NONE }), "{id}");
                assert_eq!(parse(&file.replace("ID", id).replace("true", "false")), Some(Asked { switch: Some((which, false)), ..NONE }));
            }
            for id in ["anim_walk", "anim_extra", "anim_gestures", "walk_next", "walk_auto"] {
                assert_eq!(parse(&file.replace("ID", id)), Some(NONE), "{id}");
            }
            let script = include_str!("../menu/mandys-relove-reset.luau");
            let items = ["reset_hair", "reset_outfit", "names", "map_letter", "fitness", "anim_own"];
            let places: Vec<usize> = items.iter().map(|id| script.find(&format!("\"{id}\",\n")).unwrap_or_else(|| script.find(&format!("\"{id}\",\r\n")).unwrap())).collect();
            assert!(places.is_sorted());
            assert_eq!(script.matches("page:add_").count(), items.len());
        }

        /// What an earlier run of the game left is not done again, and the first press after it is done,
        /// also when it says the very same.
        #[test]
        fn the_first_press_of_a_run_is_done() {
            let mut o = Orders::new();
            assert_eq!(o.take(at(1, HAIR)), NONE);
            assert_eq!(o.take(at(1, HAIR)), NONE);
            assert_eq!(o.take(at(2, HAIR)), HAIR);
            assert_eq!(o.take(at(2, HAIR)), NONE);
            assert_eq!(o.take(at(3, OUTFIT)), OUTFIT);
            // No file at the start.
            let mut o = Orders::new();
            assert_eq!(o.take(None), NONE);
            assert_eq!(o.take(at(1, HAIR)), HAIR);
        }

        /// A file being written (not whole) is left for the next read, and nothing is lost.
        #[test]
        fn a_broken_read_waits() {
            let mut o = Orders::new();
            o.take(at(1, HAIR));
            let broken = Some((SystemTime::UNIX_EPOCH + Duration::from_secs(2), None));
            assert_eq!(o.take(broken), NONE);
            assert_eq!(o.take(at(2, HAIR)), HAIR);
            assert_eq!(o.take(None), NONE);
            assert_eq!(o.take(at(2, HAIR)), NONE);
        }

        /// With the mod off or Lucia not Mandy the press is taken and nothing is done, then or later.
        #[test]
        fn nothing_while_off_or_not_mandy() {
            let mut o = Orders::new();
            o.take(None);
            let asked = o.take(at(1, HAIR));
            assert!(asked.any());
            assert_eq!(asked.able(false, true), NONE);
            assert_eq!(asked.able(true, false), NONE);
            assert_eq!(asked.able(true, true), asked);
            assert_eq!(o.take(at(1, HAIR)), NONE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(lucia: [u64; KINDS], jason: [u64; KINDS]) -> Read {
        Read::Whole(Counts([lucia, jason]))
    }
    const NONE: Asked = Asked { hair: false, makeup: false, outfit: false };
    const HAIR_ONLY: Asked = Asked { hair: true, makeup: false, outfit: false };
    const MAKEUP_ONLY: Asked = Asked { hair: false, makeup: true, outfit: false };
    const OUTFIT_ONLY: Asked = Asked { hair: false, makeup: false, outfit: true };

    /// The menu's whole file: the choices and the counts side by side; the counts alone are read.
    #[test]
    fn what_vise_writes() {
        let text = r#"{"jason":"cal","partner":"mandy","redress":2,"reset_jason_outfit":1,"reset_lucia_hair":3,"reset_lucia_makeup":2.0,"seq":17}"#;
        assert_eq!(parse(text), Some(Counts([[3, 2, 0], [0, 0, 1]])));
        assert_eq!(parse("{\n  \"reset_jason_hair\": 4\n}\n"), Some(Counts([[0, 0, 0], [4, 0, 0]])));
        assert_eq!(parse(r#"{"partner":"mandy","seq":1}"#), Some(Counts::default()));
        assert_eq!(parse(r#"{"reset_lucia_hair":-1,"reset_lucia_outfit":"x"}"#), Some(Counts::default()));
        assert_eq!(parse(r#"{"reset_lucia_hair":2,"#), None);
        assert_eq!(parse(""), None);
        // Each name is told apart from the others: Lucia's and Jason's, hair and make-up.
        for (lead, keys) in KEYS.iter().enumerate() {
            for (kind, key) in keys.iter().enumerate() {
                let mut want = Counts::default();
                want.0[lead][kind] = 5;
                assert_eq!(parse(&format!(r#"{{"{key}":5}}"#)), Some(want), "{key}");
            }
        }
    }

    /// The first read is where the counts stand, also with presses of an earlier run in it.
    #[test]
    fn the_first_read_does_nothing() {
        let mut o = Orders::new();
        assert_eq!(o.take(counts([7, 1, 3], [2, 0, 0])), [NONE; 2]);
        assert_eq!(o.take(counts([7, 1, 3], [2, 0, 0])), [NONE; 2]);
        // No file yet: nothing pressed; the first press makes it.
        let mut o = Orders::new();
        assert_eq!(o.take(Read::Missing), [NONE; 2]);
        assert_eq!(o.take(counts([1, 0, 0], [0, 0, 0])), [HAIR_ONLY, NONE]);
    }

    /// Each press is done once, and only for the lead and the reset pressed.
    #[test]
    fn each_press_once_for_its_lead() {
        let mut o = Orders::new();
        o.take(counts([0, 0, 0], [0, 0, 0]));
        assert_eq!(o.take(counts([0, 0, 0], [0, 0, 1])), [NONE, OUTFIT_ONLY]);
        assert_eq!(o.take(counts([0, 0, 0], [0, 0, 1])), [NONE; 2]);
        assert_eq!(o.take(counts([0, 1, 0], [0, 0, 1])), [MAKEUP_ONLY, NONE]);
        assert_eq!(o.take(counts([0, 1, 0], [0, 0, 1])), [NONE; 2]);
        assert_eq!(o.take(counts([1, 1, 0], [1, 0, 1])), [HAIR_ONLY, HAIR_ONLY]);
        // Two presses within a second are one reset: the same thing twice.
        assert_eq!(o.take(counts([3, 1, 0], [1, 0, 1])), [HAIR_ONLY, NONE]);
    }

    /// Hair and make-up are apart: one never brings the other.
    #[test]
    fn hair_and_make_up_apart() {
        let mut o = Orders::new();
        o.take(counts([4, 4, 4], [4, 4, 4]));
        let [lucia, jason] = o.take(counts([5, 4, 4], [4, 5, 4]));
        assert!(lucia.hair && !lucia.makeup && !lucia.outfit);
        assert!(!jason.hair && jason.makeup && !jason.outfit);
        assert_eq!(lucia.words(), "hair");
        assert_eq!(Asked { hair: true, makeup: true, outfit: true }.words(), "hair, make-up and outfit");
    }

    /// A file being put in place is left for the next read, and nothing is lost or done twice.
    #[test]
    fn a_broken_read_waits() {
        let mut o = Orders::new();
        assert_eq!(o.take(Read::Broken), [NONE; 2]);
        assert_eq!(o.take(counts([4, 0, 0], [0, 0, 0])), [NONE; 2]);
        assert_eq!(o.take(Read::Broken), [NONE; 2]);
        // Missing once a whole file was read: being put in place, not "nothing pressed".
        assert_eq!(o.take(Read::Missing), [NONE; 2]);
        assert_eq!(o.take(counts([5, 0, 0], [0, 0, 0])), [HAIR_ONLY, NONE]);
        assert_eq!(o.take(counts([5, 0, 0], [0, 0, 0])), [NONE; 2]);
    }
}
