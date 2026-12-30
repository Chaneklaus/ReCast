//! The mod's own menu under PengVIn (`pengvin`), for Linux: VISE's menu on Windows (`menu/recast.luau`) has nobody
//! to draw it there. The same tabs, rows, words, keys and look, drawn with PengVIn's overlay and worked from
//! its keys and pads. What is chosen and pressed is kept in memory and read where the menu's file is read on
//! Windows (`menu::read`, `orders::read`), so all that comes after is the same.
//!
//! Three threads come in here: the input's (`key`, `mouse`, `pad`), the picture's (`draw`) and the mod's own
//! (`step`, `told`, `said`, `switches`). Each holds the menu for as long as its own work lasts, and no file is
//! read or written but on the mod's own.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use crate::menu::Chosen;
use crate::orders::{switches::Turned, Counts, HAIR, MAKEUP, OUTFIT};
use crate::pengvin::{Overlay, Pad, Utf8};
use crate::roster;
use crate::settings::LEADS;

const LUCIA: usize = 0;
const JASON: usize = 1;
/// As the menu's file names the leads themselves, and as they are shown.
const OWN: [&str; LEADS] = ["lucia", "jason"];
const NAMES: [&str; LEADS] = ["Lucia", "Jason"];
const TABS: [&str; 3] = ["JASON", "LUCIA", "OPTIONS"];

/// Whose place a tab is for; none on Options.
fn lead_of(tab: usize) -> Option<usize> {
    [Some(JASON), Some(LUCIA), None].get(tab).copied().flatten()
}

#[derive(Debug)]
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    woman: bool,
    /// The name as the search looks at it.
    plain: String,
}

/// Everyone offered, in the order of the Windows menu (a test holds this list against that one).
pub fn everyone() -> &'static [Character] {
    static ALL: OnceLock<Vec<Character>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<Character> = roster::offered()
            .map(|c| {
                // Two are named otherwise there.
                let name = match c.0 {
                    "lucia_dad" => "Lucia's Dad",
                    "boobie" => "Boobie",
                    _ => c.1,
                };
                Character { id: c.0, name, woman: c.3 == b'f', plain: plain(name) }
            })
            .collect();
        all.sort_by_cached_key(|c| (c.name.to_lowercase(), c.id));
        all
    })
}

fn character(id: &str) -> Option<(usize, &'static Character)> {
    everyone().iter().enumerate().find(|c| c.1.id == id)
}

/// Small letters without their accents.
fn plain(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'à'..='å' => 'a',
            'ç' => 'c',
            'è'..='ë' => 'e',
            'ì'..='ï' => 'i',
            'ñ' => 'n',
            'ò'..='ö' => 'o',
            'ù'..='ü' => 'u',
            'ý' | 'ÿ' => 'y',
            '’' => '\'',
            c => c,
        })
        .collect()
}

/// Capitals, without accents as the Windows menu has them.
fn caps(text: &str) -> String {
    plain(text).to_uppercase()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Who is played as now.
    Now,
    Search,
    Clear,
    Head(&'static str, usize),
    Nobody,
    /// A character of `everyone`; whether among the favorites.
    One(usize, bool),
    Option(Setting),
}

impl Row {
    fn stops(self) -> bool {
        !matches!(self, Row::Head(..) | Row::Nobody)
    }
}

/// The rows of Options. A switch by its place in `orders::switches::ALL`.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Setting {
    Redress,
    Reset(usize),
    Switch(usize),
}
const THE_MOD: usize = 4;
const SETTINGS: [Setting; 9] = [
    Setting::Redress,
    Setting::Reset(HAIR),
    Setting::Reset(MAKEUP),
    Setting::Reset(OUTFIT),
    Setting::Switch(2),
    Setting::Switch(3),
    Setting::Switch(1),
    Setting::Switch(0),
    Setting::Switch(THE_MOD),
];

/// Each reset's title, what it is of and what it does.
const RESETS: [(&str, &str, &str); 3] = [
    ("Reset Hair", "hair", "Puts back their own hairstyle, hair colour, brows and beard. A new one goes on as usual."),
    ("Reset Make-up", "make-up", "Puts back their own make-up. A new one goes on as usual."),
    ("Reset Outfit", "outfit", "Puts back their own outfit; hair and make-up stay. New clothes go on as usual."),
];

/// What the buttons of the Windows menu do here too.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Back,
    Alt,
    Extra,
    TabLeft,
    TabRight,
}

/// Windows' numbers of the keys used.
mod vk {
    pub const BACK: u8 = 0x08;
    pub const RETURN: u8 = 0x0D;
    pub const ESCAPE: u8 = 0x1B;
    pub const SPACE: u8 = 0x20;
    pub const LEFT: u8 = 0x25;
    pub const UP: u8 = 0x26;
    pub const RIGHT: u8 = 0x27;
    pub const DOWN: u8 = 0x28;
    pub const F3: u8 = 0x72;
}

fn act_of(key: u8) -> Option<Act> {
    Some(match key {
        vk::UP => Act::Up,
        vk::DOWN => Act::Down,
        vk::LEFT => Act::Left,
        vk::RIGHT => Act::Right,
        vk::RETURN => Act::Accept,
        vk::BACK | vk::ESCAPE => Act::Back,
        vk::SPACE => Act::Alt,
        b'F' => Act::Extra,
        b'Q' => Act::TabLeft,
        b'E' => Act::TabRight,
        _ => return None,
    })
}

/// What a key writes in the search.
fn letter_of(key: u8) -> Option<char> {
    Some(match key {
        b'A'..=b'Z' => (key as char).to_ascii_lowercase(),
        b'0'..=b'9' => key as char,
        0x60..=0x69 => (key - 0x60 + b'0') as char,
        vk::SPACE => ' ',
        0xBC => ',',
        0xBD | 0x6D => '-',
        0xBE | 0x6E => '.',
        0xDE => '\'',
        _ => return None,
    })
}

/// PengVIn's bits of a pad's buttons.
mod pad {
    pub const MENU: u32 = 1;
    pub const A: u32 = 1 << 2;
    pub const B: u32 = 1 << 3;
    pub const X: u32 = 1 << 4;
    pub const Y: u32 = 1 << 5;
    pub const UP: u32 = 1 << 6;
    pub const DOWN: u32 = 1 << 7;
    pub const LEFT: u32 = 1 << 8;
    pub const RIGHT: u32 = 1 << 9;
    pub const LB: u32 = 1 << 10;
    pub const RB: u32 = 1 << 11;
}
const PAD_ACTS: [(u32, Act); 10] = [
    (pad::UP, Act::Up),
    (pad::DOWN, Act::Down),
    (pad::LEFT, Act::Left),
    (pad::RIGHT, Act::Right),
    (pad::A, Act::Accept),
    (pad::B, Act::Back),
    (pad::X, Act::Alt),
    (pad::Y, Act::Extra),
    (pad::LB, Act::TabLeft),
    (pad::RB, Act::TabRight),
];

/// The letters offered to a pad, and under them the space, the way back and the end.
const LETTERS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl'", "zxcvbnm,.-"];
const UNDER: [(&str, usize); 3] = [("Space", 4), ("Delete", 3), ("Done", 3)];
const MOST_LETTERS: usize = 24;

/// How long a direction is held before it repeats, and how often then: the Windows menu's times.
const REPEAT_FIRST: Duration = Duration::from_millis(380);
const REPEAT_NEXT: Duration = Duration::from_millis(85);
const REPEAT_FAST: Duration = Duration::from_millis(45);
const FAST_AFTER: Duration = Duration::from_millis(1600);
/// Open and not drawn for this long: it lets go of the keys and closes.
const UNSEEN: Duration = Duration::from_secs(2);
/// A pressed switch is shown as pressed for this long at most, till the mod says the same.
const SWITCH_WAIT: Duration = Duration::from_secs(5);
/// The highlight rests this long on a row before its portrait is read.
const REST: Duration = Duration::from_millis(120);
const NOTE: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, Default)]
struct Stick {
    /// Buttons down at the last look, with the left stick's directions as the cross's.
    last: u32,
    /// Down since the menu was open: kept from the game until let go.
    hidden: u32,
    /// The same for the sticks and triggers.
    axes: bool,
    /// The direction held, when it repeats next and since when it is held.
    repeat: Option<(u32, Instant, Instant)>,
}

struct Typing {
    before: String,
    row: usize,
    col: usize,
}

enum Asks {
    Nothing,
    /// A reset of this kind for one of these leads.
    Reset(usize, Vec<usize>),
}

struct Alert {
    title: String,
    body: String,
    options: Vec<String>,
    cancel: Option<&'static str>,
    asks: Asks,
}

/// A picture PengVIn has: whose, its number, and whether its size was told.
#[derive(Clone, Copy)]
struct Shown {
    id: &'static str,
    key: u64,
    sure: bool,
}

