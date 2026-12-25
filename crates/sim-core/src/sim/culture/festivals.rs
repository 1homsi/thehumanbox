//! Tribes hold festivals as the year turns. At the start of each season a
//! settled tribe gathers its people at its centre for a few hundred ticks:
//! a feast at harvest, at midwinter, in spring and at midsummer. Those who
//! come are cheered and less lonely, and the tribe comes together at the
//! very times of year it is hardest to feel together.

use super::ports::*;
use super::works::{Festival, FestivalKind};
use crate::math::DetMath;
use crate::sim::config::SEASON_LENGTH;

/// Ticks between festival passes.
pub(crate) const FESTIVAL_STEP: u64 = 120;
/// Ticks a festival lasts.
pub const FESTIVAL_TICKS: u32 = 600;
/// Smallest tribe that holds one.
const MIN_PEOPLE: usize = 8;
/// How far from the centre people come to a festival, in tiles.
const REACH: f32 = 30.0;
/// Cheer, per pass, for each person at the festival.
const JOY: u32 = 50;
const LONELINESS_RELIEF: f32 = 0.03;
const FEAR_RELIEF: f32 = 0.02;
const SHARED_JOY: f32 = 0.03;
/// The Harvest Feast waits until the year's fields are in (they ripen about 300 ticks into autumn).
pub(crate) const HARVEST_FEAST_AT: u64 = 600;
/// Measures of grain a tribe must have in its granaries for a feast after the harvest. A thin harvest
/// holds no feast.
pub(crate) const GOOD_HARVEST_STOCK: u32 = 10;

/// What a season's turning is celebrated as, by season index (the sim's
/// order: abundance, decline, scarcity, recovery).
pub(crate) fn festival_for_season(season: usize) -> (FestivalKind, &'static str) {
    match season % 4 {
        0 => (FestivalKind::Carnival, "Midsummer Fair"),
        1 => (FestivalKind::Harvest, "Harvest Feast"),
        2 => (FestivalKind::Solstice, "Midwinter Feast"),
        _ => (FestivalKind::Spring, "Spring Festival"),
    }
}

pub(crate) trait Festivals: World {
    fn tick_festivals(&mut self) {
        let now = self.now();
        self.culture_mut()
            .festivals
            .retain(|f| now < f.start_tick + u64::from(f.duration_ticks));
        let season = ((now / SEASON_LENGTH) % 4) as usize;

        // A new season has just begun: settled tribes call a festival. The Harvest Feast waits for the grain.
        let (kind, name) = festival_for_season(season);
        let window = if kind == FestivalKind::Harvest {
            HARVEST_FEAST_AT
        } else {
            0
        };
        // A raced call opens it if the window passed at any point inside the call.
        let closes = window + FESTIVAL_STEP * 2 + crate::sim::beat::span() - 1;
        let opening = (window..closes).contains(&(now % SEASON_LENGTH));
        if opening {
            let mut tribes: Vec<(String, usize)> = {
                let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
                for o in self.guests().iter().filter(|o| o.alive()) {
                    *counts.entry(o.lineage_id().to_string()).or_insert(0) += 1;
                }
                counts.into_iter().collect()
            };
            tribes.retain(|(l, n)| *n >= MIN_PEOPLE && self.homes().contains_key(l));
            for (lineage, _) in tribes {
                let held_lately = self
                    .culture()
                    .festival_last
                    .get(&lineage)
                    .is_some_and(|&t| now.saturating_sub(t) < SEASON_LENGTH / 2);
                if held_lately || self.culture().festivals.iter().any(|f| f.lineage_id == lineage) {
                    continue;
                }
                // A harvest feast is held only after a good harvest: the grain in the granaries shows it.
                let stock = self.stock(&lineage);
                if kind == FestivalKind::Harvest && stock < GOOD_HARVEST_STOCK {
                    continue;
                }
                let home = self.homes()[&lineage];
                let realm = self
                    .realm(&lineage)
                    .filter(|n| n.ruler == lineage && n.members.len() > 1)
                    .map(|n| (n.name.to_string(), n.capital, n.members.to_vec()));
                let at = realm
                    .as_ref()
                    .and_then(|(_, capital, _)| self.center(*capital))
                    .unwrap_or([home[0], home[1]]);
                let id = self.culture().next_festival_id;
                self.culture_mut().next_festival_id += 1;
                self.culture_mut().festivals.push(Festival {
                    id,
                    lineage_id: lineage.clone(),
                    name: name.to_string(),
                    kind,
                    start_tick: now,
                    duration_ticks: FESTIVAL_TICKS,
                    center: at,
                });
                if let Some((realm, _, members)) = realm {
                    self.shared_festival();
                    for member in members.iter().filter(|m| **m != lineage) {
                        self.shared_joy(&lineage, member, SHARED_JOY);
                    }
                    let line = format!(
                        "\u{1F389} {realm} held its {name} at its capital, and its tribes came together."
                    );
                    self.event(now, "milestone", Who::Named(&realm), &line);
                }
                self.culture_mut().festival_last.insert(lineage.clone(), now);
                let tribe = self.tribe_name(&lineage);
                let what = if kind == FestivalKind::Harvest {
                    format!("hold their {name} after a good harvest of {stock} measures in the granaries")
                } else {
                    format!("hold their {name}")
                };
                self.event(now, "life", Who::Named(&tribe), &what);
            }
        }

        let active: Vec<_> = self
            .culture()
            .festivals
            .iter()
            .map(|f| (f.lineage_id.clone(), f.center, f.id, f.start_tick))
            .collect();
        for (lineage, c, id, start) in active {
            let mut guests = Vec::new();
            let (cx, cy) = (c[0] as f32, c[1] as f32);
            let shared = self.realm(&lineage).is_some_and(|n| n.ruler == lineage);
            for i in 0..self.guests().len() {
                let o = &self.guests()[i];
                if !o.alive()
                    || o.infection() > 0.35
                    || o.health() < 0.4
                    || o.water_ticks() > 0
                    || (o.lineage_id() != lineage && !(shared && self.same_side(&o.lineage_id(), &lineage)))
                {
                    continue;
                }
                let dist = (o.x() - cx).det_hypot(o.y() - cy);
                if dist > REACH {
                    continue;
                }
                let o = &mut self.guests_mut()[i];
                // Only the well fed and watered leave their work for a feast.
                let fit = o.energy() > 0.6 && o.hydration() > 0.6 && o.health() > 0.5;
                let interest =
                    0.15 + o.social_tendency() * 0.45 + o.loneliness() * 0.35 + o.heritage().piety() * 0.15;
                let draw = o.id().as_str().bytes().fold(u64::from(id), |h, b| {
                    (h ^ u64::from(b)).wrapping_mul(1099511628211)
                });
                if dist > 8.0
                    && fit
                    && !o.has_journey()
                    && !o.has_work()
                    && !o.has_intent()
                    && !o.has_mounted_vehicle()
                    && o.wander_target().is_none()
                    && o.fear_level() < 0.5
                    && o.can_teach()
                    && ((draw % 1000) as f32) < interest * 1000.
                {
                    o.begin_journey((c[0], c[1]), "going to the festival", now);
                }
                if dist <= 8.0 {
                    guests.push(i);
                    o.set_joy_ticks((o.joy_ticks() + JOY).min(1200));
                    o.set_loneliness((o.loneliness() - LONELINESS_RELIEF).max(0.0));
                    o.set_fear_level((o.fear_level() - FEAR_RELIEF).max(0.0));
                    o.think("at the festival", now);
                }
            }
            // A single shared sitting after travelers have had time to arrive.
            let sitting = FESTIVAL_STEP..FESTIVAL_STEP + FESTIVAL_STEP.max(crate::sim::beat::span());
            if sitting.contains(&now.saturating_sub(start)) {
                self.festival_supper(&lineage, c, &guests);
            }
        }
    }

