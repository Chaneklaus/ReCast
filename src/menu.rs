//! What is chosen in the mod's own menu (`menu/recast.luau`, drawn by VISE's UI kit). VISE
//! keeps it in `scripts/.data/recast.json`, one flat object, written to a new file that is
//! then put in place. Only what was chosen at least once is in it.

use std::path::PathBuf;

#[derive(Debug, Default, PartialEq)]
pub struct Chosen {
    /// One more each time a partner is picked, written last: what came before it is whole.
    pub seq: u64,
    /// "lucia", or the id of a character offered for her place (`settings::roster(0)`).
    pub partner: Option<&'static str>,
    /// "jason", or the id of a character offered for his place (`settings::roster(1)`).
    pub jason: Option<&'static str>,
    /// One more each time their clothes are asked for again.
    pub redress: u64,
}

pub fn file() -> Option<PathBuf> {
    data_file("recast.json")
}

/// A file VISE keeps for a script in `scripts/.data`.
pub fn data_file(name: &str) -> Option<PathBuf> {
    static FOUND: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    let data = FOUND.get_or_init(|| {
        let beside = crate::SELF_PATH.get()?.parent()?.parent()?.to_path_buf();
        #[cfg(windows)]
        let vise = vise_root();
        #[cfg(not(windows))]
        let vise: Option<PathBuf> = None;
        let chosen = pick_root(&beside, vise.as_deref(), |p| p.is_dir()).to_path_buf();
        if chosen != beside {
            crate::log(&format!("menu: the scripts' folder is not beside `plugins`: the menu's choices are read from {}", chosen.join("scripts").display()));
        }
        Some(chosen.join("scripts").join(".data"))
    });
    Some(data.as_ref()?.join(name))
}

/// 1.3.3: the folder VISE keeps `scripts` in. <VODKA>\plugins\recast.asi: beside `plugins`, as
/// before, when there is a `scripts` folder there; else the folder of VISE's own core (a runner
/// may keep VISE elsewhere, Larp in its `bin`, or name its plugins' folder otherwise).
fn pick_root<'a>(beside: &'a std::path::Path, vise: Option<&'a std::path::Path>, is_dir: impl Fn(&std::path::Path) -> bool) -> &'a std::path::Path {
    match vise {
        Some(v) if !is_dir(&beside.join("scripts")) && is_dir(&v.join("scripts")) => v,
        _ => beside,
    }
}

/// The folder of VISE's core, if VISE is in this process.
#[cfg(windows)]
fn vise_root() -> Option<PathBuf> {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW};
    let name: Vec<u16> = "vise_core.dll".encode_utf16().chain([0]).collect();
    // SAFETY: a lookup of a loaded module by name, and its path into a buffer of ours.
    unsafe {
        let module = GetModuleHandleW(name.as_ptr());
        if module.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let n = GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) as usize;
        (n != 0).then(|| PathBuf::from(String::from_utf16_lossy(&buf[..n.min(buf.len())])))?.parent().map(|p| p.to_path_buf())
    }
}

pub fn read() -> Option<Chosen> {
    // Under PengVIn the menu is the mod's own.
    #[cfg(any(not(windows), test))]
    if crate::pengvin::host().is_some() {
        return Some(crate::pengvin_menu::chosen());
    }
    parse(&std::fs::read_to_string(file()?).ok()?)
}

/// `None`: not a whole object.
fn parse(text: &str) -> Option<Chosen> {
    let text = text.trim();
    if !text.starts_with('{') || !text.ends_with('}') {
        return None;
    }
    let number = |key| value(text, key).and_then(|v| v.parse::<f64>().ok()).filter(|n| *n >= 0.0 && *n < 1e15).map_or(0, |n| n as u64);
    Some(Chosen {
        seq: number("seq"),
        partner: value(text, "partner").and_then(|v| offered(0, v)),
        jason: value(text, "jason").and_then(|v| offered(1, v)),
        redress: number("redress"),
    })
}

/// The id `v` as a lead's list has it: the lead themselves ("lucia", "jason") or anyone offered in
/// their place. One never offered (`roster::EXCLUDED`), of an earlier version's choice, is the lead
/// themselves; an id not known is `None`, and left.
fn offered(lead: usize, v: &str) -> Option<&'static str> {
    let roster = crate::settings::roster(lead);
    roster.iter().map(|c| c.id).find(|id| *id == v).or_else(|| crate::roster::excluded(v).then_some(roster[0].id))
}

