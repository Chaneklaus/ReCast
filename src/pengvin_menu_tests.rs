//! The menu worked and drawn by a PengVIn that is not there: it keeps what it is asked to draw.
//! With `MENU_DRAWN=<folder>` what is drawn for the four pages looked at by eye is written there, a line for each call.

use super::*;
use crate::orders;
use std::cell::RefCell;

// PengVIn's part ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct Drawn {
    calls: Vec<String>,
    /// Place, size and words of each text.
    texts: Vec<([f32; 4], String)>,
    boxes: Vec<[f32; 4]>,
    /// The pictures kept, and those drawn since the last look.
    kept: std::collections::BTreeMap<u64, usize>,
    pictures: Vec<u64>,
    most_kept: usize,
    loads: usize,
    /// It takes no picture.
    refuses: bool,
}
thread_local!(static DRAWN: RefCell<Drawn> = RefCell::default());
fn drawn<T>(f: impl FnOnce(&mut Drawn) -> T) -> T {
    DRAWN.with_borrow_mut(f)
}
/// How wide each letter from the space on is, in thousandths of the size: Segoe UI Semibold's.
#[rustfmt::skip]
const WIDTHS: [u16; 95] = [
    275, 304, 438, 591, 555, 840, 715, 258, 332, 332, 434, 694, 241, 402, 241, 414,
    555, 402, 555, 555, 576, 555, 558, 536, 555, 558, 241, 241, 694, 694, 694, 444,
    955, 671, 604, 621, 717, 518, 502, 697, 735, 292, 396, 611, 489, 924, 767, 756,
    584, 756, 623, 544, 552, 703, 642, 966, 619, 577, 587, 332, 405, 332, 694, 415,
    289, 522, 603, 470, 603, 531, 345, 603, 582, 261, 261, 525, 261, 886, 584, 597,
    603, 603, 370, 431, 361, 584, 507, 756, 501, 508, 464, 332, 278, 332, 694,
];
fn size_of(text: &str, scale: f32) -> (f32, f32) {
    let em = scale * 16.0;
    let w: u32 = text.chars().map(|c| u32::from(WIDTHS.get((c as usize).wrapping_sub(32)).copied().unwrap_or(600))).sum();
    (w as f32 * em / 1000.0, em)
}

unsafe extern "C" fn rect(_: usize, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32, a: f32, round: f32) {
    drawn(|d| {
        d.calls.push(format!("rect\t{x} {y} {w} {h} {r} {g} {b} {a} {round}"));
        d.boxes.push([x, y, w, h]);
    });
}
unsafe extern "C" fn outline(_: usize, x: f32, y: f32, w: f32, h: f32, r: f32, g: f32, b: f32, a: f32, round: f32, thick: f32) {
    drawn(|d| {
        d.calls.push(format!("outline\t{x} {y} {w} {h} {r} {g} {b} {a} {round} {thick}"));
        d.boxes.push([x, y, w, h]);
    });
}
unsafe extern "C" fn line(_: usize, x: f32, y: f32, x2: f32, y2: f32, r: f32, g: f32, b: f32, a: f32, thick: f32) {
    drawn(|d| {
        d.calls.push(format!("line\t{x} {y} {x2} {y2} {r} {g} {b} {a} {thick}"));
        d.boxes.push([x.min(x2), y.min(y2), (x2 - x).abs(), (y2 - y).abs()]);
    });
}
unsafe extern "C" fn text(_: usize, x: f32, y: f32, t: Utf8, scale: f32, r: f32, g: f32, b: f32, a: f32, align: i32) {
    let t = t.text();
    assert!(align == 0 && !t.is_empty());
    let (w, h) = size_of(&t, scale);
    drawn(|d| {
        d.calls.push(format!("text\t{x} {y} {scale} {r} {g} {b} {a}\t{t}"));
        // A heading is drawn twice.
        if d.texts.last().is_none_or(|l| l.1 != t || l.0[1] != y || (l.0[0] - x).abs() > 4.0) {
            d.texts.push(([x, y, w, h], t));
        }
    });
}
unsafe extern "C" fn measure(_: usize, t: Utf8, scale: f32, w: *mut f32, h: *mut f32) {
    (*w, *h) = size_of(&t.text(), scale);
}
unsafe extern "C" fn load(_: usize, key: u64, bytes: *const u8, n: usize, w: *mut u32, h: *mut u32) -> i32 {
    let b = std::slice::from_raw_parts(bytes, n);
    drawn(|d| {
        d.loads += 1;
        if d.refuses || !b.starts_with(&[0xff, 0xd8]) {
            return -1;
        }
        assert!(d.kept.insert(key, n).is_none(), "taken twice");
        d.most_kept = d.most_kept.max(d.kept.len());
        (*w, *h) = (400, 600);
        0
    })
}
unsafe extern "C" fn picture(_: usize, key: u64, x: f32, y: f32, w: f32, h: f32, _: f32, _: f32, _: f32, _: f32, _: i32) -> i32 {
    drawn(|d| {
        assert!(d.kept.contains_key(&key), "drawn and not kept");
        let id = everyone().get(key as usize - 1).map_or(OWN[usize::from(key as usize > everyone().len() + 1)], |c| c.id);
        d.calls.push(format!("picture\t{x} {y} {w} {h}\t{id}"));
        d.boxes.push([x, y, w, h]);
        d.pictures.push(key);
        0
    })
}
unsafe extern "C" fn release(_: usize, key: u64) -> i32 {
    drawn(|d| i32::from(d.kept.remove(&key).is_some()) - 1)
}
unsafe extern "C" fn triangle(_: usize, x0: f32, y0: f32, x1: f32, y1: f32, x2: f32, y2: f32, r: f32, g: f32, b: f32, a: f32) {
    drawn(|d| d.calls.push(format!("triangle\t{x0} {y0} {x1} {y1} {x2} {y2} {r} {g} {b} {a}")));
}
unsafe extern "C" fn fade(_: usize, x: f32, y: f32, w: f32, h: f32, corners: *const [f32; 4]) {
    let c = std::slice::from_raw_parts(corners, 4);
    assert!(c[0] == c[1] && c[2] == c[3]);
    drawn(|d| {
        d.calls.push(format!("fade\t{x} {y} {w} {h} {} {} {} {} {} {} {} {}", c[0][0], c[0][1], c[0][2], c[0][3], c[2][0], c[2][1], c[2][2], c[2][3]));
        d.boxes.push([x, y, w, h]);
    });
}
pub fn overlay(width: f32, height: f32) -> Overlay {
    #[rustfmt::skip]
    let o = Overlay {
        size: std::mem::size_of::<Overlay>() as u32, ctx: 0, width, height, rect, outline, line, text, measure, image: 0, clips: [0; 2], canvases: [0; 4],
        image_add: 0, image_release: 0, image_load_memory: load, image_draw_memory: picture, image_release_memory: release, canvas_update_rect: 0,
        canvas_draw_add: 0, circle: 0, triangle, rect_gradient: fade, draw_mesh: 0,
    };
    o
}

