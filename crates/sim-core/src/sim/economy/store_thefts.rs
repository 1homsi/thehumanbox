//! Thieves at the granary. A hungry adult of a tribe with a granary that holds grain may slip in and take some
//! of it. The tribe's guards (the nearest idle adults) set out after the thief, and the thief runs off. The
//! chase ends in a catch (the grain goes back, and the thief is frightened) or the thief gets away with it
//! (and eats). Each theft is written into the chronicle.
//!
//! Runs once a day. The granaries are visited in building order, and every draw is in that fixed order.

use super::chebyshev;
use super::ports::{Law, News, Resident, Security, Stage, StoreKind, Stores, Workforce};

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

/// The daily check for thefts from the tribes' granaries.
pub(crate) fn tick_store_thefts(world: &mut (impl Stores + Security + Workforce + News), tick: u64) {
    let mut stores = world.stores();
    stores.retain(|s| matches!(s.kind, StoreKind::Granary | StoreKind::Bakery) && s.stock >= MIN_STOCK);
    for store in stores {
        let Some(tribe) = store.tribe else {
            continue;
        };
        let (at, stock) = (store.at, store.stock);
        if world.population(tribe) < MIN_PEOPLE || world.roll() >= THEFT_PER_DAY {
            continue;
        }
        let residents = world.residents(tribe);
        // The thief is the hungriest idle adult of the tribe near the granary (the lowest energy, then the first).
        let thief = residents
            .iter()
            .filter(|r| {
                r.energy < 0.4
                    && r.without_food
                    && r.idle
                    && matches!(r.stage, Stage::Adult | Stage::Elder)
                    && chebyshev(r.at, at) <= NEAR_GRANARY
            })
            .min_by(|a, b| {
                let by_energy = a.energy.partial_cmp(&b.energy);
                by_energy
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(a.who.cmp(&b.who))
            });
        let Some(&Resident {
            who: thief, at: from, ..
        }) = thief
        else {
            continue;
        };
        let bakery = store.kind == StoreKind::Bakery;
        let portions = if bakery { 2 } else { 1 };
        let room = world.carry_max(thief) / portions;
        if room == 0 {
            continue;
        }
        if world.law(&tribe, Law::FeedsTheHungry) {
            world.draw(store.index, 1);
            world.serve(thief, portions as u8);
            world.think_at(thief, "collecting a public ration", tick);
            continue;
        }
        let taken = TAKEN.min(stock).min(room);
        world.draw(store.index, taken);
        // The guards are the nearest idle, fit adults of the tribe, other than the thief.
        let mut guards: Vec<(bool, i32, usize)> = residents
            .iter()
            .filter(|r| {
                r.who != thief
                    && r.idle
                    && !r.strolling
                    && r.health >= 0.6
                    && r.infection < 0.4
                    && r.energy >= 0.35
                    && r.fear <= 0.6
                    && r.stage == Stage::Adult
            })
            .map(|r| (!r.patrols, chebyshev(r.at, from), r.who))
            .filter(|&(_, distance, _)| distance <= NEAR_GRANARY)
            .collect();
        guards.sort_unstable_by_key(|&(civilian, distance, who)| (distance, civilian, who));
        let mut chance = catch_chance(&guards);
        if world.law(&tribe, Law::ForbidsTheft) {
            chance = (chance * THEFT_LAW_WATCH).min(0.95);
        }
        let caught = world.roll() < chance;
        let name = world.named(&tribe, "A tribe");

        let deed = if bakery {
            "stealing bread"
        } else {
            "stealing grain"
        };
        world.think_at(thief, deed, tick);
        if !caught {
            // The thief runs away from the granary, if there is open ground that way.
            let away = [0, 1].map(|axis| from[axis] + (from[axis] - at[axis]).signum() * FLEE_TILES);
            if !guards.is_empty() && away != from && world.open_ground(away) {
                world.set_out(thief, away, "running from the guards", tick);
            }
            for &(_, _, guard) in guards.iter().take(GUARDS) {
                world.set_out(guard, from, "chasing a thief", tick);
            }
        }
        let goods = if bakery {
            "loaves from the bakery"
        } else {
            "measures of grain from the granary"
        };
        let detail = if caught {
            world.put(store.index, taken);
            world.frighten(thief, 0.2);
            format!("a thief took {taken} {goods}, and the guards caught them")
        } else {
            world.serve(thief, (taken * portions) as u8);
            format!("a thief took {taken} {goods} and got away")
        };
        world.event_at(tick, "theft", &name, &detail);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::simulation::Simulation;
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};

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
            tick_store_thefts(&mut s, t);
        }
        assert_eq!(s.settlements.buildings[0].stock, 10);
        s.organisms[0].energy = 0.2;
        for t in 101..201 {
            tick_store_thefts(&mut s, t);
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
            tick_store_thefts(&mut s, t);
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
                tick_store_thefts(&mut s, t);
                caught += usize::from(s.events.iter().any(|e| e.detail.contains("caught them")));
            }
            caught
        };
        let (free, law) = (caught(false), caught(true));
        assert!(free > 0 && law * 10 > free * 11, "{law} caught against {free}");
    }
}
