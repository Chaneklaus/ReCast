//! 1.1.1: "Uninstall" and "Turn the Mod On Again", on the Options tab of the mod's own menu (`menu/recast.luau`).
//! A save of someone who took Lucia's place or Jason's has that one's body in it, and the mod deleted without the way
//! back leaves the lead invisible. The button turns the mod off from the next load on: until then their ped is built of
//! the character's own model, so nothing is changed in the middle of a game. After the load the player is told whose body
//! is still to come back, by what the game has on record (`wears::tell_person`), never by a guess, and what brings it:
//! waiting, playing as that lead or the wardrobe. Once every lead who was ever someone else has their own, the game is
//! asked for an autosave, and "you can delete the mod" is only told once a save made after it has been seen to end.
//! The words are put in the mod's page of memory (`tile::notice`), and the menu's script shows them in the game's own
//! hint box.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::settings::{self, LEADS};
use crate::mem;

const NAMES: [&str; LEADS] = ["Lucia", "Jason"];

/// What is told. `lead` alone, or all who are `back`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Notice {
    /// Not back yet, and played now.
    Coming(usize),
    /// Not back yet, and the player is another.
    PlayAs(usize),
    /// Not back after a minute of being played.
    Wardrobe(usize),
    ByHand([bool; LEADS]),
    Already([bool; LEADS]),
    /// Nobody was ever in either place.
    Nobody,
    Saved,
    NotWritten,
}

impl Notice {
    fn words(self) -> String {
        let back = |who: [bool; LEADS]| match who {
            [true, true] => format!("{} and {} are back.", NAMES[0], NAMES[1]),
            [_, his] => format!("{} is back.", NAMES[usize::from(his)]),
        };
        match self {
            Notice::Coming(lead) => format!("{} is coming back. Please wait...", NAMES[lead]),
            Notice::PlayAs(lead) => format!("Now play as {} to bring {} back.", NAMES[lead], ["her", "him"][lead]),
            Notice::Wardrobe(lead) => format!("Change {}'s clothes at the wardrobe.", NAMES[lead]),
            Notice::ByHand(who) => format!("{} Save your game now.", back(who)),
            Notice::Already(who) => format!("{} Save, then delete the mod.", back(who)),
            Notice::Nobody => "You can delete the mod now.".into(),
            Notice::Saved => "Saved. Save by hand too, then delete the mod.".into(),
            Notice::NotWritten => "Could not write protagonist-swap.ini.".into(),
        }
    }
    /// How long it is shown: the first only says what comes next.
    fn seconds(self) -> u32 {
        if matches!(self, Notice::Coming(_)) { 5 } else { 15 }
    }
}

/// The last one told and how many were: the same one again is told again. Put in the page by `watch`.
static TOLD: Mutex<(u32, Option<Notice>)> = Mutex::new((0, None));

pub fn tell(notice: Notice) {
    crate::log(&format!("removal: told in the game: {}", notice.words()));
    let mut told = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    *told = (told.0.wrapping_add(1).max(1), Some(notice));
}

