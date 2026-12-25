//! The working day. An adult with a trade walks to the workplace of that trade
//! in the morning: the nearest working workshop of the tribe that pulls that
//! trade (a forge for a smith, a bakery for a baker, a ranch for a farmer, see
//! `workshop_pull`). At midday a worker who is away from home walks back to
//! eat, and at dusk the evening gatherings and the walk home take over.
//!
//! Each person looks once a minute, at their own minute of the hour, so a
//! tribe sets out in a trickle over the morning instead of all at once. The
//! walks are wander targets, the same hint every other walk uses, and only a
//! person who is free and fit is given one.

use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use super::routine::Group;
use crate::organism::mind::Purpose;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::callings::workshop_pull;
use crate::sim::people::family_outings::set_outing_target;
use crate::sim::people::ports::*;

/// The morning walk to work starts at this fraction of the day and ends at the second.
const MORNING: (f32, f32) = (0.10, 0.25);
/// The midday walk home to eat falls between these fractions of the day.
const MIDDAY: (f32, f32) = (0.45, 0.55);
/// A workplace must be this close to home (in tiles) for the tribe's people to walk to it.
const WORK_REACH: i32 = 24;

/// The workplace directory measures from home. A worker returning from an
/// errand may actually be much farther away. Keep unprovisioned winter
/// walks within half the usual range; eating remains a separate action.
pub(crate) fn winter_commute(o: &crate::organism::organism::Organism, target: (i32, i32)) -> bool {
    let distance = chebyshev((o.x as i32, o.y as i32), target);
    distance <= WORK_REACH / 2
        || (distance <= WORK_REACH && (o.food() > 0 || o.has_tool("winter_provisions")))
}
/// Within this many tiles of home a person counts as being at home.
const HOME_REACH: i32 = 6;
/// A worker already this close to the workplace does not set out for it.
const AT_WORK: i32 = 2;
/// Children are at school from the first fraction of the day to the second.
const SCHOOL_HOURS: (f32, f32) = (0.10, 0.60);
/// Maximum walk from a child's own home or current position.
pub(crate) const SCHOOL_REACH: i32 = 24;

/// Keep all local schools: a colony's children need not cross the map to
/// attend the school nearest their original settlement.
pub(crate) fn tick_school_places(world: &mut impl World) {
    world.life_mut().school_places.clear();
    let phase = (world.now() % DAY_LENGTH) as f32 / DAY_LENGTH as f32;
    if !(SCHOOL_HOURS.0..SCHOOL_HOURS.1).contains(&phase) {
        return;
    }
    let mut places = std::mem::take(&mut world.life_mut().school_places);
    for b in world.buildings() {
        if b.kind != BuildingKind::School || !b.is_operational() || b.damage >= 0.5 {
            continue;
        }
        let Some(lineage) = b.owner_lineage else {
            continue;
        };
        let (fw, fh) = b.footprint();
        let p = (b.x + fw as i32 / 2, b.y + fh as i32 / 2);
        places.entry(lineage).or_default().push(p);
    }
    world.life_mut().school_places = places;
}

pub(crate) fn local_school(world: &impl World, idx: usize) -> Option<(i32, i32)> {
    let o = &world.people()[idx];
    let home = (o.home_x as i32, o.home_y as i32);
    let here = (o.x as i32, o.y as i32);
    world
        .life()
        .school_places
        .get(&o.lineage_id)?
        .iter()
        .copied()
        .filter(|&p| {
            chebyshev(p, home) <= SCHOOL_REACH
                && chebyshev(p, here) <= SCHOOL_REACH
                && !o.route.borrow().recently_blocked(p)
        })
        .min_by_key(|&p| (chebyshev(p, home), p))
}

/// Whether the law keeps this person out of work: a teen of a tribe that has banned child labour. They
/// keep a child's day instead, at the school when there is one.
pub(crate) fn barred_from_work(world: &impl World, o: &crate::organism::organism::Organism) -> bool {
    o.age_stage() == AgeStage::Teen && world.has_law(&o.lineage_id, Law::ChildLabour)
}

/// Ends the work a teen had in hand when their tribe banned child labour: the shift, with the walk
/// to it, and the daily job. Whether the day they had planned was a worker's, and so needs planning again.
pub(crate) fn stop_barred_work(world: &mut impl World, idx: usize) -> bool {
    if !barred_from_work(world, &world.people()[idx]) {
        return false;
    }
    let o = &mut world.people_mut()[idx];
    o.work = None;
    if o.shift.take().is_some() && o.intent.is_some_and(|i| i.purpose == Purpose::Work) {
        o.intent = None;
    }
    o.routine.is_some_and(|r| r.group == Group::Worker)
}

