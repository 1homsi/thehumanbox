use super::*;
use crate::sim::simulation::Simulation;

#[test]
fn a_boat_on_the_water_sits_out_a_storm_then_sails_on() {
    let mut sim = Simulation::new(0x5708);
    let person = sim.organisms[0].id;
    let lineage = sim.organisms[0].lineage_id;
    sim.organisms[0].x = 45.0;
    sim.organisms[0].y = 45.0;
    sim.transport.vehicles.clear();
    sim.transport.vehicles.push(Vehicle {
        id: 1,
        kind: TransportKind::Boat,
        owner_lineage: lineage.to_string(),
        x: 45,
        y: 45,
        occupants: vec![person.to_string()],
        cargo: 0,
        route: vec![(46, 45)],
        ready_tick: 0,
        harbour: None,
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    });
    sim.tick_count = 500;
    sim.nature.weather_mut().kind = 2;
    let (_, thought, origin) = sim.boat_action(0).expect("the passenger is aboard");
    assert_eq!(origin, "boat_wait");
    assert_eq!(thought.as_deref(), Some("sheltering from the storm"));
    assert_eq!(
        (sim.transport.vehicles[0].x, sim.transport.vehicles[0].y),
        (45, 45),
        "the boat holds still"
    );

    sim.nature.weather_mut().kind = 0;
    let (_, thought, _) = sim.boat_action(0).expect("the passenger is aboard");
    assert_ne!(thought.as_deref(), Some("sheltering from the storm"));
}
