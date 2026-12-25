//! What families do with their idle time.
//!
//! A child keeps close to the nearest available parent. When neither is available it
//! keeps close to the family home. Near that anchor, a child plays with a
//! child of the same lineage who is also close by, so small groups form
//! around the homes. An elder sits beside the campfire at night, and the
//! children who gather there learn a little from them.
//!
//! Short social walks use precise intents. Longer trips use wander targets, so
//! the choice of action still decides how a person moves. Positioning comes
//! first: the learning bonus is small.

use super::age_stage::AgeStage;
use crate::hashing::FxHashMap;
use crate::organism::mind::{Intent, Purpose};
use crate::sim::people::ports::*;
use crate::sim::people::wander::is_good_land_target;
use crate::sim::people::working_day::local_school;
use crate::world::tiles::Tile;

/// A child further than this from its anchor (mother, father or home) is walked back to it.
const KEEP_CLOSE: i32 = 4;
/// Playmates must be this close to the anchor, so play stays near home.
const PLAY_RANGE: i32 = 4;
/// How far an elder will walk to reach a campfire at night.
const FIRE_REACH: i32 = 8;
/// Children this close to an elder who sits by the fire may learn from them.
const LESSON_RANGE: i32 = 3;
/// Literacy a child gains per lesson by the fire. Small on purpose.
const LESSON_LITERACY: f32 = 0.0006;

