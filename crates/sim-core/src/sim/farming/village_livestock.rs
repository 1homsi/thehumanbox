//! Livestock. A tribe that has tamed animals fences a pasture (a pen) beside its
//! houses. The wild sheep, cows, goats and chickens that wander near the village are
//! taken into the pens, graze on the ground round them and breed there. Each adult
//! gives food to the tribe every village pass (milk and meat from a cow, wool and
//! meat from a sheep or goat, eggs and meat from a hen), into the granaries when the
//! tribe has one, and otherwise into the hands of people who have no food.
//!
//! A kept animal carries `Animal::keeper` and `Animal::pen`, which save with the world.
//! A pen that is lost turns its animals wild again. The pass draws no random numbers:
//! captures walk animals and pens in index order, and breeding runs on a fixed pace.

use super::ports::*;
use super::village_fields::Tribe;

/// Head a pen takes in from the wild.
pub(crate) const PEN_CAP: usize = 6;
/// Head a pen holds once its herd breeds.
pub(crate) const BREED_CAP: usize = 9;
/// Wild animals a tribe takes into its pens in one village pass.
const CAPTURE_PER_PASS: usize = 2;
/// How far from a house or a pen a wild animal may roam and still be taken in, in tiles.
/// Herders range this far; a captured animal is driven into its pen.
const CAPTURE_REACH: i32 = 16;
/// Measures of food for the people with none, per head, when no granary takes it.
const HUNGRY_CAP: u8 = 3;

/// Food a kept head gives each village pass, in measures.
pub(crate) fn food_per_head(kind: AnimalKind) -> u32 {
    match kind {
        AnimalKind::Cow => 2,
        AnimalKind::Sheep | AnimalKind::Goat | AnimalKind::Chicken => 1,
        _ => 0,
    }
}

/// The animals a village can keep.
pub(crate) fn is_livestock(kind: AnimalKind) -> bool {
    matches!(
        kind,
        AnimalKind::Sheep | AnimalKind::Cow | AnimalKind::Goat | AnimalKind::Chicken
    )
}

/// How many pens a tribe fences: one, and one more for each four houses, at most three.
pub(crate) fn pens_wanted(dwellings: usize) -> usize {
    (1 + dwellings / 4).min(3)
}

/// The operational pens a tribe owns, as tiles, in building order.
pub(crate) fn pens_of(sim: &impl Countryside, lineage: &str) -> Vec<(i32, i32)> {
    sim.buildings()
        .iter()
        .filter(|b| b.kind() == BuildingKind::Pen && b.operational() && b.owner().as_deref() == Some(lineage))
        .map(|b| (b.x(), b.y()))
        .collect()
}

/// Livestock a tribe keeps, alive.
pub(crate) fn head_of(sim: &impl Countryside, lineage: &str) -> usize {
    sim.animals()
        .iter()
        .filter(|a| a.alive() && a.keeper() == Some(lineage))
        .count()
}

/// Keeps the herd for one tribe: fences its pens, turns loose animals whose pen is gone,
/// takes wild animals into the pens, lets the herds breed and brings in their food.
pub(crate) fn tick_livestock(sim: &mut impl Countryside, tribe: &Tribe) {
    let domesticated = tribe
        .members
        .iter()
        .any(|&i| sim.people()[i].knows("animal_domestication"));
    if !domesticated {
        return;
    }
    let now = sim.tick();
    release_orphans(sim, &tribe.lineage);
    // A new pen is fenced only where wild livestock roams near the houses, and only once
    // the pens it has are full: a pen with no animals to keep would be empty ground.
    let pens = pens_of(sim, &tribe.lineage);
    let room = pens.iter().all(|&p| kept_at(sim, p) >= PEN_CAP);
    if pens.len() < pens_wanted(tribe.dwellings.len()) && room && wild_livestock_near(sim, &tribe.dwellings) {
        sim.place_pen(tribe);
    }
    capture(sim, tribe);
    breed(sim, tribe, now);
    yield_food(sim, tribe);
}

