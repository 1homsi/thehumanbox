//! Who stands on which side of a war. Members of one nation and sworn allies are called by whichever side they
//! are bound to, the attacker's as well as the defender's. Each weighs the call for itself: what it thinks of
//! both sides, how weary it is and what the war is about. One that will not come loses standing with the tribe
//! that called, once in a war.

use super::*;
use std::collections::{BTreeMap, BTreeSet};

use crate::sim::simulation::Simulation;
use crate::sim::war::relations::MemoryKind;

/// Most tribes that march beside each side.
const MAX_ALLIES: usize = 2;
/// How far (in tiles) a tribe marches to a friend's war.
pub(crate) const ALLY_REACH: i32 = 90;
/// A tribe answers a call it wants at least this much.
const WILLING: f32 = 0.2;
/// What being called binds a tribe by: more within a nation than between sworn allies.
const NATION_BOND: f32 = 0.3;
const SWORN_BOND: f32 = 0.15;
/// How much standing a tribe loses with a friend whose call it refuses.
const REFUSED: f32 = -0.08;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Attack,
    Defend,
}

/// How much more, or less, a tribe wants to come because of what the war is about.
fn cause(side: Side, reason: CasusBelli, same_faith: bool) -> f32 {
    if side == Side::Defend {
        return 0.2;
    }
    match reason {
        CasusBelli::Independence | CasusBelli::Revenge => 0.1,
        CasusBelli::Land | CasusBelli::Water | CasusBelli::Succession => 0.0,
        CasusBelli::Faith => {
            if same_faith {
                0.15
            } else {
                -0.1
            }
        }
        CasusBelli::Ambition => -0.15,
    }
}

impl War {
    pub fn attack_side(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.attacker.as_str()).chain(self.attacker_allies.iter().map(String::as_str))
    }

    pub fn defence_side(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.defender.as_str()).chain(self.allies.iter().map(String::as_str))
    }

    /// Whether the tribe is in the war at all, on either side.
    pub fn fights(&self, lineage: &str) -> bool {
        self.attack_side()
            .chain(self.defence_side())
            .any(|l| l == lineage)
    }

    /// Whether the two stand on opposite sides, as the first in the quarrel or as allies.
    pub fn opposes(&self, a: &str, b: &str) -> bool {
        self.foes().any(|(x, y)| (x == a && y == b) || (x == b && y == a))
    }

    /// Every pair that stands against each other: one of the attacking side, one of the defending.
    pub fn foes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.attack_side()
            .flat_map(move |a| self.defence_side().map(move |d| (a, d)))
    }

    /// Whether the tribe was on the side that won.
    pub fn won_by(&self, lineage: &str) -> bool {
        match self.winner.as_deref() {
            Some(w) if w == self.attacker => self.attack_side().any(|l| l == lineage),
            Some(w) if w == self.defender => self.defence_side().any(|l| l == lineage),
            _ => false,
        }
    }
}

impl Simulation {
    /// Both sides of a war call on their friends before a battle.
    pub(crate) fn join_allies(&mut self, battle: &mut Battle, wi: usize) {
        self.call_allies(battle, wi, Side::Defend);
        self.call_allies(battle, wi, Side::Attack);
    }

    /// What `a` as a whole thinks of `b`.
    pub(crate) fn tribe_opinion(&self, a: &str, b: &str) -> f32 {
        let mood = tribe_mood(&self.organisms, &self.living_of(a))
            .get(b)
            .copied()
            .unwrap_or(0.0);
        self.opinion_with_mood(a, b, mood)
    }

    /// What binds `ally` to come when `lead` calls. A defensive pact does not cover an attack.
    fn bond(&self, ally: &str, lead: &str, side: Side) -> Option<f32> {
        if self.same_side(ally, lead) {
            return Some(NATION_BOND);
        }
        let now = self.tick_count;
        self.war
            .treaties
            .iter()
            .any(|t| {
                t.signed_tick <= now
                    && t.expires_tick > now
                    && (t.kind == TreatyKind::Alliance
                        || (t.kind == TreatyKind::Defensive && side == Side::Defend))
                    && ((t.lineage_a == ally && t.lineage_b == lead)
                        || (t.lineage_a == lead && t.lineage_b == ally))
            })
            .then_some(SWORN_BOND)
    }

