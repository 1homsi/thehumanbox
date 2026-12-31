//! Everyday work for people with no workshop to go to. Through the working
//! hours a fed, rested teen or adult goes out to do the work they are best at,
//! or what they and their tribe are short of: fishing from the shore, felling
//! trees, quarrying, picking berries, hunting. They walk to the place, keep at
//! it for part of the day, and come home when their hands are full or the day
//! is done.
//!
//! What someone is good at decides much of what they choose, and choosing it
//! makes them better at it, so families and tribes settle into trades of their
//! own: the coast fishes, the forest edge cuts wood. A small lifelong liking
//! for each kind of work (from the person's id) breaks ties among novices.
//!
//! Each person looks once a minute, at their own minute of the hour, like the
//! working day of the trades (`working_day`).

use super::age_stage::AgeStage;
use crate::organism::gear::Gear;
use crate::organism::insight::When;
use crate::organism::skills::Skill;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::family_outings::set_outing_target;
use crate::sim::people::gear::ready_gear;
use crate::sim::people::ports::*;
use crate::sim::people::tribe_crafts::tribe_craft;
use crate::sim::people::working_day::barred_from_work;
use crate::sim::people::working_day::workplace_for;
use crate::world::tiles::Tile;

/// People set out to work between these fractions of the day.
const WORK_HOURS: (f32, f32) = (0.08, 0.66);
/// How long one stint of work lasts, in ticks (a fifth of a day).
const STINT: u64 = DAY_LENGTH / 5;
/// Farthest place (tiles, Manhattan) someone walks to for a day's work.
const WORK_REACH: i32 = 18;
/// Wood and stone someone carries home before stopping.
const WOOD_LOAD: u8 = 3;
const STONE_LOAD: u8 = 4;
/// Food someone gathers before taking it home.
const FOOD_LOAD: u8 = 3;
/// Berries a basket holds.
const BASKET_LOAD: u8 = 5;
/// Children this close to a parent setting out to work go along to learn.
const APPRENTICE_REACH: i32 = 10;
/// At most this many children follow one parent to work.
const MAX_APPRENTICES: usize = 2;
/// Empty tries in a row before a worker gives up on a spot and moves along.
const MISSES_BEFORE_MOVING: u8 = 6;
/// How far someone walks back to a place their work went well, beyond `WORK_REACH`.
const REMEMBERED_REACH: i32 = WORK_REACH + 8;
/// How far a skilled worker's call reaches the tribe's young who are still
/// finding their trade.
const MASTER_REACH: i32 = 16;
/// A youngster drawn to a kind of work at least this much will go and learn it
/// from a skilled stranger of their tribe.
const DRAWN_TO: f32 = 0.6;
/// A tribe holding less than this much grain per person is short of food.
const LEAN_STORES_PER_HEAD: u32 = 2;
const ROLE_PULL: f32 = 0.12;
const FRUITLESS_WAIT: u64 = 120;

/// The kinds of everyday work, with the skill each one practises.
const WORK: [Skill; 6] = [
    Skill::Farming,
    Skill::Fishing,
    Skill::Woodcutting,
    Skill::Quarrying,
    Skill::Foraging,
    Skill::Hunting,
];

/// A stint of work: what, where, and until when. Runtime only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkPlan {
    pub skill: Skill,
    /// The tile to work from (beside the water, the rock face, the trees...).
    pub spot: (i32, i32),
    pub until: u64,
    /// For field work: the field is ripe and is being brought in, rather than tended.
    pub harvest: bool,
    /// Tries in a row at this spot that came to nothing.
    pub misses: u8,
}

impl WorkPlan {
    /// The action to do at the spot and the thought that goes with it.
    pub fn action(&self) -> (usize, &'static str) {
        match self.skill {
            Skill::Fishing => (28, "fishing"),
            Skill::Woodcutting => (27, "felling trees"),
            Skill::Quarrying => (29, "quarrying stone"),
            Skill::Hunting => (121, "stalking game"),
            Skill::Farming if self.harvest => (35, "harvesting the field"),
            Skill::Farming => (338, "tending crops"),
            _ => (34, "picking berries"),
        }
    }

