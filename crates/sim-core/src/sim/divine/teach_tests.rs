use crate::sim::simulation::Simulation;

use super::*;

fn lineage_of(sim: &Simulation) -> String {
    sim.organisms
        .iter()
        .find(|o| o.alive)
        .unwrap()
        .lineage_id
        .to_string()
}

#[test]
fn teaching_gives_the_whole_tribe_its_next_missing_secret_once_a_season() {
    let mut sim = Simulation::new(99);
    let lineage = lineage_of(&sim);
    sim.tribes
        .enter_era(lineage.clone().into(), crate::sim::tribes::eras::Era::PreStone);
    let secret = sim
        .next_missing_discovery(&lineage)
        .expect("a new tribe lacks something");
    sim.make_all_faithful();
    assert!(sim.apply_command_json(&format!(r#"{{"cmd":"teach","lineage":"{lineage}"}}"#)));
    for o in sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
    {
        assert!(
            o.knowledge.discoveries().contains(secret),
            "{} never learned {secret}",
            o.name
        );
    }
    assert_ne!(sim.next_missing_discovery(&lineage), Some(secret));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.starts_with("were taught the secret of") && e.etype == "answered"));
    // Not again within the season.
    assert!(!sim.teach_tribe(&lineage));
    sim.tick_count += TEACH_COOLDOWN;
    assert!(sim.teach_tribe(&lineage));
}

#[test]
fn unknown_tribes_cannot_be_taught() {
    let mut sim = Simulation::new(100);
    assert!(!sim.teach_tribe("no-such-tribe"));
}