pub(crate) fn chebyshev(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// A deterministic offset in `-range..=range`, different for each person and tick.
pub(crate) fn spread(idx: usize, tick: u64, salt: u64, range: i32) -> i32 {
    let h = (idx as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(tick.wrapping_mul(31))
        .wrapping_add(salt.wrapping_mul(7919));
    let span = (2 * range + 1) as u64;
    (h % span) as i32 - range
}

/// Gives an idle person somewhere to be. Does nothing for anyone already walking somewhere.
pub(crate) fn assign_family_outing(
    world: &mut impl World,
    idx: usize,
    spatial: &impl Nearby,
    org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
) {
    {
        let o = &world.people()[idx];
        if !o.alive
            || (o.age_stage() == AgeStage::Child
                && super::routine::lunch_break(world.now() % crate::sim::cosmos::DAY_LENGTH))
            || o.journey.is_some()
            || o.intent.is_some()
            || o.wander_target.is_some()
            || o.energy < 0.35
            || o.hydration < 0.35
            || o.fear_level > 0.5
        {
            return;
        }
    }
    match AgeStage::from_age(world.people()[idx].age, world.people()[idx].max_age) {
        AgeStage::Infant => keep_with_anchor(world, idx, spatial, org_idx_by_id, false),
        AgeStage::Child => keep_with_anchor(world, idx, spatial, org_idx_by_id, true),
        AgeStage::Elder if world.is_night() => sit_by_the_fire(world, idx, spatial),
        AgeStage::Adult | AgeStage::Teen if world.weather_kind() < 2 && world.on_minute(90, idx as u64) => {
            if world.is_night() {
                join_fire(world, idx);
            } else {
                walk_with_partner(world, idx, org_idx_by_id);
            }
        }
        _ => {}
    }
}

// Ordinary wander targets are discarded within six tiles. Once both paths
// are checked, promote each short walk to an exact, interruptible intent.
fn start_social_walk(world: &mut impl World, idx: usize, thought: &'static str) {
    let purpose = if world.is_night() {
        Purpose::Home
    } else {
        Purpose::Play
    };
    let now = world.now();
    let o = &mut world.people_mut()[idx];
    let Some(target) = o.wander_target.take() else {
        return;
    };
    let here = (o.x as i32, o.y as i32);
    o.intent = Some(Intent::new(purpose, here, target, 0, None, thought, now));
    o.think(thought, now);
}

fn join_fire(world: &mut impl World, idx: usize) {
    let o = &world.people()[idx];
    let here = (o.x as i32, o.y as i32);
    let Some(fire) = world.land().nearest_visible(o, Tile::Campfire, FIRE_REACH) else {
        return;
    };
    let seats = [
        (1, 0),
        (0, 1),
        (-1, 0),
        (0, -1),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ];
    if chebyshev(here, fire) <= 1 {
        return;
    }
    for k in 0..seats.len() {
        let (dx, dy) = seats[(idx + k) % seats.len()];
        if set_outing_target(world, idx, (fire.0 + dx, fire.1 + dy)) {
            start_social_walk(world, idx, "gathering by the fire");
            break;
        }
    }
}

fn walk_with_partner(world: &mut impl World, idx: usize, ids: &FxHashMap<crate::intern::Sym, usize>) {
    let o = &world.people()[idx];
    let Some(&mate) = o.partner_id.as_deref().and_then(|id| ids.get(id)) else {
        return;
    };
    let other = &world.people()[mate];
    if !other.alive
        || other.partner_id.as_deref() != Some(o.id.as_str())
        || other.fear_level > 0.5
        || other.energy < 0.35
        || other.hydration < 0.35
        || other.journey.is_some()
        || other.intent.is_some()
        || other.wander_target.is_some()
        || idx == mate
    {
        return;
    }
    let here = (o.x as i32, o.y as i32);
    let there = (other.x as i32, other.y as i32);
    if chebyshev(here, there) > 3 {
        return;
    }
    let tick = world.now();
    // Reserve two neighbouring destinations together. Never leave either partner
    // committed to a walk if the other side of the path is blocked.
    let step = if spread(idx, tick, 4, 2) > 0 { 2 } else { -2 };
    let target = (here.0 + step, here.1 + spread(idx, tick, 3, 1));
    let beside = (target.0, target.1 + if there.1 > here.1 { 1 } else { -1 });
    if set_outing_target(world, idx, target) {
        if set_outing_target(world, mate, beside) {
            for i in [idx, mate] {
                start_social_walk(world, i, "walking hand in hand");
            }
        } else {
            world.people_mut()[idx].wander_target = None;
        }
    }
}

/// Do not send a child after a parent leaving on an expedition.
fn living_guardian(
    world: &impl World,
    idx: usize,
    org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
) -> Option<usize> {
    let o = &world.people()[idx];
    [Some(o.parent_id.as_str()), o.father_id.as_deref()]
        .into_iter()
        .flatten()
        .filter(|id| !id.is_empty())
        .filter_map(|id| org_idx_by_id.get(id).copied())
        .filter(|&g| {
            let parent = &world.people()[g];
            g != idx
                && parent.alive
                && parent.journey.is_none()
                && parent.water_ticks == 0
                && parent.mounted_vehicle().is_none()
                && !o
                    .route
                    .borrow()
                    .recently_blocked((parent.x as i32, parent.y as i32))
        })
        .min_by_key(|&g| {
            let parent = &world.people()[g];
            chebyshev((o.x as i32, o.y as i32), (parent.x as i32, parent.y as i32))
        })
}

/// Keeps a child (or an infant, which does not play) beside its anchor, and lets a child play with a playmate near it.
fn keep_with_anchor(
    world: &mut impl World,
    idx: usize,
    spatial: &impl Nearby,
    org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
    may_play: bool,
) {
    let tick = world.now();
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    // In school hours a child's anchor is the school of its tribe (see `working_day`), not its mother.
    let pupil = &world.people()[idx];
    let lid = pupil.lineage_id;
    let school = if may_play && pupil.infection() < 0.4 && pupil.energy >= 0.4 && pupil.hydration >= 0.4 {
        local_school(world, idx)
    } else {
        None
    };
    let anchor = match (school, living_guardian(world, idx, org_idx_by_id)) {
        (Some(s), _) => s,
        (None, Some(g)) => (world.people()[g].x as i32, world.people()[g].y as i32),
        (None, None) => (
            world.people()[idx].home_x as i32,
            world.people()[idx].home_y as i32,
        ),
    };
    if chebyshev(here, anchor) > KEEP_CLOSE {
        let target = (
            anchor.0 + spread(idx, tick, 1, 1),
            anchor.1 + spread(idx, tick, 2, 1),
        );
        if school.is_some() {
            if set_outing_target(world, idx, target) {
                world.people_mut()[idx].think("going to school", tick);
            }
            return;
        }
        // A single random offset can land in water or inside a wall.
        // Try the rest of the doorstep before abandoning the reunion.
        let nearby = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (anchor.0 + dx, anchor.1 + dy)));
        for site in std::iter::once(target).chain(nearby) {
            let tile = world.tile(site.0, site.1);
            if !tile.walkable() || tile == Tile::Ice || world.land().is_wet(tile, site.0, site.1) {
                continue;
            }
            if set_outing_target(world, idx, site) {
                if chebyshev(here, anchor) <= KEEP_CLOSE + 2 {
                    start_social_walk(world, idx, "returning to family");
                }
                break;
            }
        }
        return;
    }
    if !may_play
        || world.weather_kind() >= 2
        || world.is_night()
        || school.is_some()
        || !world.on_minute(120, idx as u64 % 60)
    {
        return;
    }
    let mate = spatial
        .query(anchor.0, anchor.1, PLAY_RANGE + 2)
        .into_iter()
        .filter(|&i| i != idx)
        .filter(|&i| {
            let o = &world.people()[i];
            o.alive
                && o.energy >= 0.35
                && o.hydration >= 0.35
                && o.fear_level <= 0.5
                && o.journey.is_none()
                && o.intent.is_none()
                && o.lineage_id == lid
                && AgeStage::from_age(o.age, o.max_age) == AgeStage::Child
                && chebyshev((o.x as i32, o.y as i32), anchor) <= PLAY_RANGE
        })
        .min_by_key(|&i| {
            let o = &world.people()[i];
            ((o.x as i32 - here.0).abs() + (o.y as i32 - here.1).abs(), i)
        });
    if let Some(mate) = mate {
        let target = (world.people()[mate].x as i32, world.people()[mate].y as i32);
        // A tag at arm's length reverses the chase. Keep the escape inside
        // the guardian's play area, even at the edge of the village.
        if chebyshev(target, here) <= 1 && world.people()[mate].wander_target.is_none() {
            for (dx, dy) in [(2, 0), (0, 2), (-2, 0), (0, -2)]
                .into_iter()
                .cycle()
                .skip((tick / 120) as usize % 4)
                .take(4)
            {
                let escape = (here.0 + dx, here.1 + dy);
                if chebyshev(escape, anchor) <= PLAY_RANGE
                    && chebyshev(escape, target) >= 2
                    && set_outing_target(world, idx, escape)
                {
                    if set_outing_target(world, mate, here) {
                        start_social_walk(world, idx, "running away in tag");
                        start_social_walk(world, mate, "playing tag");
                        return;
                    }
                    world.people_mut()[idx].wander_target = None;
                }
            }
        }
        if set_outing_target(world, idx, target) {
            start_social_walk(world, idx, "playing with friends");
        }
    }
}

