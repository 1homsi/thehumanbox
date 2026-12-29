use crate::math::DetMath;
use crate::sim::people::ports::*;
use crate::sim::people::spawn::find_far_empty_anchor;
use crate::sim::people::spawn::fork_new_tribe;
use crate::sim::people::weddings::arrive_at_wedding;
use rand::RngExt;

use crate::hashing::FxHashMap;
use crate::sim::config::{lineage_overcrowding_threshold, DEFAULT_MAX_POPULATION};
use crate::world::tiles::Tile;

pub(crate) const EXPLORING: &str = "exploring distant land";

/// Stretches an explorer's period while racing, so as many set out as at normal speed.
const RACING_EXPLORERS: u64 = 32;

/// Kin standing within 8 tiles, summed in index order, and how many of the lineage are alive.
/// The wander pass reads this instead of scanning again; a tribe that splits recomputes it for the
/// people after the founder.
#[derive(Clone, Copy)]
pub(crate) struct KinCrowd {
    sumx: f32,
    sumy: f32,
    count: u32,
    lineage_total: usize,
}

/// Kin crowds for everyone `need` marks, in index order. Reading only: positions, who is alive, lineages.
pub(crate) fn kin_crowds(
    world: &impl World,
    spatial: &impl Nearby,
    lineage_members: &FxHashMap<crate::intern::Sym, Vec<usize>>,
    need: &[bool],
) -> Vec<Option<KinCrowd>> {
    kin_crowds_from(world, 0, need.len(), spatial, lineage_members, need)
}

pub(crate) fn refill_kin_crowds(
    world: &impl World,
    from: usize,
    crowds: &mut [Option<KinCrowd>],
    spatial: &impl Nearby,
    lineage_members: &FxHashMap<crate::intern::Sym, Vec<usize>>,
    need: &[bool],
) {
    if from >= crowds.len() {
        return;
    }
    let tail = kin_crowds_from(world, from, crowds.len(), spatial, lineage_members, need);
    for (slot, crowd) in crowds[from..].iter_mut().zip(tail) {
        *slot = crowd;
    }
}

fn kin_crowds_from(
    world: &impl World,
    start: usize,
    end: usize,
    spatial: &impl Nearby,
    lineage_members: &FxHashMap<crate::intern::Sym, Vec<usize>>,
    need: &[bool],
) -> Vec<Option<KinCrowd>> {
    let count = end.saturating_sub(start);
    let load = need.iter().skip(start).take(count).filter(|&&on| on).count() * crate::sim::par::HEAVY;
    crate::sim::par::map_with(
        count,
        load,
        || Vec::with_capacity(32),
        |buf, k| {
            let i = start + k;
            if i >= need.len() || !need[i] || !world.people()[i].alive {
                return None;
            }
            Some(kin_crowd_at(world, i, spatial, lineage_members, buf))
        },
    )
}

fn kin_crowd_at(
    world: &impl World,
    idx: usize,
    spatial: &impl Nearby,
    lineage_members: &FxHashMap<crate::intern::Sym, Vec<usize>>,
    buf: &mut Vec<usize>,
) -> KinCrowd {
    let my_id = world.people()[idx].id;
    let hot = world
        .columns()
        .ready_for(world.people().len())
        .then(|| world.columns().neighbours());
    let (lid, mx, my) = if let Some(hot) = hot {
        (hot.lineage[idx], hot.x[idx], hot.y[idx])
    } else {
        let org = &world.people()[idx];
        (org.lineage_id, org.x, org.y)
    };
    // Same window as `ordered_nearby`: the query is padded by 2, then the walk keeps distance <= 8,
    // and the indices are sorted so the sum is the one a single thread would add up.
    spatial.query_into(mx as i32, my as i32, 10, buf);
    buf.sort_unstable();
    let mut sumx = 0.0f32;
    let mut sumy = 0.0f32;
    let mut count = 0u32;
    for &i in buf.iter() {
        if let Some(hot) = hot {
            if !hot.alive_at(i) || world.people()[i].id == my_id || hot.lineage[i] != lid {
                continue;
            }
            let d = (hot.x[i] - mx).abs() + (hot.y[i] - my).abs();
            if d <= 8.0 {
                sumx += hot.x[i];
                sumy += hot.y[i];
                count += 1;
            }
        } else {
            let o = &world.people()[i];
            if !o.alive || o.id == my_id || o.lineage_id != lid {
                continue;
            }
            let d = (o.x - mx).abs() + (o.y - my).abs();
            if d <= 8.0 {
                sumx += o.x;
                sumy += o.y;
                count += 1;
            }
        }
    }
    let lineage_total = if count >= 2 {
        lineage_members
            .get(lid.as_str())
            .into_iter()
            .flatten()
            .filter(|&&member_idx| {
                if let Some(hot) = hot {
                    hot.alive_at(member_idx) && hot.lineage[member_idx] == lid
                } else {
                    let o = &world.people()[member_idx];
                    o.alive && o.lineage_id == lid
                }
            })
            .count()
    } else {
        0
    };
    KinCrowd {
        sumx,
        sumy,
        count,
        lineage_total,
    }
}