/// Animals whose pen is no longer standing turn wild.
fn release_orphans(sim: &mut impl Countryside, lineage: &str) {
    let pens = pens_of(sim, lineage);
    for a in sim.animals_mut().iter_mut() {
        if a.keeper() != Some(lineage) {
            continue;
        }
        let standing = a.pen().is_some_and(|p| pens.contains(&p));
        if !standing {
            a.release();
        }
    }
}

fn reach(a: &impl Stock, pen: (i32, i32)) -> i32 {
    (a.x() as i32 - pen.0).abs().max((a.y() as i32 - pen.1).abs())
}

/// Animals a pen keeps.
fn kept_at(sim: &impl Countryside, pen: (i32, i32)) -> usize {
    sim.animals()
        .iter()
        .filter(|a| a.alive() && a.pen() == Some(pen))
        .count()
}

/// True when a wild livestock animal roams within reach of one of the houses.
fn wild_livestock_near(sim: &impl Countryside, dwellings: &[(i32, i32)]) -> bool {
    sim.animals().iter().any(|a| {
        a.alive()
            && !a.away()
            && !a.bonded()
            && a.keeper().is_none()
            && is_livestock(a.kind())
            && dwellings.iter().any(|&h| reach(a, h) <= CAPTURE_REACH)
    })
}

/// Whether a wild animal is in herding range of a pen: within `CAPTURE_REACH` of the pen or of
/// one of the houses. Pens are fenced where wild livestock roams near the houses (see
/// `wild_livestock_near`), and a pen sits a few tiles off its houses, so the houses set the
/// range too: an animal that was in reach at placement is still taken in.
fn in_herding_range(a: &impl Stock, pen: (i32, i32), dwellings: &[(i32, i32)]) -> bool {
    reach(a, pen) <= CAPTURE_REACH || dwellings.iter().any(|&h| reach(a, h) <= CAPTURE_REACH)
}

/// Takes the nearest wild livestock into pens with room, a couple of animals per pass.
fn capture(sim: &mut impl Countryside, tribe: &Tribe) {
    let mut taken = 0usize;
    let mut first_ever = false;
    for pen in pens_of(sim, &tribe.lineage) {
        while taken < CAPTURE_PER_PASS {
            let kept_here = sim
                .animals()
                .iter()
                .filter(|a| a.alive() && a.pen() == Some(pen))
                .count();
            if kept_here >= PEN_CAP {
                break;
            }
            let found = sim
                .animals()
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    a.alive()
                        && !a.away()
                        && !a.bonded()
                        && a.keeper().is_none()
                        && is_livestock(a.kind())
                        && in_herding_range(*a, pen, &tribe.dwellings)
                })
                .min_by_key(|(i, a)| (reach(*a, pen), *i))
                .map(|(i, _)| i);
            let Some(i) = found else {
                break;
            };
            if head_of(sim, &tribe.lineage) == 0 {
                first_ever = true;
            }
            // The herders drive it into the pen.
            sim.animals_mut()[i].keep(tribe.lineage.clone(), pen);
            taken += 1;
        }
        if taken >= CAPTURE_PER_PASS {
            break;
        }
    }
    if first_ever {
        let name = sim
            .lineage_name(&tribe.lineage)
            .unwrap_or_else(|| "a tribe".to_string());

        sim.event("life", &name, "took its first wild animals into the pen");
    }
}

