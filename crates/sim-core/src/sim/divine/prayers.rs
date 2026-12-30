//! Tribes pray to the player. Every so often each tribe looks at what is
//! hurting it most (hunger, thirst, sickness, beasts at the door, drought,
//! dwindling numbers) and asks the gods for help. A power that meets the
//! need near the tribe answers the prayer: the tribe gives thanks and its
//! faith grows. A prayer left unanswered leaves the tribe feeling forsaken.
use super::ports::*;
use crate::math::DetMath;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How often tribes look at their needs.
pub const PRAYER_CHECK_TICKS: u64 = 300;
/// How long the gods have to answer before the tribe gives up.
pub const PRAYER_LIFETIME: u64 = 1800;
/// Quiet time after a prayer is answered or forsaken.
pub const PRAYER_COOLDOWN: u64 = 900;
/// How close to the praying tribe a power must land to answer it.
pub const ANSWER_RADIUS: f32 = 22.0;
/// How long an answered prayer's blessing lasts.
pub const BLESSING_TICKS: u64 = 2400;
/// How long a forsaken tribe despairs.
pub const DESPAIR_TICKS: u64 = 1800;
/// A tribe stuck in one era this long asks for wisdom.
pub const STALLED_ERA_TICKS: u64 = 7200;
/// At or below this faith a tribe has given up on its gods.
pub const LOST_FAITH: i32 = -6;
/// Faith stays within these bounds.
const FAITH_RANGE: (i32, i32) = (-10, 30);
/// The most faith a tribe gains from help it never asked for.
const GIFT_FAITH: i32 = 3;
/// Quiet time between unasked gifts counting towards a tribe's faith.
const GIFT_COOLDOWN: u64 = 600;
/// Blessings and despair act on people at this cadence.
const MOOD_TICKS: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrayerKind {
    Hunger,
    Thirst,
    Sickness,
    Danger,
    Rain,
    Children,
    Peace,
    Knowledge,
    Shelter,
    Fire,
}

impl PrayerKind {
    pub fn name(self) -> &'static str {
        match self {
            PrayerKind::Hunger => "hunger",
            PrayerKind::Thirst => "thirst",
            PrayerKind::Sickness => "sickness",
            PrayerKind::Danger => "danger",
            PrayerKind::Rain => "rain",
            PrayerKind::Children => "children",
            PrayerKind::Peace => "peace",
            PrayerKind::Knowledge => "knowledge",
            PrayerKind::Shelter => "shelter",
            PrayerKind::Fire => "fire",
        }
    }

    /// What the tribe asks for, as it reads in the event log.
    fn plea(self) -> &'static str {
        match self {
            PrayerKind::Hunger => "pray for food",
            PrayerKind::Thirst => "pray for clean water",
            PrayerKind::Sickness => "pray for their sick",
            PrayerKind::Danger => "pray to be saved from the beasts",
            PrayerKind::Rain => "pray for rain",
            PrayerKind::Children => "pray for children",
            PrayerKind::Peace => "pray for the war to end",
            PrayerKind::Knowledge => "pray for wisdom",
            PrayerKind::Shelter => "pray for shelter from the cold",
            PrayerKind::Fire => "beg the gods to put out the fire",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Prayer {
    pub id: u32,
    pub lineage: crate::intern::Sym,
    pub kind: PrayerKind,
    pub x: i32,
    pub y: i32,
    pub created: u64,
    pub expires: u64,
}

/// Prayers, faith and cooldowns, saved with the world.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrayerState {
    pub active: Vec<Prayer>,
    pub next_id: u32,
    /// Answered prayers minus forsaken ones, per lineage.
    pub faith: BTreeMap<String, i32>,
    pub quiet_until: BTreeMap<String, u64>,
    pub answered: u32,
    pub forsaken: u32,
    /// Tribes living under an answered prayer's blessing, until a tick.
    pub blessed_until: BTreeMap<String, u64>,
    /// Tribes despairing after a forsaken prayer, until a tick.
    pub despair_until: BTreeMap<String, u64>,
    /// The era each tribe was last seen in, and since when.
    pub era_since: BTreeMap<String, (u8, u64)>,
    /// Earliest tick an unasked gift may again raise a tribe's faith.
    pub gift_quiet_until: BTreeMap<String, u64>,
    /// Most recent divine encounters per tribe, newest first.
    pub encounters: BTreeMap<String, Vec<(u64, String)>>,
}

