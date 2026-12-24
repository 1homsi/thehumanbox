//! Village carts (once a tribe knows the wheel). A village with a granary and fields it can reach by its own
//! roads keeps an ox cart. A harvest is not carried straight into the stores: it waits at its field until
//! the cart comes, and the cart hauls up to `CART_CAP` measures a trip to the nearest granary along the road
//! (the cells the village built, or people walked). A field whose harvest the cart cannot reach is brought in
//! by hand as before.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::sim::economy::village_stores;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::transport::railways::stop_of;
use crate::sim::transport::transportation::{TransportKind, Vehicle};
use crate::sim::transport::village_roads::plan_road_avoiding;
use crate::world::grid::{TrailKind, ROAD_NONE};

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

/// Grain waiting at a field for a cart: `grain` measures of the harvest of the field at `at`, brought in at
/// tick `since`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CartGrain {
    pub lineage: String,
    pub at: [i32; 2],
    pub grain: u32,
    #[serde(default)]
    pub since: u64,
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn stops(sim: &Simulation, lineage: &str) -> Vec<[i32; 2]> {
    sim.settlements
        .buildings
        .iter()
        .filter(|b| {
            b.kind == BuildingKind::Granary
                && b.is_operational()
                && b.stock < village_stores::GRANARY_CAP
                && b.owner_lineage.as_deref() == Some(lineage)
        })
        .map(stop_of)
        .collect()
}

/// Only unload into the actual destination. A full or ruined granary
/// leaves the load aboard until another stop becomes available.
fn unload(sim: &mut Simulation, vi: usize) {
    let v = &mut sim.transport.vehicles[vi];
    for b in sim.settlements.buildings.iter_mut().filter(|b| {
        b.kind == BuildingKind::Granary
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(v.owner_lineage.as_str())
            && stop_of(b) == [v.x, v.y]
    }) {
        let n = v.cargo.min(village_stores::GRANARY_CAP.saturating_sub(b.stock));
        b.stock += n;
        v.cargo -= n;
    }
}

fn carts_of(sim: &Simulation, lineage: &str) -> usize {
    sim.transport
        .vehicles
        .iter()
        .filter(|v| v.kind == TransportKind::Cart && v.owner_lineage == lineage)
        .count()
}

/// A cell carts drive on: a road or track built, or a path people have trodden.
fn is_busy_way(sim: &Simulation, x: i32, y: i32) -> bool {
    sim.grid.road_at(x, y) != ROAD_NONE || sim.grid.trail_at(x, y, TrailKind::Path) >= BUSY_TRAIL
}

/// A cart's route from `from` to `to` over busy ways: the cells after `from`, last first, so the cart pops the
/// next cell off the end. `None` when no such way is within reach.
fn plan_cart_route(sim: &Simulation, from: [i32; 2], to: [i32; 2]) -> Option<Vec<(i32, i32)>> {
    plan_cart_route_in(sim, &village_stores::OccupiedMap::of(sim), from, to)
}

