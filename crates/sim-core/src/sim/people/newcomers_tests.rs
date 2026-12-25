use super::*;
use crate::organism::organism::Organism;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::person;

fn man(id: usize, lineage: &str) -> Organism {
    let mut o = person(
        format!("m{id}"),
        &format!("m{id}"),
        lineage,
        (100.0, 100.0),
        0,
        20_000,
    );
    o.alive = true;
    o.age = 9_000;
    o.sex = Sex::Male;
    o
}

#[test]
fn a_crowd_spans_adult_generations() {
    let mut sim = Simulation::new(706);
    let start = sim.organisms.len();
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":100,"y":100,"count":50}"#));
    let group = &sim.organisms[start..];
    assert_eq!(group.len(), 50);
    assert!(group.iter().all(|o| o.age_stage() == AgeStage::Adult));
    assert!(group.iter().any(|o| o.age * 2 < o.max_age));
    assert!(group.iter().any(|o| o.age * 3 > o.max_age * 2));
}

#[test]
fn a_new_tribe_arrives_as_grown_couples_not_infants() {
    let mut sim = Simulation::new(5);
    sim.organisms.clear();
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":100,"y":100,"count":6}"#));
    assert_eq!(sim.organisms.len(), 6);
    for o in &sim.organisms {
        assert_eq!(
            AgeStage::from_age(o.age, o.max_age),
            AgeStage::Adult,
            "age {} of {}",
            o.age,
            o.max_age
        );
        assert!(o.energy >= 0.85 && o.health >= 0.95);
    }
    let women = sim.organisms.iter().filter(|o| o.sex == Sex::Female).count();
    assert_eq!(women, 3, "a group should pair into couples");
    let lineage = &sim.organisms[0].lineage_id;
    assert!(sim.organisms.iter().all(|o| &o.lineage_id == lineage));
}

#[test]
fn the_first_people_are_a_band_of_mostly_grown_adults() {
    let sim = Simulation::new(7);
    let adults = sim
        .organisms
        .iter()
        .filter(|o| AgeStage::from_age(o.age, o.max_age) == AgeStage::Adult)
        .count();
    let infants = sim
        .organisms
        .iter()
        .filter(|o| AgeStage::from_age(o.age, o.max_age) == AgeStage::Infant)
        .count();
    assert!(
        adults * 2 > sim.organisms.len(),
        "{adults} adults of {}",
        sim.organisms.len()
    );
    assert_eq!(infants, 0, "the world began as a nursery");
}

#[test]
fn a_tribe_of_men_is_sent_a_woman() {
    let mut sim = Simulation::new(6);
    sim.organisms.clear();
    for i in 0..3 {
        sim.organisms.push(man(i, "clan"));
    }
    sim.tribes.name_tribe("clan".into(), "Ashfolk".into());
    sim.events.clear();
    for _ in 0..5 {
        let before = sim.organisms.len();
        assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":101,"y":100,"count":1}"#));
        let newcomer = &sim.organisms[before];
        assert_eq!(
            newcomer.lineage_id, "clan",
            "the newcomer did not join the tribe beside them"
        );
        assert_eq!(newcomer.sex, Sex::Female);
        // Undo, so every round starts from a tribe of men.
        sim.organisms.truncate(before);
    }
    assert!(sim
        .events
        .iter()
        .any(|e| e.actor == "Ashfolk" && e.detail == "welcomed a newcomer sent by the gods"));
}
