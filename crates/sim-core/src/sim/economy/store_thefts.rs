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
#[path = "store_thefts_tests.rs"]
mod tests;
