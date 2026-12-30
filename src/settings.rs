//! The mod's settings: `protagonist-swap.ini` beside the DLL, read again every second while the game
//! runs. For each of the two leads: which
//! character's look they wear, and which of that character's looks.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

/// A character a lead can wear the look of: the name in the file, the name in the menu, and the
/// game's 64-bit key of the character's model (0: the lead as the game has them). The keys are
/// those of Menyoo DX12 3.1.0's names.json (MIT), whose keys for cs_vicki and the two leads are
/// the ones this mod had already.
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub key: u64,
    /// b'f' a woman, b'm' a man, b'?' not told by the name (`everyone.rs`); the lead's own for the
    /// lead.
    pub kind: u8,
}

/// The leads: 0 Lucia, 1 Jason.
pub const LEADS: usize = 2;

/// The leads' own models (player_story000_00 and _01).
pub const LEAD_KEYS: [u64; LEADS] = [0x6b13_b6b4_3f95_9856, 0xfbf1_dae4_1545_b75d];
/// Each lead's own kind: a woman, a man.
pub const OWN_KIND: [u8; LEADS] = [b'f', b'm'];
static ROSTERS: [OnceLock<Vec<Character>>; LEADS] = [OnceLock::new(), OnceLock::new()];

/// Each lead's list: themselves (index 0), then the researched ones of `crate::roster` (the lead's
/// own first: Lucia's index 1 is Mandy, as it has always been), then everyone else offered
/// (`roster::offered`), in the order of `everyone.rs`. The two lists hold the same characters.
pub fn roster(lead: usize) -> &'static [Character] {
    ROSTERS[lead].get_or_init(|| {
        let mut list = vec![Character { id: ["lucia", "jason"][lead], name: ["Lucia (herself)", "Jason (himself)"][lead], key: 0, kind: OWN_KIND[lead] }];
        let researched = |of: &'static [(&'static str, &'static str, u64)], kind: u8| {
            of.iter().map(move |c| Character { id: c.0, name: c.1, key: c.2, kind: crate::roster::kind(c.2).unwrap_or(kind) })
        };
        let (women, men) = (researched(crate::roster::ALL, b'f'), researched(crate::roster::MEN, b'm'));
        if lead == 0 {
            list.extend(women.chain(men));
        } else {
            list.extend(men.chain(women));
        }
        let rest: Vec<Character> = crate::roster::offered().filter(|c| !list.iter().any(|o| o.key == c.2 || o.id == c.0)).map(|c| Character { id: c.0, name: c.1, key: c.2, kind: c.3 }).collect();
        list.extend(rest);
        list
    })
}

/// Where a lead's list has this id; one never offered (`roster::EXCLUDED`) is the lead themselves, whatever was
/// chosen before. `None`: nobody known.
fn placed(lead: usize, id: &str) -> Option<usize> {
    roster(lead).iter().position(|c| c.id == id).or_else(|| crate::roster::excluded(id).then_some(0))
}

/// Whether the character a lead plays as is of the lead's own kind (Lucia a woman, Jason a man), by the
/// name or by the body of who has a table for that place (`looks`: 17 women and 77 men the name does not tell), or
/// the lead themselves. Of another kind, or one the name does not tell, the lead's own clothes are not
/// put on them and the story's own ped of that character is not shown as the lead (`wears`): the
/// lead's garments and look were made for the lead's body, not known to fit that one's.
pub fn own_kind(lead: usize) -> bool {
    let c = character(lead);
    c.key == 0 || c.kind == OWN_KIND[lead] || crate::looks::of(lead, c.key).is_some()
}

/// Whether the lead is Lucia with Mandy picked for her place. What came from Mandy's ReLove 1.4.0 was made for
/// her alone and took for granted that it was she: each of those functions asks here first, and with anyone
/// else does not run. Also so while the mod is off: those that stop then ask `restore` as well.
pub fn mandy(lead: usize) -> bool {
    #[cfg(test)]
    if SOMEONE_ELSE.with(|s| s.get()) {
        return false;
    }
    lead == 0 && character(0).key == crate::roster::MANDY
}

/// Whether someone is picked for a lead's place. Also so while the mod is off, as `mandy`.
pub fn changed(lead: usize) -> bool {
    character(lead).key != 0
}

/// Whether what the salon and the mirror give Lucia goes on whoever is in her place, so that these two have
/// that one's own hair and make-up to offer too (`mirror`): Mandy, or any other woman built from her own
/// model who takes Lucia's outfits and style (`wears::Lead::clothes_on`). Not one of another kind or of one
/// not told, nor Lucia herself. The same of the barber's hair and beard for a man in Jason's place, where
/// what he has of his own is known (`looks`): each lead by who is in that place alone.
pub fn styled(lead: usize) -> bool {
    if lead == 1 {
        let c = character(1);
        return c.key != 0 && crate::looks::of(1, c.key).is_some() && body_theirs(1) && wardrobe(1) != Wardrobe::Off && jason_hair();
    }
    mandy(lead) || lead == 0 && character(0).key != 0 && own_kind(0) && body_theirs(0) && wardrobe(0) != Wardrobe::Off && lucia_clothes() && lucia_hair()
}

// For the tests: who is picked for each lead on this thread, by id (`None`: as it is).
#[cfg(test)]
thread_local!(pub static PICKED: std::cell::Cell<[Option<&'static str>; LEADS]> = const { std::cell::Cell::new([None; LEADS]) });

// For the tests, which run at once with Mandy picked: someone else is, for the one that sets it.
#[cfg(test)]
thread_local!(pub static SOMEONE_ELSE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Whether a lead is built from the character's own model (body, face and their animation), where
/// otherwise the lead keeps their own model and wears the character's look. On for Lucia since
/// 2026-12-14. Seen by the mod's author on 2026-12-07 with other characters, and not yet looked at
/// with Mandy: no voice once rebuilt, no melee, and a red health bar until a save and load made
/// while playing as the lead. `lucia_body = own` goes back to the other way.
static BODY: [AtomicBool; LEADS] = [AtomicBool::new(true), AtomicBool::new(true)];

/// Whether the lead is to be built from the character's own model.
pub fn body_theirs(lead: usize) -> bool {
    BODY[lead].load(Relaxed)
}

fn body_text(lead: usize) -> &'static str {
    if BODY[lead].load(Relaxed) { "theirs" } else { "own" }
}
/// Both start as themselves (0) until someone is picked. The tests run with Mandy picked (Lucia's index 1).
static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(cfg!(test) as usize), AtomicUsize::new(0)];
/// Who Lucia is to be from the next load on (the file and the menu): changed in the middle of a
/// session, the ped she is would be of a model the mod no longer takes for hers.
static WANTED: [AtomicUsize; LEADS] = [AtomicUsize::new(cfg!(test) as usize), AtomicUsize::new(0)];
/// The file has been read once: from then on only a load changes who Lucia is.
static READ: AtomicBool = AtomicBool::new(false);
/// The menu's last partner taken, its last "put her clothes on again" seen, and whether one waits.
static MENU_SEQ: AtomicU64 = AtomicU64::new(0);
static REDRESS_SEEN: AtomicU64 = AtomicU64::new(u64::MAX);
static REDRESS: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];

