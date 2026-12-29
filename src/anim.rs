//! The characters' own animations: a private copy of the game's movement group for Lucia, and one of
//! Jason's, each with the walk and the moods of the character that lead plays as (`donors`), put on
//! the bodies of that character's model. The shared records are never changed.
//!
//! The hook runs on the game's worker threads, several at once: it takes no lock, allocates
//! nothing and writes no log. What it reads from the mod is mirrored in atomics.

#[cfg(windows)]
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

use crate::hook::{self, Regs};
use crate::{donors, mem, settings};

/// The call where the hook goes.
pub const SITE: usize = 0x0087_b145;
pub const TARGET: usize = 0x0087_b1a0;
pub const SITE_BYTES: [u8; 5] = [0xE8, 0x56, 0, 0, 0];

/// The call that asks a ped's set of gestures for its reactions (annoyed, shocked): of the three that ask for
/// that set, the only one that reads them, at +0x18 (how many) and +0x20 (their map).
pub const REACTIONS: usize = 0x04c5_ef11;
pub const GESTURES_OF: usize = 0x0296_6d30;
/// From that call to the last read of the set: `call; test rax, rax; je; mov rcx, [rsi+8]; mov rdx, [rax+0x20];
/// lea r12, [rsp+0x2c]; mov r8, r12; mov r9d, [rcx+0x38]; mov ecx, [rax+0x18]`.
pub const REACTIONS_BYTES: [u8; 33] = [
    0xE8, 0x1A, 0x7E, 0xD0, 0xFD, 0x48, 0x85, 0xC0, 0x74, 0x28, 0x48, 0x8B, 0x4E, 0x08, 0x48, 0x8B, 0x50, 0x20, 0x4C, 0x8D, 0x64, 0x24, 0x2C, 0x4D, 0x89, 0xE0, 0x44, 0x8B, 0x49, 0x38, 0x8B, 0x48, 0x18,
];

/// The groups' manager.
const GROUPS: usize = 0x09dc_5d28;
/// The slots' count and their map by name.
const SLOT_COUNT: usize = 0x0800_a26c;
const SLOT_BUCKETS: usize = 0x0800_a268;
const SLOT_MAP: usize = 0x0800_a270;
/// The sets of motions: count and table.
const SET_COUNT: usize = 0x0800_a25c;
const SETS: usize = 0x0800_a260;

/// A group's record and the fields read from it.
pub const GROUP_SIZE: usize = 0x220;
const NAME: usize = 0x8;
const TABLE_CAPACITY: usize = 0x48;
const TABLE_COUNT: usize = 0x4c;
const TABLE: usize = 0x50;
const DEFAULT_SET: usize = 0x58;
const DEFAULT_MOTION: usize = 0x68;
const RESOLVED: usize = 0x218;

/// The fields of the walking object that are read and written.
const OBJ_NAME: usize = 0x150;
const OBJ_GROUP: usize = 0x158;

pub const LUCIA: u32 = 0x2fe5_af54;
pub const JASON: u32 = 0x257e_5bac;
/// The leads' groups: what each copy is made of.
pub const BASES: [(u32, &str); settings::LEADS] = [(LUCIA, "lucia"), (JASON, "jason")];
const LEAD_NAMES: [&str; settings::LEADS] = ["Lucia", "Jason"];

/// The slots, by the hash of their names.
pub const NORMAL: u32 = 0x4f48_5502;
pub const STAIRS: u32 = 0x12d8_587e;
pub const HEELS: u32 = 0xe4e4_3922;
pub const MOODS: [u32; 4] = [0xf4e1_cc96, 0xfca8_b763, 0x2be8_2a5d, 0x691f_7b59];
/// The slots for wading.
pub const WATER: [u32; 9] = [0x2006_b873, 0x545d_703e, 0x41bc_6015, 0xc05c_5dbc, 0xd430_5617, 0x3e0c_1907, 0xbe0a_92b3, 0xccb2_1c4e, 0xfaa5_5ba1];
/// The slots for stealth, injured, vault and cautious.
pub const EXTRA: [u32; 4] = [0x74a0_bcb7, 0x04d1_0dcc, 0x483b_a5c8, 0x391d_e9e0];

/// The indoor walk. The men's groups have none.
pub const IFM: u32 = 0xb99b_1878;

/// What a special slot gets in place of the lead's own set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fill {
    /// Her walk.
    Walk,
    /// Her walk on heels.
    Heels,
    /// The indoor walk.
    Indoors,
}

/// "Her Special Walks": the slots filled and what each gets. Jason's group has not all of them.
pub const SPECIAL: [(u32, Fill); 14] = [
    (0x4ac0_e569, Fill::Walk),    // conversation
    (0x79e7_c4cd, Fill::Walk),    // conversation_02
    (0x6f1d_af39, Fill::Walk),    // conversation_03
    (0xafd5_3e15, Fill::Walk),    // relaxed
    (0x8920_21a0, Fill::Walk),    // unenthused
    (0x7393_ae3e, Fill::Heels),   // sexy
    (0xa068_751f, Fill::Walk),    // legacy_ready
    (0x77aa_4d48, Fill::Walk),    // normal_buddy
    (0x7e91_fd57, Fill::Heels),   // normal_heels_buddy
    (0xb47b_0bcb, Fill::Walk),    // interaction_strafe
    (0x826d_2f42, Fill::Indoors), // ifm_high_heels
    (0xd589_b6d0, Fill::Indoors), // ifm_relaxed
    (0x416a_0d94, Fill::Indoors), // ifm_sexy
    (0xc75d_0cc1, Fill::Walk),    // unnamed
];

/// The game's hash of a name (one-at-a-time, lower case).
pub const fn joaat(s: &str) -> u32 {
    let b = s.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < b.len() {
        h = h.wrapping_add(b[i].to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// How the game's memory is read: the real one, or a made-up one in the tests.
pub trait Peek {
    fn bytes(&self, at: usize, out: &mut [u8]) -> bool;
    fn u8(&self, at: usize) -> Option<u8> {
        let mut b = [0; 1];
        self.bytes(at, &mut b).then_some(b[0])
    }
    fn u16(&self, at: usize) -> Option<u16> {
        let mut b = [0; 2];
        self.bytes(at, &mut b).then(|| u16::from_le_bytes(b))
    }
    fn u32(&self, at: usize) -> Option<u32> {
        let mut b = [0; 4];
        self.bytes(at, &mut b).then(|| u32::from_le_bytes(b))
    }
    fn u64(&self, at: usize) -> Option<u64> {
        let mut b = [0; 8];
        self.bytes(at, &mut b).then(|| u64::from_le_bytes(b))
    }
}

/// The game itself, by reads that fail instead of faulting.
pub struct Game;
impl Peek for Game {
    fn bytes(&self, at: usize, out: &mut [u8]) -> bool {
        mem::bytes(at, out)
    }
}

/// Why no copy is made: not yet (try again), or never (nothing is installed).
#[derive(Debug, PartialEq)]
pub enum NoCopy {
    NotYet(String),
    Wrong(String),
}

/// Looks a key up in one of the game's hash maps.
fn find_in_map(m: &impl Peek, buckets: u32, table: u64, bucket: usize, entry: usize, key: u32) -> Result<Option<usize>, String> {
    if buckets == 0 || buckets > 4096 || table < 0x1_0000 {
        return Err(format!("a map of {buckets} buckets at {table:#x}"));
    }
    let mut all = vec![0u8; buckets as usize * bucket];
    if !m.bytes(table as usize, &mut all) {
        return Err(format!("a map at {table:#x} that cannot be read"));
    }
    for b in 0..buckets as usize {
        let k = &all[b * bucket..][..bucket];
        for i in 0..16 {
            let at = 16 + entry * i;
            if k[i] & 0x80 == 0 && u32::from_le_bytes([k[at], k[at + 1], k[at + 2], k[at + 3]]) == key {
                return Ok(Some(table as usize + b * bucket + at));
            }
        }
    }
    Ok(None)
}

/// A group's record by its name.
fn group(m: &impl Peek, base: usize, name: u32) -> Result<usize, NoCopy> {
    let manager = m.u64(base + GROUPS).unwrap_or(0);
    if manager < 0x1_0000 {
        return Err(NoCopy::NotYet("the game's groups are not there yet".into()));
    }
    let manager = manager as usize;
    let (Some(buckets), Some(table)) = (m.u32(manager + 0x640), m.u64(manager + 0x648)) else {
        return Err(NoCopy::NotYet("the groups' map cannot be read yet".into()));
    };
    if buckets == 0 {
        return Err(NoCopy::NotYet("the groups' map is empty yet".into()));
    }
    let at = find_in_map(m, buckets, table, 0x110, 16, name).map_err(|e| NoCopy::Wrong(format!("groups: {e}")))?;
    let Some(at) = at else { return Err(NoCopy::NotYet(format!("no group {name:08x} yet"))) };
    let record = m.u64(at + 8).unwrap_or(0) as usize;
    if record < 0x1_0000 || m.u32(record + NAME) != Some(name) {
        return Err(NoCopy::Wrong(format!("the group {name:08x} is at {record:#x} and does not hold its name")));
    }
    if m.u8(record + RESOLVED) != Some(1) {
        return Err(NoCopy::NotYet(format!("the group {name:08x} is not made yet")));
    }
    Ok(record)
}

/// A slot's index in the groups' tables.
fn slot_index(m: &impl Peek, base: usize, slots: usize, name: u32) -> Result<u16, NoCopy> {
    let (Some(buckets), Some(table)) = (m.u32(base + SLOT_BUCKETS), m.u64(base + SLOT_MAP)) else {
        return Err(NoCopy::Wrong("the slots' map cannot be read".into()));
    };
    let at = find_in_map(m, buckets, table, 0x90, 8, name).map_err(|e| NoCopy::Wrong(format!("slots: {e}")))?;
    let Some(at) = at else { return Err(NoCopy::Wrong(format!("no slot {name:08x}"))) };
    match m.u16(at + 4) {
        Some(i) if (i as usize) < slots => Ok(i),
        i => Err(NoCopy::Wrong(format!("the slot {name:08x} has the index {i:?} of {slots}"))),
    }
}

/// A group's table, checked against the number of slots.
fn table_of(m: &impl Peek, record: usize, slots: usize) -> Result<usize, NoCopy> {
    let (count, capacity, table) = (m.u32(record + TABLE_COUNT), m.u32(record + TABLE_CAPACITY), m.u64(record + TABLE).unwrap_or(0));
    if count != Some(slots as u32) || capacity.is_none_or(|c| (c as usize) < slots) || table < 0x1_0000 {
        return Err(NoCopy::Wrong(format!("the group at {record:#x} has a table of {count:?} of {capacity:?} at {table:#x}, not of {slots}")));
    }
    Ok(table as usize)
}

/// The set a group gives a slot, checked to belong to that slot.
fn set_of(m: &impl Peek, sets: (usize, u32), table: usize, slot: (u32, u16)) -> Result<(u16, usize), String> {
    let (name, index) = slot;
    let value = m.u16(table + 2 * index as usize).ok_or("a table that cannot be read")?;
    if value == 0xffff || value as u32 >= sets.1 {
        return Err(format!("the slot {name:08x} gives the set {value:#x} of {}", sets.1));
    }
    let set = m.u64(sets.0 + 8 * value as usize).unwrap_or(0) as usize;
    if set < 0x1_0000 || m.u32(set + NAME) != Some(name) {
        return Err(format!("the set {value:#x} of the slot {name:08x} is not of it"));
    }
    Ok((value, set))
}

/// The same, or none where the group has no set for the slot.
fn set_if_any(m: &impl Peek, sets: (usize, u32), table: usize, slot: (u32, u16)) -> Result<Option<u16>, String> {
    if m.u16(table + 2 * slot.1 as usize) == Some(0xffff) {
        return Ok(None);
    }
    set_of(m, sets, table, slot).map(|s| Some(s.0))
}

/// A group's walking sets and its default set and motion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk {
    pub normal: u16,
    /// Women's groups alone have it.
    pub heels: Option<u16>,
    pub stairs: u16,
    pub default_set: u64,
    pub default_motion: u64,
}

/// A slot: its index, the lead's set and the character's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub name: u32,
    pub index: u16,
    pub lead: u16,
    pub own: u16,
}

/// A special slot: its index, the lead's set, and what the character gets there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Special {
    pub name: u32,
    pub index: u16,
    pub lead: u16,
    pub fill: Fill,
}

