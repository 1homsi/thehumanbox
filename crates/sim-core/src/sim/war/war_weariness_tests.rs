use crate::sim::simulation::Simulation;

use super::*;
use crate::sim::war::warfare::{BattleOutcome, BattleScale};

fn raid(attacker: &str, defender: &str) -> Battle {
    Battle {
        id: format!("battle_{attacker}_{defender}"),
        attackers: vec![attacker.into()],
        defenders: vec![defender.into()],
        attacker_orgs: vec![],
        defender_orgs: vec![],
        scale: BattleScale::Raid,
        location: (10, 10),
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
fn the_fallen_make_a_tribe_weary_and_it_fades_by_the_day() {
    let mut sim = Simulation::new(3);
    for _ in 0..7 {
        sim.mourn_war_dead("clan");
    }
    assert!(sim.war_weariness("clan") >= WEARY);
    assert_eq!(sim.war.weariness()["clan"].fallen, 7);
    assert!(sim.events.iter().any(|e| e.detail.contains("weary of war")));

    let mut days = 0;
    while sim.war_weariness("clan") > 0.0 {
        days += 1;
        sim.tick_count = DAY_LENGTH * days + DAY_LENGTH / 3;
        sim.tick_war_weariness();
    }
    assert!((50..=60).contains(&days), "weary for {days} days");
    assert!(!sim.war.weariness().contains_key("clan"));
}

#[test]
fn a_weary_tribe_calls_off_most_raids_and_a_fresh_one_none() {
    let mut sim = Simulation::new(3);
    let fresh = sim.weary_stay_home((0..40).map(|_| raid("bold", "them")).collect());
    assert_eq!(fresh.len(), 40);

    for _ in 0..10 {
        sim.mourn_war_dead("tired");
    }
    let kept = sim.weary_stay_home((0..40).map(|_| raid("tired", "them")).collect());
    assert!(kept.len() < 20, "{} of 40 raids still went ahead", kept.len());
    assert!(sim.events.iter().any(|e| e.detail.contains("too weary of war")));
}

#[test]
fn two_weary_tribes_make_peace_after_a_fight_but_not_a_weary_and_a_fresh_one() {
    let mut sim = Simulation::new(3);
    sim.tick_count = 500;
    for _ in 0..5 {
        sim.mourn_war_dead("north");
        sim.mourn_war_dead("south");
    }
    let mut fought = raid("north", "south");
    fought.ended_tick = Some(500);
    fought.outcome = Some(BattleOutcome::Stalemate);
    let mut other = raid("north", "east");
    other.ended_tick = Some(500);
    sim.war.clear_battles();
    sim.war.mobilize(vec![fought, other]);

    sim.make_weary_peace();
    assert!(has_active_treaty(sim.war.treaties(), "north", "south", 500));
    assert!(!has_active_treaty(sim.war.treaties(), "north", "east", 500));
}
