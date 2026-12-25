use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::transport::transportation::Vehicle;

/// A lake with a grass shore on its western edge.
fn lake_sim() -> Simulation {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    for y in 90..=110 {
        for x in 90..=120 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    for y in 88..=112 {
        for x in 80..=89 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim
}

/// Eight people of one tribe, a fisher among them, living on the shore at (89, 100).
fn coastal_tribe(sim: &mut Simulation) -> String {
    sim.organisms.truncate(8);
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut() {
        o.lineage_id = lineage;
        o.alive = true;
        o.home_x = 89.0;
        o.home_y = 100.0;
    }
    sim.organisms[0].discover("fishing");
    lineage.to_string()
}

/// Raises a tribe's shipyard in the Bronze age and gives its people wood, then runs the harbour
/// works every fifty ticks until the first hull is launched.
fn build_first_boat(sim: &mut Simulation, lineage: &str) {
    sim.tribes
        .enter_era(lineage.to_string().into(), crate::sim::tribes::eras::Era::Bronze);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_wood(4);
        o.x = 89.0;
        o.y = 100.0;
    }
    for t in (0..=600).step_by(50) {
        sim.tick_count = t;
        crate::sim::transport::harbours::tick_ports(sim);
    }
}

fn boat(lineage: String, at: (i32, i32)) -> Vehicle {
    Vehicle {
        id: 5,
        kind: TransportKind::Boat,
        owner_lineage: lineage,
        x: at.0,
        y: at.1,
        occupants: Vec::new(),
        cargo: 0,
        route: Vec::new(),
        ready_tick: 0,
        harbour: Some((90, 100)),
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    }
}

#[test]
fn a_coastal_tribe_moors_a_boat_at_its_harbour() {
    let mut sim = lake_sim();
    let lineage = coastal_tribe(&mut sim);
    sim.transport.vehicles.clear();
    build_first_boat(&mut sim, &lineage);
    let fleet: Vec<&Vehicle> = sim
        .transport
        .vehicles
        .iter()
        .filter(|v| v.harbour.is_some())
        .collect();
    assert_eq!(fleet.len(), 1, "one boat for a tribe of eight");
    assert_eq!(fleet[0].harbour, Some((90, 100)));
    assert_eq!((fleet[0].x, fleet[0].y), (90, 100));
}

#[test]
fn a_fleet_boat_sails_a_loop_by_day_and_moors_at_night() {
    let mut sim = lake_sim();
    let lineage = coastal_tribe(&mut sim);
    sim.transport.vehicles = vec![boat(lineage, (90, 100))];
    sim.nature.weather_mut().kind = 0;
    // Day (tick 3100 is 100 into a 600-tick day): the boat sails out and stays on the water.
    sim.tick_count = 3_100;
    let mut away = false;
    for _ in 0..200 {
        sim.tick_count += 1;
        sim.move_fleet_boats();
        let v = &sim.transport.vehicles[0];
        away |= (v.x, v.y) != (90, 100);
        assert_eq!(
            sim.grid.get(v.x, v.y),
            Tile::Water,
            "a fleet boat stays on the water"
        );
    }
    assert!(away, "a boat sails out in daylight");
    // Dusk (tick 6450 is 450 into a day): the boat makes for its mooring and lies there.
    sim.tick_count = 6_450;
    assert!(sim.is_night());
    for _ in 0..120 {
        sim.tick_count += 1;
        sim.move_fleet_boats();
    }
    let v = &sim.transport.vehicles[0];
    assert_eq!(
        (v.x, v.y),
        (90, 100),
        "at night the boat is moored at its harbour"
    );
    assert!(v.route.is_empty());
}

#[test]
fn a_storm_brings_a_fleet_boat_home_and_keeps_it_there() {
    let mut sim = lake_sim();
    let lineage = coastal_tribe(&mut sim);
    sim.transport.vehicles = vec![boat(lineage, (100, 100))];
    sim.tick_count = 3_100;
    sim.nature.weather_mut().kind = 2;
    for _ in 0..120 {
        sim.tick_count += 1;
        sim.move_fleet_boats();
    }
    let v = &sim.transport.vehicles[0];
    assert_eq!((v.x, v.y), (90, 100), "in a storm the boat comes home and stays");
}

#[test]
fn a_boat_set_down_on_land_puts_back_out_to_its_harbour() {
    let mut sim = lake_sim();
    let lineage = coastal_tribe(&mut sim);
    // A grass islet in the lake, where a crossing put the boat ashore.
    sim.grid.set(95, 100, Tile::Grass);
    sim.transport.vehicles = vec![boat(lineage, (95, 100))];
    sim.nature.weather_mut().kind = 0;
    sim.tick_count = 3_100;
    let mut reached = false;
    for _ in 0..120 {
        sim.tick_count += 1;
        sim.move_fleet_boats();
        reached |= (sim.transport.vehicles[0].x, sim.transport.vehicles[0].y) == (90, 100);
    }
    assert!(reached, "the boat finds its way back to the harbour");
}

#[test]
fn the_frame_says_which_fleet_boats_are_under_way_and_where_they_are_moored() {
    let mut sim = lake_sim();
    let lineage = coastal_tribe(&mut sim);
    sim.transport.vehicles = vec![boat(lineage, (92, 100))];
    sim.transport.vehicles[0].route = vec![(91, 100), (90, 100)];
    let frame = sim.state_json();
    assert_eq!(frame["vehicles"][0]["sailing"], true);
    assert_eq!(frame["vehicles"][0]["harbour"], serde_json::json!([90, 100]));
    assert_eq!(
        frame["vehicles"][0]["shore"],
        serde_json::json!([-1, 0]),
        "the grass lies to the west"
    );
    sim.transport.vehicles[0].route.clear();
    let frame = sim.state_json();
    assert_eq!(frame["vehicles"][0]["sailing"], false);
}

#[test]
fn a_trade_boat_carries_food_across_the_water_to_another_tribe() {
    let mut sim = lake_sim();
    for y in 88..=112 {
        for x in 121..=130 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim.organisms.truncate(4);
    for (k, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        if k < 2 {
            o.lineage_id = "a".into();
            o.x = 89.0;
            o.y = 100.0;
            o.belongings.set_food(5);
        } else {
            o.lineage_id = "b".into();
            o.x = 121.0;
            o.y = 100.0;
            o.belongings.set_food(0);
        }
    }
    sim.transport.vehicles = vec![
        boat("a".into(), (90, 100)),
        Vehicle {
            id: 6,
            kind: TransportKind::Boat,
            owner_lineage: "b".into(),
            x: 120,
            y: 100,
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: 0,
            harbour: Some((120, 100)),
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        },
    ];
    sim.nature.weather_mut().kind = 0;
    sim.tick_count = 3_000;
    sim.tick_trade();
    assert_eq!(
        sim.transport.vehicles[0].cargo, TRADE_LOAD,
        "the boat takes food from its quay"
    );
    assert_eq!(sim.transport.vehicles[0].bound_for, Some((120, 100)));
    assert_eq!(
        u32::from(sim.organisms[0].belongings.food() + sim.organisms[1].belongings.food()),
        10 - TRADE_LOAD,
        "the food leaves the home quay"
    );
    for _ in 0..400 {
        sim.tick_count += 1;
        sim.move_fleet_boats();
    }
    assert_eq!(
        u32::from(sim.organisms[2].belongings.food() + sim.organisms[3].belongings.food()),
        TRADE_LOAD,
        "the far quay receives the food"
    );
    assert_eq!(
        sim.transport.vehicles[0].cargo, 0,
        "the hold is empty once it is delivered"
    );
    assert_eq!(sim.transport.vehicles[0].bound_for, None);
}

#[test]
fn a_fishing_boat_that_comes_home_lands_its_catch_on_the_quay() {
    let mut sim = lake_sim();
    let lineage = coastal_tribe(&mut sim);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_food(0);
    }
    sim.organisms[0].x = 89.0;
    sim.organisms[0].y = 100.0;
    sim.transport.vehicles = vec![boat(lineage, (91, 100))];
    sim.transport.vehicles[0].route = vec![(90, 100)];
    sim.nature.weather_mut().kind = 0;
    // Tick 1 is daylight, and this boat's step falls on it.
    sim.tick_count = 1;
    sim.move_fleet_boats();
    assert_eq!(
        (sim.transport.vehicles[0].x, sim.transport.vehicles[0].y),
        (90, 100),
        "the boat is home"
    );
    assert_eq!(
        sim.organisms[0].belongings.food() as u32,
        CATCH,
        "the catch lands on the quay"
    );
}