/// The special slots the lead's group has, or why they are left alone; without them the copy is still made.
#[derive(Debug, Clone, PartialEq)]
pub struct Specials {
    pub slots: Vec<Special>,
    pub indoors: Option<u16>,
}

/// Everything read from the game for the copy.
#[derive(Debug, PartialEq)]
pub struct Plan {
    /// The record of the lead's group and its table.
    pub base: (usize, usize),
    pub slots: usize,
    /// The indexes of the three walking slots.
    pub walk_at: [u16; 3],
    pub lead_walk: Walk,
    /// The character's walks, one per style, and their weights in the draw.
    pub styles: Vec<Walk>,
    pub weights: Vec<u32>,
    pub moods: [Slot; 4],
    pub water: [Slot; 9],
    pub extra: [Slot; 4],
    pub special: Result<Specials, String>,
    /// The walk of the character's build, which goes in Normal's place (`donors::BUILDS`): its slot, and its
    /// set or why it is left alone. The default set and motion stay the walk's own, as in the game, where
    /// they are what a body falls back on.
    pub build: Option<(u32, Result<u16, String>)>,
}

/// Reads and checks all that the copy of `lead`'s group needs; `walks`: the character's groups and their
/// weights; `build`: the slot of the walk of their build, if they have one. Anything unexpected: no plan.
pub fn plan(m: &impl Peek, base: usize, lead: usize, walks: &[(u32, u32)], build: Option<u32>) -> Result<Plan, NoCopy> {
    let (group_name, who) = BASES[lead];
    let record = group(m, base, group_name)?;
    let slots = m.u32(base + SLOT_COUNT).unwrap_or(0) as usize;
    if slots == 0 || slots > 4096 {
        return Err(NoCopy::Wrong(format!("{slots} slots")));
    }
    let sets = (m.u64(base + SETS).unwrap_or(0) as usize, m.u32(base + SET_COUNT).unwrap_or(0));
    if sets.0 < 0x1_0000 || sets.1 == 0 || sets.1 > 0x10000 {
        return Err(NoCopy::Wrong(format!("{} sets at {:#x}", sets.1, sets.0)));
    }
    let index = |name| slot_index(m, base, slots, name);
    let walk_at = [index(NORMAL)?, index(HEELS)?, index(STAIRS)?];
    let walk = |record: usize, who: &str| -> Result<Walk, NoCopy> {
        let table = table_of(m, record, slots)?;
        let wrong = |e: String| NoCopy::Wrong(format!("{who}: {e}"));
        let (normal, set) = set_of(m, sets, table, (NORMAL, walk_at[0])).map_err(wrong)?;
        let heels = set_if_any(m, sets, table, (HEELS, walk_at[1])).map_err(wrong)?;
        let (stairs, _) = set_of(m, sets, table, (STAIRS, walk_at[2])).map_err(wrong)?;
        let default_set = m.u64(record + DEFAULT_SET).unwrap_or(0);
        if default_set != set as u64 {
            return Err(NoCopy::Wrong(format!("{who}: the default set {default_set:#x} is not Normal's {set:#x}")));
        }
        let default_motion = m.u64(record + DEFAULT_MOTION).ok_or_else(|| NoCopy::Wrong(format!("{who}: no default motion")))?;
        Ok(Walk { normal, heels, stairs, default_set, default_motion })
    };
    let lead_walk = walk(record, who)?;
    if lead_walk.heels.is_some() != (lead == 0) {
        return Err(NoCopy::Wrong(format!("{who}: the walk on heels is {:?}", lead_walk.heels)));
    }
    let mut styles = Vec::new();
    let mut donor = 0;
    for (i, (name, _)) in walks.iter().enumerate() {
        let record = group(m, base, *name)?;
        let own = walk(record, &format!("walk {:02}", i + 1))?;
        // A man's on Lucia's group, or a woman's on Jason's, is not known to fit.
        if own.heels.is_some() != lead_walk.heels.is_some() {
            let (whose, other) = if own.heels.is_some() { ("a woman's", "a man's") } else { ("a man's", "a woman's") };
            return Err(NoCopy::Wrong(format!("the character's group {name:08x} is {whose} and {who} {other}")));
        }
        styles.push(own);
        if i == 0 {
            donor = record;
        }
    }
    if styles.is_empty() {
        return Err(NoCopy::Wrong("no walk".into()));
    }
    // The moods, the water and the extra slots.
    let (lead_table, donor_table) = (table_of(m, record, slots)?, table_of(m, donor, slots)?);
    let slot = |name: u32| -> Result<Slot, NoCopy> {
        let at = index(name)?;
        let (lead, _) = set_of(m, sets, lead_table, (name, at)).map_err(|e| NoCopy::Wrong(format!("{who}: {e}")))?;
        let (own, _) = set_of(m, sets, donor_table, (name, at)).map_err(|e| NoCopy::Wrong(format!("walk 01: {e}")))?;
        Ok(Slot { name, index: at, lead, own })
    };
    let mut moods = [Slot { name: 0, index: 0, lead: 0, own: 0 }; 4];
    let mut water = [moods[0]; 9];
    let mut extra = [moods[0]; 4];
    for (out, names) in [(&mut moods[..], &MOODS[..]), (&mut water[..], &WATER[..]), (&mut extra[..], &EXTRA[..])] {
        for (o, n) in out.iter_mut().zip(names) {
            *o = slot(*n)?;
        }
    }
    // The special slots, read apart so that a failure here does not stop the rest. Jason's group has not
    // all of them, and the men's have no indoor walk: those slots stay as they are.
    let special = (|| -> Result<Specials, String> {
        let at = |name| slot_index(m, base, slots, name).map_err(|(NoCopy::NotYet(e) | NoCopy::Wrong(e))| e);
        let indoors = set_if_any(m, sets, donor_table, (IFM, at(IFM)?)).map_err(|e| format!("walk 01: {e}"))?;
        if indoors.is_none() && lead == 0 {
            return Err("walk 01: no indoor walk".into());
        }
        let mut out = Vec::new();
        for (name, fill) in SPECIAL {
            let index = at(name)?;
            match set_if_any(m, sets, lead_table, (name, index)).map_err(|e| format!("{who}: {e}"))? {
                Some(lead) => out.push(Special { name, index, lead, fill }),
                None if lead == 0 => return Err(format!("{who}: no set for the slot {name:08x}")),
                None => {}
            }
        }
        Ok(Specials { slots: out, indoors })
    })();
    // The same in all the groups of a draw. A failure here leaves the walk as it is.
    let build = build.map(|name| {
        let at = slot_index(m, base, slots, name).map_err(|(NoCopy::NotYet(e) | NoCopy::Wrong(e))| e);
        (name, at.and_then(|at| set_of(m, sets, donor_table, (name, at))).map(|s| s.0))
    });
    let weights = walks.iter().map(|w| w.1).collect();
    Ok(Plan { base: (record, lead_table), slots, walk_at, lead_walk, styles, weights, moods, water, extra, special, build })
}

/// Which groups of slots are the character's own.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Switches {
    pub walk: bool,
    pub moods: bool,
    pub water: bool,
    pub extra: bool,
    /// The special walks: only together with the walk.
    pub special: bool,
    /// The walk of their build: only together with the walk.
    pub build: bool,
}

/// What the copy is to hold: (index, set) for every slot looked after, and the default set and
/// motion. `style` counts from 1; past the character's last one it is that one.
pub fn wanted(plan: &Plan, sw: Switches, style: usize) -> (Vec<(u16, u16)>, u64, u64) {
    let walk = if sw.walk { plan.styles[style.clamp(1, plan.styles.len()) - 1] } else { plan.lead_walk };
    let normal = match &plan.build {
        Some((_, Ok(set))) if sw.walk && sw.build => *set,
        _ => walk.normal,
    };
    let mut all = vec![(plan.walk_at[0], normal), (plan.walk_at[2], walk.stairs)];
    all.extend(walk.heels.map(|h| (plan.walk_at[1], h)));
    for (on, slots) in [(sw.moods, &plan.moods[..]), (sw.water, &plan.water[..]), (sw.extra, &plan.extra[..])] {
        all.extend(slots.iter().map(|s| (s.index, if on { s.own } else { s.lead })));
    }
    if let Ok(sp) = &plan.special {
        let on = sw.special && sw.walk;
        all.extend(sp.slots.iter().map(|s| {
            let own = match s.fill {
                Fill::Walk => Some(normal),
                Fill::Heels => walk.heels,
                Fill::Indoors => sp.indoors,
            };
            (s.index, own.filter(|_| on).unwrap_or(s.lead))
        }));
    }
    (all, walk.default_set, walk.default_motion)
}

