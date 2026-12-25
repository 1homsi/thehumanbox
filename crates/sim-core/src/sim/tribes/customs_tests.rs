use crate::organism::{
    organism::{generalization_key, QRowExt},
    skills::Skill,
};
use crate::sim::adapters::tribes::{custom_for, leanings};
use crate::sim::simulation::Simulation;

use super::*;

const HUNGRY: &str = "200000000000000000000";

#[test]
fn a_tribe_takes_a_first_finding_to_heart_and_settles_on_what_keeps_happening() {
    let mut sim = Simulation::new(4);
    sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
    let key = generalization_key(HUNGRY).unwrap();
    let after_one = sim.customs_of("river").unwrap()[&key].get_q(8);
    assert!((after_one - 0.2).abs() < 1e-6);
    for _ in 0..80 {
        sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
    }
    let settled = sim.customs_of("river").unwrap()[&key].get_q(8);
    assert!((settled - 0.4).abs() < 0.01, "{settled}");
    sim.learn_custom("river", HUNGRY, 12, -0.3, 5.0, true);
    let ended = sim.customs_of("river").unwrap()[&key].get_q(12);
    assert!(
        (ended + 0.15).abs() < 1e-6,
        "what follows a death teaches nothing: {ended}"
    );
    assert!(sim.customs_of("hill").is_none());
}

#[test]
fn people_in_like_situations_add_to_the_same_custom() {
    let mut sim = Simulation::new(4);
    let mut with_a_neighbour = HUNGRY.as_bytes().to_vec();
    with_a_neighbour[7] = b'1';
    let with_a_neighbour = String::from_utf8(with_a_neighbour).unwrap();
    sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
    sim.learn_custom("river", &with_a_neighbour, 8, 0.4, 0.0, false);
    let customs = sim.customs_of("river").unwrap();
    assert_eq!(customs.len(), 1);
    assert!(custom_for(Some(customs), &with_a_neighbour).is_some());
    assert!(custom_for(Some(customs), "100000000000000000000").is_none());
    assert!(custom_for(None, HUNGRY).is_none());
}

#[test]
fn a_tribes_customs_lean_toward_the_trade_that_paid_and_away_from_the_one_that_cost() {
    let mut sim = Simulation::new(4);
    assert_eq!(leanings(&Customs::new()), (None, None));
    for state in 0..TELLING {
        let mut key = HUNGRY.as_bytes().to_vec();
        key[2] = b"XNSEWO"[state % 6];
        key[3] = b"XNSEWO"[state / 6];
        let key = String::from_utf8(key).unwrap();
        sim.learn_custom("river", &key, 34, 0.3, 0.0, false);
        sim.learn_custom("river", &key, 121, -0.2, 0.0, false);
        sim.learn_custom("river", &key, 28, 0.1, 0.0, false);
    }
    let customs = sim.customs_of("river").unwrap();
    assert_eq!(customs.len(), TELLING);
    assert_eq!(leanings(customs), (Some(Skill::Foraging), Some(Skill::Hunting)));
    sim.learn_custom("hill", HUNGRY, 34, 0.3, 0.0, false);
    assert_eq!(
        leanings(sim.customs_of("hill").unwrap()),
        (None, None),
        "too little to tell"
    );
}

#[test]
fn customs_stay_within_bounds() {
    let mut sim = Simulation::new(4);
    for action in 0..MOST_WAYS + 20 {
        sim.learn_custom("river", HUNGRY, action, 0.1, 0.0, false);
    }
    let key = generalization_key(HUNGRY).unwrap();
    assert_eq!(sim.customs_of("river").unwrap()[&key].len(), MOST_WAYS);
    sim.learn_custom("river", HUNGRY, 3, 0.9, 0.0, false);
    assert!(sim.customs_of("river").unwrap()[&key].get_q(3) > 0.1);
    sim.learn_custom("river", "too short", 3, 0.9, 0.0, false);
    sim.learn_custom("river", HUNGRY, 70_000, 0.9, 0.0, false);
    assert_eq!(sim.customs_of("river").unwrap().len(), 1);
}

#[test]
fn a_new_tribe_leaves_with_its_parents_customs_and_a_dead_one_takes_its_own_along() {
    let mut sim = Simulation::new(4);
    sim.learn_custom("river", HUNGRY, 8, 0.4, 0.0, false);
    sim.hand_down_customs("river", "delta");
    sim.learn_custom("delta", HUNGRY, 9, 0.2, 0.0, false);
    let key = generalization_key(HUNGRY).unwrap();
    assert_eq!(sim.customs_of("delta").unwrap()[&key].len(), 2);
    assert_eq!(sim.customs_of("river").unwrap()[&key].len(), 1);
    sim.forget_customs("river");
    assert!(sim.customs_of("river").is_none());
    assert!(sim.customs_of("delta").is_some());
    sim.hand_down_customs("nobody", "orphans");
    assert!(sim.customs_of("orphans").is_none());
}
