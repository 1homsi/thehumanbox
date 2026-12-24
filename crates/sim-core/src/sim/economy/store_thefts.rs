//! Thieves at the granary. A hungry adult of a tribe with a granary that holds grain may slip in and take some
//! of it. The tribe's guards (the nearest idle adults) set out after the thief, and the thief runs off. The
//! chase ends in a catch (the grain goes back, and the thief is frightened) or the thief gets away with it
//! (and eats). Each theft is written into the chronicle.
//!
//! Runs once a day. The granaries are visited in building order, and every draw is in that fixed order.

use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::family_outings::chebyshev;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::government::LawKind;
use rand::RngExt;

/// A granary is robbed only when it holds at least this much grain.
const MIN_STOCK: u32 = 4;
/// Measures of grain taken in one theft.
const TAKEN: u32 = 4;
/// Chance per day that a granary with a hungry adult near it is robbed.
const THEFT_PER_DAY: f32 = 0.12;
/// Guards who set out after a thief.
const GUARDS: usize = 2;
/// People this close to the granary (in tiles) can rob it or guard it.
const NEAR_GRANARY: i32 = 12;
/// Chance that the guards catch the thief.
fn catch_chance(guards: &[(bool, i32, usize)]) -> f32 {
    guards
        .iter()
        .take(GUARDS)
        .map(|&(civilian, d, _)| {
            let base = if civilian { 0.28 } else { 0.55 };
            base * (1. - d as f32 / 16.)
        })
        .sum::<f32>()
        .min(0.95)
}
/// How much better the chance is where the law forbids theft: the guards watch the store.
const THEFT_LAW_WATCH: f32 = 1.3;
/// Fewest living people in a tribe for a theft to count.
const MIN_PEOPLE: usize = 6;
/// How far (in tiles) the thief runs from the granary.
const FLEE_TILES: i32 = 8;

