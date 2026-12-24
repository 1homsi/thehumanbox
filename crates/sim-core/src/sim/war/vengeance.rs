//! Vengeance falls on the people who did the killing. When someone dies by another's hand, their partner,
//! parents, children, brothers and sisters keep the loss: whose people did it, and who, if anyone saw. Only a
//! mourner with such a loss can seek vengeance, once for each, and only against that side.
//!
//! A loss is laid to rest when the killer is dead, when the two peoples sign a treaty after it, when the
//! killer's people pay for it, or after a year. So one killing can lead to another, but not for ever.

use std::collections::{BTreeMap, BTreeSet};

use rand::RngExt;
use serde::{Deserialize, Serialize};

use super::relations::MemoryKind;
use crate::intern::Sym;
use crate::organism::organism::Harm;
use crate::sim::cosmos::{DAY_LENGTH, YEAR_LENGTH_TICKS};
use crate::sim::nature::world_events::push_event;
use crate::sim::pace::town_lod::chance;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::lessons::close_kin;
use crate::sim::simulation::Simulation;

/// How long a loss calls for vengeance.
pub const LOSS_LASTS: u64 = YEAR_LENGTH_TICKS;
/// Losses one person carries at once; the oldest goes first.
const LOSSES_EACH: usize = 3;
/// Losses kept in the whole world; the oldest go first.
const LOSSES_KEPT: usize = 512;
/// Tiles within which someone of the dead person's people saw who did it.
const SEEN_WITHIN: f32 = 6.0;
/// What a mourner takes from the health of the killer they come face to face with.
const BLOW: f32 = 0.10;
/// How much worse a mourner thinks of the people who did the killing once they have spoken against them.
const BLAME: f32 = -0.2;
/// How much the tribe as a whole holds against them for it.
const TRIBE_BLAME: f32 = -0.04;
/// What the killer's people pay a mourner to lay a death to rest.
const BLOOD_PRICE: u32 = 3;
/// How often a mourner takes in who is around them, in ticks, and how near those are.
const MEETING_BEAT: u64 = 120;
const FACE_TO_FACE: f32 = 6.0;
/// Of the times the two meet, how many the most forthcoming would offer to pay, or the boldest mourner turn on them.
const PER_MEETING: f32 = 0.5;

/// A close relative killed by someone, as one mourner carries it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loss {
    pub mourner: Sym,
    pub dead: String,
    /// The killer's people.
    pub by: Sym,
    /// The killer, when someone saw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub killer: Option<Sym>,
    pub tick: u64,
}

/// Whom a mourner has found to answer for a loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Answer {
    loss: usize,
    /// The person standing there.
    pub who: usize,
    /// They are the killer, not only one of the killer's people.
    killer: bool,
}

impl Simulation {
    /// `dead` has been killed: when it was by someone's hand, the close family keep it.
    pub(crate) fn record_killing(&mut self, dead: usize, harm: Harm) {
        let now = self.tick_count;
        let dead_id = self.organisms[dead].id;
        self.lay_to_rest_losses_to(dead_id);
        let fallen = &self.organisms[dead];
        if !matches!(harm, Harm::War | Harm::Fight | Harm::Murder) {
            return;
        }
        let Some(killer_id) = fallen.last_blow else {
            return;
        };
        // A killer who fell too, or was put to death for it, leaves nothing to avenge.
        let Some(killer) = self
            .organisms
            .iter()
            .find(|o| o.id == killer_id && o.alive && o.health > 0.0)
        else {
            return;
        };
        let by = killer.lineage_id;
        if by == fallen.lineage_id && harm != Harm::Murder {
            return;
        }
        // Everyone sees who strikes in a battle, and a blow is only put to a murderer who was caught.
        let seen = harm != Harm::Fight
            || self.organisms.iter().any(|o| {
                o.alive
                    && o.id != killer_id
                    && o.lineage_id == fallen.lineage_id
                    && (o.x - fallen.x).abs().max((o.y - fallen.y).abs()) <= SEEN_WITHIN
            });
        let mourners: Vec<Sym> = self
            .organisms
            .iter()
            .filter(|o| {
                o.alive && o.id != killer_id && o.age_stage() != AgeStage::Infant && close_kin(o, fallen)
            })
            .map(|o| o.id)
            .collect();
        let name = fallen.name.clone();
        for mourner in mourners {
            let losses = &mut self.war.diplomacy.losses;
            if losses.iter().filter(|l| l.mourner == mourner).count() >= LOSSES_EACH {
                if let Some(oldest) = losses.iter().position(|l| l.mourner == mourner) {
                    losses.remove(oldest);
                }
            }
            losses.push(Loss {
                mourner,
                dead: name.clone(),
                by,
                killer: seen.then_some(killer_id),
                tick: now,
            });
            self.war.diplomacy.stats.losses += 1;
        }
        let over = self.war.diplomacy.losses.len().saturating_sub(LOSSES_KEPT);
        self.war.diplomacy.losses.drain(..over);
    }

