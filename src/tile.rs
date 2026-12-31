//! The picture of a woman's own hairstyle in the salon's and the mirror's menus (1.3.5), the page of memory
//! that tells the mod's menus how its switches are, and what lets VISE give a picture back (trial 11).
//!
//! The menu's portraits are pictures VISE makes for it (`vise.gameui.picture_load`) and gives back. VISE
//! 0.4.0 leaves the last three bytes of a texture's description as they were on its stack, and they
//! go into the texture (`+0x43..+0x46`). With 0x40 at `+0x44`, by chance, the game's routine that frees a
//! texture stops at an `int3` when it has memory (game+0x4fb0508), and the game closes (0x80000003, found
//! with ReLove's 1.3.1 test n, 2026-12-19). That is all the routine does with the mark: after the `int3` it
//! jumps back and frees the texture as any other. So the `int3` is made a `nop` (`frees`), for every
//! picture of any script. The menu loads and gives back portraits only once it is told here that it is.
//!
//! The hairstyle that stands for hers (`mirror::OURS`) came with its own picture, another hair than the
//! one she gets. The game has one with her kind of hair: the mannequin of `MANNEQUIN`, a hairstyle
//! neither menu offers. A frame of these menus asks for its hairstyle's picture in one place
//! (game+0x22bfd73), by the hairstyle's name. There the mannequin's name is given in place of hers, and
//! all that follows is the game's own: what it loads, shows and lets go of is the mannequin's picture,
//! by its own name and its own key, however often the menus are opened.
//!
//! Only the picture's name changes: the hairstyle put on is the one the menu knows, at another place.
//!
//! 1.3.3 had a copy of that picture beside it, which VISE loaded through a script: without either of
//! the two the wrong one was seen (GitHub issue #8). Before that the key was changed where the game
//! finds a picture (`called::FIND_PICTURE`): it files what it loads under the key asked for and takes
//! it out under the key of what was found, so that was good for the first menu opened only.

#[cfg(windows)]
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

#[cfg(windows)]
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

#[cfg(any(windows, test))]
use crate::hook::Patch;
use crate::hook::{self, Regs};
use crate::{mem, mirror, wears::{self, say}};

/// A frame asks for its picture: the pictures there are, the frame's two names, the hairstyle's (r9),
/// its colour. The frame's names and the hairstyle's are noted together, to let go of it by later.
const ASK: usize = 0x27f_8910;
const ASK_SITE: usize = 0x22b_fd73;
/// The hairstyle of the game whose mannequin has long dark hair parted in the middle.
const MANNEQUIN: u32 = 0xc803_c0b1;

/// In the routine that frees a texture: `test byte [rcx+0x44], 0x40` (`rcx` the texture).
#[cfg(any(windows, test))]
const FREE_TEST: usize = 0x4fb_0465;
#[cfg(any(windows, test))]
const FREE_TEST_BYTES: [u8; 4] = [0xF6, 0x41, 0x44, 0x40];
/// Where it goes with the mark on and memory in the texture: `int3`, and a jump back to the way of all.
#[cfg(any(windows, test))]
const FREE_STOP: usize = 0x4fb_0508;
#[cfg(any(windows, test))]
const FREE_STOP_BYTES: [u8; 6] = [0xCC, 0xE9, 0x6B, 0xFF, 0xFF, 0xFF];

/// The page: "MNDY", 2, a field of 1.3.3's picture (0), at +12 1 once a picture can be given back
/// (`frees`), and how the page's switches are: 4, with 1 when `names` is on, 2 when `map_letter` is, 8
/// when `fitness` is, 16 when `anim_own` is and 32 when the mod is off or will be from the next load (0: not said yet). At +20: 64, with 1 to
/// 16 for the switches of the animations (`anim::step`), 32 for the gestures
/// and 128 for the special walks; at +24 the walk chosen (0: auto), at +28 the one in use (0: none yet). At
/// +32 and +64 the ids of who is chosen for Lucia and for Jason, at +96 the menu's count they are from, and
/// at +100 1 once they are said (`chosen`). From
/// +0x1000 on, the pictures of ours the menu's script is to load (`ours`). At `NOTICE`, what the player is to be told.
pub const PAGE: usize = 0x4d52_4c00_0000;
/// The rest, from +0x1000 on, is for the pictures of ours (`ours`).
pub const SIZE: usize = 0x5_0000;
#[cfg(windows)]
const MARK: u32 = 0x5944_4e4d;

static BOARD: AtomicUsize = AtomicUsize::new(0);
static SAID: AtomicU32 = AtomicU32::new(0);

