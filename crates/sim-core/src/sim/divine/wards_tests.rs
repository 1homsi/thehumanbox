use crate::sim::simulation::Simulation;

use super::*;
use crate::sim::war::warfare::{Battle, BattleScale};

fn raid_at(x: i32, y: i32) -> Battle {
    Battle {
        id: format!("raid-{x}-{y}"),
        attackers: vec!["raiders".into()],
        defenders: vec!["clan".into()],
        attacker_orgs: vec![],
        defender_orgs: vec![],
        scale: BattleScale::Skirmish,
        location: (x, y),
        started_tick: 0,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 3,
        initial_d: 3,
    }
}

#[test]
fn a_ward_shelters_its_ground_for_a_season() {
    let mut sim = Simulation::new(51);
    sim.tick_count = 1_000;
    assert!(sim.apply_command_json(r#"{"cmd":"ward","x":100,"y":100,"radius":8}"#));
    assert!(sim.warded(104.0, 100.0));
    assert!(!sim.warded(120.0, 100.0), "the ward reached too far");
    sim.tick_count += WARD_TICKS;
    sim.tick_wards();
    assert!(!sim.warded(104.0, 100.0), "the ward never lifted");
    assert!(sim.divine.wards.is_empty());
}

#[test]
fn a_ward_turns_battles_away_and_lets_others_be() {
    let mut sim = Simulation::new(52);
    sim.tribes.name_tribe("clan".into(), "Ashfolk".into());
    sim.cast_ward(100.0, 100.0, 8.0);
    sim.events.clear();
    let kept = sim.turn_away_warded(vec![raid_at(102, 101), raid_at(200, 200)]);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].location, (200, 200));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail == "turned an attack away from the Ashfolk"));
}

#[test]
fn a_ward_stops_a_plague_spreading_inside_it() {
    use crate::organism::organism::Organism;
    let mut sim = Simulation::new(54);
    sim.organisms.clear();
    for i in 0..2 {
        let mut o = Organism::new(
            format!("p{i}"),
            format!("p{i}"),
            100.0 + i as f32,
            100.0,
            0,
            String::new(),
            "clan",
            20_000,
            Default::default(),
        );
        o.alive = true;
        o.age = 9_000;
        sim.organisms.push(o);
    }
    sim.organisms[0].sickness.inflict("plague", 0);
    let mut spread = false;
    for round in 0..400u64 {
        sim.tick_count = 1_000 + round;
        sim.organisms[1].sickness.clear();
        crate::sim::adapters::health::tick_disease_spread(&mut sim);
        spread |= sim.organisms[1].sickness.has_disease();
    }
    assert!(spread, "the plague never spread in the open");

    sim.cast_ward(100.0, 100.0, 8.0);
    for round in 0..400u64 {
        sim.tick_count = 1_000 + round;
        sim.organisms[1].sickness.clear();
        crate::sim::adapters::health::tick_disease_spread(&mut sim);
        assert!(
            !sim.organisms[1].sickness.has_disease(),
            "the plague crossed the ward"
        );
    }
}

#[test]
fn a_ward_survives_a_save() {
    let mut sim = Simulation::new(53);
    sim.cast_ward(50.0, 60.0, 10.0);
    let json = serde_json::to_string(&sim.to_save_state()).unwrap();
    let state = serde_json::from_str(&json).unwrap();
    let restored = Simulation::from_save(53, state);
    assert!(restored.warded(52.0, 60.0));
}