/// Pair rested adults of the same species. Prefer the pair waiting longest.
fn breed(sim: &mut impl Countryside, tribe: &Tribe, now: u64) {
    // Zero is the save format's sentinel for animals placed as adults.
    if now == 0 {
        return;
    }
    let sheltered = sim.has_barn(&tribe.lineage);
    for pen in pens_of(sim, &tribe.lineage) {
        if kept_at(sim, pen) >= BREED_CAP
            || (sim.drought() && !sheltered && !super::village_fields::irrigated(sim, pen.0, pen.1))
        {
            continue;
        }
        let mut ready: Vec<_> = sim
            .animals()
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let rest = match a.kind() {
                    AnimalKind::Chicken => 600,
                    AnimalKind::Sheep | AnimalKind::Goat => 1200,
                    AnimalKind::Cow => 1800,
                    _ => return false,
                };
                a.alive()
                    && !a.away()
                    && !a.is_young(now)
                    && a.energy() >= 0.5
                    && a.pen() == Some(pen)
                    && a.keeper() == Some(tribe.lineage.as_str())
                    && (a.last_reproduced() == 0 || now.saturating_sub(a.last_reproduced()) >= rest)
            })
            .map(|(i, a)| (a.last_reproduced(), a.id(), i))
            .collect();
        ready.sort_unstable();
        let Some((i, j)) = ready.iter().enumerate().find_map(|(pos, &(_, _, i))| {
            ready[pos + 1..]
                .iter()
                .find(|&&(_, _, j)| sim.animals()[i].kind() == sim.animals()[j].kind())
                .map(|&(_, _, j)| (i, j))
        }) else {
            continue;
        };
        sim.animals_mut()[i].bred(now);
        sim.animals_mut()[j].bred(now);
        sim.newborn(i, tribe.lineage.clone(), pen, now);
    }
}

/// The herd's food for the pass goes to the granaries (the first with room). What does
/// not fit goes to people with no food of their own, up to a few measures each.
fn yield_food(sim: &mut impl Countryside, tribe: &Tribe) {
    let now = sim.tick();
    let mut head = 0;
    let mut collected = 0;
    for a in sim.animals_mut() {
        if a.alive() && a.keeper() == Some(tribe.lineage.as_str()) {
            if !a.away() && !a.is_young(now) && a.is_kept() {
                head += food_per_head(a.kind());
            } else {
                a.take_milk_record();
                continue;
            }
            if matches!(a.kind(), AnimalKind::Cow | AnimalKind::Goat) && a.take_milk_record() {
                collected += 1;
            }
        }
    }
    if head == 0 {
        return;
    }
    // A barn's fodder and tools raise the herd's yield by half.
    let total = if sim.has_barn(&tribe.lineage) {
        head + head / 2
    } else {
        head
    };
    // Compute the barn bonus on full production before settling household withdrawals.
    let mut left = sim.deposit(&tribe.lineage, total - collected);
    for &idx in &tribe.members {
        if left == 0 {
            break;
        }
        let person = &mut sim.people_mut()[idx];
        while left > 0 && person.inv_food() < HUNGRY_CAP {
            person.carry(person.inv_food().saturating_add(1));
            left -= 1;
        }
    }
    // Only surplus can remain in nests. Each well-fed adult chicken
    // accounts for at most one of the remaining measures in its own pen.
    if left == 0 {
        return;
    }
    let (pens, stock) = sim.pens_and_stock();
    for pen in pens.iter_mut().filter(|b| {
        b.kind() == BuildingKind::Pen
            && b.operational()
            && b.owner().as_deref() == Some(tribe.lineage.as_str())
    }) {
        let room = 4u32.saturating_sub(pen.stock()).min(left);
        if room == 0 {
            continue;
        }
        let eggs = stock
            .iter()
            .filter(|a| {
                a.kind() == AnimalKind::Chicken
                    && a.alive()
                    && !a.away()
                    && a.keeper() == pen.owner().as_deref()
                    && a.pen() == Some((pen.x(), pen.y()))
                    && !a.is_young(now)
                    && a.fed()
            })
            .take(room as usize)
            .count() as u32;
        pen.store(pen.stock() + eggs);
        left -= eggs;
        if left == 0 {
            break;
        }
    }
}

#[cfg(test)]
#[path = "village_livestock_tests.rs"]
mod tests;