    /// The thought while walking out to the spot.
    pub fn walking_thought(&self) -> &'static str {
        match self.skill {
            Skill::Fishing => "going fishing",
            Skill::Woodcutting => "going to cut wood",
            Skill::Quarrying => "going to the rock face",
            Skill::Hunting => "going hunting",
            Skill::Farming => "going out to the fields",
            _ => "going foraging",
        }
    }

    /// Close enough to the spot to work there. Felling and quarrying need the
    /// spot itself (on the tree, beside the rock); a shore or berry patch is
    /// workable from a step away, and game from a short stalk.
    pub fn at_spot(&self, here: (i32, i32)) -> bool {
        let reach = match self.skill {
            Skill::Hunting => 3,
            Skill::Fishing | Skill::Foraging => 1,
            _ => 0,
        };
        (self.spot.0 - here.0).abs().max((self.spot.1 - here.1).abs()) <= reach
    }
}

/// A stable liking for each kind of work, 0 to 1, from the person's id.
pub fn liking(id: &str, skill: Skill) -> f32 {
    let mut h: u32 = 2_166_136_261;
    for b in id.bytes().chain(std::iter::once(skill as u8)) {
        h ^= b as u32;
        h = h.wrapping_mul(16_777_619);
    }
    (h % 1000) as f32 / 1000.0
}

/// Whether someone already carries a full load of what `skill` gathers.
fn hands_full(o: &crate::organism::organism::Organism, skill: Skill) -> bool {
    match skill {
        Skill::Woodcutting => o.wood() >= WOOD_LOAD,
        Skill::Quarrying => o.stone() >= STONE_LOAD,
        // A field's crop goes to the tribe's stores, not into their hands.
        Skill::Farming => false,
        // A basket brings home nearly twice what two hands can.
        Skill::Foraging if o.holds(Gear::Basket) => o.food() >= BASKET_LOAD,
        _ => o.food() >= FOOD_LOAD,
    }
}

fn manhattan(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// Ground someone can stand on to work: dry, walkable and not dangerous. A
/// shore beside deep water is fine to fish from, though not a place to wander to.
fn workable_ground(world: &impl World, x: i32, y: i32) -> bool {
    let t = world.tile(x, y);
    t.walkable() && t != Tile::Fire && !world.land().is_wet(t, x, y) && world.land().hazard_at(x, y) < 0.45
}

/// A dry tile next to `kind` within `reach` of `from`, nearest first.
fn land_beside(world: &impl World, from: (i32, i32), kind: Tile, reach: i32) -> Option<(i32, i32)> {
    let mut best: Option<((i32, i32), i32)> = None;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let p = (from.0 + dx, from.1 + dy);
            let d = dx.abs() + dy.abs();
            if d > reach || best.is_some_and(|(_, bd)| d >= bd) {
                continue;
            }
            if world.tile(p.0, p.1) != kind {
                continue;
            }
            let dry = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .map(|(ax, ay)| (p.0 + ax, p.1 + ay))
                .filter(|&q| workable_ground(world, q.0, q.1))
                .min_by_key(|&q| manhattan(q, from));
            if let Some(q) = dry {
                best = Some((q, d));
            }
        }
    }
    best.map(|(q, _)| q)
}

/// The nearest tile of `kind` within `reach` of `from`.
fn nearest_tile(world: &impl World, from: (i32, i32), kind: Tile, reach: i32) -> Option<(i32, i32)> {
    let mut best: Option<((i32, i32), i32)> = None;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let d = dx.abs() + dy.abs();
            if d > reach || best.is_some_and(|(_, bd)| d >= bd) {
                continue;
            }
            if world.tile(from.0 + dx, from.1 + dy) == kind {
                best = Some(((from.0 + dx, from.1 + dy), d));
            }
        }
    }
    best.map(|(p, _)| p)
}

/// Where `skill` can be worked from near `from`, if anywhere.
/// The tribe's nearest field that wants work: a ripe one first (with
/// `true`), else a growing one to tend.
fn field_to_work(
    world: &impl World,
    idx: usize,
    lineage: &str,
    from: (i32, i32),
) -> Option<((i32, i32), bool)> {
    world
        .fields(lineage)
        .filter(|f| !f.harvested)
        .map(|f| (f.at, f.ripe))
        .filter(|&(p, _)| manhattan(p, from) <= WORK_REACH && accepts_work_site(world, idx, p))
        .min_by_key(|&(p, ripe)| (!ripe, manhattan(p, from), p))
}

// Ignore faint hearsay. A fresh warning, active hazard or route failure
// outweighs a proven location until the warning fades or the path clears.
pub(crate) fn accepts_work_site(world: &impl World, idx: usize, p: (i32, i32)) -> bool {
    let o = &world.people()[idx];
    Map::in_bounds(p.0, p.1)
        && world.land().hazard_at(p.0, p.1) < 0.45
        && world.tile(p.0, p.1) != Tile::Fire
        && o.danger_memory.get(&p).copied().unwrap_or_default() < 0.35
        && !o.route.borrow().recently_blocked(p)
}

