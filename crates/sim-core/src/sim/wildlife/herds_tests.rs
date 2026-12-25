use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::animal::Animal;

fn grassland(sim: &mut Simulation) {
    for x in 30..=70 {
        for y in 30..=70 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
}

#[test]
fn deer_that_find_each_other_close_up_on_the_leader() {
    let mut sim = Simulation::new(0xDEE2);
    grassland(&mut sim);
    sim.wildlife.animals.clear();
    // Every deer starts within HERD_RANGE of the leader, so it follows the leader itself rather than a
    // neighbour that may close up first and leave it out of range (which made this depend on the draws).
    for (id, x) in [(1usize, 40.0f32), (2, 44.0), (3, 48.0)] {
        sim.wildlife
            .animals
            .push(Animal::new(id, x, 50.0, AnimalKind::Deer));
    }
    let spread = |sim: &Simulation| {
        let xs: Vec<f32> = sim.wildlife.animals.iter().map(|a| a.x).collect();
        xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min)
    };
    let before = spread(&sim);
    sim.tick_count = 100;
    for _ in 0..60 {
        sim.tick_herds();
    }
    assert!(
        spread(&sim) < before,
        "the herd should close up ({} -> {})",
        before,
        spread(&sim)
    );
}
