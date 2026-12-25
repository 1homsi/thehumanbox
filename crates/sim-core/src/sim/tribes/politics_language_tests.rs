use crate::sim::simulation::Simulation;

use super::*;

/// Two friendly peoples without a word in common.
fn friendly_strangers(goodwill: f32) -> Simulation {
    let mut sim = Simulation::new(94);
    sim.organisms.truncate(8);
    sim.war.clear_treaties();
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
        o.conflict.forget_all();
        let other = if i < 4 { "hill" } else { "river" };
        o.feel(other.into(), goodwill / Simulation::public_influence());
    }
    crate::sim::culture::tongues::speak_apart(&mut sim);
    sim
}

#[test]
fn an_interpreter_brings_the_same_two_peoples_to_a_treaty_sooner() {
    let mut sim = friendly_strangers(0.44);
    tick_diplomacy(&mut sim);
    assert!(sim.war.treaties().is_empty(), "they cannot follow each other yet");
    sim.organisms[0].heritage.learn_tongue("hill".into(), 1.0);
    tick_diplomacy(&mut sim);
    assert_eq!(sim.war.treaties().len(), 1);
}

#[test]
fn enough_goodwill_needs_no_common_language() {
    let mut sim = friendly_strangers(0.55);
    tick_diplomacy(&mut sim);
    assert_eq!(sim.war.treaties().len(), 1);
}