fn work_spot(world: &impl World, idx: usize, skill: Skill, from: (i32, i32)) -> Option<(i32, i32)> {
    match skill {
        Skill::Fishing => land_beside(world, from, Tile::Water, WORK_REACH),
        Skill::Quarrying => land_beside(world, from, Tile::Rock, WORK_REACH),
        Skill::Woodcutting => nearest_tile(world, from, Tile::Grass, WORK_REACH),
        Skill::Foraging => nearest_tile(world, from, Tile::Food, WORK_REACH),
        Skill::Hunting => world
            .game()
            .filter(|&p| manhattan(p, from) <= WORK_REACH)
            .filter(|&p| accepts_work_site(world, idx, p))
            .min_by_key(|&p| (manhattan(p, from), p)),
        _ => None,
    }
}

/// How much `idx` wants to do `skill` today: skill, liking, and need.
fn work_score(
    world: &impl World,
    idx: usize,
    skill: Skill,
    food_short: bool,
    role: Option<Skill>,
    now: &[When],
) -> f32 {
    let o = &world.people()[idx];
    let mut timing = o.insights.work_pull(skill, now);
    if food_short && matches!(skill, Skill::Fishing | Skill::Foraging | Skill::Hunting) {
        // The hungry do not wait for a better season.
        timing = timing.max(0.0);
    }
    let need = match skill {
        Skill::Fishing | Skill::Foraging | Skill::Hunting if food_short => 0.3,
        Skill::Quarrying if o.fetch_stone_until > world.now() => 0.3,
        Skill::Woodcutting if o.wood() == 0 => 0.1,
        // A ripe field waits for nobody; a growing one can use the hands.
        Skill::Farming => match field_to_work(world, idx, &o.lineage_id, (o.x as i32, o.y as i32)) {
            Some((_, true)) => 0.5,
            Some((_, false)) => 0.1,
            None => -1.0,
        },
        _ => 0.0,
    };
    // The tribe's own craft pulls a little: it is what everyone around them does.
    let tradition = if tribe_craft(world, &o.lineage_id) == Some(skill) {
        0.1
    } else {
        0.0
    } + o.boons.calling(skill.name())
        + if role == Some(skill) && (!food_short || skill.feeds()) {
            ROLE_PULL
        } else {
            0.0
        };
    // A place they know works makes the work easier to choose.
    let known_place = o.skills.good_spot(skill).map_or(0.0, |(_, sure)| sure * 0.2);
    o.skills.level(skill)
        + 0.25 * liking(&o.id, skill)
        + o.skills.feeling(skill)
        + need
        + tradition
        + known_place
        // What they believe about this hour, this weather and this season.
        + timing
}

/// Whether `idx` is free and fit for a stint of work.
fn free_to_work(world: &impl World, idx: usize) -> bool {
    let o = &world.people()[idx];
    o.alive
        && o.work.is_none()
        && o.shift.is_none()
        && o.visiting.is_none()
        && o.journey.is_none()
        && o.wander_target.is_none()
        && o.mounted_vehicle().is_none()
        && o.fear_level < 0.5
        && o.energy > 0.55
        && o.hydration > 0.55
        && o.health > 0.5
        && o.sleep_debt < 0.4
        && matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult)
        && !barred_from_work(world, o)
}

