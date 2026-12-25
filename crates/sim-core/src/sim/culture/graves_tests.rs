use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;

use super::*;
use crate::world::tiles::Tile;

fn world() -> Simulation {
    let mut sim = Simulation::new(33);
    sim.settlements.buildings.clear();
    for y in 40..160 {
        for x in 40..160 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
    sim
}

fn graves(sim: &Simulation) -> Vec<(i32, i32)> {
    sim.settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::GraveStone)
        .map(|b| (b.x, b.y))
        .collect()
}

#[test]
fn a_funeral_requires_arrival_and_a_real_grave() {
    let mut s = world();
    s.organisms.truncate(2);
    for o in &mut s.organisms {
        o.lineage_id = "clan".into();
        o.x = 100.;
        o.y = 100.;
        o.energy = 1.;
        o.hydration = 1.;
        o.grief_ticks = 100;
        o.fear_level = 0.;
        o.wander_target = None;
    }
    s.culture.grave_queue.push(("clan".into(), 100., 100.));
    s.tick_graves();
    let at = s.organisms[0].journey.as_ref().unwrap().target;
    assert_eq!(s.organisms[0].grief_ticks, 100);
    for o in &mut s.organisms {
        o.x = at.0 as f32;
        o.y = at.1 as f32;
    }
    s.validate_or_assign_wander_target(0, None, None);
    assert_eq!(s.organisms[0].grief_ticks, 64);
    assert!(s.organisms[0].org_trust[s.organisms[1].id.as_str()] > 0.);
    s.settlements.buildings.clear();
    s.pay_respects(1);
    assert_eq!(s.organisms[1].grief_ticks, 100);
}

#[test]
fn a_mourner_who_arrived_since_their_last_turn_still_pays_respects() {
    for stride in [1, 256] {
        for (late, grief) in [(false, 88), (true, 100)] {
            let mut s = world();
            s.pace.stride = stride;
            s.organisms.truncate(1);
            let o = &mut s.organisms[0];
            (o.lineage_id, o.x, o.y) = ("clan".into(), 100., 100.);
            (o.energy, o.hydration, o.grief_ticks) = (1., 1., 100);
            (o.fear_level, o.wander_target) = (0., None);
            s.culture.grave_queue.push(("clan".into(), 100., 100.));
            s.tick_graves();
            let trip = s.organisms[0].journey.clone().unwrap();
            (s.organisms[0].x, s.organisms[0].y) = (trip.target.0 as f32, trip.target.1 as f32);
            s.tick_count = trip.expires_at + s.turn_every() - 2 + u64::from(late);
            s.validate_or_assign_wander_target(0, None, None);
            assert_eq!(s.organisms[0].grief_ticks, grief, "stride {stride}, late {late}");
        }
    }
}

#[test]
fn grieving_neighbors_walk_to_the_burial_and_overflow_waits() {
    let mut sim = world();
    for o in sim.organisms.iter_mut().take(3) {
        o.alive = true;
        o.x = 100.;
        o.y = 100.;
        o.lineage_id = "clan".into();
        o.grief_ticks = 100;
        o.fear_level = 0.;
        o.energy = 1.;
        o.hydration = 1.;
        o.wander_target = None;
    }
    sim.culture.grave_queue = vec![("clan".into(), 100., 100.); 5];
    sim.tick_graves();
    assert_eq!(sim.culture.grave_queue.len(), 1);
    assert!(sim
        .organisms
        .iter()
        .take(3)
        .all(|o| o.thought == "walking with the mourners"));
    sim.tick_graves();
    assert_eq!(graves(&sim).len(), 5);
}

#[test]
fn the_dead_lie_together_in_one_cemetery_with_a_shrine_apart_from_the_houses() {
    let mut sim = world();
    // Deaths all over the village still end in one yard.
    for (dx, dy) in [(1.0, 0.0), (-6.0, 3.0), (5.0, -7.0), (0.0, 9.0), (-8.0, -8.0)] {
        sim.culture
            .grave_queue
            .push(("clan".into(), 100.0 + dx, 100.0 + dy));
    }
    sim.tick_graves();
    let stones = graves(&sim);
    assert_eq!(stones.len(), 4, "four graves per pass");
    let shrines: Vec<&Building> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Shrine)
        .collect();
    assert_eq!(shrines.len(), 1, "a cemetery has one shrine");
    let (cx, cy) = (shrines[0].x, shrines[0].y);
    let away = (f64::from(cx - 100).det_powi(2) + f64::from(cy - 100).det_powi(2)).sqrt();
    assert!(away > 8.0, "the cemetery sits on the houses: {away}");
    for (x, y) in &stones {
        assert!(
            (x - cx).abs() <= YARD_REACH && (y - cy).abs() <= YARD_REACH,
            "a stone strayed from the yard"
        );
    }
    let distinct: std::collections::HashSet<_> = stones.iter().collect();
    assert_eq!(distinct.len(), stones.len());
    // The fifth burial waits for the next pass alongside a new arrival.
    assert_eq!(sim.culture.grave_queue.len(), 1);
    sim.culture.grave_queue.push(("clan".into(), 101.0, 100.0));
    sim.tick_graves();
    assert_eq!(graves(&sim).len(), 6);
    assert!(sim.culture.grave_queue.is_empty());
    assert_eq!(
        sim.settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Shrine)
            .count(),
        1
    );
}

#[test]
fn a_full_cemetery_lets_its_oldest_stone_weather_away() {
    let mut sim = world();
    for round in 0..(MAX_PER_TRIBE as u64 + 6) {
        sim.tick_count = 1_000 + round * 10;
        sim.culture.grave_queue.push(("clan".into(), 101.0, 100.0));
        sim.tick_graves();
    }
    let stones: Vec<&Building> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::GraveStone)
        .collect();
    assert_eq!(stones.len(), MAX_PER_TRIBE);
    let oldest = stones.iter().map(|b| b.built_at_tick).min().unwrap();
    assert!(
        oldest >= 1_000 + 6 * 10,
        "the first stones were not the ones to go"
    );
}

#[test]
fn a_grown_person_who_dies_is_buried_and_a_child_is_not() {
    use crate::organism::organism::Organism;
    let mut sim = world();
    sim.organisms.clear();
    for (id, age) in [("adult", 9_000u32), ("child", 1_000)] {
        let mut o = Organism::new(
            id,
            id.into(),
            100.0,
            100.0,
            0,
            String::new(),
            "clan",
            20_000,
            Default::default(),
        );
        o.alive = true;
        o.age = age;
        o.health = -1.0;
        sim.organisms.push(o);
    }
    for _ in 0..30 {
        sim.tick();
        if sim.organisms.iter().all(|o| !o.alive) {
            break;
        }
    }
    assert!(sim.organisms.iter().all(|o| !o.alive), "they did not die");
    sim.tick_graves();
    assert_eq!(graves(&sim).len(), 1, "one grown person died, so one grave");
}

#[test]
fn far_from_home_or_without_a_home_nobody_is_buried() {
    let mut sim = world();
    sim.culture.grave_queue.push(("clan".into(), 45.0, 45.0));
    sim.culture.grave_queue.push(("nomads".into(), 101.0, 100.0));
    sim.tick_graves();
    assert!(sim.settlements.buildings.is_empty());
}