    fn call_allies(&mut self, battle: &mut Battle, wi: usize, side: Side) {
        let (Some(a), Some(d)) = (
            battle.attackers.first().cloned(),
            battle.defenders.first().cloned(),
        ) else {
            return;
        };
        let (lead, foe) = match side {
            Side::Attack => (a, d),
            Side::Defend => (d, a),
        };
        let against = match side {
            Side::Attack => battle.defenders.clone(),
            Side::Defend => battle.attackers.clone(),
        };
        let war = self.war.diplomacy.wars[wi].clone();
        let now = self.tick_count;
        let front = battle.location;
        let mut busy = self.engaged_lineages();
        busy.extend(
            self.war
                .diplomacy
                .wars
                .iter()
                .filter(|w| w.active() && w.id != war.id)
                .flat_map(|w| w.attack_side().chain(w.defence_side()).map(str::to_string)),
        );
        busy.extend(battle.attackers.iter().chain(&battle.defenders).cloned());
        let mut pops: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            pops.entry(o.lineage_id.to_string()).or_default().push(i);
        }
        let faiths = (war.reason == CasusBelli::Faith && side == Side::Attack).then(|| self.tribe_facts());
        let faith = |l: &str| {
            faiths
                .as_ref()
                .and_then(|f| f.get(l))
                .and_then(|f| f.faith.as_ref())
                .map(|f| f.0.clone())
        };
        let mut called: Vec<(f32, String)> = Vec::new();
        for (l, members) in &pops {
            if members.len() < RAID_MIN_POP
                || busy.contains(l)
                || war
                    .foes()
                    .any(|(x, y)| (x == lead && y == l) || (y == lead && x == l))
                // Nobody fights a friend, or someone they have signed with, on any part of the other side.
                || against.iter().any(|e| {
                    self.bond(l, e, Side::Defend).is_some() || has_active_treaty(&self.war.treaties, l, e, now)
                })
            {
                continue;
            }
            let Some(bond) = self.bond(l, &lead, side) else {
                continue;
            };
            let (cx, cy) = lineage_centroid(&self.organisms, l);
            if (cx - front.0).abs().max((cy - front.1).abs()) > ALLY_REACH {
                continue;
            }
            let same_faith = faith(l).is_some_and(|f| Some(f) == faith(&lead));
            let will = bond
                + cause(side, war.reason, same_faith)
                + 0.5 * (self.tribe_opinion(l, &lead) - self.tribe_opinion(l, &foe))
                - self.war_weariness(l);
            called.push((will, l.clone()));
        }
        called.sort_by(|x, y| y.0.total_cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
        let mut joined = 0usize;
        for (will, ally) in called {
            if will < WILLING {
                self.refuse_call(wi, &ally, &lead);
            } else if joined < MAX_ALLIES && self.march_beside(battle, wi, side, &ally, &pops[&ally]) {
                joined += 1;
            }
        }
    }

    /// `ally` will not come. `lead` holds it against them, once in a war.
    fn refuse_call(&mut self, wi: usize, ally: &str, lead: &str) {
        let war = &mut self.war.diplomacy.wars[wi];
        if war.refused.iter().any(|l| l == ally) {
            return;
        }
        war.refused.push(ally.to_string());
        self.remember(lead, ally, MemoryKind::Aid, REFUSED);
        self.war.diplomacy.stats.calls_refused += 1;
        let (who, whom) = (self.tribe_name(ally), self.tribe_name(lead));
        push_event(
            &mut self.events,
            self.tick_count,
            "warfare",
            &who,
            &format!("did not answer the {whom}'s call to war"),
        );
    }

    fn march_beside(
        &mut self,
        battle: &mut Battle,
        wi: usize,
        side: Side,
        ally: &str,
        members: &[usize],
    ) -> bool {
        let n = (2 + members.len() / 12).min(5);
        let index: HashMap<String, Vec<usize>> = [(ally.to_string(), members.to_vec())].into_iter().collect();
        let fighters = pick_combatants(&self.organisms, &index, ally, n, battle.location, &mut self.rng);
        if fighters.is_empty() {
            return false;
        }
        let war = &mut self.war.diplomacy.wars[wi];
        let (lead, foe, allies) = match side {
            Side::Attack => {
                battle.initial_a += fighters.len() as u32;
                battle.attacker_orgs.extend(fighters);
                battle.attackers.push(ally.to_string());
                self.war.diplomacy.stats.attack_allies_joined += 1;
                (&war.attacker, &war.defender, &mut war.attacker_allies)
            }
            Side::Defend => {
                battle.initial_d += fighters.len() as u32;
                battle.defender_orgs.extend(fighters);
                battle.defenders.push(ally.to_string());
                self.war.diplomacy.stats.allies_joined += 1;
                (&war.defender, &war.attacker, &mut war.allies)
            }
        };
        let (lead, foe) = (lead.clone(), foe.clone());
        if !allies.iter().any(|l| l == ally) {
            allies.push(ally.to_string());
        }
        self.remember(&lead, ally, MemoryKind::Aid, 0.2);
        let line = format!(
            "\u{1F6E1}\u{FE0F} The {} marched to the aid of the {} against the {}.",
            self.tribe_name(ally),
            self.tribe_name(&lead),
            self.tribe_name(&foe)
        );
        self.headline(line);
        true
    }

    /// When a war is over it is over for everyone who fought in it: allies sign with the other side too.
    pub(crate) fn allies_make_peace(&mut self, war: &War, until: u64) {
        let now = self.tick_count;
        let living: BTreeSet<&str> = self
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| o.lineage_id.as_str())
            .collect();
        let pairs: Vec<(&str, &str)> = war
            .foes()
            .filter(|&(a, d)| !war.between(a, d) && living.contains(a) && living.contains(d))
            .filter(|&(a, d)| !self.same_side(a, d) && !has_active_treaty(&self.war.treaties, a, d, now))
            .collect();
        for (a, d) in pairs {
            establish_treaty(
                &mut self.war.treaties,
                &mut self.organisms,
                a,
                d,
                TreatyKind::NonAggression,
                now,
                until,
            );
        }
    }
}

#[cfg(test)]
#[path = "coalitions_tests.rs"]
mod tests;