    fn festival_supper(&mut self, lineage: &str, c: [i32; 2], guests: &[usize]) {
        let mut queue: Vec<_> = guests
            .iter()
            .copied()
            .filter(|&i| {
                let o = &self.guests()[i];
                o.energy() < 0.55 && o.inv_food() == 0 && o.provisions() == 0
            })
            .collect();
        queue.sort_by_key(|&i| {
            (
                (self.guests()[i].energy() * 20.) as u32,
                self.guests()[i].can_teach(),
                i,
            )
        });
        if queue.is_empty() {
            return;
        }
        let mut donors: Vec<_> = guests
            .iter()
            .copied()
            .filter(|&i| {
                let o = &self.guests()[i];
                o.inv_food() >= 3 && o.energy() >= 0.7 && o.can_teach()
            })
            .collect();
        donors.sort_by_key(|&i| (self.guests()[i].inv_food(), std::cmp::Reverse(i)));
        let tick = self.now();
        let (people, sites) = self.supper_guests();
        let mut stores = sites.iter_mut().filter(|b| {
            b.is_operational()
                && matches!(b.kind(), BuildingKind::Granary | BuildingKind::Warehouse)
                && b.owner_lineage().as_deref() == Some(lineage)
                && (b.x() - c[0]).abs().max((b.y() - c[1]).abs()) <= 12
        });
        let mut store = stores.next();
        for i in queue {
            if let Some(j) = donors.pop() {
                people[j].set_inv_food(people[j].inv_food() - 1);
                let id = people[j].id().to_string();
                let trust = people[i].trust_mut(id);
                *trust = (*trust + 0.06).min(1.);
            } else {
                while store
                    .as_ref()
                    .is_some_and(|b| b.stock() <= GOOD_HARVEST_STOCK / 2)
                {
                    store = stores.next();
                }
                let Some(b) = store.as_mut() else {
                    break;
                };
                b.serve();
            }
            people[i].set_energy(people[i].energy() + 0.3);
            people[i].think("sharing the festival meal", tick);
        }
    }
}
impl<T: World> Festivals for T {}

#[cfg(test)]
#[path = "festivals_tests.rs"]
mod tests;