/// The centre of the nearest working workshop of `lineage` that pulls `trade`, within `WORK_REACH` of `home`.
pub(crate) fn workplace_for(
    world: &impl World,
    lineage: &str,
    trade: &str,
    home: (i32, i32),
) -> Option<(i32, i32)> {
    let lineage = crate::intern::Sym::existing(lineage)?;
    world
        .buildings()
        .filter(|b| b.owner_lineage == Some(lineage) && b.is_operational() && b.damage < 0.5)
        .filter(|b| {
            workshop_pull(b.kind)
                .is_some_and(|s| s.name() == trade || (trade == "doctor" && s.name() == "healer"))
        })
        .map(|b| {
            let (fw, fh) = b.footprint();
            (b.x + fw as i32 / 2, b.y + fh as i32 / 2)
        })
        .filter(|&p| chebyshev(p, home) <= WORK_REACH)
        .min_by_key(|&p| (chebyshev(p, home), p))
}

/// Sends an idle, fit adult to work in the morning, or home to eat at midday, depending on the hour.
pub(crate) fn assign_working_day(world: &mut impl World, idx: usize) {
    let tick = world.now();
    if !world.on_minute(60, idx as u64) {
        return;
    }
    let phase = (tick % DAY_LENGTH) as f32 / DAY_LENGTH as f32;
    let in_morning = (MORNING.0..MORNING.1).contains(&phase);
    let at_midday = (MIDDAY.0..MIDDAY.1).contains(&phase);
    if !in_morning && !at_midday {
        return;
    }
    {
        let o = &world.people()[idx];
        if !o.alive
            || o.shift.is_some()
            || o.visiting.is_some()
            || o.journey.is_some()
            || o.wander_target.is_some()
            || o.fear_level > 0.5
            || matches!(
                o.age_stage(),
                AgeStage::Infant | AgeStage::Child | AgeStage::Elder
            )
            || barred_from_work(world, o)
        {
            return;
        }
    }
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let home = (
        world.people()[idx].home_x as i32,
        world.people()[idx].home_y as i32,
    );
    let Some(trade) = world.people()[idx].specialty().map(str::to_owned) else {
        let o = &world.people()[idx];
        if in_morning && o.aspiration == "wanderer" && o.energy >= 0.6 && o.hydration >= 0.6 {
            let destination = (
                home.0 + spread(idx, tick, 11, 12),
                home.1 + spread(idx, tick, 12, 12),
            );
            if set_outing_target(world, idx, destination) {
                world.people_mut()[idx].think("exploring", tick);
            }
        }
        return;
    };
    if in_morning {
        // Only someone fed and watered goes to work; a hungry or thirsty person looks for food first.
        if world.people()[idx].energy < 0.6 || world.people()[idx].hydration < 0.6 {
            return;
        }
        let lineage = world.people()[idx].lineage_id;
        if matches!(trade.as_str(), "doctor" | "healer") && world.people()[idx].infection() < 0.10 {
            let patient = world
                .people()
                .iter()
                .filter(|p| p.alive && p.lineage_id == lineage && p.infection() > 0.2)
                .map(|p| (p.x as i32, p.y as i32))
                .filter(|&pos| chebyshev(here, pos) <= WORK_REACH)
                .min_by_key(|&pos| chebyshev(here, pos));
            if let Some(pos) = patient {
                if chebyshev(here, pos) <= 1 {
                    return;
                }
                if set_outing_target(world, idx, pos) {
                    world.people_mut()[idx].think("visiting a sick neighbor", tick);
                    return;
                }
            }
        }
        let Some(place) = workplace_for(world, &lineage, &trade, home) else {
            return;
        };
        if chebyshev(here, place) <= AT_WORK {
            return;
        }
        let target = (
            place.0 + spread(idx, tick, 5, 1),
            place.1 + spread(idx, tick, 6, 1),
        );
        if world.season() == "scarcity" && !winter_commute(&world.people()[idx], target) {
            return;
        }
        if set_outing_target(world, idx, target) {
            world.people_mut()[idx].think("going to work", tick);
        }
    } else if world.people()[idx].energy < 0.5 && chebyshev(here, home) > HOME_REACH {
        // At midday only the hungry walk home to eat; the fed stay where they are.
        let target = (home.0 + spread(idx, tick, 7, 2), home.1 + spread(idx, tick, 8, 2));
        if set_outing_target(world, idx, target) {
            world.people_mut()[idx].think("going home to eat", tick);
        }
    }
}

#[cfg(test)]
#[path = "working_day_tests.rs"]
mod tests;