#[derive(Default)]
struct Needs {
    people: usize,
    x: f32,
    y: f32,
    hungry: usize,
    thirsty: usize,
    sick: usize,
}

pub(crate) trait PrayersRules: World {
    fn tribe_name(&self, lineage: &str) -> String {
        self.name_of(lineage).unwrap_or_else(|| "a tribe".to_string())
    }

    fn tick_prayers(&mut self) {
        let now = self.now();
        self.settle_rain_prayers(now);
        self.settle_fire_prayers(now);
        self.expire_prayers(now);
        if crate::sim::beat::falls(now, MOOD_TICKS) {
            self.tick_blessings(now);
            self.gather_to_pray();
        }
        if !crate::sim::beat::falls(now, PRAYER_CHECK_TICKS) {
            return;
        }
        let mut needs: BTreeMap<String, Needs> = BTreeMap::new();
        for o in self
            .people()
            .iter()
            .filter(|o| o.alive() && !o.lineage_id().is_empty())
        {
            let n = needs.entry(o.lineage_id().to_string()).or_default();
            n.people += 1;
            n.x += o.x();
            n.y += o.y();
            n.hungry += usize::from(o.energy() < 0.45);
            n.thirsty += usize::from(o.hydration() < 0.35);
            n.sick += usize::from(o.infection() > 0.3 || o.diseased());
        }
        for (lineage, n) in needs {
            if self.divine().prayers.active.iter().any(|p| p.lineage == lineage)
                || self
                    .divine()
                    .prayers
                    .quiet_until
                    .get(&lineage)
                    .is_some_and(|&t| now < t)
            {
                continue;
            }
            // A tribe that has lost faith rarely bothers praying; only real
            // desperation brings it to its knees.
            if self
                .divine()
                .prayers
                .faith
                .get(&lineage)
                .is_some_and(|&f| f <= LOST_FAITH)
                && self.roll() >= 0.1
            {
                continue;
            }
            let (cx, cy) = (n.x / n.people as f32, n.y / n.people as f32);
            let share = |k: usize| k as f32 / n.people as f32;
            let beasts = self
                .beasts()
                .iter()
                .filter(|a| {
                    a.alive() && !a.sleeping() && a.hostile() && (a.x() - cx).det_hypot(a.y() - cy) < 16.0
                })
                .map(|a| if a.monster() { 3 } else { 1 })
                .sum::<u32>();
            let mut best: Option<(f32, PrayerKind)> = None;
            let mut consider = |score: f32, kind: PrayerKind| {
                if score > 0.0 && best.is_none_or(|(s, _)| score > s) {
                    best = Some((score, kind));
                }
            };
            let fires = self.fires_near(cx as i32, cy as i32);
            consider(
                if fires >= 3 {
                    (1.1 + fires as f32 * 0.02).min(1.5)
                } else {
                    0.0
                },
                PrayerKind::Fire,
            );
            consider(
                if beasts >= 3 {
                    1.0 + beasts as f32 * 0.1
                } else {
                    0.0
                },
                PrayerKind::Danger,
            );
            consider((share(n.sick) - 0.25).max(0.0) * 3.0, PrayerKind::Sickness);
            consider((share(n.thirsty) - 0.3).max(0.0) * 2.5, PrayerKind::Thirst);
            consider((share(n.hungry) - 0.2).max(0.0) * 2.5, PrayerKind::Hunger);
            let at_war = self.battles().iter().any(|b| b.ongoing() && b.involves(&lineage));
            consider(if at_war { 0.9 } else { 0.0 }, PrayerKind::Peace);
            let era = self.age_code(&lineage);
            let since = match self.divine().prayers.era_since.get(&lineage) {
                Some(&(seen, since)) if seen == era => since,
                _ => {
                    self.divine_mut()
                        .prayers
                        .era_since
                        .insert(lineage.clone(), (era, now));
                    now
                }
            };
            consider(
                if now.saturating_sub(since) >= STALLED_ERA_TICKS {
                    0.25
                } else {
                    0.0
                },
                PrayerKind::Knowledge,
            );
            // In the cold, a tribe sleeping in the open asks for roofs.
            if self.season() == "scarcity" {
                let room = self.shelter_room(&lineage, cx, cy);
                if (room as f32) < n.people as f32 * 0.6 {
                    consider(if self.hard_winter() { 0.7 } else { 0.35 }, PrayerKind::Shelter);
                }
            }
            let raining = self.raining();
            consider(
                if self.drought() && !raining { 0.4 } else { 0.0 },
                PrayerKind::Rain,
            );
            consider(if n.people <= 4 { 0.3 } else { 0.0 }, PrayerKind::Children);
            let Some((_, kind)) = best else { continue };
            let id = self.divine().prayers.next_id;
            self.divine_mut().prayers.next_id = id.wrapping_add(1);
            self.divine_mut().prayers.active.push(Prayer {
                id,
                lineage: lineage.clone().into(),
                kind,
                x: cx.round() as i32,
                y: cy.round() as i32,
                created: now,
                expires: now + PRAYER_LIFETIME,
            });
            let name = self.tribe_name(&lineage);
            let message = self.voice_prayer(&lineage, kind);
            self.event("prayer", &name, &message);
        }
    }

