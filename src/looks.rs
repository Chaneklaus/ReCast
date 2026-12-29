//! Each character's own hairstyles and make-ups (trial 12), by the lead whose place they take, and what of
//! an outfit's style goes on them.
//!
//! The salon and the mirror can only list the game's items, and a character's own hairstyle is a piece no
//! item has. So one of the game's stands for each (`Hair::stand`, `Makeup::stand`): it is offered with its own
//! picture and name (`mirror`), and where an outfit has it the character gets their own (`Looks::on`). From
//! then on the outfits the game puts together on that look hold the character's own pieces, which are told
//! by the same table.
//!
//! The tables are written by a program from the game's own looks (tools/gen-looks.py). What stands for one is
//! the most like it there is, and not always very like. A look of a woman's without make-up has "No Makeup"
//! (`mirror::BARE`).
//!
//! An outfit of the lead's own story comes with the lead's hairstyle, beard and make-up of that scene: those
//! stay off (`of_the_story`), and what was chosen at the salon or the barber's goes on. Not for Mandy
//! (`style::chosen`), who has the story's as she always did.
//!
//! Jason's place has the barber's hairstyles, their colours, beards and beard colours, and nothing else of a
//! person: what of his is not on sale there is his own and never goes on anyone (`Looks::on_him`). A beard
//! is an item the outfit does not name: it has the one to four pieces of it, told all together.

use crate::settings::{self, LEADS};
use crate::style::{self, Part};
use crate::{looks_men, looks_women, mirror};

type Pieces = Vec<(u32, u32)>;

/// The one variant all of these have.
const PLAIN: u32 = 0x44e2_1c90;

/// A hairstyle of the character's own: the game's that stands for it, its piece, and the colour and brows
/// it comes with.
pub struct Hair {
    pub stand: u32,
    pub own: u32,
    pub colour: &'static [(u32, Part)],
}

/// A make-up of the character's own: the game's that stands for it (the item), the piece by which that one
/// is told in an outfit (each make-up has its own), the rest it brings, and the character's own pieces.
pub struct Makeup {
    pub stand: u32,
    pub face: u32,
    pub rest: &'static [u32],
    pub own: &'static [(u32, Part)],
}

/// A beard of the character's own: the barber's that stands for it (the item), and its pieces with the
/// colour it comes with.
pub struct Beard {
    pub stand: u32,
    pub own: &'static [(u32, Part)],
}

/// A beard of the barber's: the item, the piece its length is asked by (the item itself if none has one),
/// and its pieces.
pub struct Kit {
    pub item: u32,
    pub main: u32,
    pub pieces: &'static [u32],
}

/// One character: their hairstyles, make-ups and beards besides the default, and every piece of hair,
/// make-up and beard of all their looks, by piece.
pub struct Looks {
    pub key: u64,
    pub hair: &'static [Hair],
    pub makeup: &'static [Makeup],
    pub beard: &'static [Beard],
    pub pieces: &'static [(u32, Part)],
}

/// Those known in each lead's place, by key: everyone whose body is of that lead's kind.
static TABLES: [&[Looks]; LEADS] = [&looks_women::ALL, &looks_men::ALL];

/// Jason's own hairstyle ("Caesar Cut") and beard ("Shaped Stubble", with its one piece): they stand for the
/// default of who is in his place, and never go on anyone.
pub const JASONS_HAIR: u32 = 0x6324_c736;
pub const JASONS_BEARD: u32 = 0xaa57_d686;
const JASONS_BEARD_PIECE: u32 = 0x8580_b9d6;
/// His first colour and his longer hair of the story, on sale too: kept when chosen on the character at the
/// barber's, not when they come with an outfit on Jason's own body (as Lucia's first colour, `style`).
const JASONS_WHOLE: [u32; 2] = [0xca00_e972, 0xe2e1_e38b];

/// The style pieces of each lead's own outfits, by the combinations there are.
static STORY: [&[&[(u32, Part)]]; LEADS] = [looks_women::STORY, looks_men::STORY];
/// The beard's colour Jason has by himself.
const JASONS_BEARD_COLOR: u32 = 0xb0d5_2151;

/// Whether the style of an outfit on the lead's own body is no choice of the player's: all of it, the last
/// piece of each part, is what one of the lead's own outfits has. Where one of those has something nobody
/// sells, what the lead has by themselves does not count: the game may leave it under the outfit's. `part`
/// tells the other pieces; those it tells nothing of (another character's, in a save of theirs) do not count.
fn of_the_story(lead: usize, pieces: &[(u32, u32)], part: impl Fn(u32) -> Option<Part>) -> bool {
    let sets = STORY[lead];
    let mut now: Vec<(u32, Part)> = Vec::new();
    for c in pieces.iter().map(|p| p.0).filter(|c| !crate::states::is_state(*c)) {
        let known = sets.iter().flat_map(|s| s.iter()).find(|p| p.0 == c).map(|p| p.1);
        let Some(of) = known.or_else(|| part(c)) else { continue };
        // A beard of the barber's is of several pieces.
        if known.is_none() && matches!(of, Part::Beard | Part::BeardColor) {
            return false;
        }
        now.retain(|n| n.1 != of);
        now.push((c, of));
    }
    now.sort_unstable_by_key(|n| n.0);
    let leads = |c: u32| if lead == 0 { style::lucias_own(c) } else { [JASONS_HAIR, JASONS_WHOLE[0], JASONS_BEARD_PIECE, JASONS_BEARD_COLOR].contains(&c) };
    let sold = |c: u32| if lead == 0 { looks_women::SALON_HAIR.binary_search(&c).is_ok() } else { barbers(c).is_some() };
    sets.iter().any(|s| {
        **s == now[..] || s.iter().any(|p| !leads(p.0) && !sold(p.0)) && s.iter().filter(|p| !leads(p.0)).eq(now.iter().filter(|p| !leads(p.0)))
    })
}

/// The part of a man's hair or beard a piece of the barber's is.
fn barbers(piece: u32) -> Option<Part> {
    if barbers_hair(piece) {
        Some(Part::Hair)
    } else if looks_men::BARBER_COLOR.binary_search(&piece).is_ok() {
        Some(Part::HairColor)
    } else if looks_men::BARBER_BEARD_COLOR.binary_search(&piece).is_ok() {
        Some(Part::BeardColor)
    } else {
        looks_men::BARBER_BEARDS.iter().any(|k| k.pieces.contains(&piece)).then_some(Part::Beard)
    }
}

/// What is known of the character of `key` in a lead's place.
pub fn of(lead: usize, key: u64) -> Option<&'static Looks> {
    let table = TABLES[lead];
    table.binary_search_by_key(&key, |l| l.key).ok().map(|i| &table[i])
}

/// The same of who the lead plays as now. `None`: the lead themselves, or nothing known.
pub fn now(lead: usize) -> Option<&'static Looks> {
    let key = settings::character(lead).key;
    #[cfg(test)]
    if key == crate::roster::MANDY && !settings::mandy(lead) {
        return None;
    }
    of(lead, key)
}

/// Every hairstyle that stands for one of somebody's own.
pub fn stands_for_any(item: u32) -> bool {
    looks_women::STANDS.binary_search(&item).is_ok()
}

