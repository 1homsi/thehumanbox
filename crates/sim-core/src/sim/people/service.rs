//! Weekly worship has two phases: deciding to go, then meeting people on site.
//! An interrupted trip confers no comfort and generates no public event.

use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::family_outings::set_outing_target;
use crate::sim::people::ports::*;

/// Every seventh day is the day of service.
const WEEK_DAYS: u64 = 7;
const SERVICE_DAY: u64 = 6;
/// The service runs from this fraction of the day to the second.
const GATHER: u64 = DAY_LENGTH * 45 / 100;
const SESSION: u64 = 60;
/// A temple must be this close to a tribe's home (in tiles) for the tribe to worship there.
const TEMPLE_REACH: i32 = 24;
/// People this close to the temple are in the congregation.
const CONGREGATION: i32 = 6;

/// Buildings where a tribe holds its weekly service.
fn is_temple(kind: BuildingKind) -> bool {
    matches!(
        kind,
        BuildingKind::Temple
            | BuildingKind::Cathedral
            | BuildingKind::Shrine
            | BuildingKind::Mosque
            | BuildingKind::Synagogue
            | BuildingKind::Pagoda
    )
}

/// The centre of the nearest temple or shrine that `lineage` built, within `TEMPLE_REACH` of `home`. Shrines are
/// decorative in this world (grave shrines, props), so this takes any finished building of the tribe, not only
/// the operational ones: a tribe with no temple worships at its own shrine.
fn temple_for(world: &impl World, lineage: &str, home: (i32, i32)) -> Option<(i32, i32)> {
    world
        .buildings()
        .filter(|b| b.owner_lineage.as_deref() == Some(lineage) && b.is_complete() && !b.is_ruined())
        .filter(|b| b.is_operational() && b.damage < 0.5 && is_temple(b.kind))
        .map(|b| {
            let (fw, fh) = b.footprint();
            (b.x + fw as i32 / 2, b.y + fh as i32 / 2)
        })
        .filter(|&p| chebyshev(p, home) <= TEMPLE_REACH)
        .min_by_key(|&p| (chebyshev(p, home), p))
}

fn attends_service(world: &impl World, idx: usize) -> bool {
    let o = &world.people()[idx];
    if !o.alive
        || o.journey.is_some()
        || o.mounted_vehicle().is_some()
        || o.work.is_some()
        || world.on_construction(o.id)
        || o.energy < 0.35
        || o.hydration < 0.35
        || o.fear_level > 0.5
        || o.health < 0.45
        || o.infection() > 0.4
        || o.water_ticks > 0
        || matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
    {
        return false;
    }
    if o.specialty() == Some("priest") || o.grief_ticks > 0 {
        return true;
    }
    // A weekly choice stable across reordering, save/load and repeated checks.
    let week = world.now() / DAY_LENGTH / WEEK_DAYS;
    let key =
        o.id.as_str()
            .bytes()
            .fold(week, |h, b| (h ^ u64::from(b)).wrapping_mul(1099511628211));
    let interest = 0.55 * o.piety() + 0.25 * o.traits.social_tendency + 0.35 * o.loneliness;
    (((key ^ (key >> 32)) % 1000) as f32) < interest * 1000.
}

pub(crate) fn assign_service(world: &mut impl World, idx: usize, spatial: &impl Nearby) {
    let tick = world.now();
    if (tick / DAY_LENGTH) % WEEK_DAYS != SERVICE_DAY || !world.on_minute(SESSION, idx as u64) {
        return;
    }
    let phase = tick % DAY_LENGTH;
    if !(GATHER..GATHER + 2 * SESSION).contains(&phase) || !attends_service(world, idx) {
        return;
    }
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let home = (
        world.people()[idx].home_x as i32,
        world.people()[idx].home_y as i32,
    );
    let lineage = world.people()[idx].lineage_id;
    let priest = world.people()[idx].specialty() == Some("priest");
    let Some(temple) = temple_for(world, &lineage, home) else {
        return;
    };
    if phase >= GATHER + SESSION {
        if chebyshev(here, temple) <= CONGREGATION {
            join_service(world, idx, spatial, temple, priest);
        }
        return;
    }
    let o = &world.people()[idx];
    // A planned walk must leave enough energy and water for the return.
    // People already at the shrine may still join a service nearby.
    let travel = chebyshev(here, temple);
    if travel > 20
        || o.energy < 0.5 + travel as f32 * 0.008
        || o.hydration < 0.45 + travel as f32 * 0.006
        || (o.food() == 0 && o.energy < 0.7)
        || world.weather_kind() >= 2
    {
        return;
    }
    if o.intent.is_some() || o.wander_target.is_some() || chebyshev(here, temple) <= CONGREGATION {
        return;
    }
    let target = (
        temple.0 + spread(idx, tick, 9, 2),
        temple.1 + spread(idx, tick, 10, 2),
    );
    if set_outing_target(world, idx, target) {
        world.people_mut()[idx].think("going to the service", tick);
    }
}

fn join_service(world: &mut impl World, idx: usize, spatial: &impl Nearby, temple: (i32, i32), priest: bool) {
    let tick = world.now();
    let me = &world.people()[idx];
    let lineage = me.lineage_id;
    let here = (me.x as i32, me.y as i32);
    let companion = spatial
        .query(temple.0, temple.1, CONGREGATION)
        .into_iter()
        .filter(|&j| j != idx && world.people()[j].lineage_id == lineage && attends_service(world, j))
        .filter_map(|j| {
            let other = &world.people()[j];
            let at = (other.x as i32, other.y as i32);
            let distance = chebyshev(here, at);
            (chebyshev(temple, at) <= CONGREGATION && distance <= 4).then_some((
                other.grief_ticks == 0,
                distance,
                j,
            ))
        })
        .min();
    let Some((_, _, j)) = companion else {
        world.people_mut()[idx].think("a quiet moment at the shrine", tick);
        return;
    };
    let other = &world.people()[j];
    let id = other.id.to_string();
    let name = other.name.clone();
    let mourning = other.grief_ticks > 0;
    let share = me.energy < 0.5 && me.food() == 0 && other.food() >= 2 && other.energy > 0.65;
    if share {
        world.people_mut()[j].take_food(1);
        world.people_mut()[idx].add_food(1);
    }
    let me = &mut world.people_mut()[idx];
    me.loneliness = (me.loneliness - 0.16).max(0.);
    me.grief_ticks = me.grief_ticks.saturating_sub(30);
    let trust = me.org_trust.entry(id.clone()).or_default();
    *trust = (*trust + 0.04).min(1.);
    me.think(
        if priest {
            "leading the service"
        } else if mourning {
            "sitting with a mourner"
        } else {
            "at the service"
        },
        tick,
    );
    me.log_life_rel(
        tick,
        "religion",
        format!("sat with {name} at the weekly service"),
        Some(id),
        Some(name),
    );
    if priest {
        let name = world
            .known_name(lineage.as_str())
            .cloned()
            .unwrap_or_else(|| "A tribe".to_string());
        world.event(
            "service",
            &name,
            "the priest leads the weekly service at the temple",
        );
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
