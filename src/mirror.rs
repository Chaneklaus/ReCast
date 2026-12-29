//! Mandy's own hairstyle among the ones of the salon and of the mirror (1.3.3, test e).
//!
//! The game's scripts ask for the options of such a menu with one routine (a list's address and how
//! many, 0x18 bytes each, the item first), and whether an option is to be had with another one. Read
//! 2026-12-18 in the running game: the mirror's hairstyles are such a list. A list of hairstyles is
//! answered with a copy of it that has one more, the first, in whose place Mandy wears her own hair
//! (`style::LUCIA_OWN`). Only a hairstyle the game has a picture's record for is shown (archive 80 of
//! data.rpf): test f added Lucia's everyday ponytail c3705dc9, which has none, and a6beb8f3, which
//! has, and only the second was seen. Of the 233 with one, the game's lists leave out six: one of
//! those stands for Mandy's own, so that no hairstyle is lost. Without the mod Lucia has that one.
//!
//! Mandy's other hairstyles work the same way, each through a game hairstyle that looks like it
//! (`looks::Hair::stand`), and so does her make-up (`MAKEUP`). While the player is Mandy they are free and
//! never locked as too long; otherwise the game's prices are restored.
//!
//! Trial 11: any other woman in Lucia's place (`settings::styled`) has the first of them and the make-up,
//! as "<her name> Default": nothing of the game's over her own look, which needs nothing known of her.
//! Trial 12: and the other hairstyles and make-ups of her own looks, by the table of `looks`, each with
//! the picture and the name of the game's that stands for it.
//!
//! The same for a man in Jason's place, with the hairstyles and the beards of the barber's and the mirror's.
//! There the item that stands for his own look's is Jason's own (`looks::JASONS_HAIR`, `looks::JASONS_BEARD`),
//! which nobody else is given. Jason himself has the game's menus, prices and lengths: all of this is asked
//! of who is played now.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use crate::hook::{self, Patch, Regs};
use crate::style::{self, Part};
use crate::{looks, mem, settings, wears::{self, say}};

/// "The options of this menu": out, the menu, its part, a part of that. And its one call.
const OPTIONS: usize = 0x3e9_bf10;
const OPTIONS_SITE: usize = 0x3e8_da34;
/// "Is this option to be had": the option, the place's list, what the story has changed in it, the
/// kind of option. And its one call.
const TO_BE_HAD: usize = 0x3e9_b220;
const TO_BE_HAD_SITE: usize = 0x3e8_e0c7;

const EACH: usize = 0x18;
/// A hairstyle with a record that none of the game's lists has (read 2026-12-18), "Long Wavy Ponytail
/// & Framing": Mandy's own hair on her. It has to be a long one: the mirror offers only what can be
/// made of the hairstyle chosen last ("Current hair is too short"), and goes by the one picked here,
/// not by the hair she is seen with.
pub const OURS: u32 = 0x8f90_32d6;
/// Its name in the game's texts: shown as Mandy's (`called`).
pub const LABEL: u32 = 0xd7f1_550b;
/// "Straight Lob & Wide Headband" and "High Twin Buns", in none of the game's lists. Other mods' salons sell
/// them: they go on her as any other.
pub const TRIED: [u32; 2] = [0x140a_2f46, 0x0ed3_b80b];
/// The variants of Mandy's hairstyles.
const PLAIN: u32 = 0x44e2_1c90;
const PONYTAIL_VARIANTS: [u32; 3] = [PLAIN, 0xc9da_2588, 0x5981_c47e];

/// The hairstyles put in the lists for who plays this lead, in order: the default, then the game's that
/// stand for their own (`looks`). None for Jason himself.
fn hairstyles(lead: usize) -> Vec<u32> {
    let first = if lead == 0 { Some(OURS) } else { looks::now(lead).map(|_| looks::JASONS_HAIR) };
    first.into_iter().chain(looks::now(lead).into_iter().flat_map(|l| l.hair).map(|h| h.stand)).collect()
}

/// The same of the make-ups.
fn makeups(lead: usize) -> Vec<u32> {
    let first = (lead == 0).then_some(MAKEUP);
    first.into_iter().chain(looks::now(lead).into_iter().flat_map(|l| l.makeup).map(|m| m.stand)).collect()
}

/// The same of the beards, items of one to four pieces: Jason's place only.
fn beards(lead: usize) -> Vec<u32> {
    let him = looks::now(lead).filter(|_| lead == 1);
    him.map(|_| looks::JASONS_BEARD).into_iter().chain(him.into_iter().flat_map(|l| l.beard).map(|b| b.stand)).collect()
}

/// The game's make-up that stands for Mandy's own.
pub const MAKEUP: u32 = 0x1b3f_cbdd;
/// The item whose texts are shown for `BARE`: the game's "No Makeup". (`MAKEUP` has those of `OURS`.)
const BARE_NAMED: u32 = 0x184f_a700;
/// The one that stands for a woman's own look without make-up: in no list of the game's either, with a picture
/// and no name. Its price is made free as that one's (`free`).
pub const BARE: u32 = 0x5549_e0bc;
/// The key of a free price.
const FREE: u32 = 0x3b79_583b;
/// The key of a salon price.
const SALON: u32 = 0xc96f_ec6b;

/// Whether an option stands for one of the own of who plays this lead.
pub fn is_ours(lead: usize, item: u32) -> bool {
    if lead == 1 {
        return hairstyles(lead).contains(&item) || beards(lead).contains(&item);
    }
    matches!(item, OURS | MAKEUP) || looks::now(lead).is_some_and(|l| l.hair.iter().any(|h| h.stand == item) || l.makeup.iter().any(|m| m.stand == item))
}

/// The same of a piece in an outfit, where a make-up is told by its face.
pub fn is_ours_in(lead: usize, piece: u32) -> bool {
    is_ours(lead, piece) || looks::now(lead).is_some_and(|l| l.makeup.iter().any(|m| m.face == piece))
}

/// Who is played now as someone with hair and make-up of their own to offer.
fn played() -> Option<usize> {
    (0..settings::LEADS).find(|lead| wears::styled_played(*lead))
}

/// What is said after her name in a text of `labels`: her own look's hair and make-up, and none. `BARE` has no
/// name of its own (`BARE_NAMED`).
pub fn named(label: u32) -> Option<&'static str> {
    match label {
        LABEL => Some("Default"),
        BARE_NAMED => Some("No Makeup"),
        _ => None,
    }
}

/// The texts of `named`.
pub fn labels() -> impl Iterator<Item = u32> {
    [LABEL, BARE_NAMED].into_iter()
}

/// The piece Mandy wears for one chosen: her own hairstyle for one that stands for it, else the same. On
/// anyone else `looks::Looks::on` tells it.
pub fn hers_for(piece: (u32, u32)) -> (u32, u32) {
    if !settings::mandy(0) {
        return piece;
    }
    let Some(h) = looks::now(0).and_then(|l| l.hair.iter().find(|h| h.stand == piece.0)) else { return piece };
    let variant = if matches!(h.own, 0xf7d5_f3de | 0x8833_040c) && PONYTAIL_VARIANTS.contains(&piece.1) { piece.1 } else { PLAIN };
    (h.own, variant)
}