/// Whether the clothes were asked for again in the menu since last asked here for this lead.
pub fn take_redress(lead: usize) -> bool {
    REDRESS[lead].swap(false, Relaxed)
}

/// Trial 10: "Reset Hair", "Reset Make-up" and "Reset Outfit" pressed in the menu for a lead
/// (`orders`), each done once in the game's next frame (`wears::Lead::reset`).
static ORDERS: Mutex<crate::orders::Orders> = Mutex::new(crate::orders::Orders::new());
static RESETS: [[AtomicBool; crate::orders::KINDS]; LEADS] = [const { [const { AtomicBool::new(false) }; crate::orders::KINDS] }; LEADS];

/// The resets pressed for this lead since last asked here.
pub fn take_reset(lead: usize) -> crate::orders::Asked {
    let take = |kind: usize| RESETS[lead][kind].swap(false, Relaxed);
    crate::orders::Asked { hair: take(crate::orders::HAIR), makeup: take(crate::orders::MAKEUP), outfit: take(crate::orders::OUTFIT) }
}

/// Whether one is waiting to be done.
pub fn reset_waits() -> bool {
    RESETS.iter().flatten().any(|r| r.load(Relaxed))
}

/// What is pressed on Mandy's page in VISE's menu (`orders::page`).
static PAGE: Mutex<crate::orders::page::Orders> = Mutex::new(crate::orders::page::Orders::new());

/// What the menu's resets ask for since the last read: done only while the mod is on and the lead
/// plays as someone else, and never later (the press is taken all the same).
fn take_orders() {
    let asked = ORDERS.lock().unwrap_or_else(|e| e.into_inner()).take(crate::orders::read());
    for (lead, a) in asked.iter().enumerate() {
        if !a.any() {
            continue;
        }
        let who = character(lead);
        let able = !restore() && who.key != 0;
        crate::log(&format!(
            "menu: reset {} for {}'s place: {}",
            a.words(),
            ["Lucia", "Jason"][lead],
            if able { format!("{} gets their own back in the game's next frame", who.name) } else if restore() { "nothing done, the mod is off".to_string() } else { "nothing done, the lead plays as themselves".to_string() }
        ));
        if able {
            for (kind, on) in [(crate::orders::HAIR, a.hair), (crate::orders::MAKEUP, a.makeup), (crate::orders::OUTFIT, a.outfit)] {
                if on {
                    RESETS[lead][kind].store(true, Relaxed);
                }
            }
        }
    }
}

/// The switches turned on the Options tab of the mod's own menu since the last read (`orders::switches`): from
/// the next frame on, and kept in the file. Called with [`FILE`] held, right after the file was read.
fn take_switches() {
    static SEEN: Mutex<crate::orders::switches::Orders> = Mutex::new(crate::orders::switches::Orders::new());
    let turned = SEEN.lock().unwrap_or_else(|e| e.into_inner()).take(crate::orders::switches::read());
    for (which, on) in turned {
        let Some((setting, what)) = setting_of(which) else {
            turn_mod(on);
            continue;
        };
        let was = setting.swap(on, Relaxed);
        let saved = was == on || save_soon();
        crate::log(&format!("menu: {what} turned {} in the menu{}", if on { "ON" } else { "OFF" }, if saved { "" } else { ", but protagonist-swap.ini could not be written: it goes back to what the file says" }));
    }
}

/// The setting a switch is for, and its name in the file. `None`: the mod itself (`turn_mod`).
fn setting_of(which: crate::orders::page::Switch) -> Option<(&'static AtomicBool, &'static str)> {
    Some(match which {
        crate::orders::page::Switch::Names => (&NAMES, "names"),
        crate::orders::page::Switch::MapLetter => (&MAP_LETTER, "map_letter"),
        crate::orders::page::Switch::AnimOwn => (&ANIM_OWN, "anim_own"),
        crate::orders::page::Switch::Fitness => (&FITNESS, "fitness"),
        crate::orders::page::Switch::Mod => return None,
    })
}

/// A session starts: the two are who the file and the menu say by now. Never the same character for
/// both: the game would take every ped of that model for either lead (`known`, the model's record
/// lent to both). Lucia's choice is kept and Jason is himself, said in the log.
pub fn session_starts() {
    let turned = {
        let _held = TURNING.lock().unwrap_or_else(|e| e.into_inner());
        let next = NEXT.swap(0, Relaxed);
        if next != 0 {
            RESTORE.store(next == 1, Relaxed);
        }
        next
    };
    if turned != 0 {
        crate::log(&format!("menu: a session starts: the mod is {} from here on", if turned == 1 { "OFF" } else { "ON" }));
    }
    for lead in 0..LEADS {
        CHARACTER[lead].store(WANTED[lead].load(Relaxed), Relaxed);
    }
    if let Some(name) = same_for_both() {
        CHARACTER[1].store(0, Relaxed);
        crate::log(&format!("settings: {name} is chosen for both Lucia and Jason: Lucia plays as {name}, Jason is himself (one character cannot be both)"));
    }
    if let Some(name) = beside_lucia() {
        CHARACTER[1].store(0, Relaxed);
        crate::log(&format!("settings: {name} plays Jason only while Lucia is someone else too: Jason is himself (Lucia is herself)"));
    }
}

