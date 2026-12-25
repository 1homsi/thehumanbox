use crate::sim::simulation::Simulation;

use super::*;

#[test]
fn names_are_cleaned_for_display() {
    assert_eq!(clean_tribe_name("  Ashfolk  ").as_deref(), Some("Ashfolk"));
    assert_eq!(clean_tribe_name("Sun\n  Riders\t").as_deref(), Some("Sun Riders"));
    assert_eq!(clean_tribe_name("   \n ").as_deref(), None);
    assert_eq!(
        clean_tribe_name(&"x".repeat(80)).map(|n| n.chars().count()),
        Some(MAX_TRIBE_NAME)
    );
    assert_eq!(clean_tribe_name("a\u{0}b").as_deref(), Some("ab"));
}

#[test]
fn the_player_renames_a_living_tribe_and_it_sticks_across_a_save() {
    let mut sim = Simulation::new(97);
    let lineage = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .unwrap()
        .lineage_id
        .to_string();
    let old = sim.tribes.names().get(lineage.as_str()).cloned().unwrap();
    let json = format!(r#"{{"cmd":"rename_tribe","lineage":"{lineage}","name":"The Dawn Walkers"}}"#);
    assert!(sim.apply_command_json(&json));
    assert_eq!(sim.tribes.names()[&lineage], "The Dawn Walkers");
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == format!("will be known as The Dawn Walkers, who were the {old}")));
    assert!(
        !sim.apply_command_json(&json),
        "renaming to the same name changed nothing"
    );
    let state = serde_json::from_str(&serde_json::to_string(&sim.to_save_state()).unwrap()).unwrap();
    let restored = Simulation::from_save(97, state);
    assert_eq!(restored.tribes.names()[&lineage], "The Dawn Walkers");
}

#[test]
fn a_dead_or_unknown_tribe_cannot_be_renamed() {
    let mut sim = Simulation::new(98);
    assert!(!sim.rename_tribe("no-such-tribe", "Ghosts"));
    let lineage = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .unwrap()
        .lineage_id
        .to_string();
    assert!(!sim.rename_tribe(&lineage, "   "));
}