/// For `pengvin`: what was drawn since the last look, and who the menu shows for each lead.
pub fn drawn_now() -> Vec<String> {
    drawn(|d| std::mem::take(&mut d.calls))
}
pub fn shown() -> [&'static str; LEADS] {
    let m = menu();
    [m.chosen(LUCIA), m.chosen(JASON)]
}

// The menu's part --------------------------------------------------------------------------------------------

/// The menu with a clock of its own.
struct Hand {
    m: Menu,
    now: Instant,
    screen: [f32; 2],
}

fn hand() -> Hand {
    let mut m = Menu::new("");
    m.heard([true; 5], Instant::now());
    drawn(|d| *d = Drawn::default());
    Hand { m, now: Instant::now(), screen: [1920.0, 1080.0] }
}

impl Hand {
    fn tap(&mut self, key: u8) -> bool {
        let kept = self.m.key(key, true, 0, self.now);
        assert!(!self.m.key(key, false, 0, self.now));
        kept
    }
    fn write(&mut self, text: &str) {
        for c in text.bytes() {
            assert!(self.tap(match c {
                b'\'' => 0xDE,
                b'-' => 0xBD,
                b'.' => 0xBE,
                c => c.to_ascii_uppercase(),
            }));
        }
    }
    /// The highlight on the row of this one, the way a player goes there.
    fn go_to(&mut self, id: &str) {
        for _ in 0..400 {
            if matches!(self.m.row(), Some(Row::One(i, false)) if everyone()[i].id == id) {
                return;
            }
            self.tap(vk::DOWN);
        }
        panic!("{id} is not in the list");
    }
    fn tab(&mut self, tab: usize) {
        assert!(self.m.open);
        while self.m.tab != tab {
            self.tap(b'E');
        }
    }
    fn note(&self) -> &str {
        self.m.note.as_ref().map_or("", |n| &n.0)
    }
    fn names(&self) -> Vec<&'static str> {
        self.m.rows[self.m.tab].iter().filter_map(|r| if let Row::One(i, false) = r { Some(everyone()[*i].id) } else { None }).collect()
    }
    fn draw(&mut self) {
        drawn(|d| {
            d.calls.clear();
            d.texts.clear();
            d.boxes.clear();
            d.pictures.clear();
        });
        self.m.draw(&overlay(self.screen[0], self.screen[1]), self.now);
    }
    /// A tenth of a second: a picture of the game, the mod's own thread after it, and one more.
    fn wait(&mut self, portraits: bool) {
        self.draw();
        self.now += Duration::from_millis(200);
        if let Some(id) = self.m.portrait.wanted(self.now) {
            self.m.portrait.read = Some((id, portraits.then(|| vec![0xff, 0xd8, 0])));
        }
        self.draw();
    }
    fn pad(&mut self, buttons: u32) -> u32 {
        let mut p = Pad { buttons, ..Pad::default() };
        self.m.pad(0, true, &mut p, self.now)
    }
    fn press(&mut self, button: u32) {
        assert_eq!(self.pad(button), u32::MAX);
        self.pad(0);
    }
}