/// The name of the one chosen for Jason, if it is one of `roster::NOT_WITH_LUCIA` and Lucia is
/// herself: Jason's place is her partner.
fn beside_lucia() -> Option<&'static str> {
    beside(character(0), character(1))
}

fn beside(hers: &Character, his: &'static Character) -> Option<&'static str> {
    (hers.key == 0 && his.key != 0 && crate::roster::not_with_lucia(his.id)).then_some(his.name)
}

#[cfg(test)]
mod beside_tests {
    use super::*;

    /// Lucia's father plays Jason only while Lucia is someone else too.
    #[test]
    fn not_beside_lucia() {
        let find = |lead: usize, id: &str| roster(lead).iter().find(|c| c.id == id).unwrap();
        let dad = find(1, "lucia_dad");
        assert_eq!(beside(find(0, "lucia"), dad), Some(dad.name));
        assert_eq!(beside(find(0, "mandy"), dad), None);
        assert_eq!(beside(find(0, "mia"), dad), None);
        assert_eq!(beside(find(0, "lucia"), find(1, "cal")), None);
        assert_eq!(beside(find(0, "lucia"), find(1, "jason")), None);
    }
}

/// The name of the character both leads are to play as, if they are.
fn same_for_both() -> Option<&'static str> {
    let (hers, his) = (character(0), character(1));
    (hers.key != 0 && hers.key == his.key).then_some(hers.name)
}

fn wanted(lead: usize) -> &'static Character {
    &roster(lead)[WANTED[lead].load(Relaxed).min(roster(lead).len() - 1)]
}

static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// On unless the file says off: Lucia's 2 (the wardrobe's things go on, an outfit made for
/// Lucia herself does not), Jason's 1.
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static RESTORE: AtomicBool = AtomicBool::new(false);
/// "Uninstall" pressed in the menu (`removal`): off (1) or on (2) from the next load, and so in the file already.
static NEXT: AtomicU8 = AtomicU8::new(0);
/// Held while the two change together: the file is read on the mod's thread, a session starts on the game's.
static TURNING: Mutex<()> = Mutex::new(());

/// What the file says of the mod: whether it is off now, and what still waits for a load.
fn mod_read(off: bool, restore: bool, next: u8) -> (bool, u8) {
    match (next, off) {
        (1, true) | (2, false) => (restore, next),
        // Changed by hand since: as the file says, at once.
        _ => (off, 0),
    }
}

/// Whether the file is to say that the mod is off.
fn off_in_file() -> bool {
    match NEXT.load(Relaxed) {
        1 => true,
        2 => false,
        _ => restore(),
    }
}

/// What waits for a load once the mod is to be `on`, `restore` as it is now (0: it is so already).
fn next_of(on: bool, restore: bool) -> u8 {
    if restore != on { 0 } else { 1 + u8::from(on) }
}

/// The mod off, or on again, from the next load. Called with [`FILE`] held, right after the file was read.
fn turn_mod(on: bool) {
    {
        let _held = TURNING.lock().unwrap_or_else(|e| e.into_inner());
        NEXT.store(next_of(on, restore()), Relaxed);
    }
    let saved = save_soon();
    crate::log(&format!("menu: {} pressed: the mod is {} from the next load on{}", if on { "Turn the Mod On Again" } else { "Uninstall" }, if on { "ON" } else { "OFF" }, if saved { "" } else { ", but protagonist-swap.ini could not be written: it stays as the file says" }));
    if !saved {
        crate::removal::tell(crate::removal::Notice::NotWritten);
    }
}
/// "Swap places" (alpha 1.3): the character a lead plays as is shown as that lead wherever the
/// game has them, so that no scene shows the same character twice. On by default in the
/// Mandy-only build (Mandy's own story scenes show Lucia in her place).
static PLACES: AtomicBool = AtomicBool::new(true);
/// "Lucia's clothes" (Mandy Love): an outfit of Lucia's own is put on Mandy's body, clothes
/// only, while the wardrobe is on (`wears::Lead::clothes_merged`). On unless the file says off.
static LUCIA_CLOTHES: AtomicBool = AtomicBool::new(true);

/// Lucia's hairstyles, hair colours and make-up (the salon's, the mirror's, and on Mandy the story's) on the
/// character too (`style`). Off: the character's own. On unless the file says off.
static LUCIA_HAIR: AtomicBool = AtomicBool::new(true);
/// The barber's hairstyles and beards (the mirror's too) on the man in Jason's place.
static JASON_HAIR: AtomicBool = AtomicBool::new(true);

/// While Lucia is built from the character's own model, the game takes that model for a lead's
/// (`known`): what it needs to let her speak. On unless the file says off.
static LUCIA_KNOWN: AtomicBool = AtomicBool::new(true);

pub fn lucia_known() -> bool {
    LUCIA_KNOWN.load(Relaxed)
}

/// More words of Lucia's record that can be lent to the character's, for trials: none unless the
/// file names them. `+0x128` is the set of face gestures, `+0x11c` default or defaultplayer,
/// `+0x110`, `+0x114` and `+0x118` hold the name `lucia`, `+0x10c` is not known.
pub const MORE: [usize; 6] = [0x10c, 0x110, 0x114, 0x118, 0x11c, 0x128];
static LUCIA_MORE: AtomicUsize = AtomicUsize::new(0);

/// Words of those always lent that are not, for trials: none unless the file names them. What each one
/// is, from the game's character metadata (2026-12-16): `+0x228` the motion task data (`player_zero`,
/// Mandy's `standard_ped`), `+0x11c` the task data (`defaultplayer`, `default`), `+0x110`, `+0x114` and
/// `+0x118` sets of her own (`lucia`, Mandy's `gen_female` and another), `+0x10c` one of her own not named.
static LUCIA_SKIP: Mutex<Vec<usize>> = Mutex::new(Vec::new());

pub fn lucia_skip(off: usize) -> bool {
    LUCIA_SKIP.lock().is_ok_and(|s| s.contains(&off))
}

fn skip_text() -> String {
    let all: Vec<String> = LUCIA_SKIP.lock().map(|s| s.iter().map(|o| format!("{o:x}")).collect()).unwrap_or_default();
    if all.is_empty() { "none".into() } else { all.join(" ") }
}