/// A copy of a lead's record and table in memory of ours, never freed. Returns the copy's
/// address and its table's.
pub fn make_copy(record: &[u8; GROUP_SIZE], table: &[u8]) -> Option<(usize, usize)> {
    let size = (GROUP_SIZE + table.len() + 0xfff) & !0xfff;
    // SAFETY: a fresh allocation, never freed: bodies may hold the copy as long as the game runs.
    #[cfg(not(windows))]
    let at = unsafe { std::alloc::alloc_zeroed(std::alloc::Layout::from_size_align(size, 0x1000).ok()?) } as usize;
    #[cfg(windows)]
    let at = unsafe { VirtualAlloc(std::ptr::null::<c_void>(), size, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
    if at == 0 {
        return None;
    }
    let table_at = at + GROUP_SIZE;
    // SAFETY: our allocation, big enough for both.
    unsafe {
        std::ptr::copy_nonoverlapping(record.as_ptr(), at as *mut u8, GROUP_SIZE);
        std::ptr::copy_nonoverlapping(table.as_ptr(), table_at as *mut u8, table.len());
        ((at + TABLE) as *mut u64).write(table_at as u64);
        ((at + TABLE_CAPACITY) as *mut u32).write((table.len() / 2) as u32);
        ((at + TABLE_COUNT) as *mut u32).write((table.len() / 2) as u32);
    }
    Some((at, table_at))
}

/// Writes `wanted` into the copy, one atomic write per value (bodies read it meanwhile).
/// Returns whether anything changed.
///
/// # Safety
/// `copy` and `table` must be a copy made by [`make_copy`], with every index below its count.
pub unsafe fn apply(copy: usize, table: usize, slots: usize, writes: &[(u16, u16)], default_set: u64, default_motion: u64) -> bool {
    let mut changed = false;
    for &(i, v) in writes {
        if (i as usize) >= slots {
            continue;
        }
        let at = unsafe { &*((table + 2 * i as usize) as *const AtomicU16) };
        if at.load(Relaxed) != v {
            at.store(v, Release);
            changed = true;
        }
    }
    // The default set first: order matters.
    for (off, v) in [(DEFAULT_SET, default_set), (DEFAULT_MOTION, default_motion)] {
        let at = unsafe { &*((copy + off) as *const AtomicU64) };
        if at.load(Relaxed) != v {
            at.store(v, Release);
            changed = true;
        }
    }
    changed
}

// What the hook reads, per lead. Written by the mod's thread only.
static COPY: [AtomicUsize; settings::LEADS] = [const { AtomicUsize::new(0) }; settings::LEADS];
static ACTIVE: [AtomicBool; settings::LEADS] = [const { AtomicBool::new(false) }; settings::LEADS];
/// The record of the character's model while the lead is built from it (0: not now).
static RECORD: [AtomicU64; settings::LEADS] = [const { AtomicU64::new(0) }; settings::LEADS];
/// The leads' stand-ins (`wears::STAND_INS`), mirrored for the hook.
static STAND_INS: [[AtomicU64; 16]; settings::LEADS] = [const { [const { AtomicU64::new(0) }; 16] }; settings::LEADS];
/// How often the hook put a copy on a body, and took it off.
static PUT: AtomicU64 = AtomicU64::new(0);
static TAKEN: AtomicU64 = AtomicU64::new(0);

/// Whether the lead moves their hands as the character does: their reactions are then left out.
static GESTURES: [AtomicBool; settings::LEADS] = [const { AtomicBool::new(false) }; settings::LEADS];
/// The hook at `REACTIONS` is placed: without it nobody has gestures of their own.
static REACTIONS_HELD: AtomicBool = AtomicBool::new(false);
/// How many times the hook left the reactions out.
static CALM: AtomicU64 = AtomicU64::new(0);
/// A set of gestures without reactions, as Lucia's and Jason's are: what the game is given to read them from.
static NO_REACTIONS: [u64; 8] = [0; 8];

/// Mirrors a lead's stand-ins for the hook when they change.
pub fn stand_ins(lead: usize, all: &[u64]) {
    let held = &STAND_INS[lead];
    let last = &all[all.len().saturating_sub(held.len())..];
    for (i, m) in held.iter().enumerate() {
        m.store(last.get(i).copied().unwrap_or(0), Relaxed);
    }
}

fn stood_in(lead: usize, ped: u64) -> bool {
    STAND_INS[lead].iter().any(|m| m.load(Relaxed) == ped)
}

fn plausible(p: u64) -> bool {
    (0x1_0000..0x8000_0000_0000).contains(&p) && p & 7 == 0
}

/// The hook's choice for a walking object: the record to put, if any. `copies`: the leads' (0: none);
/// `as_own`: whether the body is of the character that lead plays as.
pub fn decide(name: u32, current: u64, copies: [u64; settings::LEADS], as_own: impl FnOnce(usize) -> bool) -> Option<u64> {
    let ours = current != 0 && copies.contains(&current);
    let copy = BASES.iter().position(|b| b.0 == name).filter(|l| copies[*l] != 0 && as_own(*l)).map(|l| copies[l]);
    match copy {
        Some(copy) => (current != copy).then_some(copy),
        None => ours.then_some(0),
    }
}

/// Runs on the game's worker threads: no lock, no allocation, no log, no system call.
unsafe extern "win64" fn walk_group(regs: *mut Regs) {
    let copies = [COPY[0].load(Acquire) as u64, COPY[1].load(Acquire) as u64];
    let obj = unsafe { (*regs).rcx };
    if copies == [0; settings::LEADS] || !plausible(obj) {
        return;
    }
    let obj = obj as usize;
    // SAFETY: the game's own walking object, which it passes to read these fields.
    let (name, current) = unsafe { (std::ptr::read_volatile((obj + OBJ_NAME) as *const u32), std::ptr::read_volatile((obj + OBJ_GROUP) as *const u64)) };
    let as_own = |lead: usize| {
        if !ACTIVE[lead].load(Acquire) {
            return false;
        }
        // SAFETY: the object's ped and model record, both alive while the game updates it.
        let ped = unsafe { std::ptr::read_volatile(obj as *const u64) };
        plausible(ped) && unsafe { std::ptr::read_volatile((ped as usize + 0x20) as *const u64) } == RECORD[lead].load(Relaxed) && !stood_in(lead, ped)
    };
    if let Some(new) = decide(name, current, copies, as_own) {
        // SAFETY: as above; the game writes this field itself.
        unsafe { std::ptr::write_volatile((obj + OBJ_GROUP) as *mut u64, new) };
        let count = if new == 0 { &TAKEN } else { &PUT };
        count.fetch_add(1, Relaxed);
    }
}

/// Runs on the game's threads, as `walk_group`: `rcx` is the part of a ped that speaks, with the ped at +8 (its
/// low four bits are not of the address).
unsafe extern "win64" fn reactions_asked(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    regs.rax = 0;
    let on: [bool; settings::LEADS] = std::array::from_fn(|l| GESTURES[l].load(Acquire));
    if on == [false; settings::LEADS] || !plausible(regs.rcx) {
        return;
    }
    // SAFETY: the game's own object, which it passes to read these fields; its ped is alive meanwhile.
    let ped = unsafe { std::ptr::read_volatile((regs.rcx as usize + 8) as *const u64) } & !0xf;
    if !plausible(ped) {
        return;
    }
    // SAFETY: as above.
    let record = unsafe { std::ptr::read_volatile((ped as usize + 0x20) as *const u64) };
    if record != 0 && (0..settings::LEADS).any(|l| on[l] && RECORD[l].load(Relaxed) == record && !stood_in(l, ped)) {
        regs.rax = NO_REACTIONS.as_ptr() as u64;
        CALM.fetch_add(1, Relaxed);
    }
}

/// The walk drawn for a ped from its seed, as game+0x4f8c60 does: 1 for the first.
pub fn drawn(seed: u16, weights: &[u32]) -> usize {
    let total: u32 = weights.iter().sum();
    let roll = u32::from(seed) % total.max(1);
    let mut sum = 0;
    for (i, w) in weights.iter().enumerate() {
        sum += w;
        if sum > roll {
            return i + 1;
        }
    }
    1
}

/// One lead's copy, and the character whose animations it holds.
#[derive(Default)]
struct Its {
    /// The character's model key (0: the lead plays as themselves).
    key: u64,
    /// `None`: the copy holds nothing of this character's yet, and is on nobody.
    plan: Option<Plan>,
    /// The copy, its table and how many slots that has (0: not made). Made once, then written over for
    /// each character: bodies may hold it.
    copy: (usize, usize, usize),
    /// Why there is no plan.
    no_copy: Option<NoCopy>,
    tried: Option<Instant>,
    /// The walk last drawn for them as the player (0: none yet), and the one in the copy.
    drawn: usize,
    style: usize,
    lines: [String; 2],
}

impl Its {
    /// Whose animations the copy is to hold: `key` the character's model, `file` the group in their
    /// model's record, if known. Read once; until the game is ready it is tried again every second.
    fn follow(&mut self, m: &impl Peek, base: usize, lead: usize, key: u64, file: Option<u32>) {
        if key != self.key {
            *self = Its { key, copy: self.copy, lines: std::mem::take(&mut self.lines), ..Its::default() };
        }
        if key == 0 || self.plan.is_some() || matches!(self.no_copy, Some(NoCopy::Wrong(_))) || self.tried.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.tried = Some(Instant::now());
        let read = donors::of(key, file).ok_or_else(|| NoCopy::NotYet("the character's own group is not known yet".into())).and_then(|walks| {
            let p = plan(m, base, lead, &walks, donors::build(key))?;
            self.fill(m, &p)?;
            Ok(p)
        });
        match read {
            Ok(p) => (self.plan, self.no_copy) = (Some(p), None),
            Err(e) => self.no_copy = Some(e),
        }
    }

    /// Makes the copy of the lead's record and table, or writes that table over whoever's was in it.
    fn fill(&mut self, m: &impl Peek, p: &Plan) -> Result<(), NoCopy> {
        let mut record = [0u8; GROUP_SIZE];
        let mut table = vec![0u8; p.slots * 2];
        if !m.bytes(p.base.0, &mut record) || !m.bytes(p.base.1, &mut table) {
            return Err(NoCopy::Wrong("the lead's record cannot be read whole".into()));
        }
        if self.copy.0 == 0 {
            let (at, table_at) = make_copy(&record, &table).ok_or_else(|| NoCopy::Wrong("no memory for the copy".into()))?;
            self.copy = (at, table_at, p.slots);
        } else if self.copy.2 != p.slots {
            return Err(NoCopy::Wrong(format!("{} slots, {} before", p.slots, self.copy.2)));
        } else {
            let all: Vec<(u16, u16)> = table.chunks_exact(2).enumerate().map(|(i, v)| (i as u16, u16::from_le_bytes([v[0], v[1]]))).collect();
            // SAFETY: the copy made above, of as many slots.
            unsafe { apply(self.copy.0, self.copy.1, p.slots, &all, p.lead_walk.default_set, p.lead_walk.default_motion) };
        }
        Ok(())
    }

    /// Writes the walk chosen (0: their own) and what the switches say into the copy. Their own is the one the
    /// game's draw gives for the character's key, always the same, and that of their build where they have one.
    /// Mandy's is drawn as the game does, from `seed`, the player's while they are her; else the last one.
    fn write(&mut self, mut sw: Switches, chosen: usize, seed: Option<u16>) {
        let Some(p) = &self.plan else { return };
        let seed = if self.key == crate::roster::MANDY { seed } else { Some(self.key as u16) };
        sw.build &= chosen == 0;
        if let Some(seed) = seed {
            self.drawn = drawn(seed, &p.weights);
        }
        self.style = if chosen == 0 { self.drawn } else { chosen }.clamp(1, p.styles.len());
        let (writes, set, motion) = wanted(p, sw, self.style);
        // SAFETY: the copy made in `fill`, and indexes read below its count.
        unsafe { apply(self.copy.0, self.copy.1, p.slots, &writes, set, motion) };
    }
}

/// The animations' state, on the mod's thread.
struct State {
    base: usize,
    its: [Its; settings::LEADS],
    hooked: Option<Result<(), String>>,
    /// The hook at `REACTIONS`.
    calmed: Option<Result<(), String>>,
    said: Option<Instant>,
    lines: [String; 3],
    /// The player's slots, logged only on change (`SlotLog`).
    slots: SlotLog,
}

/// The slots the player's walking object asked for and had in use.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Seen {
    pub asked: std::collections::BTreeSet<u32>,
    pub used: std::collections::BTreeSet<u32>,
}

impl Seen {
    pub fn is_empty(&self) -> bool {
        self.asked.is_empty() && self.used.is_empty()
    }

    /// The log line for the slots seen, if they differ from `last`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn line(&self, last: &Seen) -> Option<String> {
        if self.is_empty() || self == last {
            return None;
        }
        let names = |all: &std::collections::BTreeSet<u32>| {
            let mut v: Vec<String> = all.iter().map(|h| slot_name(*h)).collect();
            v.sort_by_key(|n| n.to_ascii_lowercase());
            if v.is_empty() { "none".to_string() } else { v.join(", ") }
        };
        Some(format!("anim: slots this second: asked {}; in use {}", names(&self.asked), names(&self.used)))
    }
}

/// Log of the player's slots, written only when a set has held for `SlotLog::HOLD` steps, so
/// that flicker does not fill the log.
#[derive(Debug, Default)]
pub struct SlotLog {
    said: Seen,
    pending: Seen,
    held: u8,
    brief: std::collections::BTreeSet<u32>,
}

impl SlotLog {
    /// Steps (of 100 ms) a set must hold to be written.
    pub const HOLD: u8 = 5;

