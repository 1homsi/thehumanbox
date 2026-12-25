//! Fishing boats. A coastal tribe keeps a small fleet at its harbour: an unmanned boat sails short
//! loops over the water near the harbour by day, and makes for its mooring at night and in storms.
//! A boat set down on dry land by a crossing (see `boats.rs`) puts back out to its harbour.
//! Fleet boats carry no passengers, so the crossings in `boats.rs` never take one.
use super::harbours::{take_from_warehouse, unload_into_warehouse};
use super::ports::*;
use super::transportation::TransportKind;
use crate::world::tiles::Tile;

const CARDINAL: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// Boats a tribe keeps at most.
pub(crate) const MAX_PER_TRIBE: usize = 3;
/// Boats in the whole world at most.
pub(crate) const MAX_FLEET: usize = 40;
/// Tribe members needed before a harbour is worth a boat.
pub(crate) const MIN_TRIBE_FOR_BOAT: usize = 6;
/// How far from a home a harbour may lie, in tiles.
const HARBOUR_RANGE: i32 = 5;
/// How far from its harbour a boat fishes, in tiles (a square search box).
const REACH: i32 = 8;
/// How far from its harbour a boat may be and still find its way home, in tiles.
const HOME_RANGE: i32 = 40;
/// Ticks between two steps of a boat under way (eight tiles take 24 ticks).
const STEP_TICKS: u64 = 3;
/// Ticks between two attempts to plan a voyage for one boat (keeps stranded boats cheap).
const PLAN_TICKS: u64 = 6;
/// Ticks between two looks for a trade voyage, in fair weather.
const TRADE_CHECK_TICKS: u64 = 200;
/// Food a trade boat carries on one voyage, at most.
const TRADE_LOAD: u32 = 3;
/// A ship (a sailing ship from the classical age, a steamship from the industrial age) carries this much food.
const SHIP_LOAD: u32 = 8;
/// How far a ship's water reaches for a trade voyage, in tiles of sea (boats reach `TRADE_RANGE`).
const SHIP_RANGE: i32 = 90;
/// How often a moored boat is refitted as a ship, once its tribe has reached the classical age.
const REFIT_TICKS: u64 = 500;
/// The earliest age a tribe refits its boats as ships.
const SHIP_ERA: Era = Era::Classical;
/// How far by water a trade voyage may reach from its harbour, in tiles.
const TRADE_RANGE: i32 = 40;
/// How close to a harbour a person must stand to load or receive a trade boat's food, in tiles.
const QUAY_RANGE: i32 = 6;
/// Food a fishing boat lands on the quay when it comes home from a loop.
const CATCH: u32 = 2;

/// A breadth-first search over water inside a square box: how many steps each tile lies from the
/// start, and which tile it was reached from.
struct WaterChart {
    x0: i32,
    y0: i32,
    side: i32,
    steps: Vec<u32>,
    from: Vec<u32>,
}

impl WaterChart {
    fn new(grid: &impl Ground, start: (i32, i32), centre: (i32, i32), radius: i32) -> Option<Self> {
        Self::search(grid, start, centre, radius, None)
    }

    fn search(
        grid: &impl Ground,
        start: (i32, i32),
        centre: (i32, i32),
        radius: i32,
        goal: Option<(i32, i32)>,
    ) -> Option<Self> {
        let side = 2 * radius + 1;
        let mut chart = WaterChart {
            x0: centre.0 - radius,
            y0: centre.1 - radius,
            side,
            steps: vec![u32::MAX; (side * side) as usize],
            from: vec![0; (side * side) as usize],
        };
        let s = chart.index(start)?;
        if grid.get(start.0, start.1) != Tile::Water {
            return None;
        }
        chart.steps[s] = 0;
        if goal == Some(start) {
            return Some(chart);
        }
        let mut queue = std::collections::VecDeque::from([start]);
        while let Some(p) = queue.pop_front() {
            let here = chart.index(p)?;
            for (dx, dy) in CARDINAL {
                let q = (p.0 + dx, p.1 + dy);
                let Some(qi) = chart.index(q) else { continue };
                if chart.steps[qi] == u32::MAX && grid.get(q.0, q.1) == Tile::Water {
                    chart.steps[qi] = chart.steps[here] + 1;
                    chart.from[qi] = here as u32;
                    if goal == Some(q) {
                        return Some(chart);
                    }
                    queue.push_back(q);
                }
            }
        }
        Some(chart)
    }

