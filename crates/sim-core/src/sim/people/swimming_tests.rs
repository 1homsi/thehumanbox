use super::*;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;

fn lake() -> (Simulation, usize) {
    let mut sim = Simulation::new(33);
    sim.wildlife.clear_animals();
    for y in 30..=90 {
        for x in 30..=90 {
            let i = WorldGrid::idx(x, y);
            sim.grid.set(x, y, Tile::Water);
            sim.grid.depth[i] = 0.4;
            sim.grid.temperature[i] = 25.0;
        }
    }
    for y in 55..=65 {
        for x in 60..=70 {
            sim.grid.set(x, y, Tile::Grass);
            sim.grid.depth[WorldGrid::idx(x, y)] = 0.0;
        }
    }
    sim.organisms.truncate(2);
    for o in &mut sim.organisms {
        (o.x, o.y, o.age, o.max_age) = (55.0, 60.0, 10_000, 20_000);
        (o.energy, o.health, o.hydration) = (0.9, 0.9, 0.9);
    }
    sim.organisms[1].x = 200.0;
    (sim, 0)
}

fn soak(sim: &mut Simulation, idx: usize, ticks: u32) -> bool {
    for _ in 0..ticks {
        sim.apply_water_fatigue(idx, 55, 60);
        if sim.organisms[idx].health <= 0.0 || sim.organisms[idx].energy <= 0.0 {
            return false;
        }
    }
    true
}

#[test]
fn a_practised_swimmer_lives_through_water_that_drowns_someone_who_cannot_swim() {
    let (mut sim, i) = lake();
    assert!(!soak(&mut sim, i, 80), "the lake drowns someone who cannot swim");
    let (mut sim, i) = lake();
    sim.organisms[i].swim = 0.9;
    assert!(soak(&mut sim, i, 80), "a swimmer drowned as fast");
}

#[test]
fn a_swimmer_beside_them_pulls_the_drowning_ashore_and_someone_who_cannot_swim_does_not() {
    for (ability, saved) in [(0.9, true), (0.1, false)] {
        let (mut sim, i) = lake();
        (sim.organisms[1].x, sim.organisms[1].y) = (60.0, 60.0);
        sim.organisms[1].swim = ability;
        soak(&mut sim, i, 80);
        assert_eq!(sim.nature.waters().stats.rescues > 0, saved, "ability {ability}");
        if saved {
            assert!(sim.organisms[i].health > 0.0);
        }
    }
}

#[test]
fn the_young_learn_fastest_and_faster_beside_a_swimmer() {
    let learned = |age: u32, teacher: bool| {
        let (mut sim, i) = lake();
        sim.organisms[i].age = age;
        sim.organisms[1].lineage_id = sim.organisms[i].lineage_id;
        if teacher {
            (sim.organisms[1].x, sim.organisms[1].swim) = (56.0, 0.9);
            sim.organisms[1].y = 60.0;
        }
        sim.practise_swimming(i, 1.0);
        sim.organisms[i].swim
    };
    let (child, adult) = (3_000, 10_000);
    assert!(learned(child, false) > learned(adult, false));
    assert!(learned(adult, true) > learned(adult, false) * 2.0);
}

#[test]
fn nobody_is_rescued_after_they_have_drowned() {
    for (health, saved) in [(0.0005, false), (0.4, true)] {
        let (mut sim, i) = lake();
        sim.grid.depth[WorldGrid::idx(55, 60)] = 0.6;
        (sim.organisms[1].x, sim.organisms[1].y, sim.organisms[1].swim) = (60.0, 60.0, 0.9);
        sim.organisms[i].health = health;
        sim.apply_water_fatigue(i, 55, 60);
        assert_eq!(
            sim.nature.waters().stats.rescues,
            u32::from(saved),
            "health {health}"
        );
        assert_eq!(
            sim.organisms[1].energy < 0.9,
            saved,
            "nobody tires themselves for the dead"
        );
    }
}
