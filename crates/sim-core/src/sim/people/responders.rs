//! Staff from working stations answer nearby calls. Travel remains an
//! ordinary outing. The effect needs a responder physically at the scene.

use super::family_outings::chebyshev;
use crate::organism::skills::Skill;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::family_outings::set_outing_target;
use crate::sim::people::ports::*;
use crate::sim::people::skills::learn_from_work;
use crate::world::tiles::Tile;

/// A house call needs a functioning local practice. Neighbors can still
/// receive first aid in person before the town has a clinic.
fn medical_round(world: &mut impl World, i: usize, spatial: &impl Nearby) {
    let medic = &world.people()[i];
    if medic.infection() >= 0.1 || medic.water_ticks > 0 {
        return;
    }
    let here = (medic.x as i32, medic.y as i32);
    let doctor = medic.specialty() == Some("doctor");
    let mut radius = 1;
    world.any_near(here.0, here.1, 16, |b| {
        if b.owner_lineage == Some(medic.lineage_id)
            && b.is_operational()
            && b.damage < 0.5
            && chebyshev(here, (b.x, b.y)) <= 16
        {
            radius = radius.max(match b.kind {
                BuildingKind::Hospital => 14,
                BuildingKind::Clinic => 8,
                _ => 1,
            });
        }
        radius == 14
    });
    let candidates = spatial.query(here.0, here.1, radius);
    let mut calls = Vec::new();
    for j in candidates {
        let p = &world.people()[j];
        if !p.alive
            || i == j
            || p.lineage_id != medic.lineage_id
            || p.infection() <= 0.2
            || p.journey.is_some()
            || p.water_ticks > 0
        {
            continue;
        }
        let at = (p.x as i32, p.y as i32);
        let d = chebyshev(here, at);
        if d > radius || (d > 1 && medic.wander_target.is_some()) {
            continue;
        }
        // Finish bedside work before traveling. Within each group prefer
        // severe infection, frail patients and then the shorter walk.
        let severity = p.infection()
            + (1. - p.health) * 0.5
            + if matches!(p.age_stage(), AgeStage::Infant | AgeStage::Elder) {
                0.1
            } else {
                0.
            };
        calls.push((d > 1, -(severity * 100.) as i32, d, j, at));
    }
    calls.sort_unstable();
    for (travel, _, _, j, (x, y)) in calls {
        if travel {
            let mut sites = [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
            sites.sort_by_key(|&p| chebyshev(here, p));
            if sites.into_iter().any(|p| set_outing_target(world, i, p)) {
                let now = world.now();
                world.people_mut()[i].think("making a house call", now);
                return;
            }
            continue;
        }
        let medic = &world.people()[i];
        let skill = medic.skills.level(Skill::Healing);
        let dose = if doctor { 0.05 } else { 0.025 };
        let id = medic.id.to_string();
        let now = world.now();
        let patient = &mut world.people_mut()[j];
        patient.ease_sickness(dose * (1. + 0.25 * skill));
        let trust = patient.org_trust.entry(id).or_default();
        *trust = (*trust + 0.02).min(1.);
        patient.think("receiving care", now);
        world.people_mut()[i].think("treating a neighbor", now);
        let witnesses = spatial.query(here.0, here.1, 3);
        learn_from_work(world, i, Skill::Healing, true, &witnesses);
        return;
    }
}

pub(crate) fn respond_locally(world: &mut impl World, i: usize, spatial: &impl Nearby) {
    let o = &world.people()[i];
    let station = match o.specialty() {
        Some("officer") => BuildingKind::FireStation,
        Some("soldier") => BuildingKind::PoliceStation,
        Some("doctor" | "healer") => BuildingKind::Clinic,
        _ => return,
    };
    if !world.on_minute(20, i as u64)
        || !o.alive
        || o.age_stage() != AgeStage::Adult
        || o.journey.is_some()
        || o.mounted_vehicle().is_some()
        || o.energy < 0.45
        || o.hydration < 0.45
        || o.fear_level > 0.55
        || o.health < 0.5
        || o.shift.is_some()
        || o.intent.is_some()
    {
        return;
    }
    let here = (o.x as i32, o.y as i32);
    let tick = world.now();
    if station == BuildingKind::Clinic {
        medical_round(world, i, spatial);
        return;
    }
    let Some(base) = world
        .buildings()
        .filter(|b| {
            b.kind == station && b.is_operational() && b.damage < 0.5 && b.owner_lineage == Some(o.lineage_id)
        })
        .map(|b| (b.x, b.y))
        .filter(|&p| chebyshev(here, p) <= 14)
        .min_by_key(|&p| chebyshev(here, p))
    else {
        return;
    };
    if station == BuildingKind::PoliceStation {
        if o.wander_target.is_some() {
            return;
        }
        let Some(neighbor) = spatial
            .query(base.0, base.1, 12)
            .into_iter()
            .filter(|&j| {
                let p = &world.people()[j];
                p.alive
                    && p.lineage_id == o.lineage_id
                    && p.id != o.id
                    && p.fear_level >= 0.5
                    && chebyshev(base, (p.x as i32, p.y as i32)) <= 12
            })
            .max_by(|&a, &b| {
                world.people()[a]
                    .fear_level
                    .total_cmp(&world.people()[b].fear_level)
            })
        else {
            return;
        };
        let person = &world.people()[neighbor];
        let target = (person.x as i32, person.y as i32);
        if chebyshev(here, target) <= 1 {
            world.people_mut()[neighbor].fear_level -= 0.1;
            world.people_mut()[i].think("helping a frightened neighbor", tick);
        } else if set_outing_target(world, i, target) {
            world.people_mut()[i].think("answering a call for help", tick);
        }
        return;
    }
    let mut nearest = None;
    for y in base.1 - 10..=base.1 + 10 {
        for x in base.0 - 10..=base.0 + 10 {
            if world.tile(x, y) == Tile::Fire {
                let d = chebyshev(here, (x, y));
                if nearest.is_none_or(|(best, _, _)| d < best) {
                    nearest = Some((d, x, y));
                }
            }
        }
    }
    let Some((d, x, y)) = nearest else { return };
    if o.water() == 0 {
        if world.land().water_beside(here.0, here.1).is_some()
            || (chebyshev(here, base) <= 2
                && world.buildings().any(|b| {
                    b.kind == BuildingKind::Well
                        && b.owner_lineage == Some(o.lineage_id)
                        && b.is_operational()
                        && chebyshev((b.x, b.y), base) <= 12
                }))
        {
            world.people_mut()[i].set_water(1);
            world.people_mut()[i].think("filling a fire bucket", tick);
        } else if o.wander_target.is_none() {
            set_outing_target(world, i, base);
        }
    } else if d <= 1 {
        world.people_mut()[i].take_water(1);
        world.scorch(x, y);
        world.people_mut()[i].think("putting out a fire", tick);
    } else if o.wander_target.is_none() {
        let mut points = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
        points.sort_by_key(|&p| chebyshev(here, p));
        if points.into_iter().any(|p| set_outing_target(world, i, p)) {
            world.people_mut()[i].think("carrying water to a fire", tick);
        }
    }
}
