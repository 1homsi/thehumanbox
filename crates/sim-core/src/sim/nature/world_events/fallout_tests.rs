use super::*;
use crate::sim::simulation::Simulation;

fn one_person_at(sim: &mut Simulation, x: f32, y: f32) -> usize {
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    let o = &mut sim.organisms[0];
    o.alive = true;
    o.x = x;
    o.y = y;
    o.health = 1.0;
    0
}

#[test]
fn fallout_sickens_people_inside_it_and_spares_those_outside() {
    let mut sim = Simulation::new(3);
    let i = one_person_at(&mut sim, 100.0, 100.0);
    sim.organisms[1].alive = true;
    sim.organisms[1].x = 140.0;
    sim.organisms[1].y = 100.0;
    sim.organisms[1].health = 1.0;
    sim.tick_count = FALLOUT_STEP * 10;
    sim.lay_fallout(100.0, 100.0, 10.0);
    sim.tick_fallout();
    assert!(sim.organisms[i].health < 1.0, "the person in the fallout sickens");
    assert_eq!(sim.organisms[1].health, 1.0, "the person outside it does not");
}

#[test]
fn fallout_lifts_once_its_time_is_up() {
    let mut sim = Simulation::new(3);
    sim.tick_count = 0;
    sim.lay_fallout(100.0, 100.0, 10.0);
    assert_eq!(sim.nature.fallout[0].strength(0), 1.0);
    sim.tick_count = FALLOUT_TICKS;
    sim.tick_fallout();
    assert!(sim.nature.fallout.is_empty());
}

#[test]
fn fallout_is_saved_and_loaded() {
    let mut sim = Simulation::new(3);
    sim.tick_count = 90;
    sim.lay_fallout(12.0, 34.0, 9.0);
    let loaded = Simulation::from_save(3, sim.to_save_state());
    assert_eq!(loaded.nature.fallout, sim.nature.fallout);
}