/// The one portrait: whose is wanted, what was read of it and what PengVIn has.
#[derive(Default)]
struct Portrait {
    want: Option<(&'static str, Instant)>,
    /// `None`: no file, or not a picture.
    read: Option<(&'static str, Option<Vec<u8>>)>,
    shown: Option<Shown>,
}

pub struct Menu {
    open: bool,
    since: Option<Instant>,
    tab: usize,
    selected: [usize; 3],
    first: [usize; 3],
    rows: [Vec<Row>; 3],
    filter: [String; LEADS],
    typing: Option<Typing>,
    alert: Option<Alert>,
    note: Option<(String, Instant)>,
    favorites: Vec<&'static str>,
    favorites_changed: bool,
    // What is chosen and pressed, as the menu's file has it on Windows.
    mine: [&'static str; LEADS],
    seq: u64,
    redress: u64,
    resets: Counts,
    turned: Turned,
    pressed: [Option<(bool, Instant)>; 5],
    // What the mod says.
    who: [&'static str; LEADS],
    who_seq: u64,
    /// Who each lead is in this session, once the mod says so: whom a reset is for.
    playing: Option<[&'static str; LEADS]>,
    on: Option<[bool; 5]>,
    told: u32,
    when_opened: [&'static str; LEADS],
    // What is held.
    by_pad: bool,
    keys: [bool; 256],
    mouse: bool,
    pads: [Stick; 4],
    tab_before: usize,
    portrait: Portrait,
    faces: Vec<(u32, u32, Face)>,
}

impl Menu {
    pub fn new(favorites: &str) -> Menu {
        let mut m = Menu {
            open: false,
            since: None,
            tab: 0,
            selected: [0; 3],
            first: [0; 3],
            rows: [Vec::new(), Vec::new(), SETTINGS.map(Row::Option).to_vec()],
            filter: [String::new(), String::new()],
            typing: None,
            alert: None,
            note: None,
            favorites: favorites.split([',', '\r', '\n']).filter_map(|id| character(id.trim())).map(|c| c.1.id).collect(),
            favorites_changed: false,
            mine: OWN,
            seq: 0,
            redress: 0,
            resets: Counts::default(),
            turned: Turned::default(),
            pressed: [None; 5],
            who: OWN,
            who_seq: 0,
            playing: None,
            on: None,
            told: 0,
            when_opened: OWN,
            by_pad: false,
            keys: [false; 256],
            mouse: false,
            pads: [Stick::default(); 4],
            tab_before: 0,
            portrait: Portrait::default(),
            faces: Vec::new(),
        };
        m.list(0);
        m.list(1);
        m
    }

    /// Whether the keys are the menu's: the page, or what is asked over it or after it.
    fn busy(&self) -> bool {
        self.open || self.alert.is_some()
    }

    fn chosen(&self, lead: usize) -> &'static str {
        if self.seq > self.who_seq { self.mine[lead] } else { self.who[lead] }
    }

    fn played(&self, lead: usize) -> &'static str {
        self.playing.map_or_else(|| self.chosen(lead), |p| p[lead])
    }

    fn name_of(lead: usize, id: &str) -> &'static str {
        character(id).map_or(NAMES[lead], |c| c.1.name)
    }

    /// "Mandy (Lucia)": who plays in a lead's place.
    fn in_place(&self, lead: usize) -> String {
        format!("{} ({})", Self::name_of(lead, self.played(lead)), NAMES[lead])
    }

    fn offered(lead: usize, c: &Character) -> bool {
        c.woman == (lead == LUCIA)
    }

    /// A tab's rows anew, the highlight kept on the same one where it can be.
    fn list(&mut self, tab: usize) {
        let Some(lead) = lead_of(tab) else { return };
        let asked = plain(self.filter[lead].trim());
        let kept = self.rows[tab].get(self.selected[tab]).copied();
        let mut rows = vec![Row::Now, Row::Search];
        if asked.is_empty() {
            let mine: Vec<Row> = self.favorites.iter().filter_map(|id| character(id)).filter(|c| Self::offered(lead, c.1)).map(|c| Row::One(c.0, true)).collect();
            if !mine.is_empty() {
                rows.push(Row::Head("FAVORITES", mine.len()));
                rows.extend(mine);
            }
        } else {
            rows.push(Row::Clear);
        }
        let found: Vec<Row> = everyone()
            .iter()
            .enumerate()
            .filter(|(_, c)| Self::offered(lead, c) && (c.plain.contains(&asked) || c.id.contains(&asked)))
            .map(|(i, _)| Row::One(i, false))
            .collect();
        rows.push(Row::Head(if asked.is_empty() { "CHARACTERS" } else { "RESULTS" }, found.len()));
        if found.is_empty() {
            rows.push(Row::Nobody);
        }
        rows.extend(found);
        let at = kept.and_then(|k| rows.iter().position(|r| *r == k));
        self.selected[tab] = at.unwrap_or(if matches!(kept, Some(Row::One(_, true))) { self.selected[tab].min(rows.len() - 1) } else { 0 });
        self.rows[tab] = rows;
        if !self.row().is_some_and(Row::stops) && tab == self.tab {
            self.go(1, false);
        }
    }

    fn row(&self) -> Option<Row> {
        self.rows.get(self.tab)?.get(self.selected[self.tab]).copied()
    }

    /// The highlight up or down to the next row that takes it; round the end only on a fresh press.
    fn go(&mut self, by: isize, round: bool) {
        let rows = &self.rows[self.tab];
        let n = rows.len() as isize;
        let mut at = self.selected[self.tab] as isize;
        for _ in 0..n {
            at += by;
            if at < 0 || at >= n {
                if !round {
                    return;
                }
                at = at.rem_euclid(n);
            }
            if rows[at as usize].stops() {
                self.selected[self.tab] = at as usize;
                return;
            }
        }
    }

    fn open(&mut self, now: Instant) {
        self.open = true;
        self.since = Some(now);
        self.when_opened = [self.chosen(LUCIA), self.chosen(JASON)];
        self.note = None;
        self.list(0);
        self.list(1);
    }

    fn close(&mut self) {
        self.alert = None;
        self.done_typing(true);
        self.note = None;
        if !std::mem::replace(&mut self.open, false) {
            return;
        }
        let now = [self.chosen(LUCIA), self.chosen(JASON)];
        if now != self.when_opened && self.is_on(THE_MOD) != Some(false) {
            let body = format!("You will play as {} and {} after you save your game and load it again.", Self::name_of(JASON, now[JASON]), Self::name_of(LUCIA, now[LUCIA]));
            self.say("Save and Reload", &body);
        }
    }

    /// Nobody draws it: it must not hold the keys.
    fn unseen(&mut self, now: Instant) {
        if self.busy() && self.since.is_some_and(|t| now.duration_since(t) > UNSEEN) {
            self.close();
            self.alert = None;
        }
    }

    fn say(&mut self, title: &str, body: &str) {
        self.alert = Some(Alert { title: title.into(), body: body.into(), options: vec!["OK".into()], cancel: None, asks: Asks::Nothing });
    }

    fn note(&mut self, text: String, now: Instant) {
        self.note = Some((text, now + NOTE));
    }

    fn act(&mut self, act: Act, again: bool, now: Instant) {
        if self.alert.is_some() {
            return self.answer(act, now);
        }
        if self.typing.is_some() {
            return self.press_letter(act);
        }
        match act {
            Act::Up => self.go(-1, !again),
            Act::Down => self.go(1, !again),
            Act::TabLeft | Act::TabRight => {
                self.tab = (self.tab + if act == Act::TabLeft { 2 } else { 1 }) % 3;
                self.selected[self.tab] = 0;
                self.first[self.tab] = 0;
            }
            Act::Accept => self.press(now),
            Act::Back => self.close(),
            Act::Extra => self.favorite(now),
            Act::Left | Act::Right | Act::Alt => {}
        }
    }

    fn answer(&mut self, act: Act, now: Instant) {
        let Some(alert) = &self.alert else { return };
        let at = match act {
            Act::Accept => 0,
            Act::Alt => 1,
            Act::Back => {
                self.alert = None;
                return;
            }
            _ => return,
        };
        if at >= alert.options.len() {
            return;
        }
        let Some(Alert { asks: Asks::Reset(kind, leads), .. }) = self.alert.take() else { return };
        if let Some(&lead) = leads.get(at) {
            self.resets.0[lead][kind] += 1;
            self.note(format!("{}: {}. It shows in a moment.", RESETS[kind].0, self.in_place(lead)), now);
        }
    }

    fn press(&mut self, now: Instant) {
        let lead = lead_of(self.tab);
        match (self.row(), lead) {
            (Some(Row::Now), Some(lead)) => {
                if self.chosen(lead) == OWN[lead] {
                    self.note(format!("{} is already Default.", NAMES[lead]), now);
                } else {
                    self.pick(lead, OWN[lead], now);
                }
            }
            (Some(Row::Search), Some(lead)) => self.typing = Some(Typing { before: self.filter[lead].clone(), row: 1, col: 0 }),
            (Some(Row::Clear), Some(lead)) => {
                self.filter[lead].clear();
                self.selected[self.tab] = 1;
                self.list(self.tab);
            }
            (Some(Row::One(i, _)), Some(lead)) => {
                if let Some(c) = everyone().get(i) {
                    // As its button says: "Back to Lucia" on who is played as already.
                    self.pick(lead, if self.chosen(lead) == c.id { OWN[lead] } else { c.id }, now);
                }
            }
            (Some(Row::Option(setting)), _) => self.set(setting, now),
            _ => {}
        }
    }

    fn pick(&mut self, lead: usize, id: &'static str, now: Instant) {
        let other = 1 - lead;
        let own = id == OWN[lead];
        if !own && character(id).is_none_or(|c| !Self::offered(lead, c.1)) {
            return self.note(format!("{}'s place is for {} only.", NAMES[lead], ["women", "men"][lead]), now);
        }
        let name = Self::name_of(lead, id);
        // One character cannot take both places.
        if !own && self.chosen(other) == id {
            return self.note(format!("{name} is already chosen for {}.", NAMES[other]), now);
        }
        // Jason's place is Lucia's partner: her father plays it only while Lucia is someone else too.
        let mut both = [self.chosen(LUCIA), self.chosen(JASON)];
        both[lead] = id;
        if roster::not_with_lucia(both[JASON]) && both[LUCIA] == OWN[LUCIA] {
            let his = Self::name_of(JASON, both[JASON]);
            return self.note(
                if lead == JASON { format!("{his} can be Jason only if Lucia is someone else. Choose for Lucia first.") } else { format!("Jason is {his}: choose someone else for Jason first.") },
                now,
            );
        }
        self.mine = both;
        self.seq = self.seq.max(self.who_seq) + 1;
        self.note(format!("{}: {name}. Save your game and load it again.", NAMES[lead]), now);
    }

    fn favorite(&mut self, now: Instant) {
        let Some(Row::One(i, _)) = self.row() else { return };
        let Some(c) = everyone().get(i) else { return };
        let at = self.favorites.iter().position(|id| *id == c.id);
        match at {
            Some(at) => drop(self.favorites.remove(at)),
            None => self.favorites.push(c.id),
        }
        self.favorites_changed = true;
        self.note(format!("{} {} Favorites.", c.name, if at.is_none() { "added to" } else { "removed from" }), now);
        self.list(0);
        self.list(1);
    }

    /// The leads who play as someone else, Lucia first.
    fn swapped(&self) -> Vec<usize> {
        [LUCIA, JASON].into_iter().filter(|l| self.played(*l) != OWN[*l]).collect()
    }

    /// How a switch is, as pressed until the mod says so; `None`: not said yet.
    fn is_on(&self, which: usize) -> Option<bool> {
        self.on.map(|on| self.pressed[which].map_or(on[which], |p| p.0))
    }

    fn set(&mut self, setting: Setting, now: Instant) {
        match setting {
            Setting::Redress => {
                self.redress += 1;
                self.note("Reloading partner.".into(), now);
            }
            Setting::Reset(kind) => {
                let leads = self.swapped();
                let (title, what, _) = RESETS[kind];
                let Some(&first) = leads.first() else {
                    return self.note("Nobody to reset: Lucia and Jason are on Default.".into(), now);
                };
                let mut body = format!("Who gets their own {what} back?");
                if leads.len() == 1 {
                    body += &format!(" {} is on Default: there is nothing to reset there.", NAMES[1 - first]);
                }
                let options = leads.iter().map(|l| self.in_place(*l)).collect();
                self.alert = Some(Alert { title: title.into(), body, options, cancel: Some("Cancel"), asks: Asks::Reset(kind, leads) });
            }
            Setting::Switch(which) => {
                let Some(on) = self.is_on(which).map(|on| !on) else {
                    return self.note("The mod is not running: nothing to switch.".into(), now);
                };
                self.pressed[which] = Some((on, now + SWITCH_WAIT));
                self.turned[which] = (self.turned[which].0 + 1, Some(on));
                if which == THE_MOD {
                    self.say(if on { "Mod On" } else { "Uninstall" }, "Save your game, then load that save.");
                }
            }
        }
    }

    /// A row of Options: its name, what it does and how it is.
    fn words(&self, setting: Setting) -> (&'static str, String, Option<bool>) {
        match setting {
            Setting::Redress => ("Reload Partner", "Puts on again the clothes your partner is wearing now, for when something does not look right.".into(), None),
            Setting::Reset(kind) => {
                let who = match self.swapped()[..] {
                    [] => "Nobody to reset: Lucia and Jason are on Default.".to_string(),
                    [one] => format!("For {}.", self.in_place(one)),
                    [one, two, ..] => format!("For {} or {}.", self.in_place(one), self.in_place(two)),
                };
                (RESETS[kind].0, format!("{} {who}", RESETS[kind].2), None)
            }
            Setting::Switch(THE_MOD) if self.is_on(THE_MOD) == Some(false) => ("Turn the Mod On Again", "Your characters take Lucia's and Jason's place again from the next load.".into(), None),
            Setting::Switch(THE_MOD) => ("Uninstall", "Press this before you delete the mod: it gives Lucia and Jason their own body back.".into(), None),
            Setting::Switch(which) => {
                let (label, what) = match which {
                    2 => ("Training Shows", "On: Lucia's and Jason's exercise shows on whoever plays them. Off: their body stays as it is."),
                    3 => ("Own Animations", "On: characters with animations of their own stand, walk and run with them. Off: they move as Lucia and Jason."),
                    1 => ("Map Letter", "On: the map shows the letter of the character you play as in place of Lucia's L or Jason's J. Off: L and J stay."),
                    _ => ("Swap Names", "On: the game's texts use the name of the character you play as. Off: they say Lucia and Jason."),
                };
                (label, what.into(), self.is_on(which))
            }
        }
    }

    // The search -------------------------------------------------------------------------------------------

    fn write(&mut self, c: char) {
        let Some(lead) = lead_of(self.tab) else { return };
        let text = &mut self.filter[lead];
        if text.chars().count() >= MOST_LETTERS {
            return;
        }
        text.push(if text.is_empty() || text.ends_with(' ') { c.to_ascii_uppercase() } else { c });
        self.list(self.tab);
    }

    fn unwrite(&mut self) {
        let Some(lead) = lead_of(self.tab) else { return };
        self.filter[lead].pop();
        self.list(self.tab);
    }

    fn done_typing(&mut self, keep: bool) {
        let Some(typing) = self.typing.take() else { return };
        let Some(lead) = lead_of(self.tab) else { return };
        self.filter[lead] = if keep { self.filter[lead].trim().to_string() } else { typing.before };
        self.list(self.tab);
    }

    /// The pad on the letters.
    fn press_letter(&mut self, act: Act) {
        let Some(Typing { row, col, .. }) = &mut self.typing else { return };
        let under = *row == LETTERS.len();
        let wide = if under { UNDER.len() } else { 10 };
        // Where a key of the last line stands among the ten over it.
        let from = |at: usize| UNDER[..at].iter().map(|u| u.1).sum::<usize>();
        match act {
            Act::Left => *col = (*col + wide - 1) % wide,
            Act::Right => *col = (*col + 1) % wide,
            Act::Up | Act::Down => {
                let middle = if under { from(*col) + UNDER[*col].1 / 2 } else { *col };
                *row = (*row + if act == Act::Up { LETTERS.len() } else { 1 }) % (LETTERS.len() + 1);
                *col = if *row == LETTERS.len() { (0..UNDER.len()).rfind(|i| from(*i) <= middle).unwrap_or(0) } else { middle.min(9) };
            }
            Act::Accept => match (under, *col) {
                (true, 0) => self.write(' '),
                (true, 1) => self.unwrite(),
                (true, _) => self.done_typing(true),
                (false, at) => {
                    if let Some(c) = LETTERS[*row].as_bytes().get(at) {
                        self.write(*c as char);
                    }
                }
            },
            Act::Alt => self.unwrite(),
            Act::Extra => self.write(' '),
            Act::Back => self.done_typing(false),
            Act::TabLeft | Act::TabRight => {}
        }
    }

    // The keys ---------------------------------------------------------------------------------------------

    /// F3: opens, or closes all there is.
    fn toggle(&mut self, now: Instant) {
        if self.open {
            self.close();
        } else if self.alert.take().is_none() {
            self.open(now);
        }
    }

    /// Whether the key is kept from the game. All are while the menu is open; one pressed then stays so till
    /// it is let go, and one let go always goes on, so that none is left down.
    pub fn key(&mut self, key: u8, down: bool, repeats: u16, now: Instant) -> bool {
        let was = std::mem::replace(&mut self.keys[usize::from(key)], false);
        if !down {
            return false;
        }
        self.unseen(now);
        if !self.busy() && (key != vk::F3 || repeats != 0) {
            self.keys[usize::from(key)] = was;
            return was;
        }
        self.keys[usize::from(key)] = true;
        // One held since before says nothing here.
        if repeats != 0 && !was {
            return true;
        }
        let again = repeats != 0;
        self.by_pad = false;
        if key == vk::F3 {
            if !again {
                self.toggle(now);
            }
        } else if self.typing.is_some() && self.alert.is_none() {
            match key {
                vk::BACK => self.unwrite(),
                vk::RETURN if !again => self.done_typing(true),
                vk::ESCAPE if !again => self.done_typing(false),
                vk::UP | vk::DOWN => {
                    self.done_typing(true);
                    self.go(if key == vk::UP { -1 } else { 1 }, false);
                }
                _ => {
                    if let Some(c) = letter_of(key) {
                        self.write(c);
                    }
                }
            }
        } else if let Some(act) = act_of(key).filter(|a| !again || matches!(a, Act::Up | Act::Down)) {
            self.act(act, again, now);
        }
        true
    }

    /// Whether the mouse is kept from the game: while the menu is open, and then till its buttons are let go.
    pub fn mouse(&mut self, buttons: u8, wheel: i32, now: Instant) -> bool {
        self.unseen(now);
        if !self.busy() {
            self.mouse &= buttons != 0;
            return self.mouse;
        }
        self.mouse = buttons != 0;
        if wheel != 0 && self.alert.is_none() && self.typing.is_none() {
            self.go(if wheel > 0 { -1 } else { 1 }, false);
        }
        true
    }

    /// The buttons to be kept from the game. As with the keys: all of them while the menu is open, and those
    /// down then till they are let go.
    pub fn pad(&mut self, slot: u32, connected: bool, state: &mut Pad, now: Instant) -> u32 {
        let slot = (slot as usize).min(self.pads.len() - 1);
        if !connected {
            self.pads[slot] = Stick::default();
            return 0;
        }
        self.unseen(now);
        let before = self.pads[slot];
        let mut held = state.buttons;
        if self.busy() {
            let far = |v: f32| v.is_finite() && v.abs() > 0.6;
            if far(state.left_y) {
                held |= if state.left_y > 0.0 { pad::UP } else { pad::DOWN };
            } else if far(state.left_x) {
                held |= if state.left_x > 0.0 { pad::RIGHT } else { pad::LEFT };
            }
        }
        let fresh = held & !before.last;
        self.pads[slot].last = held;
        // The left of the cross while LB is held.
        let shortcut = held & pad::LB != 0 && fresh & pad::LEFT != 0 && state.buttons & pad::LEFT != 0;
        if !self.busy() && !shortcut {
            let p = &mut self.pads[slot];
            p.hidden &= state.buttons;
            p.repeat = None;
            if p.axes {
                p.axes = [state.left_trigger, state.right_trigger, state.left_x, state.left_y, state.right_x, state.right_y].iter().any(|v| v.abs() > 0.25);
            }
            let hidden = p.hidden;
            if p.axes {
                still(state);
            }
            return hidden;
        }
        if fresh != 0 {
            self.by_pad = true;
        }
        if shortcut {
            // LB alone had changed the tab.
            if self.open {
                self.tab = self.tab_before;
            }
            self.toggle(now);
        } else {
            if fresh & pad::LB != 0 {
                self.tab_before = self.tab;
            }
            if fresh & pad::MENU != 0 && self.alert.is_none() {
                self.done_typing(true);
            }
            for (button, act) in PAD_ACTS {
                if fresh & button != 0 && self.busy() {
                    self.act(act, false, now);
                }
            }
            self.repeat(slot, held, fresh, now);
        }
        let p = &mut self.pads[slot];
        p.hidden = state.buttons;
        p.axes = true;
        still(state);
        u32::MAX
    }

    fn repeat(&mut self, slot: usize, held: u32, fresh: u32, now: Instant) {
        const CROSS: u32 = pad::UP | pad::DOWN | pad::LEFT | pad::RIGHT;
        if fresh & CROSS != 0 {
            self.pads[slot].repeat = Some((fresh & CROSS, now + REPEAT_FIRST, now));
        }
        let Some((which, next, since)) = self.pads[slot].repeat else { return };
        if held & which == 0 {
            self.pads[slot].repeat = None;
        } else if now >= next {
            let pause = if now.duration_since(since) > FAST_AFTER { REPEAT_FAST } else { REPEAT_NEXT };
            self.pads[slot].repeat = Some((which, now + pause, since));
            for (button, act) in PAD_ACTS {
                if which & button != 0 && self.busy() {
                    self.act(act, true, now);
                }
            }
        }
    }

    // What the mod says ------------------------------------------------------------------------------------

    fn heard(&mut self, on: [bool; 5], now: Instant) {
        self.on = Some(on);
        for (which, on) in on.into_iter().enumerate() {
            if self.pressed[which].is_some_and(|p| p.0 == on || now > p.1) {
                self.pressed[which] = None;
            }
        }
    }

    /// Something the player is told on the way (`removal`), once each. In the menu while it is open; else what
    /// PengVIn is to show.
    fn hear(&mut self, count: u32, seconds: u32, words: &str, now: Instant) -> Vec<String> {
        if std::mem::replace(&mut self.told, count) == count {
            return Vec::new();
        }
        if self.open {
            self.note = Some((words.to_string(), now + Duration::from_secs(seconds.into())));
            return Vec::new();
        }
        // One line of PengVIn's is short and loses its end: a sentence each.
        let mut lines = vec![String::from("ReCast: ")];
        for (i, part) in words.split_inclusive(". ").enumerate() {
            if i == 0 {
                lines[0] += part.trim_end();
            } else {
                lines.push(part.trim_end().to_string());
            }
        }
        lines
    }

    /// Whose portrait is to be shown now.
    fn portrait_of(&self) -> Option<&'static str> {
        let lead = lead_of(self.tab).filter(|_| self.open)?;
        Some(match self.row() {
            Some(Row::One(i, _)) => everyone().get(i)?.id,
            _ => self.chosen(lead),
        })
    }
}

/// The sticks and triggers as nobody touches them.
fn still(state: &mut Pad) {
    *state = Pad { buttons: state.buttons, ..Pad::default() };
}

// The one menu of the game ----------------------------------------------------------------------------------

static MENU: OnceLock<Mutex<Menu>> = OnceLock::new();
/// Whether there is anything to draw or to give back: looked at in every picture.
static DRAWS: AtomicBool = AtomicBool::new(false);
/// The mod's folder and the one its data is kept in.
static FOLDERS: OnceLock<[PathBuf; 2]> = OnceLock::new();
const FAVORITES: &str = "favorites.txt";
const PORTRAITS: &str = "recast-retratos";

fn menu() -> MutexGuard<'static, Menu> {
    MENU.get_or_init(|| Mutex::new(Menu::new(""))).lock().unwrap_or_else(|e| e.into_inner())
}

/// Before PengVIn calls anything of this.
pub fn start(mod_dir: PathBuf, data_dir: PathBuf) {
    let favorites = std::fs::read_to_string(data_dir.join(FAVORITES)).unwrap_or_default();
    let _ = MENU.set(Mutex::new(Menu::new(&favorites)));
    let _ = FOLDERS.set([mod_dir, data_dir]);
}

pub fn chosen() -> Chosen {
    let m = menu();
    Chosen { seq: m.seq, partner: Some(m.mine[LUCIA]), jason: Some(m.mine[JASON]), redress: m.redress }
}

pub fn resets() -> Counts {
    menu().resets
}

pub fn turned() -> Turned {
    menu().turned
}

/// How the mod has its switches, in the order of `orders::switches::ALL`.
pub fn switches(on: [bool; 5]) {
    menu().heard(on, Instant::now());
}

/// Who the mod has for each lead, who each is in this session, and the last choice it took.
pub fn said(who: [&'static str; LEADS], playing: [&'static str; LEADS], seq: u64) {
    let mut m = menu();
    (m.who, m.playing, m.who_seq) = (who, Some(playing), seq);
}

pub fn told(count: u32, seconds: u32, words: &str) {
    let lines = menu().hear(count, seconds, words, Instant::now());
    if let Some(host) = crate::pengvin::host() {
        lines.iter().for_each(|l| host.tell(l, seconds.saturating_mul(1000)));
    }
}

pub fn key(key: u8, down: bool, repeats: u16) -> bool {
    let mut m = menu();
    let kept = m.key(key, down, repeats, Instant::now());
    DRAWS.fetch_or(m.busy(), Relaxed);
    kept
}

pub fn mouse(buttons: u8, wheel: i32) -> bool {
    menu().mouse(buttons, wheel, Instant::now())
}

pub fn pad(slot: u32, connected: bool, state: &mut Pad) -> u32 {
    let mut m = menu();
    let kept = m.pad(slot, connected, state, Instant::now());
    DRAWS.fetch_or(m.busy(), Relaxed);
    kept
}

pub fn draw(o: &Overlay) {
    if !DRAWS.load(Relaxed) {
        return;
    }
    let mut m = menu();
    m.draw(o, Instant::now());
    DRAWS.store(m.busy() || m.portrait.shown.is_some(), Relaxed);
}

/// Ten times a second, on the mod's own thread: the files.
pub fn step() {
    let Some([mod_dir, data_dir]) = FOLDERS.get() else { return };
    let (favorites, want) = {
        let mut m = menu();
        let favorites = std::mem::take(&mut m.favorites_changed).then(|| m.favorites.join(","));
        (favorites, m.portrait.wanted(Instant::now()))
    };
    if let Some(text) = favorites {
        let (new, file) = (data_dir.join("favorites.new"), data_dir.join(FAVORITES));
        if std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, &file)).is_err() {
            crate::log("menu: the favorites could not be written");
        }
    }
    if let Some(id) = want {
        let file = mod_dir.join(PORTRAITS).join(format!("{id}.jpg"));
        let bytes = std::fs::read(&file).ok().filter(|b| !b.is_empty());
        if bytes.is_none() {
            crate::log(&format!("menu: no portrait of {id} at {}", file.display()));
        }
        menu().portrait.read = Some((id, bytes));
    }
}