/// The hairstyle whose picture is to be asked for. `styled`: hers stands for the player's own.
fn pictured(hairstyle: u32, styled: impl FnOnce() -> bool) -> u32 {
    if hairstyle == mirror::OURS && styled() { MANNEQUIN } else { hairstyle }
}

/// Before the one call of `ASK`.
unsafe extern "win64" fn asked(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let hairstyle = regs.r9 as u32;
    let shown = pictured(hairstyle, || wears::styled_played(0));
    if shown != hairstyle {
        regs.r9 = u64::from(shown);
        if SAID.fetch_add(1, Relaxed) < 100 {
            say(format_args!("tile: her own hairstyle is shown with the game's picture of {shown:08x}"));
        }
    }
}

/// Before the mod's other hooks and apart from them: the game no longer closes when a picture of VISE's is
/// given back. Told to the menu, which without it neither loads nor gives back a portrait.
#[cfg(windows)]
pub fn frees(base: usize) {
    board();
    let read = |at: usize, n: usize| {
        let mut b = vec![0u8; n];
        if mem::bytes(base + at, &mut b) { b } else { Vec::new() }
    };
    let done = free_patch(base, &read(FREE_TEST, FREE_TEST_BYTES.len()), &read(FREE_STOP, FREE_STOP_BYTES.len())).and_then(|p| hook::write_live(p.as_slice()));
    match done {
        Ok(()) => {
            say(format_args!("tile: the game no longer stops when a picture of the menu's is given back"));
            let board = BOARD.load(Relaxed);
            if board != 0 {
                // SAFETY: our page, never freed.
                unsafe { (*((board + 12) as *const AtomicU32)).store(1, Relaxed) };
            }
        }
        Err(e) => say(format_args!("tile: the stop at a freed picture is NOT taken off, the menu shows no portraits: {e}")),
    }
}

/// The change for the bytes there now; `None`: it is made already.
#[cfg(any(windows, test))]
fn free_patch(base: usize, test: &[u8], stop: &[u8]) -> Result<Option<Patch>, String> {
    if test != FREE_TEST_BYTES || stop.len() != FREE_STOP_BYTES.len() || stop[1..] != FREE_STOP_BYTES[1..] || !matches!(stop[0], 0xCC | 0x90) {
        return Err(format!("the bytes at {:#x} are {test:02x?}, at {:#x} {stop:02x?}", base + FREE_TEST, base + FREE_STOP));
    }
    Ok((stop[0] == 0xCC).then(|| Patch { at: base + FREE_STOP, expected: vec![0xCC], new: vec![0x90], what: "a freed picture's stop" }))
}

pub fn install(base: usize) {
    #[cfg(windows)]
    board();
    match hook::redirect_call(base + ASK_SITE, base + ASK, asked, false, "a hairstyle's picture").and_then(|p| hook::write_live(&[p])) {
        Ok(()) => say(format_args!("tile: 1 hook placed")),
        Err(e) => say(format_args!("tile: NOT placed, her own hairstyle keeps its first picture: {e}")),
    }
}

#[cfg(windows)]
fn board() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(make_board);
}