    /// One step: the line to write, if any.
    pub fn step(&mut self, now: Seen) -> Option<String> {
        if now.is_empty() {
            return None;
        }
        if now == self.pending {
            self.held = self.held.saturating_add(1);
        } else {
            if self.held < Self::HOLD && self.pending != self.said {
                // What came and went since the last line.
                let known = |h: &u32| now.asked.contains(h) || now.used.contains(h) || self.said.asked.contains(h) || self.said.used.contains(h);
                self.brief.extend(self.pending.asked.iter().chain(&self.pending.used).filter(|h| !known(h)));
            }
            self.pending = now;
            self.held = 1;
        }
        if self.held != Self::HOLD {
            return None;
        }
        if self.pending == self.said {
            // Back to what was written: nothing to report.
            self.brief.clear();
            return None;
        }
        self.said = self.pending.clone();
        let names = |all: &std::collections::BTreeSet<u32>| {
            let mut v: Vec<String> = all.iter().map(|h| slot_name(*h)).collect();
            v.sort_by_key(|n| n.to_ascii_lowercase());
            if v.is_empty() { "none".to_string() } else { v.join(", ") }
        };
        let brief = std::mem::take(&mut self.brief);
        Some(format!(
            "anim: slots now: asked {}; in use {}{}",
            names(&self.said.asked),
            names(&self.said.used),
            if brief.is_empty() { String::new() } else { format!(" (briefly before: {})", names(&brief)) }
        ))
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/// Called once the mod's hooks are placed.
pub fn start(base: usize) {
    if let Ok(mut s) = STATE.lock() {
        *s = Some(State { base, its: Default::default(), hooked: None, calmed: None, said: None, lines: Default::default(), slots: SlotLog::default() });
    }
}

/// Whether the characters' own gestures are wanted and can be had: not without the hook that leaves out their
/// reactions, which made the leads act oddly when taking a car (2026-12-21).
pub fn gestures_own() -> bool {
    settings::anim_own() && settings::anim_own_gestures() && !settings::restore() && REACTIONS_HELD.load(Acquire)
}

/// Called ten times a second from the mod's thread.
pub fn step() {
    let Ok(mut guard) = STATE.lock() else { return };
    let Some(s) = guard.as_mut() else { return };
    let on = settings::anim_own() && !settings::restore();
    let chosen = settings::anim_walk_style();
    let sw = Switches { walk: settings::anim_walk(), moods: settings::anim_moods(), water: settings::anim_water(), extra: settings::anim_extra(), special: settings::anim_special(), build: settings::anim_build() };
    let mut own = [false; settings::LEADS];
    for (lead, its) in s.its.iter_mut().enumerate() {
        let key = settings::character(lead).key;
        let given = crate::wears::anim_lead(lead);
        let record = given.map_or(0, |g| g.0 as u64);
        if key != its.key || record != RECORD[lead].load(Relaxed) {
            // Someone else: nobody moves by the copy until it is theirs.
            ACTIVE[lead].store(false, Release);
            RECORD[lead].store(record, Relaxed);
        }
        its.follow(&Game, s.base, lead, key, given.and_then(|g| g.1));
        its.write(sw, chosen, player_seed(record));
        if its.plan.is_some() {
            COPY[lead].store(its.copy.0, Release);
        }
        own[lead] = on && record != 0 && its.plan.is_some();
        ACTIVE[lead].store(own[lead], Release);
    }
    // The hook is placed only once it is wanted.
    if own.contains(&true) && s.hooked.is_none() {
        let done = hook::redirect_call(s.base + SITE, s.base + TARGET, walk_group, false, "the characters' own walk groups").and_then(|p| {
            if p.expected != SITE_BYTES {
                return Err(format!("the call at game+{SITE:#x} is {:02x?}", p.expected));
            }
            hook::write_live(&[p])
        });
        crate::log(&match &done {
            Ok(()) => format!("anim: the hook at game+{SITE:#x} is placed"),
            Err(e) => format!("anim: the hook at game+{SITE:#x} was NOT placed, the characters move as the leads: {e}"),
        });
        s.hooked = Some(done);
    }
    // The other one too: placed only once it is wanted, and the gestures only once it is placed.
    if on && settings::anim_own_gestures() && s.calmed.is_none() && RECORD.iter().any(|r| r.load(Relaxed) != 0) {
        let done = leave_out_reactions(s.base);
        crate::log(&match &done {
            Ok(()) => format!("anim: gestures: the hook at game+{REACTIONS:#x} is placed"),
            Err(e) => format!("anim: gestures: the hook at game+{REACTIONS:#x} was NOT placed, the characters keep the leads' gestures: {e}"),
        });
        REACTIONS_HELD.store(done.is_ok(), Release);
        s.calmed = Some(done);
    }
    for lead in 0..settings::LEADS {
        GESTURES[lead].store(gestures_own(), Release);
        if let Some((before, after)) = crate::wears::gestures_own(lead, gestures_own()) {
            crate::log(&format!(
                "anim: gestures: the word +0x110 of the record of {}'s character is {after:08x} now ({before:08x} before); reactions left out {} times so far",
                LEAD_NAMES[lead],
                CALM.load(Relaxed)
            ));
        }
    }
    // The switches as told to the menu; the walk in use is that of Lucia's place.
    let bits = 64 | [settings::anim_own(), sw.walk, sw.moods, sw.water, sw.extra, settings::anim_own_gestures()].iter().enumerate().fold(0, |b, (i, on)| b | u32::from(*on) << i) | u32::from(sw.special) << 7;
    crate::tile::anim_board(bits, chosen as u32, s.its[0].style as u32);
    // With both leads as themselves there is no more to do, but to say so once someone has had them.
    if s.hooked.is_none() && s.its.iter().all(|i| i.key == 0) {
        return;
    }
    // The player's slots, logged on change.
    let mut seen = Seen::default();
    if let Some(obj) = player_walk(s.base) {
        let set_name = |off: usize| mem::u64(obj + off).filter(|a| plausible(*a)).and_then(|a| mem::u32(a as usize + NAME));
        if let Some(n) = set_name(0x168) {
            seen.asked.insert(n);
        }
        if let Some(n) = set_name(0x180) {
            seen.used.insert(n);
        }
    }
    if let Some(line) = s.slots.step(seen) {
        crate::log(&line);
    }
    if s.said.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
        s.said = Some(Instant::now());
        let shared = lines_now(s, own, sw);
        let each: [[String; 2]; settings::LEADS] = std::array::from_fn(|lead| lines_of(&s.its[lead], lead, settings::character(lead).name));
        for (line, last) in shared.into_iter().zip(&mut s.lines).chain(each.into_iter().zip(&mut s.its).flat_map(|(l, i)| l.into_iter().zip(&mut i.lines))) {
            if line != *last {
                if !line.is_empty() {
                    crate::log(&line);
                }
                *last = line;
            }
        }
    }
}

/// Places the hook at `REACTIONS`, if the game's code there is as it was read.
fn leave_out_reactions(base: usize) -> Result<(), String> {
    let mut code = [0u8; REACTIONS_BYTES.len()];
    if !mem::bytes(base + REACTIONS, &mut code) || code != REACTIONS_BYTES {
        return Err(format!("the code is {code:02x?}"));
    }
    hook::write_live(&[hook::redirect_call(base + REACTIONS, base + GESTURES_OF, reactions_asked, true, "the characters' own gestures, without reactions")?])
}

/// The player's seed while they are of the model of `record`.
fn player_seed(record: u64) -> Option<u16> {
    let player = crate::wears::player();
    if player < 0x1_0000 || record == 0 || mem::u64(player as usize + 0x20) != Some(record) {
        return None;
    }
    Game.u16(player as usize + 0xf8)
}

/// A slot's name if known, else its hash.
fn slot_name(h: u32) -> String {
    crate::slotnames::name(h).map_or(format!("{h:08x}"), str::to_string)
}

/// The log's lines on one lead's copy: how it stands, and its slots.
fn lines_of(its: &Its, lead: usize, name: &str) -> [String; 2] {
    let (who, group) = (LEAD_NAMES[lead], BASES[lead].1);
    if its.key == 0 {
        return if its.copy.0 == 0 { Default::default() } else { [format!("anim: {who} is themselves again: the copy of the group {group} is on nobody"), String::new()] };
    }
    let p = match (&its.plan, &its.no_copy) {
        (Some(p), _) => p,
        (None, Some(NoCopy::Wrong(e))) => return [format!("anim: {who} as {name}: OFF, they move as {who}: {e}"), String::new()],
        (None, Some(NoCopy::NotYet(e))) => return [format!("anim: {who} as {name}: no copy of the group {group} yet: {e}"), String::new()],
        (None, None) => return [format!("anim: {who} as {name}: no copy of the group {group} yet"), String::new()],
    };
    let copy = format!("anim: {who} as {name}: the copy of the group {group} is at {:#x} ({group}'s at {:#x}, {} slots); walk {:02} of {}{}", its.copy.0, p.base.0, p.slots, its.style, p.styles.len(), match &p.build {
        Some((slot, Ok(set))) => format!("; by their build {} {set:#x}{}", slot_name(*slot), if Game.u16(its.copy.1 + 2 * p.walk_at[0] as usize) == Some(*set) { "" } else { " (not in use)" }),
        Some((slot, Err(e))) => format!("; the walk of their build ({}) NOT available: {e}", slot_name(*slot)),
        None => String::new(),
    });
    let now = |i: u16| Game.u16(its.copy.1 + 2 * i as usize).unwrap_or(0xffff);
    let whose = |v: u16, lead: u16| if v == lead { who.to_string() } else { format!("{name} {v:#x}") };
    let mut all = vec![format!("Normal {}", whose(now(p.walk_at[0]), p.lead_walk.normal))];
    all.extend(p.lead_walk.heels.map(|h| format!("normal_heels {}", whose(now(p.walk_at[1]), h))));
    all.push(format!("stairs {}", whose(now(p.walk_at[2]), p.lead_walk.stairs)));
    for sl in p.moods.iter().chain(&p.water).chain(&p.extra) {
        all.push(format!("{} {}", slot_name(sl.name), whose(now(sl.index), sl.lead)));
    }
    match &p.special {
        Ok(sp) => all.extend(sp.slots.iter().map(|sl| format!("{} {}", slot_name(sl.name), whose(now(sl.index), sl.lead)))),
        Err(e) => all.push(format!("the special walks NOT available, {who}'s stay: {e}")),
    }
    let default = Game.u64(its.copy.0 + DEFAULT_SET).unwrap_or(0);
    [copy, format!("anim: the slots of {who}'s copy: {}; default set {}", all.join(", "), if default == p.lead_walk.default_set { who } else { name })]
}

/// The log's lines of what both leads share.
fn lines_now(s: &State, own: [bool; settings::LEADS], sw: Switches) -> [String; 3] {
    let onoff = |b: bool| if b { "ON" } else { "OFF" };
    let chosen = match settings::anim_walk_style() {
        0 => "auto".to_string(),
        n => format!("{n:02}"),
    };
    let switches = format!(
        "anim: switches: own animations {} (in use for Lucia: {}, for Jason: {}), walk {} style {chosen}, moods {}, water {}, stealth/injured/vault/cautious {}, special walks {}{}, by build {}, gestures {}",
        onoff(settings::anim_own()),
        onoff(own[0]),
        onoff(own[1]),
        onoff(sw.walk),
        onoff(sw.moods),
        onoff(sw.water),
        onoff(sw.extra),
        onoff(sw.special),
        if sw.special && !sw.walk { " (but they need the walk)" } else { "" },
        onoff(sw.build),
        onoff(gestures_own()),
    );
    let hook = format!(
        "anim: {}; it put a copy on a body {} times and took it off {} times",
        match &s.hooked {
            None => "the hook is not placed (not wanted yet)".to_string(),
            Some(Ok(())) => "the hook is placed".to_string(),
            Some(Err(e)) => format!("the hook is NOT placed: {e}"),
        },
        PUT.load(Relaxed),
        TAKEN.load(Relaxed)
    );
    let player = match player_walk(s.base) {
        Some(obj) => {
            let name = mem::u32(obj + OBJ_NAME).unwrap_or(0);
            let group = mem::u64(obj + OBJ_GROUP).unwrap_or(0);
            // A character with a group of their own by name already moves by it: the copy is not for them.
            let model = mem::u64(crate::wears::player() as usize + 0x20).unwrap_or(0);
            let of = (0..settings::LEADS).find(|l| own[*l] && RECORD[*l].load(Relaxed) == model);
            format!(
                "anim: player: group {name:08x}{}, record {}{}",
                BASES.iter().find(|b| b.0 == name).map_or(String::new(), |b| format!(" ({})", b.1)),
                match s.its.iter().position(|i| group != 0 && i.copy.0 as u64 == group) {
                    Some(lead) => format!("THE COPY ({}'s)", BASES[lead].1),
                    None if group == 0 => "none".to_string(),
                    None => format!("the game's own ({group:#x})"),
                },
                of.filter(|l| BASES[*l].0 != name).map_or(String::new(), |l| format!(": NOT {}'s, so the copy is not put on them and their animations are the game's", LEAD_NAMES[l])),
            )
        }
        None => "anim: player: no walking object found".to_string(),
    };
    [switches, hook, player]
}

/// The player's walking object, checked to be the player's.
fn player_walk(base: usize) -> Option<usize> {
    let ped = crate::wears::player();
    if ped < 0x1_0000 {
        return None;
    }
    let id = mem::u32(ped as usize + 0x9c)?;
    if id & 0x3e_0000 != 0x6_0000 {
        return None;
    }
    let stride = mem::u32(base + 0x0abb_eecc)? as usize;
    let list = mem::u64(base + 0x0abb_eed8)? as usize;
    let slot = Game.u16(list + 2 * ((id as usize & 0x1_ffff) * stride + 0x2c))?;
    if slot == 0xffff {
        return None;
    }
    let pool = mem::u64(base + 0x0abb_eee8)? as usize;
    let obj = slot as usize * mem::u64(pool + 0x2c8)? as usize + mem::u64(pool + 0x2c0)? as usize + 0x1fd0;
    (mem::u64(obj) == Some(ped)).then_some(obj)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::donors::{MENS, STYLES};

    /// Made-up memory.
    #[derive(Default)]
    struct Fake(Vec<(usize, Vec<u8>)>);
    impl Peek for Fake {
        fn bytes(&self, at: usize, out: &mut [u8]) -> bool {
            self.0.iter().find(|(a, b)| at >= *a && at + out.len() <= a + b.len()).is_some_and(|(a, b)| {
                out.copy_from_slice(&b[at - a..][..out.len()]);
                true
            })
        }
    }
    impl Fake {
        fn put(&mut self, at: usize, bytes: Vec<u8>) {
            self.0.push((at, bytes));
        }
        fn poke(&mut self, at: usize, bytes: &[u8]) {
            let (a, b) = self.0.iter_mut().find(|(a, b)| at >= *a && at + bytes.len() <= *a + b.len()).unwrap();
            b[at - *a..][..bytes.len()].copy_from_slice(bytes);
        }
    }

    const BASE: usize = 0x1_4000_0000;
    const SLOTS: usize = 64;

    /// The slots in the fake game, each at its own index.
    fn all_slots() -> Vec<u32> {
        let mut all = vec![NORMAL, HEELS, STAIRS];
        all.extend(MOODS);
        all.extend(WATER);
        all.extend(EXTRA);
        all.push(IFM);
        all.extend(SPECIAL.map(|s| s.0));
        all.extend([donors::THIN, donors::HEAVY, donors::MUSCLE]);
        all
    }

    /// Mandy's plan.
    fn hers(f: &Fake) -> Result<Plan, NoCopy> {
        plan(f, BASE, 0, &STYLES, None)
    }

    const CAL: u32 = joaat("cal");
    const ANDREA: u32 = joaat("andrea");
    /// The men's gangs'.
    const GANG: u32 = 0x9b8b_72e0;
    /// The special slots Jason's group has not, by their place in `SPECIAL`.
    const JASON_LACKS: [usize; 5] = [5, 6, 8, 10, 12];

    /// Where the special slots are in `all_slots`.
    fn is_special(i: usize) -> bool {
        i >= 3 + 4 + 9 + 4 + 1
    }

    /// Where those of the builds are: the first of the three.
    const BUILD_AT: usize = 3 + 4 + 9 + 4 + 1 + 14;

    /// A fake game with the groups the plan needs: 0 Lucia's, 1 to 14 the women's, 15 Jason's, 16 to 28
    /// the men's, 29 Cal's, 30 Andrea's and 31 the gangs'.
    fn game() -> Fake {
        let mut f = Fake::default();
        let mut globals = vec![0u8; 0x0a00_0000 - 0x0800_0000];
        let mut g = |at: usize, v: &[u8]| globals[at - 0x0800_0000..][..v.len()].copy_from_slice(v);
        let slots = all_slots();
        g(SLOT_COUNT, &(SLOTS as u32).to_le_bytes());
        g(SLOT_BUCKETS, &1u32.to_le_bytes());
        g(SLOT_MAP, &0x5000_0000u64.to_le_bytes());
        g(SET_COUNT, &1000u32.to_le_bytes());
        g(SETS, &0x5100_0000u64.to_le_bytes());
        g(GROUPS, &0x5200_0000u64.to_le_bytes());
        f.put(BASE + 0x0800_0000, globals);
        // The slots' map.
        let mut map = vec![0x80u8; 4 * 0x90];
        let buckets = slots.len().div_ceil(16);
        for (i, s) in slots.iter().enumerate() {
            let (b, k) = (i / 16, i % 16);
            map[b * 0x90 + k] = (s & 0x7f) as u8;
            map[b * 0x90 + 16 + 8 * k..][..4].copy_from_slice(&s.to_le_bytes());
            map[b * 0x90 + 20 + 8 * k..][..2].copy_from_slice(&(5 + i as u16).to_le_bytes());
        }
        f.put(0x5000_0000, map);
        f.poke(BASE + SLOT_BUCKETS, &(buckets as u32).to_le_bytes());
        // The sets, each holding the name of its slot.
        let mut sets = vec![0u8; 8 * 1000];
        let mut set_bodies = vec![0u8; 0x10 * 1000];
        let name_of = |v: usize| -> u32 {
            match v {
                100..=199 => slots.get(v - 100).copied().unwrap_or(0),
                200..=214 | 500..=599 => NORMAL,
                300..=399 => slots.get(v - 300).copied().unwrap_or(0),
                400..=499 => slots.get(v - 400).copied().unwrap_or(0),
                600..=699 => slots.get(v - 600).copied().unwrap_or(0),
                700 => HEELS,
                800..=802 | 810..=812 => slots[BUILD_AT + v % 10],
                _ => 0,
            }
        };
        for v in 0..1000 {
            sets[8 * v..][..8].copy_from_slice(&(0x5300_0000u64 + 0x10 * v as u64).to_le_bytes());
            set_bodies[0x10 * v + 8..][..4].copy_from_slice(&name_of(v).to_le_bytes());
        }
        f.put(0x5100_0000, sets);
        f.put(0x5300_0000, set_bodies);
        // The groups, by name.
        let mut names = vec![LUCIA];
        names.extend(STYLES.iter().map(|s| s.0));
        names.push(JASON);
        names.extend(MENS.iter().map(|s| s.0));
        names.extend([CAL, ANDREA, GANG]);
        let mut gmap = vec![0x80u8; 3 * 0x110];
        let mut manager = vec![0u8; 0x650];
        manager[0x640..0x644].copy_from_slice(&3u32.to_le_bytes());
        manager[0x648..0x650].copy_from_slice(&0x5400_0000u64.to_le_bytes());
        f.put(0x5200_0000, manager);
        for (n, name) in names.iter().enumerate() {
            let (b, k) = ((n + 3) / 16, (n + 3) % 16);
            let record = 0x5500_0000 + 0x1000 * n;
            gmap[b * 0x110 + k] = 1;
            gmap[b * 0x110 + 16 + 16 * k..][..4].copy_from_slice(&name.to_le_bytes());
            gmap[b * 0x110 + 24 + 16 * k..][..8].copy_from_slice(&(record as u64).to_le_bytes());
            let mut r = vec![0u8; GROUP_SIZE];
            let table = record + 0x800;
            let set = |v: usize| 0x5300_0000u64 + 0x10 * v as u64;
            r[NAME..][..4].copy_from_slice(&name.to_le_bytes());
            r[TABLE_CAPACITY..][..4].copy_from_slice(&(SLOTS as u32).to_le_bytes());
            r[TABLE_COUNT..][..4].copy_from_slice(&(SLOTS as u32).to_le_bytes());
            r[TABLE..][..8].copy_from_slice(&(table as u64).to_le_bytes());
            r[RESOLVED] = 1;
            let mut t = vec![0xffu8; SLOTS * 2];
            for (i, _) in slots.iter().enumerate() {
                let v = match (n, i) {
                    (0, _) => 100 + i,
                    (15, 1) => 0xffff,
                    (15, _) if is_special(i) && JASON_LACKS.contains(&(i - 21)) => 0xffff,
                    (15, _) => 400 + i,
                    (16..=29 | 31, BUILD_AT..) => 810 + i - BUILD_AT,
                    (_, BUILD_AT..) => 800 + i - BUILD_AT,
                    (16.., 0) => 500 + n,
                    (30, 1) => 700,
                    (16..=29 | 31, 1 | 20) => 0xffff,
                    (16..=29 | 31, _) if !is_special(i) => 600 + i,
                    (_, 0) => 200 + n,
                    _ if is_special(i) => 0xffff,
                    _ => 300 + i,
                };
                t[2 * (5 + i)..][..2].copy_from_slice(&(v as u16).to_le_bytes());
            }
            let normal = match n {
                0 => 100,
                15 => 400,
                16.. => 500 + n,
                _ => 200 + n,
            };
            r[DEFAULT_SET..][..8].copy_from_slice(&set(normal).to_le_bytes());
            r[DEFAULT_MOTION..][..8].copy_from_slice(&(0x7700_0000u64 + n as u64).to_le_bytes());
            f.put(record, r);
            f.put(table, t);
        }
        f.put(0x5400_0000, gmap);
        f
    }

    #[test]
    fn the_names_are_the_games() {
        assert_eq!(joaat("Normal"), NORMAL);
        assert_eq!(joaat("stairs"), STAIRS);
        assert_eq!(joaat("normal_heels"), HEELS);
        assert_eq!(MOODS, ["casual", "excited", "brave", "on_edge"].map(joaat));
        assert_eq!(EXTRA, ["stealth", "injured_generic", "vault_exit_stop", "cautious"].map(joaat));
        assert_eq!(IFM, joaat("ifm"));
        let named = ["conversation", "conversation_02", "conversation_03", "relaxed", "unenthused", "sexy", "legacy_ready", "normal_buddy", "normal_heels_buddy", "interaction_strafe", "ifm_high_heels", "ifm_relaxed", "ifm_sexy"];
        assert_eq!(SPECIAL[..13].iter().map(|s| s.0).collect::<Vec<_>>(), named.map(joaat));
        assert_eq!(SPECIAL[13].0, 0xc75d_0cc1);
        assert!(SPECIAL.iter().all(|s| s.0 != 0x78f4_beef && s.0 != joaat("ready")));
        let fills = |f: Fill| SPECIAL.iter().filter(|s| s.1 == f).count();
        assert_eq!((fills(Fill::Walk), fills(Fill::Heels), fills(Fill::Indoors)), (9, 2, 3));
        assert_eq!(BASES.map(|b| (b.0, joaat(b.1))), [(LUCIA, LUCIA), (JASON, JASON)]);
        for (i, s) in STYLES[..8].iter().enumerate() {
            assert_eq!(joaat(&format!("ambient_female_{:02}", i + 1)), s.0);
        }
        assert_eq!(STYLES.iter().map(|s| s.1).sum::<u32>(), 22);
    }

    #[test]
    fn the_plan_of_a_game_as_read() {
        let f = game();
        let p = hers(&f).unwrap();
        assert_eq!(p.base, (0x5500_0000, 0x5500_0800));
        assert_eq!(p.walk_at, [5, 6, 7]);
        assert_eq!(p.lead_walk, Walk { normal: 100, heels: Some(101), stairs: 102, default_set: 0x5300_0000 + 0x10 * 100, default_motion: 0x7700_0000 });
        assert_eq!(p.styles[2].normal, 203);
        assert_eq!(p.styles[2].heels, Some(301));
        assert_eq!((p.styles.len(), &p.weights[..]), (14, &STYLES.map(|s| s.1)[..]));
        assert_eq!(p.styles[2].default_motion, 0x7700_0003);
        assert_eq!(p.moods[0], Slot { name: MOODS[0], index: 8, lead: 103, own: 303 });
        assert_eq!(p.extra[2].index as usize, 5 + 18);
        assert_eq!(p.extra[3], Slot { name: EXTRA[3], index: 5 + 19, lead: 119, own: 319 });
    }

    #[test]
    fn nothing_when_a_thing_is_not_as_expected() {
        // Not there yet: tried again later.
        let mut f = game();
        f.poke(BASE + GROUPS, &0u64.to_le_bytes());
        assert!(matches!(hers(&f), Err(NoCopy::NotYet(_))));
        let mut f = game();
        f.poke(0x5500_0000 + RESOLVED, &[0]);
        assert!(matches!(hers(&f), Err(NoCopy::NotYet(_))));
        // A wrong table: never.
        let mut f = game();
        f.poke(0x5500_0000 + TABLE_COUNT, &7u32.to_le_bytes());
        assert!(matches!(hers(&f), Err(NoCopy::Wrong(_))));
        // A missing slot, a set out of range or of another slot, a wrong default set.
        for (at, v) in [(0x5500_0800 + 2 * 9, 0xffffu16), (0x5500_0800 + 2 * 9, 5000), (0x5500_0800 + 2 * 9, 100)] {
            let mut f = game();
            f.poke(at, &v.to_le_bytes());
            assert!(matches!(hers(&f), Err(NoCopy::Wrong(_))), "{at:#x} {v}");
        }
        let mut f = game();
        f.poke(0x5500_3000 + DEFAULT_SET, &1u64.to_le_bytes());
        assert!(matches!(hers(&f), Err(NoCopy::Wrong(_))));
        // Lucia's group without a walk on heels.
        let mut f = game();
        f.poke(0x5500_0800 + 2 * 6, &0xffffu16.to_le_bytes());
        assert!(matches!(hers(&f), Err(NoCopy::Wrong(_))));
        // A slot index beyond the tables.
        let mut f = game();
        f.poke(0x5000_0000 + 20, &(SLOTS as u16).to_le_bytes());
        assert!(matches!(hers(&f), Err(NoCopy::Wrong(_))));
        // A record without its own name.
        let mut f = game();
        f.poke(0x5500_2000 + NAME, &0u32.to_le_bytes());
        assert!(matches!(hers(&f), Err(NoCopy::Wrong(_))));
    }

    #[test]
    fn the_copy_and_its_slots() {
        let f = game();
        let p = hers(&f).unwrap();
        let mut record = [0u8; GROUP_SIZE];
        assert!(f.bytes(p.base.0, &mut record));
        let mut table = vec![0u8; SLOTS * 2];
        assert!(f.bytes(0x5500_0800, &mut table));
        let (copy, at) = make_copy(&record, &table).unwrap();
        let u16_at = |i: usize| unsafe { ((at + 2 * i) as *const u16).read() };
        let u64_at = |o: usize| unsafe { ((copy + o) as *const u64).read() };
        // Lucia's to start with, with its own table.
        assert_eq!(u64_at(TABLE), at as u64);
        assert_eq!(unsafe { ((copy + NAME) as *const u32).read() }, LUCIA);
        assert_eq!((0..SLOTS).map(u16_at).collect::<Vec<_>>(), table.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>());
        // All Mandy's.
        let all = Switches { walk: true, moods: true, water: true, extra: true, special: false, build: true };
        let (w, set, motion) = wanted(&p, all, 3);
        assert!(unsafe { apply(copy, at, p.slots, &w, set, motion) });
        assert_eq!((u16_at(5), u16_at(6), u16_at(7)), (203, 301, 302));
        assert_eq!((u16_at(8), u16_at(5 + 12), u16_at(5 + 18)), (303, 312, 318));
        assert_eq!((u64_at(DEFAULT_SET), u64_at(DEFAULT_MOTION)), (0x5300_0000 + 0x10 * 203, 0x7700_0003));
        // Nothing changes twice.
        assert!(!unsafe { apply(copy, at, p.slots, &w, set, motion) });
        // The walk alone back to Lucia's.
        let (w, set, motion) = wanted(&p, Switches { walk: false, ..all }, 3);
        unsafe { apply(copy, at, p.slots, &w, set, motion) };
        assert_eq!((u16_at(5), u16_at(6), u16_at(7), u16_at(8)), (100, 101, 102, 303));
        assert_eq!((u64_at(DEFAULT_SET), u64_at(DEFAULT_MOTION)), (p.lead_walk.default_set, 0x7700_0000));
        // Another walk.
        let (w, set, motion) = wanted(&p, all, 14);
        unsafe { apply(copy, at, p.slots, &w, set, motion) };
        assert_eq!((u16_at(5), u64_at(DEFAULT_MOTION)), (214, 0x7700_000e));
        // Everything off: Lucia's whole table again.
        let (w, set, motion) = wanted(&p, Switches::default(), 14);
        unsafe { apply(copy, at, p.slots, &w, set, motion) };
        assert_eq!((0..SLOTS).map(u16_at).collect::<Vec<_>>(), table.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>());
        // Each switch only its own slots.
        let (w, ..) = wanted(&p, Switches { water: true, ..Switches::default() }, 1);
        let mandy: Vec<u16> = w.iter().filter(|(i, v)| *v != table[2 * *i as usize] as u16 | (table[2 * *i as usize + 1] as u16) << 8).map(|x| x.0).collect();
        assert_eq!(mandy, p.water.iter().map(|s| s.index).collect::<Vec<_>>());
    }

    #[test]
    fn the_hooks_choice() {
        let copies = [0x7000, 0x7100];
        let other = 0x8000;
        for (lead, name) in [LUCIA, JASON].into_iter().enumerate() {
            let copy = copies[lead];
            let theirs = |l: usize| l == lead;
            // The copy on the character once; off whoever is not to have it.
            assert_eq!(decide(name, other, copies, theirs), Some(copy));
            assert_eq!(decide(name, 0, copies, theirs), Some(copy));
            assert_eq!(decide(name, copy, copies, theirs), None);
            assert_eq!(decide(name, copy, copies, |_| false), Some(0));
            assert_eq!(decide(name, other, copies, |_| false), None);
            assert_eq!(decide(name, 0, copies, |_| false), None);
            // The other lead's copy never stays.
            assert_eq!(decide(name, copies[1 - lead], copies, theirs), Some(copy));
            assert_eq!(decide(name, copies[1 - lead], copies, |_| false), Some(0));
            // Not made: nobody is asked about, and nothing is put.
            let mut one = copies;
            one[lead] = 0;
            assert_eq!(decide(name, other, one, |_| panic!()), None);
            assert_eq!(decide(name, 0, one, |_| panic!()), None);
        }
        // Another group: the copy goes.
        for current in copies {
            assert_eq!(decide(ANDREA, current, copies, |_| panic!()), Some(0));
        }
        assert_eq!(decide(ANDREA, other, copies, |_| panic!()), None);
    }

    /// The hook itself, on made-up bodies: each lead's copy on that lead's character alone.
    #[test]
    fn the_hook_on_both_leads() {
        #[repr(align(16))]
        struct Body([u64; 0x40]);
        let records = [0x5_5000u64, 0x5_6000];
        let copies = [0x6_7000u64, 0x6_8000];
        let ask = |name: u32, record: u64, group: u64| {
            let mut ped = Body([0; 0x40]);
            ped.0[4] = record;
            let mut obj = Body([0; 0x40]);
            obj.0[0] = ped.0.as_ptr() as u64;
            obj.0[OBJ_NAME / 8] = u64::from(name);
            obj.0[OBJ_GROUP / 8] = group;
            // SAFETY: a plain structure of numbers.
            let mut regs: Regs = unsafe { std::mem::zeroed() };
            regs.rcx = obj.0.as_mut_ptr() as u64;
            // SAFETY: the object and its ped are ours and big enough.
            unsafe { walk_group(&mut regs) };
            // SAFETY: as above.
            unsafe { std::ptr::read_volatile(&obj.0[OBJ_GROUP / 8]) }
        };
        let game = 0x9_0000;
        // Nobody plays as someone else: nothing is touched.
        assert_eq!([ask(LUCIA, records[0], game), ask(JASON, records[1], game)], [game; 2]);
        for lead in 0..settings::LEADS {
            RECORD[lead].store(records[lead], Relaxed);
            COPY[lead].store(copies[lead] as usize, Release);
        }
        // Made, but not in use.
        assert_eq!([ask(LUCIA, records[0], game), ask(LUCIA, records[0], copies[0])], [game, 0]);
        // Jason alone.
        ACTIVE[1].store(true, Release);
        assert_eq!([ask(LUCIA, records[0], game), ask(JASON, records[1], game)], [game, copies[1]]);
        // Both.
        ACTIVE[0].store(true, Release);
        assert_eq!([ask(LUCIA, records[0], game), ask(JASON, records[1], game)], copies);
        assert_eq!([ask(LUCIA, records[0], copies[0]), ask(JASON, records[1], copies[1])], copies);
        // Lucia and Jason themselves, someone of another model, and the character by their own group.
        assert_eq!([ask(LUCIA, 0x5_7000, game), ask(JASON, records[0], game), ask(ANDREA, records[0], game)], [game; 3]);
        // Lucia's place given to another: the copy leaves who had it.
        RECORD[0].store(0x5_8000, Relaxed);
        assert_eq!([ask(LUCIA, records[0], copies[0]), ask(JASON, records[1], copies[1])], [0, copies[1]]);
        for lead in 0..settings::LEADS {
            ACTIVE[lead].store(false, Release);
            COPY[lead].store(0, Release);
            RECORD[lead].store(records[lead], Relaxed);
        }
        // The other hook (here for its use of the same records): the reactions of a lead with the character's
        // gestures are left out, and nobody else's.
        let calm = |record: u64, stand_in: Option<usize>| {
            let mut ped = Body([0; 0x40]);
            ped.0[4] = record;
            let mut speech = Body([0; 0x40]);
            // With something in the bits that are not of the address.
            speech.0[1] = ped.0.as_ptr() as u64 | 3;
            if let Some(lead) = stand_in {
                stand_ins(lead, &[ped.0.as_ptr() as u64]);
            }
            // SAFETY: a plain structure of numbers.
            let mut regs: Regs = unsafe { std::mem::zeroed() };
            regs.rcx = speech.0.as_ptr() as u64;
            regs.rax = 0x1234;
            // SAFETY: the object and its ped are ours and big enough.
            unsafe { reactions_asked(&mut regs) };
            if let Some(lead) = stand_in {
                stand_ins(lead, &[]);
            }
            if regs.rax == 0 {
                return false;
            }
            // What the game reads from what it is given: no reactions.
            // SAFETY: a set of ours, of 64 bytes.
            assert_eq!(unsafe { (((regs.rax + 0x18) as *const u32).read(), ((regs.rax + 0x20) as *const u64).read()) }, (0, 0));
            true
        };
        assert_eq!([calm(records[0], None), calm(records[1], None)], [false; 2]);
        GESTURES[1].store(true, Release);
        assert_eq!([calm(records[0], None), calm(records[1], None), calm(0x5_7000, None), calm(0, None)], [false, true, false, false]);
        GESTURES[0].store(true, Release);
        assert_eq!([calm(records[0], None), calm(records[1], None)], [true; 2]);
        // The story's own shown as that lead has them, as the game does.
        assert_eq!([calm(records[1], Some(1)), calm(records[1], Some(0))], [false, true]);
        RECORD[0].store(0, Relaxed);
        assert!(!calm(0, None));
        for lead in 0..settings::LEADS {
            GESTURES[lead].store(false, Release);
            RECORD[lead].store(0, Relaxed);
        }
    }

    /// The calls against the game's file: `GAME_EXE=... cargo test`.
    #[test]
    fn the_calls_are_as_read() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        let u32_at = |o: usize| u32::from_le_bytes(exe[o..o + 4].try_into().unwrap()) as usize;
        let pe = u32_at(0x3c);
        let sections = pe + 24 + (u32_at(pe + 20) & 0xffff);
        let offset = |rva: usize| {
            (0..u32_at(pe + 6) & 0xffff)
                .map(|i| sections + 40 * i)
                .find(|s| (u32_at(s + 12)..u32_at(s + 12) + u32_at(s + 16)).contains(&rva))
                .map(|s| rva - u32_at(s + 12) + u32_at(s + 20))
                .unwrap()
        };
        let at = |rva: usize, n: usize| &exe[offset(rva)..][..n];
        assert_eq!((at(SITE, 5), at(REACTIONS, REACTIONS_BYTES.len())), (&SITE_BYTES[..], &REACTIONS_BYTES[..]));
        assert!(hook::is_call_to(&SITE_BYTES, SITE, TARGET) && hook::is_call_to(&REACTIONS_BYTES, REACTIONS, GESTURES_OF));
    }

