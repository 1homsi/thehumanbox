use crate::organism::organism::Organism;
use crate::sim::simulation::Simulation;
use crate::sim::test_support;

fn person(id: &str, lineage: &str, age: u32, x: f32) -> Organism {
    let mut o = test_support::person(id, id, lineage, (x, 50.0), 1, 20_000);
    o.alive = true;
    o.age = age;
    o.energy = 0.9;
    o
}

fn world() -> Simulation {
    let mut sim = Simulation::new(95);
    sim.organisms.clear();
    sim.events.clear();
    sim
}

#[test]
fn an_orphan_is_taken_in_and_fed_by_the_nearest_adult() {
    let mut sim = world();
    let mut kid = person("kid", "clan", 1_500, 50.0);
    kid.parent_id = "dead-mother".into();
    kid.father_id = Some("dead-father".into());
    kid.energy = 0.2;
    sim.organisms.push(kid);
    let mut near = person("near", "clan", 9_000, 54.0);
    near.belongings.set_food(3);
    sim.organisms.push(near);
    sim.organisms.push(person("far", "clan", 9_000, 90.0));
    sim.organisms.push(person("stranger", "other", 9_000, 51.0));
    sim.tick_orphans();
    assert!(sim.organisms[0].energy > 0.4, "the orphan was never fed");
    assert_eq!(
        sim.organisms[1].belongings.food(),
        2,
        "the guardian did not share"
    );
    assert_eq!(sim.organisms[3].belongings.food(), 0, "a stranger fed the orphan");
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == "near took in kid, who had lost both parents"));
    // Told once, not every check.
    sim.tick_orphans();
    assert_eq!(
        sim.events.iter().filter(|e| e.detail.contains("took in")).count(),
        1
    );
}

#[test]
fn siblings_stay_together_until_the_guardian_dies() {
    let mut s = world();
    for (id, x) in [("one", 50.), ("two", 55.)] {
        let mut kid = person(id, "oak", 1500, x);
        kid.parent_id = "lost".into();
        s.organisms.push(kid);
    }
    s.organisms.push(person("a", "oak", 9000, 51.));
    s.organisms.push(person("b", "oak", 9000, 55.));
    s.tick_orphans();
    assert!(s.organisms[..2]
        .iter()
        .all(|o| o.guardian_id.as_deref() == Some("a")));
    s.organisms[3].x = 50.;
    s.tick_orphans();
    assert_eq!(s.events.len(), 2);
    s.organisms[2].alive = false;
    s.tick_orphans();
    assert!(s.organisms[..2]
        .iter()
        .all(|o| o.guardian_id.as_deref() == Some("b") && o.parent_id == "lost"));
}

#[test]
fn distant_guardians_wait_for_a_reunion_and_protect_their_last_meal() {
    let mut s = world();
    let mut kid = person("kid", "oak", 1500, 50.);
    kid.parent_id = "lost".into();
    kid.energy = 0.2;
    kid.hydration = 0.2;
    let mut a = person("a", "oak", 9000, 70.);
    a.belongings.set_water(2);
    a.belongings.set_food(1);
    a.energy = 0.3;
    s.organisms = vec![kid, a];
    s.tick_orphans();
    assert!(s.events.is_empty());
    assert_eq!(s.organisms[1].belongings.water(), 2);
    s.organisms[0].x = 69.;
    s.tick_orphans();
    assert_eq!(s.organisms[1].belongings.water(), 1);
    assert_eq!(s.organisms[1].belongings.food(), 1);
    assert!(s.organisms[0].hydration > 0.3);
}

#[test]
fn a_child_with_a_living_parent_is_nobodys_orphan() {
    let mut sim = world();
    let mut kid = person("kid", "clan", 1_500, 50.0);
    kid.parent_id = "mum".into();
    kid.father_id = Some("dead-father".into());
    kid.energy = 0.2;
    sim.organisms.push(kid);
    sim.organisms.push(person("mum", "clan", 9_000, 90.0));
    sim.organisms.push(person("near", "clan", 9_000, 53.0));
    sim.tick_orphans();
    assert!(sim.events.is_empty());
    assert_eq!(sim.organisms[0].energy, 0.2);
}
