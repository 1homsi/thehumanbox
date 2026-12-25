use crate::sim::settlements::village_stores;
use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::organism::Organism;
use crate::sim::settlements::buildings::{Building, BuildingKind};

fn world(people: usize) -> Simulation {
    let mut sim = Simulation::new(77);
    sim.organisms.clear();
    sim.culture.festivals.clear();
    sim.events.clear();
    sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
    sim.tribes.lineage_names.insert("clan".into(), "Ashfolk".into());
    // A granary of the harvest: a good one (12 measures) unless a test thins it.
    let mut granary = Building::new(900, BuildingKind::Granary, 101, 101, Some("clan".into()), 0);
    granary.condition = 1.0;
    granary.stock = 12;
    sim.settlements.buildings.push(granary);
    for i in 0..people {
        let mut o = Organism::new(
            format!("p{i}"),
            format!("p{i}"),
            98.0 + (i % 5) as f32,
            100.0,
            0,
            String::new(),
            "clan",
            20_000,
            Default::default(),
        );
        o.alive = true;
        o.age = 9_000;
        o.loneliness = 0.8;
        sim.organisms.push(o);
    }
    sim
}

#[test]
fn a_settled_tribe_holds_a_festival_when_the_season_turns_and_is_cheered_by_it() {
    let mut sim = world(10);
    // The start of autumn: the harvest.
    sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    sim.tick_festivals();
    assert_eq!(sim.culture.festivals.len(), 1);
    assert_eq!(sim.culture.festivals[0].name, "Harvest Feast");
    assert!(
        sim.events
            .iter()
            .any(|e| e.detail
                == "hold their Harvest Feast after a good harvest of 12 measures in the granaries")
    );
    assert!(sim
        .organisms
        .iter()
        .all(|o| o.joy_ticks > 0 && o.loneliness < 0.8));
    // Not a second one in the same window.
    sim.tick_count += FESTIVAL_STEP;
    sim.tick_festivals();
    assert_eq!(sim.culture.festivals.len(), 1);
}

#[test]
fn guests_bring_food_before_the_village_opens_its_reserve() {
    let mut s = world(10);
    s.organisms[0].inv_food = 3;
    s.organisms[1].energy = 0.35;
    s.organisms[2].energy = 0.1;
    s.organisms[3].energy = 0.1;
    s.organisms[3].x = 130.;
    s.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    s.tick_festivals();
    assert_eq!(s.organisms[0].inv_food, 3);
    s.tick_count += FESTIVAL_STEP;
    s.tick_festivals();
    assert_eq!(s.organisms[0].inv_food, 2);
    assert_eq!(s.organisms[2].org_trust["p0"], 0.06);
    assert_eq!(s.organisms[3].energy, 0.1);
    assert_eq!(village_stores::stock_of(&s, "clan"), 11);
    s.tick_count += FESTIVAL_STEP;
    s.tick_festivals();
    assert_eq!(village_stores::stock_of(&s, "clan"), 11);
}

#[test]
fn midwinter_preserves_seed_grain_and_sick_people_rest() {
    let mut s = world(10);
    s.settlements.buildings.last_mut().unwrap().stock = 5;
    s.organisms[0].energy = 0.2;
    s.organisms[1].sickness.set_infection(0.7);
    s.tick_count = 2 * SEASON_LENGTH + 60;
    s.tick_festivals();
    s.tick_count += FESTIVAL_STEP;
    s.tick_festivals();
    assert_eq!(s.organisms[1].joy_ticks, 0);
    assert_eq!(s.organisms[0].energy, 0.2);
    assert_eq!(village_stores::stock_of(&s, "clan"), 5);
}

#[test]
fn a_thin_harvest_holds_no_harvest_feast_and_a_good_one_does() {
    let mut thin = world(10);
    for b in thin.settlements.buildings.iter_mut() {
        b.stock = GOOD_HARVEST_STOCK - 7;
    }
    thin.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    thin.tick_festivals();
    assert!(
        thin.culture.festivals.is_empty(),
        "a thin harvest still held a feast"
    );

    // The feast waits for the grain: at the very start of autumn, before the fields come in, none is held.
    let mut early = world(10);
    early.tick_count = SEASON_LENGTH + 60;
    early.tick_festivals();
    assert!(
        early.culture.festivals.is_empty(),
        "the feast came before the harvest"
    );

    // Other feasts do not need a harvest: midwinter is held whatever the granaries hold.
    let mut winter = world(10);
    for b in winter.settlements.buildings.iter_mut() {
        b.stock = 0;
    }
    winter.tick_count = 2 * SEASON_LENGTH + 60;
    winter.tick_festivals();
    assert_eq!(winter.culture.festivals.len(), 1);
    assert_eq!(winter.culture.festivals[0].name, "Midwinter Feast");
}

#[test]
fn small_or_homeless_tribes_hold_none_and_festivals_end() {
    let mut sim = world(3);
    sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    sim.tick_festivals();
    assert!(sim.culture.festivals.is_empty(), "a hamlet held a festival");

    let mut sim = world(10);
    sim.tribes.lineage_homes.clear();
    sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    sim.tick_festivals();
    assert!(sim.culture.festivals.is_empty());

    let mut sim = world(10);
    sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    sim.tick_festivals();
    assert_eq!(sim.culture.festivals.len(), 1);
    sim.tick_count += u64::from(FESTIVAL_TICKS) + 1;
    sim.tick_festivals();
    assert!(sim.culture.festivals.is_empty(), "the festival never ended");
}

#[test]
fn festivals_are_sent_to_the_client_while_they_last() {
    let mut sim = world(10);
    sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
    sim.tick_festivals();
    let payload = sim.state_json();
    let f = &payload["festivals"][0];
    assert_eq!(f["name"], "Harvest Feast");
    assert_eq!(f["x"], 100);
    assert_eq!(f["lineage_id"], "clan");
}

#[test]
fn every_festival_serves_one_supper_at_any_stride() {
    for stride in [FESTIVAL_STEP, 256] {
        for start in [0, 60, 119] {
            let mut s = world(10);
            crate::sim::beat::set_span(if stride == FESTIVAL_STEP { 1 } else { stride });
            s.organisms[1].energy = 0.1;
            s.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + start;
            s.tick_festivals();
            while !s.culture.festivals.is_empty() {
                s.tick_count += stride;
                s.organisms[1].energy = 0.1;
                s.tick_festivals();
            }
            crate::sim::beat::set_span(1);
            assert_eq!(
                village_stores::stock_of(&s, "clan"),
                11,
                "stride {stride}, start {start}"
            );
        }
    }
}
