use crate::sim::simulation::Simulation;

use super::*;

fn entry(tick: u64) -> ChronicleEntry {
    ChronicleEntry {
        tick,
        kind: "era",
        other: None,
        word: Some("iron".into()),
        place: Some((3, 4)),
    }
}

#[test]
fn each_tribe_keeps_only_its_latest_entries() {
    let mut c = TribeChronicle::default();
    for tick in 0..(KEEP_PER_TRIBE as u64 + 5) {
        c.record("a", entry(tick));
    }
    let (_, kept) = c.tribes().next().expect("a has a history");
    assert_eq!(kept.len(), KEEP_PER_TRIBE);
    assert_eq!(kept.front().map(|e| e.tick), Some(5));
}

#[test]
fn the_quietest_tribe_gives_way_when_too_many_keep_histories() {
    let mut c = TribeChronicle::default();
    for i in 0..KEEP_TRIBES {
        c.record(&format!("t{i:03}"), entry(100 + i as u64));
    }
    c.record("late", entry(500));
    let names: Vec<&str> = c.tribes().map(|(lid, _)| lid).collect();
    assert_eq!(names.len(), KEEP_TRIBES);
    assert!(
        !names.contains(&"t000"),
        "the tribe whose last entry was oldest is dropped"
    );
    assert!(names.contains(&"late"));
}

#[test]
fn a_leader_who_falls_in_battle_is_written_into_the_history() {
    let mut sim = Simulation::new(42);
    sim.organisms[0].alive = true;
    let standing: Vec<bool> = sim.organisms.iter().map(|o| o.alive).collect();
    {
        let o = &mut sim.organisms[0];
        o.office.lead(true);
        o.lineage_id = "fallen".into();
        o.name = "Ana".into();
        o.x = 10.4;
        o.y = 20.6;
        o.alive = false;
    }
    sim.record_fallen_leaders(&standing);
    let (_, entries) = sim
        .tribes
        .tribe_chronicle
        .tribes()
        .find(|(lid, _)| *lid == "fallen")
        .expect("the fallen leader's tribe has a history");
    let entry = entries.back().expect("the leader's death is written");
    assert_eq!(entry.kind, "leader_died");
    assert_eq!(entry.word.as_deref(), Some("Ana"));
    assert_eq!(entry.place, Some((10, 21)));
}

#[test]
fn a_tribe_that_dies_out_records_how_and_where_its_last_member_fell() {
    let mut sim = Simulation::new(42);
    sim.organisms.truncate(1);
    sim.organisms[0].lineage_id = "gone".into();
    sim.organisms[0].alive = true;
    sim.rebuild_lineage_aggregates();
    assert!(
        sim.tribes.tribe_chronicle.tribes().next().is_none(),
        "a tribe still alive writes no extinction"
    );
    let tick = sim.tick_count;
    {
        let o = &mut sim.organisms[0];
        o.alive = false;
        o.death_cause = "old age".into();
        o.x = 10.4;
        o.y = 20.6;
        o.log_life(tick, "death", "died of old age".into());
    }
    sim.rebuild_lineage_aggregates();
    let (_, entries) = sim
        .tribes
        .tribe_chronicle
        .tribes()
        .find(|(lid, _)| *lid == "gone")
        .expect("the tribe that died out has a history");
    let entry = entries.back().expect("the extinction is written");
    assert_eq!(entry.kind, "extinct");
    assert_eq!(entry.word.as_deref(), Some("old_age"));
    assert_eq!(entry.place, Some((10, 21)));
    sim.rebuild_lineage_aggregates();
    let (_, entries) = sim
        .tribes
        .tribe_chronicle
        .tribes()
        .find(|(lid, _)| *lid == "gone")
        .expect("history kept");
    assert_eq!(entries.len(), 1, "a tribe that stays gone is written once");
}

#[test]
fn a_nameless_tribe_writes_nothing() {
    let mut sim = Simulation::new(42);
    sim.chronicle("", "famine", None, None, None);
    assert_eq!(sim.tribes.tribe_chronicle.tribes().count(), 0);
}