impl Portrait {
    /// The one to be read now, once the highlight rests on it.
    fn wanted(&self, now: Instant) -> Option<&'static str> {
        let (id, since) = self.want?;
        let had = self.read.as_ref().is_some_and(|r| r.0 == id) || self.shown.is_some_and(|s| s.id == id);
        (!had && now.duration_since(since) >= REST).then_some(id)
    }
}

// The look --------------------------------------------------------------------------------------------------
// Sizes and places are those of the Windows menu, for a picture 1080 high.

type Color = [f32; 4];
const fn rgb(r: u8, g: u8, b: u8, a: f32) -> Color {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a]
}
const BASE: Color = rgb(72, 40, 78, 1.0);
const SHADE: Color = rgb(38, 25, 53, 1.0);
const GLOW: Color = rgb(129, 70, 110, 0.9);
const PINK: Color = rgb(255, 159, 198, 1.0);
const PINK_LINE: Color = rgb(255, 159, 198, 0.35);
const TAB_GLOW: Color = rgb(255, 176, 212, 0.1);
const WHITE: Color = rgb(255, 255, 255, 1.0);
const TAB_OFF: Color = rgb(226, 204, 223, 1.0);
const LINE: Color = rgb(255, 255, 255, 0.15);
const BAR: Color = rgb(27, 11, 36, 0.23);
const FOOT: Color = rgb(26, 16, 41, 0.4);
const FOOT_TEXT: Color = rgb(236, 222, 237, 1.0);
const CARD: Color = rgb(255, 247, 252, 1.0);
const INK: Color = rgb(49, 31, 56, 1.0);
const FIELD: Color = rgb(24, 14, 38, 0.31);
const FIELD_ON: Color = rgb(255, 255, 255, 0.07);
const FIELD_EDGE: Color = rgb(255, 255, 255, 0.26);
const FIELD_TEXT: Color = rgb(229, 211, 231, 1.0);
const PLACEHOLDER: Color = rgb(223, 207, 225, 1.0);
const NOTE_TEXT: Color = rgb(239, 222, 236, 1.0);
const ACTION_INK: Color = rgb(41, 24, 49, 1.0);
const FRAME_EDGE: Color = rgb(255, 255, 255, 0.27);
const FRAME: Color = rgb(62, 37, 74, 1.0);
const INITIALS: Color = rgb(255, 255, 255, 0.39);
const DIM: Color = rgb(255, 255, 255, 0.6);
const THUMB: Color = rgb(255, 255, 255, 0.22);
const VEIL: Color = rgb(12, 6, 18, 0.78);
const KEY_INK: Color = rgb(24, 14, 30, 1.0);
const KEY_EDGE: Color = rgb(10, 6, 14, 1.0);