/// Each lead's hairstyles, as a menu and its part: the mirror's, and the salon's or the barber's.
const PLACES: [&[(u32, u32)]; settings::LEADS] =
    [&[(0xf524_4559, 0x30eb_82c6), (0x1546_fb62, 0x5df1_7709)], &[(0xe993_ec0d, 0x30eb_82c6), (0x50d3_744e, 0x5df1_7709)]];
/// The same of Jason's beards.
const BEARDS: [(u32, u32); 2] = [(0xe993_ec0d, 0x509d_e9c8), (0x50d3_744e, 0x9d46_8cd0)];
/// The barber's parts that those two ("Standard") are parts of.
const BARBER: u32 = 0x50d3_744e;
const HAIRSTYLES: u32 = 0x30eb_82c6;
const FACIAL_HAIR: u32 = 0x509d_e9c8;

/// The make-ups' menus.
const MAKEUPS: u32 = 0x114c_7bd5;
const SIGNATURE: u32 = 0x7710_1e3f;

/// What is put in a menu's list for who plays this lead, and what kind the list must be.
fn offered(lead: usize, menu: u32, part: u32, sub: u32) -> Option<(Vec<u32>, Part)> {
    if lead == 1 {
        looks::now(lead)?;
        // The barber's may be asked for as a part of a part, as the salon's make-ups are.
        let part = if menu == BARBER && matches!(part, HAIRSTYLES | FACIAL_HAIR) { sub } else { part };
        let is = |places: &[(u32, u32)]| places.contains(&(menu, part));
        return if is(PLACES[lead]) {
            Some((hairstyles(lead), Part::Hair))
        } else {
            is(&BEARDS).then(|| (beards(lead), Part::Beard))
        };
    }
    if PLACES[lead].contains(&(menu, part)) {
        return Some((hairstyles(lead), Part::Hair));
    }
    let makeup = PLACES[lead].iter().any(|p| p.0 == menu) && (part == SIGNATURE || part == MAKEUPS && matches!(sub, 0 | MAKEUPS | SIGNATURE));
    makeup.then(|| (makeups(lead), Part::Makeup))
}

/// The length of a hairstyle as the mirror asks for it: hers are never too long as Mandy, and the
/// game's own are answered as they are.
const PROPERTY: usize = 0x3eb_0f40;
const PROPERTY_SITE: usize = 0x3e8_63ba;
const LENGTH: u32 = 0xd35f_809f;
/// A hairstyle of the shortest length.
const SHORTEST: u32 = 0xcce8_414e;
/// Pieces of the barber's beards, one of the shortest length ("5 O'Clock Shadow") and one of the longest.
/// The length of a beard is asked of its pieces, and of the item itself when none has one (read in the
/// scripts 2026-12-22, `looks::Kit::main`).
const SHORTEST_BEARD: u32 = 0x1f9f_4954;
const LONGEST_BEARD: u32 = 0x2bae_f245;
/// The routine that gives an item's texts, and its call.
const TEXTS: usize = 0x1a8_7a70;
const TEXTS_SITE: usize = 0x3e8_cf9b;
/// The routine that gives an item's price record, or 0.
const PRICE: usize = 0x333_9860;

static BASE: AtomicUsize = AtomicUsize::new(0);