    /// One lead's stand-ins are not the other's.
    #[test]
    fn the_storys_own_is_told_apart() {
        for lead in 0..settings::LEADS {
            stand_ins(lead, &[0x1234]);
            assert!(stood_in(lead, 0x1234) && !stood_in(1 - lead, 0x1234));
            let many: Vec<u64> = (1..=20).map(|i| i * 0x100).collect();
            stand_ins(lead, &many);
            assert!(stood_in(lead, 20 * 0x100) && stood_in(lead, 5 * 0x100) && !stood_in(lead, 4 * 0x100));
            stand_ins(lead, &[0x1234]);
            assert!(stood_in(lead, 0x1234) && !stood_in(lead, 20 * 0x100) && !stood_in(lead, 0x200));
            stand_ins(lead, &[]);
            assert!(!stood_in(lead, 0x1234));
        }
        assert!(plausible(0x2_6268_86c0) && !plausible(0) && !plausible(0x2_6268_86c1) && !plausible(0xffff_8000_0000_0000));
    }

    #[test]
    fn the_draw() {
        let women = STYLES.map(|s| s.1);
        for (seed, walk) in [(0, 1), (1, 1), (2, 2), (15, 8), (16, 9), (21, 14), (22, 1)] {
            assert_eq!(drawn(seed, &women), walk);
        }
        let men = MENS.map(|s| s.1);
        for (seed, walk) in [(0, 1), (13, 7), (14, 8), (19, 13), (20, 1)] {
            assert_eq!(drawn(seed, &men), walk);
        }
        // One group: always that one.
        assert!((0..100).all(|seed| drawn(seed, &[1]) == 1));
    }

