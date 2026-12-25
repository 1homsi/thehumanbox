use super::*;
use crate::organism::organism::Organism;
use crate::sim::settlements::buildings::Building;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{self, hut};

fn person(id: &str, lineage: &str, x: f32, y: f32) -> Organism {
    let mut o = test_support::person(id, id, lineage, (x, y), 0, 20_000);
    o.alive = true;
    o.age = 1500;
    o
}

fn world() -> Simulation {
    let mut sim = Simulation::new(77);
    sim.settlements.buildings.clear();
    sim.organisms.clear();
    sim
}

fn days(sim: &mut Simulation, n: u64) {
    for _ in 0..n {
        sim.tick_count += DAY_LENGTH;
        tick_vacancy(sim);
    }
}

#[test]
fn a_vanished_tribes_homes_fall_in_and_crumble_away() {
    let mut sim = world();
    sim.settlements.buildings.push(hut(1, 40, 40, "gone", 0));
    let mut house = Building::new(2, BuildingKind::House, 44, 40, Some("gone".into()), 0);
    house.condition = 1.0;
    sim.settlements.buildings.push(house);

    days(&mut sim, HUT_NEGLECT_DAYS as u64 + 1);
    // The hut has fallen in by now, and may already have crumbled away; the house has not.
    assert!(
        sim.settlements
            .buildings
            .iter()
            .find(|b| b.id == 1)
            .is_none_or(|b| b.is_ruined()),
        "the empty hut still stands"
    );
    assert!(
        sim.settlements
            .buildings
            .iter()
            .find(|b| b.id == 2)
            .is_some_and(|b| !b.is_ruined()),
        "a sturdy house fell as fast as a hut"
    );

    days(&mut sim, CRUMBLE_TICKS / DAY_LENGTH + 1);
    assert!(
        sim.settlements.buildings.iter().all(|b| b.id != 1),
        "the ruined hut never crumbled"
    );
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("crumbled back into the earth")));
}

#[test]
fn the_empty_homes_of_a_dying_village_fall_in_sooner() {
    let mut sim = world();
    // Two people left of a village that once had twelve: four beds are wanted, six huts stand.
    sim.tribes.record_peak("dying".into(), 12);
    sim.tribes.record_peak("steady".into(), 2);
    for lineage in ["dying", "steady"] {
        for i in 0..2 {
            sim.organisms
                .push(person(&format!("{lineage}{i}"), lineage, 50.0, 50.0));
        }
    }
    for i in 0..6 {
        sim.settlements
            .buildings
            .push(hut(1 + i, 40 + 3 * i as i32, 40, "dying", 0));
        sim.settlements
            .buildings
            .push(hut(10 + i, 40 + 3 * i as i32, 60, "steady", 0));
    }
    days(&mut sim, 14);
    let ruined = |owner: &str| {
        sim.settlements
            .buildings
            .iter()
            .filter(|b| b.owner_lineage.as_deref() == Some(owner) && b.is_ruined())
            .count()
    };
    assert!(
        ruined("dying") >= 2,
        "a dying village's empty homes stand two weeks on"
    );
    assert_eq!(
        ruined("steady"),
        0,
        "a village that has not lost its people fell in as fast"
    );
}

#[test]
fn a_shrunken_tribe_keeps_the_homes_nearest_its_people() {
    let mut sim = world();
    for i in 0..4 {
        sim.organisms.push(person(&format!("p{i}"), "clan", 50.0, 50.0));
    }
    for i in 0..10 {
        sim.settlements
            .buildings
            .push(hut(i + 1, 50 + i as i32 * 3, 50, "clan", 0));
    }
    let empty = empty_homes(&sim);
    // Four people and two spare beds fill three huts; the seven farthest stand empty.
    assert_eq!(empty.len(), 7);
    assert!(
        (0..3).all(|i| !empty.contains(&i)),
        "a home beside the people was left empty"
    );
    assert!(!short_of_housing(&sim, "clan"));

    days(
        &mut sim,
        HUT_NEGLECT_DAYS as u64 + 1 + CRUMBLE_TICKS / DAY_LENGTH + 1,
    );
    assert_eq!(sim.settlements.buildings.len(), 3, "surplus huts never went");
}

#[test]
fn a_tribe_moves_into_a_nearby_empty_home_instead_of_building() {
    let mut sim = world();
    for i in 0..4 {
        sim.organisms.push(person(&format!("p{i}"), "clan", 50.0, 50.0));
    }
    sim.settlements.buildings.push(hut(1, 120, 50, "gone", 0));
    sim.settlements.buildings.push(hut(2, 60, 50, "gone", 0));
    assert!(short_of_housing(&sim, "clan"));
    assert!(move_into_empty_home(&mut sim, "clan"));
    assert_eq!(
        sim.settlements.buildings[1].owner_lineage.as_deref(),
        Some("clan")
    );
    assert_eq!(
        sim.settlements.buildings[0].owner_lineage.as_deref(),
        Some("gone"),
        "moved into a hut far away"
    );
    assert!(
        !move_into_empty_home(&mut sim, "clan"),
        "claimed a hut out of reach"
    );
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("moved into an empty hut")));
}

