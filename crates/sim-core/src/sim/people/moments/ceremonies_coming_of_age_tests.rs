use super::*;
use crate::organism::organism::Organism;
use crate::sim::simulation::Simulation;
use crate::sim::test_support;

fn person(id: &str, x: f32, age: u32) -> Organism {
    let mut o = test_support::person(id, id, "clan", (x, 50.0), 0, 20_000);
    o.alive = true;
    o.age = age;
    o
}

fn has_rite(o: &Organism) -> bool {
    o.life_log
        .iter()
        .any(|e| e.category == "life" && e.text.contains("came of age"))
}

#[test]
fn a_teen_who_grows_up_is_welcomed_by_the_kin_close_by() {
    let mut sim = Simulation::new(7);
    sim.organisms.clear();
    sim.tick_count = 6_000;
    sim.organisms.push(person("young", 60.0, 7_000));
    sim.organisms.push(person("kin1", 61.0, 9_000));
    sim.organisms.push(person("kin2", 62.0, 9_000));
    sim.organisms.push(person("far", 200.0, 9_000));
    tick_coming_of_age(&mut sim);
    let young = &sim.organisms[0];
    assert!(has_rite(young), "the rite is in the life story");
    assert!(young.joy_ticks >= 60);
    assert!(young
        .memories
        .entries
        .iter()
        .any(|m| m.text.contains("came of age")));
    assert!(sim.organisms[1].joy_ticks >= 30 && sim.organisms[2].joy_ticks >= 30);
    assert_eq!(sim.organisms[3].joy_ticks, 0, "kin out of reach do not gather");
}

#[test]
fn a_call_longer_than_a_year_still_marks_the_birthday() {
    let year = crate::sim::cosmos::YEAR_LENGTH_TICKS;
    let mut sim = Simulation::new(1);
    sim.organisms = vec![person("ada", 100., 2000)];
    sim.organisms[0].birth_tick = 2 * year;
    sim.tick_count = 4 * year;
    crate::sim::beat::set_span(3 * year);
    tick_anniversaries(&mut sim);
    crate::sim::beat::set_span(1);
    assert_eq!(sim.organisms[0].joy_ticks, 60);
}

#[test]
fn only_the_first_adult_ticks_are_a_rite() {
    let mut sim = Simulation::new(7);
    sim.organisms.clear();
    sim.tick_count = 6_000;
    sim.organisms.push(person("still_teen", 60.0, 6_900));
    sim.organisms.push(person("grown", 61.0, 7_006));
    tick_coming_of_age(&mut sim);
    assert!(!has_rite(&sim.organisms[0]));
    assert!(!has_rite(&sim.organisms[1]));
}

#[test]
fn a_lone_young_one_still_comes_of_age() {
    let mut sim = Simulation::new(7);
    sim.organisms.clear();
    sim.tick_count = 6_000;
    sim.organisms.push(person("alone", 60.0, 7_002));
    tick_coming_of_age(&mut sim);
    assert!(sim.organisms[0].life_log.iter().any(|e| e.text.contains("alone")));
}