    /// A man in Jason's place: the slots Jason's group has, and no more.
    #[test]
    fn a_man_as_jason() {
        let f = game();
        let p = plan(&f, BASE, 1, &[(CAL, 1)], None).unwrap();
        assert_eq!(p.base, (0x5500_f000, 0x5500_f800));
        assert_eq!((p.lead_walk.normal, p.lead_walk.heels, p.lead_walk.stairs), (400, None, 402));
        assert_eq!((p.styles.len(), p.styles[0].normal, p.styles[0].heels, p.styles[0].stairs), (1, 529, None, 602));
        let sp = p.special.clone().unwrap();
        assert_eq!((sp.slots.len(), sp.indoors), (9, None));
        assert!(JASON_LACKS.iter().all(|i| sp.slots.iter().all(|s| s.name != SPECIAL[*i].0)));
        let all = Switches { walk: true, moods: true, water: true, extra: true, special: true, build: true };
        // Whatever walk is chosen, his own; no heels.
        for style in [1, 3, 14] {
            let (w, set, motion) = wanted(&p, all, style);
            let at = |i: u16| w.iter().find(|x| x.0 == i).map(|x| x.1);
            assert_eq!((at(5), at(6), at(7)), (Some(529), None, Some(602)));
            assert_eq!((set, motion), (0x5300_0000 + 0x10 * 529, 0x7700_0000 + 29));
            assert_eq!((at(8), at(5 + 7), at(5 + 16)), (Some(603), Some(607), Some(616)));
            for s in &sp.slots {
                // With no indoor walk of his that slot stays Jason's.
                let want = if s.fill == Fill::Indoors { s.lead } else { 529 };
                assert_eq!(at(s.index), Some(want), "{:08x}", s.name);
            }
            assert_eq!(w.len(), 2 + 4 + 9 + 4 + 9);
        }
        // The men's draw.
        let p = plan(&f, BASE, 1, &MENS, None).unwrap();
        assert_eq!((p.styles.len(), p.styles[12].normal, wanted(&p, all, 14).0[0]), (13, 528, (5, 528)));
    }