    /// A community with a history of interventions chooses a living
    /// spokesperson. Technology changes how the message reaches the player.
    fn voice_prayer(&mut self, lineage: &str, kind: PrayerKind) -> String {
        let advanced = self.advanced(lineage);
        let encounters = self.divine().prayers.encounters.get(lineage);
        let harm = encounters
            .into_iter()
            .flatten()
            .filter(|(_, k)| k == "harm")
            .count();
        if !advanced && encounters.is_none_or(|e| e.len() < 2) {
            return kind.plea().into();
        }
        let now = self.now();
        let Some((idx, speaker)) = self
            .people_mut()
            .iter_mut()
            .enumerate()
            .filter(|(_, o)| o.alive() && o.lineage_id().as_str() == lineage && (o.adult() || o.elder()))
            .max_by_key(|(_, o)| (o.priest(), (o.piety() * 100.) as i32))
        else {
            return kind.plea().into();
        };
        let voice = if advanced {
            "transmission"
        } else if harm >= 2 {
            "warning"
        } else {
            "prophecy"
        };
        if speaker.voice(format!("voice:{voice}")) {
            let period = if harm >= 2 {
                "Years of Ash"
            } else if advanced {
                "First Contact"
            } else {
                "Years of Signs"
            };
            let detail = format!("{} began the {period} with a {voice}", speaker.name());
            speaker.learned(now, detail.clone());
            let who = speaker.name().to_owned();
            self.event("milestone", &who, &detail);
        }
        let speaker = &mut self.people_mut()[idx];
        speaker.think(
            if harm >= 2 {
                "we must prepare for another calamity"
            } else {
                "speaking for my people"
            },
            now,
        );
        format!("{} sends a {voice}: {}", speaker.name(), kind.plea())
    }

    /// Burning tiles within reach of a tribe's camp.
    fn fires_near(&self, cx: i32, cy: i32) -> usize {
        let mut fires = 0;
        for y in cy - 12..=cy + 12 {
            for x in cx - 12..=cx + 12 {
                if self.tile(x, y) == crate::world::tiles::Tile::Fire {
                    fires += 1;
                }
            }
        }
        fires
    }

