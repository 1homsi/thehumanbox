//! Small, bounded coastal voyages. Boat passengers still run normal metabolism.
use super::ports::*;
use super::transportation::{TransportKind, Vehicle};
use crate::world::tiles::Tile;

const CARDINAL: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// Where a choice came from when a boat carries its passenger one tile on (see `org_act`).
pub(crate) const TRAVEL: &str = "boat_travel";
/// The same for a passenger drinking over the side.
pub(crate) const DRINK_ABOARD: &str = "boat_drink";

/// Goods a passenger brings aboard: what they carry in hand (wood, stone and food).
/// Shown on the deck; it does not change how the crossing goes.
fn goods_carried(person: &impl Traveller) -> u32 {
    u32::from(person.inv_wood()) + u32::from(person.inv_stone()) + u32::from(person.inv_food())
}

// Routes cross water to a dry shore; never cut across land or mountains.
fn crossing(grid: &impl Ground, start: (i32, i32), minimum: i32) -> Option<Vec<(i32, i32)>> {
    for (dx, dy) in CARDINAL {
        let mut route = Vec::new();
        for distance in 1..=64 {
            let p = (start.0 + dx * distance, start.1 + dy * distance);
            if !Map::in_bounds(p.0, p.1) {
                break;
            }
            let tile = grid.get(p.0, p.1);
            if tile == Tile::Water {
                route.push(p);
            } else {
                if distance >= minimum && tile.walkable() && !matches!(tile, Tile::Fire | Tile::Flooded) {
                    route.push(p);
                    route.reverse();
                    return Some(route);
                }
                break;
            }
        }
    }
    None
}

/// How often coastal tribes look for unsettled land to colonise.
const COLONY_CHECK_TICKS: u64 = 400;
/// Longest sea route a colonising flotilla will attempt, in tiles.
const MAX_VOYAGE: i32 = 260;
/// Smallest landmass worth settling, in walkable tiles.
const MIN_COLONY_LAND: usize = 25;
/// How often idle boats left on a shore are looked at (see `tick_stranded_boats`).
const STRAND_CHECK_TICKS: u64 = 300;
/// How near (in tiles) a person must be to claim a stranded boat.
const CLAIM_RANGE: i32 = 4;
/// Ticks after a boat was last used before a boat nobody claims is broken up.
const SCRAP_AFTER: u64 = 1200;

pub(crate) trait BoatsRules: World + super::own_boats::OwnBoatsRules {
    /// The voyage boat this person is aboard, if any. Ferries and boats of their own are not voyages.
    fn voyage_of(&self, idx: usize) -> Option<usize> {
        let person = &self.people()[idx];
        self.network().vehicles.iter().position(|v| {
            v.kind == TransportKind::Boat
                && v.ferry.is_none()
                && v.occupants.first().is_some_and(|id| person.id() == *id)
        })
    }

    /// Saves from before boats carried their passengers can hold people who count as aboard a boat that is
    /// somewhere else. They are let go as the world loads.
    fn release_the_parted(&mut self) {
        let at: crate::hashing::FxHashMap<&str, (i32, i32)> = self
            .people()
            .iter()
            .filter(|o| o.alive())
            .map(|o| (o.id().as_str(), (o.x() as i32, o.y() as i32)))
            .collect();
        for v in &mut self.network_mut().vehicles {
            if v.kind == TransportKind::Boat
                && v.ferry.is_none()
                && v.occupants
                    .first()
                    .is_some_and(|id| at.get(id.as_str()) != Some(&(v.x, v.y)))
            {
                v.occupants.clear();
                v.route.clear();
            }
        }
    }

    /// A boat left on a shore after its crossing (or a colonists' boat) belongs to nobody. The tribe
    /// living nearest claims it, so it is theirs to take the next crossing; a boat nobody lives near
    /// is broken up after a while, so the boats of a long-settled coast do not fill the fleet's space.
    fn tick_stranded_boats(&mut self) {
        let now = self.now();
        if !crate::sim::beat::falls(now, STRAND_CHECK_TICKS) {
            return;
        }
        let mut claims: Vec<(usize, String)> = Vec::new();
        let mut scrap: Vec<usize> = Vec::new();
        for (i, v) in self.network().vehicles.iter().enumerate() {
            if v.kind != TransportKind::Boat
                || v.harbour.is_some()
                || v.ferry.is_some()
                || v.keeper.is_some()
                || !v.occupants.is_empty()
                || !v.route.is_empty()
                || now < v.ready_tick
            {
                continue;
            }
            let nearest = self
                .people()
                .iter()
                .filter(|o| {
                    o.alive() && (o.x() as i32 - v.x).abs().max((o.y() as i32 - v.y).abs()) <= CLAIM_RANGE
                })
                .min_by_key(|o| (o.x() as i32 - v.x).abs().max((o.y() as i32 - v.y).abs()));
            match nearest {
                Some(o) if o.lineage_id() != v.owner_lineage => claims.push((i, o.lineage_id().to_string())),
                Some(_) => {}
                None if now >= v.ready_tick + SCRAP_AFTER => scrap.push(i),
                None => {}
            }
        }
        for (i, lineage) in claims {
            let v = &mut self.network_mut().vehicles[i];
            v.owner_lineage = lineage;
            v.ready_tick = now;
        }
        for i in scrap.into_iter().rev() {
            self.network_mut().vehicles.remove(i);
        }
    }

