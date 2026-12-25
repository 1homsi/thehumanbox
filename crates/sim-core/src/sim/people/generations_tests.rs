use super::*;
use crate::sim::simulation::Simulation;

#[test]
fn the_milestones_are_named_in_order() {
    assert_eq!(shown_generation(0), 1);
    assert_eq!(
        milestone_line("Vuto", 4).unwrap(),
        "the first great-grandchild of Vuto is born"
    );
    assert_eq!(
        milestone_line("Vuto", 5).unwrap(),
        "the 5th generation of Vuto is born"
    );
    assert_eq!(
        milestone_line("Vuto", 20).unwrap(),
        "the 20th generation of Vuto is born"
    );
    assert!(milestone_line("Vuto", 21).is_none());
    assert_eq!(
        milestone_line("Vuto", 10).unwrap(),
        "the 10th generation of Vuto is born"
    );
    assert!(milestone_line("Vuto", 6).is_none());
}

#[test]
fn a_milestone_is_chronicled_once_per_tribe() {
    let mut sim = Simulation::new(11);
    sim.events.clear();
    sim.headlines.clear();
    sim.tick_count = 5000;
    // A birth to shown generation 4 (stored 3) reaches the great-grandchild line.
    sim.note_generations(&[("lin-a".into(), 3)]);
    // Another fourth-generation birth is not new.
    sim.note_generations(&[("lin-a".into(), 3)]);
    // A birth to shown generation 5 (stored 4) reaches the fifth.
    sim.note_generations(&[("lin-a".into(), 4)]);
    let lines: Vec<&str> = sim
        .events
        .iter()
        .filter(|e| e.etype == "generation")
        .map(|e| e.detail.as_str())
        .collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("great-grandchild"));
    assert!(lines[1].contains("5th generation"));
    assert_eq!(sim.tribes.generations().get("lin-a"), Some(&5));
}