/// One list for the two menus: the same people, names, order and kinds as in the Windows menu's own.
#[test]
fn the_list_of_the_windows_menu() {
    let script = include_str!("../menu/recast.luau");
    let part = script.split("-- BEGIN CHARACTERS").nth(1).unwrap().split("-- END CHARACTERS").next().unwrap();
    let value = |l: &str, key: &str| l.split(&format!("{key} = \"")).nth(1).unwrap().split('"').next().unwrap().to_string();
    let theirs: Vec<_> = part.lines().filter(|l| l.contains("{ id = ")).map(|l| (value(l, "id"), value(l, "name"), value(l, "kind") == "f")).collect();
    let ours: Vec<_> = everyone().iter().map(|c| (c.id.to_string(), c.name.to_string(), c.woman)).collect();
    assert_eq!(theirs.len(), 308);
    let differ: Vec<_> = theirs.iter().zip(&ours).filter(|(a, b)| a != b).collect();
    assert!(differ.is_empty() && ours.len() == 308, "{differ:?}");
}

/// The words are the Windows menu's too, but for its model preview.
#[test]
fn the_words_of_the_windows_menu() {
    let script = include_str!("../menu/recast.luau");
    let mut h = hand();
    let mut all: Vec<String> = Vec::new();
    for setting in SETTINGS {
        let (label, words, _) = h.m.words(setting);
        all.push(label.into());
        // Whom a reset is for comes after.
        all.push(if let Setting::Reset(kind) = setting { RESETS[kind].2.into() } else { words });
    }
    h.m.pressed[THE_MOD] = Some((false, h.now));
    let (label, words, _) = h.m.words(Setting::Switch(THE_MOD));
    all.extend([label.into(), words]);
    #[rustfmt::skip]
    all.extend([
        "Nobody to reset: Lucia and Jason are on Default.", "Reloading partner.", "Save your game, then load that save.", "Mod On", "Who gets their own ",
        " is on Default: there is nothing to reset there.", ". It shows in a moment.", ". Save your game and load it again.", " is already Default.",
        " can be Jason only if Lucia is someone else. Choose for Lucia first.", ": choose someone else for Jason first.", " is already chosen for ",
        "Save and Reload", " after you save your game and load it again.", " added to Favorites.", " removed from Favorites.", "No characters found",
        "Try another name.", "Clear Search", "Search characters", "PLAYING AS", "Save and reload your game for changes to take effect.",
        "You're playing as the original ", "'s place.", "Portrait unavailable", "The mod is not running: nothing to switch.",
    ].map(String::from));
    for words in all {
        assert!(script.contains(&words), "{words}");
    }
}

#[test]
fn the_search() {
    assert_eq!(plain("ANDRÉS Peña Ü’s"), "andres pena u's");
    let mut h = hand();
    h.tap(vk::F3);
    assert_eq!(h.names().len(), 224);
    h.tap(vk::DOWN);
    h.tap(vk::RETURN);
    // As it is written; Q, E and F are letters here, and with an accent in the name and none in the search.
    h.write("andres");
    assert_eq!((h.m.filter[JASON].as_str(), h.names()), ("Andres", vec!["andres_deleon"]));
    assert!(everyone().iter().any(|c| c.name == "Andrés"));
    h.tap(vk::RETURN);
    assert!(h.m.typing.is_none() && h.m.row() == Some(Row::Search));
    // The other tab has its own.
    h.tap(b'E');
    assert_eq!(h.names().len(), 84);
    h.tap(vk::DOWN);
    h.tap(vk::RETURN);
    h.write("bae-l");
    assert_eq!(h.names(), ["baeluxe"]);
    h.write("zz");
    assert!(h.names().is_empty() && h.m.rows[1].contains(&Row::Nobody));
    h.draw();
    assert!(drawn(|d| d.texts.iter().any(|t| t.1 == "No characters found") && d.texts.iter().any(|t| t.1 == "Try another name.")));
    // Nothing to stop on but what is over it, and the way back shows everyone.
    h.tap(vk::RETURN);
    for _ in 0..5 {
        h.tap(vk::DOWN);
        assert!(h.m.row().unwrap().stops());
    }
    while h.m.row() != Some(Row::Clear) {
        h.tap(vk::DOWN);
    }
    h.tap(vk::RETURN);
    assert!(h.m.filter[LUCIA].is_empty() && h.names().len() == 84);
    // Left as it was by Esc; never longer than the Windows menu takes.
    h.m.selected[1] = 1;
    h.tap(vk::RETURN);
    h.write("mia");
    h.tap(vk::ESCAPE);
    assert!(h.m.open && h.m.filter[LUCIA].is_empty());
    h.tap(vk::RETURN);
    h.write(&"x".repeat(40));
    assert_eq!(h.m.filter[LUCIA].len(), MOST_LETTERS);
    for _ in 0..40 {
        h.tap(vk::BACK);
    }
    assert!(h.m.open && h.names().len() == 84);
}

