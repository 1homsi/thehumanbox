//! Swimming. Time in the water makes a swimmer: the young learn fastest, and faster still beside someone
//! who already can. Someone who swims well tires slowly, keeps their head in deep water, and goes in after
//! a neighbour who is drowning. In cold water even they last only half as well.

use crate::organism::organism::Organism;
use crate::organism::skills::aptitude;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::ports::*;
use crate::sim::people::wander::nearest_land_from;
use crate::world::tiles::Tile;

/// What one spell of practice teaches an adult who has never swum.
const LESSON: f32 = 0.02;
/// The same for one tick spent out of their depth or crossing.
const IN_THE_WATER: f32 = 0.001;
/// Longest a dip lasts, in ticks: a raced turn stands for more, but nobody spends all of it in the water.
const DIP: u64 = 12;
/// How much faster people learn beside a swimmer.
const TAUGHT: f32 = 2.5;
/// Someone this good can teach.
const TEACHES: f32 = 0.5;
/// Someone this good goes in after the drowning, from this far.
const RESCUES: f32 = 0.45;
const RESCUE_REACH: f32 = 5.0;
/// How near a learner has to be to a swimmer.
const BESIDE: f32 = 4.0;
/// Good enough to say they can swim.
const CAN_SWIM: f32 = 0.2;
/// Water colder than this (degrees) saps a swimmer.
const COLD_WATER: f32 = 8.0;

pub(crate) fn water_is_cold(world: &impl World, x: i32, y: i32) -> bool {
    world.land().temp_at(x, y) + world.season_temperature_now() < COLD_WATER
}

pub(crate) fn beside(world: &impl World, a: usize, b: usize, reach: f32) -> bool {
    let (a, b) = (&world.people()[a], &world.people()[b]);
    (a.x - b.x).abs().max((a.y - b.y).abs()) <= reach
}

fn swims_better(world: &mut impl World, idx: usize, gain: f32) {
    let o = &mut world.people_mut()[idx];
    let gain = gain * aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
    o.swim = (o.swim + gain * (1.0 - o.swim)).clamp(0.0, 1.0);
    if o.swim >= CAN_SWIM && o.discover("swimming") {
        o.log_event("learned to swim".into());
    }
}

/// A person practises swimming for `spells`, and the young ones of their tribe beside them learn by it.
pub(crate) fn practise_swimming(world: &mut impl World, idx: usize, spells: f32) {
    let tribe = world.people()[idx].lineage_id;
    let beside: Vec<usize> = (0..world.people().len())
        .filter(|&i| {
            i != idx
                && world.people()[i].alive
                && world.people()[i].lineage_id == tribe
                && beside(world, idx, i, BESIDE)
        })
        .collect();
    let taught = beside.iter().any(|&i| world.people()[i].swim >= TEACHES);
    swims_better(world, idx, LESSON * spells * if taught { TAUGHT } else { 1.0 });
    if world.people()[idx].swim < TEACHES {
        return;
    }
    for i in beside {
        let young = matches!(world.people()[i].age_stage(), AgeStage::Child | AgeStage::Teen);
        if young && world.people()[i].swim < world.people()[idx].swim {
            swims_better(world, i, LESSON * spells);
        }
    }
}

pub(crate) fn apply_water_fatigue(world: &mut impl World, idx: usize, x: i32, y: i32) {
    if world.tile(x, y) != Tile::Water || world.steers_boat_at(world.people()[idx].id, x, y) {
        world.people_mut()[idx].water_ticks = 0;
        return;
    }

    let depth = world.land().depth_at(x, y);
    let o = &world.people()[idx];
    let swim = o.swim.max(o.boons.swim()) * if water_is_cold(world, x, y) { 0.5 } else { 1.0 };
    let ticks = world.people()[idx].water_ticks.saturating_add(1);
    world.people_mut()[idx].water_ticks = ticks;
    swims_better(world, idx, IN_THE_WATER * world.turn_every().min(DIP) as f32);

    let tires_after = 4 + (20.0 * swim) as u32;
    let fatigue = (ticks.saturating_sub(tires_after) as f32 * 0.00045) + 0.0015 + depth * 0.004;
    let o = &mut world.people_mut()[idx];
    o.energy = (o.energy - fatigue * (1.0 - 0.6 * swim)).max(0.0);

    let panics_after = 12 + (50.0 * swim) as u32;
    if ticks > panics_after || depth > 0.45 + 0.4 * swim {
        let panic = (ticks.saturating_sub(panics_after) as f32 * 0.0007) + depth * 0.0025;
        let now = world.now();
        let o = &mut world.people_mut()[idx];
        o.health = (o.health - panic * (1.0 - 0.6 * swim)).max(0.0);
        o.mark_harm(crate::organism::organism::Harm::Drowning, now);
        o.fear_level = (o.fear_level + 0.025 + depth * 0.04).min(1.0);
        o.think("struggling in water", now);
        let ms = o.traits.memory_strength;
        Organism::remember(&mut o.danger_memory, x, y, 0.85, ms);
        // Nobody comes back from this: they are gone before help reaches them.
        let lives = o.health > 0.0 && o.energy > 0.0;
        if lives && (o.health < 0.6 || o.energy < 0.15) && pull_ashore(world, idx) {
            return;
        }
    }

    if ticks > 6 {
        if let Some(land) = nearest_land_from(world, x, y, 18) {
            world.people_mut()[idx].wander_target = Some(land);
        }
    }
}

/// The nearest good swimmer in reach brings someone who is drowning to land.
fn pull_ashore(world: &mut impl World, idx: usize) -> bool {
    if world.weather_kind() == 2 {
        return false;
    }
    let (x, y) = (world.people()[idx].x, world.people()[idx].y);
    let away = |o: &Organism| (o.x - x).abs().max((o.y - y).abs());
    let rescuer = world
        .people()
        .iter()
        .enumerate()
        .filter(|(i, o)| {
            *i != idx
                && o.alive
                && o.swim >= RESCUES
                && o.energy > 0.4
                && o.health > 0.6
                && o.water_ticks <= 12
                && matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult)
                && away(o) <= RESCUE_REACH
        })
        .min_by(|(i, a), (j, b)| away(a).total_cmp(&away(b)).then(i.cmp(j)))
        .map(|(i, _)| i);
    let Some(rescuer) = rescuer else {
        return false;
    };
    let Some((lx, ly)) = nearest_land_from(world, x as i32, y as i32, 18) else {
        return false;
    };
    let now = world.now();
    let saved = world.people()[idx].name.clone();
    let hero = &mut world.people_mut()[rescuer];
    let hero_name = hero.name.clone();
    hero.energy -= 0.08;
    hero.think("helping someone out of the water", now);
    hero.log_event(format!("pulled {saved} out of the water"));
    let hero_id = hero.id.to_string();
    let o = &mut world.people_mut()[idx];
    o.x = lx as f32;
    o.y = ly as f32;
    o.route = Default::default();
    o.water_ticks = 0;
    let trust = o.org_trust.entry(hero_id).or_insert(0.0);
    *trust = (*trust + 0.4).min(1.0);
    o.think("pulled out of the water", now);
    o.log_event(format!("was pulled out of the water by {hero_name}"));
    world.note_rescue();
    world.event("life", &hero_name, &format!("pulled {saved} out of the water"));
    true
}

#[cfg(test)]
#[path = "swimming_tests.rs"]
mod tests;