#[cfg(windows)]
fn make_board() {
    // SAFETY: a page of our own at a free address, or none.
    let page = unsafe { VirtualAlloc(PAGE as *const c_void, SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
    if page != PAGE {
        say(format_args!("tile: no page at {PAGE:#x}: no switches and no portraits in the menu"));
        return;
    }
    // SAFETY: the page just made, readable and writable.
    unsafe {
        (*((PAGE + 4) as *const AtomicU32)).store(2, Relaxed);
        (*(PAGE as *const AtomicU32)).store(MARK, Relaxed);
    }
    BOARD.store(page, Relaxed);
}

/// How the switches of the mod's page and of its menu are to be shown (`settings::resets`).
pub fn switches(names: bool, map_letter: bool, fitness: bool, anim_own: bool, off: bool) {
    #[cfg(any(not(windows), test))]
    crate::pengvin_menu::switches([names, map_letter, fitness, anim_own, !off]);
    let board = BOARD.load(Relaxed);
    if board != 0 {
        // SAFETY: our page, never freed.
        unsafe { (*((board + 16) as *const AtomicU32)).store(4 | u32::from(names) | u32::from(map_letter) << 1 | u32::from(fitness) << 3 | u32::from(anim_own) << 4 | u32::from(off) << 5, Relaxed) };
    }
}

/// What the player is told (`removal`): how many were told, for how many seconds and the words, a zero after them.
pub const NOTICE: usize = PAGE + 0xc00;
const WORDS: usize = 120;

pub fn notice(count: u32, seconds: u32, words: &str) {
    #[cfg(any(not(windows), test))]
    crate::pengvin_menu::told(count, seconds, words);
    if mem::u32(NOTICE) == Some(count) {
        return;
    }
    let mut text = [0u8; WORDS];
    let n = words.len().min(WORDS - 1);
    text[..n].copy_from_slice(&words.as_bytes()[..n]);
    // The count last: the script reads the rest when it changes.
    let _ = write(NOTICE + 8, &text) && write(NOTICE + 4, &seconds.to_le_bytes()) && write(NOTICE, &count.to_le_bytes());
}

/// Who is chosen for Lucia and for Jason (`settings::resets`), and the menu's count taken last: the menu shows
/// it also when it never chose (Mandy's ReLove's settings file) or the file was changed by hand.
/// `playing`: who each lead is in this session, at +128 and +160: whom a reset is for.
pub fn chosen(ids: [&'static str; 2], playing: [&'static str; 2], seq: u64) {
    #[cfg(any(not(windows), test))]
    crate::pengvin_menu::said(ids, playing, seq);
    if BOARD.load(Relaxed) == 0 {
        return;
    }
    for (at, id) in [32, 32 + WHO, 128, 128 + WHO].into_iter().zip(ids.iter().chain(&playing)) {
        let mut text = [0u8; WHO];
        // Always a zero at the end; every id is shorter (a test looks).
        let n = id.len().min(WHO - 1);
        text[..n].copy_from_slice(&id.as_bytes()[..n]);
        write(PAGE + at, &text);
    }
    write(PAGE + 96, &(seq as u32).to_le_bytes());
    write(PAGE + 100, &1u32.to_le_bytes());
}
const WHO: usize = 32;

/// What the script of the menu is to read in the page at `at` (`ours`); false when there is no page.
pub fn write(at: usize, bytes: &[u8]) -> bool {
    let board = BOARD.load(Relaxed);
    if board == 0 || at < board || at + bytes.len() > board + SIZE {
        return false;
    }
    // SAFETY: within our page, never freed; the script reads it on this same thread.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len()) };
    true
}

/// How the animations' switches and walk are to be shown (`anim::step`).
pub fn anim_board(bits: u32, chosen: u32, in_use: u32) {
    let board = BOARD.load(Relaxed);
    if board != 0 {
        // SAFETY: our page, never freed.
        unsafe {
            (*((board + 24) as *const AtomicU32)).store(chosen, Relaxed);
            (*((board + 28) as *const AtomicU32)).store(in_use, Relaxed);
            (*((board + 20) as *const AtomicU32)).store(bits, Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `int3` alone is changed, and only where all is as read.
    #[test]
    fn the_stop_at_a_freed_picture() {
        let p = free_patch(0x1000, &FREE_TEST_BYTES, &FREE_STOP_BYTES).unwrap().unwrap();
        assert_eq!((p.at, &p.expected[..], &p.new[..]), (0x1000 + FREE_STOP, &[0xCC][..], &[0x90][..]));
        // Made already.
        assert!(free_patch(0, &FREE_TEST_BYTES, &[0x90, 0xE9, 0x6B, 0xFF, 0xFF, 0xFF]).unwrap().is_none());
        assert!(free_patch(0, &[0xF6, 0x41, 0x44, 0x20], &FREE_STOP_BYTES).is_err());
        assert!(free_patch(0, &FREE_TEST_BYTES, &[0xCC, 0xE9, 0x6B, 0xFF, 0xFF, 0xFE]).is_err());
        assert!(free_patch(0, &FREE_TEST_BYTES, &[0xE8, 0xE9, 0x6B, 0xFF, 0xFF, 0xFF]).is_err());
        assert!(free_patch(0, &[], &[]).is_err());
    }

    /// Against the game's file: the mark's test leads to the stop, and the stop back to the same place as
    /// without the mark. `GAME_EXE=... cargo test`.
    #[test]
    fn what_the_game_does_with_the_mark() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        let code = |at: usize, n: usize| &exe[at - 0x1000 + 0x400..][..n];
        assert!(free_patch(0, code(FREE_TEST, 4), code(FREE_STOP, 6)).unwrap().is_some());
        // mov rsi, rcx; je `on`; cmp qword [rsi+0x18], 0; jne the stop.
        let on = 0x4fb_0479;
        assert_eq!(code(FREE_TEST + 4, 10), [0x48, 0x89, 0xCE, 0x74, 0x0B, 0x48, 0x83, 0x7E, 0x18, 0x00]);
        assert_eq!(FREE_TEST + 9 + 0x0B, on);
        let to = |at: usize| (at as i64 + 4 + i64::from(i32::from_le_bytes(code(at, 4).try_into().unwrap()))) as usize;
        assert_eq!((code(on - 6, 2), to(on - 4)), (&[0x0F, 0x85][..], FREE_STOP));
        assert_eq!(to(FREE_STOP + 2), on);
        assert!(hook::is_call_to(code(ASK_SITE, 5), ASK_SITE, ASK));
    }

    #[test]
    fn only_hers_and_only_when_styled() {
        assert_eq!(pictured(mirror::OURS, || true), MANNEQUIN);
        assert_eq!(pictured(mirror::OURS, || false), mirror::OURS);
        for other in [0, MANNEQUIN, 0xf37f_3a4b, 0x9121_fb18] {
            assert_eq!(pictured(other, || true), other);
        }
    }

    #[cfg(windows)]
    #[test]
    fn what_the_script_reads() {
        board();
        let read = || [0, 4, 8, 12, 16].map(|i| mem::u32(PAGE + i));
        assert_eq!(read(), [Some(MARK), Some(2), Some(0), Some(0), Some(0)]);
        switches(false, true, false, false, false);
        assert_eq!(read(), [Some(MARK), Some(2), Some(0), Some(0), Some(6)]);
        // Her training is bit 8, her animations 16.
        switches(true, false, true, false, false);
        assert_eq!(read()[4], Some(13));
        switches(true, false, false, true, false);
        assert_eq!(read()[4], Some(21));
        switches(true, false, false, true, true);
        assert_eq!(read()[4], Some(53));
        switches(false, true, false, false, false);
        // What is told: beyond the pictures, cut to its place, the same count only once.
        notice(3, 5, &"a".repeat(300));
        notice(3, 9, "b");
        let mut words = [0u8; WORDS];
        assert!(NOTICE + 8 + WORDS <= crate::ours::AT && mem::bytes(NOTICE + 8, &mut words) && words[..WORDS - 1].iter().all(|c| *c == b'a') && words[WORDS - 1] == 0);
        assert_eq!((mem::u32(NOTICE), mem::u32(NOTICE + 4)), (Some(3), Some(5)));
        anim_board(64 | 1 | 32, 0, 3);
        assert_eq!([20, 24, 28].map(|i| mem::u32(PAGE + i)), [Some(97), Some(0), Some(3)]);
        assert_eq!(read()[4], Some(6));
        // The special walks have their own bit.
        anim_board(64 | 128 | 2, 1, 1);
        assert_eq!(mem::u32(PAGE + 20), Some(194));
        // Who is chosen: nothing until said, then each id with a zero after it, and the count.
        assert_eq!(mem::u32(PAGE + 100), Some(0));
        let who = |i: usize| {
            let mut b = [0u8; WHO];
            assert!(mem::bytes(PAGE + 32 + i * WHO, &mut b) && b[WHO - 1] == 0);
            String::from_utf8(b.split(|c| *c == 0).next().unwrap().to_vec()).unwrap()
        };
        for lead in 0..2 {
            for c in crate::settings::roster(lead) {
                assert!(c.id.len() < WHO && c.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "{}", c.id);
                chosen(if lead == 0 { [c.id, "jason"] } else { ["lucia", c.id] }, ["lucia", "jason"], 0x1_0000_0007);
                assert_eq!(who(lead), c.id);
            }
        }
        chosen(["mandy", "cal"], ["kat", "jason"], 3);
        assert_eq!((who(3).as_str(), who(4).as_str()), ("kat", "jason"));
        assert_eq!((who(0).as_str(), who(1).as_str(), mem::u32(PAGE + 96), mem::u32(PAGE + 100)), ("mandy", "cal", Some(3), Some(1)));
        // The rest of the page as it was.
        assert_eq!((read()[4], mem::u32(PAGE + 28), mem::u32(crate::ours::AT)), (Some(6), Some(1), Some(0)));
        // The script has the same address and mark, and no picture any more.
        let script = include_str!("../menu/mandys-relove-reset.luau");
        for needed in [format!("0x{PAGE:012X}"), format!("0x{MARK:08X}")] {
            assert!(script.contains(&needed), "{needed}");
        }
        assert!(!script.contains("picture_load"));
        // The mod's own menu reads it too, and loads and gives back pictures by it.
        let menu = include_str!("../menu/recast.luau");
        assert!(menu.contains(&format!("0x{NOTICE:012X}, {}", 8 + WORDS)));
        assert!(menu.contains(&format!("0x{PAGE:012X}, {}", 128 + 2 * WHO)));
        for needed in [format!("0x{PAGE:012X}"), format!("0x{MARK:08X}")] {
            assert!(menu.contains(&needed), "{needed}");
        }
    }
}