/// What goes to the mod is the id, for the tab's own lead.
#[test]
fn chosen_by_id() {
    let mut h = hand();
    // The mod's count from an earlier run.
    (h.m.who, h.m.who_seq) = (["kat", "jason"], 7);
    h.tap(vk::F3);
    h.go_to("abe_gonzales");
    h.tap(vk::RETURN);
    assert_eq!((h.m.mine, h.m.seq), (["kat", "abe_gonzales"], 8));
    assert_eq!(h.note(), "Jason: Abe. Save your game and load it again.");
    // The same again is the way back, as the button says.
    h.tap(vk::RETURN);
    assert_eq!((h.m.mine, h.m.seq), (["kat", "jason"], 9));
    h.tap(vk::RETURN);
    h.tab(1);
    h.go_to("mia");
    h.tap(vk::RETURN);
    assert_eq!((h.m.mine, h.m.seq), (["mia", "abe_gonzales"], 11));
    // The mod takes it, and the file is changed by hand after: that is shown.
    (h.m.who, h.m.who_seq) = (["mia", "cal"], 11);
    assert_eq!([h.m.chosen(0), h.m.chosen(1)], ["mia", "cal"]);
    // Back to the lead, from the first row; again, and it says so.
    while h.m.row() != Some(Row::Now) {
        h.tap(vk::UP);
    }
    h.tap(vk::RETURN);
    assert_eq!((h.m.mine, h.m.seq), (["lucia", "cal"], 12));
    h.tap(vk::RETURN);
    assert_eq!((h.m.seq, h.note()), (12, "Lucia is already Default."));
    // Her father only while she is someone else.
    h.tab(0);
    h.go_to("lucia_dad");
    h.tap(vk::RETURN);
    assert_eq!((h.m.seq, h.note()), (12, "Lucia's Dad can be Jason only if Lucia is someone else. Choose for Lucia first."));
    h.tab(1);
    h.go_to("kat");
    h.tap(vk::RETURN);
    h.tab(0);
    h.go_to("lucia_dad");
    h.tap(vk::RETURN);
    h.tab(1);
    h.tap(vk::RETURN);
    assert_eq!((h.m.mine, h.note()), (["kat", "lucia_dad"], "Jason is Lucia's Dad: choose someone else for Jason first."));
    // What was changed is said once the menu is closed.
    h.tap(vk::BACK);
    let alert = h.m.alert.as_ref().unwrap();
    assert!(!h.m.open && alert.title == "Save and Reload" && alert.body == "You will play as Lucia's Dad and Kat after you save your game and load it again.");
    h.tap(vk::RETURN);
    assert!(!h.m.busy());
    // Every id offered is one the settings know for that lead.
    for lead in 0..LEADS {
        for c in everyone().iter().filter(|c| Menu::offered(lead, c)) {
            assert!(crate::settings::roster(lead).iter().any(|r| r.id == c.id), "{}", c.id);
        }
    }
}

#[test]
fn the_favorites() {
    let mut h = hand();
    h.tap(vk::F3);
    h.tap(b'F');
    assert!(h.m.favorites.is_empty() && h.note().is_empty());
    h.tab(1);
    h.go_to("kat");
    h.tap(b'F');
    assert_eq!((h.m.favorites.clone(), h.note()), (vec!["kat"], "Kat added to Favorites."));
    // The highlight stays on the row it was on.
    assert!(matches!(h.m.row(), Some(Row::One(i, false)) if everyone()[i].id == "kat"));
    assert_eq!(h.m.rows[1][2], Row::Head("FAVORITES", 1));
    assert!(!h.m.rows[0].contains(&Row::Head("FAVORITES", 1)));
    h.m.selected[1] = 3;
    h.tap(b'F');
    assert!(h.m.favorites.is_empty() && h.m.favorites_changed && h.m.row().unwrap().stops());
    // As kept: only those there are.
    assert_eq!(Menu::new("mia, nobody,raul\r\n").favorites, ["mia", "raul"]);
}