/// The lists answered: the game's address and count, and ours, never freed (a menu may be open).
static LISTS: Mutex<Vec<(usize, usize, &'static [u8])>> = Mutex::new(Vec::new());
static SAID: Mutex<Option<HashSet<(u64, u64)>>> = Mutex::new(None);

/// The kind of a list's item: a beard's is no piece.
fn kind_of(item: u32) -> Option<Part> {
    looks::kit(item).map(|_| Part::Beard).or_else(|| style::part(item))
}

/// The list with ours at its start, in order, or `None` if it is not of `kind` or begins with them already.
/// One the game's list has too is moved there.
fn with_ours(list: &[u8], add: &[u32], kind: Part) -> Option<Vec<u8>> {
    let items: Vec<u32> = list.chunks_exact(EACH).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    if items.len() < 2 || items.iter().any(|i| kind_of(*i) != Some(kind)) {
        return None;
    }
    let mut out = Vec::with_capacity(list.len() + add.len() * EACH);
    for (_, a) in add.iter().enumerate().filter(|(i, a)| !add[..*i].contains(a)) {
        // All else of a new one as the game's last one has it.
        let at = items.iter().position(|x| x == a).unwrap_or(items.len() - 1);
        out.extend_from_slice(&a.to_le_bytes());
        out.extend_from_slice(&list[at * EACH + 4..(at + 1) * EACH]);
    }
    for (one, _) in list.chunks_exact(EACH).zip(&items).filter(|(_, i)| !add.contains(i)) {
        out.extend_from_slice(one);
    }
    (out != list).then_some(out)
}

fn once(a: u64, b: u64) -> bool {
    SAID.lock().is_ok_and(|mut s| {
        let s = s.get_or_insert_with(HashSet::new);
        s.len() < 600 && s.insert((a, b))
    })
}

/// A price changed by `free`, so that it can be restored.
struct Paid {
    item: u32,
    record: usize,
    /// How many it asked for, as it was.
    asked: u32,
    /// The record the game finds first for a free price, once this one is: some have one of their own.
    first: usize,
}
static PAID: Mutex<Vec<Paid>> = Mutex::new(Vec::new());

type Options = unsafe extern "win64" fn(*mut u8, u32, u32, u32) -> u64;
type ToBeHad = unsafe extern "win64" fn(u32, u32, u32, u32) -> u8;

/// In place of the one call of `OPTIONS`: the game's answer, with ours in it.
unsafe extern "win64" fn options(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let (out, menu, part, sub) = (regs.rcx as usize, regs.rdx as u32, regs.r8 as u32, regs.r9 as u32);
    // SAFETY: the routine the call was to, with the call's own values.
    unsafe {
        let game: Options = std::mem::transmute(BASE.load(Relaxed) + OPTIONS);
        game(out as *mut u8, menu, part, sub);
    }
    // The call is left out: the caller does not look at what it gives back.
    regs.rax = 1;
    // Restore the game's prices of what is not theirs now: of all of them when nobody styled is played.
    let played = played();
    // SAFETY: on the game's thread, within its own routine for the items.
    unsafe { paid_again(|item| played.is_some_and(|lead| is_ours(lead, item))) };
    let Some(lead) = played else { return };
    let (Some(at), Some(n)) = (mem::u64(out), mem::u32(out + 8)) else { return };
    let (at, n) = (at as usize, n as usize);
    if at < 0x1_0000 || n == 0 || n > 512 || !PLACES[lead].iter().any(|p| p.0 == menu) || mem::u32(out + 12) != Some(EACH as u32) {
        return;
    }
    let add = offered(lead, menu, part, sub);
    let kind = add.as_ref().map(|a| a.1);
    if lead == 0 && kind == Some(Part::Hair) {
        crate::remembered::own_when_unworn(BASE.load(Relaxed));
        crate::remembered::tell(BASE.load(Relaxed));
    }
    let known = LISTS.lock().ok().and_then(|l| l.iter().find(|l| (l.0, l.1) == (at, n)).map(|l| l.2));
    let mut list = vec![0u8; n * EACH];
    if !mem::bytes(at, &mut list) {
        return;
    }
    // Jason's with what is in them also where nothing is put in: which of the barber's it is.
    let told = match (lead, kind_of(u32::from_le_bytes([list[0], list[1], list[2], list[3]]))) {
        (0, first) => kind == Some(Part::Hair) || first == Some(Part::Makeup),
        (_, first) => matches!(first, Some(Part::Hair | Part::HairColor | Part::Beard)),
    };
    if told && once(u64::from(menu) << 32 | u64::from(part), u64::from(sub) << 32 | n as u64) {
        let items: Vec<String> = list.chunks_exact(EACH).take(16).map(|c| format!("{:08x}", u32::from_le_bytes([c[0], c[1], c[2], c[3]]))).collect();
        say(format_args!("mirror: the options of {menu:08x} {part:08x} {sub:08x}: {n}: {}", items.join(" ")));
    }
    let Some((add, kind)) = add else { return };
    // SAFETY: on the game's thread, within its own routine for the items.
    let (add, not): (Vec<u32>, Vec<u32>) = add.into_iter().partition(|a| unsafe { free(*a) });
    for item in not {
        if once(u64::from(item), 0) {
            say(format_args!("mirror: {}'s own {item:08x} is NOT offered: it has no free price nor the one to be changed, and would be refused when chosen", settings::character(lead).name));
        }
    }
    let Some(new) = with_ours(&list, &add, kind) else { return };
    let ours = match known {
        // The game may have put another list at the same address since.
        Some(o) if o == new => o,
        _ => {
            let new: &'static [u8] = Box::leak(new.into_boxed_slice());
            if let Ok(mut l) = LISTS.lock() {
                l.retain(|l| (l.0, l.1) != (at, n));
                l.push((at, n, new));
            }
            let what = match kind {
                Part::Hair => "hairstyles",
                Part::Beard => "beards",
                _ => "make-ups",
            };
            say(format_args!("mirror: {}'s own {what} ({}) are the first in {menu:08x} {part:08x} {sub:08x}: {} now", settings::character(lead).name, add.len(), new.len() / EACH));
            new
        }
    };
    mem::write_u64(out, ours.as_ptr() as u64);
    mem::write_u32(out + 8, (ours.len() / EACH) as u32);
}

/// The record of an item's price, or 0.
unsafe fn price(item: u32, key: u32) -> usize {
    // SAFETY: the game's own routine, which only reads.
    unsafe {
        let ask: unsafe extern "win64" fn(u32, u32) -> usize = std::mem::transmute(BASE.load(Relaxed) + PRICE);
        ask(item, key)
    }
}

/// Whether one of ours is free, making it so if needed; `paid_again` restores it. Some have both prices, a
/// free one and a salon's: the second is made free too, as the salon asks for its own.
unsafe fn free(item: u32) -> bool {
    // SAFETY: the caller's.
    let (record, had) = unsafe { (price(item, SALON), price(item, FREE) != 0) };
    let (Some(asked), Ok(mut paid)) = (mem::u32(record + 0x18), PAID.lock()) else { return had };
    if record == 0 || !made_free(record) {
        return had;
    }
    // SAFETY: the caller's.
    paid.push(Paid { item, record, asked, first: unsafe { price(item, FREE) } });
    if once(u64::from(item), 1) {
        say(format_args!("mirror: the own {item:08x} had a price of a salon's{}: free while it stands for theirs", if had { " too" } else { " only" }));
    }
    true
}

/// Restores the prices `free` changed, but of those still `hers`.
unsafe fn paid_again(hers: impl Fn(u32) -> bool) {
    let Ok(mut all) = PAID.lock() else { return };
    let (still, back): (Vec<Paid>, Vec<Paid>) = all.drain(..).partition(|p| hers(p.item));
    *all = still;
    for Paid { item, record, asked, first } in back {
        // Only if it is still that item's record.
        // SAFETY: the caller's.
        let done = unsafe { price(item, FREE) } == first && first != 0 && made_paid(record, asked);
        if once(u64::from(item), 2 + u64::from(done)) {
            say(format_args!("mirror: {item:08x} is nobody's own now: it {}", if done { "costs what it did" } else { "has another price record: left as it is" }));
        }
    }
}

/// Makes a price record free.
fn made_free(record: usize) -> bool {
    let Some(asked) = mem::u32(record + 0x18) else { return false };
    mem::u32(record) == Some(SALON) && asked & 0xffff <= 4 && mem::write_u32(record + 0x18, asked & 0xffff_0000) && mem::write_u32(record, FREE)
}

/// Restores a price record.
fn made_paid(record: usize, asked: u32) -> bool {
    mem::u32(record) == Some(FREE) && mem::u32(record + 0x18) == Some(asked & 0xffff_0000) && mem::write_u32(record, SALON) && mem::write_u32(record + 0x18, asked)
}

/// The hairstyle whose length is to be told. `hers`: the one owned is one of her own.
fn measured(item: u32, property: u32, played: impl FnOnce() -> Option<usize>, hers: impl FnOnce(usize) -> bool) -> u32 {
    let lead = if property == LENGTH { played().filter(|lead| hairstyles(*lead).contains(&item)) } else { None };
    let Some(lead) = lead else { return item };
    if hers(lead) {
        OURS
    } else {
        SHORTEST
    }
}

/// The same in Jason's place, of a hairstyle, or of a beard's piece (or item): `ours`, those offered as his
/// own; `main`, what the length of an item is asked by; `owned`, the barber's in the inventory. Nothing is
/// changed when that is not known, nor where it is measured by the same piece: they are as long.
fn measured_his(asked: u32, ours: &[u32], main: impl Fn(u32) -> u32, owned: impl FnOnce() -> Vec<u32>, [short, long]: [u32; 2]) -> u32 {
    if !ours.iter().any(|o| main(*o) == asked) {
        return asked;
    }
    let owned = owned();
    if owned.is_empty() {
        asked
    } else if owned.iter().all(|o| ours.contains(o)) {
        long
    } else if owned.iter().any(|o| main(*o) == asked) {
        asked
    } else {
        short
    }
}

/// Whether the hairstyle the leads own is one of her own; unknown or mixed counts as the game's.
fn all_hers(lead: usize, owned: &[(usize, u32)]) -> bool {
    let hers = hairstyles(lead);
    !owned.is_empty() && owned.iter().all(|o| hers.contains(&o.1))
}

/// `all_hers` now, cached for a few ms.
fn hers_in_inventory(lead: usize) -> bool {
    const KEPT: u64 = 8;
    static SINCE: OnceLock<Instant> = OnceLock::new();
    /// When (ms, from 1) and the answer, in the low bit.
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = SINCE.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1;
    let last = LAST.load(Relaxed);
    if last != 0 && now - (last >> 1).min(now) < KEPT {
        return last & 1 != 0;
    }
    let hers = all_hers(lead, &crate::remembered::owned(BASE.load(Relaxed)));
    LAST.store(now << 1 | u64::from(hers), Relaxed);
    hers
}

/// The barber's hairstyle or beard in the inventory, read again after a few ms.
fn his_in_inventory(kind: Part) -> Vec<u32> {
    static LAST: [Mutex<Option<(Instant, Vec<u32>)>>; 2] = [const { Mutex::new(None) }; 2];
    let beard = kind == Part::Beard;
    let Ok(mut last) = LAST[usize::from(beard)].lock() else { return Vec::new() };
    if let Some((_, owned)) = last.as_ref().filter(|l| l.0.elapsed().as_millis() < 8) {
        return owned.clone();
    }
    let base = BASE.load(Relaxed);
    let owned = if beard { crate::remembered::owned_beard(base, |i| looks::kit(i).is_some()) } else { crate::remembered::owned_hair(base, looks::barbers_hair) };
    let owned: Vec<u32> = owned.into_iter().map(|o| o.1).collect();
    if once(2 + u64::from(beard), owned.first().copied().unwrap_or(0).into()) {
        let what = if beard { "beard" } else { "hairstyle" };
        say(format_args!("mirror: the length of Jason's {what} is asked for; in the inventory: {owned:08x?}{}", if owned.is_empty() { " (not known: lengths are left as the game has them)" } else { "" }));
    }
    *last = Some((Instant::now(), owned.clone()));
    owned
}

/// What the length asked for in Jason's place is told by.
fn told_his(asked: u32) -> u32 {
    if looks::measures_beard(asked) {
        let main = |i: u32| looks::kit(i).map_or(i, |k| k.main);
        return measured_his(asked, &beards(1), main, || his_in_inventory(Part::Beard), [SHORTEST_BEARD, LONGEST_BEARD]);
    }
    measured_his(asked, &hairstyles(1), |i| i, || his_in_inventory(Part::Hair), [SHORTEST, OURS])
}

/// The item whose texts are to be given: "<their name> Default" (`called`) for what stands for the look's own.
fn texts_of(item: u32, played: impl FnOnce() -> Option<usize>) -> u32 {
    let (lead, named) = match item {
        MAKEUP => (0, OURS),
        BARE => (0, BARE_NAMED),
        looks::JASONS_HAIR | looks::JASONS_BEARD => (1, OURS),
        _ => return item,
    };
    if played() == Some(lead) { named } else { item }
}

/// Before the call that asks for a property.
unsafe extern "win64" fn property(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let item = regs.rcx as u32;
    let player = if regs.rdx as u32 == LENGTH { played() } else { None };
    let told = if player == Some(1) { told_his(item) } else { measured(item, regs.rdx as u32, || player, hers_in_inventory) };
    if told != item {
        regs.rcx = u64::from(told);
    }
}

/// Before the call that asks for texts.
unsafe extern "win64" fn texts(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let item = regs.rcx as u32;
    let told = texts_of(item, played);
    if told != item {
        regs.rcx = u64::from(told);
    }
}

/// Before the availability call: ours are always to be had.
unsafe extern "win64" fn to_be_had(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let (item, place, story, kind) = (regs.rcx as u32, regs.rdx as u32, regs.r8 as u32, regs.r9 as u32);
    regs.rax = 0;
    if !played().is_some_and(|lead| is_ours(lead, item)) {
        return;
    }
    // SAFETY: the routine the call was to, with the call's own values.
    let game = unsafe {
        let ask: ToBeHad = std::mem::transmute(BASE.load(Relaxed) + TO_BE_HAD);
        ask(item, place, story, kind)
    };
    if once(u64::from(item) << 32 | u64::from(place), u64::from(story) << 32 | u64::from(kind)) {
        say(format_args!("mirror: is {item:08x} to be had in {place:08x} ({story:08x}, kind {kind:08x}): {}, ours: yes", if game != 0 { "yes" } else { "no" }));
    }
    // Only the low byte is looked at.
    regs.rax = 1;
}

/// Apart from the mod's other hooks: when these cannot be placed, all else works.
pub fn install(base: usize) {
    BASE.store(base, Relaxed);
    let patches = || -> Result<Vec<Patch>, String> {
        Ok(vec![
            hook::redirect_call(base + OPTIONS_SITE, base + OPTIONS, options, true, "a menu's options")?,
            hook::redirect_call(base + TO_BE_HAD_SITE, base + TO_BE_HAD, to_be_had, true, "an option to be had")?,
        ])
    };
    crate::tile::install(base);
    match patches().and_then(|p| hook::write_live(&p)) {
        Ok(()) => {
            say(format_args!("mirror: 2 hooks placed"));
        }
        Err(e) => say(format_args!("mirror: NOT placed, the salon and the mirror have the game's options only: {e}")),
    }
    // Each hook is independent of the others.
    let length = hook::redirect_call(base + PROPERTY_SITE, base + PROPERTY, property, false, "a hairstyle's length");
    match length.and_then(|p| hook::write_live(&[p])) {
        Ok(()) => say(format_args!("mirror: their own hairstyles and beards are all long, and never too long")),
        Err(e) => say(format_args!("mirror: the length NOT placed, their own hairstyles can be too long after one of the game's: {e}")),
    }
    let texts = hook::redirect_call(base + TEXTS_SITE, base + TEXTS, texts, false, "an item's texts");
    match texts.and_then(|p| hook::write_live(&[p])) {
        Ok(()) => say(format_args!("mirror: their own make-up, hair and beard have their name")),
        Err(e) => say(format_args!("mirror: the texts NOT placed, their own make-up, hair and beard keep the game's names: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mandy's own hairstyles, and what is offered for them, as in trial 11.
    const MANDY_HAIR: [u32; 5] = [0x4f8b_73eb, 0xa039_49f3, 0x87d0_59e0, 0xf7d5_f3de, 0x8833_040c];
    const STANDS: [(u32, u32); 4] = [(0xf95f_2035, 0x87d0_59e0), (0x1a13_788b, 0xa039_49f3), (0x0c51_7518, 0xf7d5_f3de), (0xf2dd_4d8d, 0x8833_040c)];
    const OFFERED: [u32; 5] = [OURS, STANDS[0].0, STANDS[1].0, STANDS[2].0, STANDS[3].0];

    /// With these picked in the two places.
    fn with<T>(lucia: &'static str, jason: &'static str, f: impl FnOnce() -> T) -> T {
        settings::PICKED.with(|p| p.set([Some(lucia), Some(jason)]));
        let out = f();
        settings::PICKED.with(|p| p.set([None, None]));
        out
    }

    fn list(items: &[u32]) -> Vec<u8> {
        let mut out = Vec::new();
        for i in items {
            out.extend(i.to_le_bytes());
            out.extend(0xd3b3_60c4u32.to_le_bytes());
            out.extend([0; 16]);
        }
        out
    }

    /// The mirror's list as read in the running game on 2026-12-18.
    #[test]
    fn one_more_hairstyle() {
        let game = list(&[0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d, 0x9121_fb18]);
        let ours = with_ours(&game, &[OURS], Part::Hair).unwrap();
        assert_eq!(ours, list(&[OURS, 0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d, 0x9121_fb18]));
        assert!(ours.ends_with(&game));
        // Not twice, and not in a list of make-up.
        assert!(with_ours(&ours, &[OURS], Part::Hair).is_none());
        assert!(with_ours(&list(&[0xee50_91b3, 0x0b87_cc21, 0x515a_57c5]), &[OURS], Part::Hair).is_none());
        assert!(with_ours(&[], &[OURS], Part::Hair).is_none());
        // Mandy has her own hair in its place.
        assert!(style::chosen(&[(OURS, 0x44e2_1c90)], &[], false).is_empty());
        // These are the game's.
        for item in TRIED {
            assert_eq!(style::chosen(&[(item, PLAIN)], &[], false), [(item, PLAIN)]);
        }
    }

    /// Several are added at once, each only once.
    #[test]
    fn each_of_ours_once() {
        let game = list(&[0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d]);
        let more = [OURS, 0xa6be_b8f3];
        let ours = with_ours(&game, &more, Part::Hair).unwrap();
        assert_eq!(ours, list(&[OURS, 0xa6be_b8f3, 0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d]));
        assert!(with_ours(&ours, &more, Part::Hair).is_none());
        // One already there: moved to its place among ours, with all the game had with it.
        let mut half = list(&[0x1d01_3211, 0xa6be_b8f3, 0xf37f_3a4b]);
        half[EACH + 9] = 7;
        let mut moved = list(&[OURS, 0xa6be_b8f3, 0x1d01_3211, 0xf37f_3a4b]);
        moved[EACH + 9] = 7;
        assert_eq!(with_ours(&half, &more, Part::Hair).unwrap(), moved);
        // The first already there: the second goes in after it.
        let first = list(&[OURS, 0x1d01_3211, 0xf37f_3a4b]);
        assert_eq!(with_ours(&first, &more, Part::Hair).unwrap(), list(&[OURS, 0xa6be_b8f3, 0x1d01_3211, 0xf37f_3a4b]));
        // The same asked twice: once.
        assert_eq!(with_ours(&game, &[OURS, OURS], Part::Hair).unwrap(), list(&[OURS, 0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d]));
        // Only the stand-ins are offered.
        assert_eq!(OFFERED[0], OURS);
        assert!(MANDY_HAIR.iter().all(|h| !OFFERED.contains(h) && !TRIED.contains(h)));
        let all = with_ours(&game, &OFFERED, Part::Hair).unwrap();
        assert_eq!(all, list(&[OURS, 0xf95f_2035, 0x1a13_788b, 0x0c51_7518, 0xf2dd_4d8d, 0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d]));
    }

    /// The hairstyles that stand for Mandy's own are distinct and are not Lucia's.
    #[test]
    fn the_ones_that_stand_for_hers() {
        let seen = [
            0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d, 0x9121_fb18, 0xdeea_2f5c, 0xa6be_b8f3, 0x4c94_0760, 0x0497_8c49, 0xbf6f_f707, 0xe8cb_50f5,
            0xe5b0_81a3,
        ];
        for (item, hers) in STANDS {
            assert_eq!(style::part(item), Some(Part::Hair), "{item:08x}");
            assert_eq!(style::part(hers), Some(Part::Hair), "{hers:08x}");
            assert!(MANDY_HAIR.contains(&hers) && hers != MANDY_HAIR[0], "{hers:08x}");
            assert!(!seen.contains(&item) && !TRIED.contains(&item) && item != OURS && item != tile_mannequin());
            assert!(STANDS.iter().filter(|s| s.0 == item || s.1 == hers).count() == 1);
            assert!(is_ours(0, item) && is_ours_in(0, item));
            assert_eq!(style::chosen(&[(item, PLAIN)], &[], false), [(item, PLAIN)]);
        }
        assert!(is_ours(0, OURS) && !is_ours(0, MANDY_HAIR[1]) && !is_ours(0, TRIED[0]));
        let table: Vec<(u32, u32)> = looks::now(0).unwrap().hair.iter().map(|h| (h.stand, h.own)).collect();
        assert_eq!(table, STANDS);
        assert_eq!((hairstyles(0), makeups(0)), (OFFERED.to_vec(), vec![MAKEUP]));
        assert_eq!(named(LABEL), Some("Default"));
        // The others keep the game's names.
        assert_eq!(named(0xdd71_e0f4), None);
        assert_eq!(named(0x1234_5678), None);
        assert_eq!(labels().collect::<Vec<_>>(), [LABEL, BARE_NAMED]);
        assert_eq!((named(BARE_NAMED), named(TRIED[0])), (Some("No Makeup"), None));
    }

    /// Trial 12: any other woman has her default, then her own of the table, and nothing of Mandy's.
    #[test]
    fn another_woman_has_her_own() {
        with("vicki", "jason", || {
            assert!(settings::styled(0));
            let vicki = looks::now(0).unwrap();
            let hair: Vec<u32> = [OURS].into_iter().chain(vicki.hair.iter().map(|h| h.stand)).collect();
            assert!(hair.len() > 1 && hairstyles(0) == hair);
            for (menu, part) in PLACES[0] {
                assert!(offered(0, *menu, *part, 0) == Some((hair.clone(), Part::Hair)));
                assert!(offered(0, *menu, MAKEUPS, 0) == Some((makeups(0), Part::Makeup)));
            }
            assert!(is_ours(0, OURS) && is_ours(0, MAKEUP));
            for (item, _) in STANDS.iter().filter(|s| !hair.contains(&s.0)) {
                // The game's own hairstyle, with its length, and on her as it is.
                assert!(!is_ours(0, *item));
                assert_eq!(hers_for((*item, PLAIN)), (*item, PLAIN));
                assert_eq!(measured(*item, LENGTH, || Some(0), |_| true), *item);
                assert!(!all_hers(0, &[(1, *item)]));
            }
            // Never locked as too long.
            for item in &hair {
                assert_eq!(measured(*item, LENGTH, || Some(0), |_| false), SHORTEST);
                assert_eq!(measured(*item, LENGTH, || Some(0), |l| all_hers(l, &[(1, *item)])), OURS);
            }
            // Hers chosen: nothing goes over her own hair (Vicki's 49ac91c5) and make-up.
            let own = [(0x49ac_91c5, PLAIN)];
            assert!(vicki.on(&[(OURS, PLAIN), (MAKEUP, PLAIN)], &own, false, |_| false).style.is_empty());
        });
        assert_eq!(hairstyles(0), OFFERED);
    }

    /// Everyone of the table: what is offered for each is an item of its kind, once, and theirs alone.
    #[test]
    fn everyones_own() {
        for l in &crate::looks_women::ALL {
            let who = crate::everyone::ALL.iter().find(|c| c.2 == l.key).unwrap().0;
            with(who, "jason", || {
                assert!(settings::styled(0), "{who}");
                let (hair, makeup) = (hairstyles(0), makeups(0));
                assert_eq!((hair.len(), makeup.len()), (1 + l.hair.len(), 1 + l.makeup.len()));
                assert_eq!((hair[0], makeup[0]), (OURS, MAKEUP));
                assert!(hair.iter().all(|h| style::part(*h) == Some(Part::Hair) && !TRIED.contains(h) && *h != tile_mannequin()), "{who}");
                assert!(makeup.iter().all(|m| style::part(*m) == Some(Part::Makeup) && *m != BARE_NAMED), "{who}");
                for (all, list) in [(&hair, [0x1d01_3211, 0xf37f_3a4b]), (&makeup, [0xee50_91b3, 0x515a_57c5])] {
                    assert!((0..all.len()).all(|i| !all[..i].contains(&all[i])), "{who}");
                    let kind = style::part(all[0]).unwrap();
                    let new = with_ours(&self::list(&list), all, kind).unwrap();
                    assert!(new.starts_with(&self::list(all)) && new.len() / EACH == all.len() + list.iter().filter(|i| !all.contains(i)).count(), "{who}");
                }
                assert!(hair.iter().chain(&makeup).all(|i| is_ours(0, *i)) && l.makeup.iter().all(|m| is_ours_in(0, m.face)));
            });
        }
    }

    /// Each man as Jason has his default and his own of the table, at the mirror and at the barber's, and what
    /// Lucia's place has is as without him: with nobody there, with Mandy, or with another woman.
    #[test]
    fn a_man_as_jason() {
        for l in &crate::looks_men::ALL {
            let who = crate::everyone::ALL.iter().find(|c| c.2 == l.key).unwrap().0;
            for lucia in ["lucia", "mandy", "vicki"] {
                let alone = with(lucia, "jason", || (hairstyles(0), makeups(0), settings::styled(0)));
                with(lucia, who, || {
                    assert_eq!((hairstyles(0), makeups(0), settings::styled(0)), alone, "{lucia} and {who}");
                    assert!(settings::styled(1) && beards(0).is_empty() && makeups(1).is_empty(), "{who}");
                    let (hair, beard) = (hairstyles(1), beards(1));
                    assert_eq!(hair, [looks::JASONS_HAIR].into_iter().chain(l.hair.iter().map(|h| h.stand)).collect::<Vec<_>>());
                    assert_eq!(beard, [looks::JASONS_BEARD].into_iter().chain(l.beard.iter().map(|b| b.stand)).collect::<Vec<_>>());
                    for (menu, part, sub) in [(0xe993_ec0d, 0x30eb_82c6, 0), (BARBER, 0x5df1_7709, 0), (BARBER, HAIRSTYLES, 0x5df1_7709)] {
                        assert!(offered(1, menu, part, sub) == Some((hair.clone(), Part::Hair)) && (sub != 0 || offered(0, menu, part, sub).is_none()));
                    }
                    for (menu, part, sub) in [(0xe993_ec0d, 0x509d_e9c8, 0), (BARBER, 0x9d46_8cd0, 0), (BARBER, FACIAL_HAIR, 0x9d46_8cd0)] {
                        assert!(offered(1, menu, part, sub) == Some((beard.clone(), Part::Beard)) && offered(0, menu, part, sub).is_none());
                    }
                    // Not in the barber's other parts, nor in Lucia's menus.
                    for (menu, part, sub) in [(BARBER, 0x692e_cc91, 0), (BARBER, HAIRSTYLES, 0x1eea_4fdb), (BARBER, FACIAL_HAIR, 0x67ec_88ad), (0xe993_ec0d, 0x036d_361e, 0), (0xf524_4559, 0x30eb_82c6, 0), (0xf524_4559, MAKEUPS, 0)] {
                        assert!(offered(1, menu, part, sub).is_none(), "{menu:08x} {part:08x}");
                    }
                    assert!(hair.iter().chain(&beard).all(|i| is_ours(1, *i) && !is_ours(0, *i)) && !is_ours(1, OURS) && !is_ours(1, MAKEUP));
                    let new = with_ours(&list(&[0xcce8_414e, 0x1db8_7671]), &hair, Part::Hair).unwrap();
                    assert!(new.starts_with(&list(&hair)) && new.len() / EACH == hair.len() + [0xcce8_414e, 0x1db8_7671].iter().filter(|i| !hair.contains(i)).count());
                    let games = [0x8806_044f, 0x35c8_dfd6, 0xd125_9691, 0x195a_26f5];
                    let new = with_ours(&list(&games), &beard, Part::Beard).unwrap();
                    assert!(new.starts_with(&list(&beard)) && new.len() / EACH == beard.len() + games.iter().filter(|i| !beard.contains(i)).count());
                });
            }
        }
        // A beard is not put among the hairstyles, nor the other way round.
        assert!(with_ours(&list(&[0xcce8_414e, 0x1db8_7671]), &[looks::JASONS_BEARD], Part::Beard).is_none());
        assert!(with_ours(&list(&[0x8806_044f, 0x35c8_dfd6]), &[looks::JASONS_HAIR], Part::Hair).is_none());
        // His name for them only while he is played; as Lucia or as Jason himself, the game's.
        for item in [looks::JASONS_HAIR, looks::JASONS_BEARD] {
            assert_eq!([Some(1), Some(0), None].map(|p| texts_of(item, || p)), [OURS, item, item]);
        }
        for item in [MAKEUP, BARE] {
            assert_eq!([Some(1), None].map(|p| texts_of(item, || p)), [item, item]);
        }
        assert_eq!([MAKEUP, BARE].map(|i| texts_of(i, || Some(0))), [OURS, BARE_NAMED]);
    }

    /// The lengths in Jason's place: his own are never locked, nor lock the game's; those keep their own.
    #[test]
    fn his_are_never_too_long() {
        let main = |i: u32| looks::kit(i).map_or(i, |k| k.main);
        let (stand, same, other) = (0x7b48_71c8, 0xd34b_1c10, 0x8806_044f);
        let ours = [looks::JASONS_BEARD, stand];
        let told = |asked: u32, owned: &[u32]| measured_his(main(asked), &ours, main, || owned.to_vec(), [SHORTEST_BEARD, LONGEST_BEARD]);
        assert_eq!((main(other), main(0xd76d_aa15), main(stand)), (SHORTEST_BEARD, LONGEST_BEARD, main(same)));
        for own in ours {
            // One of his own in the inventory is long, and one of the game's makes them short.
            assert_eq!((told(own, &ours[..1]), told(own, &ours[1..]), told(own, &[other])), (LONGEST_BEARD, LONGEST_BEARD, SHORTEST_BEARD));
            // Not known: as the game has it.
            assert_eq!(told(own, &[]), main(own));
        }
        // The game's with the same piece keeps its length in the inventory, and his is as long.
        assert_eq!((told(stand, &[same]), told(same, &[same])), (main(same), main(same)));
        assert_eq!((told(other, &[other]), told(other, &ours[..1])), (main(other), main(other)));
        let hair = |asked: u32, owned: u32| measured_his(asked, &[looks::JASONS_HAIR], |i| i, || vec![owned], [SHORTEST, OURS]);
        assert_eq!((hair(looks::JASONS_HAIR, looks::JASONS_HAIR), hair(looks::JASONS_HAIR, 0x1db8_7671), hair(0x1db8_7671, looks::JASONS_HAIR)), (OURS, SHORTEST, 0x1db8_7671));
    }

    /// Jason himself, a woman there or one nothing is known of: nothing, and Lucia's place as without them.
    #[test]
    fn nothing_for_others_in_jasons_place() {
        for (lucia, jason) in [("lucia", "jason"), ("mandy", "jason"), ("lucia", "kat"), ("kat", "andy"), ("mandy", "kat")] {
            let alone = with(lucia, "jason", || (hairstyles(0), makeups(0)));
            with(lucia, jason, || {
                assert_eq!((hairstyles(0), makeups(0)), alone, "{lucia} and {jason}");
                assert!(hairstyles(1).is_empty() && makeups(1).is_empty() && looks::now(1).is_none() && !settings::styled(1));
                for (menu, part) in PLACES[0] {
                    assert!(offered(1, *menu, *part, 0).is_none() && offered(1, *menu, MAKEUPS, 0).is_none());
                }
                assert!([OURS, MAKEUP, STANDS[0].0, looks::JASONS_HAIR, looks::JASONS_BEARD].iter().all(|i| !is_ours(1, *i) && !is_ours_in(1, *i)));
                assert!(beards(1).is_empty() && offered(1, 0xe993_ec0d, 0x30eb_82c6, 0).is_none() && offered(1, 0xe993_ec0d, 0x509d_e9c8, 0).is_none());
                assert!(!all_hers(1, &[(1, OURS)]));
            });
        }
        // Nobody changed: no own hair of anybody's, and nothing is offered, as nobody styled is played.
        with("lucia", "jason", || assert!(looks::now(0).is_none() && !settings::styled(0) && played().is_none()));
    }

    /// Chosen, one of them gives Mandy's own hairstyle.
    #[test]
    fn what_they_give() {
        assert_eq!(hers_for((0xf95f_2035, PLAIN)), (0x87d0_59e0, PLAIN));
        assert_eq!(hers_for((0x1a13_788b, 0xc9da_2588)), (0xa039_49f3, PLAIN));
        assert_eq!(hers_for((0x0c51_7518, 0xc9da_2588)), (0xf7d5_f3de, 0xc9da_2588));
        assert_eq!(hers_for((0xf2dd_4d8d, 0x5981_c47e)), (0x8833_040c, 0x5981_c47e));
        assert_eq!(hers_for((0xf2dd_4d8d, 0x1111_2222)), (0x8833_040c, PLAIN));
        // All else as it is.
        for p in [(OURS, PLAIN), (0x1d01_3211, 0xc9da_2588), (MANDY_HAIR[2], PLAIN), (0xee50_91b3, 7)] {
            assert_eq!(hers_for(p), p);
        }
        // Hers takes the place of her look's hair.
        let chosen: Vec<(u32, u32)> = style::chosen(&[(0x0c51_7518, PLAIN)], &[(MANDY_HAIR[0], PLAIN)], false).into_iter().map(hers_for).collect();
        assert_eq!(chosen, [(0xf7d5_f3de, PLAIN)]);
        assert!(style::gives_way(0, MANDY_HAIR[0], &chosen));
    }

    /// Only hers, and only as Mandy, are measured as `OURS`.
    #[test]
    fn all_of_hers_are_long() {
        for item in OFFERED {
            assert_eq!(measured(item, LENGTH, || Some(0), |_| true), OURS);
            assert_eq!(measured(item, LENGTH, || None, |_| true), item);
            assert_eq!(measured(item, 0xa752_f342, || Some(0), |_| true), item);
        }
        for other in [0, TRIED[0], MAKEUP, SHORTEST, 0x1d01_3211, 0x9121_fb18] {
            for hers in [true, false] {
                assert_eq!(measured(other, LENGTH, || Some(0), |_| hers), other);
            }
        }
    }

    /// None of Mandy's is ever locked; the game's keep their locks.
    #[test]
    fn hers_are_never_too_long() {
        let class = |item: u32| match item {
            SHORTEST => 1,
            0x1d01_3211 => 2,
            0xf95f_2035 => 5,
            0xf37f_3a4b => 6,
            0x96aa_2f0d => 7,
            0x8f90_32d6 | 0x1a13_788b | 0x0c51_7518 | 0xf2dd_4d8d | 0x9121_fb18 | 0x140a_2f46 => 8,
            _ => panic!("{item:08x}"),
        };
        let locked = |option: u32, inventory: u32, mandy: bool| {
            let told = |item| class(measured(item, LENGTH, || mandy.then_some(0), |l| all_hers(l, &[(1, inventory)])));
            told(option) > told(inventory)
        };
        let games = [0x1d01_3211, 0xf37f_3a4b, 0x96aa_2f0d, 0x9121_fb18];
        for inventory in OFFERED.into_iter().chain(games).chain([SHORTEST, TRIED[0]]) {
            for option in OFFERED {
                assert!(!locked(option, inventory, true), "{option:08x} with {inventory:08x}");
            }
            for option in games {
                let hers = OFFERED.contains(&inventory);
                assert_eq!(locked(option, inventory, true), !hers && class(option) > class(inventory), "{option:08x} with {inventory:08x}");
                assert_eq!(locked(option, inventory, false), class(option) > class(inventory));
            }
        }
        assert!(locked(0x1a13_788b, 0x96aa_2f0d, false) && !locked(0xf95f_2035, 0x96aa_2f0d, false));
        // Unknown or mixed: hers are still to be had.
        assert!(!all_hers(0, &[]) && !all_hers(0, &[(1, OURS), (2, 0x96aa_2f0d)]) && all_hers(0, &[(1, OURS), (2, 0x1a13_788b)]));
    }

    /// Her make-up is offered first in the make-up lists, and only there.
    #[test]
    fn her_own_make_up() {
        let (mirror, salon) = (0xf524_4559, 0x1546_fb62);
        for at in [(mirror, MAKEUPS, 0), (mirror, MAKEUPS, MAKEUPS), (salon, SIGNATURE, 0), (salon, MAKEUPS, SIGNATURE)] {
            assert!(offered(0, at.0, at.1, at.2) == Some((vec![MAKEUP], Part::Makeup)), "{at:x?}");
        }
        for at in [(salon, 0x6ea3_86e6, 0), (salon, MAKEUPS, 0x6ea3_86e6), (salon, 0x847f_5feb, 0), (0x1234_5678, MAKEUPS, 0)] {
            assert!(offered(0, at.0, at.1, at.2).is_none(), "{at:x?}");
        }
        assert!(PLACES[0].iter().all(|p| offered(0, p.0, p.1, 0) == Some((OFFERED.to_vec(), Part::Hair))));
        let game = list(&[0xee50_91b3, 0x0b87_cc21, 0x515a_57c5]);
        let ours = with_ours(&game, &[MAKEUP], Part::Makeup).unwrap();
        assert_eq!(ours, list(&[MAKEUP, 0xee50_91b3, 0x0b87_cc21, 0x515a_57c5]));
        assert!(with_ours(&ours, &[MAKEUP], Part::Makeup).is_none());
        assert!(with_ours(&list(&[0x1d01_3211, 0xf37f_3a4b]), &[MAKEUP], Part::Makeup).is_none());
        assert!(is_ours(0, MAKEUP) && !OFFERED.contains(&MAKEUP));
        assert_eq!(texts_of(MAKEUP, || Some(0)), OURS);
        assert_eq!(texts_of(MAKEUP, || None), MAKEUP);
        assert_eq!(texts_of(0xee50_91b3, || Some(0)), 0xee50_91b3);
        assert_eq!(named(BARE_NAMED), Some("No Makeup"));
    }

    /// Only a price of the expected kind is changed.
    #[test]
    fn a_price_made_free() {
        let mut record = [0u32; 12];
        record[..3].copy_from_slice(&[SALON, 1, 0x537e_e473]);
        record[6] = 0x0001_0001;
        assert!(made_free(record.as_ptr() as usize));
        assert_eq!(record[..7], [FREE, 1, 0x537e_e473, 0, 0, 0, 0x0001_0000]);
        // Not the expected one, or none.
        let before = record;
        assert!(!made_free(record.as_ptr() as usize) && !made_free(0));
        assert_eq!(record, before);
        // And back, only once.
        assert!(!made_paid(record.as_ptr() as usize, 0x0002_0001));
        assert_eq!(record, before);
        assert!(made_paid(record.as_ptr() as usize, 0x0001_0001));
        assert_eq!(record[..7], [SALON, 1, 0x537e_e473, 0, 0, 0, 0x0001_0001]);
        assert!(!made_paid(record.as_ptr() as usize, 0x0001_0001) && !made_paid(0, 1));
    }

    /// Prices are made free and restored; others are not offered.
    #[test]
    fn free_as_mandy_only() {
        static TABLE: OnceLock<usize> = OnceLock::new();
        const ONE: usize = 12;
        // The last two have both prices, in either order.
        const BOTH: [u32; 2] = [0x9121_fb18, 0x935c_3e48];
        const HAS: [(u32, u32); 10] =
            [(FREE, 0), (FREE, 0), (SALON, 1), (SALON, 1), (0x0c43_02ce, 1), (SALON, 1), (FREE, 0), (SALON, 1), (SALON, 1), (FREE, 0)];
        fn ours() -> impl Iterator<Item = u32> {
            OFFERED.into_iter().chain([MAKEUP])
        }
        // As the game's: of an item's records, the first with that key.
        unsafe extern "win64" fn ask(item: u32, key: u32) -> usize {
            let records = match BOTH.iter().position(|b| *b == item) {
                Some(b) => 6 + b * 2..8 + b * 2,
                None => ours().position(|o| o == item).map_or(0..0, |i| i..i + 1),
            };
            records.map(|i| TABLE.get().unwrap() + i * ONE * 4).find(|at| mem::u32(*at) == Some(key)).unwrap_or(0)
        }
        let mut table: Vec<u32> = HAS.iter().flat_map(|h| [h.0, 1, 0, 0, 0, 0, 0x0001_0000 | h.1, 0, 0, 0, 0, 0]).collect();
        let game = table.clone();
        TABLE.set(table.as_mut_ptr() as usize).unwrap();
        BASE.store((ask as *const () as usize).wrapping_sub(PRICE), Relaxed);
        let now = || (0..game.len()).map(|i| mem::u32(TABLE.get().unwrap() + i * 4).unwrap()).collect::<Vec<_>>();
        // SAFETY: `ask` only reads the table above.
        unsafe {
            for _ in 0..2 {
                let free: Vec<bool> = ours().map(|o| free(o)).collect();
                assert_eq!(free, [true, true, true, true, false, true]);
                assert!((0..6).all(|i| i == 4 || now()[i * ONE] == FREE && now()[i * ONE + 6] == 0x0001_0000));
                // Someone else than Mandy: only those that stand for hers cost again what they did.
                assert!(ours().filter(|o| super::free(*o)).count() == 5);
                paid_again(|o| o == OURS || o == MAKEUP);
                assert!((0..6).all(|i| i == 4 || now()[i * ONE] == if matches!(i, 0 | 5) { FREE } else { game[i * ONE] }));
                paid_again(|_| false);
                assert_eq!(now(), game);
                paid_again(|_| false);
                assert_eq!(now(), game);
            }
            for _ in 0..2 {
                assert!(BOTH.iter().all(|b| free(*b)));
                assert!((6..10).all(|i| now()[i * ONE] == FREE && now()[i * ONE + 6] == 0x0001_0000));
                assert!(BOTH.iter().all(|b| free(*b)) && PAID.lock().unwrap().len() == 2);
                paid_again(|o| o == BOTH[0]);
                assert!(now()[8 * ONE..] == game[8 * ONE..] && now()[7 * ONE] == FREE);
                paid_again(|_| false);
                assert_eq!(now(), game);
            }
            assert!(!free(0xf37f_3a4b));
        }
        BASE.store(0, Relaxed);
        // Said once each.
        assert!(!once(u64::from(MAKEUP), 1) && !once(u64::from(MAKEUP), 3) && once(u64::from(MAKEUP), 2));
        drop(table);
    }

    /// "Mandy Default" make-up removes only the make-up chosen before.
    #[test]
    fn her_make_up_alone_is_given_back() {
        let hers = [(MANDY_HAIR[0], PLAIN), (0x8ee4_1e40, PLAIN), (0x4ede_6da6, PLAIN), (0x5821_a41a, PLAIN), (0xb88e_9961, PLAIN)];
        let kept = [(0x1d01_3211, PLAIN), (0x0018_6f21, PLAIN), (0x025f_155a, PLAIN)];
        let with = |makeup: u32| style::chosen(&[&kept[..], &[(makeup, PLAIN)]].concat(), &hers, false);
        assert_eq!(with(0xf40e_f51f), [&kept[..], &[(0xf40e_f51f, PLAIN)]].concat());
        assert_eq!(with(MAKEUP), kept);
        assert_eq!(with(0xcd31_8bac), [&kept[..], &[(0xcd31_8bac, PLAIN)]].concat());
        // Hers stays with other salon pieces.
        assert!(!style::gives_way(0, 0x5821_a41a, &kept));
        assert!(style::lips_give_way(0xb88e_9961, &with(0xf40e_f51f)) && !style::lips_give_way(0xb88e_9961, &with(MAKEUP)));
    }

    fn tile_mannequin() -> u32 {
        0xc803_c0b1
    }

    /// The calls against the game's file: `GAME_EXE=... cargo test`.
    #[test]
    fn the_game_is_as_read() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        let code = |at: usize, n: usize| &exe[at - 0x1000 + 0x400..][..n];
        for (site, target) in [(OPTIONS_SITE, OPTIONS), (TO_BE_HAD_SITE, TO_BE_HAD), (PROPERTY_SITE, PROPERTY), (TEXTS_SITE, TEXTS)] {
            assert!(hook::is_call_to(code(site, 5), site, target), "{site:#x}");
        }
    }
}