const HEAD_H: f32 = 100.0;
const FOOT_H: f32 = 62.0;
const ROW_H: f32 = 62.0;
const KEY_H: f32 = 28.0;

/// A size of letters: PengVIn's scale for it, and how high a line of it is.
#[derive(Clone, Copy)]
struct Face {
    scale: f32,
    line: f32,
}

/// PengVIn's lines: this much of one is over the letters' foot, and this much is a capital's height.
const ASCENT: f32 = 0.78;
const CAPITAL: f32 = 0.7;

struct Pen<'a> {
    o: &'a Overlay,
    /// The picture's pixels for one of ours, and its size in ours.
    s: f32,
    w: f32,
    h: f32,
    faces: &'a mut Vec<(u32, u32, Face)>,
}

impl Pen<'_> {
    fn rounded(&self, x: f32, y: f32, w: f32, h: f32, c: Color, radius: f32) {
        // To whole pixels: neighbours meet without a seam, and a thin line is never lost.
        let (x0, y0) = ((x * self.s).round(), (y * self.s).round());
        let (x1, y1) = (((x + w) * self.s).round().max(x0 + 1.0), ((y + h) * self.s).round().max(y0 + 1.0));
        // SAFETY: a call of PengVIn's, within the one that lent the overlay; so are all below.
        unsafe { (self.o.rect)(self.o.ctx, x0, y0, x1 - x0, y1 - y0, c[0], c[1], c[2], c[3], radius * self.s) }
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.rounded(x, y, w, h, c, 0.0);
    }

    fn frame(&self, x: f32, y: f32, w: f32, h: f32, thick: f32, c: Color, radius: f32) {
        let s = self.s;
        unsafe { (self.o.outline)(self.o.ctx, (x * s).round(), (y * s).round(), (w * s).round(), (h * s).round(), c[0], c[1], c[2], c[3], radius * s, (thick * s).max(1.0)) }
    }

    fn line(&self, from: [f32; 2], to: [f32; 2], thick: f32, c: Color) {
        let s = self.s;
        unsafe { (self.o.line)(self.o.ctx, from[0] * s, from[1] * s, to[0] * s, to[1] * s, c[0], c[1], c[2], c[3], thick * s) }
    }

    fn triangle(&self, p: [[f32; 2]; 3], c: Color) {
        let s = self.s;
        unsafe { (self.o.triangle)(self.o.ctx, p[0][0] * s, p[0][1] * s, p[1][0] * s, p[1][1] * s, p[2][0] * s, p[2][1] * s, c[0], c[1], c[2], c[3]) }
    }

    /// From one color at the top to another at the foot: the same whichever way round the corners are given.
    fn fade(&self, x: f32, y: f32, w: f32, h: f32, top: Color, foot: Color) {
        let (x0, y0) = ((x * self.s).round(), (y * self.s).round());
        let (x1, y1) = (((x + w) * self.s).round(), ((y + h) * self.s).round());
        let corners = [top, top, foot, foot];
        if x1 > x0 && y1 > y0 {
            unsafe { (self.o.rect_gradient)(self.o.ctx, x0, y0, x1 - x0, y1 - y0, corners.as_ptr()) }
        }
    }

    fn measured(&self, text: &str, scale: f32) -> (f32, f32) {
        let (mut w, mut h) = (0.0, 0.0);
        unsafe { (self.o.measure)(self.o.ctx, Utf8::of(text), scale, &mut w, &mut h) };
        (if w.is_finite() { w.max(0.0) } else { 0.0 }, if h.is_finite() { h.max(0.0) } else { 0.0 })
    }

    /// The scale that draws capitals `cap` high. The letters change with the scale, so it is looked for by measure.
    fn face(&mut self, cap: f32) -> Face {
        let at = (cap.to_bits(), self.o.height.to_bits());
        if let Some(f) = self.faces.iter().find(|f| (f.0, f.1) == at) {
            return f.2;
        }
        let want = cap * self.s / CAPITAL;
        let mut face = Face { scale: (want / 16.0).clamp(0.25, 16.0), line: want };
        for _ in 0..4 {
            let line = self.measured("H", face.scale).1;
            if line <= 0.0 {
                break;
            }
            face.line = line;
            if (line - want).abs() < 0.25 {
                break;
            }
            face.scale = (face.scale * want / line).clamp(0.25, 16.0);
        }
        if self.faces.len() > 64 {
            self.faces.clear();
        }
        self.faces.push((at.0, at.1, face));
        face
    }

    fn width(&mut self, text: &str, cap: f32) -> f32 {
        let face = self.face(cap);
        self.measured(text, face.scale).0 / self.s
    }

    /// The text, or as much of it as fits with three dots after it.
    fn fitted(&mut self, text: &str, cap: f32, most: f32) -> String {
        if self.width(text, cap) <= most {
            return text.to_string();
        }
        let ends: Vec<usize> = text.char_indices().map(|c| c.0).collect();
        let (mut low, mut high) = (0, ends.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            let end = ends.get(middle).copied().unwrap_or(text.len());
            if self.width(&format!("{}...", text[..end].trim_end()), cap) <= most { low = middle } else { high = middle - 1 }
        }
        format!("{}...", text[..ends.get(low).copied().unwrap_or(0)].trim_end())
    }

    /// Placed by the top of its capitals; `side`: what of it is at `x`, 0 its left, 0.5 its middle, 1 its right. Returns its width.
    fn write(&mut self, text: &str, x: f32, top: f32, cap: f32, c: Color, side: f32, heavy: bool) -> f32 {
        let face = self.face(cap);
        let w = self.measured(text, face.scale).0;
        let at = (x * self.s - w * side).round();
        let y = (top * self.s - (ASCENT - CAPITAL) * face.line).round();
        // The one weight there is, twice for the headings.
        let more = if heavy { (cap * self.s * 0.05).clamp(0.6, 3.0) } else { 0.0 };
        for by in [0.0, more].iter().take(1 + usize::from(heavy)) {
            unsafe { (self.o.text)(self.o.ctx, at + by, y, Utf8::of(text), face.scale, c[0], c[1], c[2], c[3], 0) };
        }
        (w + more) / self.s
    }

    /// The words in lines no wider than `most`.
    fn lines(&mut self, text: &str, cap: f32, most: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let last = lines.last().cloned().unwrap_or_default();
            let longer = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
            if !last.is_empty() && self.width(&longer, cap) > most {
                lines.push(word.to_string());
            } else if let Some(l) = lines.last_mut() {
                *l = longer;
            }
        }
        lines
    }

    /// Returns the height it takes.
    fn paragraph(&mut self, text: &str, x: f32, top: f32, cap: f32, pitch: f32, c: Color, side: f32, most: f32) -> f32 {
        let lines = self.lines(text, cap, most);
        for (i, line) in lines.iter().enumerate() {
            self.write(line, x, top + i as f32 * pitch, cap, c, side, false);
        }
        lines.len() as f32 * pitch
    }

    /// A key of the keyboard, or a button of the pad: its width, drawn if `x` is given.
    fn button(&mut self, act: Act, by_pad: bool, x: Option<f32>, mid: f32) -> f32 {
        let word = match (by_pad, act) {
            (true, Act::Accept) => return self.round("A", rgb(122, 201, 110, 1.0), x, mid),
            (true, Act::Back) => return self.round("B", rgb(232, 104, 96, 1.0), x, mid),
            (true, Act::Alt) => return self.round("X", rgb(104, 168, 236, 1.0), x, mid),
            (true, Act::Extra) => return self.round("Y", rgb(240, 200, 84, 1.0), x, mid),
            (_, Act::Up | Act::Down | Act::Left | Act::Right) => {
                if let Some(x) = x {
                    self.key_box(x, mid, KEY_H);
                    let (cx, r) = (x + KEY_H / 2.0, 6.0);
                    let r = if act == Act::Up { -r } else { r };
                    self.triangle([[cx - 7.0, mid - r * 0.8], [cx + 7.0, mid - r * 0.8], [cx, mid + r]], KEY_INK);
                }
                return KEY_H;
            }
            (true, Act::TabLeft) => "LB",
            (true, Act::TabRight) => "RB",
            (false, Act::Accept) => "Enter",
            (false, Act::Back) => "Backspace",
            (false, Act::Alt) => "Space",
            (false, Act::Extra) => "F",
            (false, Act::TabLeft) => "Q",
            (false, Act::TabRight) => "E",
        };
        self.key(word, x, mid)
    }

    fn key_box(&self, x: f32, mid: f32, w: f32) {
        self.rounded(x - 1.5, mid - KEY_H / 2.0 - 1.5, w + 3.0, KEY_H + 3.0, KEY_EDGE, 6.0);
        self.rounded(x, mid - KEY_H / 2.0, w, KEY_H, WHITE, 5.0);
    }

    fn key(&mut self, word: &str, x: Option<f32>, mid: f32) -> f32 {
        const CAP: f32 = 11.5;
        let w = (self.width(word, CAP) + 14.0).max(KEY_H);
        if let Some(x) = x {
            self.key_box(x, mid, w);
            self.write(word, x + w / 2.0, mid - CAP / 2.0, CAP, KEY_INK, 0.5, true);
        }
        w
    }

    fn round(&mut self, word: &str, c: Color, x: Option<f32>, mid: f32) -> f32 {
        const SIDE: f32 = 30.0;
        if let Some(x) = x {
            self.rounded(x, mid - SIDE / 2.0, SIDE, SIDE, KEY_EDGE, SIDE / 2.0);
            self.write(word, x + SIDE / 2.0, mid - 6.5, 13.0, c, 0.5, true);
        }
        SIDE
    }
}