/// Each switch and each button once for each press, as `orders` takes them.
#[test]
fn every_option_once() {
    let mut h = hand();
    let mut resets = orders::Orders::new();
    let mut switches = orders::switches::Orders::new();
    let mut take = |h: &Hand| (resets.take(orders::Read::Whole(h.m.resets)), switches.take(orders::switches::Read::Whole(h.m.turned)));
    assert_eq!(take(&h), ([orders::Asked::default(); 2], vec![]));
    h.m.who = ["mandy", "cal"];
    h.tap(vk::F3);
    h.tab(2);
    h.tap(vk::RETURN);
    assert_eq!((h.m.redress, h.note()), (1, "Reloading partner."));
    // Enter for the one, Space for the other, Backspace for neither.
    for (kind, title) in ["Reset Hair", "Reset Make-up", "Reset Outfit"].into_iter().enumerate() {
        h.tap(vk::DOWN);
        for (key, lead) in [(vk::BACK, None), (vk::RETURN, Some(0)), (vk::SPACE, Some(1))] {
            h.tap(vk::RETURN);
            let alert = h.m.alert.as_ref().unwrap();
            assert_eq!((alert.title.as_str(), &alert.options[..]), (title, &["Mandy (Lucia)".to_string(), "Cal (Jason)".to_string()][..]));
            h.tap(key);
            assert!(h.m.open && h.m.alert.is_none());
            let asked = take(&h).0;
            for l in 0..LEADS {
                let on = Some(l) == lead;
                assert_eq!(asked[l], orders::Asked { hair: on && kind == HAIR, makeup: on && kind == MAKEUP, outfit: on && kind == OUTFIT });
            }
            assert_eq!(take(&h).0, [orders::Asked::default(); 2]);
        }
    }
    use orders::page::Switch;
    for which in [Switch::Fitness, Switch::AnimOwn, Switch::MapLetter, Switch::Names, Switch::Mod] {
        h.tap(vk::DOWN);
        for on in [false, true] {
            h.tap(vk::RETURN);
            assert_eq!(take(&h).1, [(which, on)]);
            assert_eq!(take(&h).1, []);
            if which == Switch::Mod {
                let alert = h.m.alert.as_ref().unwrap();
                assert_eq!((alert.title.as_str(), alert.body.as_str()), (["Uninstall", "Mod On"][usize::from(on)], "Save your game, then load that save."));
                assert_eq!(h.m.words(SETTINGS[8]).0, ["Turn the Mod On Again", "Uninstall"][usize::from(on)]);
                h.tap(vk::RETURN);
            }
        }
    }
    // A press the mod does not take is shown for a moment only.
    h.tap(vk::UP);
    h.tap(vk::RETURN);
    assert_eq!(h.m.is_on(0), Some(false));
    h.m.heard([true; 5], h.now + Duration::from_secs(1));
    assert_eq!(h.m.is_on(0), Some(false));
    h.m.heard([true; 5], h.now + Duration::from_secs(9));
    assert_eq!(h.m.is_on(0), Some(true));
    // With one lead as themselves only the other is asked for; with both, nobody.
    h.m.who = ["lucia", "cal"];
    h.m.selected[2] = 1;
    h.tap(vk::RETURN);
    assert_eq!(h.m.alert.as_ref().unwrap().body, "Who gets their own hair back? Lucia is on Default: there is nothing to reset there.");
    h.tap(vk::SPACE);
    assert!(h.m.alert.is_some());
    h.tap(vk::RETURN);
    assert!(take(&h).0[1].hair);
    h.m.who = OWN;
    h.tap(vk::RETURN);
    assert!(h.m.alert.is_none() && h.note() == "Nobody to reset: Lucia and Jason are on Default.");
    // Someone picked waits for the next load: a reset is for who is there now.
    (h.m.who, h.m.playing) = (["kat", "cal"], Some(["mandy", "jason"]));
    h.tap(vk::RETURN);
    assert_eq!(h.m.alert.as_ref().unwrap().options, ["Mandy (Lucia)"]);
    h.tap(vk::RETURN);
    assert!(take(&h).0[0].hair && h.note() == "Reset Hair: Mandy (Lucia). It shows in a moment.");
}

/// Shut, only F3 is kept from the game; open, every key; and none is left down on either side.
#[test]
fn the_keys() {
    let mut h = hand();
    let now = h.now;
    for key in 1..=255 {
        if key != vk::F3 {
            assert!(!h.m.key(key, true, 0, now) && !h.m.key(key, true, 1, now) && !h.m.key(key, false, 0, now), "{key}");
        }
    }
    // Walking as it opens: from then on that key is the menu's, and it says nothing in it.
    h.m.key(vk::DOWN, true, 0, now);
    assert!(h.tap(vk::F3) && h.m.open);
    assert!(h.m.key(vk::DOWN, true, 5, now) && h.m.row() == Some(Row::Now));
    assert!(!h.m.key(vk::DOWN, false, 0, now));
    for key in (1..=255).filter(|k| ![vk::F3, vk::BACK, vk::ESCAPE, vk::RETURN].contains(k)) {
        assert!(h.tap(key), "{key}");
    }
    // Held, a direction goes on; nothing else does.
    h.m.tab = 0;
    h.m.selected[0] = 0;
    for again in 0..4 {
        h.m.key(vk::DOWN, true, again, now);
    }
    assert!(h.m.selected[0] > 3);
    h.m.key(vk::DOWN, false, 0, now);
    // F3 held: opened and shut once each, and the key is kept till it is let go.
    assert!(h.m.key(vk::F3, true, 0, now) && !h.m.open);
    assert!(h.m.key(vk::F3, true, 1, now) && !h.m.open);
    assert!(!h.m.key(vk::F3, false, 0, now));
    // The key that shuts it does not reach the game by its repeats, and its next press does.
    h.tap(vk::F3);
    assert!(h.m.key(vk::BACK, true, 0, now) && !h.m.open && h.m.key(vk::BACK, true, 1, now));
    assert!(!h.m.key(vk::BACK, false, 0, now) && !h.m.key(vk::BACK, true, 0, now));
    // One pressed in the menu and still down after it.
    h.tap(vk::F3);
    h.m.key(b'W', true, 0, now);
    h.tap(vk::F3);
    assert!(h.m.key(b'W', true, 3, now) && !h.m.key(b'W', false, 0, now) && !h.m.key(b'W', true, 0, now));
    assert!(h.m.keys.iter().all(|k| !k));
    // Nobody draws it: the keys go back to the game.
    h.tap(vk::F3);
    h.draw();
    assert!(h.m.key(b'W', true, 0, now + Duration::from_secs(1)));
    h.m.key(b'W', false, 0, now + Duration::from_secs(1));
    assert!(!h.m.key(b'W', true, 0, now + Duration::from_secs(4)) && !h.m.busy());
}

