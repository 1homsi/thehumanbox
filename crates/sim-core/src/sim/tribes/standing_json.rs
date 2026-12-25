//! What the player is told about how tribes stand: the memories behind an alliance or a feud, the wars
//! being fought and lately over, and the tribes whose poor are close to rising. Read only: nothing in the
//! world reads it, and kinds go out as codes for the client to word.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::unrest::{daily_unrest, PETITION_AT, UNREST_THRESHOLD};
use crate::sim::simulation::Simulation;
use crate::sim::war::relations::{Memory, MemoryKind};
use crate::sim::war::warfare::War;

/// Memories told for each pair of tribes, of the good and of the bad.
const REASONS_EACH_WAY: usize = 2;
/// Pairs told about, the most strongly felt first.
const REASON_PAIRS: usize = 96;
/// A memory weaker than this is all but forgotten and explains nothing.
const FELT: f32 = 0.04;
const ACTIVE_WARS: usize = 16;
const ENDED_WARS: usize = 6;

/// What a memory is told as. A battle is one event, though its winner and its loser each remember their own.
fn told_as(kind: MemoryKind) -> &'static str {
    match kind {
        MemoryKind::BattleWon | MemoryKind::BattleLost => "battle",
        other => other.name(),
    }
}

/// One kind of memory between two tribes, whichever of them holds it.
struct Reason {
    kind: &'static str,
    weight: f32,
    /// Times it happened. Only for raids: each is one entry, held by the raided side alone. The other
    /// kinds are held by both sides at once or topped up daily, so their tallies count no events.
    count: u32,
}

fn fold(into: &mut Vec<Reason>, m: &Memory) {
    let count = if m.kind == MemoryKind::Raid { m.count } else { 0 };
    let kind = told_as(m.kind);
    match into.iter_mut().find(|r| r.kind == kind) {
        Some(r) => {
            if m.weight.abs() > r.weight.abs() {
                r.weight = m.weight;
            }
            // A save from before the ledger counted holds a 0; adding to it would undercount.
            r.count = if r.count == 0 || count == 0 {
                0
            } else {
                r.count + count
            };
        }
        None => into.push(Reason {
            kind,
            weight: m.weight,
            count,
        }),
    }
}

fn hundredths(v: f32) -> f64 {
    (f64::from(v) * 100.0).round() / 100.0
}

impl Simulation {
    /// The strongest living memories between each pair of tribes, `a` before `b` by id.
    pub(crate) fn relation_reasons_json(&self) -> Value {
        let mut pairs: BTreeMap<(&str, &str), Vec<Reason>> = BTreeMap::new();
        for (holder, other, memories) in self.war.diplomacy().relations.rows() {
            let pair = if holder < other {
                (holder, other)
            } else {
                (other, holder)
            };
            for m in memories.iter().filter(|m| m.weight.abs() >= FELT) {
                fold(pairs.entry(pair).or_default(), m);
            }
        }
        let mut told: Vec<(f32, Value)> = pairs
            .into_iter()
            .map(|((a, b), mut reasons)| {
                reasons.sort_by(|x, y| y.weight.abs().total_cmp(&x.weight.abs()).then(x.kind.cmp(y.kind)));
                let felt = reasons[0].weight.abs();
                let (mut good, mut bad) = (0, 0);
                reasons.retain(|r| {
                    let told = if r.weight > 0.0 { &mut good } else { &mut bad };
                    *told += 1;
                    *told <= REASONS_EACH_WAY
                });
                let rows: Vec<Value> = reasons
                    .iter()
                    .map(|r| {
                        let mut row = json!({ "kind": r.kind, "weight": hundredths(r.weight) });
                        if r.count > 0 {
                            row["count"] = json!(r.count);
                        }
                        row
                    })
                    .collect();
                (felt, json!({ "a": a, "b": b, "reasons": rows }))
            })
            .collect();
        // Stable, so pairs felt alike keep their id order.
        told.sort_by(|x, y| y.0.total_cmp(&x.0));
        told.truncate(REASON_PAIRS);
        Value::Array(told.into_iter().map(|(_, row)| row).collect())
    }

    /// The wars being fought, newest first, then the last few to end.
    pub(crate) fn wars_json(&self) -> Value {
        let mut active: Vec<&War> = self.war.diplomacy().wars.iter().filter(|w| w.active()).collect();
        active.sort_by_key(|w| Reverse((w.started_tick, w.id)));
        active.truncate(ACTIVE_WARS);
        let mut ended: Vec<&War> = self.war.diplomacy().wars.iter().filter(|w| !w.active()).collect();
        ended.sort_by_key(|w| Reverse((w.ended_tick, w.id)));
        ended.truncate(ENDED_WARS);
        let row = |w: &War| {
            let mut row = json!({
                "id": w.id,
                "attacker": w.attacker,
                "defender": w.defender,
                "allies": w.allies,
                "reason": w.reason.name(),
                "started_tick": w.started_tick,
                "score": w.score,
            });
            if let Some(ended) = w.ended_tick {
                row["ended_tick"] = json!(ended);
                row["outcome"] = json!(w.outcome.map(|o| o.name()));
                row["winner"] = json!(w.winner);
                row["towns_ceded"] = json!(w.towns_ceded);
                row["tiles_ceded"] = json!(w.tiles_ceded);
            }
            row
        };
        Value::Array(active.into_iter().chain(ended).map(row).collect())
    }

    /// Tribes whose poor are stirring: `restless`, then `protest` once they have petitioned, then `brink`
    /// when another such day brings the rising. A calmer tribe is left out.
    pub(crate) fn unrest_json(&self) -> Value {
        // The level climbs in steps of a fraction, so a sum can land a hair under the line it reached.
        const SLACK: f32 = 1e-3;
        let mut rows: Vec<(&String, &'static str)> = self
            .tribes
            .lineage_unrest
            .iter()
            .filter_map(|(lineage, &level)| {
                let at = |line: f32| level + SLACK >= line;
                let day = daily_unrest(self, lineage);
                let state = if at(UNREST_THRESHOLD - day) {
                    "brink"
                } else if at(PETITION_AT) {
                    "protest"
                } else if at(PETITION_AT - day) {
                    "restless"
                } else {
                    return None;
                };
                Some((lineage, state))
            })
            .collect();
        rows.sort();
        Value::Array(
            rows.into_iter()
                .map(|(lineage, state)| json!({ "lineage_id": lineage, "state": state }))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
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
}