pub fn lucia_more() -> impl Iterator<Item = usize> {
    let chosen = LUCIA_MORE.load(Relaxed);
    MORE.into_iter().enumerate().filter(move |(i, _)| chosen & (1 << i) != 0).map(|(_, off)| off)
}

fn more_of(text: &str) -> usize {
    text.split([' ', ',']).filter_map(|w| usize::from_str_radix(w.trim_start_matches("0x"), 16).ok()).filter_map(|off| MORE.iter().position(|m| *m == off)).fold(0, |all, i| all | 1 << i)
}

fn more_text() -> String {
    let all: Vec<String> = lucia_more().map(|off| format!("{off:x}")).collect();
    if all.is_empty() { "none".into() } else { all.join(" ") }
}

/// 1.3.5: with the two changed over (`swap_places`), whether the map shows the character's letter for
/// Lucia's, and whether the names change places. Asked for on the mod's page: some want only the looks.
static MAP_LETTER: AtomicBool = AtomicBool::new(true);
static NAMES: AtomicBool = AtomicBool::new(true);

/// 1.3.5: on, Lucia's ankle monitor goes by the story; off, it is left out of every outfit.
static ANKLE_MONITOR: AtomicBool = AtomicBool::new(true);

pub fn ankle_monitor() -> bool {
    ANKLE_MONITOR.load(Relaxed)
}

/// On, the game's exercise shows on whoever is in Lucia's place and in Jason's (`fitness`).
static FITNESS: AtomicBool = AtomicBool::new(true);

pub fn fitness() -> bool {
    FITNESS.load(Relaxed)
}

/// For the tests of `fitness`.
#[cfg(test)]
pub fn set_fitness(on: bool) {
    FITNESS.store(on, Relaxed);
}

/// The characters' own animations (`anim`), for both leads: the switch of the page and, in the file only,
/// each part of it.
static ANIM_OWN: AtomicBool = AtomicBool::new(true);
static ANIM_WALK: AtomicBool = AtomicBool::new(true);
static ANIM_MOODS: AtomicBool = AtomicBool::new(true);
static ANIM_WATER: AtomicBool = AtomicBool::new(true);
static ANIM_EXTRA: AtomicBool = AtomicBool::new(true);
static ANIM_SPECIAL: AtomicBool = AtomicBool::new(true);
static ANIM_BUILD: AtomicBool = AtomicBool::new(true);
/// Off until seen in the game. Not the older `anim_gestures`, which is ignored: a file that has that one on
/// was written before their reactions were left out.
static ANIM_OWN_GESTURES: AtomicBool = AtomicBool::new(false);
/// Which of the walks of the character's draw (14 for most women, 13 for most men): 0 their own, else 1 to
/// 14; past their last one, that one.
static ANIM_WALK_STYLE: AtomicU8 = AtomicU8::new(0);

pub fn anim_own() -> bool {
    ANIM_OWN.load(Relaxed)
}
pub fn anim_walk() -> bool {
    ANIM_WALK.load(Relaxed)
}
pub fn anim_moods() -> bool {
    ANIM_MOODS.load(Relaxed)
}
pub fn anim_water() -> bool {
    ANIM_WATER.load(Relaxed)
}
pub fn anim_extra() -> bool {
    ANIM_EXTRA.load(Relaxed)
}
pub fn anim_own_gestures() -> bool {
    ANIM_OWN_GESTURES.load(Relaxed)
}
pub fn anim_build() -> bool {
    ANIM_BUILD.load(Relaxed)
}
pub fn anim_special() -> bool {
    ANIM_SPECIAL.load(Relaxed)
}
pub fn anim_walk_style() -> usize {
    ANIM_WALK_STYLE.load(Relaxed) as usize
}

fn style_text(style: usize) -> String {
    if style == 0 { "auto".into() } else { format!("{style:02}") }
}

/// `auto`, or 1 to 14 (`03` as well).
fn style_of(text: &str) -> Option<u8> {
    match text {
        "auto" | "0" => Some(0),
        n => n.parse::<u8>().ok().filter(|n| (1..=14).contains(n)),
    }
}

pub fn map_letter() -> bool {
    MAP_LETTER.load(Relaxed)
}
pub fn names() -> bool {
    NAMES.load(Relaxed)
}

pub fn lucia_hair() -> bool {
    LUCIA_HAIR.load(Relaxed)
}
/// The same of the barber's hairstyles and beards on who is in Jason's place.
pub fn jason_hair() -> bool {
    JASON_HAIR.load(Relaxed)
}
pub fn lucia_clothes() -> bool {
    LUCIA_CLOTHES.load(Relaxed)
}
/// Whether Lucia has ever played as another character with this settings file. Only then does
/// the mod give her her own look back when she is herself again (`wears::Lead::worn`, "the way
/// back"). Before alpha 1.3.1 that ran for everyone, also with nothing chosen yet: a report of
/// 2026-12-06 (alpha 1.2 and 1.3, another build of the runtime, nobody chosen) crashed at every
/// load right after the mod had read an outfit of Lucia's own with only her head in it, which
/// that rule took for one made as another character.
static SWAPPED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Held while the file is read or written, so that a read never puts back what the menu has
/// just changed.
static FILE: Mutex<()> = Mutex::new(());

pub fn character_index(lead: usize) -> usize {
    #[cfg(test)]
    if let Some(id) = PICKED.with(|p| p.get()[lead]) {
        return roster(lead).iter().position(|c| c.id == id).unwrap();
    }
    CHARACTER[lead].load(Relaxed).min(roster(lead).len() - 1)
}

pub fn character(lead: usize) -> &'static Character {
    &roster(lead)[character_index(lead)]
}

pub fn look(lead: usize) -> usize {
    LOOK[lead].load(Relaxed)
}

/// Whether the game's own composed outfits (its wardrobe, barber, shops, a save's) go on a
/// lead who wears a character. AUTO is Lucia's only; for Jason it counts as ON.
pub fn wardrobe(lead: usize) -> Wardrobe {
    match WARDROBE[lead].load(Relaxed) {
        1 => Wardrobe::On,
        2 => Wardrobe::Auto,
        _ => Wardrobe::Off,
    }
}

/// The mod off: nobody is dressed in another look, and Lucia gets her own look back.
pub fn restore() -> bool {
    RESTORE.load(Relaxed)
}

