use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::animal::Animal;

#[test]
fn a_kind_dying_out_and_coming_back_is_chronicled_once_each() {
    let mut sim = Simulation::new(0xCE15);
    sim.wildlife.animals.clear();
    for i in 0..6usize {
        sim.wildlife
            .animals
            .push(Animal::new(i + 1, 20.0 + i as f32, 20.0, AnimalKind::Rabbit));
    }
    sim.tick_count = 300;
    sim.tick_animal_census();
    assert!(
        sim.events.iter().all(|e| !e.detail.contains("rabbit")),
        "the first census only counts"
    );

    for a in sim.wildlife.animals.iter_mut() {
        a.alive = false;
    }
    sim.tick_count = 600;
    sim.tick_animal_census();
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == "the last rabbit has died out"));

    sim.tick_count = 900;
    sim.tick_animal_census();
    assert_eq!(
        sim.events.iter().filter(|e| e.detail.contains("rabbit")).count(),
        1,
        "no repeat while it stays gone"
    );

    for i in 0..4usize {
        sim.wildlife
            .animals
            .push(Animal::new(100 + i, 30.0, 30.0 + i as f32, AnimalKind::Rabbit));
    }
    sim.tick_count = 1200;
    sim.tick_animal_census();
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == "rabbits return to the land"));
}
