use crate::sim::simulation::Simulation;

use crate::sim::war::relations::MemoryKind;

use super::*;
use crate::sim::war::warfare::{CasusBelli, WarOutcome};

fn quiet() -> Simulation {
    let mut sim = Simulation::new(5);
    *sim.war.scenario() = Default::default();
    sim.tribes.crowns = Default::default();
    sim.tribes.lineage_unrest.clear();
    sim
}

#[test]
fn a_pair_is_told_by_its_strongest_memories_from_either_side() {
    let mut sim = quiet();
    for _ in 0..2 {
        sim.remember("west", "east", MemoryKind::Raid, -0.25);
    }
    sim.remember("east", "west", MemoryKind::Raid, -0.25);
    sim.remember("west", "east", MemoryKind::Betrayal, -0.4);
    sim.remember("east", "west", MemoryKind::Border, -0.1);
    sim.remember_both("east", "west", MemoryKind::Trade, 0.2);
    sim.remember("east", "west", MemoryKind::Gift, 0.02);
    assert_eq!(
        sim.relation_reasons_json(),
        json!([{
            "a": "east",
            "b": "west",
            "reasons": [
                { "kind": "raid", "weight": -0.5, "count": 3 },
                { "kind": "betrayal", "weight": -0.4 },
                { "kind": "trade", "weight": 0.2 },
            ],
        }]),
        "the border quarrel is the third grievance and the gift is all but forgotten"
    );
}

#[test]
fn a_battle_is_one_reason_though_both_sides_remember_it() {
    let mut sim = quiet();
    sim.remember("east", "west", MemoryKind::BattleLost, -0.3);
    sim.remember("west", "east", MemoryKind::BattleWon, -0.05);
    assert_eq!(
        sim.relation_reasons_json()[0]["reasons"],
        json!([{ "kind": "battle", "weight": -0.3 }])
    );
}

#[test]
fn faded_memories_and_a_world_without_a_ledger_tell_nothing() {
    let mut sim = quiet();
    assert_eq!(sim.relation_reasons_json(), json!([]));
    sim.remember("east", "west", MemoryKind::Border, -0.1);
    assert_eq!(sim.relation_reasons_json().as_array().unwrap().len(), 1);
    for _ in 0..12 {
        sim.war.scenario().relations.fade();
    }
    assert_eq!(sim.relation_reasons_json(), json!([]));
}

#[test]
fn raids_from_a_save_that_did_not_count_them_go_without_a_number() {
    let mut sim = quiet();
    sim.war.scenario().relations = serde_json::from_value(json!([
        { "holder": "east", "other": "west", "memory": [{ "kind": "raid", "weight": -0.5, "tick": 9 }] }
    ]))
    .unwrap();
    sim.remember("west", "east", MemoryKind::Raid, -0.25);
    let reasons = sim.relation_reasons_json();
    assert_eq!(reasons[0]["reasons"], json!([{ "kind": "raid", "weight": -0.5 }]));
}

#[test]
fn only_the_most_strongly_felt_pairs_are_told() {
    let mut sim = quiet();
    for i in 0..REASON_PAIRS + 20 {
        sim.remember("hub", &format!("t{i:03}"), MemoryKind::Border, -0.05);
    }
    sim.remember("hub", "zeal", MemoryKind::Raid, -0.25);
    let told = sim.relation_reasons_json();
    let told = told.as_array().unwrap();
    assert_eq!(told.len(), REASON_PAIRS);
    assert_eq!(told[0]["b"], "zeal");
}

#[test]
fn wars_under_way_come_first_and_only_the_last_few_ended_ones_follow() {
    let mut sim = quiet();
    for i in 0..ENDED_WARS as u64 + 3 {
        sim.tick_count = 100 + i;
        let wi = sim.declare_war("river", "hill", CasusBelli::Water, [5, 6]);
        let war = &mut sim.war.scenario().wars[wi];
        war.ended_tick = Some(200 + i);
        war.outcome = Some(WarOutcome::BorderChange);
        war.winner = Some("river".into());
        war.towns_ceded = 1;
        war.tiles_ceded = 40;
    }
    sim.tick_count = 300;
    let wi = sim.declare_war("hill", "ford", CasusBelli::Revenge, [9, 9]);
    sim.war.scenario().wars[wi].allies.push("river".into());
    sim.war.scenario().wars[wi].score = -1;
    let wars = sim.wars_json();
    let wars = wars.as_array().unwrap();
    assert_eq!(wars.len(), 1 + ENDED_WARS);
    assert_eq!(
        wars[0],
        json!({
            "id": ENDED_WARS + 4,
            "attacker": "hill",
            "defender": "ford",
            "allies": ["river"],
            "reason": "revenge",
            "started_tick": 300,
            "score": -1,
        })
    );
    assert_eq!(wars[1]["ended_tick"], 200 + ENDED_WARS as u64 + 2);
    assert_eq!(wars[1]["outcome"], "border_change");
    assert_eq!(wars[1]["winner"], "river");
    assert_eq!(wars[1]["towns_ceded"], 1);
    assert_eq!(wars[1]["tiles_ceded"], 40);
}

#[test]
fn unrest_is_named_by_how_near_the_rising_is() {
    let mut sim = quiet();
    let mut climbed = 0.0;
    for (days, lineage) in ["a", "b", "c", "d"].into_iter().enumerate() {
        climbed += daily_unrest(&sim, lineage);
        sim.tribes.lineage_unrest.insert(lineage.into(), climbed);
        assert!(climbed < UNREST_THRESHOLD, "day {days}");
    }
    assert_eq!(
        sim.unrest_json(),
        json!([
            { "lineage_id": "b", "state": "restless" },
            { "lineage_id": "c", "state": "protest" },
            { "lineage_id": "d", "state": "brink" },
        ])
    );
}

#[test]
fn a_tribe_with_equal_rights_reaches_the_brink_later() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
    let mut sim = quiet();
    sim.tribes.lineage_unrest.insert("a".into(), 0.82);
    assert_eq!(sim.unrest_json()[0]["state"], "brink");
    let mut government = Government::new("a".into(), GovernmentKind::Democracy, 0);
    government.laws.push(Law {
        kind: LawKind::EqualRights,
        enacted_tick: 0,
    });
    sim.tribes.governments.insert("a".into(), government);
    assert_eq!(sim.unrest_json()[0]["state"], "protest");
}

/// The server's stream repeats the shallow full frame, so it has to carry these too; a delta does not.
#[test]
fn every_full_frame_carries_them_and_a_delta_does_not() {
    let mut sim = quiet();
    sim.tick_count = 5;
    for frame in [sim.state_json(), sim.state_json_periodic_full()] {
        for key in ["relation_reasons", "wars", "lineage_unrest"] {
            assert!(frame[key].is_array(), "{key}");
        }
    }
    let delta = sim.state_json_incremental();
    for key in ["relation_reasons", "wars", "lineage_unrest"] {
        assert!(delta.get(key).is_none(), "{key}");
    }
}
