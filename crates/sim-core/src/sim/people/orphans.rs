//! Children stay with a familiar guardian after losing both parents.
//! Biological ancestry remains intact when a household takes someone in.

use crate::math::DetMath;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::ports::*;

/// Ticks between checks.
pub(crate) const ORPHAN_STEP: u64 = 120;
/// An orphan hungrier than this is fed.
const HUNGRY: f32 = 0.55;
/// An orphan farther than this from its guardian is called home.
const STRAY: f32 = 7.0;
/// Farthest a guardian may be found, in tiles.
const GUARDIAN_RANGE: f32 = 40.0;

pub(crate) fn tick_orphans(world: &mut impl World) {
    let now = world.now();
    let alive_ids: crate::hashing::FxHashSet<&str> = world
        .people()
        .iter()
        .filter(|o| o.alive)
        .map(|o| o.id.as_str())
        .collect();
    let orphans: Vec<usize> = world
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive)
        .filter(|(_, o)| {
            matches!(
                AgeStage::from_age(o.age, o.max_age),
                AgeStage::Infant | AgeStage::Child
            )
        })
        .filter(|(_, o)| !o.parent_id.is_empty() && o.parent_id != "genesis")
        .filter(|(_, o)| {
            !alive_ids.contains(o.parent_id.as_str())
                && o.father_id.as_deref().is_none_or(|f| !alive_ids.contains(f))
        })
        .map(|(i, _)| i)
        .collect();
    drop(alive_ids);
    if orphans.is_empty() {
        return;
    }
    let guardians: Vec<usize> = world
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && matches!(o.age_stage(), AgeStage::Adult | AgeStage::Elder))
        .map(|(i, _)| i)
        .collect();
    let mut placements = crate::hashing::FxHashMap::default();
    let mut load = vec![0usize; world.people().len()];
    for &i in &orphans {
        let kid = &world.people()[i];
        if let Some(id) = &kid.guardian_id {
            if let Some(&g) = guardians.iter().find(|&&g| world.people()[g].id.as_str() == id) {
                placements.insert(kid.parent_id.clone(), g);
                load[g] += 1;
            }
        }
    }
    for oi in orphans {
        let (ox, oy, lineage) = {
            let o = &world.people()[oi];
            (o.x, o.y, o.lineage_id)
        };
        let guardian = guardians
            .iter()
            .copied()
            .filter_map(|g| {
                let a = &world.people()[g];
                let kid = &world.people()[oi];
                let established = kid.guardian_id.as_deref() == Some(a.id.as_str());
                let family = crate::sim::people::lessons::close_kin(kid, a);
                let sibling = placements.get(&kid.parent_id) == Some(&g);
                let d = (a.x - ox).det_hypot(a.y - oy);
                if d > GUARDIAN_RANGE
                    || (a.lineage_id != lineage && !family && !established && !sibling)
                    || kid.org_trust.get(a.id.as_str()).is_some_and(|&t| t <= -0.2)
                    || (!established
                        && (a.health < 0.45
                            || a.infection() > 0.5
                            || a.fear_level > 0.6
                            || a.journey.is_some()))
                {
                    return None;
                }
                let emergency = kid.energy < 0.25 || kid.hydration < 0.25;
                let can_help = d <= STRAY
                    && ((kid.energy < 0.25 && a.food() > 0) || (kid.hydration < 0.25 && a.water() > 0));
                let rank = (
                    !established,
                    emergency && !can_help,
                    !sibling,
                    !family,
                    load[g] >= 3,
                    !kid.friends.contains_key(a.id.as_str()),
                );
                Some((g, d, rank))
            })
            .min_by(|a, b| a.2.cmp(&b.2).then(a.1.total_cmp(&b.1)).then(a.0.cmp(&b.0)));
        let Some((g, dist, _)) = guardian else {
            continue;
        };
        if dist > STRAY {
            let (gx, gy) = (world.people()[g].x as i32, world.people()[g].y as i32);
            if world.people()[oi].journey.is_none() && world.people()[oi].mounted_vehicle().is_none() {
                world.people_mut()[oi].begin_journey((gx, gy), "following the one who took me in", now);
            }
            continue;
        }
        if world.people()[oi].energy < HUNGRY
            && world.people()[oi].food() == 0
            && (world.people()[g].food() > 1
                || (world.people()[g].food() == 1 && world.people()[g].energy >= 0.7))
        {
            world.people_mut()[g].take_food(1);
            let kid = &mut world.people_mut()[oi];
            kid.energy = (kid.energy + 0.3).min(1.0);
            kid.comfort = (kid.comfort + 0.05).min(1.0);
            world.people_mut()[g].think("feeding an orphan", now);
        }
        if world.people()[oi].hydration < 0.45
            && world.people()[oi].water() == 0
            && (world.people()[g].water() > 1
                || (world.people()[g].water() == 1 && world.people()[g].hydration >= 0.7))
        {
            world.people_mut()[g].take_water(1);
            world.people_mut()[oi].hydration += 0.18;
        }
        let id = world.people()[g].id.to_string();
        if world.people()[oi].guardian_id.as_deref() != Some(&id) {
            load[g] += 1;
            placements.insert(world.people()[oi].parent_id.clone(), g);
            world.people_mut()[oi].guardian_id = Some(id.clone());
            world.people_mut()[oi].home_x = world.people()[g].home_x;
            world.people_mut()[oi].home_y = world.people()[g].home_y;
            let trust = world.people_mut()[oi].org_trust.entry(id).or_default();
            *trust = (*trust + 0.15).min(1.);
            let name = world
                .known_name(lineage.as_str())
                .cloned()
                .unwrap_or_else(|| "a tribe".to_string());
            let who = world.people()[g].name.clone();
            let kid = world.people()[oi].name.clone();
            world.event(
                "life",
                &name,
                &format!("{who} took in {kid}, who had lost both parents"),
            );
        }
    }
}

#[cfg(test)]
#[path = "orphans_tests.rs"]
mod tests;
