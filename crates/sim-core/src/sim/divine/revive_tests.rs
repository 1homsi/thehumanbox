use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::organism::Organism;

fn dead_person(sim: &mut Simulation, id: &str, age: u32, died: u64) {
    let mut o = Organism::new(
        id,
        id.into(),
        50.0,
        50.0,
        0,
        String::new(),
        "clan",
        20_000,
        Default::default(),
    );
    o.alive = false;
    o.age = age;
    o.health = 0.0;
    sim.organisms.push(o);
    sim.people.remember_fallen(id.into(), died);
}

fn world() -> Simulation {
    let mut sim = Simulation::new(66);
    sim.organisms.clear();
    sim.events.clear();
    sim.tick_count = 10_000;
    sim.tribes.name_tribe("clan".into(), "Ashfolk".into());
    sim
}

#[test]
fn someone_who_just_died_can_be_raised_once_a_season() {
    let mut sim = world();
    dead_person(&mut sim, "mum", 9_000, 9_500);
    dead_person(&mut sim, "dad", 9_000, 12_900);
    let faith = sim.divine.prayers.faith.get("clan").copied().unwrap_or(0);
    assert!(sim.apply_command_json(r#"{"cmd":"revive","x":50.0,"y":50.0}"#));
    assert_eq!(sim.organisms.iter().filter(|o| o.alive).count(), 1);
    let raised = sim.organisms.iter().find(|o| o.alive).unwrap();
    assert!(raised.health > 0.5 && raised.energy >= 0.6);
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.ends_with("was raised from the dead by the gods")));
    assert_eq!(
        sim.divine.prayers.faith.get("clan").copied().unwrap_or(0),
        faith + 2
    );
    // The same tribe is not raised for again within the season.
    assert!(!sim.apply_command_json(r#"{"cmd":"revive","x":50.0,"y":50.0}"#));
    sim.tick_count += REVIVE_COOLDOWN;
    assert!(sim.apply_command_json(r#"{"cmd":"revive","x":50.0,"y":50.0}"#));
}

#[test]
fn the_long_dead_the_far_and_those_whose_time_ran_out_stay_dead() {
    let mut sim = world();
    dead_person(&mut sim, "ancient", 9_000, 1_000);
    dead_person(&mut sim, "elder", 20_000, 9_900);
    assert!(!sim.apply_command_json(r#"{"cmd":"revive","x":50.0,"y":50.0}"#));
    dead_person(&mut sim, "far", 9_000, 9_900);
    sim.organisms.last_mut().unwrap().x = 90.0;
    assert!(!sim.apply_command_json(r#"{"cmd":"revive","x":50.0,"y":50.0}"#));
    assert!(sim.organisms.iter().all(|o| !o.alive));
}

#[test]
fn deaths_are_remembered_as_they_happen() {
    let mut sim = Simulation::new(67);
    let i = sim.organisms.iter().position(|o| o.alive).unwrap();
    let id = sim.organisms[i].id;
    sim.organisms[i].health = -1.0;
    for _ in 0..30 {
        sim.tick();
        if !sim.organisms[i].alive {
            break;
        }
        sim.organisms[i].health = -1.0;
    }
    assert!(sim.people.fallen().iter().any(|(f, _)| f == &id));
}