/// The game's own request of an autosave (`_REQUEST_SCRIPT_SAVE`): no arguments, answers whether it took it. And
/// what it calls. Not the one VISE names `_REQUEST_AUTO_SAVE` (0x4460fb0): that one saves `PlayerCrossSlot`, a
/// file of the profile, as seen in the game on 2026-12-26.
const AUTOSAVE: usize = 0x446_1180;
#[rustfmt::skip]
const AUTOSAVE_CODE: [(usize, &[u8]); 5] = [
    (AUTOSAVE, &[0x56, 0x57, 0x48, 0x83, 0xec, 0x28, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xce, 0x78, 0x2c, 0x48, 0x8d, 0x3d, 0x4a, 0x33, 0x67, 0x06, 0x48, 0x89, 0xf9, 0xe8, 0xa2, 0x39, 0xba, 0xfb, 0xe8, 0x4d, 0x06, 0x02, 0x00, 0x48, 0x8b, 0x4e, 0x08, 0x0f, 0xb6, 0xc0, 0x48, 0x89, 0x01, 0x48, 0x89, 0xf9, 0x48, 0x83, 0xc4, 0x28, 0x5f, 0x5e, 0xe9, 0xf5, 0xc8, 0x93, 0x00, 0x48, 0x8b, 0x06, 0x48, 0xb9, 0x64, 0xf7, 0x45, 0x28, 0x94, 0xfb, 0x58, 0xc5, 0x48, 0x89, 0x08, 0xeb, 0xc2]),
    (0x448_17f0, &[0x48, 0x83, 0xec, 0x28, 0xe8, 0x37, 0x00, 0x00, 0x00, 0x84, 0xc0, 0x75, 0x23, 0x48, 0x8b, 0x05, 0xdc, 0x24, 0x65, 0x06, 0x48, 0x8b, 0x48, 0x08, 0x48, 0x8b, 0x01, 0xff, 0x50, 0x48, 0x80, 0xb8, 0x10, 0x04, 0x00, 0x00, 0x01, 0x75, 0x09, 0x80, 0x3d, 0xa2, 0x5f, 0x97, 0x05, 0x00, 0x74, 0x07, 0x31, 0xc0, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0x48, 0x83, 0xc4, 0x28, 0xe9, 0xd0, 0x9c, 0x43, 0xfe, 0xe9, 0x4b, 0xa3, 0x43, 0xfe]),
    (0x28b_bb80, &[0x8a, 0x05, 0x6b, 0x6c, 0xff, 0x04, 0xc3]),
    (0x28b_b4e0, &[0x80, 0x3d, 0x91, 0x72, 0xff, 0x04, 0x00, 0x74, 0x03, 0x31, 0xc0, 0xc3, 0x48, 0x8b, 0x0d, 0x8d, 0x71, 0xff, 0x04, 0xb0, 0x01, 0x83, 0x79, 0x08, 0x01, 0x74, 0xee, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0x48, 0x83, 0xec, 0x28, 0xe8, 0xd7, 0xff, 0xff, 0xff, 0x84, 0xc0, 0x75, 0x07, 0x31, 0xc0, 0x48, 0x83, 0xc4, 0x28, 0xc3, 0x48, 0x8b, 0x0d, 0x65, 0x71, 0xff, 0x04, 0xe8, 0x20, 0x00, 0x00, 0x00, 0x48, 0x8b, 0x0d, 0x59, 0x71, 0xff, 0x04, 0xe8, 0xc4, 0x6b, 0x02, 0x03, 0x89, 0xc1, 0xb0, 0x01, 0x84, 0xc9, 0x75, 0xdb, 0xeb, 0xd7]),
    (0x28b_80b0, &[0x56, 0x48, 0x83, 0xec, 0x20, 0x8b, 0x41, 0x10, 0x48, 0x89, 0xce, 0x48, 0x83, 0xf8, 0x0c, 0x0f, 0x87, 0xbd, 0x01, 0x00, 0x00, 0x48, 0x8d, 0x0d, 0x90, 0x93, 0xe9, 0x03, 0x48, 0x63, 0x04, 0x81, 0x48, 0x01, 0xc8, 0xff, 0xe0]),
];
/// Where the game has that autosave, what it is told by, and how it goes, at +8: 1 under way, 0 saved, 2 not saved.
const THE_AUTOSAVE: usize = 0x78b_2680;
const ITS_KIND: usize = 0x62f_b500;
/// What the game's save manager is doing: 5 writes a save made by hand, 6 the autosave.
const DOING: usize = 0x9df_77c4;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The request is as this build has it.
static ABLE: AtomicBool = AtomicBool::new(false);
/// Whose body each lead's record has: not read yet, another's, their own.
static BODY: [AtomicU8; LEADS] = [const { AtomicU8::new(UNREAD) }; LEADS];
const UNREAD: u8 = 0;
const ANOTHERS: u8 = 1;
const OWN: u8 = 2;
/// A record changed since `people` was last asked.
static CHANGED: AtomicBool = AtomicBool::new(false);
/// A save was seen by the mod's own thread: the game's scripts stand still in the pause menu.
static SAW: AtomicBool = AtomicBool::new(false);
static WAY: Mutex<Way> = Mutex::new(Way { was_not: false, since: None, nobody: false, saver: Saver { stage: Stage::Nothing, since: None, tried: None, seen: false } });