/// In the working hours, sends a free, fit person without a workshop out to work.
pub(crate) fn assign_daily_work(world: &mut impl World, idx: usize) {
    let tick = world.now();
    let on_schedule = world.on_minute(60, idx as u64 + 30);
    // A field can ripen between check-ins; someone working it notices at
    // once instead of standing over a ripe crop until the next one.
    let in_the_fields = world.people()[idx]
        .work
        .is_some_and(|plan| plan.skill == Skill::Farming);
    let looking = world.people()[idx].work.is_none()
        && tick >= world.people()[idx].work_sought + FRUITLESS_WAIT
        && world.on_minute(20, idx as u64 + 10);
    let cut_off = world.people()[idx]
        .work
        .is_some_and(|plan| !accepts_work_site(world, idx, plan.spot));
    if cut_off {
        tend_daily_work(world, idx);
        return;
    }
    if !on_schedule && !in_the_fields && !looking {
        return;
    }
    tend_daily_work(world, idx);
    if !on_schedule && !looking {
        return;
    }
    let phase = (tick % DAY_LENGTH) as f32 / DAY_LENGTH as f32;
    if !(WORK_HOURS.0..WORK_HOURS.1).contains(&phase) || !free_to_work(world, idx) {
        return;
    }
    let lineage = world.people()[idx].lineage_id;
    let home = (
        world.people()[idx].home_x as i32,
        world.people()[idx].home_y as i32,
    );
    // A tradesperson with a workshop goes there instead (`working_day`).
    if let Some(trade) = world.people()[idx].specialty().map(str::to_owned) {
        if workplace_for(world, &lineage, &trade, home).is_some() {
            return;
        }
    }
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    world.people_mut()[idx].work_sought = tick;
    let members = world
        .people()
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
        .count() as u32;
    // A tribe that remembers a hungry winter gathers food all autumn.
    let laying_by = world.season() == "decline" && world.remembers_hard_winter(&lineage);
    let food_short = world.stores(&lineage) < members * LEAN_STORES_PER_HEAD
        || world.people()[idx].energy < 0.75
        || laying_by;
    let role = world.town_skill(idx);
    let now = world.work_circumstances();
    let mut ranked: Vec<(Skill, f32)> = WORK
        .into_iter()
        .map(|s| (s, work_score(world, idx, s, food_short, role, &now)))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    for (skill, _) in ranked {
        // Nothing to go out for with hands already full of it.
        if hands_full(&world.people()[idx], skill) {
            continue;
        }
        // Work they still dread is not on the list at all.
        if world.people()[idx].skills.dreads(skill) {
            continue;
        }
        // A place this work went well before comes first, if it still serves.
        let remembered = world.people()[idx]
            .skills
            .good_spot(skill)
            .map(|(p, _)| p)
            .filter(|&p| {
                skill != Skill::Farming
                    && manhattan(p, here) <= REMEMBERED_REACH
                    && spot_still_good(world, skill, p)
                    && accepts_work_site(world, idx, p)
            });
        let (spot, harvest) = if skill == Skill::Farming {
            let lineage = world.people()[idx].lineage_id;
            match field_to_work(world, idx, &lineage, here) {
                Some(field) => field,
                None => continue,
            }
        } else {
            match remembered.or_else(|| work_spot(world, idx, skill, here)) {
                Some(spot) => (spot, false),
                None => continue,
            }
        };
        let spot = if accepts_work_site(world, idx, spot) {
            spot
        } else {
            let Some(alternate) = spot_further_along(world, idx, skill, spot, spot, 3) else {
                continue;
            };
            if manhattan(here, alternate) > WORK_REACH {
                continue;
            }
            alternate
        };
        world.people_mut()[idx].work = Some(WorkPlan {
            skill,
            spot,
            until: tick + STINT.max(world.turn_every() + 1),
            harvest,
            misses: 0,
        });
        world.people_mut()[idx].work_sought = 0;
        ready_gear(world, idx, skill);
        take_apprentices(world, idx, skill, spot);
        if remembered.is_some() {
            let thought = format!("going back to my {} spot", skill.name());
            world.people_mut()[idx].think(&thought, tick);
        } else {
            let thought = world.people()[idx]
                .work
                .map(|p| p.walking_thought())
                .unwrap_or("");
            world.people_mut()[idx].think(thought, tick);
        }
        return;
    }
}