    fn index(&self, p: (i32, i32)) -> Option<usize> {
        let (x, y) = (p.0 - self.x0, p.1 - self.y0);
        if x < 0 || y < 0 || x >= self.side || y >= self.side {
            return None;
        }
        Some((y * self.side + x) as usize)
    }

    fn tile(&self, i: usize) -> (i32, i32) {
        (self.x0 + (i as i32) % self.side, self.y0 + (i as i32) / self.side)
    }

    /// The route to a reached tile, in boat order: the target first, the first step last.
    fn route_to(&self, target: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        let mut cur = self.index(target)?;
        if self.steps[cur] == u32::MAX {
            return None;
        }
        let mut route = vec![target];
        while self.steps[cur] > 1 {
            cur = self.from[cur] as usize;
            route.push(self.tile(cur));
        }
        Some(route)
    }
}

/// The water tile nearest to (x, y) that lies beside dry land, within `HARBOUR_RANGE`.
pub(crate) fn harbour_near(grid: &impl Ground, x: i32, y: i32) -> Option<(i32, i32)> {
    let mut best: Option<((i32, i32), i32)> = None;
    for dy in -HARBOUR_RANGE..=HARBOUR_RANGE {
        for dx in -HARBOUR_RANGE..=HARBOUR_RANGE {
            let (wx, wy) = (x + dx, y + dy);
            if !Map::in_bounds(wx, wy) || grid.get(wx, wy) != Tile::Water {
                continue;
            }
            let shore = CARDINAL.iter().any(|&(ex, ey)| {
                let (nx, ny) = (wx + ex, wy + ey);
                Map::in_bounds(nx, ny) && grid.get(nx, ny).walkable() && grid.get(nx, ny) != Tile::Water
            });
            let d = dx.abs() + dy.abs();
            if shore && best.is_none_or(|(_, bd)| d < bd) {
                best = Some(((wx, wy), d));
            }
        }
    }
    best.map(|(p, _)| p)
}

/// The way from a harbour to the dry land beside it (a cardinal step), for the pier drawn there.
pub(crate) fn harbour_shore(grid: &impl Ground, harbour: (i32, i32)) -> Option<(i32, i32)> {
    CARDINAL.iter().copied().find(|&(dx, dy)| {
        let (x, y) = (harbour.0 + dx, harbour.1 + dy);
        Map::in_bounds(x, y) && grid.get(x, y).walkable() && grid.get(x, y) != Tile::Water
    })
}

/// Whether a person stands close enough to a harbour to load or receive from its boat.
pub(crate) fn on_quay(o: &impl Traveller, quay: (i32, i32)) -> bool {
    (o.x() as i32 - quay.0).abs().max((o.y() as i32 - quay.1).abs()) <= QUAY_RANGE
}

/// A water tile beside `p`, for a boat that was set down on dry land.
fn water_beside(grid: &impl Ground, p: (i32, i32)) -> Option<(i32, i32)> {
    CARDINAL
        .iter()
        .map(|&(dx, dy)| (p.0 + dx, p.1 + dy))
        .find(|&(x, y)| Map::in_bounds(x, y) && grid.get(x, y) == Tile::Water)
}