/// The page's light at a place of it, both from 0 to 1: dark on the left, with a pink light at the top right.
fn light(u: f32, v: f32) -> Color {
    let mix = |a: Color, b: Color, t: f32| -> Color { std::array::from_fn(|i| if i == 3 { 1.0 } else { a[i] + (b[i] - a[i]) * t }) };
    let c = mix(mix(BASE, SHADE, 1.0 - u), SHADE, 0.45 * (1.0 - v));
    let near = (1.0 - ((u - 0.8) / 0.8).hypot(v)).clamp(0.0, 1.0);
    mix(c, GLOW, GLOW[3] * near * near)
}

impl Menu {
    fn draw(&mut self, o: &Overlay, now: Instant) {
        let busy = self.busy();
        // Before anything else: what is no longer looked at goes back.
        let want = self.portrait_of();
        if self.portrait.want.map(|w| w.0) != want {
            self.portrait.want = want.map(|id| (id, now));
            self.portrait.read = None;
        }
        if let Some(Shown { id, key, .. }) = self.portrait.shown {
            if want != Some(id) {
                unsafe { (o.image_release_memory)(o.ctx, key) };
                self.portrait.shown = None;
            }
        }
        if !busy {
            return;
        }
        self.since = Some(now);
        if !(o.width >= 64.0 && o.height >= 64.0 && o.width < 65536.0 && o.height < 65536.0) {
            return;
        }
        // Narrower than the design has room for: all of it smaller.
        let s = (o.height / 1080.0).min(o.width / 1600.0);
        let mut faces = std::mem::take(&mut self.faces);
        let mut pen = Pen { o, s, w: o.width / s, h: o.height / s, faces: &mut faces };
        if self.open {
            self.draw_page(&mut pen, now);
        }
        if let Some(alert) = &self.alert {
            self.draw_alert(&mut pen, alert);
        }
        self.faces = faces;
    }

