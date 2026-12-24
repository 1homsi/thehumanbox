//! Books hold what a tribe knows. A book records one or two discoveries its
//! author has, and its copies stand in one building: the tribe's library,
//! school or scribe, or else the author's home. When nobody in the tribe
//! still knows something, a reader who finds it on the shelf brings it back.
//! A building that falls takes its books with it, and a conqueror carries
//! some of the loser's away.

use std::collections::{BTreeMap, BTreeSet};

use rand::RngExt;

use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::math::DetMath;
use crate::organism::organism::{discovery_id, Hot, KnownBits, Organism};
use crate::organism::skills::Skill;
use crate::sim::culture::language_tech::{pick_book_title, Book, BookTopic};
use crate::sim::culture::tongues;
use crate::sim::knowledge::tech_progress::{discovery_skill, prerequisites_known};
use crate::sim::nature::world_events::push_event;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::settlements::vacancy::is_home;
use crate::sim::simulation::civ_tick::pick_topic;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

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

fn distance(b: &Building, x: i32, y: i32) -> i32 {
    let (nx, ny) = b.closest_footprint_tile(x, y);
    (nx - x).abs().max((ny - y).abs())
}

fn owners(buildings: &[Building]) -> FxHashMap<u32, Sym> {
    buildings
        .iter()
        .filter_map(|b| Some((b.id, b.owner_lineage?)))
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
fn shelf_for(buildings: &[Building], lineage: Sym, home: (i32, i32)) -> Option<u32> {
    let nearest = |fits: &dyn Fn(&Building) -> bool, reach: i32| {
        buildings
            .iter()
            .filter(|b| b.owner_lineage == Some(lineage) && b.is_operational() && fits(b))
            .map(|b| (distance(b, home.0, home.1), b.id))
            .filter(|&(d, _)| d <= reach)
            .min()
            .map(|(_, id)| id)
    };
    nearest(&|b| holds_books(b.kind), LIBRARY_REACH)
        .or_else(|| nearest(&|b| is_home(b.kind), LIBRARY_REACH))
        .or_else(|| nearest(&|b| holds_books(b.kind) || is_home(b.kind), i32::MAX))
}

fn topic_of(name: &str) -> BookTopic {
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
        match discovery_skill(name) {
            Some(Skill::Healing) => BookTopic::Medicine,
            Some(Skill::Building | Skill::Crafting | Skill::Quarrying) => BookTopic::Engineering,
            _ => BookTopic::Science,
        }
    }
}

/// How many of the books each tribe holds record each discovery. A captured book
/// counts for those who took it.
fn recorded<'a>(books: &'a [Book], buildings: &[Building]) -> FxHashMap<(Sym, &'a str), u32> {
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
fn what_to_record(
    author: &Organism,
    organisms: &[Organism],
    counts: &FxHashMap<(Sym, &str), u32>,
    turn: u64,
) -> (Vec<String>, Option<BookTopic>) {
    let mut known: BTreeMap<&str, u32> = author.discoveries.iter().map(|d| (d.as_str(), 0)).collect();
    let tribe: Vec<&Organism> = organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == author.lineage_id)
        .collect();
    for o in &tribe {
        if (o.x - author.x).abs().max((o.y - author.y).abs()) <= EARSHOT {
            known.extend(o.discoveries.iter().map(|d| (d.as_str(), 0)));
        }
    }
    for o in &tribe {
        for d in o.discoveries.iter() {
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
            let written = counts.get(&(author.lineage_id, known[i].0)).copied().unwrap_or(0);
            (written, known[i].1, (i + first) % known.len(), i)
        })
        .collect();
    ranked.sort_unstable();
    let records: Vec<String> = ranked
        .into_iter()
        .take(RECORDS)
        .map(|(_, _, _, i)| known[i].0.to_string())
        .collect();
    let topic = topic_of(&records[0]);
    (records, Some(topic))
}