/// Whether a hairstyle is Lucia's for certain: of her menus or of her own outfits, and nobody else's own.
pub fn lucias_hair(item: u32) -> bool {
    style::part(item) == Some(Part::Hair)
        && (looks_women::SALON_HAIR.binary_search(&item).is_ok() || lucias_too(item))
        && !TABLES[0].iter().any(|l| l.part(item).is_some())
}

fn lucias_too(piece: u32) -> bool {
    looks_women::LUCIAS_TOO.binary_search(&piece).is_ok()
}

/// Whether a piece is hair or make-up of another character than the one of `key`, and neither Lucia's nor
/// sold by the game: left in an outfit by who was played before.
pub fn anothers(lead: usize, key: u64, piece: u32) -> bool {
    !lucias_too(piece) && of(lead, key).is_some_and(|l| l.part(piece).is_none()) && TABLES[lead].iter().any(|l| l.part(piece).is_some())
}

/// Whether a piece is hair, make-up or beard that anyone in a lead's place can have, of their own or sold by the game
/// (Lucia's outfits have some of it too): never clothes, whatever else tells it.
pub fn of_a_head(lead: usize, piece: u32) -> bool {
    let sold = if lead == 0 { lucias_too(piece) } else { barbers(piece).is_some() };
    !crate::states::known_state(piece) && (sold || TABLES[lead].iter().any(|l| l.part(piece).is_some()))
}

/// A beard of the barber's, by its item.
pub fn kit(item: u32) -> Option<&'static Kit> {
    looks_men::BARBER_BEARDS.binary_search_by_key(&item, |k| k.item).ok().map(|i| &looks_men::BARBER_BEARDS[i])
}

/// Whether the length of a beard of the barber's is asked by this one.
pub fn measures_beard(piece: u32) -> bool {
    looks_men::BARBER_BEARDS.iter().any(|k| k.main == piece)
}

/// Whether an item is a hairstyle of Jason's menus.
pub fn barbers_hair(item: u32) -> bool {
    looks_men::BARBER_HAIR.binary_search(&item).is_ok()
}

/// What of a man's own is not offered in Jason's place, and why.
pub fn left_out(key: u64) -> Option<&'static str> {
    looks_men::LEFT_OUT.binary_search_by_key(&key, |l| l.0).ok().map(|i| looks_men::LEFT_OUT[i].1)
}

/// The beard of an outfit on a man (`Looks::beard_of`).
#[derive(Clone, Copy)]
pub enum BeardOn {
    Default,
    /// One of his own.
    Own(&'static Beard),
    /// One of the barber's.
    Games(&'static Kit),
    /// None that is known: his own stays.
    Unknown,
}

/// What of an outfit's hair and beard goes on a man in Jason's place (`Looks::on_him`).
pub struct OnHim {
    pub hair: Option<&'static Hair>,
    pub beard: BeardOn,
    /// All the pieces that go on, his and the barber's.
    pub style: Pieces,
}

/// What of an outfit's style goes on the character (`Looks::on`).
#[derive(Default)]
pub struct On {
    /// The hairstyle and the make-up of their own that are chosen; `None`: the default, or the game's.
    pub hair: Option<&'static Hair>,
    pub makeup: Option<&'static Makeup>,
    /// All the style pieces that go on, theirs and the game's.
    pub style: Pieces,
    /// What of the look worn does not: the default's make-up, under another of their own.
    pub off: Vec<u32>,
    /// What of the outfit does not: what the game's make-up brings besides its face.
    pub gone: Vec<u32>,
}

impl Looks {
    /// The part of a person's style a piece is, if it is one of theirs.
    pub fn part(&self, piece: u32) -> Option<Part> {
        self.pieces.binary_search_by_key(&piece, |p| p.0).ok().map(|i| self.pieces[i].1)
    }

    /// The hairstyle that stands for one of theirs, by its own piece.
    pub fn stand_of(&self, piece: u32) -> Option<u32> {
        self.hair.iter().find(|h| h.own == piece).map(|h| h.stand)
    }

    /// The style of an outfit on this character, whose look is `worn`. `whole`: an outfit on Lucia's own
    /// body, where a piece both have is hers, and one of the story's leaves them as they are. `reset`: what is
    /// left out since a Reset Hair or Make-up, those of their own by what stands for them.
    pub fn on(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)], whole: bool, reset: impl Fn(u32) -> bool) -> On {
        if whole && of_the_story(0, pieces, |c| style::part(c).filter(|_| !anothers(0, self.key, c) && !worn.iter().any(|w| w.0 == c))) {
            // Also what of hers no table of `style` has, which would be taken for a piece of the outfit's.
            let hers = |c: &u32| style::part(*c).is_none() && STORY[0].iter().any(|s| s.iter().any(|p| p.0 == *c)) && !worn.iter().any(|w| w.0 == *c);
            return On { gone: pieces.iter().map(|p| p.0).filter(hers).collect(), ..On::default() };
        }
        let theirs = |c: u32| if whole { None } else { self.part(c) };
        let part = |c: u32| style::part(c).or_else(|| theirs(c));
        let in_look = |c: u32| worn.iter().any(|w| w.0 == c);
        let of_face = |c: u32| part(c).or_else(|| self.part(c)).is_some_and(|p| !style::of_hair(p));
        let chosen = style::chosen_by(pieces, worn, whole, part);

        let picked = chosen.iter().rev().filter(|p| part(p.0) == Some(Part::Hair)).find_map(|p| self.hair.iter().find(|h| h.stand == p.0 || !whole && h.own == p.0));
        let hair = picked.filter(|h| !reset(h.stand));

        let face = pieces.iter().rev().filter(|p| !in_look(p.0)).find_map(|p| self.makeup.iter().find(|m| m.face == p.0));
        let default = pieces.iter().any(|p| p.0 == mirror::MAKEUP);
        // The game's own: what neither is theirs nor stands for it.
        let games = |c: u32| theirs(c).is_none() && !self.hair.iter().any(|h| h.stand == c) && !self.makeup.iter().any(|m| m.face == c);
        let mut out = On { hair, style: chosen.iter().filter(|p| games(p.0) && !reset(p.0)).copied().collect(), ..On::default() };
        out.makeup = if face.is_some() {
            face
        } else if whole || default || out.style.iter().any(|p| part(p.0) == Some(Part::Makeup)) {
            None
        } else {
            self.told(pieces, worn)
        }
        .filter(|m| !reset(m.face));

        if let Some(h) = hair {
            let has: Vec<Part> = out.style.iter().filter_map(|p| part(p.0)).collect();
            out.style.extend(h.colour.iter().filter(|c| !has.contains(&c.1)).map(|c| (c.0, PLAIN)));
            out.style.push((h.own, PLAIN));
        }
        if let Some(m) = out.makeup {
            if face.is_some() {
                out.style.retain(|p| !of_face(p.0));
            }
            let has: Vec<Part> = out.style.iter().filter_map(|p| part(p.0)).collect();
            out.style.extend(m.own.iter().filter(|c| !has.contains(&c.1)).map(|c| (c.0, PLAIN)));
            out.off = worn.iter().map(|w| w.0).filter(|c| of_face(*c)).collect();
        }
        // Not how far the make-up has run, which is the game's own state (`states`).
        let brought = |c: u32| !in_look(c) && !crate::states::is_state(c);
        if out.makeup.is_some() || default {
            // Whatever make-up of the game's was on before.
            out.gone = pieces.iter().map(|p| p.0).filter(|c| lucias_too(*c) && part(*c).is_none() && self.part(*c).is_none() && brought(*c)).collect();
        } else if let Some(m) = face {
            out.gone = m.rest.iter().copied().filter(|c| brought(*c)).collect();
        }
        out
    }