pub(crate) fn validate_or_assign_wander_target_indexed(
    world: &mut impl World,
    idx: usize,
    spatial: &impl Nearby,
    lineage_members: &FxHashMap<crate::intern::Sym, Vec<usize>>,
    crowd: Option<KinCrowd>,
) {
    validate_or_assign_wander_target(world, idx, Some((spatial, lineage_members)), crowd);
}

pub(crate) fn validate_or_assign_wander_target(
    world: &mut impl World,
    idx: usize,
    indexed: Option<(&impl Nearby, &FxHashMap<crate::intern::Sym, Vec<usize>>)>,
    crowd: Option<KinCrowd>,
) {
    if let Some(journey) = world.people()[idx].journey.clone() {
        let org = &world.people()[idx];
        let distance = (journey.target.0 - org.x as i32)
            .abs()
            .max((journey.target.1 - org.y as i32).abs());
        let arrived = distance <= 2;
        let expired = world.now() >= journey.expires_at;
        // Someone racing arrived at some point since their last turn.
        let late = world.now() >= journey.expires_at + world.turn_every() - 1;
        let invalid = !world.tile(journey.target.0, journey.target.1).walkable();
        if arrived || expired || invalid {
            let now = world.now();
            let org = &mut world.people_mut()[idx];
            org.journey = None;
            org.wander_target = None;
            org.settled_until = now + crate::organism::mind::JOURNEY_REST;
            if arrived {
                org.boredom *= 0.4;
                org.curiosity_drive *= 0.5;
                org.log_life(now, "life", format!("arrived after {}", journey.description));
                org.think("looking around a new place", now);
                if journey.description == EXPLORING {
                    // What they went out for.
                    org.joy_ticks = (org.joy_ticks + 120).min(1200);
                }
                if let Some(hosts) = journey.wedding.filter(|_| !late && !invalid) {
                    arrive_at_wedding(world, idx, &hosts);
                }
                if world.is_scouting(&journey.description) && !invalid {
                    world.reach_scouted_land(idx);
                }
                if journey.description == "walking with the mourners" && !invalid && !late {
                    world.pay_respects(idx);
                }
            } else {
                org.log_life(now, "life", format!("ended journey: {}", journey.description));
            }
            return;
        }
        // Keep an interrupted journey's destination until it completes;
        // incidental needs may otherwise replace the wander suggestion.
        world.people_mut()[idx].wander_target = Some(journey.target);
        return;
    }
    if let Some((tx, ty)) = world.people()[idx].wander_target {
        if !is_good_land_target(world, tx, ty) {
            world.people_mut()[idx].wander_target = None;
        }
    }

    if world.people()[idx].wander_target.is_some() {
        return;
    }
    if world.people()[idx].energy < 0.45 || world.people()[idx].hydration < 0.45 {
        return;
    }
    // Age in ticks alone can still describe a child in a long-lived family.
    // Keep assigned outings above, but don't start a solo expedition.
    if world.people()[idx].age < 600
        || world.people()[idx].fear_level > 0.65
        || matches!(
            world.people()[idx].age_stage(),
            crate::sim::people::age_stage::AgeStage::Infant | crate::sim::people::age_stage::AgeStage::Child
        )
    {
        return;
    }
    let lid = world.people()[idx].lineage_id;
    let (mx, my) = (world.people()[idx].x, world.people()[idx].y);
    let (sumx, sumy, count, lineage_total) = if let Some(crowd) = crowd {
        (crowd.sumx, crowd.sumy, crowd.count, crowd.lineage_total)
    } else {
        let mut sumx = 0.0f32;
        let mut sumy = 0.0f32;
        let mut count = 0u32;
        let my_id = world.people()[idx].id;
        let mut visit = |o: &crate::organism::organism::Organism| {
            if !o.alive || o.id == my_id || o.lineage_id != lid {
                return;
            }
            let d = (o.x - mx).abs() + (o.y - my).abs();
            if d <= 8.0 {
                sumx += o.x;
                sumy += o.y;
                count += 1;
            }
        };
        if let Some((spatial, _)) = indexed {
            for (_, o) in spatial.ordered_nearby(world.people(), mx, my, 8) {
                visit(o);
            }
        } else {
            for o in world.people() {
                visit(o);
            }
        }
        let lineage_total = if count >= 2 {
            if let Some((_, lineage_members)) = indexed {
                lineage_members
                    .get(lid.as_str())
                    .into_iter()
                    .flatten()
                    .filter(|&&member_idx| {
                        let o = &world.people()[member_idx];
                        o.alive && o.lineage_id == lid
                    })
                    .count()
            } else {
                world
                    .people()
                    .iter()
                    .filter(|o| o.alive && o.lineage_id == lid)
                    .count()
            }
        } else {
            0
        };
        (sumx, sumy, count, lineage_total)
    };
    if count >= 2 {
        let curiosity = world.people()[idx].traits.curiosity;
        let age = world.people()[idx].age;
        let population_limit = world.population_limit();
        let overcrowded = lineage_total >= lineage_overcrowding_threshold(population_limit);
        let fork_eligible = age >= 700 && curiosity >= 0.40 && count >= 4;
        // Forks now take a band of up to five, so they happen less often.
        let fork_chance = if overcrowded {
            0.35
        } else if population_limit > DEFAULT_MAX_POPULATION {
            // Large desktop worlds need stable, growing civilizations to
            // reach their late eras. Expeditions still happen, but they
            // no longer fragment every settlement at the hosted-world
            // rate long before a lineage can mature.
            0.04
        } else {
            0.12
        };
        if (fork_eligible || (overcrowded && age >= 700 && count >= 3))
            && world.rng().random::<f32>() < fork_chance
        {
            if let Some((fx, fy)) = find_far_empty_anchor(world, mx as i32, my as i32) {
                fork_new_tribe(world, idx, fx, fy);
                return;
            }
        }

        if world.now() < world.people()[idx].settled_until {
            return;
        }
        let cx = sumx / count as f32;
        let cy = sumy / count as f32;
        let mut dx = mx - cx;
        let mut dy = my - cy;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.5 {
            let a = world.rng().random::<f32>() * std::f32::consts::TAU;
            dx = a.det_cos();
            dy = a.det_sin();
        } else {
            dx /= len;
            dy /= len;
        }
        let push = 80.0 + (count as f32 - 3.0) * 18.0;
        let tx = (mx + dx * push).round() as i32;
        let ty = (my + dy * push).round() as i32;
        let tx = tx.clamp(5, WIDTH as i32 - 5);
        let ty = ty.clamp(5, HEIGHT as i32 - 5);
        if is_good_land_target(world, tx, ty) {
            let now = world.now();
            world.people_mut()[idx].begin_journey((tx, ty), "seeking open land", now);
            return;
        }
    }

    let curiosity = world.people()[idx].traits.curiosity;
    let age = world.people()[idx].age;

    let adolescent = (1500..1900).contains(&age);
    if (curiosity < 0.40 && !adolescent) || world.now() < world.people()[idx].settled_until {
        return;
    }

    let hash = world.people()[idx]
        .id
        .bytes()
        .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
    let base_period = (450u64).saturating_sub((curiosity * 200.0) as u64).max(140);
    let period = if adolescent {
        base_period.max(120) / 2
    } else {
        base_period
    };
    // At normal speed few of a person's explorer ticks meet one of their full turns.
    let period = period
        * if crate::sim::beat::racing() {
            RACING_EXPLORERS
        } else {
            1
        };
    if !crate::sim::beat::lands_in_turn(world.now(), period, hash) {
        return;
    }

    let (x, y) = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    // Reachable destinations: targets up to ~650 tiles away rarely
    // arrived before the journey expired, so explorers looped.
    let min_dist = 30 + (curiosity * 40.0) as i32;
    let max_dist = 90 + (curiosity * 110.0) as i32;
    if let Some(target) = find_distant_land_target(world, x, y, min_dist, max_dist) {
        set_out_to_explore(world, idx, target);
    }
}

