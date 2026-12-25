use crate::sim::simulation::Simulation;

use super::*;

fn winter(sim: &mut Simulation) {
    sim.tick_count = SEASON_LENGTH * 2 + 10;
    assert_eq!(sim.season(), "scarcity");
}

#[test]
fn a_winter_death_by_hunger_is_remembered_and_fades_over_the_years() {
    let mut sim = Simulation::new(3);
    winter(&mut sim);
    sim.remember_hungry_winter("clan");
    sim.remember_hungry_winter("clan");
    assert!((sim.winter_memory("clan") - 0.6).abs() < 1e-6);
    let mut years = 0;
    while sim.winter_memory("clan") >= REMEMBERED {
        years += 1;
        sim.tick_count = SEASON_LENGTH * 4 * years + SEASON_LENGTH;
        sim.tick_winter_memories();
    }
    assert!((2..=4).contains(&years), "remembered {years} years");
}

#[test]
fn hunger_outside_winter_teaches_no_winter_lesson() {
    let mut sim = Simulation::new(3);
    sim.tick_count = 10;
    sim.remember_hungry_winter("clan");
    assert_eq!(sim.winter_memory("clan"), 0.0);
}

#[test]
fn a_remembering_tribe_says_so_in_autumn() {
    let mut sim = Simulation::new(3);
    winter(&mut sim);
    for _ in 0..3 {
        sim.remember_hungry_winter("clan");
    }
    sim.tribes
        .lineage_names
        .insert("clan".into(), "the Reed folk".into());
    sim.tick_count = SEASON_LENGTH * 5;
    sim.tick_winter_memories();
    assert!(sim
        .events
        .iter()
        .any(|e| e.actor == "the Reed folk" && e.detail.contains("hungry winter of year 1")));
}