    /// `killer` is dead, of whatever cause: there is nobody left to avenge their victims on.
    pub(crate) fn lay_to_rest_losses_to(&mut self, killer: Sym) {
        self.war.diplomacy.losses.retain(|l| l.killer != Some(killer));
    }

    /// Whether `mourner` still holds a death against `by`.
    fn holds_against(&self, mourner: usize, by: Sym) -> bool {
        let o = &self.organisms[mourner];
        self.war
            .diplomacy
            .losses
            .iter()
            .any(|l| l.mourner == o.id && l.by == by && self.still_mourned(l, o.lineage_id))
    }

    /// Whether a loss still calls for vengeance, for a mourner who belongs to `us`.
    fn still_mourned(&self, loss: &Loss, us: Sym) -> bool {
        let now = self.tick_count;
        now.saturating_sub(loss.tick) < LOSS_LASTS
            && !self.war.treaties.iter().any(|t| {
                t.signed_tick >= loss.tick
                    && t.expires_tick > now
                    && ((t.lineage_a == us && t.lineage_b == loss.by)
                        || (t.lineage_b == us && t.lineage_a == loss.by))
            })
    }

    /// Someone near `mourner` who answers for one of their losses: the killer before any other of the
    /// killer's people, and an old loss before a new one.
    pub(crate) fn who_answers(&self, mourner: usize, near: &[usize]) -> Option<Answer> {
        if self.war.diplomacy.losses.is_empty() {
            return None;
        }
        let me = &self.organisms[mourner];
        if !me.age_stage().can_combat() {
            return None;
        }
        let mine: Vec<(usize, &Loss)> = self
            .war
            .diplomacy
            .losses
            .iter()
            .enumerate()
            .filter(|(_, l)| l.mourner == me.id && self.still_mourned(l, me.lineage_id))
            .collect();
        let find = |killer: bool| {
            mine.iter().find_map(|&(loss, l)| {
                near.iter()
                    .copied()
                    .find(|&k| {
                        let o = &self.organisms[k];
                        o.alive
                            && o.age_stage().can_combat()
                            && if killer {
                                l.killer == Some(o.id)
                            } else {
                                o.lineage_id == l.by && l.by != me.lineage_id
                            }
                    })
                    .map(|who| Answer { loss, who, killer })
            })
        };
        find(true).or_else(|| find(false))
    }

    /// `mourner` has their say, or strikes the killer, and the loss is answered. Gives the name of the dead.
    pub(crate) fn take_vengeance(&mut self, mourner: usize, answer: Answer) -> String {
        let now = self.tick_count;
        let loss = self.war.diplomacy.losses.remove(answer.loss);
        let (me, us) = (self.organisms[mourner].id, self.organisms[mourner].lineage_id);
        let name = self.organisms[mourner].name.clone();
        let foe = self.organisms[answer.who].name.clone();
        self.war.diplomacy.stats.vengeance += 1;
        if loss.by != us {
            self.organisms[mourner].update_attitude(&loss.by, BLAME);
            self.remember(&us, &loss.by, MemoryKind::BattleLost, TRIBE_BLAME);
        }
        if !answer.killer {
            let line = format!(
                "blamed the {} for the death of {}",
                self.tribe_name(&loss.by),
                loss.dead
            );
            push_event(&mut self.events, now, "warfare", &name, &line);
            return loss.dead;
        }
        let them = self.organisms[answer.who].id;
        self.organisms[mourner].org_trust.insert(them.to_string(), -1.0);
        let shielded = self.warded(self.organisms[answer.who].x, self.organisms[answer.who].y);
        if !shielded {
            self.war.diplomacy.stats.vengeance_blows += 1;
            let killer = &mut self.organisms[answer.who];
            killer.health = (killer.health - BLOW).max(0.0);
            killer.struck_by(Harm::Fight, me, now);
            killer.fear_level = (killer.fear_level + 0.15).min(1.0);
        }
        let line = format!("faced {foe}, who killed {}", loss.dead);
        push_event(&mut self.events, now, "warfare", &name, &line);
        loss.dead
    }