    /// A group of the other kind is not put in the copy, and the reason is told.
    #[test]
    fn only_a_group_of_the_leads_kind() {
        let f = game();
        for (lead, walks, whose) in [(0, vec![(CAL, 1)], "a man's"), (0, MENS.to_vec(), "a man's"), (1, vec![(ANDREA, 1)], "a woman's"), (1, STYLES.to_vec(), "a woman's")] {
            let Err(NoCopy::Wrong(e)) = plan(&f, BASE, lead, &walks, None) else { panic!("{lead} {walks:x?}") };
            assert!(e.contains(&format!("is {whose}")), "{e}");
        }
        // A group the game has not: not yet, and nothing is made.
        assert!(matches!(plan(&f, BASE, 0, &[(0x1234_5678, 1)], None), Err(NoCopy::NotYet(_))));
        assert!(matches!(plan(&f, BASE, 0, &[], None), Err(NoCopy::Wrong(_))));
    }

    /// Mandy, another woman, Lucia herself and Mandy again: one copy, holding nothing of who was before.
    #[test]
    fn from_one_character_to_another() {
        let f = game();
        let all = Switches { walk: true, moods: true, water: true, extra: true, special: true, build: true };
        let key = |id: &str| crate::everyone::ALL.iter().find(|c| c.0 == id).unwrap().2;
        let mut its = Its::default();
        // Nobody chosen: nothing is made, however often.
        its.follow(&f, BASE, 0, 0, None);
        its.write(all, 0, Some(5));
        assert!(its.plan.is_none() && its.copy == (0, 0, 0) && its.style == 0 && lines_of(&its, 0, "Lucia")[0].is_empty());
        // Mandy, before anything of her record is known.
        its.follow(&f, BASE, 0, crate::roster::MANDY, None);
        its.write(all, 0, None);
        assert_eq!((its.style, its.plan.as_ref().unwrap()), (1, &hers(&f).unwrap()));
        its.write(all, 0, Some(5));
        let copy = its.copy;
        let u16_at = |i: usize| unsafe { ((copy.1 + 2 * i) as *const u16).read() };
        let table = || (0..SLOTS).map(u16_at).collect::<Vec<_>>();
        let mandys = table();
        assert_eq!((its.style, u16_at(5), u16_at(6), u16_at(5 + 21)), (3, 203, 301, 203));
        // Someone else as the player: the walk stays.
        its.follow(&f, BASE, 0, crate::roster::MANDY, None);
        its.write(all, 0, None);
        assert_eq!((its.style, its.copy, table()), (3, copy, mandys.clone()));
        // Andrea: her own walk whatever is chosen, in the same copy.
        for chosen in [0, 14] {
            its.follow(&f, BASE, 0, key("andrea"), None);
            its.write(all, chosen, Some(5));
            assert_eq!((its.style, its.copy, u16_at(5), u16_at(6), u16_at(7)), (1, copy, 530, 700, 602 - 300));
        }
        // Not known yet: nothing of hers, and tried again.
        its.follow(&f, BASE, 0, key("vicki"), None);
        assert!(its.plan.is_none() && matches!(its.no_copy, Some(NoCopy::NotYet(_))));
        its.tried = None;
        its.follow(&f, BASE, 0, key("vicki"), Some(crate::donors::WOMEN));
        its.write(all, 3, Some(5));
        assert_eq!((its.copy, table()), (copy, mandys.clone()));
        // Her own: by her key, whoever is the player and whatever their seed.
        for seed in [None, Some(5), Some(0), Some(21)] {
            its.write(all, 0, seed);
            assert_eq!((its.style, u16_at(5)), (VICKIS, 200 + VICKIS as u16));
        }
        // A man as Lucia: off, and what is said.
        its.follow(&f, BASE, 0, key("cal"), None);
        its.write(all, 0, Some(5));
        assert!(its.plan.is_none() && lines_of(&its, 0, "Cal")[0].starts_with("anim: Lucia as Cal: OFF, they move as Lucia: the character's group"));
        // Lucia herself: no plan, and the copy is kept for the next one.
        its.follow(&f, BASE, 0, 0, None);
        assert!(its.plan.is_none() && its.copy == copy && lines_of(&its, 0, "Lucia")[0].contains("themselves again"));
        // A slot the last one had changed is the lead's again where the next one changes none.
        its.follow(&f, BASE, 0, crate::roster::MANDY, None);
        let lucias: Vec<u16> = { let mut t = vec![0u8; SLOTS * 2]; f.bytes(0x5500_0800, &mut t); t.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect() };
        assert_eq!(table(), lucias);
        its.write(all, 0, Some(5));
        assert_eq!((its.copy, table()), (copy, mandys));
    }

    /// Vicki's walk of the fourteen.
    const VICKIS: usize = 1;

    /// Everyone but Mandy has one walk, always the same; Mandy's goes with the player's seed.
    #[test]
    fn a_walk_of_their_own() {
        let f = game();
        let all = Switches { walk: true, moods: true, water: true, extra: true, special: true, build: true };
        let key = |id: &str| crate::everyone::ALL.iter().find(|c| c.0 == id).unwrap().2;
        // As worked out apart from the game's files (`eleccion` of recast-12/animaciones.json).
        let chosen = |id: &str, of: &[(u32, u32)]| of[drawn(key(id) as u16, &of.iter().map(|w| w.1).collect::<Vec<_>>()) - 1].0;
        for (id, walk) in [("vicki", 0x3c5c_31c6), ("ali", 0x1a20_6d77), ("kat", 0x4062_b9fb), ("petra", 0x1a20_6d77)] {
            assert_eq!(chosen(id, &STYLES), walk, "{id}");
        }
        for (id, walk) in [("abe_gonzales", 0x0e2a_418b), ("alex", 0x0552_6152)] {
            assert_eq!(chosen(id, &MENS), walk, "{id}");
        }
        let walk = |lead: usize, id: &str, chosen: usize, seed: Option<u16>| {
            let mut its = Its::default();
            its.follow(&f, BASE, lead, key(id), Some([donors::WOMEN, donors::MEN][lead]));
            its.write(all, chosen, seed);
            its.style
        };
        for id in ["vicki", "ali"] {
            assert!((0..22).all(|s| walk(0, id, 0, Some(s)) == walk(0, id, 0, None)), "{id}");
            assert_eq!(walk(0, id, 14, None), 14);
        }
        for id in ["abe_gonzales", "alex"] {
            assert!((0..20).all(|s| walk(1, id, 0, Some(s)) == walk(1, id, 0, None)), "{id}");
            assert_eq!(walk(1, id, 2, None), 2);
        }
        // One of a gang: that walk alone.
        assert_eq!(walk(1, "artim", 9, Some(9)), 1);
        // Mandy, as before.
        for (seed, style) in [(0, 1), (2, 2), (15, 8), (21, 14)] {
            assert_eq!(walk(0, "mandy", 0, Some(seed)), style);
        }
    }

