//! Books hold what a tribe knows. A book records one or two discoveries its
//! author has, and its copies stand in one building: the tribe's library,
//! school or scribe, or else the author's home. When nobody in the tribe
//! still knows something, a reader who finds it on the shelf brings it back.
//! A building that falls takes its books with it, and a conqueror carries
//! some of the loser's away.

use super::arts::pick_topic;
use super::ports::*;
use std::collections::{BTreeMap, BTreeSet};

use rand::RngExt;

use super::language_tech::{pick_book_title, Book, BookTopic};
use super::tongues;
use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::math::DetMath;

/// Literacy from which a person can work through a book.
pub(crate) const READER: f32 = 0.3;
/// Discoveries one book records.
const RECORDS: usize = 2;
/// Tiles from a building within which its people use its shelves.
const SHELF_REACH: i32 = 8;
/// Tiles from an author's home within which a library is the place for their book.
const LIBRARY_REACH: i32 = 40;
/// Chance per library pass that a fully literate reader takes down a given book
/// that many copies make easy to find.
const READ_CHANCE: f32 = 0.25;
/// Tiles within which people tell an author what they know.
const EARSHOT: f32 = 8.0;
/// What a round of daily work with letters adds to literacy: as much as a
/// reading lesson from a neighbour.
const PRACTICE: f32 = 0.035;
/// How far that practice goes, the same as for anyone who knows writing.
const PRACTISED: f32 = 0.6;
/// Copies of a printed book.
const PRINTED: u32 = 50;
/// Most copies made by hand of one book.
const HAND_COPIES: u32 = 20;
/// Most books a conqueror carries off from one war.
const SPOILS: usize = 12;
const SPOILS_REACH: i32 = 60;
/// Books kept in one world.
const MOST_BOOKS: usize = 500;

/// What happened to books and sightings in this world since it was loaded, for measurement.
#[derive(Clone, Copy, Debug, Default)]
pub struct LibraryTally {
    pub read: u64,
    pub recovered: u64,
    pub recovered_farming: u64,
    pub destroyed: u64,
    pub carried_off: u64,
    pub sightings: u64,
    pub forgotten: u64,
    pub forgotten_farming: u64,
}

/// Labels and belongings kept among the discoveries that are not knowledge.
pub(crate) fn is_knowledge(name: &str) -> bool {
    !matches!(name, "rich" | "poor" | "dog")
}

fn holds_books(kind: BuildingKind) -> bool {
    matches!(
        kind,
        BuildingKind::Library
            | BuildingKind::School
            | BuildingKind::University
            | BuildingKind::Scribe
            | BuildingKind::BookStore
    )
}

fn distance(b: &impl Venue, x: i32, y: i32) -> i32 {
    let (nx, ny) = b.closest_footprint_tile(x, y);
    (nx - x).abs().max((ny - y).abs())
}

fn owners(buildings: &[impl Venue]) -> FxHashMap<u32, Sym> {
    buildings
        .iter()
        .filter_map(|b| Some((b.id(), b.owner_lineage()?)))
        .collect()
}

/// The tribe a book belongs to now: whoever owns the shelf it stands on, or else its author's.
fn holder(book: &Book, owners: &FxHashMap<u32, Sym>) -> Sym {
    book.shelf
        .and_then(|id| owners.get(&id).copied())
        .unwrap_or_else(|| book.lineage_id.as_str().into())
}

/// Where a tribe's book from a home at `home` belongs: the nearest place of
/// learning, or the nearest house.
fn shelf_for<B: Venue>(buildings: &[B], lineage: Sym, home: (i32, i32)) -> Option<u32> {
    let nearest = |fits: fn(&B) -> bool, reach: i32| {
        buildings
            .iter()
            .filter(|b| b.owner_lineage() == Some(lineage) && b.is_operational() && fits(b))
            .map(|b| (distance(b, home.0, home.1), b.id()))
            .filter(|&(d, _)| d <= reach)
            .min()
            .map(|(_, id)| id)
    };
    nearest(|b| holds_books(b.kind()), LIBRARY_REACH)
        .or_else(|| nearest(|b| b.is_home(), LIBRARY_REACH))
        .or_else(|| nearest(|b| holds_books(b.kind()) || b.is_home(), i32::MAX))
}

