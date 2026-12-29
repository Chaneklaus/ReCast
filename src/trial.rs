//! The test buttons of a build made with `--features trial`, never in one that is given out: for either lead,
//! dirt one level up, washed clean, and the next level of the exercise's muscle. The menu of the same build
//! (`menu/gen-prueba.py`) counts each press in its own storage, as the resets (`orders`): `"test_lucia_dirt":2`.
//!
//! Dirt goes through the game's own natives (`states::trial_now`). A level of muscle stands for the game's own
//! (`fitness`) until the button is back at none or a save is loaded: neither the stats nor the script's level change.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::Mutex;

use crate::settings::{self, LEADS};

const NAMES: [&str; LEADS] = ["Lucia", "Jason"];
const KINDS: usize = 3;
const DIRT: usize = 0;
const WASH: usize = 1;
const MUSCLE: usize = 2;
const KEYS: [[&str; KINDS]; LEADS] = [["test_lucia_dirt", "test_lucia_wash", "test_lucia_muscle"], ["test_jason_dirt", "test_jason_wash", "test_jason_muscle"]];

type Counts = [[u64; KINDS]; LEADS];

/// The counts seen last. The first read only says where they stand.
static SEEN: Mutex<Option<Counts>> = Mutex::new(None);
/// Levels of dirt to go up, and a wash, for the game's next frame.
static UP: [AtomicU64; LEADS] = [const { AtomicU64::new(0) }; LEADS];
static CLEAN: [AtomicBool; LEADS] = [const { AtomicBool::new(false) }; LEADS];
/// The level of muscle chosen (0: the game's own), and whether the lead is to be dressed again for it.
static LEVEL: [AtomicU8; LEADS] = [const { AtomicU8::new(0) }; LEADS];
static DRESS: [AtomicBool; LEADS] = [const { AtomicBool::new(false) }; LEADS];

/// `None`: not a whole object (being written): left for the next read.
fn parse(text: &str) -> Option<Counts> {
    let text = text.trim();
    if !text.starts_with('{') || !text.ends_with('}') {
        return None;
    }
    let number = |key| crate::menu::value(text, key).and_then(|v| v.parse::<f64>().ok()).filter(|n| *n >= 0.0 && *n < 1e15).map_or(0, |n| n as u64);
    Some(KEYS.map(|of| of.map(number)))
}

/// How many times each was pressed since the last read.
fn pressed(seen: &mut Option<Counts>, now: Counts) -> Counts {
    let Some(before) = seen.replace(now) else { return Counts::default() };
    std::array::from_fn(|l| std::array::from_fn(|k| now[l][k].saturating_sub(before[l][k])))
}

/// Once a second, on the mod's thread, with the settings.
pub fn take() {
    let read = crate::menu::file().map(std::fs::read_to_string);
    let now = match read {
        Some(Ok(text)) => parse(&text),
        Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => None,
        _ => Some(Counts::default()).filter(|_| SEEN.lock().is_ok_and(|s| s.is_none())),
    };
    let Some(now) = now else { return };
    let asked = pressed(&mut SEEN.lock().unwrap_or_else(|e| e.into_inner()), now);
    for (lead, n) in asked.iter().enumerate() {
        if n[DIRT] > 0 {
            crate::log(&format!("test: {}'s dirt up {} in the game's next frame", NAMES[lead], n[DIRT]));
            UP[lead].fetch_add(n[DIRT], Relaxed);
        }
        if n[WASH] > 0 {
            crate::log(&format!("test: {} is washed in the game's next frame", NAMES[lead]));
            CLEAN[lead].store(true, Relaxed);
        }
        if n[MUSCLE] > 0 {
            if settings::restore() || !crate::fitness::on(lead) {
                crate::log(&format!("test: {}'s muscle: nothing done, no one plays in their place, Training Shows is off or the body is not known", NAMES[lead]));
                continue;
            }
            let of = crate::fitness::trial_levels(lead).len() as u64 + 1;
            let next = (u64::from(LEVEL[lead].load(Relaxed)) + n[MUSCLE]) % of;
            LEVEL[lead].store(next as u8, Relaxed);
            crate::log(&format!("test: {}'s muscle now at {}", NAMES[lead], if next == 0 { "the game's own level".to_string() } else { format!("level {next}") }));
            DRESS[lead].store(true, Relaxed);
        }
    }
}

/// Ten times a second, on the mod's thread: what the menu shows, at +104 of the page 1, then for each lead a byte of
/// muscle, and at +108 for each the highest level of dirt plus one (0: not known).
pub fn tell() {
    let dirt = |lead| crate::states::trial_level(lead).map_or(0, |l| (l.clamp(0, 5) + 1) as u8);
    let b = [1, LEVEL[0].load(Relaxed), LEVEL[1].load(Relaxed), 0, dirt(0), dirt(1), 0, 0];
    crate::tile::write(crate::tile::PAGE + 104, &b);
}

/// A save is loaded: the game's own level again.
pub fn session_starts() {
    LEVEL.iter().for_each(|l| l.store(0, Relaxed));
    DRESS.iter().for_each(|d| d.store(false, Relaxed));
}

/// The level of muscle chosen for a lead (0: the game's own).
pub fn level(lead: usize) -> usize {
    usize::from(LEVEL[lead].load(Relaxed))
}

pub fn dirt_asked(lead: usize) -> (u64, bool) {
    (UP[lead].swap(0, Relaxed), CLEAN[lead].swap(false, Relaxed))
}

pub fn dress_waits() -> bool {
    DRESS.iter().any(|d| d.load(Relaxed))
}

pub fn take_dress(lead: usize) -> bool {
    DRESS[lead].swap(false, Relaxed)
}

#[cfg(test)]
pub fn set_level(lead: usize, level: u8) {
    LEVEL[lead].store(level, Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_press_once_for_its_lead() {
        let at = |text: &str| parse(text).unwrap();
        let mut seen = None;
        assert_eq!(pressed(&mut seen, at(r#"{"seq":3,"test_lucia_dirt":4,"test_jason_muscle":2}"#)), Counts::default());
        assert_eq!(pressed(&mut seen, at(r#"{"seq":3,"test_lucia_dirt":6,"test_jason_muscle":2.0,"test_jason_wash":1}"#)), [[2, 0, 0], [0, 1, 0]]);
        assert_eq!(pressed(&mut seen, at(r#"{"test_lucia_dirt":6,"test_jason_muscle":3,"test_jason_wash":1}"#)), [[0, 0, 0], [0, 0, 1]]);
        assert_eq!(parse(r#"{"test_lucia_dirt":6,"#), None);
        let script = include_str!("../menu/gen-prueba.py");
        assert!(["dirt", "wash", "muscle"].iter().all(|k| script.contains(&format!("test.row(\"{k}\""))));
        // The menu that is given out has none of it.
        assert!(!include_str!("../menu/recast.luau").contains("test_"));
    }
}
