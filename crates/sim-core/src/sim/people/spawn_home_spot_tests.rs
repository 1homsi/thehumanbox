use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support;

fn person(id: &str, home: (f32, f32), alive: bool) -> Organism {
    let mut o = test_support::person(id, id, "L", home, 0, 1000);
    o.home_x = home.0;
    o.home_y = home.1;
    o.alive = alive;
    o
}

#[test]
fn packed_homes_match_a_full_scan_and_skip_the_dead() {
    let mut sim = Simulation::new_blank(1);
    sim.organisms.push(person("a", (10.0, 10.0), true));
    sim.organisms.push(person("a2", (10.2, 10.8), true));
    sim.organisms.push(person("b", (400.0, 200.0), true));
    sim.organisms.push(person("c", (50.0, 10.0), false));
    let brute = |sim: &Simulation, tx: i32, ty: i32, dist: i32| {
        sim.organisms
            .iter()
            .any(|o| o.alive && (o.home_x as i32 - tx).abs() + (o.home_y as i32 - ty).abs() < dist)
    };
    for (tx, ty, dist) in [
        (10, 10, 90),
        (99, 10, 90),
        (100, 10, 90),
        (200, 200, 90),
        (10, 10, 1),
    ] {
        assert_eq!(
            crate::sim::people::spawn::any_living_home_within(&mut sim, tx, ty, dist),
            brute(&sim, tx, ty, dist),
            "{tx},{ty},{dist}"
        );
    }
    sim.organisms[0].home_x = 700.0;
    sim.organisms[1].home_x = 700.0;
    sim.people.forget_homes();
    assert!(!crate::sim::people::spawn::any_living_home_within(
        &mut sim, 10, 10, 90
    ));
    assert!(crate::sim::people::spawn::any_living_home_within(
        &mut sim, 700, 10, 5
    ));
}

#[test]
fn a_fork_drops_packed_homes_and_keeps_the_hot_columns() {
    let mut sim = Simulation::new_blank(3);
    sim.organisms.push(person("founder", (10.0, 10.0), true));
    sim.organisms[0].x = 10.0;
    sim.organisms[0].y = 10.0;
    sim.organisms[0].age = 2000;
    sim.organism_columns.sync_from(&sim.organisms);
    assert!(crate::sim::people::spawn::any_living_home_within(
        &mut sim, 10, 10, 5
    ));
    assert!(sim.people.home_spots_ok);
    crate::sim::people::spawn::fork_new_tribe(&mut sim, 0, 220, 180);
    assert!(!sim.people.home_spots_ok);
    assert_eq!(sim.organism_columns.lineage[0], sim.organisms[0].lineage_id);
    assert!(crate::sim::people::spawn::any_living_home_within(
        &mut sim, 220, 180, 5
    ));
    assert!(!crate::sim::people::spawn::any_living_home_within(
        &mut sim, 10, 10, 5
    ));
}

#[test]
fn a_tribe_that_breaks_away_keeps_its_parents_era_and_time_in_it() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new_blank(3);
    sim.organisms.push(person("founder", (10.0, 10.0), true));
    sim.organisms[0].age = 2000;
    sim.organism_columns.sync_from(&sim.organisms);
    let parent = sim.organisms[0].lineage_id;
    sim.tick_count = 9_000;
    sim.tribes.enter_era(parent, Era::Iron);
    sim.tribes.date_era(parent, 7_000);

    crate::sim::people::spawn::fork_new_tribe(&mut sim, 0, 220, 180);

    let child = sim.organisms[0].lineage_id;
    assert_ne!(child, parent);
    assert_eq!(sim.tribes.eras().get(&child), Some(&Era::Iron));
    assert_eq!(sim.tribes.era_starts().get(&child), Some(&7_000));
}