/// Whether a lead has ever played as another character (see [`SWAPPED`]).
pub fn swapped(lead: usize) -> bool {
    SWAPPED[lead].load(Relaxed)
}

/// Whether the character a lead plays as is shown as that lead (the two swap places).
pub fn swap_places() -> bool {
    PLACES.load(Relaxed)
}

const HEAD: &str = "\
; ReCast, from the Protagonist Swap mod. Its menu (F3 in the game) writes here too. Read again every second while the game runs: edit, save, it applies.
; mod: on, or off (both leads as the game has them). Before removing the mod, press Uninstall in its menu: see Removing the mod in the README.
; lucia: mandy, vicki, valentina, andrea, nicole, petra, kat, roxy, baeluxe, selina, any other story character's id (as the menu names it), or lucia (herself), applied at the next load.   lucia_look: Mandy's outfit, from 0 (she has 9).
; wardrobe: off (always the look above) or on (the game's wardrobe, barber and shops on Mandy).
; lucia_clothes: on, Lucia's own outfits (the save's, the story's) go on Mandy's body, clothes only (needs wardrobe = on); off, Mandy's own outfit in their place.
; lucia_hair: on, hairstyles, hair colours and make-up of the salon and the mirror go on who plays Lucia, and the story's on Mandy alone; off, her own hair and make-up come back at the next change of clothes or load.
; jason: cal, raul, boobie, drequan, any other story character's id (as the menu names it), or jason (himself), applied at the next load. Never the same one as Lucia's.   jason_look: that one's outfit, from 0.   jason_wardrobe: on, Jason's own outfits go on them; off, always their own.
; jason_hair: on, hairstyles, hair colours and beards of the barber and the mirror go on that man, not those the story's outfits come with (needs jason_wardrobe = on and jason_model = theirs); off, his own hair and beard come back at the next change of clothes or load.
; swap_places: on, the characters played and the two leads change places: in the story (no doubles in scenes), in their names and in the phone; off, as the game has them.
; map_letter: on, the map has the letter of who plays Lucia or Jason (Mandy's M, Cal's C), the game's or, with the menu's script, ours; off, Lucia's L and Jason's J stay (needs swap_places = on to matter).
; names: on, those who play Lucia and Jason change names with them; off, the game's own names stay (needs swap_places = on to matter).
; lucia_body: theirs, Lucia is built from Mandy's own model (her face and its animation), applied at the next load; own, Lucia's model in Mandy's look. jason_model: the same for Jason.
; lucia_known: on, while she has Mandy's own model the game takes that model for Lucia's (her speech needs it); off, as before. Applied at the next load.
; lucia_more: none. Trials only: one more word of Lucia's record for Mandy's (128), applied at the next load.
; lucia_skip: none. Trials only: words of Lucia's record not lent, applied at the next load (10c, 110 114 118, 11c, 228: see the log).
; menu_seq: kept by the mod; leave it as it is.
; ankle_monitor: on, Lucia's ankle monitor shows while the story has her in it (the first chapter); off, never. Applied at the next change of clothes or load; turned on again, it comes back with the next outfit the story gives her.
; anim_own: on, the character in Lucia's place and the one in Jason's move with their own animations through a copy of that lead's movement group, only for bodies with the character's model (not the story's own shown as the lead); off, they move as the lead. Not for a man as Lucia or a woman as Jason (see the log). Each part, for both, while anim_own is on:
; anim_walk: walking, running and standing (Normal), heels and stairs. anim_walk_style: auto (each character's own walk, always the same; Mandy's is the one the game draws) or 01 to 14 (most men have 13; a character of a smaller group has fewer, and one with a walk of their own that one alone).
; anim_build: on, those of a thin, heavy or muscular build walk as the game has people of that build walk (with anim_walk = on and anim_walk_style = auto); off, by their group alone.
; anim_own_gestures: off. On, those with a set of gestures of their own (184 of the 308) move their hands by it when they talk, without its startled and annoyed reactions; the others keep Lucia's or Jason's. Not seen in the game yet.
; anim_moods: the moods casual, excited, brave and on_edge. anim_water: the nine of wading. anim_extra: stealth, cautious, injured and the end of a vault.
; fitness: on, whoever is in Lucia's place or in Jason's shows that lead's exercise in the game (relief, muscle and weight), grown from their own shape; off, their own shape alone.
; anim_special: on, their walk (or their heels, or the indoor walk) in the slots where the lead has walks of their own (14 of Lucia's, 9 of Jason's): talking, relaxed, beside a partner, sexy, indoors. Needs anim_walk = on.
; lucia_was_swapped, jason_was_swapped: kept by the mod (yes once that lead has played as someone else: only then is their own look given back).
";

pub fn file() -> Option<PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap.ini"))
}

fn text_now() -> String {
    let head: String = HEAD.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\nlucia_clothes = {}\r\nlucia_hair = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\njason_hair = {}\r\nswap_places = {}\r\nmap_letter = {}\r\nnames = {}\r\nankle_monitor = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_body = {}\r\njason_model = {}\r\nlucia_known = {}\r\nlucia_more = {}\r\nlucia_skip = {}\r\nmenu_seq = {}\r\nanim_own = {}\r\nanim_walk = {}\r\nanim_walk_style = {}\r\nanim_moods = {}\r\nanim_water = {}\r\nanim_extra = {}\r\nanim_special = {}\r\nanim_build = {}\r\nanim_own_gestures = {}\r\nfitness = {}\r\n",
        if off_in_file() { "off" } else { "on" },
        wanted(0).id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        if lucia_clothes() { "on" } else { "off" },
        if lucia_hair() { "on" } else { "off" },
        wanted(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if jason_hair() { "on" } else { "off" },
        if swap_places() { "on" } else { "off" },
        if map_letter() { "on" } else { "off" },
        if names() { "on" } else { "off" },
        if ankle_monitor() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        body_text(0),
        body_text(1),
        if lucia_known() { "on" } else { "off" },
        more_text(),
        skip_text(),
        MENU_SEQ.load(Relaxed),
        if anim_own() { "on" } else { "off" },
        if anim_walk() { "on" } else { "off" },
        style_text(anim_walk_style()),
        if anim_moods() { "on" } else { "off" },
        if anim_water() { "on" } else { "off" },
        if anim_extra() { "on" } else { "off" },
        if anim_special() { "on" } else { "off" },
        if anim_build() { "on" } else { "off" },
        if anim_own_gestures() { "on" } else { "off" },
        if fitness() { "on" } else { "off" },
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, Lucia as {} (from the next load: {}) look {}, wardrobe {:?}, Lucia's clothes {}, hair and make-up {}, known as Lucia {}, more words {}, words not lent {}, Jason as {} (from the next load: {}) look {}, wardrobe {:?}, hair and beard {}, swap places {}, map letter {}, names {}, ankle monitor {}, own animations {} (walk {} style {}, moods {}, water {}, extra {}, special walks {}, by build {}, gestures {}), training shows {}",
        if restore() { "OFF" } else { "ON" },
        character(0).name,
        wanted(0).name,
        look(0),
        wardrobe(0),
        if lucia_clothes() { "ON" } else { "OFF" },
        if lucia_hair() { "ON" } else { "OFF" },
        if lucia_known() { "ON" } else { "OFF" },
        more_text(),
        skip_text(),
        character(1).name,
        wanted(1).name,
        look(1),
        wardrobe(1),
        if jason_hair() { "ON" } else { "OFF" },
        if swap_places() { "ON" } else { "OFF" },
        if map_letter() { "ON" } else { "OFF" },
        if names() { "ON" } else { "OFF" },
        if ankle_monitor() { "ON" } else { "OFF" },
        if anim_own() { "ON" } else { "OFF" },
        if anim_walk() { "ON" } else { "OFF" },
        style_text(anim_walk_style()),
        if anim_moods() { "ON" } else { "OFF" },
        if anim_water() { "ON" } else { "OFF" },
        if anim_extra() { "ON" } else { "OFF" },
        if anim_special() { "ON" } else { "OFF" },
        if anim_build() { "ON" } else { "OFF" },
        if anim_own_gestures() { "ON" } else { "OFF" },
        if fitness() { "ON" } else { "OFF" }
    )
}

/// The file's text, however an editor saved it: UTF-8 with or without its mark, UTF-16, or another code page (only
/// the notes have letters that differ there).
fn text_of(bytes: &[u8]) -> String {
    let wide = |of: fn([u8; 2]) -> u16| String::from_utf16_lossy(&bytes[2..].chunks_exact(2).map(|c| of([c[0], c[1]])).collect::<Vec<_>>());
    match bytes {
        [0xff, 0xfe, ..] => wide(u16::from_le_bytes),
        [0xfe, 0xff, ..] => wide(u16::from_be_bytes),
        _ => String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).into_owned(),
    }
}

