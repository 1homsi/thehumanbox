use super::*;
use crate::sim::simulation::Simulation;

fn stranded(owner: &str, at: (i32, i32)) -> Vehicle {
    Vehicle {
        id: 77,
        kind: TransportKind::Boat,
        owner_lineage: owner.to_string(),
        x: at.0,
        y: at.1,
        occupants: Vec::new(),
        cargo: 0,
        route: Vec::new(),
        ready_tick: 0,
        harbour: None,
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    }
}

#[test]
fn a_stranded_boat_is_claimed_by_the_tribe_living_nearest_to_it() {
    let mut sim = Simulation::new(42);
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    sim.organisms[0].alive = true;
    sim.organisms[0].x = 200.0;
    sim.organisms[0].y = 150.0;
    sim.organisms[0].lineage_id = "locals".to_string().into();
    sim.transport.vehicles = vec![stranded("sailors", (202, 150))];
    sim.tick_count = 300;
    sim.tick_stranded_boats();
    assert_eq!(sim.transport.vehicles.len(), 1);
    assert_eq!(sim.transport.vehicles[0].owner_lineage, "locals");
}

#[test]
fn a_stranded_boat_nobody_lives_near_is_broken_up_after_a_while() {
    let mut sim = Simulation::new(42);
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    sim.transport.vehicles = vec![stranded("sailors", (5, 5))];
    sim.tick_count = 300;
    sim.tick_stranded_boats();
    assert_eq!(
        sim.transport.vehicles.len(),
        1,
        "a boat is kept for a while after landing"
    );
    sim.tick_count = 1500;
    sim.tick_stranded_boats();
    assert!(sim.transport.vehicles.is_empty());
}