pub fn install(base: usize) {
    let able = AUTOSAVE_CODE.iter().all(|(at, code)| {
        let mut b = vec![0u8; code.len()];
        mem::bytes(base + at, &mut b) && b == *code
    });
    ABLE.store(able, Relaxed);
    BASE.store(base, Relaxed);
    if !able {
        crate::log("removal: the game's autosave is not as this build has it: the player is asked to save by hand");
    }
}

/// A session starts: nothing is known and nothing waits for a save.
pub fn starts() {
    BODY.iter().for_each(|b| b.store(UNREAD, Relaxed));
    CHANGED.store(false, Relaxed);
    SAW.store(false, Relaxed);
    *WAY.lock().unwrap_or_else(|e| e.into_inner()) = Way::default();
}

/// Whose body the game has on record for a lead with the mod off, when that changed (`wears::tell_person`).
pub fn person(lead: usize, own: bool) {
    BODY[lead].store(if own { OWN } else { ANOTHERS }, Relaxed);
    CHANGED.store(true, Relaxed);
}

/// Who is to be themselves again: every lead who was ever someone else.
fn who() -> [bool; LEADS] {
    std::array::from_fn(settings::swapped)
}

fn clean() -> bool {
    all_back(who(), BODY.each_ref().map(|b| b.load(Relaxed)))
}

fn all_back(who: [bool; LEADS], body: [u8; LEADS]) -> bool {
    who.contains(&true) && (0..LEADS).all(|l| !who[l] || body[l] == OWN)
}

/// Every frame with the mod off, after the records were looked at. `away`: whether the player is another than each lead.
pub fn people(away: [bool; LEADS]) {
    if crate::wears::player() < 0x1_0000 {
        return;
    }
    let changed = CHANGED.swap(false, Relaxed);
    let Ok(mut way) = WAY.try_lock() else {
        CHANGED.fetch_or(changed, Relaxed);
        return;
    };
    let told = way.look(Instant::now(), changed, who(), BODY.each_ref().map(|b| b.load(Relaxed)), away);
    if changed && way.saver.stage == Stage::Asking {
        SAW.store(false, Relaxed);
    }
    drop(way);
    if let Some(notice) = told {
        tell(notice);
    }
}

/// From the load with the mod off until every lead has their own body and a save has them.
#[derive(Default)]
struct Way {
    /// One had another's in this session.
    was_not: bool,
    /// Since when nothing was told of who is not back.
    since: Option<Instant>,
    /// That nobody was ever changed was told.
    nobody: bool,
    saver: Saver,
}

impl Way {
    const REMIND: Duration = Duration::from_secs(60);

    fn look(&mut self, now: Instant, changed: bool, who: [bool; LEADS], body: [u8; LEADS], away: [bool; LEADS]) -> Option<Notice> {
        if !who.contains(&true) {
            return (!std::mem::replace(&mut self.nobody, true)).then_some(Notice::Nobody);
        }
        if all_back(who, body) {
            self.since = None;
            if !changed {
                return None;
            }
            if std::mem::take(&mut self.was_not) {
                self.saver = Saver { stage: Stage::Asking, since: Some(now), ..Saver::default() };
                return None;
            }
            return (self.saver.stage == Stage::Nothing).then_some(Notice::Already(who));
        }
        // The one played first: that one only needs a moment.
        let due = |l: &usize| who[*l] && body[*l] == ANOTHERS;
        let Some(lead) = (0..LEADS).filter(due).find(|l| !away[*l]).or_else(|| (0..LEADS).find(due)) else {
            // The other's record is still not read a minute after this one is back: playing as that lead brings it in.
            let unread = (0..LEADS).find(|l| who[*l] && body[*l] == UNREAD && away[*l]).filter(|_| body.contains(&OWN))?;
            return (now.duration_since(*self.since.get_or_insert(now)) >= Self::REMIND).then(|| {
                self.since = Some(now);
                Notice::PlayAs(unread)
            });
        };
        self.was_not = true;
        if changed {
            self.since = Some(now);
            return Some(if away[lead] { Notice::PlayAs(lead) } else { Notice::Coming(lead) });
        }
        (now.duration_since(*self.since.get_or_insert(now)) >= Self::REMIND).then(|| {
            self.since = Some(now);
            if away[lead] { Notice::PlayAs(lead) } else { Notice::Wardrobe(lead) }
        })
    }
}