    /// Someone near who has lost family to `payer`'s people and can be paid for it.
    pub(crate) fn owed_blood_price(&self, payer: usize, near: &[usize]) -> Option<usize> {
        let us = self.organisms[payer].lineage_id;
        near.iter()
            .copied()
            .find(|&k| self.organisms[k].lineage_id != us && self.holds_against(k, us))
    }

    /// `payer` pays `mourner` for the dead of their family, out of their own savings.
    pub(crate) fn pay_blood_price(&mut self, payer: usize, mourner: usize) -> bool {
        let (who, by) = (self.organisms[mourner].id, self.organisms[payer].lineage_id);
        if self.organisms[payer].wealth < BLOOD_PRICE || !self.holds_against(mourner, by) {
            return false;
        }
        self.organisms[payer].wealth -= BLOOD_PRICE;
        let paid = &mut self.organisms[mourner].wealth;
        *paid = paid.saturating_add(BLOOD_PRICE);
        self.organisms[mourner].update_attitude(&by, -BLAME / 2.0);
        self.war
            .diplomacy
            .losses
            .retain(|l| l.mourner != who || l.by != by);
        self.war.diplomacy.stats.blood_prices += 1;
        let (name, them) = (self.organisms[mourner].name.clone(), self.tribe_name(&by));
        let line = format!("took payment from the {them} for their dead");
        push_event(&mut self.events, self.tick_count, "treaty", &name, &line);
        true
    }

    /// Mourners who have come face to face with someone who answers for their dead: that person may offer to pay,
    /// the friendlier the likelier, and if they do not the mourner may turn on them, the bolder the likelier.
    pub(crate) fn tick_reckonings(&mut self) {
        let times = crate::sim::beat::beats(self.tick_count, MEETING_BEAT, MEETING_BEAT / 2);
        if times == 0 || self.war.diplomacy.losses.is_empty() {
            return;
        }
        let mourners: BTreeSet<Sym> = self.war.diplomacy.losses.iter().map(|l| l.mourner).collect();
        let blamed: BTreeSet<Sym> = self.war.diplomacy.losses.iter().map(|l| l.by).collect();
        let killers: BTreeSet<Sym> = self
            .war
            .diplomacy
            .losses
            .iter()
            .filter_map(|l| l.killer)
            .collect();
        let (mut grieving, mut answering) = (Vec::new(), Vec::new());
        for (i, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            if mourners.contains(&o.id) {
                grieving.push(i);
            }
            if blamed.contains(&o.lineage_id) || killers.contains(&o.id) {
                answering.push(i);
            }
        }
        for mourner in grieving {
            let (x, y) = (self.organisms[mourner].x, self.organisms[mourner].y);
            let near: Vec<usize> = answering
                .iter()
                .copied()
                .filter(|&i| {
                    let o = &self.organisms[i];
                    i != mourner && (o.x - x).abs() + (o.y - y).abs() <= FACE_TO_FACE
                })
                .collect();
            let Some(answer) = self.who_answers(mourner, &near) else {
                continue;
            };
            let pays = self.organisms[answer.who].traits.social_tendency * PER_MEETING;
            let turns = self.organisms[mourner].traits.aggression * PER_MEETING;
            let foreign = self.organisms[answer.who].lineage_id != self.organisms[mourner].lineage_id;
            if self.rng.random::<f32>() < chance(pays, times)
                && foreign
                && self.pay_blood_price(answer.who, mourner)
            {
                self.organisms[answer.who].think("paying for a death our people caused", self.tick_count);
            } else if self.rng.random::<f32>() < chance(turns, times) {
                let dead = self.take_vengeance(mourner, answer);
                self.organisms[mourner].think(&format!("avenging {dead}"), self.tick_count);
            }
        }
    }

    /// Once a day, losses that have cooled, been settled by a treaty or gone to the grave are forgotten.
    pub(crate) fn tick_losses(&mut self) {
        if self.war.diplomacy.losses.is_empty()
            || !crate::sim::beat::lands(self.tick_count, DAY_LENGTH, DAY_LENGTH / 2)
        {
            return;
        }
        let living: BTreeMap<Sym, Sym> = self
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| (o.id, o.lineage_id))
            .collect();
        let losses = std::mem::take(&mut self.war.diplomacy.losses);
        self.war.diplomacy.losses = losses
            .into_iter()
            .filter(|l| {
                living
                    .get(&l.mourner)
                    .is_some_and(|&us| self.still_mourned(l, us))
            })
            .collect();
    }
}

#[cfg(test)]
#[path = "vengeance_tests.rs"]
mod tests;
