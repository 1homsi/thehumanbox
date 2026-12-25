//! Village carts (once a tribe knows the wheel). A village with a granary and fields it can reach by its own
//! roads keeps an ox cart. A harvest is not carried straight into the stores: it waits at its field until
//! the cart comes, and the cart hauls up to `CART_CAP` measures a trip to the nearest granary along the road
//! (the cells the village built, or people walked). A field whose harvest the cart cannot reach is brought in
//! by hand as before.

use super::ports::*;
use std::collections::BTreeSet;

use super::railways::stop_of;
use super::transportation::{TransportKind, Vehicle};
use super::village_roads::plan_road_avoiding;

/// Ticks between passes that spawn carts.
pub(crate) const CART_STEP: u64 = 120;
const RACING_SPAWN_STEPS: u64 = 8;
/// Ticks per tile a cart moves: one tile every `CART_STEP_TICKS` ticks.
pub(crate) const CART_STEP_TICKS: u64 = 2;
/// Measures of grain a cart carries in one trip.
pub(crate) const CART_CAP: u32 = 12;
/// Ticks a cart stands at a field or a granary while it is loaded or unloaded.
const DWELL_TICKS: u64 = 16;
/// Ticks a cart waits before it looks for work again, when it has none it can reach.
const IDLE_TICKS: u64 = 120;
const MAX_CARTS_PER_TRIBE: usize = 2;
/// Fields a cart tries, nearest first, before it waits for work.
const CART_CANDIDATES: usize = 4;
/// The longest way a cart drives, in tiles, and the share of it that must be busy: a road the village built,
/// or a path people have trodden (the walkers leave 0.06 a step; see `BUSY_TRAIL`).
const MAX_CART_PATH: usize = 40;
const ROAD_SHARE: f32 = 0.6;
const BUSY_TRAIL: f32 = 0.3;
/// How far from its granary a field may be for a cart to serve it, in tiles (Chebyshev).
const CART_REACH: i32 = 24;
/// Ticks grain may wait at a field for a cart before the hands bring it in (a road the cart needs may have
/// been built over since the harvest).
const STRANDED_GRAIN: u64 = 600;
/// The discovery a tribe needs to build carts.
const WHEEL: &str = "wheel";

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn stops(sim: &impl World, lineage: &str) -> Vec<[i32; 2]> {
    sim.buildings()
        .iter()
        .filter(|b| {
            b.kind() == BuildingKind::Granary
                && b.is_operational()
                && b.stock() < Map::GRANARY_CAP
                && b.owner() == Some(lineage)
        })
        .map(stop_of)
        .collect()
}

/// Only unload into the actual destination. A full or ruined granary
/// leaves the load aboard until another stop becomes available.
fn unload(sim: &mut impl World, vi: usize) {
    let (network, sites) = sim.unloading();
    let v = &mut network.vehicles[vi];
    for b in sites.iter_mut().filter(|b| {
        b.kind() == BuildingKind::Granary
            && b.is_operational()
            && b.owner() == Some(v.owner_lineage.as_str())
            && stop_of(*b) == [v.x, v.y]
    }) {
        let n = v.cargo.min(Map::GRANARY_CAP.saturating_sub(b.stock()));
        b.store(b.stock() + n);
        v.cargo -= n;
    }
}

fn carts_of(sim: &impl World, lineage: &str) -> usize {
    sim.network()
        .vehicles
        .iter()
        .filter(|v| v.kind == TransportKind::Cart && v.owner_lineage == lineage)
        .count()
}

/// A cell carts drive on: a road or track built, or a path people have trodden.
fn is_busy_way(sim: &impl World, x: i32, y: i32) -> bool {
    sim.land().road_at(x, y) != ROAD_NONE || sim.land().trail_at(x, y) >= BUSY_TRAIL
}

/// A cart's route from `from` to `to` over busy ways: the cells after `from`, last first, so the cart pops the
/// next cell off the end. `None` when no such way is within reach.
fn plan_cart_route(sim: &impl World, from: [i32; 2], to: [i32; 2]) -> Option<Vec<(i32, i32)>> {
    plan_cart_route_in(sim, &sim.occupied(), from, to)
}

fn plan_cart_route_in(
    sim: &impl World,
    occupied: &impl Occupied,
    from: [i32; 2],
    to: [i32; 2],
) -> Option<Vec<(i32, i32)>> {
    let blocked = |x: i32, y: i32| occupied.contains(x, y);
    let cheap = |x: i32, y: i32| is_busy_way(sim, x, y);
    let path = plan_road_avoiding(sim.land(), from, to, &blocked, &cheap, None)?;
    if path.len() > MAX_CART_PATH {
        return None;
    }
    let busy = path.iter().filter(|p| is_busy_way(sim, p[0], p[1])).count();
    if (busy as f32) < ROAD_SHARE * path.len() as f32 {
        return None;
    }
    Some(path.iter().rev().map(|&[x, y]| (x, y)).collect())
}