    fn draw_page(&mut self, pen: &mut Pen, now: Instant) {
        let (w, h) = (pen.w, pen.h);
        const ACROSS: usize = 48;
        const DOWN: [f32; 7] = [0.0, 0.12, 0.25, 0.4, 0.6, 0.8, 1.0];
        for i in 0..ACROSS {
            let (x0, x1) = (w * i as f32 / ACROSS as f32, w * (i + 1) as f32 / ACROSS as f32);
            let u = (i as f32 + 0.5) / ACROSS as f32;
            for v in DOWN.windows(2) {
                pen.fade(x0, h * v[0], x1 - x0, h * (v[1] - v[0]), light(u, v[0]), light(u, v[1]));
            }
        }
        let left = w * 0.033;
        let wide = (w - left * 2.0) * 0.48;
        let split = left + wide + w * 0.047;
        let (x1, x2) = (split + 36.0, w - w * 0.04);
        let tabs_end = self.draw_head(pen);
        self.draw_note(pen, tabs_end + 24.0, x2, now);
        let sides = Sides { left, wide, x1, x2, top: HEAD_H + 46.0, foot: h - FOOT_H };
        self.draw_list(pen, &sides);
        self.draw_foot(pen);
        pen.rect(split, HEAD_H + 40.0, 1.3, sides.foot - HEAD_H - 80.0, LINE);
        match (lead_of(self.tab), self.row()) {
            (Some(lead), _) if self.typing.is_some() && self.by_pad => self.draw_letters(pen, &sides, lead),
            (Some(lead), row) => self.draw_character(pen, &sides, lead, row),
            (None, Some(Row::Option(setting))) => {
                let (label, words, _) = self.words(setting);
                let y = draw_title(pen, label, "", sides.x1, sides.x2, sides.top + 4.0);
                pen.paragraph(&words, sides.x1, y + 30.0, 15.0, 27.0, WHITE, 0.0, sides.x2 - sides.x1);
            }
            _ => {}
        }
    }

    /// Returns where the tabs end.
    fn draw_head(&self, pen: &mut Pen) -> f32 {
        let w = pen.w;
        pen.rect(0.0, 0.0, w, HEAD_H, BAR);
        pen.rect(0.0, HEAD_H - 1.3, w, 1.3, LINE);
        let mut x = w * 0.035;
        let top = (HEAD_H - 32.0) / 2.0;
        for by in [0.0, 14.0] {
            pen.line([x + by + 2.0, top + 34.0], [x + by + 11.0, top - 2.0], 4.5, PINK);
        }
        x += 32.0;
        x += pen.write("RECAST", x, top, 32.0, WHITE, 0.0, true) + w * 0.045;
        for (i, word) in TABS.iter().enumerate() {
            let wide = pen.width(word, 19.0) + 80.0;
            let on = i == self.tab;
            if on {
                pen.fade(x, 0.0, wide, HEAD_H - 1.3, [TAB_GLOW[0], TAB_GLOW[1], TAB_GLOW[2], 0.0], TAB_GLOW);
                pen.rect(x, HEAD_H - 5.5, wide, 5.5, PINK);
            }
            pen.write(word, x + wide / 2.0, (HEAD_H - 19.0) / 2.0, 19.0, if on { WHITE } else { TAB_OFF }, 0.5, true);
            x += wide;
        }
        x
    }

    /// What was just done, or is told, at the right of the bar on top.
    fn draw_note(&mut self, pen: &mut Pen, from: f32, right: f32, now: Instant) {
        const CAP: f32 = 13.0;
        if self.note.as_ref().is_some_and(|n| now >= n.1) {
            self.note = None;
        }
        let Some((text, _)) = &self.note else { return };
        let most = right - from - 40.0;
        let lines = pen.lines(text, CAP, most);
        let lines: Vec<String> = lines.iter().take(2).map(|l| pen.fitted(l, CAP, most)).collect();
        let wide = lines.iter().map(|l| pen.width(l, CAP)).fold(0.0, f32::max) + 40.0;
        let tall = 24.0 + lines.len() as f32 * 22.0;
        let (x, y) = (right - wide, (HEAD_H - tall) / 2.0);
        pen.rect(x, y, wide, tall, CARD);
        pen.rect(x, y, 6.0, tall, PINK);
        for (i, line) in lines.iter().enumerate() {
            pen.write(line, x + 23.0, y + 16.5 + i as f32 * 22.0, CAP, INK, 0.0, false);
        }
    }