/// Makes room for one more book. The first to go is one whose every record
/// stands in another book the same tribe holds, so knowledge is the last thing lost.
fn drop_spare_books(books: &mut Vec<Book>, buildings: &[Building], keep: usize) {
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

impl Simulation {
    /// Book figures since the world was loaded, for measurement.
    pub fn knowledge_figures(&self) -> Vec<(&'static str, u64)> {
        let l = &self.culture.library_tally;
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
                self.culture.books.iter().filter(|b| b.shelf.is_some()).count() as u64,
            ),
        ]
    }

    /// Each author writes down some of what they know, if their people have reached writing.
    pub(crate) fn write_books(&mut self, authors: &[usize]) {
        let counts = recorded(&self.culture.books, &self.settlements.buildings);
        let mut written: Vec<Book> = Vec::new();
        for &i in authors {
            let o = &self.organisms[i];
            let era = self
                .tribes
                .lineage_eras
                .get(o.lineage_id.as_str())
                .copied()
                .unwrap_or(Era::Iron);
            if era < Era::Bronze {
                continue;
            }
            let id = self.culture.next_book_id + written.len() as u32;
            let turn = self.tick_count + u64::from(id);
            let (records, topic) = what_to_record(o, &self.organisms, &counts, turn);
            written.push(Book {
                id,
                title: pick_book_title(turn),
                author_org_id: o.id.to_string(),
                author_name: o.name.clone(),
                written_tick: self.tick_count,
                lineage_id: o.lineage_id.to_string(),
                topic: topic.unwrap_or_else(|| pick_topic(era, turn)),
                copies: if era >= Era::Renaissance { PRINTED } else { 1 },
                records,
                shelf: shelf_for(
                    &self.settlements.buildings,
                    o.lineage_id,
                    (o.home_x as i32, o.home_y as i32),
                ),
            });
        }
        self.culture.next_book_id += written.len() as u32;
        for b in &written {
            push_event(
                &mut self.events,
                self.tick_count,
                "book_written",
                &b.author_name,
                &format!("wrote '{}'", b.title),
            );
        }
        self.culture.books.extend(written);
        drop_spare_books(&mut self.culture.books, &self.settlements.buildings, MOST_BOOKS);
    }

    /// People who live by letters learn them at their work. Without this a scribe
    /// read no better than a farmer, and almost nobody could write a book.
    pub(crate) fn practise_letters(&mut self) {
        for o in self.organisms.iter_mut().filter(|o| o.alive) {
            if o.literacy < PRACTISED
                && o.discoveries.has(Hot::Writing)
                && matches!(o.specialty.as_deref(), Some("scribe" | "scholar" | "teacher"))
            {
                o.literacy = (o.literacy + PRACTICE).min(PRACTISED);
            }
        }
    }

    pub(crate) fn tick_library(&mut self) {
        if self.culture.books.is_empty() {
            return;
        }
        self.lose_books_with_their_buildings();
        self.shelve_books();
        self.read_books();
    }

    fn lose_books_with_their_buildings(&mut self) {
        let standing: FxHashMap<u32, bool> = self
            .settlements
            .buildings
            .iter()
            .map(|b| (b.id, !b.is_ruined()))
            .collect();
        let mut lost: BTreeMap<String, u32> = BTreeMap::new();
        self.culture.books.retain(|book| {
            let safe = book.shelf.is_none_or(|id| standing.get(&id) == Some(&true));
            if !safe {
                *lost.entry(book.lineage_id.clone()).or_default() += 1;
            }
            safe
        });
        for (lineage, n) in lost {
            self.culture.library_tally.destroyed += u64::from(n);
            let name = self.tribe_name(&lineage);
            let detail = if n == 1 {
                format!("a book of the {name} was lost with the building that held it")
            } else {
                format!("{n} books of the {name} were lost with the buildings that held them")
            };
            push_event(&mut self.events, self.tick_count, "culture", &name, &detail);
        }
    }

    /// Books kept at home move to a library or school once the tribe has one near,
    /// and a book that had nowhere to go is taken in once its people have a house.
    fn shelve_books(&mut self) {
        let mut places: FxHashMap<u32, (Sym, (i32, i32))> = FxHashMap::default();
        let mut learned: BTreeSet<Sym> = BTreeSet::new();
        for b in self.settlements.buildings.iter().filter(|b| b.is_operational()) {
            let Some(owner) = b.owner_lineage else { continue };
            if holds_books(b.kind) {
                learned.insert(owner);
            } else if is_home(b.kind) {
                places.insert(b.id, (owner, (b.x, b.y)));
            }
        }
        let mut camps: FxHashMap<Sym, (i32, i32)> = FxHashMap::default();
        for o in self.organisms.iter().filter(|o| o.alive) {
            camps
                .entry(o.lineage_id)
                .or_insert((o.home_x as i32, o.home_y as i32));
        }
        let mut found: FxHashMap<(Sym, (i32, i32)), Option<u32>> = FxHashMap::default();
        for book in &mut self.culture.books {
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
                .or_insert_with(|| shelf_for(&self.settlements.buildings, owner, home));
            book.shelf = to.or(book.shelf);
        }
    }

    fn read_books(&mut self) {
        let mut shelves: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, book) in self.culture.books.iter().enumerate() {
            if let Some(id) = book.shelf.filter(|_| !book.records.is_empty()) {
                shelves.entry(id).or_default().push(i);
            }
        }
        if shelves.is_empty() {
            return;
        }
        let mut known: FxHashMap<Sym, KnownBits> = FxHashMap::default();
        let mut readers: BTreeMap<Sym, Vec<usize>> = BTreeMap::new();
        for (i, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            known.entry(o.lineage_id).or_default().add(&o.discoveries);
            if o.literacy >= READER && o.age_stage().can_teach() {
                readers.entry(o.lineage_id).or_default().push(i);
            }
        }
        let rooms: Vec<(Sym, usize, Vec<usize>)> = shelves
            .into_iter()
            .filter_map(|(id, books)| {
                let at = self.settlements.buildings.iter().position(|b| b.id == id)?;
                Some((self.settlements.buildings[at].owner_lineage?, at, books))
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
                    let o = &self.organisms[i];
                    distance(&self.settlements.buildings[at], o.x as i32, o.y as i32) <= SHELF_REACH
                })
                .collect();
            for reader in here {
                for &book in &books {
                    let writer: Sym = self.culture.books[book].lineage_id.as_str().into();
                    // A captured book is slow going for someone who cannot speak its language.
                    let clear = *heard
                        .entry((owner, writer))
                        .or_insert_with(|| tongues::understanding(self, &owner, &writer));
                    let chance = READ_CHANCE
                        * self.organisms[reader].literacy
                        * findable(self.culture.books[book].copies)
                        * (0.3 + 0.7 * clear);
                    if self.rng.random::<f32>() >= chance {
                        continue;
                    }
                    let tribe = known.entry(owner).or_default();
                    let lost = self.culture.books[book]
                        .records
                        .iter()
                        .find(|r| !tribe.knows(r) && prerequisites_known(r, tribe))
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
        self.culture.library_tally.read += 1;
        for name in &self.culture.books[book].records {
            if self.organisms[reader].discoveries.contains(name) {
                self.organisms[reader].discoveries.touch(discovery_id(name));
            }
        }
    }

    fn bring_back(&mut self, reader: usize, book: usize, name: &str) {
        self.culture.library_tally.recovered += 1;
        self.culture.library_tally.recovered_farming += u64::from(name == "agriculture");
        let tick = self.tick_count;
        let what = name.replace('_', " ");
        let title = self.culture.books[book].title.clone();
        let o = &mut self.organisms[reader];
        o.discover(name);
        o.log_life(
            tick,
            "discovery",
            format!("learned {what} from the book '{title}'"),
        );
        let who = o.name.clone();
        push_event(
            &mut self.events,
            tick,
            "culture",
            &who,
            &format!("read '{title}' and brought back {what}, which none of their people still knew"),
        );
    }

    fn known_to_tribe(&self, lineage: Sym) -> KnownBits {
        let mut known = KnownBits::default();
        for o in self
            .organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id == lineage)
        {
            known.add(&o.discoveries);
        }
        known
    }

    /// The book within a few steps that can teach this reader most, of those that `fit`.
    pub(crate) fn book_at_hand(&self, reader: usize, fit: impl Fn(&Book) -> bool) -> Option<usize> {
        let o = &self.organisms[reader];
        let known = self.known_to_tribe(o.lineage_id);
        let near: BTreeSet<u32> = self
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                b.owner_lineage == Some(o.lineage_id)
                    && b.is_operational()
                    && distance(b, o.x as i32, o.y as i32) <= 4
            })
            .map(|b| b.id)
            .collect();
        self.culture
            .books
            .iter()
            .enumerate()
            .filter(|(_, b)| b.shelf.is_some_and(|id| near.contains(&id)) && fit(b))
            .max_by_key(|(i, b)| {
                let new = b.records.iter().filter(|r| !o.discoveries.contains(*r));
                let (mut learnable, mut unknown) = (0, 0);
                for record in new {
                    unknown += 1;
                    learnable += usize::from(prerequisites_known(record, &known));
                }
                (learnable, unknown, std::cmp::Reverse(*i))
            })
            .map(|(i, _)| i)
    }

    /// Sit down with a book on purpose. Returns what it taught, if anything.
    pub(crate) fn study_book(&mut self, reader: usize, book: usize) -> Option<String> {
        let known = self.known_to_tribe(self.organisms[reader].lineage_id);
        let new = self.culture.books[book]
            .records
            .iter()
            .find(|r| !self.organisms[reader].discoveries.contains(*r) && prerequisites_known(r, &known))
            .cloned();
        if let Some(name) = &new {
            if known.knows(name) {
                self.organisms[reader].discover(name);
            } else {
                self.bring_back(reader, book, name);
            }
        }
        self.take_down(reader, book);
        new
    }

    /// Whether another copy by hand is worth the trouble.
    pub(crate) fn wants_copying(book: &Book) -> bool {
        book.copies < HAND_COPIES
    }

    pub(crate) fn copy_book(&mut self, book: usize) {
        self.culture.books[book].copies += 1;
    }

    /// Burn one copy. The book is gone with its last.
    pub(crate) fn burn_book(&mut self, book: usize) {
        self.culture.library_tally.destroyed += 1;
        self.culture.books[book].copies = self.culture.books[book].copies.saturating_sub(1);
        if self.culture.books[book].copies == 0 {
            self.culture.books.remove(book);
        }
    }

    /// The winner of a war takes home half the books within reach of the front.
    pub(crate) fn carry_off_books(&mut self, loser: &str, winner: &str, front: [i32; 2]) {
        let Some(home) = self
            .organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id == winner)
            .map(|o| (o.home_x as i32, o.home_y as i32))
            .find_map(|home| shelf_for(&self.settlements.buildings, winner.into(), home))
        else {
            return;
        };
        let taken_from: BTreeSet<u32> = self
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                b.owner_lineage.is_some_and(|o| o == loser) && distance(b, front[0], front[1]) <= SPOILS_REACH
            })
            .map(|b| b.id)
            .collect();
        let spoils: Vec<usize> = self
            .culture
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
            self.culture.books[i].shelf = Some(home);
        }
        self.culture.library_tally.carried_off += spoils.len() as u64;
        let (w, l) = (self.tribe_name(winner), self.tribe_name(loser));
        let detail = match spoils.len() {
            1 => format!("the {w} carried off a book of the {l}"),
            n => format!("the {w} carried off {n} books of the {l}"),
        };
        push_event(&mut self.events, self.tick_count, "culture", &w, &detail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two literate adults of one tribe beside their library.
    fn town() -> Simulation {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(2);
        for o in &mut sim.organisms {
            o.alive = true;
            o.lineage_id = "clan".into();
            o.age = 5_000;
            o.max_age = 12_000;
            o.literacy = 1.0;
            (o.x, o.y) = (100.0, 100.0);
            (o.home_x, o.home_y) = (100.0, 100.0);
            o.discoveries.clear();
        }
        sim.tribes.lineage_eras.insert("clan".into(), Era::Classical);
        sim.settlements.buildings.clear();
        put(&mut sim, 1, BuildingKind::Library, 102, "clan");
        sim
    }

    fn put(sim: &mut Simulation, id: u32, kind: BuildingKind, x: i32, owner: &str) {
        let mut b = Building::new(id, kind, x, 100, Some(owner.to_string()), 1);
        b.condition = 1.0;
        sim.settlements.buildings.push(b);
    }

    fn passes(sim: &mut Simulation, n: usize) {
        for _ in 0..n {
            sim.tick_library();
        }
    }

    #[test]
    fn a_book_brings_back_what_its_dead_author_alone_knew() {
        for written in [true, false] {
            let mut sim = town();
            sim.organisms[0].discover("herding");
            if written {
                sim.write_books(&[0]);
                assert_eq!(sim.culture.books[0].records, ["herding"]);
                assert_eq!(sim.culture.books[0].shelf, Some(1));
            }
            sim.organisms[0].alive = false;
            passes(&mut sim, 60);
            assert_eq!(sim.organisms[1].discoveries.contains("herding"), written);
        }
    }

    #[test]
    fn a_book_brings_back_what_only_strangers_still_know() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        let stranger = &mut sim.organisms[0];
        stranger.lineage_id = "hill".into();
        assert!(stranger.alive && stranger.discoveries.contains("herding"));
        passes(&mut sim, 60);
        let told: Vec<&str> = sim
            .events
            .iter()
            .filter(|e| e.detail.contains("brought back"))
            .map(|e| e.detail.as_str())
            .collect();
        let title = &sim.culture.books[0].title;
        assert_eq!(
            told,
            [format!(
                "read '{title}' and brought back herding, which none of their people still knew"
            )]
        );
    }

    #[test]
    fn someone_who_cannot_read_or_is_far_away_learns_nothing() {
        for (literacy, x) in [(0.1, 100.0), (1.0, 160.0)] {
            let mut sim = town();
            sim.organisms[0].discover("herding");
            sim.write_books(&[0]);
            sim.organisms[0].alive = false;
            sim.organisms[1].literacy = literacy;
            sim.organisms[1].x = x;
            passes(&mut sim, 60);
            assert!(!sim.organisms[1].discoveries.contains("herding"));
        }
    }

    #[test]
    fn a_book_does_not_spread_what_the_living_still_know() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        passes(&mut sim, 60);
        assert!(!sim.organisms[1].discoveries.contains("herding"));
        assert!(sim.culture.library_tally.read > 0);
    }

    #[test]
    fn a_scribe_learns_to_write_at_work_and_a_farmer_does_not() {
        for (trade, writes) in [("scribe", true), ("farmer", false)] {
            let mut sim = town();
            let o = &mut sim.organisms[0];
            o.specialty = Some(trade.into());
            o.literacy = 0.18;
            o.discover("writing");
            for _ in 0..8 {
                sim.practise_letters();
            }
            assert_eq!(sim.organisms[0].literacy >= 0.4, writes);
        }
    }

    #[test]
    fn an_author_saves_what_few_still_know_even_from_someone_beside_them() {
        let mut sim = town();
        for d in ["pottery", "smelting", "weaving"] {
            sim.organisms[0].discover(d);
            sim.organisms[1].discover(d);
        }
        sim.organisms[0].discover("carpentry");
        sim.organisms[1].discover("herding");
        sim.write_books(&[0]);
        let mut saved = sim.culture.books[0].records.clone();
        saved.sort();
        assert_eq!(saved, ["carpentry", "herding"]);
    }

    #[test]
    fn a_ruined_library_takes_its_books_with_it() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        sim.settlements.buildings[0].ruined_at_tick = Some(1);
        passes(&mut sim, 1);
        assert!(sim.culture.books.is_empty());
    }

    #[test]
    fn a_book_written_far_from_home_or_before_any_house_still_finds_a_shelf() {
        let mut sim = town();
        sim.settlements.buildings.clear();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        assert_eq!(sim.culture.books[0].shelf, None);
        put(&mut sim, 4, BuildingKind::Hut, 200, "clan");
        passes(&mut sim, 1);
        assert_eq!(sim.culture.books[0].shelf, Some(4));
        sim.write_books(&[0]);
        assert_eq!(sim.culture.books[1].shelf, Some(4));
    }

    #[test]
    fn books_kept_at_home_move_to_a_new_library() {
        let mut sim = town();
        sim.settlements.buildings.clear();
        put(&mut sim, 2, BuildingKind::Hut, 100, "clan");
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        assert_eq!(sim.culture.books[0].shelf, Some(2));
        put(&mut sim, 3, BuildingKind::Library, 110, "clan");
        passes(&mut sim, 1);
        assert_eq!(sim.culture.books[0].shelf, Some(3));
    }

    #[test]
    fn a_conqueror_carries_off_half_the_books() {
        let mut sim = town();
        sim.organisms[1].lineage_id = "victors".into();
        put(&mut sim, 5, BuildingKind::Library, 110, "victors");
        sim.organisms[0].discover("herding");
        sim.write_books(&[0, 0, 0, 0]);
        sim.carry_off_books("clan", "victors", [100, 100]);
        assert_eq!(sim.culture.books.iter().filter(|b| b.shelf == Some(5)).count(), 2);
        assert_eq!(sim.culture.books.iter().filter(|b| b.shelf == Some(1)).count(), 2);
    }

    #[test]
    fn copies_are_made_and_burned_and_the_last_takes_the_book() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        sim.copy_book(0);
        assert_eq!(sim.culture.books[0].copies, 2);
        sim.burn_book(0);
        assert_eq!(sim.culture.books[0].copies, 1);
        sim.burn_book(0);
        assert!(sim.culture.books.is_empty());
    }

    #[test]
    fn a_reader_picks_the_book_they_can_learn_from() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0, 0, 0]);
        sim.organisms[0].discover("writing");
        // Geometry needs mathematics, which no one here knows.
        sim.culture.books[0].records = vec!["geometry".into(), "geometry".into()];
        sim.culture.books[1].records = vec!["mathematics".into()];
        sim.culture.books[2].records = vec!["herding".into()];
        let any = |_: &Book| true;
        assert_eq!(sim.book_at_hand(0, any), Some(1));
        assert_eq!(sim.study_book(0, 1).as_deref(), Some("mathematics"));
        assert_eq!(sim.book_at_hand(0, any), Some(0), "geometry makes sense now");
        sim.culture.books.drain(..2);
        assert_eq!(
            sim.book_at_hand(0, any),
            Some(0),
            "nothing new is still a book to read"
        );
    }

    #[test]
    fn what_a_book_records_does_not_depend_on_the_size_of_the_turn() {
        let mut sim = town();
        sim.organisms.truncate(1);
        let known = [
            "herding", "pottery", "smelting", "weaving", "writing", "medicine", "barter",
        ];
        for d in known {
            sim.organisms[0].discover(d);
        }
        let pick = |turn: u64| what_to_record(&sim.organisms[0], &sim.organisms, &recorded(&[], &[]), turn).0;
        assert_ne!(pick(0), pick(1));
        for turn in [1 << 32, u64::MAX - 1, u64::MAX] {
            assert_eq!(pick(turn), pick(turn % known.len() as u64), "turn {turn}");
        }
    }

    #[test]
    fn a_book_can_be_followed_by_any_route_to_what_it_records() {
        let mut known = KnownBits::default();
        assert!(!prerequisites_known("philosophy", &known));
        known.learn("writing");
        assert!(prerequisites_known("philosophy", &known), "without mathematics");
        assert!(!prerequisites_known("geometry", &known));
        assert!(prerequisites_known("something no tree lists", &known));
    }

    #[test]
    fn an_author_writes_what_the_shelves_say_least_about() {
        let mut sim = town();
        for d in ["herding", "pottery", "smelting", "weaving"] {
            sim.organisms[0].discover(d);
        }
        sim.write_books(&[0]);
        sim.write_books(&[0]);
        let mut all: Vec<&String> = sim.culture.books.iter().flat_map(|b| &b.records).collect();
        all.sort();
        assert_eq!(all, ["herding", "pottery", "smelting", "weaving"]);
    }

    #[test]
    fn a_full_shelf_gives_up_a_duplicate_before_the_only_record() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        sim.organisms[0].discoveries.clear();
        sim.organisms[0].discover("weaving");
        sim.write_books(&[0]);
        sim.write_books(&[0]);
        drop_spare_books(&mut sim.culture.books, &sim.settlements.buildings, 2);
        assert_eq!(sim.culture.books[0].records, ["herding"]);
        assert_eq!(sim.culture.books[1].records, ["weaving"]);
    }

    #[test]
    fn a_captured_book_counts_for_those_who_took_it() {
        let mut sim = town();
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        let home = sim.culture.books[0].shelf.unwrap();
        let author = sim.organisms[0].lineage_id;
        let count = |sim: &Simulation, who: Sym| {
            recorded(&sim.culture.books, &sim.settlements.buildings)
                .get(&(who, "herding"))
                .copied()
        };
        assert_eq!(count(&sim, author), Some(1));
        for b in sim.settlements.buildings.iter_mut().filter(|b| b.id == home) {
            b.owner_lineage = Some("takers".into());
        }
        assert_eq!(count(&sim, author), None);
        assert_eq!(count(&sim, "takers".into()), Some(1));
    }
}