    /// The walk by build in Normal's place and wherever their walk goes; the rest, and what a body falls back
    /// on, stay those of their group. Not with a walk chosen in the file, nor for who has no build in the table.
    #[test]
    fn a_walk_by_their_build() {
        let f = game();
        let all = Switches { walk: true, moods: true, water: true, extra: true, special: true, build: true };
        let key = |id: &str| crate::everyone::ALL.iter().find(|c| c.0 == id).unwrap().2;
        let u16_at = |its: &Its, i: usize| unsafe { ((its.copy.1 + 2 * i) as *const u16).read() };
        let u64_at = |its: &Its, o: usize| unsafe { ((its.copy.0 + o) as *const u64).read() };
        let mut its: [Its; settings::LEADS] = Default::default();
        its[0].follow(&f, BASE, 0, key("erin_henshaw"), Some(donors::WOMEN));
        its[1].follow(&f, BASE, 1, key("bledar"), Some(donors::MEN));
        for i in &mut its {
            i.write(all, 0, None);
        }
        // Thin; muscular and of a gang (whose own set is the default still).
        let (erin, bledar) = (its[0].style, 500 + 31);
        assert_eq!((u16_at(&its[0], 5), u16_at(&its[0], 6), u16_at(&its[0], 7), u16_at(&its[0], 5 + 21)), (800, 301, 302, 800));
        assert_eq!((u16_at(&its[1], 5), u16_at(&its[1], 6), u16_at(&its[1], 7), u16_at(&its[1], 5 + 21)), (812, 0xffff, 602, 812));
        assert_eq!((u64_at(&its[0], DEFAULT_SET), u64_at(&its[0], DEFAULT_MOTION)), (0x5300_0000 + 0x10 * (200 + erin as u64), 0x7700_0000 + erin as u64));
        assert_eq!((u64_at(&its[1], DEFAULT_SET), u64_at(&its[1], DEFAULT_MOTION)), (0x5300_0000 + 0x10 * bledar, 0x7700_0000 + 31));
        assert!(lines_of(&its[0], 0, "Erin")[0].ends_with("; by their build thin 0x320"));
        // Off, or another walk asked for: that walk. The other lead's copy stays.
        its[0].write(Switches { build: false, ..all }, 0, None);
        assert_eq!((u16_at(&its[0], 5), u16_at(&its[1], 5)), (200 + erin as u16, 812));
        its[0].write(all, 4, None);
        assert_eq!((u16_at(&its[0], 5), u16_at(&its[0], 5 + 21)), (204, 204));
        its[0].write(Switches { walk: false, ..all }, 0, None);
        assert_eq!((u16_at(&its[0], 5), u16_at(&its[0], 5 + 21)), (100, 121));
        // Mandy after her: nothing of a build.
        its[0].follow(&f, BASE, 0, crate::roster::MANDY, None);
        its[0].write(all, 0, Some(5));
        assert!(its[0].plan.as_ref().unwrap().build.is_none() && u16_at(&its[0], 5) == 203 && !lines_of(&its[0], 0, "Mandy")[0].contains("build"));
        // Not as expected in the game: their walk without it, and the reason in the log.
        let mut f = game();
        for n in 1..=14 {
            f.poke(0x5500_0800 + 0x1000 * n + 2 * (5 + BUILD_AT), &300u16.to_le_bytes());
        }
        let mut its = Its::default();
        its.follow(&f, BASE, 0, key("erin_henshaw"), Some(donors::WOMEN));
        its.write(all, 0, None);
        assert_eq!((its.style, u16_at(&its, 5)), (erin, 200 + erin as u16));
        assert!(lines_of(&its, 0, "Erin")[0].contains("the walk of their build (thin) NOT available"));
    }

    /// Each lead with their own: what one does leaves the other's copy as it is.
    #[test]
    fn both_leads_at_once() {
        let f = game();
        let all = Switches { walk: true, moods: true, water: true, extra: true, special: true, build: true };
        let key = |id: &str| crate::everyone::ALL.iter().find(|c| c.0 == id).unwrap().2;
        let mut its: [Its; settings::LEADS] = Default::default();
        its[0].follow(&f, BASE, 0, crate::roster::MANDY, None);
        its[1].follow(&f, BASE, 1, key("cal"), Some(CAL));
        its[0].write(all, 0, Some(2));
        its[1].write(all, 0, None);
        let u16_at = |copy: (usize, usize, usize), i: usize| unsafe { ((copy.1 + 2 * i) as *const u16).read() };
        assert_ne!(its[0].copy.0, its[1].copy.0);
        assert_eq!((u16_at(its[0].copy, 5), u16_at(its[1].copy, 5), u16_at(its[1].copy, 6)), (202, 529, 0xffff));
        // The copies keep the names of the leads' groups: the game tells the leads by them.
        assert_eq!([0, 1].map(|l| unsafe { ((its[l].copy.0 + NAME) as *const u32).read() }), [LUCIA, JASON]);
        // Jason's place to another man; Lucia's stays.
        its[1].follow(&f, BASE, 1, key("abe_gonzales"), Some(crate::donors::MEN));
        its[1].write(all, 14, Some(3));
        assert_eq!((u16_at(its[0].copy, 5), u16_at(its[1].copy, 5), its[1].style), (202, 528, 13));
        // Jason himself: nothing of his is touched any more.
        its[1].follow(&f, BASE, 1, 0, None);
        its[1].write(all, 0, Some(3));
        assert!(its[1].plan.is_none() && its[0].plan.is_some());
    }

    /// The special slots are read with Lucia's sets and the donor's indoor one.
    #[test]
    fn the_special_slots_as_read() {
        let p = hers(&game()).unwrap();
        let sp = p.special.as_ref().unwrap();
        assert_eq!((sp.indoors, sp.slots.len()), (Some(320), 14));
        for (i, s) in sp.slots.iter().enumerate() {
            assert_eq!((s.name, s.index, s.lead, s.fill), (SPECIAL[i].0, (5 + 21 + i) as u16, (121 + i) as u16, SPECIAL[i].1));
        }
    }

    /// Without the special slots the copy is still made, and they are never written.
    #[test]
    fn without_the_special_slots_the_rest_stays() {
        let lucia_table = 0x5500_0800;
        let donor_table = 0x5500_1800;
        for (at, v) in [(lucia_table + 2 * (5 + 21 + 3), 0xffffu16), (lucia_table + 2 * (5 + 21 + 3), 100), (donor_table + 2 * (5 + 20), 0xffff), (donor_table + 2 * (5 + 20), 321)] {
            let mut f = game();
            f.poke(at, &v.to_le_bytes());
            let p = hers(&f).unwrap();
            assert!(p.special.is_err(), "{at:#x} {v}");
            assert_eq!(p.styles[0].normal, 201);
            let all = Switches { walk: true, moods: true, water: true, extra: true, special: true, build: true };
            let (w, ..) = wanted(&p, all, 1);
            assert_eq!(w.len(), 3 + 4 + 9 + 4);
            assert!(w.iter().all(|(i, _)| (*i as usize) < 5 + 21));
        }
    }

    /// What each special slot holds, only with the walk on.
    #[test]
    fn the_special_walks() {
        let p = hers(&game()).unwrap();
        let sp = p.special.clone().unwrap();
        let at = |w: &[(u16, u16)], i: u16| w.iter().find(|x| x.0 == i).map(|x| x.1);
        let on = Switches { walk: true, moods: false, water: false, extra: false, special: true, build: true };
        let (w, set, motion) = wanted(&p, on, 3);
        assert_eq!((set, motion), (p.styles[2].default_set, p.styles[2].default_motion));
        for s in &sp.slots {
            let want = match s.fill {
                Fill::Walk => Some(p.styles[2].normal),
                Fill::Heels => p.styles[2].heels,
                Fill::Indoors => sp.indoors,
            };
            assert_eq!(at(&w, s.index), want, "{:08x}", s.name);
        }
        assert_eq!((at(&w, sp.slots[0].index), at(&w, sp.slots[5].index), at(&w, sp.slots[11].index)), (Some(203), Some(301), Some(320)));
        // Another walk: they follow it.
        let (w, ..) = wanted(&p, on, 14);
        assert_eq!(at(&w, sp.slots[0].index), Some(214));
        // Off: Lucia's own.
        for sw in [Switches { special: false, ..on }, Switches { walk: false, ..on }] {
            let (w, ..) = wanted(&p, sw, 3);
            for s in &sp.slots {
                assert_eq!(at(&w, s.index), Some(s.lead));
            }
        }
        // Written and taken back; the other slots are not touched.
        let f = game();
        let mut record = [0u8; GROUP_SIZE];
        assert!(f.bytes(p.base.0, &mut record));
        let mut table = vec![0u8; SLOTS * 2];
        assert!(f.bytes(0x5500_0800, &mut table));
        let (copy, tat) = make_copy(&record, &table).unwrap();
        let u16_at = |i: u16| unsafe { ((tat + 2 * i as usize) as *const u16).read() };
        let (w, set, motion) = wanted(&p, on, 3);
        assert!(unsafe { apply(copy, tat, p.slots, &w, set, motion) });
        assert_eq!(u16_at(sp.slots[3].index), 203);
        let (w, set, motion) = wanted(&p, Switches { special: false, ..on }, 3);
        assert!(unsafe { apply(copy, tat, p.slots, &w, set, motion) });
        assert_eq!(u16_at(sp.slots[3].index), sp.slots[3].lead);
    }

    /// A line only when the slots differ from the last one.
    #[test]
    fn the_slots_of_each_second() {
        let mut last = Seen::default();
        let mut now = Seen::default();
        assert_eq!(now.line(&last), None);
        now.asked.extend([NORMAL, 0x483b_a5c8, 0x1234_5678]);
        now.used.insert(NORMAL);
        let line = now.line(&last).unwrap();
        assert_eq!(line, "anim: slots this second: asked 12345678, Normal, vault_exit_stop; in use Normal");
        last = now.clone();
        assert_eq!(now.line(&last), None);
        now.used.insert(0x391d_e9e0);
        assert!(now.line(&last).unwrap().ends_with("in use cautious, Normal"));
        let only_asked = Seen { asked: [STAIRS].into(), used: Default::default() };
        assert!(only_asked.line(&last).unwrap().ends_with("asked stairs; in use none"));
    }

    /// Written only when a set changes and has held; flicker is named once.
    #[test]
    fn the_slots_only_when_they_change() {
        let mut log = SlotLog::default();
        let set = |a: &[u32], u: &[u32]| Seen { asked: a.iter().copied().collect(), used: u.iter().copied().collect() };
        let a = set(&[NORMAL], &[NORMAL]);
        let mut lines = Vec::new();
        for _ in 0..30 {
            lines.extend(log.step(a.clone()));
            lines.extend(log.step(Seen::default()));
        }
        assert_eq!(lines, ["anim: slots now: asked Normal; in use Normal"]);
        // A short flicker: nothing.
        assert_eq!(log.step(set(&[STAIRS], &[NORMAL])), None);
        for _ in 0..10 {
            assert_eq!(log.step(a.clone()), None);
        }
        // A set that holds: one line.
        assert_eq!(log.step(set(&[0x391d_e9e0], &[NORMAL])), None);
        let stairs = set(&[STAIRS], &[STAIRS]);
        let mut lines = Vec::new();
        for _ in 0..20 {
            lines.extend(log.step(stairs.clone()));
        }
        assert_eq!(lines, ["anim: slots now: asked stairs; in use stairs (briefly before: cautious)"]);
        // Constant flicker: at most one line per change that holds.
        let ab = set(&[NORMAL, STAIRS], &[NORMAL]);
        let mut lines = Vec::new();
        for i in 0..10 {
            lines.extend(log.step(if i % 2 == 0 { a.clone() } else { ab.clone() }));
        }
        assert!(lines.is_empty(), "{lines:?}");
    }
}