/// Only discretionary exploration can wait. Relocation and emergency
/// travel still use their own departure rules.
pub(crate) fn set_out_to_explore(world: &mut impl World, idx: usize, target: (i32, i32)) {
    use crate::organism::organism::Carried;
    let o = &world.people()[idx];
    if o.route.borrow().recently_blocked(target) {
        return;
    }
    let (x, y) = (o.x as i32, o.y as i32);
    let distance = x.abs_diff(target.0).max(y.abs_diff(target.1));
    if world.season() == "scarcity" && distance >= 30 {
        // Allow one meal per 40 tiles, with an extra for hard winters.
        let need = distance.div_ceil(40) + u32::from(world.hard_winter());
        let packed =
            u32::from(o.food()) + u32::from(o.tools().get("winter_provisions").copied().unwrap_or(0));
        let missing = need.saturating_sub(packed);
        if missing > 0 {
            // Leave at least one full village ration pass on the shelf.
            let mut best = None;
            world.visit_near(x, y, 1, |i, b| {
                if b.kind == BuildingKind::Granary
                    && b.owner_lineage == Some(o.lineage_id)
                    && b.is_operational()
                    && b.stock >= missing + world.rations_per_pass()
                {
                    let (bx, by) = b.closest_footprint_tile(x, y);
                    let key = (std::cmp::Reverse(b.stock), b.id, i);
                    if x.abs_diff(bx) + y.abs_diff(by) <= 1 && best.is_none_or(|old| key < old) {
                        best = Some(key);
                    }
                }
            });
            let Some((_, _, i)) = best.filter(|_| {
                o.room_for(Carried::Food) >= missing && o.water_ticks == 0 && o.mounted_vehicle().is_none()
            }) else {
                let now = world.now();
                world.people_mut()[idx].think("waiting for food before exploring", now);
                return;
            };
            world.take_stock(i, missing);
            world.people_mut()[idx].add_food(missing as u8);
        }
    }
    let now = world.now();
    world.people_mut()[idx].begin_journey(target, EXPLORING, now);
}