impl Simulation {
    /// The daily check for thefts from the tribes' granaries.
    pub(crate) fn tick_store_thefts(&mut self, tick: u64) {
        let granaries: Vec<usize> = self
            .settlements
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                matches!(b.kind, BuildingKind::Granary | BuildingKind::Bakery)
                    && b.is_operational()
                    && b.stock >= MIN_STOCK
                    && b.owner_lineage.is_some()
            })
            .map(|(i, _)| i)
            .collect();
        for bi in granaries {
            let granary = (self.settlements.buildings[bi].x, self.settlements.buildings[bi].y);
            let stock = self.settlements.buildings[bi].stock;
            let lid = self.settlements.buildings[bi].owner_lineage.unwrap_or_default();
            let people = self
                .organisms
                .iter()
                .filter(|o| o.alive && o.lineage_id == lid)
                .count();
            if people < MIN_PEOPLE || self.rng.random::<f32>() >= THEFT_PER_DAY {
                continue;
            }
            // The thief is the hungriest idle adult of the tribe near the granary (the lowest energy, then the first).
            let thief = self
                .organisms
                .iter()
                .enumerate()
                .filter(|(_, o)| {
                    o.alive
                        && o.lineage_id == lid
                        && o.energy < 0.4
                        && o.inv_food == 0
                        && o.tools.get("winter_provisions").copied().unwrap_or_default() == 0
                        && o.journey.is_none()
                        && o.work.is_none()
                        && o.intent.is_none()
                        && o.mounted_vehicle.is_none()
                        && o.water_ticks == 0
                        && matches!(o.age_stage(), AgeStage::Adult | AgeStage::Elder)
                        && chebyshev((o.x as i32, o.y as i32), granary) <= NEAR_GRANARY
                })
                .min_by(|a, b| {
                    a.1.energy
                        .partial_cmp(&b.1.energy)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(a.0.cmp(&b.0))
                })
                .map(|(i, _)| i);
            let Some(t) = thief else { continue };
            let bakery = self.settlements.buildings[bi].kind == BuildingKind::Bakery;
            let portions = if bakery { 2 } else { 1 };
            let room = self.organisms[t].carry_max() / portions;
            if room == 0 {
                continue;
            }
            if self
                .tribes
                .governments
                .get(lid.as_str())
                .is_some_and(|g| g.has_law(LawKind::SafetyNet))
            {
                self.settlements.buildings[bi].stock -= 1;
                self.organisms[t].inv_food = portions as u8;
                self.organisms[t].think("collecting a public ration", tick);
                continue;
            }
            let taken = TAKEN.min(stock).min(room);
            self.settlements.buildings[bi].stock -= taken;
            let thief_pos = (self.organisms[t].x as i32, self.organisms[t].y as i32);
            // The guards are the nearest idle, fit adults of the tribe, other than the thief.
            let mut guards: Vec<(bool, i32, usize)> = self
                .organisms
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    *i != t
                        && o.alive
                        && o.lineage_id == lid
                        && o.journey.is_none()
                        && o.wander_target.is_none()
                        && o.intent.is_none()
                        && o.work.is_none()
                        && o.mounted_vehicle.is_none()
                        && o.health >= 0.6
                        && o.sickness.infection() < 0.4
                        && o.water_ticks == 0
                        && o.energy >= 0.35
                        && o.fear_level <= 0.6
                        && o.age_stage() == AgeStage::Adult
                })
                .map(|(i, o)| {
                    (
                        !matches!(o.specialty.as_deref(), Some("officer" | "guard" | "soldier")),
                        chebyshev((o.x as i32, o.y as i32), thief_pos),
                        i,
                    )
                })
                .filter(|(_, d, _)| *d <= NEAR_GRANARY)
                .collect();
            guards.sort_unstable_by_key(|&(civilian, distance, index)| (distance, civilian, index));
            let mut chance = catch_chance(&guards);
            if self.has_law(&lid, LawKind::NoTheft) {
                chance = (chance * THEFT_LAW_WATCH).min(0.95);
            }
            let caught = self.rng.random::<f32>() < chance;
            let name = self
                .tribes
                .lineage_names
                .get(lid.as_str())
                .cloned()
                .unwrap_or_else(|| "A tribe".to_string());

            self.organisms[t].think(
                if bakery {
                    "stealing bread"
                } else {
                    "stealing grain"
                },
                tick,
            );
            // The thief runs away from the granary, if there is open ground that way.
            let dx = (thief_pos.0 - granary.0).signum() * FLEE_TILES;
            let dy = (thief_pos.1 - granary.1).signum() * FLEE_TILES;
            let away = (thief_pos.0 + dx, thief_pos.1 + dy);
            if !caught && !guards.is_empty() && away != thief_pos && self.is_good_land_target(away.0, away.1)
            {
                self.organisms[t].begin_journey(away, "running from the guards", tick);
            }
            for &(_, _, g) in guards.iter().take(GUARDS).filter(|_| !caught) {
                self.organisms[g].begin_journey(thief_pos, "chasing a thief", tick);
            }
            let goods = if bakery {
                "loaves from the bakery"
            } else {
                "measures of grain from the granary"
            };
            if caught {
                self.settlements.buildings[bi].stock = stock;
                let fear = &mut self.organisms[t].fear_level;
                *fear = (*fear + 0.2).min(1.0);
                let detail = format!("a thief took {taken} {goods}, and the guards caught them");
                push_event(&mut self.events, tick, "theft", &name, &detail);
            } else {
                self.organisms[t].inv_food = (taken * portions) as u8;
                let detail = format!("a thief took {taken} {goods} and got away");
                push_event(&mut self.events, tick, "theft", &name, &detail);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::Building;
    use crate::sim::tribes::government::{Government, GovernmentKind, Law};

    fn pantry() -> Simulation {
        let mut s = Simulation::new(91);
        s.settlements.buildings.clear();
        s.organisms.truncate(6);
        for (i, o) in s.organisms.iter_mut().enumerate() {
            o.lineage_id = "oak".into();
            o.alive = true;
            o.age = 2000;
            o.max_age = 4000;
            o.energy = 0.8;
            o.inv_food = 0;
            o.x = if i == 0 { 101. } else { 140. };
            o.y = 100.;
        }
        let mut b = Building::new(91, BuildingKind::Bakery, 100, 100, Some("oak".into()), 0);
        b.condition = 1.;
        b.stock = 10;
        s.settlements.buildings.push(b);
        s
    }

    #[test]
    fn patrol_training_and_distance_matter() {
        assert_eq!(catch_chance(&[]), 0.);
        assert!(catch_chance(&[(false, 1, 0)]) > catch_chance(&[(true, 1, 0)]));
        assert!(catch_chance(&[(false, 1, 0)]) > catch_chance(&[(false, 10, 0)]));
    }
    #[test]
    fn hungry_people_keep_the_actual_loaves_if_no_guard_can_intervene() {
        let mut s = pantry();
        for t in 1..101 {
            s.tick_store_thefts(t);
        }
        assert_eq!(s.settlements.buildings[0].stock, 10);
        s.organisms[0].energy = 0.2;
        for t in 101..201 {
            s.tick_store_thefts(t);
        }
        let taken = 10 - s.settlements.buildings[0].stock;
        assert!(taken > 0);
        assert_eq!(s.organisms[0].inv_food as u32, taken * 2);
        assert_eq!(s.organisms[0].energy, 0.2);
        assert!(s.organisms[0].journey.is_none());
    }
    #[test]
    fn a_safety_net_opens_the_store_without_a_chase() {
        let mut s = pantry();
        let mut g = Government::new("oak".into(), GovernmentKind::Republic, 1);
        g.laws.push(Law {
            kind: LawKind::SafetyNet,
            enacted_tick: 1,
        });
        s.tribes.governments.insert("oak".into(), g);
        s.organisms[0].energy = 0.2;
        for t in 1..101 {
            s.tick_store_thefts(t);
        }
        assert_eq!(s.settlements.buildings[0].stock, 9);
        assert_eq!(s.organisms[0].inv_food, 2);
        assert!(!s.events.iter().any(|e| e.etype == "theft"));
    }
    #[test]
    fn the_law_against_theft_guards_the_store_better() {
        let caught = |law: bool| {
            let mut s = pantry();
            s.organisms[1].x = 101.;
            let mut g = Government::new("oak".into(), GovernmentKind::Tribal, 1);
            if law {
                g.laws.push(Law {
                    kind: LawKind::NoTheft,
                    enacted_tick: 1,
                });
            }
            s.tribes.governments.insert("oak".into(), g);
            let mut caught = 0;
            for t in 1..=8000 {
                s.events.clear();
                s.settlements.buildings[0].stock = 10;
                for (i, o) in s.organisms.iter_mut().enumerate().take(2) {
                    o.energy = if i == 0 { 0.2 } else { 0.8 };
                    o.inv_food = 0;
                    o.fear_level = 0.;
                    o.journey = None;
                    o.wander_target = None;
                }
                s.tick_store_thefts(t);
                caught += usize::from(s.events.iter().any(|e| e.detail.contains("caught them")));
            }
            caught
        };
        let (free, law) = (caught(false), caught(true));
        assert!(free > 0 && law * 10 > free * 11, "{law} caught against {free}");
    }
}