fn plan_cart_route_in(
    sim: &Simulation,
    occupied: &village_stores::OccupiedMap,
    from: [i32; 2],
    to: [i32; 2],
) -> Option<Vec<(i32, i32)>> {
    let blocked = |x: i32, y: i32| occupied.contains(x, y);
    let cheap = |x: i32, y: i32| is_busy_way(sim, x, y);
    let path = plan_road_avoiding(&sim.grid, from, to, &blocked, &cheap, None)?;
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
pub(crate) fn haul_harvest(sim: &mut Simulation, lineage: &str, at: (i32, i32), grain: u32) -> bool {
    if grain == 0 || carts_of(sim, lineage) == 0 {
        return false;
    }
    // A field has one staging area. Bring a new harvest in by hand
    // while the preceding crop still waits for storage.
    if sim
        .farming
        .cart_grain
        .iter()
        .any(|w| w.lineage == lineage && w.at == [at.0, at.1])
    {
        return false;
    }
    if !stops(sim, lineage)
        .into_iter()
        .any(|stop| plan_cart_route(sim, [at.0, at.1], stop).is_some())
    {
        return false;
    }
    sim.farming.cart_grain.push(CartGrain {
        lineage: lineage.to_string(),
        at: [at.0, at.1],
        grain,
        since: sim.tick_count,
    });
    true
}

/// Spawns a cart for each tribe that knows the wheel, has a granary and a field it can drive to, and
/// carts are capped per tribe. Then every cart moves one tile per `CART_STEP_TICKS` ticks.
pub(crate) fn tick_carts(sim: &mut Simulation) {
    let now = sim.tick_count;
    let spawn_every = if crate::sim::beat::racing() {
        CART_STEP * RACING_SPAWN_STEPS
    } else {
        CART_STEP
    };
    if crate::sim::simulation::on_beat(now, spawn_every, crate::sim::simulation::CART_PHASE) {
        spawn_carts(sim);
    }
    for _ in 0..crate::sim::beat::beats(now, CART_STEP_TICKS, 0) {
        run_carts(sim);
    }
}

/// Grain that has waited too long for a cart is brought in by hand after all.
fn release_stranded(sim: &mut Simulation) {
    let now = sim.tick_count;
    let stale: Vec<CartGrain> = sim
        .farming
        .cart_grain
        .iter()
        .filter(|w| now.saturating_sub(w.since) >= STRANDED_GRAIN)
        .cloned()
        .collect();
    sim.farming
        .cart_grain
        .retain(|w| now.saturating_sub(w.since) < STRANDED_GRAIN);
    for w in stale {
        let left = village_stores::deposit(sim, &w.lineage, w.grain);
        if left > 0
            && sim
                .organisms
                .iter()
                .any(|o| o.alive && o.lineage_id.as_str() == w.lineage)
        {
            sim.farming.cart_grain.push(CartGrain {
                grain: left,
                since: now,
                ..w
            });
        }
    }
}

fn spawn_carts(sim: &mut Simulation) {
    release_stranded(sim);
    let wheeled: BTreeSet<String> = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.discoveries.contains(WHEEL))
        .map(|o| o.lineage_id.to_string())
        .collect();
    let mut occupied: Option<village_stores::OccupiedMap> = None;
    for lineage in wheeled {
        if carts_of(sim, &lineage) >= MAX_CARTS_PER_TRIBE {
            continue;
        }
        let Some(stop) = stops(sim, &lineage).into_iter().find(|&stop| {
            sim.farming
                .farms
                .iter()
                .filter(|f| {
                    f.owner_lineage == lineage && !f.harvested && chebyshev([f.x, f.y], stop) <= CART_REACH
                })
                .any(|f| {
                    let occupied = occupied.get_or_insert_with(|| village_stores::OccupiedMap::of(sim));
                    plan_cart_route_in(sim, occupied, stop, [f.x, f.y]).is_some()
                })
        }) else {
            continue;
        };
        let id = sim.transport.next_vehicle_id;
        sim.transport.next_vehicle_id += 1;
        sim.transport.vehicles.push(Vehicle {
            id,
            kind: TransportKind::Cart,
            owner_lineage: lineage.clone(),
            x: stop[0],
            y: stop[1],
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: sim.tick_count,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        });
    }
}

fn load_here(sim: &mut Simulation, vi: usize) {
    let cart = &mut sim.transport.vehicles[vi];
    for w in &mut sim.farming.cart_grain {
        if w.lineage == cart.owner_lineage && w.at == [cart.x, cart.y] {
            let take = w.grain.min(CART_CAP - cart.cargo);
            w.grain -= take;
            cart.cargo += take;
            if cart.cargo == CART_CAP {
                break;
            }
        }
    }
    sim.farming.cart_grain.retain(|w| w.grain > 0);
    cart.bound_for = None;
    cart.ready_tick = sim.tick_count + DWELL_TICKS;
}

