use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::transport::transportation::Vehicle;
use crate::sim::tribes::eras::Era;

fn moored(sim: &mut Simulation, lineage: &str) {
    sim.transport.add_vehicle(Vehicle {
        id: sim.transport.next_vehicle_id,
        kind: TransportKind::Boat,
        owner_lineage: lineage.to_string(),
        x: 90,
        y: 100,
        occupants: Vec::new(),
        cargo: 0,
        route: Vec::new(),
        ready_tick: 0,
        harbour: Some((90, 100)),
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    });
    sim.transport.next_vehicle_id += 1;
}

#[test]
fn a_moored_boat_is_refitted_as_a_ship_once_its_tribe_reaches_the_classical_age() {
    let mut sim = Simulation::new(42);
    sim.transport.vehicles.clear();
    moored(&mut sim, "old");
    moored(&mut sim, "young");
    sim.tribes.enter_era("old".to_string().into(), Era::Classical);
    sim.tribes.enter_era("young".to_string().into(), Era::Iron);
    sim.refit_ships();
    assert_eq!(sim.transport.vehicles[0].kind, TransportKind::Ship);
    assert_eq!(sim.transport.vehicles[1].kind, TransportKind::Boat);
    let frame = sim.state_json();
    assert_eq!(frame["vehicles"][0]["kind"], "ship");
}

#[test]
fn a_steamship_is_drawn_with_the_steam_hull_of_its_industrial_owner() {
    let mut sim = Simulation::new(42);
    sim.transport.vehicles.clear();
    moored(&mut sim, "iron");
    sim.tribes.enter_era("iron".to_string().into(), Era::Industrial);
    sim.refit_ships();
    let frame = sim.state_json();
    assert_eq!(frame["vehicles"][0]["kind"], "ship");
    assert_eq!(frame["vehicles"][0]["era"], Era::Industrial.name());
}
