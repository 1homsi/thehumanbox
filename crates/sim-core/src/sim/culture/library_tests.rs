use crate::organism::organism::KnownBits;
use crate::sim::knowledge::tech_progress::prerequisites_known;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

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
        o.knowledge.set_literacy(1.0);
        (o.x, o.y) = (100.0, 100.0);
        (o.home_x, o.home_y) = (100.0, 100.0);
        o.knowledge.discoveries_mut().clear();
    }
    sim.tribes.enter_era("clan".into(), Era::Classical);
    sim.settlements.buildings_mut().clear();
    put(&mut sim, 1, BuildingKind::Library, 102, "clan");
    sim
}

fn put(sim: &mut Simulation, id: u32, kind: BuildingKind, x: i32, owner: &str) {
    let mut b = Building::new(id, kind, x, 100, Some(owner.to_string()), 1);
    b.condition = 1.0;
    sim.settlements.buildings_mut().push(b);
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
        assert_eq!(
            sim.organisms[1].knowledge.discoveries().contains("herding"),
            written
        );
    }
}

#[test]
fn a_book_brings_back_what_only_strangers_still_know() {
    let mut sim = town();
    sim.organisms[0].discover("herding");
    sim.write_books(&[0]);
    let stranger = &mut sim.organisms[0];
    stranger.lineage_id = "hill".into();
    assert!(stranger.alive && stranger.knowledge.discoveries().contains("herding"));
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
        sim.organisms[1].knowledge.set_literacy(literacy);
        sim.organisms[1].x = x;
        passes(&mut sim, 60);
        assert!(!sim.organisms[1].knowledge.discoveries().contains("herding"));
    }
}

#[test]
fn a_book_does_not_spread_what_the_living_still_know() {
    let mut sim = town();
    sim.organisms[0].discover("herding");
    sim.write_books(&[0]);
    passes(&mut sim, 60);
    assert!(!sim.organisms[1].knowledge.discoveries().contains("herding"));
    assert!(sim.culture.library_tally.read > 0);
}

#[test]
fn a_scribe_learns_to_write_at_work_and_a_farmer_does_not() {
    for (trade, writes) in [("scribe", true), ("farmer", false)] {
        let mut sim = town();
        let o = &mut sim.organisms[0];
        o.belongings.set_specialty(Some(trade.into()));
        o.knowledge.set_literacy(0.18);
        o.discover("writing");
        for _ in 0..8 {
            sim.practise_letters();
        }
        assert_eq!(sim.organisms[0].knowledge.literacy() >= 0.4, writes);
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
    sim.settlements.buildings_mut()[0].ruined_at_tick = Some(1);
    passes(&mut sim, 1);
    assert!(sim.culture.books.is_empty());
}

#[test]
fn a_book_written_far_from_home_or_before_any_house_still_finds_a_shelf() {
    let mut sim = town();
    sim.settlements.buildings_mut().clear();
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
    sim.settlements.buildings_mut().clear();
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
    let pick = |turn: u64| {
        what_to_record::<Simulation>(
            &sim.organisms[0],
            &sim.organisms,
            &recorded(&[], &[] as &[Building]),
            turn,
        )
        .0
    };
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
    sim.organisms[0].knowledge.discoveries_mut().clear();
    sim.organisms[0].discover("weaving");
    sim.write_books(&[0]);
    sim.write_books(&[0]);
    drop_spare_books(&mut sim.culture.books, sim.settlements.buildings(), 2);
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
        recorded(&sim.culture.books, sim.settlements.buildings())
            .get(&(who, "herding"))
            .copied()
    };
    assert_eq!(count(&sim, author), Some(1));
    for b in sim
        .settlements
        .buildings_mut()
        .iter_mut()
        .filter(|b| b.id == home)
    {
        b.owner_lineage = Some("takers".into());
    }
    assert_eq!(count(&sim, author), None);
    assert_eq!(count(&sim, "takers".into()), Some(1));
}