/// An elder with no other business walks to the nearest campfire after dark and sits beside it.
/// Children who gather there learn a little from them (see `teach_by_the_fire`).
fn sit_by_the_fire(world: &mut impl World, idx: usize, spatial: &impl Nearby) {
    let tick = world.now();
    if world.on_minute(90, idx as u64) {
        let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
        if let Some(fire) = world
            .land()
            .nearest_visible(&world.people()[idx], Tile::Campfire, FIRE_REACH)
        {
            if chebyshev(here, fire) > 1 && set_outing_target(world, idx, fire) {
                world.people_mut()[idx].think("sitting by the fire", tick);
            }
        }
    }
    if world.on_minute(30, idx as u64) {
        teach_by_the_fire(world, idx, spatial);
    }
}

/// Children within reach of an elder who sits by the fire gain a little
/// literacy, and the old ways of the work the elder is best at.
fn teach_by_the_fire(world: &mut impl World, idx: usize, spatial: &impl Nearby) {
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let at_fire =
        (-1i32..=1).any(|dx| (-1i32..=1).any(|dy| world.tile(here.0 + dx, here.1 + dy) == Tile::Campfire));
    if !at_fire {
        return;
    }
    let lid = world.people()[idx].lineage_id;
    let pupils: Vec<usize> = spatial
        .query(here.0, here.1, LESSON_RANGE + 1)
        .into_iter()
        .filter(|&i| {
            let o = &world.people()[i];
            i != idx
                && o.alive
                && o.lineage_id == lid
                && AgeStage::from_age(o.age, o.max_age) == AgeStage::Child
                && chebyshev((o.x as i32, o.y as i32), here) <= LESSON_RANGE
        })
        .collect();
    for &p in &pupils {
        let pupil = &mut world.people_mut()[p];
        pupil.practise_reading(LESSON_LITERACY, 1.0);
    }
    pass_on_the_old_ways(world, idx, &pupils);
    tell_of_a_loss(world, idx, &pupils);
}