#[cfg(test)]
#[test]
fn a_file_saved_by_any_editor() {
    let text = "; así\r\nmod = off\r\nlucia = kat\r\n";
    let utf16 = |mark: [u8; 2], of: fn(u16) -> [u8; 2]| mark.into_iter().chain(text.encode_utf16().flat_map(of)).collect::<Vec<u8>>();
    for bytes in [text.as_bytes().to_vec(), [b"\xef\xbb\xbf", text.as_bytes()].concat(), utf16([0xff, 0xfe], u16::to_le_bytes), utf16([0xfe, 0xff], u16::to_be_bytes)] {
        assert_eq!(text_of(&bytes), text);
    }
    assert!(text_of(b"; as\xed\r\nmod = off\r\n").lines().any(|l| l == "mod = off") && text_of(b"").is_empty() && text_of(&[0xff, 0xfe, 0x6d]).is_empty());
}

/// Reads the file (writing one if there is none). Returns a line for the log when something
/// changed.
pub fn reload() -> Option<String> {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = file()?;
    if !path.exists() {
        let _ = std::fs::write(&path, text_now());
    }
    let text = text_of(&std::fs::read(&path).ok()?);
    let before = summary();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        let number = v.parse::<usize>().ok().filter(|n| *n < 64);
        let named = |lead: usize| placed(lead, &v);
        match k.as_str() {
            "mod" => {
                let _held = TURNING.lock().unwrap_or_else(|e| e.into_inner());
                let (off, next) = mod_read(matches!(v.as_str(), "off" | "0"), restore(), NEXT.load(Relaxed));
                RESTORE.store(off, Relaxed);
                NEXT.store(next, Relaxed);
            }
            "wardrobe" | "lucia_wardrobe" => WARDROBE[0].store(
                match v.as_str() {
                    // "on" is what "auto" was (and "auto" is still read): the menu has
                    // only OFF and ON for Lucia since 0.6.0.
                    "on" | "1" | "auto" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "jason_wardrobe" => WARDROBE[1].store(if matches!(v.as_str(), "off" | "0") { 0 } else { 1 }, Relaxed),
            "swap_places" => PLACES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "map_letter" => MAP_LETTER.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "ankle_monitor" => ANKLE_MONITOR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "names" => NAMES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_clothes" => LUCIA_CLOTHES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "menu_seq" => MENU_SEQ.store(v.parse().unwrap_or(0), Relaxed),
            "lucia_hair" => LUCIA_HAIR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "jason_hair" => JASON_HAIR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_known" => LUCIA_KNOWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_own" => ANIM_OWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_walk" => ANIM_WALK.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_moods" => ANIM_MOODS.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_water" => ANIM_WATER.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_extra" => ANIM_EXTRA.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_special" => ANIM_SPECIAL.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_build" => ANIM_BUILD.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_own_gestures" => ANIM_OWN_GESTURES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "fitness" => FITNESS.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_walk_style" => {
                if let Some(n) = style_of(&v) {
                    ANIM_WALK_STYLE.store(n, Relaxed);
                }
            }
            "lucia_more" => LUCIA_MORE.store(more_of(&v), Relaxed),
            "lucia_skip" => {
                if let Ok(mut skip) = LUCIA_SKIP.lock() {
                    *skip = v.split([' ', ',']).filter_map(|w| usize::from_str_radix(w.trim_start_matches("0x"), 16).ok()).filter(|o| *o > 0 && *o < 0x2a0).collect();
                }
            }
            "lucia_body" => BODY[0].store(v == "theirs", Relaxed),
            "jason_model" => BODY[1].store(v == "theirs", Relaxed),
            "lucia_was_swapped" => {
                // Never taken back by the file: once yes, yes.
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[0].store(true, Relaxed);
                }
            }
            "jason_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[1].store(true, Relaxed);
                }
            }
            // `look` is alpha 4.0's name for Lucia's.
            "look" | "lucia_look" => {
                if let Some(n) = number {
                    LOOK[0].store(n, Relaxed);
                }
            }
            "jason_look" => {
                if let Some(n) = number {
                    LOOK[1].store(n, Relaxed);
                }
            }
            "lucia" => {
                if let Some(i) = named(0) {
                    WANTED[0].store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = named(1) {
                    WANTED[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    // What was chosen in the menu since: taken over the file's, and written in it.
    // (Not read, as while VISE puts it in place: the next second has it.)
    if let Some(chosen) = crate::menu::read() {
        let seen = REDRESS_SEEN.swap(chosen.redress, Relaxed);
        if seen != u64::MAX && chosen.redress != seen {
            REDRESS.iter().for_each(|r| r.store(true, Relaxed));
        }
        if chosen.seq != 0 && chosen.seq != MENU_SEQ.load(Relaxed) {
            MENU_SEQ.store(chosen.seq, Relaxed);
            if let Some(i) = chosen.partner.and_then(|who| placed(0, &who)) {
                WANTED[0].store(i, Relaxed);
            }
            if let Some(i) = chosen.jason.and_then(|who| placed(1, &who)) {
                WANTED[1].store(i, Relaxed);
            }
            save();
        }
    } else if !READ.load(Relaxed) {
        REDRESS_SEEN.store(0, Relaxed);
    }
    if !READ.swap(true, Relaxed) {
        session_starts();
        // 1.3.5: a file of an earlier version gets the settings that are new.
        if lacks_new(&text) || lacks_anim(&text) {
            save();
        }
    }
    take_orders();
    take_switches();
    #[cfg(feature = "trial")]
    crate::trial::take();
    // A file of an earlier version, or one written by hand, with a character for Lucia: she has
    // played as someone else. Kept in the file from here on.
    for lead in 0..LEADS {
        if character(lead).key != 0 && !SWAPPED[lead].swap(true, Relaxed) {
            save();
        }
    }
    let after = summary();
    (after != before).then_some(after)
}

/// Whether a settings file was written before the settings new in 1.3.5.
fn lacks_new(text: &str) -> bool {
    ["map_letter", "names", "ankle_monitor"].iter().any(|k| !text.lines().any(|l| l.split(';').next().and_then(|l| l.split_once('=')).is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(k))))
}

/// Whether a settings file lacks any of the newer settings in `ANIM_KEYS`.
fn lacks_anim(text: &str) -> bool {
    ANIM_KEYS.iter().any(|k| !text.lines().any(|l| l.split(';').next().and_then(|l| l.split_once('=')).is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(k))))
}
const ANIM_KEYS: [&str; 10] = ["anim_own", "anim_walk", "anim_walk_style", "anim_moods", "anim_water", "anim_extra", "anim_special", "anim_build", "anim_own_gestures", "fitness"];

/// Ten times a second, from the mod's own thread.
pub fn resets() {
    // The resets pressed in VISE's menu since the last read: done only while the mod is on and
    // Lucia is Mandy, and never later.
    let asked = {
        let mut orders = PAGE.lock().unwrap_or_else(|e| e.into_inner());
        let now = crate::orders::page::read(orders.taken());
        orders.take(now)
    };
    if let Some((which, on)) = asked.switch {
        turn(which, on);
    }
    crate::tile::switches(names(), map_letter(), fitness(), anim_own(), off_in_file());
    crate::removal::watch();
    crate::tile::chosen([wanted(0).id, wanted(1).id], [character(0).id, character(1).id], MENU_SEQ.load(Relaxed));
    #[cfg(feature = "trial")]
    crate::trial::tell();
    if asked.any() {
        let done = asked.able(!restore(), mandy(0));
        let what = match (asked.hair, asked.outfit) {
            (true, true) => "Reset Hair and Reset Outfit",
            (true, false) => "Reset Hair",
            _ => "Reset Outfit",
        };
        crate::log(&format!("menu: {what} pressed in VISE's menu: {}", if done.any() { "done in the game's next frame" } else { "nothing done, the mod is off or Lucia is not Mandy" }));
        if done.hair {
            // The page has one reset for both.
            RESETS[0][crate::orders::HAIR].store(true, Relaxed);
            RESETS[0][crate::orders::MAKEUP].store(true, Relaxed);
        }
        if done.outfit {
            RESETS[0][crate::orders::OUTFIT].store(true, Relaxed);
        }
    }
}

/// 1.3.5: a switch turned on the page in VISE's menu: from the next frame, and kept in the file.
/// Also while the mod is off: it is only a setting.
fn turn(which: crate::orders::page::Switch, on: bool) {
    let Some((setting, what)) = setting_of(which) else { return };
    change(what, if on { "ON" } else { "OFF" }, || setting.store(on, Relaxed));
}

/// A setting changed in VISE's menu: from the next frame, and kept in the file.
fn change(what: &str, state: &str, set: impl FnOnce()) {
    // First what was written in the file since the last second, so that it is not lost.
    if let Some(line) = reload() {
        crate::log(&line);
    }
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    set();
    // Never over a file that cannot be read: what it says would be lost.
    let readable = file().is_some_and(|f| !f.exists() || std::fs::read(f).is_ok());
    let saved = readable && save_soon();
    if saved {
        crate::log(&format!("menu: {what} turned {state} in VISE's menu"));
    } else {
        crate::log(&format!("menu: {what} turned {state} in VISE's menu, but protagonist-swap.ini could not be written: it goes back to what the file says"));
    }
}

/// `save`, tried again: another program may have the file open for a moment.
fn save_soon() -> bool {
    (0..3).any(|i| {
        if i != 0 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        save()
    })
}

/// Writes the file with the current values (to a new file, then put in place, so that a read
/// never sees half of it). Called with [`FILE`] held. Whether it was written.
fn save() -> bool {
    let Some(path) = file() else { return false };
    let tmp = path.with_extension("ini.new");
    let done = std::fs::write(&tmp, text_now()).is_ok() && std::fs::rename(&tmp, &path).is_ok();
    if !done {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whose own hair and make-up the salon and the mirror offer: any woman's in Lucia's place, and any man's
    /// hair and beard in Jason's, each lead by itself.
    #[test]
    fn who_is_styled() {
        let with = |lucia, jason| {
            PICKED.with(|p| p.set([Some(lucia), Some(jason)]));
            (mandy(0), [styled(0), styled(1)])
        };
        assert_eq!(with("mandy", "jason"), (true, [true, false]));
        // Also those whose name does not tell, by the body.
        for woman in ["vicki", "kat", "iris", "yolanda", "courtney", "tal_sr", "andy"] {
            assert_eq!(with(woman, "jason"), (false, [true, false]), "{woman}");
        }
        // `everyone` says the same of all as their bodies do.
        assert!(crate::looks_women::ALL.iter().all(|l| crate::roster::kind(l.key) == Some(b'f')));
        assert!(crate::looks_men::ALL.iter().all(|l| crate::roster::kind(l.key) == Some(b'm')));
        assert!(text_now().contains("\njason_hair = on\r\n") && HEAD.contains("; jason_hair: "));
        for man in ["cal", "raul", "boobie", "drequan", "alex", "wax", "little_sal"] {
            assert_eq!(with("lucia", man), (false, [false, true]), "{man}");
            assert_eq!(with("mandy", man), (true, [true, true]), "{man}");
        }
        assert_eq!(with("kat", "cal"), (false, [true, true]));
        // Nobody changed, a man as Lucia, a woman in Jason's.
        assert_eq!(with("lucia", "jason"), (false, [false, false]));
        assert_eq!(with("lucia", "iris"), (false, [false, false]));
        assert_eq!(with("lucia", "andy"), (false, [false, false]));
        assert_eq!(with("cal", "jason"), (false, [false, false]));
        assert_eq!(with("raul", "jason"), (false, [false, false]));
        assert_eq!(with("lucia", "courtney"), (false, [false, false]));
        assert_eq!(with("homeowner", "jason"), (false, [false, false]));
        assert_eq!(with("lucia", "mandy"), (false, [false, false]));
        PICKED.with(|p| p.set([None; LEADS]));
    }

    /// Someone never offered, in a file or chosen in the menu before: the lead themselves, and not who it was.
    #[test]
    fn who_is_not_offered_is_nobody() {
        for (id, _) in crate::roster::EXCLUDED {
            assert_eq!([placed(0, id), placed(1, id)], [Some(0), Some(0)], "{id}");
        }
        assert!(crate::roster::excluded("rafanavarro") && (0..LEADS).all(|l| roster(l)[0].key == 0 && roster(l).len() == 309));
        assert_eq!((placed(0, "nobody"), placed(1, "")), (None, None));
        assert!(placed(0, "mandy") == Some(1) && placed(1, "cal") == Some(1));
        // Andy is a woman by her body, whatever the name says: Lucia's place, and nothing of Jason's.
        let andy = crate::everyone::ALL.iter().find(|c| c.0 == "andy").unwrap();
        assert!(andy.3 == b'f' && crate::looks::of(0, andy.2).is_some() && crate::looks::of(1, andy.2).is_none());
    }

    /// "Uninstall" waits for a load with the file already off, and what is written by hand meanwhile holds at once.
    #[test]
    fn the_mod_goes_off_at_the_next_load() {
        // On, and pressed: off at the next load; pressed again before it: nothing waits.
        assert_eq!((next_of(false, false), next_of(true, false)), (1, 0));
        assert_eq!((next_of(true, true), next_of(false, true)), (2, 0));
        for (on, restore, next) in [(false, false, 1), (true, true, 2)] {
            // The file as the button left it: as before until the load.
            assert_eq!(mod_read(!on, restore, next), (restore, next));
            assert_eq!(mod_read(on, restore, next), (on, 0));
        }
        assert_eq!((mod_read(true, false, 0), mod_read(false, true, 0)), ((true, 0), (false, 0)));
        assert!(text_now().contains("\r\nmod = on\r\n"));
    }

    /// 1.3.5: only a file without the new settings is written again; a comment that names them is none.
    #[test]
    fn an_older_file_gets_the_new_settings() {
        assert!(lacks_new("; names: on\r\nmod = on\r\nswap_places = on\r\n"));
        assert!(lacks_new("map_letter = off\r\n"));
        assert!(!lacks_new("map_letter = off\r\n Names = on ; as it was\r\nankle_monitor = on\r\n"));
        assert!(!lacks_new(&text_now()));
    }

    /// 1.4.0: a file without the animations' settings gets them; the walk is read and written back
    /// the same.
    #[test]
    fn the_animations_settings() {
        assert!(lacks_anim("mod = on\r\nmap_letter = off\r\nnames = on\r\nankle_monitor = on\r\n"));
        assert!(lacks_anim("; anim_own: on\r\nanim_own = on\r\n"));
        assert!(!lacks_anim(&text_now()));
        for key in ANIM_KEYS {
            assert!(HEAD.contains(&format!("; {key}")) || HEAD.contains(&format!(" {key}:")), "{key}");
        }
        assert_eq!(style_of("auto"), Some(0));
        assert_eq!(style_of("03"), Some(3));
        assert_eq!(style_of("14"), Some(14));
        assert_eq!(style_of("15"), None);
        assert_eq!(style_of("0x"), None);
        for n in 0..=14 {
            assert_eq!(style_of(&style_text(n)), Some(n as u8));
        }
        // The defaults: all on but the gestures.
        assert!(anim_own() && anim_walk() && anim_moods() && anim_water() && anim_extra() && anim_special() && anim_build() && !anim_own_gestures() && anim_walk_style() == 0);
        let text = text_now();
        for line in ["anim_own = on", "anim_walk = on", "anim_walk_style = auto", "anim_moods = on", "anim_water = on", "anim_extra = on", "anim_special = on", "anim_build = on", "anim_own_gestures = off"] {
            assert!(text.contains(line), "{line}");
        }
        assert!(!text.contains("anim_gestures"));
        // An older file with the gestures on: they stay off, and the file needs nothing new.
        let old = text.clone() + "anim_gestures = on\r\n";
        assert!(!lacks_anim(&old));
        assert!(!anim_own_gestures());
    }
}