pub(crate) fn find_distant_land_target(
    world: &mut impl World,
    x: i32,
    y: i32,
    min_dist: i32,
    max_dist: i32,
) -> Option<(i32, i32)> {
    for _ in 0..80 {
        let dx = world.rng().random_range(-max_dist..=max_dist);
        let dy = world.rng().random_range(-max_dist..=max_dist);
        let dist = dx.abs() + dy.abs();
        if dist < min_dist || dist > max_dist {
            continue;
        }
        let tx = (x + dx).clamp(5, WIDTH as i32 - 5);
        let ty = (y + dy).clamp(5, HEIGHT as i32 - 5);
        let actual_dist = (tx - x).abs() + (ty - y).abs();
        if actual_dist < min_dist {
            continue;
        }
        if is_good_land_target(world, tx, ty) {
            return Some((tx, ty));
        }
    }
    None
}

pub(crate) fn is_good_land_target(world: &impl World, x: i32, y: i32) -> bool {
    let tile = world.tile(x, y);
    if matches!(
        tile,
        Tile::Water | Tile::Rock | Tile::Void | Tile::Fire | Tile::Hut | Tile::Mineral
    ) {
        return false;
    }
    if world.land().hazard_at(x, y) >= 0.45 {
        return false;
    }
    let nearby_hazards = (-2i32..=2)
        .flat_map(|dx| (-2i32..=2).map(move |dy| (dx, dy)))
        .filter(|(dx, dy)| world.land().hazard_at(x + dx, y + dy) >= 0.65)
        .count();
    if nearby_hazards >= 3 {
        return false;
    }
    let nearby_water = (-2i32..=2)
        .flat_map(|dx| (-2i32..=2).map(move |dy| (dx, dy)))
        .filter(|(dx, dy)| {
            world.tile(x + dx, y + dy) == Tile::Water && world.land().depth_at(x + dx, y + dy) > 0.30
        })
        .count();
    nearby_water < 5
}

pub(crate) fn nearest_land_from(world: &impl World, x: i32, y: i32, radius: i32) -> Option<(i32, i32)> {
    let mut best = None;
    let mut best_dist = radius + 1;
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            let nx = x + dx;
            let ny = y + dy;
            if !is_good_land_target(world, nx, ny) {
                continue;
            }
            let dist = dx.abs() + dy.abs();
            if dist > 0 && dist < best_dist {
                best = Some((nx, ny));
                best_dist = dist;
            }
        }
    }
    best
}

#[cfg(test)]
#[path = "wander_travel_rations_tests.rs"]
mod travel_rations;