fn topic_of<W: World>(name: &str) -> BookTopic {
    let any = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if any(&["star", "astro", "lunar", "moon", "orbit", "space", "telescope"]) {
        BookTopic::Astronomy
    } else if any(&["math", "geometry", "algebra", "calculus"]) {
        BookTopic::Mathematics
    } else if any(&["cartography", "navigation", "map", "compass"]) {
        BookTopic::Geography
    } else if any(&["barter", "currency", "trade", "bank", "market"]) {
        BookTopic::Economics
    } else if any(&["law", "government", "treaty", "borders", "territory"]) {
        BookTopic::Law
    } else if any(&["ritual", "faith", "prayer", "religion", "temple"]) {
        BookTopic::Religion
    } else if any(&["philosophy", "ethics", "logic"]) {
        BookTopic::Philosophy
    } else if any(&["song", "music", "dance", "poetry", "story"]) {
        BookTopic::Poetry
    } else if any(&["writing", "language", "chronicle", "history"]) {
        BookTopic::History
    } else {
        match W::subject(name) {
            Subject::Healing => BookTopic::Medicine,
            Subject::Building | Subject::Crafting | Subject::Quarrying => BookTopic::Engineering,
            _ => BookTopic::Science,
        }
    }
}

/// How many of the books each tribe holds record each discovery. A captured book
/// counts for those who took it.
fn recorded<'a>(books: &'a [Book], buildings: &[impl Venue]) -> FxHashMap<(Sym, &'a str), u32> {
    let mut counts = FxHashMap::default();
    let owners = owners(buildings);
    for book in books {
        let holder = holder(book, &owners);
        for name in &book.records {
            *counts.entry((holder, name.as_str())).or_insert(0) += 1;
        }
    }
    counts
}

/// The one or two things an author writes down, of all that they and their own
/// people beside them know: what the tribe's books say least about, then what
/// fewest of the tribe still know. `turn` settles ties, so authors differ.
fn what_to_record<W: World>(
    author: &W::Person,
    organisms: &[W::Person],
    counts: &FxHashMap<(Sym, &str), u32>,
    turn: u64,
) -> (Vec<String>, Option<BookTopic>) {
    let mut known: BTreeMap<&str, u32> = author.subjects().map(|d| (d.as_str(), 0)).collect();
    let tribe: Vec<_> = organisms
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == author.lineage_id())
        .collect();
    for o in &tribe {
        if (o.x() - author.x()).abs().max((o.y() - author.y()).abs()) <= EARSHOT {
            known.extend(o.subjects().map(|d| (d.as_str(), 0)));
        }
    }
    for o in &tribe {
        for d in o.subjects() {
            if let Some(knowers) = known.get_mut(d.as_str()) {
                *knowers += 1;
            }
        }
    }
    let known: Vec<(&str, u32)> = known.into_iter().filter(|(d, _)| is_knowledge(d)).collect();
    if known.is_empty() {
        return (Vec::new(), None);
    }
    // Reduced before the cast, so 32-bit and 64-bit builds pick the same records.
    let first = (turn % known.len() as u64) as usize;
    let mut ranked: Vec<(u32, u32, usize, usize)> = (0..known.len())
        .map(|i| {
            let written = counts
                .get(&(author.lineage_id(), known[i].0))
                .copied()
                .unwrap_or(0);
            (written, known[i].1, (i + first) % known.len(), i)
        })
        .collect();
    ranked.sort_unstable();
    let records: Vec<String> = ranked
        .into_iter()
        .take(RECORDS)
        .map(|(_, _, _, i)| known[i].0.to_string())
        .collect();
    let topic = topic_of::<W>(&records[0]);
    (records, Some(topic))
}

/// Makes room for one more book. The first to go is one whose every record
/// stands in another book the same tribe holds, so knowledge is the last thing lost.
fn drop_spare_books(books: &mut Vec<Book>, buildings: &[impl Venue], keep: usize) {
    while books.len() > keep {
        let counts = recorded(books, buildings);
        let owners = owners(buildings);
        let spare = books
            .iter()
            .position(|b| {
                b.records
                    .iter()
                    .all(|r| counts[&(holder(b, &owners), r.as_str())] > 1)
            })
            .unwrap_or(0);
        books.remove(spare);
    }
}

/// How well `copies` of a book can be found when someone looks for it.
fn findable(copies: u32) -> f32 {
    1.0 - 0.5f32.det_powi(copies.min(16) as i32)
}