#[test]
fn a_tribe_still_short_of_room_keeps_its_ruins_to_rebuild() {
    let mut sim = world();
    for i in 0..4 {
        sim.organisms.push(person(&format!("p{i}"), "clan", 50.0, 50.0));
    }
    let mut ruin = hut(1, 52, 50, "clan", 0);
    ruin.damage = 1.0;
    ruin.ruined_at_tick = Some(0);
    sim.settlements.buildings.push(ruin);
    days(&mut sim, CRUMBLE_TICKS / DAY_LENGTH + 2);
    assert_eq!(
        sim.settlements.buildings.len(),
        1,
        "a needed home crumbled before it could be rebuilt"
    );
}

fn built(id: u32, kind: BuildingKind, x: i32, owner: &str) -> Building {
    let mut b = Building::new(id, kind, x, 40, Some(owner.to_string()), 0);
    b.condition = 1.0;
    b
}

#[test]
fn a_tribe_takes_over_a_vanished_tribes_hall_instead_of_building_one() {
    let mut sim = world();
    for i in 0..6 {
        sim.organisms.push(person(&format!("p{i}"), "clan", 40.0, 40.0));
    }
    sim.settlements
        .buildings
        .push(built(1, BuildingKind::CityHall, 48, "gone"));
    sim.settlements
        .buildings
        .push(built(2, BuildingKind::Forge, 46, "gone"));
    assert!(
        !take_over_empty(&mut sim, "clan", BuildingKind::Market),
        "took over a kind nobody left"
    );
    assert!(take_over_empty(&mut sim, "clan", BuildingKind::CityHall));
    assert_eq!(
        sim.settlements.buildings[0].owner_lineage.as_deref(),
        Some("clan")
    );
    assert_eq!(
        sim.settlements.buildings[1].owner_lineage.as_deref(),
        Some("gone")
    );
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("took over the empty city hall")));
}

#[test]
fn takeovers_in_one_census_pass_see_each_claim_and_each_new_building() {
    let mut sim = world();
    for i in 0..6 {
        sim.organisms.push(person(&format!("p{i}"), "clan", 40.0, 40.0));
    }
    sim.settlements
        .buildings
        .push(built(1, BuildingKind::CityHall, 48, "gone"));
    sim.settlements
        .buildings
        .push(built(2, BuildingKind::CityHall, 52, "gone"));
    with_one_census(&mut sim, |sim| {
        assert!(take_over_empty(sim, "clan", BuildingKind::CityHall));
        assert_eq!(
            sim.settlements.buildings[0].owner_lineage.as_deref(),
            Some("clan")
        );
        assert_eq!(
            sim.settlements.buildings[1].owner_lineage.as_deref(),
            Some("gone")
        );
        assert!(take_over_empty(sim, "clan", BuildingKind::CityHall));
        assert_eq!(
            sim.settlements.buildings[1].owner_lineage.as_deref(),
            Some("clan")
        );
        assert!(!take_over_empty(sim, "clan", BuildingKind::CityHall));
        sim.settlements
            .buildings
            .push(built(3, BuildingKind::CityHall, 56, "gone"));
        assert!(take_over_empty(sim, "clan", BuildingKind::CityHall));
    });
    assert!(sim
        .settlements
        .buildings
        .iter()
        .all(|b| b.owner_lineage.as_deref() == Some("clan")));
}

#[test]
fn a_vanished_tribes_workshops_crumble_but_its_monuments_and_wells_remain() {
    let mut sim = world();
    sim.settlements
        .buildings
        .push(built(1, BuildingKind::MarketStall, 40, "gone"));
    sim.settlements
        .buildings
        .push(built(2, BuildingKind::Temple, 50, "gone"));
    sim.settlements
        .buildings
        .push(built(3, BuildingKind::Well, 60, "gone"));
    for b in &mut sim.settlements.buildings {
        // Long neglected already: one more day tips them over.
        b.damage = 0.999;
    }
    days(&mut sim, 1);
    assert!(sim.settlements.buildings[0].is_ruined());
    assert!(sim.settlements.buildings[1].is_ruined());
    assert!(!sim.settlements.buildings[2].is_ruined(), "a well fell in");

    days(&mut sim, CRUMBLE_TICKS / DAY_LENGTH + 1);
    let kinds: Vec<BuildingKind> = sim.settlements.buildings.iter().map(|b| b.kind).collect();
    assert!(
        !kinds.contains(&BuildingKind::MarketStall),
        "the stall never crumbled"
    );
    assert!(
        kinds.contains(&BuildingKind::Temple),
        "the temple ruin was erased from history"
    );
    assert!(kinds.contains(&BuildingKind::Well));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("abandoned building crumbled")));
}

#[test]
fn a_living_tribes_workshop_is_not_neglected() {
    let mut sim = world();
    sim.organisms.push(person("p0", "clan", 40.0, 40.0));
    sim.settlements
        .buildings
        .push(built(1, BuildingKind::Forge, 41, "clan"));
    days(&mut sim, 30);
    assert_eq!(sim.settlements.buildings[0].damage, 0.0);
}
