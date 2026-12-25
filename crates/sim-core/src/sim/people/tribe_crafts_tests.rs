use super::*;
use crate::sim::simulation::Simulation;

fn tribe(adult_fishing: f32) -> Simulation {
    let mut sim = Simulation::new(4);
    sim.organisms.truncate(6);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = "clan".into();
        o.skills = Default::default();
        o.max_age = 6000;
        o.age = if i < 4 { 3000 } else { 600 };
        if i < 4 {
            o.skills.set(Skill::Fishing, adult_fishing);
        }
    }
    sim
}

fn next_day(sim: &mut Simulation) {
    sim.tick_count = (sim.tick_count / DAY_LENGTH + 1) * DAY_LENGTH + DAY_LENGTH / 3;
    sim.tick_tribe_crafts();
}

#[test]
fn a_tribe_of_fishers_is_known_for_fishing_and_its_children_pick_it_up() {
    let mut sim = tribe(0.5);
    sim.people.lineage_crafts_ready = true;
    assert_eq!(sim.organisms[4].age_stage(), AgeStage::Child);
    next_day(&mut sim);
    assert_eq!(sim.tribe_craft("clan"), Some(Skill::Fishing));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == "became known for their fishing"));
    for _ in 0..30 {
        next_day(&mut sim);
    }
    let child = sim.organisms[4].skills.level(Skill::Fishing);
    assert!((child - UPBRINGING).abs() < 1e-6, "child fishing {child}");
}

#[test]
fn a_tribe_that_is_not_good_at_anything_is_known_for_nothing() {
    let mut sim = tribe(0.1);
    next_day(&mut sim);
    assert_eq!(sim.tribe_craft("clan"), None);
    assert_eq!(sim.organisms[4].skills.level(Skill::Fishing), 0.0);
}

#[test]
fn a_tribe_with_no_grown_members_left_loses_its_craft() {
    let mut sim = tribe(0.5);
    next_day(&mut sim);
    for o in sim.organisms.iter_mut().take(4) {
        o.alive = false;
    }
    next_day(&mut sim);
    assert_eq!(sim.tribe_craft("clan"), None);
}

#[test]
fn crafts_found_on_the_first_pass_after_loading_are_not_announced() {
    let mut sim = tribe(0.5);
    sim.people.lineage_crafts_ready = false;
    next_day(&mut sim);
    assert_eq!(sim.tribe_craft("clan"), Some(Skill::Fishing));
    assert!(!sim
        .events
        .iter()
        .any(|e| e.detail.starts_with("became known for")));
}

#[test]
fn a_tribe_loses_the_name_when_its_people_lose_the_craft() {
    let mut sim = tribe(0.5);
    next_day(&mut sim);
    for o in sim.organisms.iter_mut() {
        o.skills.set(Skill::Fishing, 0.05);
    }
    next_day(&mut sim);
    assert_eq!(sim.tribe_craft("clan"), None);
}