pub(crate) trait Library: World {
    /// Book figures since the world was loaded, for measurement.
    fn knowledge_figures(&self) -> Vec<(&'static str, u64)> {
        let l = &self.culture().library_tally;
        vec![
            ("books_read", l.read),
            ("recovered", l.recovered),
            ("recovered_farming", l.recovered_farming),
            ("books_destroyed", l.destroyed),
            ("books_carried_off", l.carried_off),
            ("sightings", l.sightings),
            ("forgotten", l.forgotten),
            ("forgotten_farming", l.forgotten_farming),
            (
                "books_shelved",
                self.culture().books.iter().filter(|b| b.shelf.is_some()).count() as u64,
            ),
        ]
    }

    /// Each author writes down some of what they know, if their people have reached writing.
    fn write_books(&mut self, authors: &[usize]) {
        let counts = recorded(&self.culture().books, self.venues());
        let mut written: Vec<Book> = Vec::new();
        for &i in authors {
            let o = &self.guests()[i];
            let era = self.known_era(o.lineage_id().as_str()).unwrap_or(Era::Iron);
            if era < Era::Bronze {
                continue;
            }
            let id = self.culture().next_book_id + written.len() as u32;
            let turn = self.now() + u64::from(id);
            let (records, topic) = what_to_record::<Self>(o, self.guests(), &counts, turn);
            written.push(Book {
                id,
                title: pick_book_title(turn),
                author_org_id: o.id().to_string(),
                author_name: o.name().to_string(),
                written_tick: self.now(),
                lineage_id: o.lineage_id().to_string(),
                topic: topic.unwrap_or_else(|| pick_topic(era, turn)),
                copies: if era >= Era::Renaissance { PRINTED } else { 1 },
                records,
                shelf: shelf_for(
                    self.venues(),
                    o.lineage_id(),
                    (o.home_x() as i32, o.home_y() as i32),
                ),
            });
        }
        self.culture_mut().next_book_id += written.len() as u32;
        for b in &written {
            self.event(
                self.now(),
                "book_written",
                Who::Named(&b.author_name),
                &format!("wrote '{}'", b.title),
            );
        }
        self.culture_mut().books.extend(written);
        let (state, sites) = self.shelves();
        drop_spare_books(&mut state.books, sites, MOST_BOOKS);
    }

    /// People who live by letters learn them at their work. Without this a scribe
    /// read no better than a farmer, and almost nobody could write a book.
    fn practise_letters(&mut self) {
        for o in self.guests_mut().iter_mut().filter(|o| o.alive()) {
            if o.literacy() < PRACTISED
                && o.knows_writing()
                && matches!(o.specialty(), Some("scribe" | "scholar" | "teacher"))
            {
                o.set_literacy((o.literacy() + PRACTICE).min(PRACTISED));
            }
        }
    }

    fn tick_library(&mut self) {
        if self.culture().books.is_empty() {
            return;
        }
        self.lose_books_with_their_buildings();
        self.shelve_books();
        self.read_books();
    }

    fn lose_books_with_their_buildings(&mut self) {
        let standing: FxHashMap<u32, bool> = self.venues().iter().map(|b| (b.id(), !b.is_ruined())).collect();
        let mut lost: BTreeMap<String, u32> = BTreeMap::new();
        self.culture_mut().books.retain(|book| {
            let safe = book.shelf.is_none_or(|id| standing.get(&id) == Some(&true));
            if !safe {
                *lost.entry(book.lineage_id.clone()).or_default() += 1;
            }
            safe
        });
        for (lineage, n) in lost {
            self.culture_mut().library_tally.destroyed += u64::from(n);
            let name = self.tribe_name(&lineage);
            let detail = if n == 1 {
                format!("a book of the {name} was lost with the building that held it")
            } else {
                format!("{n} books of the {name} were lost with the buildings that held them")
            };
            self.event(self.now(), "culture", Who::Named(&name), &detail);
        }
    }