/// The value of a key, without a text's quotes. The menu's own texts hold no quotes or commas.
pub(crate) fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let named = format!("\"{key}\"");
    let after = text.match_indices(&named).find_map(|(at, _)| text[at + named.len()..].trim_start().strip_prefix(':'))?;
    Some(after.split([',', '}']).next()?.trim().trim_matches('"'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_vise_writes() {
        assert_eq!(parse(r#"{"partner":"lucia","redress":2,"seq":17}"#), Some(Chosen { seq: 17, partner: Some("lucia"), redress: 2, ..Chosen::default() }));
        assert_eq!(parse(r#"{"partner":"vicki","seq":1}"#), Some(Chosen { seq: 1, partner: Some("vicki"), ..Chosen::default() }));
        assert_eq!(parse("{\n  \"redress\": 3.0,\n  \"seq\" : 1e1\n}\n"), Some(Chosen { seq: 10, redress: 3, ..Chosen::default() }));
    }

    /// 1.3.3: beside `plugins` as before; VISE's folder only when there is no `scripts` beside it.
    #[test]
    fn the_scripts_folder() {
        let (vodka, bin) = (std::path::Path::new("C:/vodka"), std::path::Path::new("C:/Larp/bin"));
        let has = |dirs: &'static [&'static str]| move |p: &std::path::Path| dirs.iter().any(|d| std::path::Path::new(d) == p);
        assert_eq!(pick_root(vodka, Some(vodka), has(&["C:/vodka/scripts"])), vodka);
        assert_eq!(pick_root(vodka, None, has(&[])), vodka);
        assert_eq!(pick_root(vodka, Some(bin), has(&["C:/vodka/scripts", "C:/Larp/bin/scripts"])), vodka);
        assert_eq!(pick_root(vodka, Some(bin), has(&["C:/Larp/bin/scripts"])), bin);
        assert_eq!(pick_root(vodka, Some(bin), has(&[])), vodka);
    }

    #[test]
    fn what_is_not_known_is_left() {
        assert_eq!(parse("{}"), Some(Chosen::default()));
        assert_eq!(parse(r#"{"jason":"cal","partner":"kat","seq":3}"#), Some(Chosen { seq: 3, partner: Some("kat"), jason: Some("cal"), redress: 0 }));
        assert_eq!(parse(r#"{"jason":"lucia","partner":"nobody_at_all"}"#), Some(Chosen::default()));
        assert_eq!(parse(r#"{"partner":"jason","seq":-1,"redress":"x"}"#), Some(Chosen::default()));
        assert_eq!(parse(r#"{"partner":"mandy","#), None);
        assert_eq!(parse(""), None);
    }

    /// Since trial 3 either lead takes anyone offered: a woman for Jason, a man for Lucia, and those
    /// the menu has always had.
    #[test]
    fn anyone_for_either() {
        assert_eq!(parse(r#"{"jason":"mandy","partner":"cal","seq":4}"#), Some(Chosen { seq: 4, partner: Some("cal"), jason: Some("mandy"), redress: 0 }));
        assert_eq!(parse(r#"{"jason":"donnie","partner":"baeluxe"}"#), Some(Chosen { partner: Some("baeluxe"), jason: Some("donnie"), ..Chosen::default() }));
        assert_eq!(parse(r#"{"jason":"jason","partner":"lucia"}"#), Some(Chosen { partner: Some("lucia"), jason: Some("jason"), ..Chosen::default() }));
        for lead in 0..crate::settings::LEADS {
            for c in crate::settings::roster(lead) {
                let text = format!(r#"{{"{}":"{}"}}"#, ["partner", "jason"][lead], c.id);
                let chosen = parse(&text).unwrap();
                assert_eq!([chosen.partner, chosen.jason][lead], Some(c.id), "{text}");
            }
        }
        for (id, _) in crate::roster::EXCLUDED {
            assert_eq!(parse(&format!(r#"{{"partner":"{id}","jason":"{id}"}}"#)), Some(Chosen { partner: Some("lucia"), jason: Some("jason"), ..Chosen::default() }), "{id}");
        }
        assert_eq!(parse(r#"{"partner":"mandy","jason":"lucia_dad"}"#), Some(Chosen { partner: Some("mandy"), jason: Some("lucia_dad"), ..Chosen::default() }));
    }
}