    /// Coastal tribes send small flotillas to land nobody lives on (an
    /// island across the sea, or one the player raised). Each colonist
    /// sails their own boat along a water route that may bend around
    /// headlands; `boat_action` then carries them across tick by tick.
    fn tick_colonization(&mut self) {
        if !Map::on_beat(
            self.now(),
            crate::sim::beat::sparse(COLONY_CHECK_TICKS).0,
            COLONY_PHASE,
        ) {
            return;
        }
        let boats = self
            .network()
            .vehicles
            .iter()
            .filter(|v| v.kind == TransportKind::Boat && v.keeper.is_none())
            .count();
        if boats >= 96 {
            return;
        }
        let size = WIDTH * HEIGHT;
        // Landmasses, by walkable tiles, and who lives on each.
        let (comp, comp_size) = self.land().land_components();
        let mut residents = vec![0usize; comp_size.len()];
        for o in self.people().iter().filter(|o| o.alive()) {
            let i = Map::idx(o.x() as i32, o.y() as i32);
            if comp[i] != u32::MAX {
                residents[comp[i] as usize] += 1;
            }
        }
        // Landmasses a boat is already heading for count as claimed.
        for v in self
            .network()
            .vehicles
            .iter()
            .filter(|v| v.kind == TransportKind::Boat && !v.occupants.is_empty())
        {
            if let Some(&(lx, ly)) = v.route.first() {
                let i = Map::idx(lx, ly);
                if comp[i] != u32::MAX {
                    residents[comp[i] as usize] += 1;
                }
            }
        }
        let unsettled: Vec<bool> = comp_size
            .iter()
            .zip(&residents)
            .map(|(&n, &r)| n >= MIN_COLONY_LAND && r == 0)
            .collect();
        if !unsettled.iter().any(|&u| u) {
            return;
        }
        // Sea distance from every unsettled shore, with each water tile
        // pointing one step closer to landfall.
        let mut dist = vec![i32::MAX; size];
        let mut next = vec![usize::MAX; size];
        let mut queue = std::collections::VecDeque::new();
        for i in 0..size {
            let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
            if self.land().get(x, y) != Tile::Water {
                continue;
            }
            for (dx, dy) in CARDINAL {
                let (nx, ny) = (x + dx, y + dy);
                if !Map::in_bounds(nx, ny) {
                    continue;
                }
                let ni = Map::idx(nx, ny);
                if comp[ni] != u32::MAX && unsettled[comp[ni] as usize] {
                    dist[i] = 0;
                    next[i] = ni;
                    queue.push_back(i);
                    break;
                }
            }
        }
        while let Some(i) = queue.pop_front() {
            if dist[i] >= MAX_VOYAGE {
                continue;
            }
            let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
            for (dx, dy) in CARDINAL {
                let (nx, ny) = (x + dx, y + dy);
                if !Map::in_bounds(nx, ny) {
                    continue;
                }
                let ni = Map::idx(nx, ny);
                if dist[ni] == i32::MAX && self.land().get(nx, ny) == Tile::Water {
                    dist[ni] = dist[i] + 1;
                    next[ni] = i;
                    queue.push_back(ni);
                }
            }
        }
        // The best-placed tribe that can build boats sends a party.
        let seafaring = |o: &Self::Person| {
            ["fishing", "raft_building", "navigation", "sailing"]
                .iter()
                .any(|d| o.knows(d))
        };
        let mut launch: Option<(String, usize, i32)> = None;
        for (idx, o) in self.people().iter().enumerate() {
            if !o.alive() || o.age() < 700 || o.energy() < 0.5 || o.hydration() < 0.5 || !seafaring(o) {
                continue;
            }
            let (x, y) = (o.x() as i32, o.y() as i32);
            for (dx, dy) in CARDINAL {
                let (nx, ny) = (x + dx, y + dy);
                if !Map::in_bounds(nx, ny) {
                    continue;
                }
                let d = dist[Map::idx(nx, ny)];
                if d < i32::MAX && launch.as_ref().is_none_or(|l| d < l.2) {
                    launch = Some((o.lineage_id().to_string(), idx, d));
                }
            }
        }
        let Some((lineage, leader, _)) = launch else {
            return;
        };
        let tribe_size = self
            .people()
            .iter()
            .filter(|o| o.alive() && o.lineage_id() == lineage)
            .count();
        if tribe_size < 8 {
            return;
        }
        // The leader and up to five coastal kin nearby, men and women both
        // so the colony can grow.
        let (lx, ly) = (self.people()[leader].x(), self.people()[leader].y());
        let mut party: Vec<usize> = vec![leader];
        for (idx, o) in self.people().iter().enumerate() {
            if party.len() >= 6 {
                break;
            }
            if idx == leader
                || !o.alive()
                || o.age() < 700
                || o.lineage_id() != lineage
                || (o.x() - lx).abs() + (o.y() - ly).abs() > 10.0
            {
                continue;
            }
            party.push(idx);
        }
        if party.len() < 2 {
            return;
        }
        let mut sailed = 0;
        for &idx in &party {
            let (x, y) = (self.people()[idx].x() as i32, self.people()[idx].y() as i32);
            // Each colonist launches from water beside them, or from the
            // leader's launch point if they are a few steps inland.
            let start = CARDINAL
                .iter()
                .map(|&(dx, dy)| (x + dx, y + dy))
                .filter(|&(nx, ny)| Map::in_bounds(nx, ny) && dist[Map::idx(nx, ny)] < i32::MAX)
                .min_by_key(|&(nx, ny)| dist[Map::idx(nx, ny)]);
            let Some(mut at) = start else { continue };
            let mut route = vec![at];
            let mut i = Map::idx(at.0, at.1);
            while dist[i] > 0 {
                i = next[i];
                at = ((i % WIDTH) as i32, (i / WIDTH) as i32);
                route.push(at);
            }
            // Landfall on the far shore.
            let land = next[i];
            route.push(((land % WIDTH) as i32, (land / WIDTH) as i32));
            route.reverse();
            let id = self.people()[idx].id();
            let vehicle = Vehicle {
                id: self.network().next_vehicle_id,
                kind: TransportKind::Boat,
                owner_lineage: lineage.clone(),
                x,
                y,
                occupants: vec![id.to_string()],
                cargo: 0,
                route,
                ready_tick: self.now() + 24,
                harbour: None,
                bound_for: None,
                ferry: None,
                rail_line: None,
                keeper: None,
            };
            self.network_mut().vehicles.push(vehicle);
            self.network_mut().next_vehicle_id += 1;
            self.people_mut()[idx].discover("raft_building");
            self.people_mut()[idx].end_journey();
            let now = self.now();
            self.people_mut()[idx].think("building a boat to settle new land", now);
            sailed += 1;
        }
        if sailed >= 2 {
            let name = self.name(&lineage).unwrap_or_else(|| lineage.clone());
            self.event(
                self.now(),
                "discovery",
                &name,
                &format!("set sail with {sailed} boats to settle new land"),
            );
        }
    }