    /// Books kept at home move to a library or school once the tribe has one near,
    /// and a book that had nowhere to go is taken in once its people have a house.
    fn shelve_books(&mut self) {
        let mut places: FxHashMap<u32, (Sym, (i32, i32))> = FxHashMap::default();
        let mut learned: BTreeSet<Sym> = BTreeSet::new();
        for b in self.venues().iter().filter(|b| b.is_operational()) {
            let Some(owner) = b.owner_lineage() else { continue };
            if holds_books(b.kind()) {
                learned.insert(owner);
            } else if b.is_home() {
                places.insert(b.id(), (owner, (b.x(), b.y())));
            }
        }
        let mut camps: FxHashMap<Sym, (i32, i32)> = FxHashMap::default();
        for o in self.guests().iter().filter(|o| o.alive()) {
            camps
                .entry(o.lineage_id())
                .or_insert((o.home_x() as i32, o.home_y() as i32));
        }
        let mut found: FxHashMap<(Sym, (i32, i32)), Option<u32>> = FxHashMap::default();
        let (state, sites) = self.shelves();
        for book in &mut state.books {
            let from = match book.shelf {
                Some(at) => places
                    .get(&at)
                    .filter(|(owner, _)| learned.contains(owner))
                    .copied(),
                None => Sym::existing(&book.lineage_id).and_then(|t| Some((t, *camps.get(&t)?))),
            };
            let Some((owner, home)) = from else { continue };
            let to = *found
                .entry((owner, home))
                .or_insert_with(|| shelf_for(sites, owner, home));
            book.shelf = to.or(book.shelf);
        }
    }