/// Called when a field is harvested. Returns true when a cart of the tribe can carry the harvest to the
/// granary, so the grain waits at the field for it; false when the hands should carry it in as before.
pub(crate) fn haul_harvest(sim: &mut impl World, lineage: &str, at: (i32, i32), grain: u32) -> bool {
    if grain == 0 || carts_of(sim, lineage) == 0 {
        return false;
    }
    // A field has one staging area. Bring a new harvest in by hand
    // while the preceding crop still waits for storage.
    if sim
        .loads()
        .iter()
        .any(|w| w.lineage() == lineage && w.at() == [at.0, at.1])
    {
        return false;
    }
    if !stops(sim, lineage)
        .into_iter()
        .any(|stop| plan_cart_route(sim, [at.0, at.1], stop).is_some())
    {
        return false;
    }
    sim.enqueue(Load {
        lineage: lineage.to_string(),
        at: [at.0, at.1],
        grain,
        since: sim.now(),
    });
    true
}

/// Spawns a cart for each tribe that knows the wheel, has a granary and a field it can drive to, and
/// carts are capped per tribe. Then every cart moves one tile per `CART_STEP_TICKS` ticks.
pub(crate) fn tick_carts(sim: &mut impl World) {
    let now = sim.now();
    let spawn_every = if crate::sim::beat::racing() {
        CART_STEP * RACING_SPAWN_STEPS
    } else {
        CART_STEP
    };
    if Map::on_beat(now, spawn_every, Map::CART_PHASE) {
        spawn_carts(sim);
    }
    for _ in 0..crate::sim::beat::beats(now, CART_STEP_TICKS, 0) {
        run_carts(sim);
    }
}

/// Grain that has waited too long for a cart is brought in by hand after all.
fn release_stranded(sim: &mut impl World) {
    let now = sim.now();
    let stale: Vec<Load> = sim
        .loads()
        .iter()
        .filter(|w| now.saturating_sub(w.since()) >= STRANDED_GRAIN)
        .map(|w| w.snapshot())
        .collect();
    sim.keep_loads(|w| now.saturating_sub(w.since()) < STRANDED_GRAIN);
    for w in stale {
        let left = sim.deposit(&w.lineage, w.grain);
        if left > 0
            && sim
                .people()
                .iter()
                .any(|o| o.alive() && o.lineage_id().as_str() == w.lineage)
        {
            sim.enqueue(Load {
                grain: left,
                since: now,
                ..w
            });
        }
    }
}

fn spawn_carts(sim: &mut impl World) {
    release_stranded(sim);
    let wheeled: BTreeSet<String> = sim
        .people()
        .iter()
        .filter(|o| o.alive() && o.knows(WHEEL))
        .map(|o| o.lineage_id().to_string())
        .collect();
    let mut occupied: Option<_> = None;
    for lineage in wheeled {
        if carts_of(sim, &lineage) >= MAX_CARTS_PER_TRIBE {
            continue;
        }
        let Some(stop) = stops(sim, &lineage).into_iter().find(|&stop| {
            sim.fields()
                .filter(|f| {
                    f.owner_lineage == lineage && !f.harvested && chebyshev([f.x, f.y], stop) <= CART_REACH
                })
                .any(|f| {
                    let occupied = occupied.get_or_insert_with(|| sim.occupied());
                    plan_cart_route_in(sim, occupied, stop, [f.x, f.y]).is_some()
                })
        }) else {
            continue;
        };
        let id = sim.network().next_vehicle_id;
        sim.network_mut().next_vehicle_id += 1;
        let vehicle = Vehicle {
            id,
            kind: TransportKind::Cart,
            owner_lineage: lineage.clone(),
            x: stop[0],
            y: stop[1],
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: sim.now(),
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        };
        sim.network_mut().vehicles.push(vehicle);
    }
}

fn load_here(sim: &mut impl World, vi: usize) {
    let (network, loads) = sim.loading();
    let cart = &mut network.vehicles[vi];
    for w in loads {
        if w.lineage() == cart.owner_lineage && w.at() == [cart.x, cart.y] {
            let take = w.grain().min(CART_CAP - cart.cargo);
            w.remove(take);
            cart.cargo += take;
            if cart.cargo == CART_CAP {
                break;
            }
        }
    }
    sim.keep_loads(|w| w.grain() > 0);
    let now = sim.now();
    let cart = &mut sim.network_mut().vehicles[vi];
    cart.bound_for = None;
    cart.ready_tick = now + DWELL_TICKS;
}