/// A parent setting out to work takes their free children along to watch
/// and learn (`agents::skills` teaches watchers, twice as fast from a parent).
fn take_apprentices(world: &mut impl World, idx: usize, skill: Skill, spot: (i32, i32)) {
    if world.has_law(&world.people()[idx].lineage_id, Law::ChildLabour) {
        return;
    }
    let tick = world.now();
    let parent_id = world.people()[idx].id;
    let parent_name = world.people()[idx].name.clone();
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let free = |o: &crate::organism::organism::Organism| {
        o.alive
            && o.work.is_none()
            && o.journey.is_none()
            && o.wander_target.is_none()
            && o.energy > 0.5
            && o.hydration > 0.5
    };
    // Their own children first, then (for a skilled worker) the tribe's
    // young who have no one at home to learn the work from, if the work
    // draws them: skills spread beyond the families that have them.
    let mut candidates: Vec<(usize, bool)> = world
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            manhattan((o.x as i32, o.y as i32), here) <= APPRENTICE_REACH
                && free(o)
                && (o.parent_id == parent_id || o.father_id.as_deref() == Some(parent_id.as_str()))
                && matches!(o.age_stage(), AgeStage::Child | AgeStage::Teen)
        })
        .map(|(i, _)| (i, true))
        .collect();
    let worker_level = world.people()[idx].skills.level(skill);
    if worker_level >= crate::organism::skills::SKILLED {
        let lineage = world.people()[idx].lineage_id;
        let youngsters: Vec<usize> = world
            .people()
            .iter()
            .enumerate()
            .filter(|&(i, o)| {
                i != idx
                    && o.lineage_id == lineage
                    && manhattan((o.x as i32, o.y as i32), here) <= MASTER_REACH
                    && free(o)
                    && o.age_stage() == AgeStage::Teen
                    && !candidates.iter().any(|&(c, _)| c == i)
                    && o.skills.level(skill) + 0.2 < worker_level
                    && liking(&o.id, skill) >= DRAWN_TO
            })
            .map(|(i, _)| i)
            .filter(|&i| !has_skilled_parent(world, i, skill))
            .collect();
        candidates.extend(youngsters.into_iter().map(|y| (y, false)));
    }
    // A slot goes only to someone who can get to the work.
    let mut placed = 0;
    for (child, own) in candidates {
        if placed == MAX_APPRENTICES {
            break;
        }
        // They stand a step or two off the work, where they can see it.
        let beside = (spot.0 + 1 - placed as i32 * 2, spot.1 + 1);
        let target = if workable_ground(world, beside.0, beside.1) {
            beside
        } else {
            spot
        };
        // A shore is fine to stand on to watch, though not a place to wander to.
        if !workable_ground(world, target.0, target.1)
            || !accepts_work_site(world, child, target)
            || !accepts_work_site(world, child, spot)
        {
            continue;
        }
        placed += 1;
        world.people_mut()[child].wander_target = Some(target);
        let thought = format!("following {} to learn {}", parent_name, skill.name());
        world.people_mut()[child].think(&thought, tick);
        // Going to learn a kind of work from someone not their own is a turn
        // in a youngster's life, told once for each kind of work.
        let told = format!("a skilled {}", skill.worker());
        let already = world.people()[child]
            .life_log
            .iter()
            .any(|e| e.text.starts_with("went to learn from") && e.text.ends_with(&told));
        if !own && !already {
            world.people_mut()[child].log_life_rel(
                tick,
                "learned",
                format!("went to learn from {}, {}", parent_name, told),
                Some(parent_id.to_string()),
                Some(parent_name.clone()),
            );
        }
    }
}

/// Whether `spot` can still be worked for `skill`: the water, rock, tree or
/// berries are still there. Game moves, so no hunting spot is kept.
pub(crate) fn spot_still_good(world: &impl World, skill: Skill, spot: (i32, i32)) -> bool {
    let beside = |kind: Tile, reach: i32| {
        (-reach..=reach).any(|dx| (-reach..=reach).any(|dy| world.tile(spot.0 + dx, spot.1 + dy) == kind))
    };
    match skill {
        Skill::Fishing => workable_ground(world, spot.0, spot.1) && beside(Tile::Water, 1),
        Skill::Quarrying => workable_ground(world, spot.0, spot.1) && beside(Tile::Rock, 1),
        Skill::Woodcutting => world.tile(spot.0, spot.1) == Tile::Grass,
        Skill::Foraging => beside(Tile::Food, 2),
        _ => false,
    }
}

/// Another place to do `skill`, near `from` but at least `gap` tiles from `avoid`.
fn spot_further_along(
    world: &impl World,
    idx: usize,
    skill: Skill,
    from: (i32, i32),
    avoid: (i32, i32),
    gap: i32,
) -> Option<(i32, i32)> {
    const REACH: i32 = 10;
    let worker = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let mut best: Option<((i32, i32), i32)> = None;
    for dy in -REACH..=REACH {
        for dx in -REACH..=REACH {
            let p = (from.0 + dx, from.1 + dy);
            let d = dx.abs() + dy.abs();
            if d > REACH
                || manhattan(p, worker) > WORK_REACH
                || manhattan(p, avoid) < gap
                || best.is_some_and(|(_, bd)| d >= bd)
            {
                continue;
            }
            if workable_ground(world, p.0, p.1)
                && spot_still_good(world, skill, p)
                && accepts_work_site(world, idx, p)
            {
                best = Some((p, d));
            }
        }
    }
    best.map(|(p, _)| p)
}