fn saving() -> bool {
    let base = BASE.load(Relaxed);
    base != 0 && matches!(mem::u32(base + DOING), Some(5 | 6))
}

/// How the autosave that was asked for ended, once it has.
fn ended(base: usize) -> Option<bool> {
    let it = mem::u64(base + THE_AUTOSAVE).filter(|p| *p >= 0x1_0000)? as usize;
    (mem::u64(it)? == (base + ITS_KIND) as u64).then_some(())?;
    match mem::u32(it + 8)? {
        0 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// Ten times a second, on the mod's own thread.
pub fn watch() {
    if saving() && clean() {
        SAW.store(true, Relaxed);
    }
    let told = *TOLD.lock().unwrap_or_else(|e| e.into_inner());
    if let (count, Some(notice)) = told {
        crate::tile::notice(count, notice.seconds(), &notice.words());
    }
}

/// Every frame, on the game's script thread.
pub fn frame() {
    if !settings::restore() {
        return;
    }
    let Ok(mut way) = WAY.try_lock() else { return };
    let s = &mut way.saver;
    if s.stage == Stage::Nothing {
        return;
    }
    let base = BASE.load(Relaxed);
    let saving = SAW.swap(false, Relaxed) || saving();
    let ask = || {
        // SAFETY: the native and what it calls were checked (`install`); on the game's script thread, as the scripts call it.
        ABLE.load(Relaxed) && crate::wears::player() >= 0x1_0000 && unsafe { crate::states::native(base, AUTOSAVE, &[]) } & 0xff != 0
    };
    let before = s.stage;
    let ended = if s.stage == Stage::Asked { ended(base) } else { None };
    let told = s.step(Instant::now(), clean(), saving, ended, ask);
    if s.stage != before {
        crate::log(match s.stage {
            Stage::Asked => "removal: all are themselves again: the game took the request of an autosave",
            Stage::ByHand => "removal: all are themselves again, but no save was seen: the player is asked to save by hand",
            _ => "removal: a save made after all were themselves again has ended: the mod can be removed",
        });
    }
    drop(way);
    match told {
        Some(Told::ByHand) => tell(Notice::ByHand(who())),
        Some(Told::Saved) => tell(Notice::Saved),
        None => {}
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Told {
    ByHand,
    Saved,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Stage {
    #[default]
    Nothing,
    Asking,
    Asked,
    ByHand,
}

/// From when all are back until a save has it.
#[derive(Default)]
struct Saver {
    stage: Stage,
    since: Option<Instant>,
    tried: Option<Instant>,
    seen: bool,
}

impl Saver {
    /// Their clothes are put on again for a moment after they are back.
    const SETTLE: Duration = Duration::from_secs(3);
    const AGAIN: Duration = Duration::from_secs(2);
    const MOST: Duration = Duration::from_secs(40);
    const REMIND: Duration = Duration::from_secs(60);

    fn step(&mut self, now: Instant, clean: bool, saving: bool, ended: Option<bool>, ask: impl FnOnce() -> bool) -> Option<Told> {
        let since = *self.since.get_or_insert(now);
        let waited = now.duration_since(since);
        match self.stage {
            Stage::Nothing => None,
            Stage::Asking => {
                // One that began before they were back does not have them.
                let due = self.tried.is_none_or(|t| now.duration_since(t) >= Self::AGAIN);
                if clean && !saving && waited >= Self::SETTLE && due {
                    self.tried = Some(now);
                    if ask() {
                        (self.stage, self.since) = (Stage::Asked, Some(now));
                        return None;
                    }
                }
                self.late(now, waited, Self::MOST)
            }
            Stage::Asked if ended == Some(false) => self.late(now, waited, Duration::ZERO),
            Stage::Asked | Stage::ByHand => {
                self.seen |= clean && ended == Some(true);
                if saving {
                    self.seen |= clean;
                    return None;
                }
                if self.seen {
                    *self = Saver::default();
                    return Some(Told::Saved);
                }
                let most = if self.stage == Stage::Asked { Self::MOST } else { Self::REMIND };
                self.late(now, waited, most)
            }
        }
    }

    fn late(&mut self, now: Instant, waited: Duration, most: Duration) -> Option<Told> {
        (waited >= most).then(|| {
            (self.stage, self.since) = (Stage::ByHand, Some(now));
            Told::ByHand
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begun(at: Instant) -> Saver {
        Saver { stage: Stage::Asking, since: Some(at), ..Saver::default() }
    }

    /// The game saves by itself: only told once that save has ended.
    #[test]
    fn saved_by_the_game() {
        let t = Instant::now();
        let at = |s: u64| t + Duration::from_secs(s);
        let mut s = begun(t);
        assert_eq!(s.step(at(1), true, false, None, || panic!("too early")), None);
        // An autosave of before is under way: not that one.
        assert_eq!(s.step(at(4), true, true, None, || panic!("one is under way")), None);
        assert!(!s.seen);
        // Refused, and tried again two seconds later.
        assert_eq!(s.step(at(5), true, false, None, || false), None);
        assert_eq!(s.step(at(6), true, false, None, || panic!("not yet")), None);
        assert_eq!(s.step(at(7), true, false, None, || true), None);
        assert_eq!(s.stage, Stage::Asked);
        assert_eq!(s.step(at(8), true, false, None, || panic!("asked already")), None);
        assert_eq!(s.step(at(9), true, true, None, || false), None);
        assert_eq!(s.step(at(11), true, false, None, || false), Some(Told::Saved));
        assert_eq!(s.stage, Stage::Nothing);
    }

    /// It cannot: the player is told, and told again, until there is a save.
    #[test]
    fn saved_by_hand() {
        let t = Instant::now();
        let at = |s: u64| t + Duration::from_secs(s);
        let mut s = begun(t);
        assert_eq!(s.step(at(39), true, false, None, || false), None);
        assert_eq!(s.step(at(41), true, false, None, || false), Some(Told::ByHand));
        assert_eq!(s.step(at(90), true, false, None, || false), None);
        assert_eq!(s.step(at(102), true, false, None, || false), Some(Told::ByHand));
        assert_eq!(s.step(at(103), true, true, None, || false), None);
        assert_eq!(s.step(at(104), true, false, None, || false), Some(Told::Saved));
        // The game says itself how the one asked for ended.
        for (ended, told) in [(true, Told::Saved), (false, Told::ByHand)] {
            let mut s = begun(t);
            s.step(at(4), true, false, None, || true);
            assert_eq!(s.step(at(5), true, false, None, || false), None);
            assert_eq!(s.step(at(6), true, false, Some(ended), || false), Some(told));
        }
        // Taken by the game and never done.
        let mut s = begun(t);
        s.step(at(4), true, false, None, || true);
        assert_eq!(s.step(at(43), true, false, None, || false), None);
        assert_eq!(s.step(at(45), true, false, None, || false), Some(Told::ByHand));
        // A save with another's body in it again is none.
        assert_eq!(s.step(at(46), false, true, None, || false), None);
        assert_eq!(s.step(at(47), false, false, None, || false), None);
        assert_eq!(s.stage, Stage::ByHand);
    }

    /// The bytes checked are those of the game's file.
    #[test]
    fn the_games_autosave() {
        let Ok(exe) = std::env::var("GAME_EXE").and_then(|p| std::fs::read(p).map_err(|_| std::env::VarError::NotPresent)) else { return };
        for (at, code) in AUTOSAVE_CODE {
            assert_eq!(&exe[at - 0xc00..at - 0xc00 + code.len()], code, "{at:#x}");
        }
    }

    const BOTH: [bool; LEADS] = [true, true];

    /// Both were someone else: each is told by name, the one played first, and a save is asked for only with both back.
    #[test]
    fn both_come_back() {
        let t = Instant::now();
        let at = |s: u64| t + Duration::from_secs(s);
        let (hers_played, his_played) = ([false, true], [true, false]);
        let mut w = Way::default();
        assert_eq!(w.look(at(0), false, BOTH, [UNREAD; 2], hers_played), None);
        assert_eq!(w.look(at(1), true, BOTH, [ANOTHERS; 2], hers_played), Some(Notice::Coming(0)));
        assert_eq!(w.look(at(5), false, BOTH, [ANOTHERS; 2], hers_played), None);
        // Lucia is back, and Jason is not: no save yet.
        assert_eq!(w.look(at(9), true, BOTH, [OWN, ANOTHERS], hers_played), Some(Notice::PlayAs(1)));
        assert_eq!(w.saver.stage, Stage::Nothing);
        assert_eq!(w.look(at(68), false, BOTH, [OWN, ANOTHERS], hers_played), None);
        assert_eq!(w.look(at(69), false, BOTH, [OWN, ANOTHERS], hers_played), Some(Notice::PlayAs(1)));
        // Played for a minute and still another's.
        assert_eq!(w.look(at(129), false, BOTH, [OWN, ANOTHERS], his_played), Some(Notice::Wardrobe(1)));
        assert_eq!(w.look(at(140), true, BOTH, [OWN; 2], his_played), None);
        assert_eq!(w.saver.stage, Stage::Asking);
        assert_eq!(w.look(at(300), false, BOTH, [OWN; 2], his_played), None);
    }

    /// Only who was ever someone else counts, and a save that is clean already is told so at once.
    #[test]
    fn who_was_never_changed_is_not_waited_for() {
        let t = Instant::now();
        for (lead, who) in [(0, [true, false]), (1, [false, true])] {
            let mut body = [UNREAD; LEADS];
            body[lead] = OWN;
            assert!(all_back(who, body) && !all_back(BOTH, body) && !all_back([false; LEADS], body));
            assert_eq!(Way::default().look(t, true, who, body, [false; LEADS]), Some(Notice::Already(who)));
            // The other's record not read yet: nothing told, and after a minute who to play as.
            let mut w = Way::default();
            let away = [lead == 1, lead == 0];
            assert_eq!(w.look(t, true, BOTH, body, away), None);
            assert_eq!(w.look(t + Duration::from_secs(61), false, BOTH, body, away), Some(Notice::PlayAs(1 - lead)));
        }
        // Nobody was: said once.
        let mut w = Way::default();
        assert_eq!(w.look(t, false, [false; LEADS], [UNREAD; LEADS], [false; LEADS]), Some(Notice::Nobody));
        assert_eq!(w.look(t, false, [false; LEADS], [UNREAD; LEADS], [false; LEADS]), None);
    }

    /// Short lines, of the game's own letters, that fit in the page's place for them.
    #[test]
    fn what_is_told() {
        assert_eq!(Notice::ByHand(BOTH).words(), "Lucia and Jason are back. Save your game now.");
        assert_eq!(Notice::Already([true, false]).words(), "Lucia is back. Save, then delete the mod.");
        assert_eq!(Notice::ByHand([false, true]).words(), "Jason is back. Save your game now.");
        assert_eq!(Notice::PlayAs(1).words(), "Now play as Jason to bring him back.");
        for n in [Notice::Coming(0), Notice::PlayAs(0), Notice::Wardrobe(1), Notice::ByHand(BOTH), Notice::Already(BOTH), Notice::Nobody, Notice::Saved, Notice::NotWritten] {
            assert!(n.words().is_ascii() && n.words().len() < 60, "{}", n.words());
        }
    }
}