    /// A fire that burns out by itself settles the prayer to put it out.
    fn settle_fire_prayers(&mut self, now: u64) {
        let out: Vec<usize> = self
            .divine()
            .prayers
            .active
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == PrayerKind::Fire && self.fires_near(p.x, p.y) == 0)
            .map(|(i, _)| i)
            .collect();
        for i in out.into_iter().rev() {
            let p = self.divine_mut().prayers.active.remove(i);
            self.divine_mut()
                .prayers
                .quiet_until
                .insert(p.lineage.to_string(), now + PRAYER_COOLDOWN);
        }
    }

    /// When rain comes by itself, prayers for rain are settled: nobody
    /// was forsaken, but the gods earned no thanks either.
    fn settle_rain_prayers(&mut self, now: u64) {
        let rained = self.raining() || !self.drought();
        if !rained
            || !self
                .divine()
                .prayers
                .active
                .iter()
                .any(|p| p.kind == PrayerKind::Rain)
        {
            return;
        }
        let settled: Vec<String> = self
            .divine()
            .prayers
            .active
            .iter()
            .filter(|p| p.kind == PrayerKind::Rain)
            .map(|p| p.lineage.to_string())
            .collect();
        self.divine_mut()
            .prayers
            .active
            .retain(|p| p.kind != PrayerKind::Rain);
        for lineage in settled {
            self.divine_mut()
                .prayers
                .quiet_until
                .insert(lineage, now + PRAYER_COOLDOWN);
        }
        self.event("weather", "the sky", "the rains came by themselves");
    }

    fn expire_prayers(&mut self, now: u64) {
        if !self
            .divine()
            .prayers
            .active
            .iter()
            .any(|p| now >= p.expires || !self.lineage_alive(&p.lineage))
        {
            return;
        }
        let (lapsed, kept): (Vec<Prayer>, Vec<Prayer>) =
            std::mem::take(&mut self.divine_mut().prayers.active)
                .into_iter()
                .partition(|p| now >= p.expires || !self.lineage_alive(&p.lineage));
        self.divine_mut().prayers.active = kept;
        for p in lapsed {
            if !self.lineage_alive(&p.lineage) {
                continue;
            }
            self.divine_mut().prayers.forsaken += 1;
            let weight = self.divine().boons.of(&p.lineage).prayer_weight();
            self.adjust_faith(&p.lineage, -weight, "forsaken");
            self.divine_mut()
                .prayers
                .quiet_until
                .insert(p.lineage.to_string(), now + PRAYER_COOLDOWN);
            self.divine_mut()
                .prayers
                .despair_until
                .insert(p.lineage.to_string(), now + DESPAIR_TICKS);
            self.divine_mut().prayers.blessed_until.remove(p.lineage.as_str());
            for o in self
                .people_mut()
                .iter_mut()
                .filter(|o| o.alive() && o.lineage_id() == p.lineage)
            {
                o.set_hope((o.hope() - 0.2).max(0.0));
                o.set_gratitude((o.gratitude() - 0.1).max(0.0));
                o.set_piety((o.piety() - 0.05).max(0.0));
                o.think("the gods did not answer us", now);
            }
            let name = self.tribe_name(&p.lineage);
            self.event("forsaken", &name, "feel forsaken by the gods");
        }
    }

    /// Blessed tribes heal and stay fed; despairing tribes tire and lose
    /// heart. Both are gentle, lasting nudges rather than miracles.
    fn tick_blessings(&mut self, now: u64) {
        self.divine_mut()
            .prayers
            .blessed_until
            .retain(|_, &mut until| now < until);
        self.divine_mut()
            .prayers
            .despair_until
            .retain(|_, &mut until| now < until);
        if self.divine().prayers.blessed_until.is_empty() && self.divine().prayers.despair_until.is_empty() {
            return;
        }
        let (divine, people) = self.blessings();
        for o in people.iter_mut().filter(|o| o.alive()) {
            if divine.prayers.blessed_until.contains_key(o.lineage_id().as_str()) {
                o.set_health((o.health() + 0.03).min(1.0));
                o.set_energy((o.energy() + 0.02).min(1.0));
                o.fade(0.9);
                o.set_hope(o.hope().max(0.6));
            } else if divine.prayers.despair_until.contains_key(o.lineage_id().as_str()) {
                o.set_energy((o.energy() - 0.015).max(0.1));
                o.set_hope((o.hope() - 0.02).max(0.0));
            }
        }
    }

    /// The gods' standing across the world: answered prayers minus
    /// forsaken ones.
    fn prayers_faith_total(&self) -> i32 {
        self.divine().prayers.faith.values().sum()
    }

    /// While a tribe prays, some of its people drift to where the prayer
    /// was raised and gather there. It is a soft pull: hunger, thirst or
    /// danger still win, and nobody abandons a journey for it.
    fn gather_to_pray(&mut self) {
        if self.divine().prayers.active.is_empty() {
            return;
        }
        let spots: Vec<(crate::intern::Sym, i32, i32)> = self
            .divine()
            .prayers
            .active
            .iter()
            .map(|p| (p.lineage, p.x, p.y))
            .collect();
        for (lineage, x, y) in spots {
            for i in 0..self.people().len() {
                let o = &self.people()[i];
                if !o.alive() || o.lineage_id() != lineage || o.travelling() {
                    continue;
                }
                let d = (o.x() - x as f32).det_hypot(o.y() - y as f32);
                if !(3.0..=25.0).contains(&d) || o.energy() < 0.5 || o.hydration() < 0.5 {
                    continue;
                }
                if self.roll() < 0.3 {
                    let jx = self.offset();
                    let jy = self.offset();
                    self.people_mut()[i].wander(x + jx, y + jy);
                }
            }
        }
    }

    /// Help nobody asked for still counts: a tribe that feels the gods'
    /// kindness unprompted grows a little more faithful, which is how a
    /// tribe that lost its faith is won back.
    fn unasked_gifts(&mut self, kinds: &[PrayerKind], at: Option<(f32, f32)>, answered: &[String]) {
        let Some((x, y)) = at else { return };
        let gift = kinds.iter().any(|k| {
            matches!(
                k,
                PrayerKind::Hunger | PrayerKind::Thirst | PrayerKind::Sickness | PrayerKind::Knowledge
            )
        });
        if !gift {
            return;
        }
        let now = self.now();
        let near: Vec<String> = self
            .camps()
            .filter(|(lid, a)| {
                let (cx, cy) = a.at;
                a.population > 0
                    && (cx as f32 - x).det_hypot(cy as f32 - y) <= ANSWER_RADIUS
                    && !answered.iter().any(|a| **lid == *a)
                    && !self.divine().prayers.active.iter().any(|p| &p.lineage == *lid)
                    && self
                        .divine()
                        .prayers
                        .gift_quiet_until
                        .get(lid.as_str())
                        .is_none_or(|&t| now >= t)
            })
            .map(|(lid, _)| lid.to_string())
            .collect();
        let mut near = near;
        near.sort();
        for lineage in near {
            // Kindness wins trust, but only a prayer heard makes a tribe devoted: gifts alone would let the
            // gods buy the faith their miracles cost.
            let trust = self.divine().prayers.faith.get(&lineage).copied().unwrap_or(0);
            self.adjust_faith(&lineage, i32::from(trust < GIFT_FAITH), "gift");
            self.divine_mut()
                .prayers
                .gift_quiet_until
                .insert(lineage.clone(), now + GIFT_COOLDOWN);
            for o in self
                .people_mut()
                .iter_mut()
                .filter(|o| o.alive() && o.lineage_id() == lineage)
            {
                o.set_hope((o.hope() + 0.1).min(1.0));
                o.set_gratitude((o.gratitude() + 0.1).min(1.0));
            }
            let name = self.tribe_name(&lineage);
            self.event("answered", &name, "felt an unasked gift from the gods");
        }
    }

    /// Beds a tribe has: its standing homes plus huts raised near its camp.
    fn shelter_room(&self, lineage: &str, cx: f32, cy: f32) -> usize {
        let homes: usize = self
            .homes()
            .iter()
            .filter(|b| b.owner().as_deref() == Some(lineage) && b.shelters(lineage))
            .map(|b| b.capacity())
            .sum();
        let (cx, cy) = (cx as i32, cy as i32);
        let mut huts = 0;
        for y in cy - 10..=cy + 10 {
            for x in cx - 10..=cx + 10 {
                if self.tile(x, y) == crate::world::tiles::Tile::Hut {
                    huts += 2;
                }
            }
        }
        homes + huts
    }

    fn lineage_alive(&self, lineage: &str) -> bool {
        self.population(lineage) > 0
    }

    /// Record the cause even if faith has already reached its limit.
    fn adjust_faith(&mut self, lineage: &str, delta: i32, kind: &str) {
        let now = self.now();
        let memories = self
            .divine_mut()
            .prayers
            .encounters
            .entry(lineage.to_string())
            .or_default();
        memories.insert(0, (now, kind.to_string()));
        memories.truncate(6);
        let f = self
            .divine_mut()
            .prayers
            .faith
            .entry(lineage.to_string())
            .or_default();
        *f = (*f + delta).clamp(FAITH_RANGE.0, FAITH_RANGE.1);
    }

    fn answer_prayers(&mut self, kinds: &[PrayerKind], at: Option<(f32, f32)>) {
        if kinds.is_empty() {
            return;
        }
        let now = self.now();
        let (answered, kept): (Vec<Prayer>, Vec<Prayer>) =
            std::mem::take(&mut self.divine_mut().prayers.active)
                .into_iter()
                .partition(|p| {
                    kinds.contains(&p.kind)
                        && at.is_none_or(|(x, y)| (x - p.x as f32).det_hypot(y - p.y as f32) <= ANSWER_RADIUS)
                });
        self.divine_mut().prayers.active = kept;
        let mut answered_lineages: Vec<String> = Vec::new();
        for p in answered {
            self.divine_mut().prayers.answered += 1;
            let weight = self.divine().boons.of(&p.lineage).prayer_weight();
            // A people who had given up on their gods are won back quickly: one prayer heard halves the doubt.
            let faith = self
                .divine()
                .prayers
                .faith
                .get(p.lineage.as_str())
                .copied()
                .unwrap_or(0);
            let doubt = (-faith).max(0);
            self.adjust_faith(&p.lineage, weight + (doubt + 1) / 2, "answered");
            self.divine_mut()
                .prayers
                .quiet_until
                .insert(p.lineage.to_string(), now + PRAYER_COOLDOWN);
            self.divine_mut()
                .prayers
                .blessed_until
                .insert(p.lineage.to_string(), now + BLESSING_TICKS);
            self.divine_mut().prayers.despair_until.remove(p.lineage.as_str());
            if p.kind == PrayerKind::Knowledge {
                // The answer to "how?" sticks: the stall clock starts over.
                self.divine_mut().prayers.era_since.remove(p.lineage.as_str());
            }
            for o in self
                .people_mut()
                .iter_mut()
                .filter(|o| o.alive() && o.lineage_id() == p.lineage)
            {
                o.set_hope((o.hope() + 0.25).min(1.0));
                o.set_gratitude((o.gratitude() + 0.3).min(1.0));
                o.set_awe((o.awe() + 0.15).min(1.0));
                o.set_piety((o.piety() + 0.1).min(1.0));
                o.think("the gods heard our prayer", now);
            }
            let name = self.tribe_name(&p.lineage);
            let detail = format!("give thanks: the gods answered their {} prayer", p.kind.name());
            self.event("answered", &name, &detail);
            answered_lineages.push(p.lineage.to_string());
        }
        self.unasked_gifts(kinds, at, &answered_lineages);
    }
}

#[cfg(test)]
#[path = "prayers_tests.rs"]
mod tests;