/// Learns from one try at the day's work: the place is remembered or worn
/// out, and a worker whose spot keeps coming up empty moves along.
pub(crate) fn note_work_outcome(world: &mut impl World, idx: usize, skill: Skill, succeeded: bool) {
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let Some(mut plan) = world.people()[idx]
        .work
        .filter(|p| p.skill == skill && p.at_spot(here))
    else {
        return;
    };
    if skill != Skill::Hunting {
        world.people_mut()[idx]
            .skills
            .note_spot(skill, plan.spot, succeeded);
    }
    plan.misses = if succeeded {
        0
    } else {
        plan.misses.saturating_add(1)
    };
    if plan.misses >= MISSES_BEFORE_MOVING {
        let tick = world.now();
        world.people_mut()[idx].skills.forget_spot_at(skill, plan.spot);
        match spot_further_along(world, idx, skill, plan.spot, plan.spot, 4) {
            Some(next) => {
                plan.spot = next;
                plan.misses = 0;
                world.people_mut()[idx].think("nothing here; trying further along", tick);
            }
            None => {
                world.people_mut()[idx].work = None;
                world.people_mut()[idx].think("nothing to be had here today", tick);
                return;
            }
        }
    }
    world.people_mut()[idx].work = Some(plan);
}

/// Whether a living parent of `idx` is at least handy at `skill`, so the
/// youngster can learn it at home.
fn has_skilled_parent(world: &impl World, idx: usize, skill: Skill) -> bool {
    let o = &world.people()[idx];
    world.people().iter().any(|p| {
        p.alive
            && (p.id == o.parent_id || o.father_id.as_deref() == Some(p.id.as_str()))
            && p.skills.level(skill) >= crate::organism::skills::HANDY
    })
}

/// Ends a stint that is over, full-handed, or out of work, and keeps the
/// spot on something that can still be worked.
fn tend_daily_work(world: &mut impl World, idx: usize) {
    let tick = world.now();
    let Some(plan) = world.people()[idx].work else {
        return;
    };
    let o = &world.people()[idx];
    let full = hands_full(o, plan.skill);
    let spent = !o.alive || tick >= plan.until || world.is_night() || o.energy < 0.35 || o.hydration < 0.35;
    if full {
        let home = (o.home_x as i32, o.home_y as i32);
        world.people_mut()[idx].work = None;
        if set_outing_target(world, idx, home) {
            world.people_mut()[idx].think("carrying the day's work home", tick);
        }
        return;
    }
    if spent {
        world.people_mut()[idx].work = None;
        return;
    }
    // Field work follows the field: a tended field that ripened is brought in,
    // and one brought in sends the worker to the next field or home.
    if plan.skill == Skill::Farming {
        let lineage = world.people()[idx].lineage_id;
        let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
        world.people_mut()[idx].work =
            field_to_work(world, idx, &lineage, here).map(|(spot, harvest)| WorkPlan {
                spot,
                harvest,
                ..plan
            });
        return;
    }
    if !accepts_work_site(world, idx, plan.spot) {
        let alternate = if plan.skill == Skill::Hunting {
            work_spot(world, idx, plan.skill, (o.x as i32, o.y as i32))
        } else {
            spot_further_along(world, idx, plan.skill, plan.spot, plan.spot, 3)
        };
        world.people_mut()[idx].work = alternate.map(|spot| WorkPlan {
            spot,
            misses: 0,
            ..plan
        });
        world.people_mut()[idx].think(
            if alternate.is_some() {
                "looking for a safer place to work"
            } else {
                "heading away from danger"
            },
            tick,
        );
        return;
    }
    // The tree was felled or the berries picked: move to the next one close by.
    let used_up = match plan.skill {
        Skill::Woodcutting => world.tile(plan.spot.0, plan.spot.1) != Tile::Grass,
        Skill::Foraging => nearest_tile(world, plan.spot, Tile::Food, 2).is_none(),
        Skill::Hunting => true,
        _ => false,
    };
    if used_up {
        let next = match plan.skill {
            Skill::Hunting => work_spot(world, idx, Skill::Hunting, (o.x as i32, o.y as i32)),
            Skill::Woodcutting => nearest_tile(world, plan.spot, Tile::Grass, 6),
            _ => nearest_tile(world, plan.spot, Tile::Food, 6),
        };
        world.people_mut()[idx].work = next
            .filter(|&p| accepts_work_site(world, idx, p))
            .map(|spot| WorkPlan { spot, ..plan });
    }
}

#[cfg(test)]
#[path = "daily_work_tests.rs"]
mod tests;