/// When every reachable store is full or closed, let nearby residents
/// collect one emergency ration each before the carter retries.
fn roadside_rations(sim: &mut impl World, vi: usize) {
    let cart = &sim.network().vehicles[vi];
    let mut queue: Vec<_> = sim
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.alive()
                && o.lineage_id() == cart.owner_lineage
                && o.inv_food() == 0
                && o.energy() < 0.28
                && o.water_ticks() == 0
                && o.provisions() == 0
                && (o.x() - cart.x as f32).abs() + (o.y() - cart.y as f32).abs() <= 2.5
        })
        .map(|(i, o)| (i, o.energy()))
        .collect();
    queue.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    for (i, _) in queue.into_iter().take(cart.cargo as usize) {
        sim.network_mut().vehicles[vi].cargo -= 1;
        let tick = sim.now();
        sim.people_mut()[i].set_inv_food(1);
        sim.people_mut()[i].think("collecting grain from a cart", tick);
    }
}

fn run_carts(sim: &mut impl World) {
    let now = sim.now();
    let mut occupied: Option<_> = None;
    for vi in 0..sim.network().vehicles.len() {
        let v = &sim.network().vehicles[vi];
        if v.kind != TransportKind::Cart || now < v.ready_tick {
            continue;
        }
        let lineage = v.owner_lineage.clone();
        let (under_way, loaded, here) = (!v.route.is_empty(), v.cargo > 0, [v.x, v.y]);
        if under_way {
            let (nx, ny) = sim.network_mut().vehicles[vi]
                .route
                .pop()
                .unwrap_or((sim.network().vehicles[vi].x, sim.network().vehicles[vi].y));
            sim.network_mut().vehicles[vi].x = nx;
            sim.network_mut().vehicles[vi].y = ny;
            if sim.network().vehicles[vi].route.is_empty() {
                sim.network_mut().vehicles[vi].bound_for = None;
                sim.network_mut().vehicles[vi].ready_tick = now + DWELL_TICKS;
                if sim.network().vehicles[vi].cargo > 0 {
                    unload(sim, vi);
                } else {
                    load_here(sim, vi);
                }
            }
            continue;
        }
        // Standing still: take the grain to the granary when loaded, otherwise go to the nearest waiting field.
        if loaded {
            unload(sim, vi);
            if sim.network().vehicles[vi].cargo == 0 {
                continue;
            }
            let mut destinations = stops(sim, &lineage);
            destinations.sort_by_key(|&stop| (chebyshev(here, stop), stop));
            let route = destinations.into_iter().find_map(|stop| {
                let occupied = occupied.get_or_insert_with(|| sim.occupied());
                plan_cart_route_in(sim, occupied, here, stop).map(|r| (r, stop))
            });
            match route {
                Some((r, stop)) => {
                    super::road_net::note_route(sim, &r, 1);
                    sim.network_mut().vehicles[vi].route = r;
                    sim.network_mut().vehicles[vi].bound_for = Some((stop[0], stop[1]));
                }
                None => {
                    roadside_rations(sim, vi);
                    sim.network_mut().vehicles[vi].ready_tick = now + IDLE_TICKS;
                }
            }
            continue;
        }
        // The nearest fields with grain waiting, the first the cart can drive to.
        let mut fields: Vec<[i32; 2]> = sim
            .loads()
            .iter()
            .filter(|w| {
                w.lineage() == lineage
                    && w.grain() > 0
                    && !sim.network().vehicles.iter().any(|other| {
                        other.kind == TransportKind::Cart
                            && other.owner_lineage == lineage
                            && other.cargo == 0
                            && other.bound_for == Some((w.at()[0], w.at()[1]))
                    })
            })
            .map(|w| w.at())
            .collect();
        fields.sort_by_key(|&at| (chebyshev(at, here), at));
        fields.dedup();
        if fields.first() == Some(&here) {
            load_here(sim, vi);
            continue;
        }
        let found = fields.into_iter().take(CART_CANDIDATES).find_map(|field| {
            let occupied = occupied.get_or_insert_with(|| sim.occupied());
            plan_cart_route_in(sim, occupied, here, field).map(|r| (r, field))
        });
        match found {
            Some((r, field)) => {
                super::road_net::note_route(sim, &r, 1);
                sim.network_mut().vehicles[vi].route = r;
                sim.network_mut().vehicles[vi].bound_for = Some((field[0], field[1]));
            }
            None => sim.network_mut().vehicles[vi].ready_tick = now + IDLE_TICKS,
        }
    }
}

#[cfg(test)]
#[path = "carts_tests.rs"]
mod tests;
