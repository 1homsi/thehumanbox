use crate::sim::command::registry::COMMANDS;
use crate::sim::simulation::Simulation;

fn tribe() -> (Simulation, String) {
    let mut sim = Simulation::new(66);
    let lineage = sim.organisms[0].lineage_id;
    sim.organisms.retain(|o| o.lineage_id == lineage);
    for o in &mut sim.organisms {
        (o.x, o.y) = (80.0, 80.0);
    }
    (sim, lineage.to_string())
}

#[test]
fn a_miracle_is_refused_until_the_tribe_has_the_faith_and_then_spends_it() {
    let (mut sim, lineage) = tribe();
    let talent = r#"{"cmd":"talent","x":80.0,"y":80.0,"radius":4.0}"#;
    sim.divine.set_faith(lineage.clone(), 1);
    let refused = sim.apply_command_json_reported(talent);
    assert!(!refused.applied);
    assert_eq!(
        (refused.code, refused.count, refused.faith),
        ("little_faith", 1, 2)
    );
    assert!(refused.tribe.is_some());
    assert_eq!(sim.faith_of(&lineage), 1, "a refusal costs nothing");

    sim.divine.set_faith(lineage.clone(), 5);
    let done = sim.apply_command_json_reported(talent);
    assert!(done.applied);
    assert_eq!(done.faith, 2);
    assert_eq!(sim.faith_of(&lineage), 3);
}

#[test]
fn a_miracle_that_finds_nobody_costs_nothing_and_says_so() {
    let (mut sim, lineage) = tribe();
    sim.divine.set_faith(lineage.clone(), 5);
    let outcome = sim.apply_command_json_reported(r#"{"cmd":"revive","x":80.0,"y":80.0}"#);
    assert_eq!(outcome.code, "none_dead");
    assert_eq!(sim.faith_of(&lineage), 5);
}

#[test]
fn everyday_help_is_free_even_for_a_tribe_without_faith() {
    let (mut sim, lineage) = tribe();
    sim.divine.set_faith(lineage, -5);
    let outcome = sim.apply_command_json_reported(r#"{"cmd":"heal","x":80.0,"y":80.0,"radius":4.0}"#);
    assert!(outcome.applied);
    assert_eq!(outcome.faith, 0);
}

#[test]
fn every_price_is_for_a_real_command() {
    for (id, cost) in super::COSTS {
        assert!(COMMANDS.iter().any(|c| c.id == *id), "{id}");
        assert!(*cost > 0);
    }
}