/// When every reachable store is full or closed, let nearby residents
/// collect one emergency ration each before the carter retries.
fn roadside_rations(sim: &mut Simulation, vi: usize) {
    let cart = &sim.transport.vehicles[vi];
    let mut queue: Vec<_> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.alive
                && o.lineage_id == cart.owner_lineage
                && o.inv_food == 0
                && o.energy < 0.28
                && o.water_ticks == 0
                && o.tools.get("winter_provisions").copied().unwrap_or_default() == 0
                && (o.x - cart.x as f32).abs() + (o.y - cart.y as f32).abs() <= 2.5
        })
        .map(|(i, o)| (i, o.energy))
        .collect();
    queue.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    for (i, _) in queue.into_iter().take(cart.cargo as usize) {
        sim.transport.vehicles[vi].cargo -= 1;
        sim.organisms[i].inv_food = 1;
        sim.organisms[i].think("collecting grain from a cart", sim.tick_count);
    }
}

fn run_carts(sim: &mut Simulation) {
    let now = sim.tick_count;
    let mut occupied: Option<village_stores::OccupiedMap> = None;
    for vi in 0..sim.transport.vehicles.len() {
        let v = &sim.transport.vehicles[vi];
        if v.kind != TransportKind::Cart || now < v.ready_tick {
            continue;
        }
        let lineage = v.owner_lineage.clone();
        let (under_way, loaded, here) = (!v.route.is_empty(), v.cargo > 0, [v.x, v.y]);
        if under_way {
            let (nx, ny) = sim.transport.vehicles[vi]
                .route
                .pop()
                .unwrap_or((sim.transport.vehicles[vi].x, sim.transport.vehicles[vi].y));
            sim.transport.vehicles[vi].x = nx;
            sim.transport.vehicles[vi].y = ny;
            if sim.transport.vehicles[vi].route.is_empty() {
                sim.transport.vehicles[vi].bound_for = None;
                sim.transport.vehicles[vi].ready_tick = now + DWELL_TICKS;
                if sim.transport.vehicles[vi].cargo > 0 {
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
            if sim.transport.vehicles[vi].cargo == 0 {
                continue;
            }
            let mut destinations = stops(sim, &lineage);
            destinations.sort_by_key(|&stop| (chebyshev(here, stop), stop));
            let route = destinations.into_iter().find_map(|stop| {
                let occupied = occupied.get_or_insert_with(|| village_stores::OccupiedMap::of(sim));
                plan_cart_route_in(sim, occupied, here, stop).map(|r| (r, stop))
            });
            match route {
                Some((r, stop)) => {
                    crate::sim::transport::road_net::note_route(sim, &r, 1);
                    sim.transport.vehicles[vi].route = r;
                    sim.transport.vehicles[vi].bound_for = Some((stop[0], stop[1]));
                }
                None => {
                    roadside_rations(sim, vi);
                    sim.transport.vehicles[vi].ready_tick = now + IDLE_TICKS;
                }
            }
            continue;
        }
        // The nearest fields with grain waiting, the first the cart can drive to.
        let mut fields: Vec<[i32; 2]> = sim
            .farming
            .cart_grain
            .iter()
            .filter(|w| {
                w.lineage == lineage
                    && w.grain > 0
                    && !sim.transport.vehicles.iter().any(|other| {
                        other.kind == TransportKind::Cart
                            && other.owner_lineage == lineage
                            && other.cargo == 0
                            && other.bound_for == Some((w.at[0], w.at[1]))
                    })
            })
            .map(|w| w.at)
            .collect();
        fields.sort_by_key(|&at| (chebyshev(at, here), at));
        fields.dedup();
        if fields.first() == Some(&here) {
            load_here(sim, vi);
            continue;
        }
        let found = fields.into_iter().take(CART_CANDIDATES).find_map(|field| {
            let occupied = occupied.get_or_insert_with(|| village_stores::OccupiedMap::of(sim));
            plan_cart_route_in(sim, occupied, here, field).map(|r| (r, field))
        });
        match found {
            Some((r, field)) => {
                crate::sim::transport::road_net::note_route(sim, &r, 1);
                sim.transport.vehicles[vi].route = r;
                sim.transport.vehicles[vi].bound_for = Some((field[0], field[1]));
            }
            None => sim.transport.vehicles[vi].ready_tick = now + IDLE_TICKS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::farming::agriculture::{CropKind, Farm};
    use crate::sim::settlements::buildings::Building;
    use crate::sim::tribes::eras::Era;
    use crate::world::grid::{WorldGrid, ROAD_TRACK};
    use crate::world::tiles::Tile;

    const TRIBE: &str = "carters";

    /// Grass with a dirt road along y = 100 from a granary at (92, 98) to a field at (116, 100), and a tribe
    /// whose first person knows the wheel.
    fn village() -> Simulation {
        let mut sim = Simulation::new(42);
        sim.wildlife.animals.clear();
        sim.transport.vehicles.clear();
        sim.farming.farms.clear();
        for y in 90..=110 {
            for x in 88..=130 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for x in 94..=116 {
            sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_TRACK;
        }
        sim.organisms.truncate(20);
        for o in sim.organisms.iter_mut() {
            o.alive = true;
            o.lineage_id = TRIBE.to_string().into();
        }
        sim.tribes
            .lineage_eras
            .insert(TRIBE.to_string().into(), Era::Iron);
        let mut granary = Building::new(9001, BuildingKind::Granary, 92, 97, Some(TRIBE.to_string()), 0);
        granary.condition = 1.0;
        sim.settlements.buildings.push(granary);
        sim
    }

    /// A ripe field of the tribe at (116, 100), at the end of the road.
    fn field(sim: &mut Simulation) {
        sim.farming.farms.push(Farm {
            id: 1,
            x: 116,
            y: 100,
            owner_lineage: TRIBE.to_string(),
            crop: CropKind::Wheat,
            planted_tick: 0,
            ready_tick: 0,
            harvested: false,
            prepared: false,
            season_timed: false,
            withered: false,
        });
    }

    fn wheeled(sim: &mut Simulation) {
        sim.organisms[0].discover(WHEEL);
    }

    fn run_to(sim: &mut Simulation, until: u64) {
        for t in sim.tick_count..=until {
            sim.tick_count = t;
            if t > 0 && t.is_multiple_of(CART_STEP) {
                spawn_carts(sim);
            }
            if t.is_multiple_of(CART_STEP_TICKS) {
                run_carts(sim);
            }
        }
    }

    fn stock(sim: &Simulation) -> u32 {
        sim.settlements
            .buildings
            .iter()
            .find(|b| b.kind == BuildingKind::Granary)
            .map(|b| b.stock)
            .unwrap_or(0)
    }

    #[test]
    fn no_cart_before_the_wheel() {
        let mut sim = village();
        field(&mut sim);
        spawn_carts(&mut sim);
        assert_eq!(
            carts_of(&sim, TRIBE),
            0,
            "a tribe without the wheel builds no carts"
        );
        assert!(!haul_harvest(&mut sim, TRIBE, (116, 100), 10));
    }

    #[test]
    fn a_harvest_waits_at_the_field_and_the_cart_brings_it_to_the_granary() {
        let mut sim = village();
        wheeled(&mut sim);
        field(&mut sim);
        spawn_carts(&mut sim);
        assert_eq!(carts_of(&sim, TRIBE), 1, "one cart for the tribe");
        assert!(
            haul_harvest(&mut sim, TRIBE, (116, 100), 10),
            "the cart can reach the field"
        );
        assert_eq!(stock(&sim), 0, "the grain is not in the stores yet");
        run_to(&mut sim, 400);
        assert_eq!(stock(&sim), 10, "the cart brought the whole harvest in");
        assert!(sim.farming.cart_grain.is_empty());
    }

    #[test]
    fn a_field_with_no_road_back_is_brought_in_by_hand() {
        let mut sim = village();
        wheeled(&mut sim);
        field(&mut sim);
        spawn_carts(&mut sim);
        for x in 94..=116 {
            sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_NONE;
        }
        assert!(!haul_harvest(&mut sim, TRIBE, (116, 100), 10));
        assert!(sim.farming.cart_grain.is_empty());
    }

    #[test]
    fn grain_no_cart_can_reach_is_brought_in_by_hand() {
        let mut sim = village();
        wheeled(&mut sim);
        field(&mut sim);
        spawn_carts(&mut sim);
        assert!(haul_harvest(&mut sim, TRIBE, (116, 100), 10));
        for x in 94..=116 {
            sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_NONE;
        }
        run_to(&mut sim, 60 + STRANDED_GRAIN);
        assert!(
            sim.farming.cart_grain.is_empty(),
            "the stranded harvest is released"
        );
        assert_eq!(stock(&sim), 10, "and the hands bring it in");
    }

    #[test]
    fn a_cart_at_the_field_loads_without_waiting_for_a_route() {
        let mut s = village();
        wheeled(&mut s);
        field(&mut s);
        spawn_carts(&mut s);
        s.transport.vehicles[0].x = 116;
        s.transport.vehicles[0].y = 100;
        s.farming.cart_grain.push(CartGrain {
            lineage: TRIBE.into(),
            at: [116, 100],
            grain: 15,
            since: 0,
        });
        run_carts(&mut s);
        assert_eq!(s.transport.vehicles[0].cargo, 12);
        assert_eq!(s.farming.cart_grain[0].grain, 3);
        assert_eq!(s.transport.vehicles[0].bound_for, None);
    }

    #[test]
    fn a_stranded_cart_only_feeds_nearby_people_without_supplies() {
        let mut s = village();
        wheeled(&mut s);
        field(&mut s);
        spawn_carts(&mut s);
        s.settlements.buildings.clear();
        s.transport.vehicles[0].cargo = 1;
        s.organisms.truncate(4);
        for (i, o) in s.organisms.iter_mut().enumerate() {
            o.x = s.transport.vehicles[0].x as f32;
            o.y = s.transport.vehicles[0].y as f32;
            o.energy = [0.23, 0.15, 0.1, 0.05][i];
            o.inv_food = 0;
        }
        s.organisms[2].tools.insert("winter_provisions".into(), 1);
        s.organisms[3].x += 10.;
        run_carts(&mut s);
        assert_eq!(s.transport.vehicles[0].cargo, 0);
        assert_eq!(
            s.organisms.iter().map(|o| o.inv_food).collect::<Vec<_>>(),
            [0, 1, 0, 0]
        );
    }

    #[test]
    fn storage_filling_during_transit_keeps_the_balance_on_board() {
        let mut s = village();
        wheeled(&mut s);
        field(&mut s);
        spawn_carts(&mut s);
        assert!(haul_harvest(&mut s, TRIBE, (116, 100), 10));
        run_to(&mut s, 60);
        let store = s.settlements.buildings.iter().position(|b| b.id == 9001).unwrap();
        s.settlements.buildings[store].stock = village_stores::GRANARY_CAP - 2;
        run_to(&mut s, 300);
        assert_eq!(s.transport.vehicles[0].cargo, 8);
        assert_eq!(stock(&s), village_stores::GRANARY_CAP);
        s.settlements.buildings[store].stock -= 8;
        run_to(&mut s, 500);
        assert_eq!(s.transport.vehicles[0].cargo, 0);
        assert_eq!(stock(&s), village_stores::GRANARY_CAP);
    }

    #[test]
    fn stranded_grain_retries_only_the_unstored_balance() {
        let mut s = village();
        let store = s.settlements.buildings.iter().position(|b| b.id == 9001).unwrap();
        s.settlements.buildings[store].stock = village_stores::GRANARY_CAP - 1;
        s.farming.cart_grain.push(CartGrain {
            lineage: TRIBE.into(),
            at: [116, 100],
            since: 0,
            grain: 6,
        });
        s.tick_count = STRANDED_GRAIN;
        release_stranded(&mut s);
        assert_eq!(s.farming.cart_grain[0].grain, 5);
        s.settlements.buildings[store].stock -= 5;
        s.tick_count += STRANDED_GRAIN;
        release_stranded(&mut s);
        assert!(s.farming.cart_grain.is_empty());
        assert_eq!(stock(&s), village_stores::GRANARY_CAP);
    }

    #[test]
    fn a_cart_takes_no_more_than_its_load() {
        let mut sim = village();
        wheeled(&mut sim);
        field(&mut sim);
        spawn_carts(&mut sim);
        assert!(haul_harvest(&mut sim, TRIBE, (116, 100), 20));
        run_to(&mut sim, 60);
        let left: u32 = sim.farming.cart_grain.iter().map(|w| w.grain).sum();
        assert_eq!(
            left,
            20 - CART_CAP,
            "one trip carries the cart's load and no more"
        );
    }
}
