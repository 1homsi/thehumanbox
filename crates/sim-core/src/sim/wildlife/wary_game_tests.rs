use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::animal::{Animal, AnimalKind};
use rand::SeedableRng;

#[test]
fn catches_make_a_patch_wary_and_it_settles_over_days() {
    let mut sim = Simulation::new(11);
    for _ in 0..6 {
        sim.spook_game(40.0, 40.0, 0);
    }
    assert!(sim.game_wariness(41.0, 47.0) >= WARY, "same patch");
    assert_eq!(sim.game_wariness(40.0 + PATCH as f32, 40.0), 0.0, "next patch");
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("grown wary of their hunters")));
    let mut days = 0;
    while sim.game_wariness(40.0, 40.0) > 0.0 {
        days += 1;
        sim.tick_count = DAY_LENGTH * days + DAY_LENGTH / 3;
        sim.tick_game_wariness();
    }
    assert!((10..=20).contains(&days), "wary for {days} days");

    // The most hunted patch takes longer, but settles within a month.
    for _ in 0..20 {
        sim.spook_game(40.0, 40.0, 0);
    }
    assert_eq!(sim.game_wariness(40.0, 40.0), 1.0);
    let start = days;
    while sim.game_wariness(40.0, 40.0) > 0.0 {
        days += 1;
        sim.tick_count = DAY_LENGTH * days + DAY_LENGTH / 3;
        sim.tick_game_wariness();
    }
    assert!(days - start <= 30, "wary for {} days", days - start);
}

#[test]
fn wary_game_bolts_from_further_off() {
    let mut grid = crate::world::grid::WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, crate::world::tiles::Tile::Grass);
        }
    }
    let person = [(55.0, 50.0)];
    let mut calm = Animal::new(1, 50.0, 50.0, AnimalKind::Deer);
    let mut wary = Animal::new(2, 50.0, 50.0, AnimalKind::Deer);
    wary.wary = 1.0;
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    calm.tick(&grid, &person, &[], &[], &[], &mut rng);
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(1);
    wary.tick(&grid, &person, &[], &[], &[], &mut rng);
    assert!(wary.x < 50.0, "the wary deer ran from the person 5 tiles off");
    assert!(calm.x >= 49.0, "a calm deer lets a person that far be");
}
