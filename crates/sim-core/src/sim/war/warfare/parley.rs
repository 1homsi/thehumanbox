//! War and peace as people declare them. Only a tribe's leader or council can take it to war, and only they or a
//! practised envoy can sign for it. A declaration opens a real war, for a reason and with a front; a peace signed in
//! wartime ends that war on the terms the fighting has earned, and is kept until it runs out.

use super::*;
use crate::sim::culture::tongues::understanding;
use crate::sim::simulation::Simulation;
use crate::sim::war::relations::MemoryKind;
use rand::RngExt;

/// How long a signed peace holds.
const PEACE_LASTS: u64 = 12_000;
/// A leader does not call a people this weary to a new war.
const TOO_WEARY: f32 = 0.35;
/// An overlord lets a vassal go free once it thinks this well of them.
const OVERLORD_CONSENTS: f32 = 0.2;
/// The chance that terms are followed between peoples who share no word.
const FOLLOWED: f32 = 0.4;

impl Simulation {
    /// Whether this person leads their tribe or sits on its council.
    pub(crate) fn rules_tribe(&self, idx: usize) -> bool {
        let o = &self.organisms[idx];
        o.is_leader
            || self
                .tribes
                .governments
                .get(o.lineage_id.as_str())
                .is_some_and(|g| {
                    g.leader_id.as_deref() == Some(o.id.as_str()) || g.council_ids.iter().any(|c| *c == o.id)
                })
    }

    /// Whether this person can put the tribe's name to a treaty: its rulers, and a statesman who has carried the
    /// tribe's word abroad.
    pub(crate) fn speaks_for_tribe(&self, idx: usize) -> bool {
        let o = &self.organisms[idx];
        self.rules_tribe(idx)
            || (matches!(o.specialty.as_deref(), Some("politician" | "lawyer"))
                && o.discoveries.contains("envoys")
                && self.tribes.governments.contains_key(o.lineage_id.as_str()))
    }

    fn overlord_of(&self, vassal: &str) -> Option<&Treaty> {
        let now = self.tick_count;
        self.war
            .treaties
            .iter()
            .find(|t| t.kind == TreatyKind::Vassalage && t.lineage_a == vassal && t.expires_tick > now)
    }

