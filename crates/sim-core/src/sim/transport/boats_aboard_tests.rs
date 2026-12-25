use super::*;
use crate::sim::simulation::Simulation;

/// Someone in a boat at (100, 100) on a strait eleven tiles wide, bound for the far bank.
fn aboard(hut: bool) -> Simulation {
    let mut sim = Simulation::new(42);
    sim.organisms.truncate(1);
    sim.wildlife.clear_animals();
    for y in 90..=110 {
        for x in 90..=125 {
            sim.grid.set(x, y, Tile::Rock);
        }
    }
    for x in 101..112 {
        sim.grid.set(x, 100, Tile::Water);
    }
    sim.grid.set(112, 100, Tile::Grass);
    // A shore the village has built up, so there is no open ground beside the boat.
    for (x, y) in [(100, 100), (99, 100), (100, 99), (100, 101)] {
        sim.grid.set(x, y, if hut { Tile::Hut } else { Tile::Grass });
    }
    sim.tick_count = 50;
    let o = &mut sim.organisms[0];
    (o.x, o.y) = (100.0, 100.0);
    (o.age, o.max_age) = (6_000, 20_000);
    (o.energy, o.hydration, o.health) = (1.0, 1.0, 1.0);
    let (id, lineage) = (o.id.to_string(), o.lineage_id.to_string());
    let route = crossing(&sim.grid, (100, 100), 8).unwrap();
    sim.transport.vehicles = vec![Vehicle {
        id: 1,
        kind: TransportKind::Boat,
        owner_lineage: lineage,
        x: 100,
        y: 100,
        occupants: vec![id],
        cargo: 0,
        route,
        ready_tick: 0,
        harbour: None,
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    }];
    sim
}

#[test]
fn a_boat_carries_its_passenger_away_from_a_built_up_shore() {
    let mut sim = aboard(true);
    for step in 1..=5 {
        sim.tick();
        let (o, v) = (&sim.organisms[0], &sim.transport.vehicles[0]);
        assert_eq!((v.x, v.y), (100 + step, 100), "the boat sails on");
        assert_eq!((o.x as i32, o.y as i32), (v.x, v.y), "with its passenger in it");
    }
}

#[test]
fn a_racing_world_sails_a_boat_across_and_its_passenger_eats_on_landing() {
    let mut sim = aboard(false);
    sim.pace.set_stride(256);
    for x in 113..=118 {
        sim.grid.set(x, 100, Tile::Food);
    }
    // Hungry and with an errand elsewhere: neither takes them off a boat that can sail.
    let o = &mut sim.organisms[0];
    (o.energy, o.wander_target) = (0.3, Some((92, 100)));
    o.belongings.set_food(0);
    sim.tick();
    let v = &sim.transport.vehicles[0];
    assert_eq!((v.x, v.y), (112, 100), "the boat reached the far bank");
    assert!(v.occupants.is_empty(), "and landed its passenger");
    let o = &sim.organisms[0];
    assert_eq!((o.home_x as i32, o.home_y as i32), (112, 100));
    assert!(
        o.alive && (o.energy > 0.3 || o.belongings.food() > 0),
        "who found a meal"
    );
}

#[test]
fn a_passenger_waits_out_a_storm_in_a_racing_world_unless_they_go_hungry() {
    for (energy, stays) in [(1.0, true), (0.3, false)] {
        let mut sim = aboard(false);
        for x in 92..=98 {
            sim.grid.set(x, 100, Tile::Food);
        }
        sim.nature.weather_mut().kind = 2;
        sim.tick_count = 300;
        let o = &mut sim.organisms[0];
        (o.energy, o.wander_target) = (energy, Some((92, 100)));
        o.belongings.set_food(0);
        o.intent = None;
        o.belongings.set_water(4);
        // They have somewhere to be, and on foot they would set off for it.
        o.journey = Some(crate::organism::organism::Journey {
            wedding: None,
            target: (92, 100),
            description: "walking".to_string(),
            expires_at: 2_000,
        });
        let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
        sim.carry_walks(20, &spatial);
        assert_eq!(sim.organisms[0].x == 100.0, stays, "energy {energy}");
    }
}

#[test]
fn loading_a_save_frees_someone_counted_aboard_a_boat_that_is_elsewhere() {
    for (at, still_aboard) in [(98.0, false), (100.0, true)] {
        let mut sim = aboard(false);
        sim.organisms[0].x = at;
        let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
        let sim = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
        assert_eq!(!sim.transport.vehicles[0].occupants.is_empty(), still_aboard);
        assert_eq!(!sim.transport.vehicles[0].route.is_empty(), still_aboard);
    }
}

#[test]
fn a_thirsty_passenger_drinks_over_the_side() {
    let mut sim = aboard(false);
    sim.nature.weather_mut().kind = 2;
    sim.organisms[0].hydration = 0.3;
    assert_eq!(sim.boat_action(0).map(|c| (c.0, c.2)), Some((9, "boat_drink")));
    assert_eq!(sim.transport.vehicles[0].occupants.len(), 1, "still aboard");
    sim.organisms[0].hydration = 0.9;
    assert_eq!(sim.boat_action(0).map(|c| c.2), Some("boat_wait"));
}

#[test]
fn someone_parted_from_their_boat_is_no_longer_aboard() {
    let mut sim = aboard(false);
    sim.organisms[0].x = 98.0;
    assert!(sim.boat_action(0).is_none(), "free to see to themselves");
    assert!(sim.transport.vehicles[0].occupants.is_empty() && sim.transport.vehicles[0].route.is_empty());
}