    fn draw_list(&mut self, pen: &mut Pen, at: &Sides) {
        let tab = self.tab;
        let (x, w) = (at.left, at.wide);
        let lead = lead_of(tab);
        pen.write(if lead.is_some() { "PLAYING AS" } else { "OPTIONS" }, x, at.top, 14.5, PINK, 0.0, true);
        let mut y = at.top + 30.5;
        let selected = self.selected[tab];
        let mut fixed = 0;
        if let Some(lead) = lead {
            // Who is played as and the search stay; the rest goes by under them.
            fixed = 2;
            let now = self.chosen(lead);
            let tag = if now == OWN[lead] { "DEFAULT" } else { "ACTIVE" };
            draw_row(pen, Self::name_of(lead, now), [x, y, w, 70.0], selected == 0, Some(tag), None);
            y += 96.0;
            self.draw_search(pen, lead, [x, y, w, 64.0], selected == 1);
            y += 74.0;
        }
        let rows = &self.rows[tab];
        let tall = |r: &Row| if matches!(r, Row::Head(..)) { 52.0 } else { ROW_H };
        let room = at.foot - 14.0 - y;
        let n = rows.len();
        // From the first row in view, moved so that the highlight shows with its group's name over it.
        let mut first = self.first[tab].clamp(fixed, n.saturating_sub(1).max(fixed));
        if selected >= fixed && selected < n {
            if selected <= first {
                first = selected;
                if first > fixed && !rows[first - 1].stops() {
                    first -= 1;
                }
            }
            while first < selected && rows[first..=selected].iter().map(tall).sum::<f32>() > room {
                first += 1;
            }
        }
        // No room left under the last one while there are more over the first.
        while first > fixed && rows[first - 1..].iter().map(tall).sum::<f32>() <= room {
            first -= 1;
        }
        self.first[tab] = first;
        let (mut yy, mut shown) = (y, 0);
        for (i, r) in rows.iter().enumerate().skip(first) {
            let h = tall(r);
            if yy + h > y + room + 0.5 {
                break;
            }
            match *r {
                Row::Head(label, count) => {
                    let top = yy + h - 26.5;
                    pen.write(label, x, top, 14.5, PINK, 0.0, true);
                    pen.write(&count.to_string(), x + w, top, 14.5, PINK, 1.0, true);
                }
                Row::One(who, _) => {
                    if let Some(c) = everyone().get(who) {
                        let on = lead.is_some_and(|l| self.chosen(l) == c.id);
                        draw_row(pen, c.name, [x, yy, w, h], i == selected, on.then_some("ACTIVE"), None);
                    }
                }
                Row::Option(setting) => {
                    let (label, _, on) = self.words(setting);
                    draw_row(pen, label, [x, yy, w, h], i == selected, None, on.map(|on| if on { "On" } else { "Off" }));
                }
                Row::Clear => draw_row(pen, "Clear Search", [x, yy, w, h], i == selected, None, None),
                Row::Nobody => draw_row(pen, "No characters found", [x, yy, w, h], false, None, Some("Try another name.")),
                Row::Now | Row::Search => {}
            }
            yy += h;
            shown += 1;
        }
        let total = n - fixed.min(n);
        if shown > 0 && total > shown {
            let long = (room * shown as f32 / total as f32).max(30.0);
            let down = (room - long) * ((first - fixed) as f32 / (total - shown) as f32).min(1.0);
            pen.rect(x + w + 12.0, y + down, 4.0, long, THUMB);
        }
    }

    fn draw_search(&self, pen: &mut Pen, lead: usize, [x, y, w, h]: [f32; 4], on: bool) {
        pen.rect(x, y, w, h, if on { FIELD_ON } else { FIELD });
        pen.frame(x, y, w, h, if on { 2.0 } else { 1.3 }, if on { PINK } else { FIELD_EDGE }, 0.0);
        let mid = y + h / 2.0;
        let (cx, cy, r) = (x + 28.0, mid - 2.0, 9.5);
        pen.frame(cx - r, cy - r, r * 2.0, r * 2.0, 2.2, FIELD_TEXT, r);
        pen.line([cx + r * 0.72, cy + r * 0.72], [cx + r * 1.5, cy + r * 1.5], 2.6, FIELD_TEXT);
        let mut right = x + w - 16.0;
        let typing = self.typing.is_some();
        if on && !typing {
            let wide = pen.button(Act::Accept, self.by_pad, None, mid);
            pen.button(Act::Accept, self.by_pad, Some(right - wide), mid);
            right -= wide + 12.0;
        }
        let (tx, top) = (x + 52.0, mid - 8.0);
        let text = &self.filter[lead];
        let mut wide = 0.0;
        if !text.is_empty() {
            let shown = pen.fitted(text, 16.0, right - tx - 12.0);
            wide = pen.write(&shown, tx, top, 16.0, WHITE, 0.0, false);
            // A space at the end is not in the width of every measure.
            if text.ends_with(' ') {
                wide = wide.max(pen.width(text.trim_end(), 16.0) + 5.0);
            }
        } else if !typing {
            pen.write("Search characters", tx, top, 16.0, PLACEHOLDER, 0.0, false);
        } else {
            pen.write("Type a name", tx + 10.0, top, 16.0, DIM, 0.0, false);
        }
        if typing {
            pen.rect(tx + wide + 3.0, mid - 14.0, 2.0, 28.0, PINK);
        }
    }

    fn draw_character(&mut self, pen: &mut Pen, at: &Sides, lead: usize, row: Option<Row>) {
        let now = self.chosen(lead);
        let id = self.portrait_of().unwrap_or(now);
        let (on, own) = (id == now, id == OWN[lead]);
        let (name, whose) = (Self::name_of(lead, id), NAMES[lead]);
        let (x1, x2) = (at.x1, at.x2);
        let status = format!("{} / {}", if on { "ACTIVE" } else { "PREVIEW" }, TABS[self.tab]);
        let mut y = draw_title(pen, &caps(name), &status, x1, x2, at.top + 4.0) + 22.0;
        let tall = (at.foot - 186.0 - y).clamp(300.0, 640.0);
        let wide = tall * 2.0 / 3.0;
        self.draw_portrait(pen, id, name, [(x1 + x2 - wide) / 2.0, y, wide, tall]);
        y += tall + 22.0;
        let words = if own {
            format!("You're playing as the original {whose}.")
        } else if on {
            format!("You're playing as {name} in {whose}'s place.")
        } else {
            format!("Play as {name} in {whose}'s place.")
        };
        y += pen.paragraph(&words, x2, y, 15.0, 27.0, WHITE, 1.0, 600.0);
        if !own {
            y += pen.paragraph("Save and reload your game for changes to take effect.", x2, y, 12.5, 22.0, NOTE_TEXT, 1.0, 600.0);
        }
        if !matches!(row, Some(Row::Now | Row::One(..))) {
            return;
        }
        y += 10.0;
        let other = 1 - lead;
        if !on && self.chosen(other) == id {
            pen.write(&format!("Chosen for {}.", NAMES[other]), x2, y + 4.0, 12.5, DIM, 1.0, false);
        } else if !on || !own {
            let word = if on { format!("Back to {whose}") } else { format!("Play as {name}") };
            let key = pen.button(Act::Accept, self.by_pad, None, 0.0);
            let word_w = pen.width(&word, 15.0);
            let (w, h, mid) = (18.0 + key + 10.0 + word_w + 20.0, 50.0, y + 25.0);
            let x = x2 - w;
            if on {
                pen.frame(x, y, w, h, 1.5, PINK, 0.0);
            } else {
                pen.rect(x, y, w, h, PINK);
            }
            pen.button(Act::Accept, self.by_pad, Some(x + 18.0), mid);
            pen.write(&word, x + 28.0 + key, mid - 7.5, 15.0, if on { WHITE } else { ACTION_INK }, 0.0, true);
        }
    }