pub(crate) trait FleetRules:
    World + super::own_boats::OwnBoatsRules + super::boats::BoatsRules
{
    /// Launches fleet boats for coastal tribes, sends trade boats out, and moves the unmanned ones.
    fn tick_fleet(&mut self) {
        super::harbours::tick_ports(self);
        if crate::sim::beat::falls(self.now(), REFIT_TICKS) {
            self.refit_ships();
        }
        self.tick_trade();
        self.move_fleet_boats();
        self.tick_stranded_boats();
        self.tick_own_boats();
    }

    /// In fair weather a moored fishing boat takes food from the people on its quay and sails to the
    /// nearest harbour of another tribe that the water reaches (see `unload_at`).
    /// A moored fishing boat whose tribe has reached the classical age is refitted as a ship: a
    /// sailing ship from then on, a steamship once the tribe is industrial (the hull follows the era).
    fn refit_ships(&mut self) {
        for i in 0..self.network().vehicles.len() {
            let v = &self.network().vehicles[i];
            if v.kind != TransportKind::Boat
                || v.harbour.is_none()
                || !v.occupants.is_empty()
                || !v.route.is_empty()
                || self.age(&v.owner_lineage) < SHIP_ERA
            {
                continue;
            }
            self.network_mut().vehicles[i].kind = TransportKind::Ship;
        }
    }

    fn tick_trade(&mut self) {
        if !crate::sim::beat::falls(self.now(), TRADE_CHECK_TICKS) || self.night() || self.storm() {
            return;
        }
        for i in 0..self.network().vehicles.len() {
            let v = &self.network().vehicles[i];
            let ship = v.kind == TransportKind::Ship;
            if !(ship || v.kind == TransportKind::Boat)
                || !v.occupants.is_empty()
                || v.bound_for.is_some()
                || v.cargo > 0
                || !v.route.is_empty()
            {
                continue;
            }
            let Some(home) = v.harbour else { continue };
            if (v.x, v.y) != home {
                continue;
            }
            let owner = v.owner_lineage.clone();
            let (range, load) = if ship {
                (SHIP_RANGE, SHIP_LOAD)
            } else {
                (TRADE_RANGE, TRADE_LOAD)
            };
            let in_reach = self.network().vehicles.iter().any(|w| {
                w.harbour.is_some_and(|h| {
                    w.owner_lineage != owner
                        && h != home
                        && (h.0 - home.0).abs() <= range
                        && (h.1 - home.1).abs() <= range
                })
            });
            if !in_reach {
                continue;
            }
            let Some(chart) = WaterChart::new(self.land(), home, home, range) else {
                continue;
            };
            // The nearest harbour of another tribe that the water reaches.
            let mut dest: Option<((i32, i32), u32)> = None;
            for w in &self.network().vehicles {
                let Some(h) = w.harbour else { continue };
                if w.owner_lineage == owner || h == home {
                    continue;
                }
                let Some(k) = chart.index(h) else { continue };
                let steps = chart.steps[k];
                if steps != u32::MAX && dest.is_none_or(|(_, best)| steps < best) {
                    dest = Some((h, steps));
                }
            }
            let Some((dest, _)) = dest else { continue };
            let Some(route) = chart.route_to(dest) else {
                continue;
            };
            // Goods from the warehouse at home first, then food from the people on the quay, up to the hold's size.
            let mut loaded = take_from_warehouse(self, &owner, home, load);
            for o in self
                .people_mut()
                .iter_mut()
                .filter(|o| o.alive() && o.lineage_id() == owner && on_quay(*o, home))
            {
                while o.inv_food() > 0 && loaded < load {
                    o.set_inv_food(o.inv_food() - 1);
                    loaded += 1;
                }
                if loaded >= load {
                    break;
                }
            }
            if loaded == 0 {
                continue;
            }
            let v = &mut self.network_mut().vehicles[i];
            v.cargo = loaded;
            v.bound_for = Some(dest);
            v.route = route;
        }
    }

    /// A fishing boat that comes home lands its catch on the quay: food for the nearest person there.
    fn land_catch(&mut self, quay: (i32, i32)) {
        let receiver = self
            .people()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive() && on_quay(*o, quay))
            .min_by_key(|(_, o)| (o.x() as i32 - quay.0).abs() + (o.y() as i32 - quay.1).abs())
            .map(|(k, _)| k);
        if let Some(k) = receiver {
            let o = &mut self.people_mut()[k];
            o.set_inv_food((u32::from(o.inv_food()) + CATCH).min(u32::from(u8::MAX)) as u8);
            o.log_event("the boat came in with fish for the quay".into());
        }
    }

    /// A trade boat has reached the far harbour: its food goes to the nearest person on that quay,
    /// and the boat sails home.
    fn unload_at(&mut self, i: usize, quay: (i32, i32), harbour: (i32, i32)) {
        let owner = self.network().vehicles[i].owner_lineage.clone();
        // Goods go into a warehouse of the tribe at the quay first; food that does not fit comes ashore.
        let cargo = unload_into_warehouse(self, &owner, quay, self.network().vehicles[i].cargo);
        if cargo > 0 {
            let receiver = self
                .people()
                .iter()
                .enumerate()
                .filter(|(_, o)| o.alive() && on_quay(*o, quay))
                .min_by_key(|(_, o)| (o.x() as i32 - quay.0).abs() + (o.y() as i32 - quay.1).abs())
                .map(|(k, _)| k);
            if let Some(k) = receiver {
                let o = &mut self.people_mut()[k];
                o.set_inv_food((u32::from(o.inv_food()) + cargo).min(u32::from(u8::MAX)) as u8);
                o.log_event("food came to the quay by boat from another tribe".into());
            }
        }
        let v = &mut self.network_mut().vehicles[i];
        v.cargo = 0;
        v.bound_for = None;
        self.route_home(i, quay, harbour);
    }

    /// Steps each unmanned fleet boat along its route, and plans its next voyage when the route is done.
    fn move_fleet_boats(&mut self) {
        let home_bound = self.storm() || self.night();
        let now = self.now();
        for i in 0..self.network().vehicles.len() {
            let v = &self.network().vehicles[i];
            if !(v.kind == TransportKind::Boat || v.kind == TransportKind::Ship) || !v.occupants.is_empty() {
                continue;
            }
            let Some(harbour) = v.harbour else { continue };
            let (id, at) = (v.id, (v.x, v.y));
            let may_plan = crate::sim::beat::falls(now + id as u64, PLAN_TICKS);
            let on_water = self.land().get(at.0, at.1) == Tile::Water;
            if home_bound {
                // Storm or dusk: moor at the harbour and stay there until the weather and the light allow.
                if at == harbour {
                    self.network_mut().vehicles[i].route.clear();
                } else if may_plan && self.network().vehicles[i].route.first() != Some(&harbour) {
                    self.route_home(i, at, harbour);
                }
            } else if !on_water {
                // Set down on land by a crossing: put back out to the harbour in any light.
                if may_plan && self.network().vehicles[i].route.is_empty() {
                    self.route_home(i, at, harbour);
                }
            } else if may_plan && self.network().vehicles[i].route.is_empty() {
                match self.network().vehicles[i].bound_for {
                    Some(dest) if at == dest => self.unload_at(i, dest, harbour),
                    Some(dest) => {
                        self.plan_route(i, at, dest, TRADE_RANGE * 2);
                    }
                    None => self.plan_loop(i, at, harbour),
                }
            }
            if crate::sim::beat::falls(now + id as u64, STEP_TICKS) {
                if let Some(&next) = self.network().vehicles[i].route.last() {
                    let tile = self.land().get(next.0, next.1);
                    if tile == Tile::Water || (tile.walkable() && tile != Tile::Fire) {
                        self.network_mut().vehicles[i].route.pop();
                        self.network_mut().vehicles[i].x = next.0;
                        self.network_mut().vehicles[i].y = next.1;
                        let home = self.network().vehicles[i].route.is_empty()
                            && self.network().vehicles[i].bound_for.is_none()
                            && (next.0, next.1) == harbour;
                        if home {
                            self.land_catch(harbour);
                        }
                    } else {
                        self.network_mut().vehicles[i].route.clear();
                    }
                }
            }
        }
    }

    /// A water route from the boat (or from the water beside the land it is on) to the harbour.
    fn route_home(&mut self, i: usize, at: (i32, i32), harbour: (i32, i32)) {
        if self.land().get(at.0, at.1) == Tile::Water {
            self.plan_route(i, at, harbour, HOME_RANGE);
        } else if let Some(water) = water_beside(self.land(), at) {
            if self.plan_route(i, water, harbour, HOME_RANGE) {
                // The boat puts out from the land onto the water beside it first.
                self.network_mut().vehicles[i].route.push(water);
            }
        }
    }

    /// Sets the route of vehicle `i` to a water route from `from` to `to`, searched in a box of
    /// `radius` around `to`. Returns false, and keeps the old route, when there is none.
    fn plan_route(&mut self, i: usize, from: (i32, i32), to: (i32, i32), radius: i32) -> bool {
        let Some(chart) = WaterChart::search(self.land(), from, to, radius, Some(to)) else {
            return false;
        };
        let Some(route) = chart.route_to(to) else {
            return false;
        };
        self.network_mut().vehicles[i].route = route;
        true
    }

    /// A fishing loop: a random water tile within reach of the harbour, two or more steps away.
    fn plan_loop(&mut self, i: usize, at: (i32, i32), harbour: (i32, i32)) {
        let Some(chart) = WaterChart::new(self.land(), at, harbour, REACH) else {
            return;
        };
        let mut far: Vec<(i32, i32)> = (0..chart.steps.len())
            .filter(|&k| chart.steps[k] != u32::MAX && chart.steps[k] >= 2)
            .map(|k| chart.tile(k))
            .collect();
        if far.is_empty() {
            return;
        }
        let pick = ((self.roll() * far.len() as f32) as usize).min(far.len() - 1);
        let target = far.swap_remove(pick);
        if let Some(route) = chart.route_to(target) {
            self.network_mut().vehicles[i].route = route;
        }
    }
}

#[cfg(test)]
#[path = "fleet_ship_tests.rs"]
mod ship_tests;
#[cfg(test)]
#[path = "fleet_tests.rs"]
mod tests;