    /// The make-up of their own an outfit has by its pieces, put together by the game on a look that had it.
    /// All that is theirs in it is of that make-up, and where one of its pieces is missing the outfit has
    /// another in its place (Lucia's lashes, a story outfit's lipstick). `None`: the default, or not told.
    fn told(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> Option<&'static Makeup> {
        let of_face = |c: u32| self.part(c).filter(|p| !style::of_hair(*p));
        let theirs: Vec<u32> = pieces.iter().map(|p| p.0).filter(|c| of_face(*c).is_some()).collect();
        let covered = |part: Part| pieces.iter().any(|p| of_face(p.0).is_none() && style::part(p.0) == Some(part));
        let fits = |set: &[(u32, Part)]| theirs.iter().all(|t| set.iter().any(|s| s.0 == *t)) && set.iter().all(|s| theirs.contains(&s.0) || covered(s.1));
        let look: Vec<(u32, Part)> = worn.iter().filter_map(|w| of_face(w.0).map(|p| (w.0, p))).collect();
        if theirs.is_empty() || fits(&look) {
            return None;
        }
        let missing = |m: &Makeup| m.own.iter().filter(|s| !theirs.contains(&s.0)).count();
        self.makeup.iter().filter(|m| fits(m.own)).min_by_key(|m| missing(m))
    }