    fn read_books(&mut self) {
        let mut shelves: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, book) in self.culture().books.iter().enumerate() {
            if let Some(id) = book.shelf.filter(|_| !book.records.is_empty()) {
                shelves.entry(id).or_default().push(i);
            }
        }
        if shelves.is_empty() {
            return;
        }
        let mut known: FxHashMap<Sym, Self::Knowledge> = FxHashMap::default();
        let mut readers: BTreeMap<Sym, Vec<usize>> = BTreeMap::new();
        for (i, o) in self.guests().iter().enumerate().filter(|(_, o)| o.alive()) {
            Self::collect_knowledge(known.entry(o.lineage_id()).or_default(), o);
            if o.literacy() >= READER && o.can_teach() {
                readers.entry(o.lineage_id()).or_default().push(i);
            }
        }
        let rooms: Vec<(Sym, usize, Vec<usize>)> = shelves
            .into_iter()
            .filter_map(|(id, books)| {
                let at = self.venues().iter().position(|b| b.id() == id)?;
                Some((self.venues()[at].owner_lineage()?, at, books))
            })
            .collect();
        let mut heard: FxHashMap<(Sym, Sym), f32> = FxHashMap::default();
        for (owner, at, books) in rooms {
            let here: Vec<usize> = readers
                .get(&owner)
                .into_iter()
                .flatten()
                .copied()
                .filter(|&i| {
                    let o = &self.guests()[i];
                    distance(&self.venues()[at], o.x() as i32, o.y() as i32) <= SHELF_REACH
                })
                .collect();
            for reader in here {
                for &book in &books {
                    let writer: Sym = self.culture().books[book].lineage_id.as_str().into();
                    // A captured book is slow going for someone who cannot speak its language.
                    let clear = *heard
                        .entry((owner, writer))
                        .or_insert_with(|| tongues::understanding(self, &owner, &writer));
                    let chance = READ_CHANCE
                        * self.guests()[reader].literacy()
                        * findable(self.culture().books[book].copies)
                        * (0.3 + 0.7 * clear);
                    if self.draws().random::<f32>() >= chance {
                        continue;
                    }
                    let tribe = known.entry(owner).or_default();
                    let lost = self.culture().books[book]
                        .records
                        .iter()
                        .find(|r| !tribe.knows(r) && tribe.ready(r))
                        .cloned();
                    if let Some(name) = lost {
                        tribe.learn(&name);
                        self.bring_back(reader, book, &name);
                    }
                    self.take_down(reader, book);
                }
            }
        }
    }

    /// Reading keeps what the reader already knows fresh.
    fn take_down(&mut self, reader: usize, book: usize) {
        self.culture_mut().library_tally.read += 1;
        let (state, people) = self.readers();
        for name in &state.books[book].records {
            if people[reader].knows(name) {
                people[reader].review(name);
            }
        }
    }

    fn bring_back(&mut self, reader: usize, book: usize, name: &str) {
        self.culture_mut().library_tally.recovered += 1;
        self.culture_mut().library_tally.recovered_farming += u64::from(name == "agriculture");
        let tick = self.now();
        let what = name.replace('_', " ");
        let title = self.culture().books[book].title.clone();
        let o = &mut self.guests_mut()[reader];
        o.discover(name);
        o.log_life(
            tick,
            "discovery",
            format!("learned {what} from the book '{title}'"),
        );
        let who = o.name().to_string();
        self.event(
            tick,
            "culture",
            Who::Named(&who),
            &format!("read '{title}' and brought back {what}, which none of their people still knew"),
        );
    }

    fn known_to_tribe(&self, lineage: Sym) -> Self::Knowledge {
        let mut known = Self::Knowledge::default();
        for o in self
            .guests()
            .iter()
            .filter(|o| o.alive() && o.lineage_id() == lineage)
        {
            Self::collect_knowledge(&mut known, o);
        }
        known
    }

    /// The book within a few steps that can teach this reader most, of those that `fit`.
    fn book_at_hand(&self, reader: usize, fit: impl Fn(&Book) -> bool) -> Option<usize> {
        let o = &self.guests()[reader];
        let known = self.known_to_tribe(o.lineage_id());
        let near: BTreeSet<u32> = self
            .venues()
            .iter()
            .filter(|b| {
                b.owner_lineage() == Some(o.lineage_id())
                    && b.is_operational()
                    && distance(*b, o.x() as i32, o.y() as i32) <= 4
            })
            .map(|b| b.id())
            .collect();
        self.culture()
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| b.shelf.is_some_and(|id| near.contains(&id)) && fit(b))
            .max_by_key(|(i, b)| {
                let new = b.records.iter().filter(|r| !o.knows(r));
                let (mut learnable, mut unknown) = (0, 0);
                for record in new {
                    unknown += 1;
                    learnable += usize::from(known.ready(record));
                }
                (learnable, unknown, std::cmp::Reverse(*i))
            })
            .map(|(i, _)| i)
    }

    /// Sit down with a book on purpose. Returns what it taught, if anything.
    fn study_book(&mut self, reader: usize, book: usize) -> Option<String> {
        let known = self.known_to_tribe(self.guests()[reader].lineage_id());
        let new = self.culture().books[book]
            .records
            .iter()
            .find(|r| !self.guests()[reader].knows(r) && known.ready(r))
            .cloned();
        if let Some(name) = &new {
            if known.knows(name) {
                self.guests_mut()[reader].discover(name);
            } else {
                self.bring_back(reader, book, name);
            }
        }
        self.take_down(reader, book);
        new
    }

    /// Whether another copy by hand is worth the trouble.
    fn wants_copying(book: &Book) -> bool {
        book.copies < HAND_COPIES
    }

    fn copy_book(&mut self, book: usize) {
        self.culture_mut().books[book].copies += 1;
    }

    /// Burn one copy. The book is gone with its last.
    fn burn_book(&mut self, book: usize) {
        self.culture_mut().library_tally.destroyed += 1;
        self.culture_mut().books[book].copies = self.culture().books[book].copies.saturating_sub(1);
        if self.culture().books[book].copies == 0 {
            self.culture_mut().books.remove(book);
        }
    }

    /// The winner of a war takes home half the books within reach of the front.
    fn carry_off_books(&mut self, loser: &str, winner: &str, front: [i32; 2]) {
        let Some(home) = self
            .guests()
            .iter()
            .filter(|o| o.alive() && o.lineage_id() == winner)
            .map(|o| (o.home_x() as i32, o.home_y() as i32))
            .find_map(|home| shelf_for(self.venues(), winner.into(), home))
        else {
            return;
        };
        let taken_from: BTreeSet<u32> = self
            .venues()
            .iter()
            .filter(|b| {
                b.owner_lineage().is_some_and(|o| o == loser)
                    && distance(*b, front[0], front[1]) <= SPOILS_REACH
            })
            .map(|b| b.id())
            .collect();
        let spoils: Vec<usize> = self
            .culture()
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| b.shelf.is_some_and(|id| taken_from.contains(&id)))
            .map(|(i, _)| i)
            .step_by(2)
            .take(SPOILS)
            .collect();
        if spoils.is_empty() {
            return;
        }
        for &i in &spoils {
            self.culture_mut().books[i].shelf = Some(home);
        }
        self.culture_mut().library_tally.carried_off += spoils.len() as u64;
        let (w, l) = (self.tribe_name(winner), self.tribe_name(loser));
        let detail = match spoils.len() {
            1 => format!("the {w} carried off a book of the {l}"),
            n => format!("the {w} carried off {n} books of the {l}"),
        };
        self.event(self.now(), "culture", Who::Named(&w), &detail);
    }
}
impl<T: World> Library for T {}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