#[test]
fn the_mouse() {
    let mut h = hand();
    let now = h.now;
    assert!(!h.m.mouse(1, 0, now) && !h.m.mouse(0, 1, now));
    h.tap(vk::F3);
    assert!(h.m.mouse(0, -1, now) && h.m.row() == Some(Row::Search));
    assert!(h.m.mouse(1, 1, now) && h.m.row() == Some(Row::Now));
    h.tap(vk::F3);
    assert!(h.m.mouse(1, 0, now) && !h.m.mouse(0, 0, now) && !h.m.mouse(1, 0, now));
}

#[test]
fn the_pad() {
    let mut h = hand();
    // Shut, nothing is kept: not LB, not the cross without it.
    for b in 0..14 {
        assert_eq!(h.pad(1 << b), 0);
        assert_eq!(h.pad(0), 0);
    }
    // LB and then the left of the cross; what is down then is kept till it is let go, also the sticks.
    assert_eq!((h.pad(pad::LB), h.m.open), (0, false));
    assert_eq!((h.pad(pad::LB | pad::LEFT), h.m.open, h.m.tab), (u32::MAX, true, 0));
    h.pad(0);
    let mut p = Pad { left_y: -1.0, right_trigger: 1.0, ..Pad::default() };
    assert_eq!(h.m.pad(0, true, &mut p, h.now), u32::MAX);
    assert!(p == Pad::default() && h.m.row() == Some(Row::Search));
    h.pad(0);
    h.press(pad::UP);
    h.press(pad::RB);
    assert_eq!((h.m.row(), h.m.tab), (Some(Row::Now), 1));
    // The same shuts it: LB had gone to another tab on the way.
    h.pad(pad::LB);
    assert_eq!((h.pad(pad::LB | pad::LEFT), h.m.open, h.m.tab), (u32::MAX, false, 1));
    let mut p = Pad { buttons: pad::LB | pad::LEFT | pad::A, right_x: 1.0, ..Pad::default() };
    assert_eq!((h.m.pad(0, true, &mut p, h.now), p.right_x), (pad::LB | pad::LEFT, 0.0));
    assert_eq!((h.pad(pad::LB), h.pad(pad::LB | pad::X)), (pad::LB, pad::LB));
    assert_eq!((h.pad(0), h.pad(pad::LB), h.pad(0)), (0, 0, 0));
    let mut p = Pad { right_x: 1.0, ..Pad::default() };
    assert_eq!((h.m.pad(0, true, &mut p, h.now), p.right_x), (0, 1.0));
    // Held, a direction goes on after a while.
    h.pad(pad::LB);
    h.pad(pad::LB | pad::LEFT);
    h.pad(0);
    let before = h.m.selected[1];
    for _ in 0..100 {
        h.pad(pad::DOWN);
        h.now += Duration::from_millis(10);
        h.m.since = Some(h.now);
    }
    let moved = h.m.selected[1] - before;
    assert!((7..12).contains(&moved), "{moved}");
    h.pad(0);
    // The search by its letters: M, I, A and Done.
    h.m.selected[1] = 1;
    h.press(pad::A);
    assert!(h.m.typing.is_some());
    let at = |h: &mut Hand, row: usize, col: usize| {
        while h.m.typing.as_ref().unwrap().row != row {
            h.press(pad::DOWN);
        }
        while h.m.typing.as_ref().unwrap().col != col {
            h.press(pad::RIGHT);
        }
        h.press(pad::A);
    };
    at(&mut h, 3, 6);
    at(&mut h, 1, 7);
    at(&mut h, 2, 0);
    assert_eq!((h.m.filter[LUCIA].as_str(), h.m.filter[JASON].as_str()), ("Mia", ""));
    h.press(pad::Y);
    h.press(pad::X);
    h.press(pad::DOWN);
    h.press(pad::DOWN);
    assert_eq!(h.m.typing.as_ref().map(|t| (t.row, t.col)), Some((4, 0)));
    at(&mut h, 4, 2);
    assert!(h.m.typing.is_none() && h.names().contains(&"mia"));
    // B goes back and shuts; it is kept till it is let go. A pad that goes away leaves nothing.
    assert_eq!((h.pad(pad::B), h.m.open), (u32::MAX, false));
    assert_eq!((h.pad(pad::B), h.pad(0), h.pad(pad::B)), (pad::B, 0, 0));
    h.pad(pad::LB);
    h.pad(pad::LB | pad::LEFT);
    assert_eq!(h.m.pad(0, false, &mut Pad::default(), h.now), 0);
    h.tap(vk::F3);
    assert_eq!(h.pad(pad::LB), 0);
}

