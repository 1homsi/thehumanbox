use super::*;
use crate::sim::simulation::Simulation;

#[test]
fn a_boat_takes_on_its_passengers_goods_and_the_frame_names_its_owners_era() {
    let mut sim = Simulation::new(42);
    sim.organisms.truncate(1);
    sim.wildlife.clear_animals();
    for y in 95..=105 {
        for x in 95..=120 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for x in 101..=110 {
        sim.grid.set(x, 100, Tile::Water);
    }
    let lineage = sim.organisms[0].lineage_id;
    let person = &mut sim.organisms[0];
    person.x = 100.;
    person.y = 100.;
    person.age = person.max_age / 2;
    person.energy = 1.;
    person.hydration = 1.;
    person.health = 1.;
    person.belongings.set_wood(2);
    person.belongings.set_food(1);
    sim.transport.vehicles.push(Vehicle {
        id: 7,
        kind: TransportKind::Boat,
        owner_lineage: lineage.to_string(),
        x: 100,
        y: 100,
        occupants: Vec::new(),
        cargo: 0,
        route: Vec::new(),
        ready_tick: 0,
        harbour: None,
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    });
    let (_, _, origin) = sim.boat_action(0).expect("a resident takes the moored boat");
    assert_eq!(origin, "boat_travel");
    assert_eq!(sim.transport.vehicles[0].cargo, 3, "wood and food come aboard");
    let frame = sim.state_json();
    assert_eq!(frame["vehicles"][0]["era"], "pre-stone");
    assert_eq!(frame["vehicles"][0]["cargo"], 3);
}