    /// At most one resident per tick searches for a crossing (256 tile probes).
    fn boat_action(&mut self, idx: usize) -> Option<(usize, Option<String>, &'static str)> {
        let person = &self.people()[idx];
        let pos = (person.x() as i32, person.y() as i32);
        // A passenger on a ferry rests while the ferry carries them (see `ferry.rs`).
        if self
            .network()
            .vehicles
            .iter()
            .any(|v| v.ferry.is_some() && v.occupants.iter().any(|id| person.id() == *id))
        {
            return Some((22, Some("riding the ferry".into()), "ferry_ride"));
        }
        if let Some(step) = self.own_boat_action(idx) {
            return Some(step);
        }
        let person = &self.people()[idx];
        let existing = self.voyage_of(idx);
        let boat_idx = if let Some(i) = existing {
            i
        } else {
            if self.people().is_empty()
                || !crate::sim::beat::lands_in_turn(self.now(), self.people().len() as u64, idx as u64)
                || person.age() < person.max_age() / 100 * 35
                || person.energy() < 0.65
                || person.hydration() < 0.65
                || person.fear_level() > 0.4
                || self.land().get(pos.0, pos.1) == Tile::Water
            {
                return None;
            }
            let reusable = self.network().vehicles.iter().position(|v| {
                v.kind == TransportKind::Boat
                    && v.ferry.is_none()
                    && v.keeper.is_none()
                    && v.occupants.is_empty()
                    && v.owner_lineage == person.lineage_id()
                    && v.x == pos.0
                    && v.y == pos.1
                    && self.now() >= v.ready_tick
            });
            if reusable.is_none()
                && (person.inv_wood() < 4
                    || self
                        .network()
                        .vehicles
                        .iter()
                        .filter(|v| v.keeper.is_none())
                        .count()
                        >= 128)
            {
                return None;
            }
            let route = crossing(self.land(), pos, 8)?;
            let id = person.id();
            if let Some(i) = reusable {
                let cargo = goods_carried(person);
                self.network_mut().vehicles[i].occupants.push(id.to_string());
                self.network_mut().vehicles[i].route = route;
                self.network_mut().vehicles[i].cargo = cargo;
                i
            } else {
                let lineage = person.lineage_id();
                let left = self.people()[idx].inv_wood() - 4;
                self.people_mut()[idx].set_inv_wood(left);
                self.people_mut()[idx].discover("raft_building");
                self.people_mut()[idx].log_event("built a wooden boat for a coastal crossing".into());
                let cargo = goods_carried(&self.people()[idx]);
                let i = self.network().vehicles.len();
                let vehicle = Vehicle {
                    id: self.network().next_vehicle_id,
                    kind: TransportKind::Boat,
                    owner_lineage: lineage.to_string(),
                    x: pos.0,
                    y: pos.1,
                    occupants: vec![id.to_string()],
                    cargo,
                    route,
                    ready_tick: self.now() + 24,
                    harbour: None,
                    bound_for: None,
                    ferry: None,
                    rail_line: None,
                    keeper: None,
                };
                self.network_mut().vehicles.push(vehicle);
                self.network_mut().next_vehicle_id += 1;
                i
            }
        };
        let now = self.now();
        let boat = &self.network().vehicles[boat_idx];
        if (boat.x, boat.y) != pos {
            // Something moved them off the boat, so they are no longer aboard and may see to themselves.
            let boat = &mut self.network_mut().vehicles[boat_idx];
            boat.occupants.clear();
            boat.route.clear();
            return None;
        }
        // The thirsty drink over the side; the boat waits for them.
        let person = &self.people()[idx];
        if person.hydration() < THIRSTY && self.water_here(idx) {
            return Some((9, None, DRINK_ABOARD));
        }
        if self.now() < boat.ready_tick {
            return Some((22, Some("building a wooden boat".into()), "boat_build"));
        }
        // A storm keeps a boat that is out on the water in harbour until it passes.
        if self.storm() && !boat.route.is_empty() {
            return Some((22, Some("sheltering from the storm".into()), "boat_wait"));
        }
        if let Some(&(x, y)) = boat.route.last() {
            let tile = self.land().get(x, y);
            if (x - pos.0).abs() + (y - pos.1).abs() != 1 || !tile.walkable() || tile == Tile::Fire {
                // Replan to a nearby shore after a terrain edit; never teleport passengers.
                if let Some(route) = crossing(self.land(), pos, 1) {
                    self.network_mut().vehicles[boat_idx].route = route;
                }
                return Some((22, Some("waiting for a clear water passage".into()), "boat_wait"));
            }
            let action = CARDINAL
                .iter()
                .position(|&(dx, dy)| (pos.0 + dx, pos.1 + dy) == (x, y))
                .unwrap();
            let boat = &mut self.network_mut().vehicles[boat_idx];
            if tile != Tile::Water {
                boat.route.clear();
            } else {
                boat.route.pop();
            }
            boat.x = x;
            boat.y = y;
            if boat.route.is_empty() {
                boat.occupants.clear();
                boat.ready_tick = now + 300;
                self.people_mut()[idx].set_home_x(x as f32);
                self.people_mut()[idx].set_home_y(y as f32);
                self.people_mut()[idx].wander(None);
                self.people_mut()[idx].log_event("landed on a new shore by boat".into());
                return Some((action, Some("landing on a new shore".into()), TRAVEL));
            }
            Some((action, Some("sailing to another shore".into()), TRAVEL))
        } else {
            self.network_mut().vehicles[boat_idx].occupants.clear();
            None
        }
    }
}

#[cfg(test)]
#[path = "boats_aboard_tests.rs"]
mod aboard_tests;
#[cfg(test)]
#[path = "boats_deck_tests.rs"]
mod deck_tests;
#[cfg(test)]
#[path = "boats_storm_tests.rs"]
mod storm_tests;
#[cfg(test)]
#[path = "boats_stranded_tests.rs"]
mod stranded_tests;
#[cfg(test)]
#[path = "boats_tests.rs"]
mod tests;