/// One portrait at a time, given back as soon as it is not looked at; without its file or if PengVIn does not take
/// it, the name's letters.
#[test]
fn the_portraits() {
    let mut h = hand();
    h.m.who = ["kat", "cal"];
    h.tap(vk::F3);
    h.wait(true);
    let kept = || drawn(|d| (d.kept.len(), d.pictures.len(), d.loads));
    assert_eq!(kept(), (1, 1, 1));
    h.wait(true);
    assert_eq!(kept(), (1, 1, 1));
    // Going by, none is read.
    for _ in 0..20 {
        h.tap(vk::DOWN);
        h.draw();
        assert!(h.m.portrait.wanted(h.now + Duration::from_millis(50)).is_none());
    }
    assert_eq!(kept(), (0, 0, 1));
    h.wait(true);
    assert_eq!(kept(), (1, 1, 2));
    // On Options there is none, and shut everything goes back.
    h.tab(2);
    h.draw();
    assert_eq!(kept().0, 0);
    h.tap(vk::F3);
    for _ in 0..200 {
        h.tap(vk::F3);
        h.wait(true);
        h.tab(0);
        h.wait(true);
        assert_eq!(kept().0, 1);
        h.tap(vk::F3);
        h.draw();
        assert_eq!(kept().0, 0);
    }
    assert_eq!(drawn(|d| d.most_kept), 1);
    // No file: said, not asked for again, and all else goes on.
    h.tap(vk::F3);
    let said = || drawn(|d| d.texts.iter().filter(|t| ["Portrait unavailable", "C", "CAL"].contains(&t.1.as_str())).count());
    h.wait(false);
    assert_eq!((kept().0, said()), (0, 3));
    assert!(h.m.portrait.wanted(h.now + Duration::from_secs(1)).is_none());
    // Not a picture for PengVIn: tried once.
    h.tap(vk::F3);
    h.draw();
    drawn(|d| (d.refuses, d.loads) = (true, 0));
    h.tap(vk::F3);
    h.wait(true);
    h.wait(true);
    assert_eq!((kept(), said()), ((0, 0, 1), 3));
    h.tap(vk::DOWN);
    assert_eq!(h.m.row(), Some(Row::Search));
    // Each has its own number.
    let mut keys: Vec<&str> = everyone().iter().map(|c| c.id).chain(OWN).collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 310);
}

/// What the player is told on the way: in the menu while it is open, else by PengVIn, a sentence a line; once.
#[test]
fn what_is_told() {
    let mut h = hand();
    let now = h.now;
    assert_eq!(h.m.hear(1, 15, "Lucia and Jason are back. Save, then delete the mod.", now), ["ReCast: Lucia and Jason are back.", "Save, then delete the mod."]);
    assert!(h.m.hear(1, 15, "Lucia and Jason are back. Save, then delete the mod.", now).is_empty());
    assert_eq!(h.m.hear(2, 5, "Lucia is coming back. Please wait...", now), ["ReCast: Lucia is coming back.", "Please wait..."]);
    h.tap(vk::F3);
    assert!(h.m.hear(3, 15, "Saved. You can delete the mod now.", now).is_empty());
    h.now += Duration::from_secs(14);
    h.draw();
    assert!(drawn(|d| d.texts.iter().any(|t| t.1 == "Saved. You can delete the mod now.")));
    h.now += Duration::from_secs(2);
    h.draw();
    assert!(!drawn(|d| d.texts.iter().any(|t| t.1.starts_with("Saved"))));
}

const SCREENS: [[f32; 2]; 4] = [[1280.0, 720.0], [1280.0, 800.0], [1920.0, 1080.0], [3440.0, 1440.0]];

/// All of what was drawn is on the screen, no words are over others, and none is cut but where it is told.
fn fits(h: &Hand, cut: bool, what: &str) {
    drawn(|d| {
        let [w, tall] = h.screen;
        let what = format!("{what} at {w}x{tall}");
        for b in d.boxes.iter().chain(d.texts.iter().map(|t| &t.0)) {
            assert!(b[0] >= -0.5 && b[1] >= -0.5 && b[0] + b[2] <= w + 0.5 && b[1] + b[3] <= tall + 0.5, "{what}: {b:?}");
            assert!(b.iter().all(|v| v.is_finite()));
        }
        for (i, a) in d.texts.iter().enumerate() {
            assert!(cut || !a.1.ends_with("...") || a.1 == "Please wait...", "{what}: {} is cut", a.1);
            for b in &d.texts[i + 1..] {
                // By the letters: what is over the capitals and under the foot of a line is empty.
                let (p, q) = (a.0, b.0);
                let apart = p[0] + p[2] <= q[0] || q[0] + q[2] <= p[0] || p[1] + p[3] * 0.98 <= q[1] + q[3] * 0.08 || q[1] + q[3] * 0.98 <= p[1] + p[3] * 0.08;
                assert!(apart, "{what}: \"{}\" {p:?} over \"{}\" {q:?}", a.1, b.1);
            }
        }
        assert!(d.calls.len() < 1500, "{what}: {} calls", d.calls.len());
    });
}