/// An elder who still heeds what a death taught them tells the children
/// of it, and the children take a share of the caution.
fn tell_of_a_loss(world: &mut impl World, idx: usize, pupils: &[usize]) {
    use crate::organism::lessons::TOLD;
    let Some(&lesson) = world.people()[idx].lessons().heeded().first() else {
        return;
    };
    if pupils.is_empty() {
        return;
    }
    let told = world.people()[idx].lessons().strength(lesson) * TOLD;
    let tick = world.now();
    let thought = format!("telling the children of {}", lesson.told_as());
    world.people_mut()[idx].think(&thought, tick);
    for &p in pupils {
        world.people_mut()[p].lessons_mut().learn(lesson, told);
    }
}

/// A skilled elder tells the children by the fire how the work is done: half
/// what watching it done would teach, and never past the elder.
fn pass_on_the_old_ways(world: &mut impl World, idx: usize, pupils: &[usize]) {
    use crate::organism::skills;
    let Some((skill, level)) = world.people()[idx]
        .skills
        .best()
        .filter(|&(_, l)| l >= skills::SKILLED)
    else {
        return;
    };
    if pupils.is_empty() {
        return;
    }
    let tick = world.now();
    let elder_id = world.people()[idx].id;
    let elder_name = world.people()[idx].name.clone();
    let thought = format!("telling the children how {} is done", skill.name());
    world.people_mut()[idx].think(&thought, tick);
    for &p in pupils {
        let (before, after) = {
            let o = &mut world.people_mut()[p];
            let aptitude = skills::aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
            let before = o.skills.level(skill);
            o.skills.set(
                skill,
                before + skills::watching_gain(before, level, aptitude) * 0.5,
            );
            (before, o.skills.level(skill))
        };
        // The first telling of a kind of work is remembered, whatever the
        // child already knew of it.
        let told = format!("heard the old ways of {} from", skill.name());
        let first = !world.people()[p]
            .life_log
            .iter()
            .any(|e| e.text.starts_with(&told));
        if after > before && first {
            world.people_mut()[p].log_life_rel(
                tick,
                "learned",
                format!("{} {}", told, elder_name),
                Some(elder_id.to_string()),
                Some(elder_name.clone()),
            );
        }
    }
}

/// Sets a walk toward `target` when it is a reachable land tile and the person has not just been blocked on the way.
pub(crate) fn set_outing_target(world: &mut impl World, idx: usize, target: (i32, i32)) -> bool {
    if !is_good_land_target(world, target.0, target.1)
        || world.people()[idx].route.borrow().recently_blocked(target)
    {
        return false;
    }
    world.people_mut()[idx].wander_target = Some(target);
    true
}

#[cfg(test)]
#[path = "family_outings_tests.rs"]
mod tests;