    /// What a Reset Hair (`hair`) or a Reset Make-up (`makeup`) leaves out from then on, of an outfit's style:
    /// the game's pieces, and what stands for those of their own (a piece of theirs may be in others too).
    pub fn reset_out(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)], whole: bool, hair: bool, makeup: bool) -> Vec<u32> {
        let on = self.on(pieces, worn, whole, |_| false);
        let own = |c: u32| on.hair.is_some_and(|h| h.own == c || h.colour.iter().any(|p| p.0 == c)) || on.makeup.is_some_and(|m| m.own.iter().any(|p| p.0 == c));
        let games = on.style.iter().map(|p| p.0).filter(|c| !own(*c) && style::part(*c).is_some_and(|x| if style::of_hair(x) { hair } else { makeup }));
        games.chain(on.hair.filter(|_| hair).map(|h| h.stand)).chain(on.makeup.filter(|_| makeup).map(|m| m.face)).collect()
    }

    /// The part of a man's hair or beard a piece is, his own or on sale at the barber's.
    pub fn part_him(&self, piece: u32) -> Option<Part> {
        self.part(piece).or_else(|| barbers(piece)).or_else(|| looks_men::JASONS_COLORS.iter().find(|j| j.0 == piece).map(|j| j.1))
    }

    /// The beard an outfit has by its pieces: one of his own, or the barber's with those very pieces; else
    /// the one with the most of those that are all there and are not just his look's.
    fn beard_of(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> BeardOn {
        let there = |c: u32| pieces.iter().any(|p| p.0 == c);
        let mut beard: Vec<u32> = pieces.iter().map(|p| p.0).filter(|c| self.part_him(*c) == Some(Part::Beard)).collect();
        beard.sort_unstable();
        beard.dedup();
        let in_look = |c: u32| worn.iter().any(|w| w.0 == c);
        let looks = worn.iter().filter(|w| self.part(w.0) == Some(Part::Beard)).count();
        if beard.is_empty() || there(JASONS_BEARD_PIECE) || beard.len() == looks && beard.iter().all(|c| in_look(*c)) {
            return BeardOn::Default;
        }
        let own = self.beard.iter().map(|b| (BeardOn::Own(b), b.own.iter().filter(|p| p.1 == Part::Beard).map(|p| p.0).collect::<Vec<u32>>()));
        let games = looks_men::BARBER_BEARDS.iter().map(|k| (self.beard.iter().find(|b| b.stand == k.item).map_or(BeardOn::Games(k), BeardOn::Own), k.pieces.to_vec()));
        let fits = |set: &Vec<u32>| set.iter().all(|c| there(*c)) && (set.len() == beard.len() || !set.iter().all(|c| in_look(*c)));
        let mut best: Option<(BeardOn, usize)> = None;
        for (on, set) in own.chain(games).filter(|x| fits(&x.1)) {
            if best.is_none_or(|b| set.len() > b.1) {
                best = Some((on, set.len()));
            }
        }
        match best {
            Some((on, _)) => on,
            None if beard.iter().all(|c| in_look(*c)) => BeardOn::Default,
            None => BeardOn::Unknown,
        }
    }

    /// The hair and the beard of an outfit on this man, whose look is `worn`. Only what is on sale at the
    /// barber's or is his own: Jason's own pieces, and those of who was played before, never go on. `whole`:
    /// an outfit on Jason's own body; one of the story's leaves him as he is. `reset`: what is left out since a Reset Hair, a beard by its pieces
    /// (his own by those of what stands for it).
    pub fn on_him(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)], whole: bool, reset: impl Fn(u32) -> bool) -> OnHim {
        if whole && of_the_story(1, pieces, |c| self.part_him(c).filter(|_| !worn.iter().any(|w| w.0 == c))) {
            return OnHim { hair: None, beard: BeardOn::Default, style: Pieces::new() };
        }
        let in_look = |c: u32| worn.iter().any(|w| w.0 == c);
        let bare = |a: Part, b: Part| !worn.iter().any(|w| self.part(w.0).is_some_and(|p| p == a || p == b));
        let sold = |c: u32, part: Part| self.part_him(c) == Some(part) && !(whole && JASONS_WHOLE.contains(&c));
        let jasons = |part: Part| pieces.iter().filter(move |p| looks_men::JASONS_COLORS.contains(&(p.0, part))).copied();
        let mut style = Pieces::new();

        // Of two hairstyles the last, as the game does.
        let games_hair = |c: u32| barbers_hair(c) && c != JASONS_HAIR && sold(c, Part::Hair);
        let last = pieces.iter().rev().find(|p| games_hair(p.0) || !whole && !in_look(p.0) && self.hair.iter().any(|h| h.own == p.0));
        let hair = last.and_then(|p| self.hair.iter().find(|h| h.stand == p.0 || h.own == p.0));
        let last = last.filter(|p| !reset(hair.map_or(p.0, |h| h.stand)));
        let hair = hair.filter(|_| last.is_some());
        style.extend(last.map(|p| hair.map_or(*p, |h| (h.own, PLAIN))));
        let colour = pieces.iter().rev().find(|p| looks_men::BARBER_COLOR.binary_search(&p.0).is_ok() && sold(p.0, Part::HairColor) && !in_look(p.0) && !reset(p.0));
        match (colour, hair) {
            (Some(c), _) => style.push(*c),
            (None, Some(h)) => style.extend(h.colour.iter().map(|c| (c.0, PLAIN))),
            _ => {}
        }
        // Who has no hair has no colour for it either: Jason's stays under what was chosen.
        if last.is_some() && !style.iter().any(|p| self.part_him(p.0) == Some(Part::HairColor)) && bare(Part::Hair, Part::HairColor) {
            style.extend(jasons(Part::HairColor));
        }

        let beard = self.beard_of(pieces, worn);
        let kit_of = |b: BeardOn| match b {
            BeardOn::Own(b) => kit(b.stand).map(|k| k.pieces),
            BeardOn::Games(k) => Some(k.pieces),
            _ => None,
        };
        let beard = if kit_of(beard).is_some_and(|k| k.iter().all(|c| reset(*c))) { BeardOn::Default } else { beard };
        match beard {
            BeardOn::Own(b) => style.extend(b.own.iter().filter(|p| p.1 == Part::Beard).map(|p| (p.0, PLAIN))),
            BeardOn::Games(k) => style.extend(pieces.iter().filter(|p| k.pieces.contains(&p.0))),
            _ => {}
        }
        let shades: Pieces = pieces.iter().filter(|p| looks_men::BARBER_BEARD_COLOR.binary_search(&p.0).is_ok() && !reset(p.0)).copied().collect();
        if !shades.iter().all(|p| in_look(p.0)) {
            style.extend(shades);
        } else if let BeardOn::Own(b) = beard {
            style.extend(b.own.iter().filter(|p| p.1 == Part::BeardColor).map(|p| (p.0, PLAIN)));
        } else if matches!(beard, BeardOn::Games(_)) && bare(Part::Beard, Part::BeardColor) {
            style.extend(jasons(Part::BeardColor));
        }
        OnHim { hair, beard, style }
    }

    /// Whether a piece of the look gives way to what goes on him: the same part of him, or the colour that a
    /// hairstyle or beard of his own is without.
    pub fn gives_way(&self, own: u32, style: &[(u32, u32)]) -> bool {
        let on = |c: u32| style.iter().any(|s| s.0 == c);
        self.part(own).is_some_and(|p| {
            style.iter().any(|s| self.part_him(s.0) == Some(p))
                || match p {
                    Part::HairColor => self.hair.iter().any(|h| h.colour.is_empty() && on(h.own)),
                    Part::BeardColor => self.beard.iter().any(|b| b.own.iter().all(|o| o.1 == Part::Beard && on(o.0))),
                    _ => false,
                }
        })
    }

    /// What a Reset Hair leaves out from then on in Jason's place: his hairstyle and beard with their colours.
    pub fn reset_out_him(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)], whole: bool) -> Vec<u32> {
        let on = self.on_him(pieces, worn, whole, |_| false);
        let own = |c: u32| {
            on.hair.is_some_and(|h| h.own == c || h.colour.iter().any(|p| p.0 == c)) || matches!(on.beard, BeardOn::Own(b) if b.own.iter().any(|p| p.0 == c))
        };
        // The colour of one of his own is on sale too for two of them: left in the outfit it would stay on.
        let sold = |c: u32| looks_men::BARBER_COLOR.binary_search(&c).is_ok();
        let mut out: Vec<u32> = on.style.iter().map(|p| p.0).filter(|c| !own(*c) || sold(*c)).collect();
        out.extend(on.hair.map(|h| h.stand));
        if let BeardOn::Own(b) = on.beard {
            out.extend(kit(b.stand).into_iter().flat_map(|k| k.pieces));
        }
        out
    }

    /// Whether an outfit asked for a man has what stands for his own hair or beard: the default, or another.
    pub fn stands_in(&self, pieces: &[(u32, u32)], worn: &[(u32, u32)]) -> bool {
        let hair = pieces.iter().any(|p| p.0 == JASONS_HAIR || p.0 == JASONS_BEARD_PIECE || self.hair.iter().any(|h| h.stand == p.0));
        // By the pieces of what stands for it, not by his own, which the game has put there from him.
        let beard = || matches!(self.beard_of(pieces, worn), BeardOn::Own(b) if !b.own.iter().filter(|o| o.1 == Part::Beard).all(|o| pieces.iter().any(|p| p.0 == o.0)));
        hair || beard()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANDY: u64 = crate::roster::MANDY;

    fn of_list(list: &[u32]) -> Pieces {
        list.iter().map(|c| (*c, PLAIN)).collect()
    }

    fn sorted(pieces: &[(u32, u32)]) -> Vec<u32> {
        let mut v: Vec<u32> = pieces.iter().map(|p| p.0).collect();
        v.sort_unstable();
        v
    }

    fn named(id: &str) -> &'static Looks {
        of(0, crate::everyone::ALL.iter().find(|c| c.0 == id).unwrap().2).unwrap()
    }

    /// What they wear of make-up and hair at the end: the look's under what is chosen, as `wears::put_together`.
    fn dressed(looks: &Looks, look: &Pieces, on: &On) -> Pieces {
        let part = |c: u32| style::part(c).or_else(|| looks.part(c));
        let gives_way = |c: u32| part(c).is_some_and(|x| x != Part::Makeup && on.style.iter().any(|s| part(s.0) == Some(x)));
        look.iter().filter(|p| !on.off.contains(&p.0) && !gives_way(p.0)).chain(&on.style).copied().collect()
    }

    #[test]
    fn the_tables() {
        for (lead, table) in TABLES.iter().enumerate() {
            assert!(table.windows(2).all(|w| w[0].key < w[1].key));
            for l in *table {
                assert!(of(lead, l.key).is_some() && crate::roster::kind(l.key).is_some());
                assert!(l.pieces.windows(2).all(|w| w[0].0 < w[1].0));
                // The two ways to tell a piece agree, and none is taken for a garment or a body.
                for (c, p) in l.pieces {
                    assert!(style::part(*c).is_none_or(|s| s == *p), "{:x} {c:08x}", l.key);
                    assert!(!crate::zrox::is_wearable(*c) && crate::body_parts::BODY.binary_search(c).is_err(), "{:x} {c:08x}", l.key);
                }
                for h in l.hair {
                    assert!((if lead == 0 { stands_for_any(h.stand) } else { barbers_hair(h.stand) && h.stand != JASONS_HAIR }) && style::part(h.stand) == Some(Part::Hair) && l.part(h.own) == Some(Part::Hair) && l.part(h.stand).is_none());
                    assert!(h.colour.iter().all(|c| l.part(c.0) == Some(c.1) && style::of_hair(c.1) && c.1 != Part::Hair));
                }
                for m in l.makeup {
                    assert!([m.stand, m.face].iter().all(|c| style::part(*c) == Some(Part::Makeup)));
                    assert!(!m.own.is_empty() && m.own.iter().all(|c| l.part(c.0) == Some(c.1) && !style::of_hair(c.1)));
                    assert!(lucias_too(m.face) && m.rest.iter().all(|r| lucias_too(*r)));
                }
            }
        }
        assert!([&looks_women::STANDS[..], &looks_women::SALON_HAIR, &looks_women::LUCIAS_TOO].iter().all(|t| t.windows(2).all(|w| w[0] < w[1])));
        // One piece of a part in each of the story's, none of them the game's state, and each combination once.
        for (lead, sets) in STORY.iter().enumerate() {
            assert_eq!(sets.len(), [78, 37][lead]);
            for (i, s) in sets.iter().enumerate() {
                assert!(s.windows(2).all(|w| w[0].0 < w[1].0) && !sets[..i].contains(s));
                assert!(s.iter().enumerate().all(|(j, p)| !crate::states::is_state(p.0) && s[..j].iter().all(|o| o.1 != p.1)));
                assert!(s.iter().all(|p| style::part(p.0).is_none_or(|x| x == p.1) && (lead == 1 || lucias_too(p.0))), "{s:08x?}");
            }
        }
        // How many there are: what is not offered is left out by the program that writes them, which says so.
        let all = &looks_women::ALL;
        assert_eq!((all.len(), all.iter().map(|l| l.hair.len()).sum::<usize>(), all.iter().map(|l| l.makeup.len()).sum::<usize>()), (84, 60, 108));
        let all = &looks_men::ALL;
        assert_eq!((all.len(), all.iter().map(|l| l.hair.len()).sum::<usize>(), all.iter().map(|l| l.beard.len()).sum::<usize>()), (224, 40, 25));
        assert!(all.iter().all(|l| l.makeup.is_empty()) && looks_women::ALL.iter().all(|l| l.beard.is_empty()));
    }

    /// Jason's barber: what is on sale is told by its part, nothing of it is Lucia's, and what stands for a
    /// man's own beard is one of its items and not the default's.
    #[test]
    fn the_barbers() {
        assert!([&looks_men::BARBER_HAIR[..], &looks_men::BARBER_COLOR, &looks_men::BARBER_BEARD_COLOR].iter().all(|t| t.windows(2).all(|w| w[0] < w[1])));
        assert!(looks_men::BARBER_BEARDS.windows(2).all(|w| w[0].item < w[1].item) && looks_men::LEFT_OUT.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(looks_men::BARBER_HAIR.iter().all(|c| style::part(*c) == Some(Part::Hair) && looks_women::SALON_HAIR.binary_search(c).is_err() && !stands_for_any(*c)));
        assert!(looks_men::BARBER_COLOR.iter().all(|c| style::part(*c) == Some(Part::HairColor)));
        assert!(barbers_hair(JASONS_HAIR) && kit(JASONS_BEARD).unwrap().pieces == [JASONS_BEARD_PIECE]);
        assert!(JASONS_WHOLE.iter().all(|c| barbers_hair(*c) || looks_men::BARBER_COLOR.contains(c)));
        for k in &looks_men::BARBER_BEARDS {
            assert!((1..=4).contains(&k.pieces.len()) && (k.pieces.contains(&k.main) || k.main == k.item) && measures_beard(k.main), "{:08x}", k.item);
            assert!(k.pieces.iter().all(|c| style::part(*c).is_none() && !crate::zrox::is_wearable(*c)));
        }
        for l in &looks_men::ALL {
            assert!(l.hair.iter().map(|h| h.own).chain(l.pieces.iter().filter(|p| p.1 == Part::Hair).map(|p| p.0)).all(|c| !barbers_hair(c)) && l.part(JASONS_BEARD_PIECE).is_none());
            for b in l.beard {
                assert!(kit(b.stand).is_some() && b.stand != JASONS_BEARD && b.own.iter().any(|p| p.1 == Part::Beard));
                assert!(b.own.iter().all(|c| l.part(c.0) == Some(c.1) && matches!(c.1, Part::Beard | Part::BeardColor)));
            }
        }
        assert!(looks_men::LEFT_OUT.iter().all(|o| of(1, o.0).is_some()));
        assert_eq!((looks_men::BARBER_HAIR.len(), looks_men::BARBER_COLOR.len(), looks_men::BARBER_BEARDS.len()), (130, 63, 43));
    }

    /// Of Jason's as in his everyday outfits: his body, hair, beard, their colours and his chest's hair.
    const JASON: [u32; 6] = [0x0a10_293e, JASONS_HAIR, 0xca00_e972, JASONS_BEARD_PIECE, 0xb0d5_2151, 0xb202_4167];

    fn him(id: &str) -> &'static Looks {
        of(1, crate::everyone::ALL.iter().find(|c| c.0 == id).unwrap().2).unwrap()
    }

    /// The outfit the game puts together on `on` with an item chosen: its pieces in place of those of that kind.
    fn chosen_on(l: &Looks, on: &[(u32, u32)], new: &[u32]) -> Pieces {
        let parts: Vec<Part> = new.iter().filter_map(|c| l.part_him(*c)).collect();
        on.iter().filter(|p| l.part_him(p.0).is_none_or(|x| !parts.contains(&x))).copied().chain(of_list(new)).collect()
    }

    /// As `wears::his_pieces`.
    fn dressed_him(l: &Looks, look: &Pieces, on: &OnHim) -> Pieces {
        look.iter().filter(|p| !l.gives_way(p.0, &on.style)).chain(&on.style).copied().collect()
    }

    fn of_part(l: &Looks, pieces: &[(u32, u32)], part: Part) -> Vec<u32> {
        sorted(pieces).into_iter().filter(|c| l.part_him(*c) == Some(part)).collect()
    }

    /// Every man, with Jason's own outfit and with all that is on sale: only what was chosen goes on, whole, the
    /// game's next outfit on it says the same, and the default or a reset gives him back his own.
    #[test]
    fn every_man_at_the_barbers() {
        let none = |_: u32| false;
        for l in &looks_men::ALL {
            let used = |c: u32| l.hair.iter().any(|h| h.own == c || h.colour.iter().any(|o| o.0 == c)) || l.beard.iter().any(|b| b.own.iter().any(|o| o.0 == c));
            let mut look = of_list(&[0x7e57_0001, 0x7e57_0002]);
            for (c, p) in l.pieces.iter().filter(|p| !used(p.0)) {
                if !look.iter().any(|x| l.part(x.0) == Some(*p)) {
                    look.push((*c, PLAIN));
                }
            }
            let jason = of_list(&JASON);
            let on = |pieces: &[(u32, u32)], whole| dressed_him(l, &look, &l.on_him(pieces, &look, whole, none));
            // Jason's own, on his body or left in what is put together on him: nothing of it.
            assert_eq!(on(&jason, true), look, "{:x}", l.key);
            assert_eq!(on(&look, false), look);
            assert!(l.reset_out_him(&jason, &look, true).is_empty() && l.reset_out_him(&look, &look, false).is_empty());
            let check = |new: &[u32], want: &[u32], part: Part| {
                let mut want = want.to_vec();
                want.sort_unstable();
                for (from, whole) in [(&look, false), (&jason, true)] {
                    let asked = chosen_on(l, from, new);
                    // The rest as he has it, the first two of these are what outfits of his story have.
                    if whole && new.iter().any(|c| JASONS_WHOLE.contains(c) || [0xa0fb_660a, 0xc81a_2fcb].contains(c)) {
                        assert_eq!(on(&asked, true), look);
                        continue;
                    }
                    let now = on(&asked, whole);
                    assert_eq!(of_part(l, &now, part), want, "{:x} {new:08x?} {whole}", l.key);
                    assert!(now.iter().filter(|p| !look.contains(p)).all(|p| l.part_him(p.0).is_some()));
                    // His other parts are as they were, but for the colour of what he had none of.
                    let same = |x: Part| of_part(l, &now, x) == of_part(l, &look, x);
                    assert!(if matches!(part, Part::Hair | Part::HairColor) { same(Part::Beard) && same(Part::BeardColor) } else { same(Part::Hair) && same(Part::HairColor) }, "{:x} {new:08x?}", l.key);
                    // Again, of what the game puts together on that.
                    assert_eq!(sorted(&on(&now, false)), sorted(&now), "{:x} {new:08x?}", l.key);
                    let default = match part {
                        Part::Hair => Some(JASONS_HAIR),
                        Part::Beard => Some(JASONS_BEARD_PIECE),
                        _ => None,
                    };
                    if let Some(d) = default {
                        assert_eq!(of_part(l, &on(&chosen_on(l, &now, &[d]), false), part), of_part(l, &look, part));
                        assert!(l.stands_in(&chosen_on(l, &now, &[d]), &look) && !l.stands_in(&now, &look));
                    }
                    for (pieces, whole) in [(&asked, whole), (&now, false)] {
                        let out = l.reset_out_him(pieces, &look, whole);
                        assert_eq!(out.is_empty(), now == look, "{:x} {new:08x?}", l.key);
                        assert_eq!(dressed_him(l, &look, &l.on_him(pieces, &look, whole, |c| out.contains(&c))), look, "{:x} {new:08x?}", l.key);
                    }
                }
            };
            for c in looks_men::BARBER_HAIR.iter().filter(|c| **c != JASONS_HAIR) {
                check(&[*c], &[l.hair.iter().find(|h| h.stand == *c).map_or(*c, |h| h.own)], Part::Hair);
            }
            for c in looks_men::BARBER_COLOR.iter().filter(|c| !look.iter().any(|p| p.0 == **c)) {
                check(&[*c], &[*c], Part::HairColor);
            }
            for k in looks_men::BARBER_BEARDS.iter().filter(|k| k.item != JASONS_BEARD) {
                let own = l.beard.iter().find(|b| b.stand == k.item).map(|b| b.own.iter().filter(|p| p.1 == Part::Beard).map(|p| p.0).collect::<Vec<u32>>());
                check(k.pieces, own.as_deref().unwrap_or(k.pieces), Part::Beard);
            }
            for five in looks_men::BARBER_BEARD_COLOR.chunks(5) {
                check(five, five, Part::BeardColor);
            }
        }
    }

    /// Cal as Jason, 2026-12 log: the barber's "Long Slick Back", "Intense Jet Black" and "Light Growth" with its
    /// colour were left out of him; and what the mirror and the barber have of his own.
    #[test]
    fn cal_at_the_barbers() {
        let cal = him("cal");
        let look = of_list(&[0x7e57_0001, 0x4fd4_2898, 0xa9c3_587e, 0x0663_3054, 0x3012_6b6f]);
        let chosen = [0xc81a_2fcb, 0x0900_2d44, 0xbd52_7351, 0x922b_201d, 0x4f93_5c6b, 0xef63_7836, 0x515b_c092, 0x3821_c17d];
        let asked = of_list(&[&[0x1aa4_451f, 0xc8c7_3da0], &chosen[..], &[0x1542_86cd]].concat());
        let now = dressed_him(cal, &look, &cal.on_him(&asked, &look, false, |_| false));
        assert_eq!(sorted(&now), sorted(&of_list(&[&[0x7e57_0001], &chosen[..]].concat())));
        // The colour alone leaves him his beard; a moustache takes all of it.
        let colour = dressed_him(cal, &look, &cal.on_him(&of_list(&chosen[3..]), &look, false, |_| false));
        assert!(colour.contains(&(0x0663_3054, PLAIN)) && !colour.contains(&(0x3012_6b6f, PLAIN)) && colour.contains(&(0x922b_201d, PLAIN)));
        let hipster = cal.on_him(&of_list(&[0x3afa_90d1, 0x5bb6_15ac]), &look, false, |_| false);
        assert!(matches!(hipster.beard, BeardOn::Games(k) if k.item == 0x8bf3_19bd) && hipster.hair.is_none());
        assert_eq!(of_part(cal, &dressed_him(cal, &look, &hipster), Part::Beard), [0x3afa_90d1, 0x5bb6_15ac]);
        // His other beard, by "Woolly Boxed Beard".
        let woolly = cal.on_him(&of_list(kit(0x7b48_71c8).unwrap().pieces), &look, false, |_| false);
        assert!(matches!(woolly.beard, BeardOn::Own(_)) && of_part(cal, &dressed_him(cal, &look, &woolly), Part::Beard) == [0x505e_2cdc]);
        // Another man's hair or beard, or Jason's own, left in a save by who was played before: never on him.
        let others = of_list(&[him("raul").pieces.iter().find(|p| p.1 == Part::Hair).unwrap().0, 0x0721_e081, 0x8e45_b3e6, 0xaa65_0a4e, 0x24c6_eae6, 0xa25e_b6e9]);
        assert!(cal.on_him(&others, &look, false, |_| false).style.is_empty());
        // Pieces of a beard that make none: his own.
        assert!(matches!(cal.on_him(&of_list(&[0x5bb6_15ac]), &look, false, |_| false).beard, BeardOn::Unknown));
    }

    /// Everyone's own: chosen, it goes on whole; the game's next outfit on it is told by its pieces; a reset
    /// or the default takes it off, and the next one is on alone.
    #[test]
    fn each_of_their_own() {
        for l in looks_women::ALL.iter().filter(|l| l.key != MANDY) {
            // A look with a piece of each part that none of the others is made of alone.
            let used = |c: u32| l.makeup.iter().any(|m| m.own.iter().any(|o| o.0 == c)) || l.hair.iter().any(|h| h.own == c || h.colour.iter().any(|o| o.0 == c));
            let mut look = Pieces::new();
            for (c, p) in l.pieces.iter().filter(|p| !used(p.0)) {
                if !look.iter().any(|x| l.part(x.0) == Some(*p)) {
                    look.push((*c, PLAIN));
                }
            }
            let body = of_list(&[0x7e57_0001, 0x7e57_0002]);
            look.extend(&body);
            for h in l.hair {
                let on = l.on(&[&look[..], &of_list(&[h.stand])].concat(), &look, false, |_| false);
                let now = dressed(l, &look, &on);
                let hair: Vec<u32> = now.iter().map(|p| p.0).filter(|c| l.part(*c) == Some(Part::Hair) || style::part(*c) == Some(Part::Hair)).collect();
                assert_eq!(hair, [h.own], "{:x} {:08x}", l.key, h.stand);
                assert!(h.colour.iter().all(|c| now.iter().any(|p| p.0 == c.0)) && body.iter().all(|b| now.contains(b)));
                // Again, of what the game puts together on it: the same.
                let again = l.on(&now, &look, false, |_| false);
                assert_eq!(sorted(&dressed(l, &look, &again)), sorted(&now), "{:x} {:08x}", l.key, h.stand);
                // The default, and a reset: her look as it was.
                let back = l.on(&[&now[..], &of_list(&[mirror::OURS])].concat().into_iter().filter(|p| p.0 != h.own).collect::<Pieces>(), &look, false, |_| false);
                assert_eq!(sorted(&dressed(l, &look, &back)), sorted(&look));
                assert_eq!(l.reset_out(&now, &look, false, true, false), [h.stand]);
                assert!(l.reset_out(&now, &look, false, false, true).is_empty());
                assert_eq!(sorted(&dressed(l, &look, &l.on(&now, &look, false, |c| c == h.stand))), sorted(&look));
            }
            for m in l.makeup {
                let kit: Vec<u32> = [m.face].into_iter().chain(m.rest.iter().copied()).collect();
                for whole in [false, true] {
                    let on = l.on(&[&look[..], &of_list(&kit)].concat(), &look, whole, |_| false);
                    let now = dressed(l, &look, &on);
                    let face: Vec<u32> = sorted(&now).into_iter().filter(|c| l.part(*c).or(style::part(*c)).is_some_and(|p| !style::of_hair(p))).collect();
                    assert_eq!(face, sorted(&of_list(&m.own.iter().map(|o| o.0).collect::<Vec<_>>())), "{:x} {:08x}", l.key, m.stand);
                    assert!(m.rest.iter().all(|r| on.gone.contains(r) || crate::states::is_state(*r) || look.iter().any(|w| w.0 == *r)));
                    let again = l.on(&now, &look, false, |_| false);
                    assert_eq!(sorted(&dressed(l, &look, &again)), sorted(&now), "{:x} {:08x}", l.key, m.stand);
                    // A hairstyle of the game's changes nothing of it.
                    let hair = l.on(&[&now[..], &of_list(&[0x1d01_3211])].concat(), &look, false, |_| false);
                    assert!(hair.makeup.is_some_and(|x| x.stand == m.stand) && hair.style.contains(&(0x1d01_3211, PLAIN)));
                    // The default, one of the game's (each takes the place of the face before), and a reset.
                    let bare: Pieces = now.iter().filter(|p| style::part(p.0) != Some(Part::Makeup)).copied().collect();
                    let back = l.on(&[&bare[..], &of_list(&[mirror::MAKEUP])].concat(), &look, false, |_| false);
                    assert_eq!(sorted(&dressed(l, &look, &back)), sorted(&look));
                    if !l.makeup.iter().any(|x| x.face == 0xcd31_8bac) {
                        let games = l.on(&[&bare[..], &of_list(&[0xcd31_8bac])].concat(), &look, false, |_| false);
                        assert!(games.makeup.is_none() && games.style == of_list(&[0xcd31_8bac]));
                    }
                    assert_eq!(l.reset_out(&now, &look, false, false, true), [m.face]);
                    assert_eq!(sorted(&dressed(l, &look, &l.on(&now, &look, false, |c| c == m.face))), sorted(&look));
                }
            }
        }
    }

    /// Valentina's fourth look has her default make-up without two of its pieces, and is not taken for it.
    #[test]
    fn a_make_up_with_less_on() {
        let l = named("valentina");
        let m = l.makeup.iter().find(|m| m.stand == 0xbb78_bc7c).unwrap();
        let mut look: Vec<u32> = m.own.iter().map(|o| o.0).collect();
        look.extend([0xd86b_d72a, 0x444f_d895]);
        let look = of_list(&look);
        assert!(l.on(&look, &look, false, |_| false).makeup.is_none());
        let on = l.on(&[&look[..], &of_list(&[m.face])].concat(), &look, false, |_| false);
        let now = dressed(l, &look, &on);
        assert_eq!(now.len(), look.len() - 2);
        assert!(l.on(&now, &look, false, |_| false).makeup.is_some_and(|x| x.stand == m.stand));
    }

    /// A salon colour stays with a hairstyle of her own, and one of the game's takes its place.
    #[test]
    fn with_the_games() {
        let l = looks_women::ALL.iter().find(|l| l.key != MANDY && l.hair.iter().any(|h| h.colour.iter().any(|c| c.1 == Part::HairColor))).unwrap();
        let h = l.hair.iter().find(|h| h.colour.iter().any(|c| c.1 == Part::HairColor)).unwrap();
        let on = l.on(&of_list(&[h.stand, 0x0018_6f21]), &[], false, |_| false);
        assert!(on.style.contains(&(0x0018_6f21, PLAIN)) && on.style.contains(&(h.own, PLAIN)));
        assert_eq!(on.style.iter().filter(|p| style::part(p.0).or(l.part(p.0)) == Some(Part::HairColor)).count(), 1);
        let mut out = l.reset_out(&of_list(&[h.stand, 0x0018_6f21]), &[], false, true, true);
        out.sort_unstable();
        let mut both = [0x0018_6f21, h.stand];
        both.sort_unstable();
        assert_eq!(out, both);
        let on = l.on(&of_list(&[0x1d01_3211, h.colour[0].0]), &[], false, |_| false);
        assert!(on.hair.is_none() && on.style == of_list(&[0x1d01_3211]));
    }

    /// The lead's own outfits, on the lead's body: the hairstyle, the beard and the make-up they come with leave
    /// everyone in that place as they are, also over what the lead has by themselves. What was chosen at the
    /// salon or the barber's goes on, and Mandy has the story's as before.
    #[test]
    fn the_storys_outfits() {
        let none = |_: u32| false;
        let of_set = |s: &[(u32, Part)]| of_list(&s.iter().map(|p| p.0).collect::<Vec<_>>());
        let everyday = of_list(&[0xc370_5dc9, 0xafa8_b4c2, 0x2e50_b2e8, 0x776b_20b8, 0x5305_781b]);
        let look = |l: &Looks| {
            let used = |c: u32| l.hair.iter().any(|h| h.own == c) || l.makeup.iter().any(|m| m.own.iter().any(|o| o.0 == c)) || l.beard.iter().any(|b| b.own.iter().any(|o| o.0 == c));
            let mut look = of_list(&[0x7e57_0001]);
            for (c, p) in l.pieces.iter().filter(|p| !used(p.0)) {
                if !look.iter().any(|x| l.part(x.0) == Some(*p)) {
                    look.push((*c, PLAIN));
                }
            }
            look
        };
        for l in looks_women::ALL.iter().filter(|l| l.key != MANDY) {
            let look = look(l);
            for s in looks_women::STORY {
                let sold = s.iter().all(|p| style::lucias_own(p.0) || looks_women::SALON_HAIR.contains(&p.0));
                for asked in [of_set(s), [&everyday[..], &of_set(s)].concat()].iter().take(if sold { 1 } else { 2 }) {
                    let on = l.on(asked, &look, true, none);
                    assert!(on.hair.is_none() && on.makeup.is_none() && on.style.is_empty() && on.off.is_empty(), "{:x} {s:08x?}", l.key);
                    assert!(asked.iter().all(|p| style::part(p.0).is_some() || on.gone.contains(&p.0) || look.contains(p)) && !on.gone.iter().any(|c| look.contains(&(*c, PLAIN))));
                    assert!(l.reset_out(asked, &look, true, true, true).is_empty());
                    // A hairstyle and a make-up of the salon's, and none, chosen over it, each in its place.
                    let bare: Pieces = asked.iter().filter(|p| style::part(p.0) != Some(Part::Makeup)).copied().collect();
                    let hair = l.on(&[&asked[..], &of_list(&[0x1d01_3211])].concat(), &look, true, none);
                    assert!(hair.style.contains(&(0x1d01_3211, PLAIN)) && hair.gone.is_empty());
                    let face = l.on(&[&bare[..], &of_list(&[0x5a8e_7e54])].concat(), &look, true, none);
                    assert!(face.style.contains(&(0x5a8e_7e54, PLAIN)) || face.makeup.is_some_and(|m| m.face == 0x5a8e_7e54));
                    if let Some(m) = l.makeup.iter().find(|m| m.stand == mirror::BARE) {
                        assert!(l.on(&[&bare[..], &of_list(&[mirror::BARE])].concat(), &look, true, none).makeup.is_some_and(|x| std::ptr::eq(x, m)));
                    }
                }
            }
        }
        let boat = of_list(&[0xa187_dec1, 0xb969_1420, 0x2e50_b2e8, 0x776b_20b8, 0x5305_781b, 0xa91a_1d63]);
        assert!(of_the_story(0, &boat, style::part) && style::chosen(&boat, &[], true) == of_list(&[0xa187_dec1, 0xa91a_1d63]));
        for l in &looks_men::ALL {
            let look = look(l);
            for s in looks_men::STORY {
                let asked = of_set(s);
                assert!(l.on_him(&asked, &look, true, none).style.is_empty() && l.reset_out_him(&asked, &look, true).is_empty(), "{:x} {s:08x?}", l.key);
                let over = |new: &[u32]| l.on_him(&[&asked[..], &of_list(new)].concat(), &look, true, none);
                assert!(over(&[0x1db8_7671]).style.iter().any(|p| p.0 == l.hair.iter().find(|h| h.stand == 0x1db8_7671).map_or(0x1db8_7671, |h| h.own)));
                assert!(over(&[0x0900_2d44]).style.iter().any(|p| p.0 == 0x0900_2d44) || look.iter().any(|p| p.0 == 0x0900_2d44));
                // Not on Jason's body: chosen for him, whatever they are.
                let hair = s.iter().find(|p| p.1 == Part::Hair).map(|p| p.0).filter(|c| barbers_hair(*c) && *c != JASONS_HAIR);
                assert!(hair.is_none_or(|c| !l.on_him(&of_list(&[c]), &look, false, none).style.is_empty()));
            }
        }
        // A beard alone is in outfits of his without his body: it is no outfit of the story's.
        assert!([0x1f9f_4954, 0x6bfb_dc1a].iter().all(|c| !of_the_story(1, &of_list(&[*c]), barbers)));
    }

    /// One of his own that comes without a colour takes the default's off too, as in his own look, and one with
    /// a shade chosen has that.
    #[test]
    fn a_beard_without_a_colour() {
        let donnie = him("donnie");
        let look = of_list(&[0x7e57_0001, 0x0457_5e64, 0xf2be_73b4]);
        let on = donnie.on_him(&of_list(kit(0x6731_42a6).unwrap().pieces), &look, false, |_| false);
        assert_eq!(dressed_him(donnie, &look, &on), of_list(&[0x7e57_0001, 0x1283_fab9]));
        let again = donnie.on_him(&of_list(&[0x1283_fab9, 0x922b_201d]), &look, false, |_| false);
        assert_eq!(dressed_him(donnie, &look, &again), of_list(&[0x7e57_0001, 0x1283_fab9, 0x922b_201d]));
        assert_eq!(dressed_him(donnie, &look, &donnie.on_him(&look, &look, false, |_| false)), look);
    }

    /// Kat's look without make-up: hers comes off, and stays off in what the game puts together on that.
    #[test]
    fn no_make_up() {
        let kat = named("kat");
        let m = kat.makeup.iter().find(|m| m.stand == mirror::BARE).unwrap();
        assert!(m.own.iter().all(|o| o.1 == Part::Lashes));
        let theirs: Vec<u32> = kat.pieces.iter().filter(|p| !style::of_hair(p.1)).map(|p| p.0).filter(|c| !kat.makeup.iter().any(|m| m.own.iter().any(|o| o.0 == *c))).collect();
        let look = [&of_list(&theirs)[..], &of_list(&[m.own[0].0])].concat();
        assert!(look.len() > 1 && kat.on(&look, &look, false, |_| false).makeup.is_none());
        let bare = dressed(kat, &look, &kat.on(&[&look[..], &of_list(&[mirror::BARE])].concat(), &look, false, |_| false));
        assert_eq!(bare, of_list(&[m.own[0].0]));
        assert_eq!(dressed(kat, &look, &kat.on(&bare, &look, false, |_| false)), bare);
        // On who has no such look, and on Lucia's own body, it is nothing.
        assert!(style::chosen(&of_list(&[mirror::BARE]), &[], false).is_empty());
        assert_eq!(looks_women::ALL.iter().filter(|l| l.makeup.iter().any(|m| m.stand == mirror::BARE)).count(), 9);
        assert!(of(0, MANDY).unwrap().makeup.is_empty());
    }

    /// Lucia's prison bun (afbc682d) is Mia's other hairstyle too: on Lucia's body it is the outfit's, and
    /// chosen on her it is hers.
    #[test]
    fn what_lucia_has_too() {
        let mia = named("mia");
        let h = mia.hair.iter().find(|h| h.own == 0xafbc_682d).unwrap();
        let on = mia.on(&of_list(&[0xafbc_682d]), &[], true, |_| false);
        assert!(on.hair.is_none() && on.style.is_empty());
        // With something of the salon's it is no more the story's alone.
        let on = mia.on(&of_list(&[0xafbc_682d, 0x5a8e_7e54]), &[], true, |_| false);
        assert!(on.hair.is_none() && on.style == of_list(&[0xafbc_682d, 0x5a8e_7e54]));
        assert!(mia.on(&of_list(&[0xafbc_682d]), &[], false, |_| false).hair.is_some_and(|x| x.stand == h.stand));
        // Never left out as somebody else's, on anyone.
        assert!(looks_women::ALL.iter().all(|l| !anothers(0, l.key, 0xafbc_682d) && l.pieces.iter().all(|p| !anothers(0, l.key, p.0))));
        assert!(looks_women::SALON_HAIR.iter().chain(&looks_women::STANDS).all(|i| !anothers(0, MANDY, *i)));
        // Somebody else's own hairstyle is.
        let vickis = named("vicki").hair[0].own;
        assert!(anothers(0, named("kat").key, vickis) && !anothers(0, crate::roster::VICKI, vickis));
        // Nor is one of theirs taken for Lucia's own hairstyle.
        assert!(lucias_hair(0xc370_5dc9) && lucias_hair(0x1d01_3211));
        assert!(!lucias_hair(0xafbc_682d) && !lucias_hair(0xf7d5_f3de) && !lucias_hair(vickis) && !lucias_hair(mirror::OURS));
    }

    /// Mandy's pieces are told as they were, and another's by the table, each lead by who plays it.
    #[test]
    fn told_by_who_is_played() {
        let with = |lucia, jason, c| {
            settings::PICKED.with(|p| p.set([Some(lucia), Some(jason)]));
            let out = [style::part_on(0, c), style::part_on(1, c)];
            settings::PICKED.with(|p| p.set([None, None]));
            out
        };
        let (c, p) = *named("kat").pieces.iter().find(|p| style::part(p.0).is_none()).unwrap();
        assert_eq!(with("kat", "jason", c), [Some(p), None]);
        assert_eq!(with("kat", "cal", c), [Some(p), None]);
        for (lucia, jason) in [("mandy", "jason"), ("lucia", "jason"), ("lucia", "kat"), ("cal", "jason")] {
            assert_eq!(with(lucia, jason, c), [None, None]);
        }
        for (c, _) in of(0, MANDY).unwrap().pieces {
            assert_eq!(with("mandy", "jason", *c), [style::part(*c); 2]);
        }
    }
}
