use super::*;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;

#[test]
fn a_coastal_tribe_sails_to_settle_an_empty_island() {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    // A mainland strip, a strait, and an empty island to the south-east
    // that no straight crossing reaches.
    use crate::world::grid::{HEIGHT, WIDTH};
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            sim.grid.set(x, y, Tile::Water);
            sim.grid.depth[WorldGrid::idx(x, y)] = 0.3;
        }
    }
    for y in 70..=90 {
        for x in 70..=110 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for y in 110..=125 {
        for x in 160..=180 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim.organisms.truncate(10);
    let lineage = sim.organisms[0].lineage_id;
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.lineage_id = lineage;
        o.x = 105.0 + (i % 5) as f32;
        o.y = 90.0;
        o.age = 2_000;
        o.energy = 1.0;
        o.hydration = 1.0;
        o.health = 1.0;
        o.knowledge.discoveries_mut().insert("fishing".into());
    }
    sim.tick_count = COLONY_CHECK_TICKS + crate::sim::simulation::COLONY_PHASE;
    sim.tick_colonization();
    let boats = sim
        .transport
        .vehicles
        .iter()
        .filter(|v| v.kind == TransportKind::Boat)
        .count();
    assert!(boats >= 2, "a flotilla should launch, got {boats} boats");
    for _ in 0..600 {
        sim.tick();
    }
    let settlers = sim
        .organisms
        .iter()
        .filter(|o| o.alive && (160.0..=180.0).contains(&o.x) && (110.0..=125.0).contains(&o.y))
        .count();
    assert!(
        settlers >= 2,
        "colonists should land on the island, {settlers} did"
    );
}
#[test]
fn crossing_requires_water_and_reachable_dry_shore() {
    let mut sim = Simulation::new(42);
    for y in 90..=110 {
        for x in 90..=120 {
            sim.grid.set(x, y, Tile::Rock);
        }
    }
    sim.grid.set(100, 100, Tile::Grass);
    for x in 101..108 {
        sim.grid.set(x, 100, Tile::Water);
    }
    sim.grid.set(108, 100, Tile::Grass);
    let route = crossing(&sim.grid, (100, 100), 8).unwrap();
    assert_eq!(route.last(), Some(&(101, 100)));
    assert_eq!(route.first(), Some(&(108, 100)));
    sim.grid.set(104, 100, Tile::Rock);
    assert!(crossing(&sim.grid, (100, 100), 8).is_none());
}
#[test]
fn resident_builds_crosses_and_lands_without_swimming_damage() {
    let mut sim = Simulation::new(42);
    sim.organisms.truncate(1);
    sim.wildlife.clear_animals();
    for y in 90..=110 {
        for x in 90..=120 {
            sim.grid.set(x, y, Tile::Rock);
        }
    }
    sim.grid.set(100, 100, Tile::Grass);
    for x in 101..108 {
        sim.grid.set(x, 100, Tile::Water);
    }
    sim.grid.set(108, 100, Tile::Grass);
    let person = &mut sim.organisms[0];
    person.x = 100.;
    person.y = 100.;
    person.age = person.max_age / 2;
    person.belongings.set_wood(4);
    person.energy = 1.;
    person.hydration = 1.;
    person.health = 1.;
    sim.tick();
    assert_eq!(sim.transport.vehicles.len(), 1);
    assert_eq!(sim.organisms[0].belongings.wood(), 0);
    assert_eq!(sim.organisms[0].x, 100.);
    for _ in 0..26 {
        sim.tick();
    }
    let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
    let mut sim = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
    for _ in 0..5 {
        sim.tick();
    }
    assert_eq!(sim.organisms[0].x, 108.);
    assert_eq!(sim.organisms[0].water_ticks, 0);
    assert!(sim.organisms[0].health > 0.9);
    assert!(sim.transport.vehicles[0].occupants.is_empty());
    assert_eq!(sim.transport.vehicles[0].x, 108);
    let frame = sim.state_json();
    assert_eq!(frame["vehicles"][0]["kind"], "boat");
}