    /// `idx` takes their tribe to war with `them`. Gives the number of treaties broken, or why it cannot be.
    pub(crate) fn proclaim_war(&mut self, idx: usize, them: &str) -> Result<usize, &'static str> {
        if !self.rules_tribe(idx) {
            return Err("war is for the leader and the council to declare");
        }
        let now = self.tick_count;
        let us = self.organisms[idx].lineage_id;
        if self.same_side(&us, them) {
            return Err("they are our own people");
        }
        let at_war = self.lineages_at_war();
        if at_war.contains(us.as_str()) || at_war.contains(them) {
            return Err("there is a war on already");
        }
        if self.living_of(&us).len() < BORDER_WAR_MIN_POP || self.living_of(them).len() < BORDER_WAR_MIN_POP {
            return Err("too few people for a war");
        }
        if self.war_weariness(&us) >= TOO_WEARY {
            return Err("our people are too weary for another war");
        }
        // A signed peace is kept until it runs out. If rulers could break one, each broken peace would be the next
        // war's reason and two tribes would never be done. Only a vassal breaks its bond, to be free.
        let rises = self.overlord_of(&us).is_some_and(|t| t.lineage_b == *them);
        if !rises && has_active_treaty(&self.war.treaties, &us, them, now) {
            return Err("we have given our word to keep the peace");
        }
        if self.tribe_opinion(&us, them) > BORDER_WAR_ATTITUDE_THRESHOLD {
            return Err("our people have no quarrel with them");
        }
        let facts = self.tribe_facts();
        let (Some(ours), Some(theirs)) = (facts.get(us.as_str()), facts.get(them)) else {
            return Err("there is nobody to fight");
        };
        let (from, to) = (ours.centre, theirs.centre);
        if (from.0 - to.0).abs().max((from.1 - to.1).abs()) > super::coalitions::ALLY_REACH {
            return Err("they are too far away to fight");
        }
        let reason = if rises {
            Some(CasusBelli::Independence)
        } else {
            WarMinds {
                relations: &self.war.diplomacy.relations,
                facts: &facts,
                sides: &self.war.diplomacy.nation_of,
                at_war: &at_war,
            }
            .casus(&us, them, false)
        };
        let Some(reason) = reason else {
            return Err("there is nothing to fight them over");
        };
        let broken = declare_hostilities(
            &mut self.war.treaties,
            &mut self.organisms,
            &us,
            them,
            now,
            BORDER_WAR_ATTITUDE_THRESHOLD,
        );
        if broken > 0 {
            self.remember(them, &us, MemoryKind::Betrayal, -0.4);
        }
        self.war.diplomacy.stats.wars_proclaimed += 1;
        self.declare_war(&us, them, reason, [(from.0 + to.0) / 2, (from.1 + to.1) / 2]);
        Ok(broken)
    }

    /// `idx` signs a peace with `them`. A war between the two ends on terms that fit its score; an ally may leave
    /// the war by itself. A vassal goes free only when its overlord agrees. The less the two understand of each other,
    /// the likelier that nothing is agreed.
    pub(crate) fn conclude_peace(&mut self, idx: usize, them: &str) -> Result<(), &'static str> {
        if !self.speaks_for_tribe(idx) {
            return Err("treaties are for the leader, the council and envoys to sign");
        }
        let now = self.tick_count;
        let us = self.organisms[idx].lineage_id;
        if has_active_battle_between(&self.war.battles, &us, them) {
            return Err("cannot sign a treaty while our peoples are still fighting");
        }
        let war = self
            .war
            .diplomacy
            .wars
            .iter()
            .position(|w| w.active() && w.opposes(&us, them));
        if let Some(wi) = war {
            if !self.war.diplomacy.wars[wi].between(&us, them) {
                let war = &self.war.diplomacy.wars[wi];
                let engaged = self.engaged_lineages();
                if war
                    .allies
                    .iter()
                    .chain(&war.attacker_allies)
                    .any(|l| (*l == us || l == them) && engaged.contains(l))
                {
                    return Err("an ally cannot leave the war in the middle of a battle");
                }
            }
        } else if let Some(t) = self.war.treaties.iter().find(|t| {
            t.expires_tick > now
                && ((t.lineage_a == us && t.lineage_b == *them)
                    || (t.lineage_a == *them && t.lineage_b == us))
        }) {
            match t.kind {
                TreatyKind::NonAggression => {}
                TreatyKind::Vassalage => {
                    if self.tribe_opinion(&t.lineage_b, &t.lineage_a) < OVERLORD_CONSENTS {
                        return Err("the overlord will not let the vassal go");
                    }
                }
                TreatyKind::Alliance | TreatyKind::Defensive | TreatyKind::Trade => {
                    return Err("our peoples are bound by a better treaty");
                }
            }
        }
        // Peoples who cannot follow each other's words often fail to agree on terms.
        let clear = understanding(self, &us, them);
        self.war.diplomacy.stats.peace_talks += 1;
        if self.rng.random::<f32>() >= FOLLOWED + (1.0 - FOLLOWED) * clear {
            self.war.diplomacy.stats.peace_talks_failed += 1;
            return Err("they do not follow our terms, and we do not follow theirs");
        }
        if let Some(wi) = war {
            self.war.diplomacy.stats.wars_ended_by_signing += 1;
            if self.war.diplomacy.wars[wi].between(&us, them) {
                let winner = self.leader_by_score(wi);
                self.end_war(wi, winner);
                return Ok(());
            }
            let war = &mut self.war.diplomacy.wars[wi];
            let leaving = |l: &String| *l == us || l == them;
            war.allies.retain(|l| !leaving(l));
            war.attacker_allies.retain(|l| !leaving(l));
        }
        let signed = establish_treaty(
            &mut self.war.treaties,
            &mut self.organisms,
            &us,
            them,
            TreatyKind::NonAggression,
            now,
            now.saturating_add(PEACE_LASTS),
        );
        if signed {
            Ok(())
        } else {
            Err("unable to formalize the treaty")
        }
    }

    /// Whether the two who began a war have signed a treaty since: a marriage, an alliance or a leader's peace.
    pub(crate) fn treaty_since(&self, war: &War) -> bool {
        self.war.treaties.iter().any(|t| {
            t.signed_tick >= war.started_tick
                && t.expires_tick > self.tick_count
                && war.between(&t.lineage_a, &t.lineage_b)
        })
    }

    /// Whether that treaty binds them closer than the peace a war ends with, which would then undo it. A wedding's
    /// short peace does not: it is drawn out to the length of any other.
    pub(crate) fn closer_treaty_since(&self, war: &War) -> bool {
        self.war.treaties.iter().any(|t| {
            t.signed_tick >= war.started_tick
                && t.expires_tick > self.tick_count
                && t.kind != TreatyKind::NonAggression
                && war.between(&t.lineage_a, &t.lineage_b)
        })
    }
}

#[cfg(test)]
#[path = "parley_tests.rs"]
mod tests;