    /// The portrait's box, with the letters of the name behind it: they stay if the picture does not come.
    fn draw_portrait(&mut self, pen: &mut Pen, id: &'static str, name: &str, [x, y, w, h]: [f32; 4]) {
        pen.rect(x, y, w, h, FRAME);
        let o = pen.o;
        if self.portrait.shown.is_none() {
            if let Some((_, Some(bytes))) = self.portrait.read.as_ref().filter(|r| r.0 == id) {
                let key = character(id).map_or(1 + everyone().len() + usize::from(id == OWN[JASON]), |c| 1 + c.0) as u64;
                let (mut pw, mut ph) = (0u32, 0u32);
                let took = unsafe { (o.image_load_memory)(o.ctx, key, bytes.as_ptr(), bytes.len(), &mut pw, &mut ph) };
                // What it answers is not written down in its header: a size is a picture for certain.
                let sure = pw != 0 && ph != 0;
                if sure || took > 0 {
                    self.portrait.shown = Some(Shown { id, key, sure });
                    self.portrait.read = None;
                } else {
                    // Whatever is kept of it goes, and it is not tried again while the highlight stays.
                    unsafe { (o.image_release_memory)(o.ctx, key) };
                    self.portrait.read = Some((id, None));
                    crate::log(&format!("menu: PengVIn did not take the portrait of {id}"));
                }
            }
        }
        let missing = self.portrait.read.as_ref().is_some_and(|r| r.0 == id && r.1.is_none());
        if missing || self.portrait.shown.is_some_and(|s| !s.sure) {
            let letters: String = name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphanumeric())).take(2).collect();
            let cap = w * 0.26;
            let mid = y + h / 2.0;
            pen.write(&caps(&letters), x + w / 2.0, mid - cap * 0.75, cap, INITIALS, 0.5, true);
            if missing {
                pen.write("Portrait unavailable", x + w / 2.0, mid + cap * 0.25 + 14.0, 12.5, NOTE_TEXT, 0.5, false);
            }
        }
        if let Some(Shown { key, .. }) = self.portrait.shown {
            let s = pen.s;
            unsafe { (o.image_draw_memory)(o.ctx, key, (x * s).round(), (y * s).round(), (w * s).round(), (h * s).round(), 1.0, 1.0, 1.0, 1.0, 0) };
        }
        pen.frame(x, y, w, h, 1.3, FRAME_EDGE, 0.0);
    }

    /// The letters for a pad, in the place of the portrait.
    fn draw_letters(&self, pen: &mut Pen, at: &Sides, lead: usize) {
        let Some(typing) = &self.typing else { return };
        let y = draw_title(pen, &format!("SEARCH {}", caps(NAMES[lead])), "", at.x1, at.x2, at.top + 4.0) + 40.0;
        let unit = (at.x2 - at.x1 + 8.0) / 10.0;
        let tall = unit.min(72.0);
        let mut one = |word: &str, col: f32, units: f32, row: usize, on: bool| {
            let (x, y, w, h) = (at.x1 + col * unit, y + row as f32 * tall, units * unit - 8.0, tall - 8.0);
            pen.rect(x, y, w, h, if on { CARD } else { FIELD_ON });
            if on {
                pen.rect(x, y + h - 5.0, w, 5.0, PINK);
            }
            pen.write(word, x + w / 2.0, y + h / 2.0 - 8.0, 16.0, if on { INK } else { WHITE }, 0.5, false);
        };
        for (row, letters) in LETTERS.iter().enumerate() {
            for (col, c) in letters.chars().enumerate() {
                one(&c.to_ascii_uppercase().to_string(), col as f32, 1.0, row, (typing.row, typing.col) == (row, col));
            }
        }
        let mut from = 0;
        for (col, (word, units)) in UNDER.iter().enumerate() {
            one(word, from as f32, *units as f32, LETTERS.len(), (typing.row, typing.col) == (LETTERS.len(), col));
            from += units;
        }
    }

    fn draw_foot(&self, pen: &mut Pen) {
        let top = pen.h - FOOT_H;
        pen.rect(0.0, top, pen.w, FOOT_H, FOOT);
        let mid = top + FOOT_H / 2.0;
        let mut x = pen.w * 0.035;
        let by_pad = self.by_pad;
        if self.typing.is_some() && !by_pad {
            for (key, word) in [("Enter", "Done"), ("Backspace", "Delete"), ("Esc", "Cancel")] {
                x += pen.key(key, Some(x), mid) + 9.0;
                x += pen.write(word, x, mid - 6.25, 12.5, FOOT_TEXT, 0.0, false) + 32.0;
            }
            return;
        }
        let all: &[(&[Act], &str)] = if self.typing.is_some() {
            &[(&[Act::Accept], "Select"), (&[Act::Alt], "Delete"), (&[Act::Extra], "Space"), (&[Act::Back], "Cancel")]
        } else {
            &[(&[Act::Up, Act::Down], "Browse"), (&[Act::Accept], "Confirm"), (&[Act::TabLeft, Act::TabRight], "Tabs"), (&[Act::Extra], "Favorite"), (&[Act::Back], "Back")]
        };
        for (acts, word) in all {
            for act in *acts {
                x += pen.button(*act, by_pad, Some(x), mid) + 6.0;
            }
            x += 4.0;
            x += pen.write(word, x, mid - 6.25, 12.5, FOOT_TEXT, 0.0, false) + 32.0;
        }
    }

    fn draw_alert(&self, pen: &mut Pen, alert: &Alert) {
        let (w, h) = (pen.w, pen.h);
        pen.rect(0.0, 0.0, w, h, VEIL);
        const WIDE: f32 = 860.0;
        let lines = pen.lines(&alert.body, 15.0, WIDE - 96.0);
        let mut buttons: Vec<(Act, &str)> = [Act::Accept, Act::Alt].into_iter().zip(alert.options.iter().map(String::as_str)).collect();
        buttons.extend(alert.cancel.map(|word| (Act::Back, word)));
        // One under the other where they are too long for a line.
        let widths: Vec<f32> = buttons.iter().map(|b| pen.button(b.0, self.by_pad, None, 0.0) + 10.0 + pen.width(b.1, 15.0)).collect();
        let stacked = widths.iter().sum::<f32>() + 36.0 * (widths.len() - 1) as f32 > WIDE - 96.0;
        let tall = 134.0 + lines.len() as f32 * 27.0 + if stacked { 44.0 * buttons.len() as f32 } else { 44.0 } + 26.0;
        let (x, y) = ((w - WIDE) / 2.0, (h - tall) / 2.0);
        pen.rect(x, y, WIDE, tall, FRAME);
        pen.frame(x, y, WIDE, tall, 1.3, FRAME_EDGE, 0.0);
        pen.write(&caps(&alert.title), x + 48.0, y + 40.0, 28.0, WHITE, 0.0, true);
        draw_rule(pen, x + 48.0, x + WIDE - 48.0, y + 90.0);
        for (i, line) in lines.iter().enumerate() {
            pen.write(line, x + 48.0, y + 116.0 + i as f32 * 27.0, 15.0, WHITE, 0.0, false);
        }
        let mut mid = y + 134.0 + lines.len() as f32 * 27.0 + 22.0;
        let mut at = x + 48.0;
        for ((act, word), wide) in buttons.into_iter().zip(widths) {
            let key = pen.button(act, self.by_pad, Some(at), mid);
            pen.write(word, at + key + 10.0, mid - 7.5, 15.0, WHITE, 0.0, false);
            if stacked { mid += 44.0 } else { at += wide + 36.0 }
        }
    }
}

/// Where the page's parts are.
struct Sides {
    left: f32,
    wide: f32,
    x1: f32,
    x2: f32,
    top: f32,
    foot: f32,
}

fn draw_row(pen: &mut Pen, label: &str, [x, y, w, h]: [f32; 4], on: bool, tag: Option<&str>, value: Option<&str>) {
    let mid = y + h / 2.0;
    let ink = if on { INK } else { WHITE };
    if on {
        pen.rect(x, y, w, h - 1.0, CARD);
        pen.rect(x, y, 7.0, h - 1.0, PINK);
    } else {
        pen.rect(x, y + h - 1.3, w, 1.3, LINE);
    }
    let from = x + if on { 23.0 } else { 17.0 };
    let mut right = x + w - 17.0;
    if on {
        for up in [-6.5, 6.5] {
            pen.line([right - 13.0, mid + up], [right - 7.0, mid], 2.2, INK);
        }
        right -= 34.0;
    }
    if let Some(tag) = tag {
        let c = if on { INK } else { PINK };
        let wide = pen.width(tag, 13.5) + 1.0;
        pen.write(tag, right - wide, mid - 6.75, 13.5, c, 0.0, true);
        let t = right - wide - 22.0;
        pen.line([t, mid], [t + 5.0, mid + 5.0], 2.6, c);
        pen.line([t + 5.0, mid + 5.0], [t + 14.0, mid - 6.0], 2.6, c);
        right = t - 16.0;
    } else if let Some(value) = value {
        right -= pen.write(value, right, mid - 7.2, 14.4, if on { INK } else { DIM }, 1.0, false) + 16.0;
    }
    let label = pen.fitted(label, 16.0, (right - from).max(20.0));
    pen.write(&label, from, mid - 8.0, 16.0, ink, 0.0, true);
}

fn draw_rule(pen: &Pen, x1: f32, x2: f32, y: f32) {
    pen.rect(x1, y - 0.7, x2 - x1, 1.4, PINK_LINE);
    pen.rect(x1, y - 2.75, 75.0, 5.5, PINK);
}

/// A name in big capitals, how it is on the right and the rule under them. Returns the rule's place.
fn draw_title(pen: &mut Pen, title: &str, status: &str, x1: f32, x2: f32, top: f32) -> f32 {
    let mut room = x2 - x1;
    if !status.is_empty() {
        room -= pen.write(status, x2, top + 15.0, 14.0, PINK, 1.0, true) + 24.0;
    }
    // A long one smaller before it is cut.
    let title = title.to_uppercase();
    let wide = pen.width(&title, 44.0);
    let cap = if wide > room { (44.0 * room / wide).max(26.0).floor() } else { 44.0 };
    let title = pen.fitted(&title, cap, room);
    pen.write(&title, x1, top + (44.0 - cap) / 2.0, cap, WHITE, 0.0, true);
    draw_rule(pen, x1, x2, top + 68.0);
    top + 68.0
}

#[cfg(test)]
#[path = "pengvin_menu_tests.rs"]
pub(crate) mod tests;
