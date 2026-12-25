use crate::organism::organism::Organism;
use crate::organism::organism::Sex;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{self, grass_patch};

fn person(id: &str, lineage: &str, x: f32, sex: Sex) -> Organism {
    let mut o = test_support::person(id, id, lineage, (x, 50.0), 0, 20_000);
    o.alive = true;
    o.age = 9_000;
    o.sex = sex;
    o
}

fn world() -> Simulation {
    let mut sim = Simulation::new(61);
    sim.organisms.clear();
    sim.events.clear();
    sim.headlines.clear();
    grass_patch(&mut sim.grid, 55..=85, 45..=55);
    sim.tribes.name_tribe("last".into(), "Ashfolk".into());
    sim.tribes.name_tribe("host".into(), "Lupif".into());
    for i in 0..8 {
        let sex = if i % 2 == 0 { Sex::Female } else { Sex::Male };
        sim.organisms.push(person(&format!("h{i}"), "host", 80.0, sex));
    }
    sim
}

#[test]
fn the_last_of_a_tribe_find_refuge_with_a_friendly_neighbour() {
    let mut sim = world();
    sim.organisms.push(person("a", "last", 60.0, Sex::Male));
    sim.organisms.push(person("b", "last", 61.0, Sex::Male));
    sim.tribes.record_peak("last".into(), 20);
    sim.tick_refugees();
    assert!(sim.organisms.iter().all(|o| o.lineage_id == "host"));
    assert!(
        !sim.tribes.peaks().contains_key("last"),
        "they would be mourned as dead"
    );
    assert!(sim
        .events
        .iter()
        .any(|e| e.actor == "Ashfolk" && e.detail == "found refuge among the Lupif"));
    assert!(sim
        .headlines
        .iter()
        .any(|(_, h)| h.contains("The last 2 of the Ashfolk were taken in by the Lupif")));
}

#[test]
fn a_remnant_that_can_still_have_children_stays_its_own() {
    let mut sim = world();
    sim.organisms.push(person("a", "last", 60.0, Sex::Male));
    sim.organisms.push(person("b", "last", 61.0, Sex::Female));
    sim.tick_refugees();
    assert_eq!(sim.organisms.iter().filter(|o| o.lineage_id == "last").count(), 2);
}

#[test]
fn a_willing_relative_outweighs_a_closer_stranger() {
    let mut s = world();
    for i in 0..8 {
        s.organisms
            .push(person(&format!("n{i}"), "near", 65., Sex::Female));
    }
    let mut guest = person("guest", "last", 60., Sex::Male);
    guest.parent_id = "h2".into();
    guest.office.lead(true);
    s.organisms.push(guest);
    s.tick_refugees();
    let guest = s.organisms.last().unwrap();
    assert_eq!(guest.lineage_id.as_str(), "host");
    assert!(!guest.office.is_leader());
    assert!(guest.org_trust["h2"] > 0.);
    assert!(s.is_good_land_target(guest.home_x as i32, guest.home_y as i32));
}

#[test]
fn host_consent_and_food_security_are_required() {
    let mut s = world();
    for o in &mut s.organisms {
        o.conflict.feel("last".into(), -0.8);
    }
    s.organisms.push(person("guest", "last", 60., Sex::Male));
    s.tick_refugees();
    assert!(s.events.is_empty());
    for o in &mut s.organisms[..8] {
        o.conflict.forget_all();
        o.energy = 0.2;
    }
    s.tick_refugees();
    assert!(s.events.is_empty());
    assert_eq!(s.organisms[8].lineage_id.as_str(), "last");
}

#[test]
fn a_submerged_host_cannot_offer_a_landing() {
    let mut s = world();
    for x in 75..=85 {
        for y in 45..=55 {
            s.grid.set(x, y, crate::world::tiles::Tile::Water);
        }
    }
    s.organisms.push(person("guest", "last", 60., Sex::Male));
    s.tick_refugees();
    assert_eq!(s.organisms[8].lineage_id.as_str(), "last");
}

#[test]
fn enemies_are_no_refuge() {
    let mut sim = world();
    for id in ["a", "b"] {
        let mut o = person(id, "last", 60.0, Sex::Male);
        o.conflict.feel("host".into(), -0.8);
        sim.organisms.push(o);
    }
    sim.tick_refugees();
    assert_eq!(sim.organisms.iter().filter(|o| o.lineage_id == "last").count(), 2);
}
