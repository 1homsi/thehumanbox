use crate::organism::organism::Sex;
use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::organism::Organism;

fn person(id: usize, lineage: &str, sex: Sex) -> Organism {
    let mut o = Organism::new(
        format!("p{id}"),
        format!("p{id}"),
        50.0,
        50.0,
        0,
        String::new(),
        lineage.to_string(),
        20_000,
        Default::default(),
    );
    o.alive = true;
    o.max_age = 20_000;
    o.age = 10_000;
    o.energy = 0.9;
    o.hydration = 0.9;
    o.sex = sex;
    o
}

fn world(people: Vec<Organism>, peak: u32) -> Simulation {
    let mut sim = Simulation::new(91);
    sim.organisms = people;
    sim.tribes.name_tribe("clan".into(), "Ashfolk".into());
    sim.tribes.record_peak("clan".into(), peak);
    sim.events.clear();
    sim.headlines.clear();
    sim
}

#[test]
fn a_dwindling_tribe_is_named_with_what_is_killing_it_and_its_recovery_too() {
    let mut people: Vec<Organism> = (0..3).map(|i| person(i, "clan", Sex::Female)).collect();
    people[0].sex = Sex::Male;
    for p in &mut people[..2] {
        p.sickness.set_infection(0.8);
    }
    let mut sim = world(people, 20);
    sim.tick_tribe_peril();
    let peril = &sim.divine.perils()["clan"];
    assert_eq!(peril.cause, PerilCause::Sickness);
    assert_eq!(peril.population, 3);
    assert!(sim.events.iter().any(|e| e.etype == "danger"
        && e.actor == "Ashfolk"
        && e.detail == "are dwindling: only 3 remain, and sickness is taking them"));
    assert!(sim
        .headlines
        .iter()
        .any(|(_, h)| h.contains("The Ashfolk are dwindling")));

    // Warned once, not every check.
    sim.tick_tribe_peril();
    assert_eq!(sim.events.iter().filter(|e| e.etype == "danger").count(), 1);

    for i in 3..10 {
        sim.organisms.push(person(i, "clan", Sex::Female));
    }
    sim.tick_tribe_peril();
    assert!(!sim.divine.perils().contains_key("clan"));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == "are recovering, 10 strong again"));
}

#[test]
fn a_tribe_without_mothers_is_told_it_has_no_one_to_raise_children() {
    let people: Vec<Organism> = (0..3).map(|i| person(i, "clan", Sex::Male)).collect();
    let mut sim = world(people, 12);
    sim.tick_tribe_peril();
    assert_eq!(sim.divine.perils()["clan"].cause, PerilCause::NoChildren);

    let mut elders: Vec<Organism> = (0..3).map(|i| person(i, "clan", Sex::Male)).collect();
    for e in &mut elders {
        e.age = 18_000;
    }
    let mut sim = world(elders, 12);
    sim.tick_tribe_peril();
    assert_eq!(sim.divine.perils()["clan"].cause, PerilCause::OldAge);
}

#[test]
fn small_tribes_and_healthy_ones_are_not_news() {
    assert!(!in_peril(3, 6), "a tribe that never grew is not dwindling");
    assert!(!in_peril(8, 20));
    assert!(in_peril(5, 20));
    assert!(in_peril(3, 8));
    assert!(!in_peril(0, 20), "the dead are mourned, not warned");
    let people: Vec<Organism> = (0..12).map(|i| person(i, "clan", Sex::Female)).collect();
    let mut sim = world(people, 14);
    sim.tick_tribe_peril();
    assert!(sim.divine.perils().is_empty());
}
