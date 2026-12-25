//! What the player is told about how tribes stand: the memories behind an alliance or a feud, the wars
//! being fought and lately over, and the tribes whose poor are close to rising. Read only: nothing in the
//! world reads it, and kinds go out as codes for the client to word.

use super::ports::*;
use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::unrest::{daily_unrest, PETITION_AT, UNREST_THRESHOLD};

/// Memories told for each pair of tribes, of the good and of the bad.
const REASONS_EACH_WAY: usize = 2;
/// Pairs told about, the most strongly felt first.
const REASON_PAIRS: usize = 96;
/// A memory weaker than this is all but forgotten and explains nothing.
const FELT: f32 = 0.04;
const ACTIVE_WARS: usize = 16;
const ENDED_WARS: usize = 6;

/// What a memory is told as. A battle is one event, though its winner and its loser each remember their own.
fn told_as(kind: Impression) -> &'static str {
    match kind {
        Impression::Battle => "battle",
        Impression::Raid => "raid",
        Impression::Other(name) => name,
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

fn fold(into: &mut Vec<Reason>, m: &Recollection) {
    let count = if m.kind == Impression::Raid { m.count } else { 0 };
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

pub(crate) trait Standings: World {
    /// The strongest living memories between each pair of tribes, `a` before `b` by id.
    fn relation_reasons_json(&self) -> Value {
        let mut pairs: BTreeMap<(&str, &str), Vec<Reason>> = BTreeMap::new();
        for (holder, other, m) in self.recollections() {
            let pair = if holder < other {
                (holder, other)
            } else {
                (other, holder)
            };
            if m.weight.abs() >= FELT {
                fold(pairs.entry(pair).or_default(), &m);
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
    fn wars_json(&self) -> Value {
        let mut active: Vec<_> = self.campaigns().filter(|w| w.ended_tick.is_none()).collect();
        active.sort_by_key(|w| Reverse((w.started_tick, w.id)));
        active.truncate(ACTIVE_WARS);
        let mut ended: Vec<_> = self.campaigns().filter(|w| w.ended_tick.is_some()).collect();
        ended.sort_by_key(|w| Reverse((w.ended_tick, w.id)));
        ended.truncate(ENDED_WARS);
        let row = |w: Campaign| {
            let mut row = json!({
                "id": w.id,
                "attacker": w.attacker,
                "defender": w.defender,
                "allies": w.allies,
                "reason": w.reason,
                "started_tick": w.started_tick,
                "score": w.score,
            });
            if let Some(ended) = w.ended_tick {
                row["ended_tick"] = json!(ended);
                row["outcome"] = json!(w.outcome);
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
    fn unrest_json(&self) -> Value {
        // The level climbs in steps of a fraction, so a sum can land a hair under the line it reached.
        const SLACK: f32 = 1e-3;
        let mut rows: Vec<(&String, &'static str)> = self
            .tribes()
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
impl<T: World> Standings for T {}

#[cfg(test)]
#[path = "standing_json_tests.rs"]
mod tests;