#[test]
fn all_of_it_fits() {
    for screen in SCREENS {
        let mut h = hand();
        h.screen = screen;
        h.m.who = ["ricky_none", "lucia_dad"].map(|id| character(id).map_or("mandy", |c| c.1.id));
        h.tap(vk::F3);
        // Every character's page, with the list where it is for them.
        for tab in [0, 1] {
            h.tab(tab);
            for _ in 0..h.m.rows[tab].len() {
                h.draw();
                fits(&h, false, h.m.row().and_then(|r| if let Row::One(i, _) = r { Some(everyone()[i].name) } else { None }).unwrap_or("a row"));
                // The highlight is in view: a white card.
                assert!(drawn(|d| d.calls.iter().any(|c| c.starts_with("rect") && c.contains(" 1 0.96862745 0.9882353 1 0"))) || h.m.row() == Some(Row::Search));
                h.tap(vk::DOWN);
            }
        }
        h.tab(2);
        for _ in 0..SETTINGS.len() {
            h.draw();
            fits(&h, false, "Options");
            h.tap(vk::RETURN);
            h.m.note = None;
            h.draw();
            // The page is under what is asked: only that is looked at.
            drawn(|d| {
                let veil = d.texts.iter().position(|t| ["RESET HAIR", "RESET MAKE-UP", "RESET OUTFIT", "UNINSTALL"].contains(&t.1.as_str()) && t.0[1] > d.texts[0].0[1] + screen[1] * 0.25);
                if let Some(at) = veil.filter(|_| h.m.alert.is_some()) {
                    d.texts.drain(..at);
                }
            });
            if h.m.alert.is_some() {
                assert!(drawn(|d| d.texts.len()) < 12);
                fits(&h, false, "what is asked");
                h.tap(vk::BACK);
            }
            h.tap(vk::DOWN);
        }
        // The longest that is said, and the search by keys and by pad.
        h.tab(1);
        h.m.note(format!("{} can be Jason only if Lucia is someone else. Choose for Lucia first.", "Lucia's Dad"), h.now);
        h.m.selected[1] = 1;
        h.tap(vk::RETURN);
        h.write("wwwwwwwwwwwwwwwwwwwwwwww");
        h.draw();
        fits(&h, true, "the search");
        h.m.by_pad = true;
        h.m.typing.as_mut().unwrap().col = 3;
        h.draw();
        fits(&h, true, "the letters");
        h.tap(vk::ESCAPE);
        h.m.by_pad = true;
        h.draw();
        fits(&h, false, "by pad");
    }
    // A screen of no use draws nothing and stops nothing.
    let mut h = hand();
    h.tap(vk::F3);
    for screen in [[0.0, 0.0], [f32::NAN, 1080.0], [1920.0, f32::INFINITY], [1.0, 1.0]] {
        h.screen = screen;
        h.draw();
        assert!(drawn(|d| d.calls.is_empty()));
    }
    h.screen = [640.0, 1136.0];
    h.draw();
    assert!(drawn(|d| !d.calls.is_empty()));
}

/// The four pages for the eye, in `MENU_DRAWN`: from the same calls PengVIn gets.
#[test]
fn drawn_for_the_eye() {
    let Ok(folder) = std::env::var("MENU_DRAWN") else { return };
    let mut h = hand();
    h.m.who = ["kat", "cal"];
    h.tap(vk::F3);
    let keep = |h: &mut Hand, name: &str| {
        h.wait(true);
        let calls = drawn(|d| d.calls.join("\n"));
        std::fs::write(std::path::Path::new(&folder).join(format!("{name}.txt")), format!("size\t{} {}\n{calls}\n", h.screen[0], h.screen[1])).unwrap();
    };
    h.tab(1);
    keep(&mut h, "lucia");
    h.tab(0);
    h.go_to("abel");
    keep(&mut h, "jason");
    h.tap(vk::RETURN);
    keep(&mut h, "jason-chosen");
    h.tab(2);
    keep(&mut h, "options");
    h.tap(vk::DOWN);
    h.tap(vk::RETURN);
    keep(&mut h, "reset");
    h.tap(vk::BACK);
    h.tab(1);
    h.tap(vk::DOWN);
    h.tap(vk::RETURN);
    h.write("an");
    keep(&mut h, "search");
    h.m.by_pad = true;
    keep(&mut h, "search-pad");
    h.screen = [1280.0, 800.0];
    h.tap(vk::RETURN);
    h.m.by_pad = true;
    keep(&mut h, "deck");
}
