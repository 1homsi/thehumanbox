//! Small, bounded coastal voyages. Boat passengers still run normal metabolism.
use crate::organism::organism::Organism;
use crate::organism::thirst::THIRSTY;
use crate::sim::simulation::Simulation;
use crate::sim::transport::transportation::{TransportKind, Vehicle};
use crate::world::{grid::WorldGrid, tiles::Tile};

const CARDINAL: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

/// Where a choice came from when a boat carries its passenger one tile on (see `org_act`).
pub(crate) const TRAVEL: &str = "boat_travel";
/// The same for a passenger drinking over the side.
pub(crate) const DRINK_ABOARD: &str = "boat_drink";

/// Goods a passenger brings aboard: what they carry in hand (wood, stone and food).
/// Shown on the deck; it does not change how the crossing goes.
fn goods_carried(person: &Organism) -> u32 {
    u32::from(person.inv_wood) + u32::from(person.inv_stone) + u32::from(person.inv_food)
}

// Routes cross water to a dry shore; never cut across land or mountains.
fn crossing(grid: &WorldGrid, start: (i32, i32), minimum: i32) -> Option<Vec<(i32, i32)>> {
    for (dx, dy) in CARDINAL {
        let mut route = Vec::new();
        for distance in 1..=64 {
            let p = (start.0 + dx * distance, start.1 + dy * distance);
            if !WorldGrid::in_bounds(p.0, p.1) {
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

impl Simulation {
    /// The voyage boat this person is aboard, if any. Ferries and boats of their own are not voyages.
    pub(crate) fn voyage_of(&self, idx: usize) -> Option<usize> {
        let person = &self.organisms[idx];
        self.transport.vehicles.iter().position(|v| {
            v.kind == TransportKind::Boat
                && v.ferry.is_none()
                && v.occupants.first().is_some_and(|id| person.id == *id)
        })
    }

    /// Saves from before boats carried their passengers can hold people who count as aboard a boat that is
    /// somewhere else. They are let go as the world loads.
    pub(crate) fn release_the_parted(&mut self) {
        let at: crate::hashing::FxHashMap<&str, (i32, i32)> = self
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| (o.id.as_str(), (o.x as i32, o.y as i32)))
            .collect();
        for v in &mut self.transport.vehicles {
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
    pub(crate) fn tick_stranded_boats(&mut self) {
        let now = self.tick_count;
        if !crate::sim::beat::falls(now, STRAND_CHECK_TICKS) {
            return;
        }
        let mut claims: Vec<(usize, String)> = Vec::new();
        let mut scrap: Vec<usize> = Vec::new();
        for (i, v) in self.transport.vehicles.iter().enumerate() {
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
                .organisms
                .iter()
                .filter(|o| o.alive && (o.x as i32 - v.x).abs().max((o.y as i32 - v.y).abs()) <= CLAIM_RANGE)
                .min_by_key(|o| (o.x as i32 - v.x).abs().max((o.y as i32 - v.y).abs()));
            match nearest {
                Some(o) if o.lineage_id != v.owner_lineage => claims.push((i, o.lineage_id.to_string())),
                Some(_) => {}
                None if now >= v.ready_tick + SCRAP_AFTER => scrap.push(i),
                None => {}
            }
        }
        for (i, lineage) in claims {
            let v = &mut self.transport.vehicles[i];
            v.owner_lineage = lineage;
            v.ready_tick = now;
        }
        for i in scrap.into_iter().rev() {
            self.transport.vehicles.remove(i);
        }
    }

    /// Coastal tribes send small flotillas to land nobody lives on (an
    /// island across the sea, or one the player raised). Each colonist
    /// sails their own boat along a water route that may bend around
    /// headlands; `boat_action` then carries them across tick by tick.
    pub(crate) fn tick_colonization(&mut self) {
        if !crate::sim::simulation::on_beat(
            self.tick_count,
            crate::sim::beat::sparse(COLONY_CHECK_TICKS).0,
            crate::sim::simulation::COLONY_PHASE,
        ) {
            return;
        }
        let boats = self
            .transport
            .vehicles
            .iter()
            .filter(|v| v.kind == TransportKind::Boat && v.keeper.is_none())
            .count();
        if boats >= 96 {
            return;
        }
        use crate::world::grid::{HEIGHT, WIDTH};
        let size = WIDTH * HEIGHT;
        // Landmasses, by walkable tiles, and who lives on each.
        let (comp, comp_size) = self.grid.land_components();
        let mut residents = vec![0usize; comp_size.len()];
        for o in self.organisms.iter().filter(|o| o.alive) {
            let i = WorldGrid::idx(o.x as i32, o.y as i32);
            if comp[i] != u32::MAX {
                residents[comp[i] as usize] += 1;
            }
        }
        // Landmasses a boat is already heading for count as claimed.
        for v in self
            .transport
            .vehicles
            .iter()
            .filter(|v| v.kind == TransportKind::Boat && !v.occupants.is_empty())
        {
            if let Some(&(lx, ly)) = v.route.first() {
                let i = WorldGrid::idx(lx, ly);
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
            if self.grid.get(x, y) != Tile::Water {
                continue;
            }
            for (dx, dy) in CARDINAL {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) {
                    continue;
                }
                let ni = WorldGrid::idx(nx, ny);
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
                if !WorldGrid::in_bounds(nx, ny) {
                    continue;
                }
                let ni = WorldGrid::idx(nx, ny);
                if dist[ni] == i32::MAX && self.grid.get(nx, ny) == Tile::Water {
                    dist[ni] = dist[i] + 1;
                    next[ni] = i;
                    queue.push_back(ni);
                }
            }
        }
        // The best-placed tribe that can build boats sends a party.
        let seafaring = |o: &crate::organism::organism::Organism| {
            ["fishing", "raft_building", "navigation", "sailing"]
                .iter()
                .any(|d| o.knowledge.discoveries().contains(*d))
        };
        let mut launch: Option<(String, usize, i32)> = None;
        for (idx, o) in self.organisms.iter().enumerate() {
            if !o.alive || o.age < 700 || o.energy < 0.5 || o.hydration < 0.5 || !seafaring(o) {
                continue;
            }
            let (x, y) = (o.x as i32, o.y as i32);
            for (dx, dy) in CARDINAL {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) {
                    continue;
                }
                let d = dist[WorldGrid::idx(nx, ny)];
                if d < i32::MAX && launch.as_ref().is_none_or(|l| d < l.2) {
                    launch = Some((o.lineage_id.to_string(), idx, d));
                }
            }
        }
        let Some((lineage, leader, _)) = launch else {
            return;
        };
        let tribe_size = self
            .organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id == lineage)
            .count();
        if tribe_size < 8 {
            return;
        }
        // The leader and up to five coastal kin nearby, men and women both
        // so the colony can grow.
        let (lx, ly) = (self.organisms[leader].x, self.organisms[leader].y);
        let mut party: Vec<usize> = vec![leader];
        for (idx, o) in self.organisms.iter().enumerate() {
            if party.len() >= 6 {
                break;
            }
            if idx == leader
                || !o.alive
                || o.age < 700
                || o.lineage_id != lineage
                || (o.x - lx).abs() + (o.y - ly).abs() > 10.0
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
            let (x, y) = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
            // Each colonist launches from water beside them, or from the
            // leader's launch point if they are a few steps inland.
            let start = CARDINAL
                .iter()
                .map(|&(dx, dy)| (x + dx, y + dy))
                .filter(|&(nx, ny)| WorldGrid::in_bounds(nx, ny) && dist[WorldGrid::idx(nx, ny)] < i32::MAX)
                .min_by_key(|&(nx, ny)| dist[WorldGrid::idx(nx, ny)]);
            let Some(mut at) = start else { continue };
            let mut route = vec![at];
            let mut i = WorldGrid::idx(at.0, at.1);
            while dist[i] > 0 {
                i = next[i];
                at = ((i % WIDTH) as i32, (i / WIDTH) as i32);
                route.push(at);
            }
            // Landfall on the far shore.
            let land = next[i];
            route.push(((land % WIDTH) as i32, (land / WIDTH) as i32));
            route.reverse();
            let id = self.organisms[idx].id;
            self.transport.vehicles.push(Vehicle {
                id: self.transport.next_vehicle_id,
                kind: TransportKind::Boat,
                owner_lineage: lineage.clone(),
                x,
                y,
                occupants: vec![id.to_string()],
                cargo: 0,
                route,
                ready_tick: self.tick_count + 24,
                harbour: None,
                bound_for: None,
                ferry: None,
                rail_line: None,
                keeper: None,
            });
            self.transport.next_vehicle_id += 1;
            self.organisms[idx].discover("raft_building");
            self.organisms[idx].journey = None;
            self.organisms[idx].think("building a boat to settle new land", self.tick_count);
            sailed += 1;
        }
        if sailed >= 2 {
            let name = self
                .tribes
                .lineage_names
                .get(&lineage)
                .cloned()
                .unwrap_or_else(|| lineage.clone());
            crate::sim::nature::world_events::push_event(
                &mut self.events,
                self.tick_count,
                "discovery",
                &name,
                &format!("set sail with {sailed} boats to settle new land"),
            );
        }
    }

    /// At most one resident per tick searches for a crossing (256 tile probes).
    pub(crate) fn boat_action(&mut self, idx: usize) -> Option<(usize, Option<String>, &'static str)> {
        let person = &self.organisms[idx];
        let pos = (person.x as i32, person.y as i32);
        // A passenger on a ferry rests while the ferry carries them (see `ferry.rs`).
        if self
            .transport
            .vehicles
            .iter()
            .any(|v| v.ferry.is_some() && v.occupants.iter().any(|id| person.id == *id))
        {
            return Some((22, Some("riding the ferry".into()), "ferry_ride"));
        }
        if let Some(step) = self.own_boat_action(idx) {
            return Some(step);
        }
        let person = &self.organisms[idx];
        let existing = self.voyage_of(idx);
        let boat_idx = if let Some(i) = existing {
            i
        } else {
            if self.organisms.is_empty()
                || !crate::sim::beat::lands_in_turn(self.tick_count, self.organisms.len() as u64, idx as u64)
                || person.age < person.max_age / 100 * 35
                || person.energy < 0.65
                || person.hydration < 0.65
                || person.fear_level > 0.4
                || self.grid.get(pos.0, pos.1) == Tile::Water
            {
                return None;
            }
            let reusable = self.transport.vehicles.iter().position(|v| {
                v.kind == TransportKind::Boat
                    && v.ferry.is_none()
                    && v.keeper.is_none()
                    && v.occupants.is_empty()
                    && v.owner_lineage == person.lineage_id
                    && v.x == pos.0
                    && v.y == pos.1
                    && self.tick_count >= v.ready_tick
            });
            if reusable.is_none()
                && (person.inv_wood < 4
                    || self
                        .transport
                        .vehicles
                        .iter()
                        .filter(|v| v.keeper.is_none())
                        .count()
                        >= 128)
            {
                return None;
            }
            let route = crossing(&self.grid, pos, 8)?;
            let id = person.id;
            if let Some(i) = reusable {
                self.transport.vehicles[i].occupants.push(id.to_string());
                self.transport.vehicles[i].route = route;
                self.transport.vehicles[i].cargo = goods_carried(person);
                i
            } else {
                let lineage = person.lineage_id;
                self.organisms[idx].inv_wood -= 4;
                self.organisms[idx].discover("raft_building");
                self.organisms[idx].log_event("built a wooden boat for a coastal crossing".into());
                let cargo = goods_carried(&self.organisms[idx]);
                let i = self.transport.vehicles.len();
                self.transport.vehicles.push(Vehicle {
                    id: self.transport.next_vehicle_id,
                    kind: TransportKind::Boat,
                    owner_lineage: lineage.to_string(),
                    x: pos.0,
                    y: pos.1,
                    occupants: vec![id.to_string()],
                    cargo,
                    route,
                    ready_tick: self.tick_count + 24,
                    harbour: None,
                    bound_for: None,
                    ferry: None,
                    rail_line: None,
                    keeper: None,
                });
                self.transport.next_vehicle_id += 1;
                i
            }
        };
        let boat = &mut self.transport.vehicles[boat_idx];
        if (boat.x, boat.y) != pos {
            // Something moved them off the boat, so they are no longer aboard and may see to themselves.
            boat.occupants.clear();
            boat.route.clear();
            return None;
        }
        // The thirsty drink over the side; the boat waits for them.
        let person = &self.organisms[idx];
        if person.hydration < THIRSTY && person.drinks_here(&self.grid).is_some() {
            return Some((9, None, DRINK_ABOARD));
        }
        if self.tick_count < boat.ready_tick {
            return Some((22, Some("building a wooden boat".into()), "boat_build"));
        }
        // A storm keeps a boat that is out on the water in harbour until it passes.
        if self.nature.weather().kind == 2 && !boat.route.is_empty() {
            return Some((22, Some("sheltering from the storm".into()), "boat_wait"));
        }
        if let Some(&(x, y)) = boat.route.last() {
            let tile = self.grid.get(x, y);
            if (x - pos.0).abs() + (y - pos.1).abs() != 1 || !tile.walkable() || tile == Tile::Fire {
                // Replan to a nearby shore after a terrain edit; never teleport passengers.
                if let Some(route) = crossing(&self.grid, pos, 1) {
                    boat.route = route;
                }
                return Some((22, Some("waiting for a clear water passage".into()), "boat_wait"));
            }
            let action = CARDINAL
                .iter()
                .position(|&(dx, dy)| (pos.0 + dx, pos.1 + dy) == (x, y))
                .unwrap();
            if tile != Tile::Water {
                boat.route.clear();
            } else {
                boat.route.pop();
            }
            boat.x = x;
            boat.y = y;
            if boat.route.is_empty() {
                boat.occupants.clear();
                boat.ready_tick = self.tick_count + 300;
                self.organisms[idx].home_x = x as f32;
                self.organisms[idx].home_y = y as f32;
                self.organisms[idx].wander_target = None;
                self.organisms[idx].log_event("landed on a new shore by boat".into());
                return Some((action, Some("landing on a new shore".into()), TRAVEL));
            }
            Some((action, Some("sailing to another shore".into()), TRAVEL))
        } else {
            boat.occupants.clear();
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coastal_tribe_sails_to_settle_an_empty_island() {
        let mut sim = Simulation::new(42);
        sim.wildlife.clear_animals();
        // A mainland strip, a strait, and an empty island to the south-east
        // that no straight crossing reaches.
        use crate::world::grid::{HEIGHT, WIDTH};
        for y in 0..HEIGHT as i32 {
            for x in 0..WIDTH as i32 {
                sim.grid.set(x, y, Tile::Water);
                sim.grid.depth[WorldGrid::idx(x, y)] = 0.3;
            }
        }
        for y in 70..=90 {
            for x in 70..=110 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for y in 110..=125 {
            for x in 160..=180 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.organisms.truncate(10);
        let lineage = sim.organisms[0].lineage_id;
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.lineage_id = lineage;
            o.x = 105.0 + (i % 5) as f32;
            o.y = 90.0;
            o.age = 2_000;
            o.energy = 1.0;
            o.hydration = 1.0;
            o.health = 1.0;
            o.knowledge.discoveries_mut().insert("fishing".into());
        }
        sim.tick_count = COLONY_CHECK_TICKS + crate::sim::simulation::COLONY_PHASE;
        sim.tick_colonization();
        let boats = sim
            .transport
            .vehicles
            .iter()
            .filter(|v| v.kind == TransportKind::Boat)
            .count();
        assert!(boats >= 2, "a flotilla should launch, got {boats} boats");
        for _ in 0..600 {
            sim.tick();
        }
        let settlers = sim
            .organisms
            .iter()
            .filter(|o| o.alive && (160.0..=180.0).contains(&o.x) && (110.0..=125.0).contains(&o.y))
            .count();
        assert!(
            settlers >= 2,
            "colonists should land on the island, {settlers} did"
        );
    }
    #[test]
    fn crossing_requires_water_and_reachable_dry_shore() {
        let mut sim = Simulation::new(42);
        for y in 90..=110 {
            for x in 90..=120 {
                sim.grid.set(x, y, Tile::Rock);
            }
        }
        sim.grid.set(100, 100, Tile::Grass);
        for x in 101..108 {
            sim.grid.set(x, 100, Tile::Water);
        }
        sim.grid.set(108, 100, Tile::Grass);
        let route = crossing(&sim.grid, (100, 100), 8).unwrap();
        assert_eq!(route.last(), Some(&(101, 100)));
        assert_eq!(route.first(), Some(&(108, 100)));
        sim.grid.set(104, 100, Tile::Rock);
        assert!(crossing(&sim.grid, (100, 100), 8).is_none());
    }
    #[test]
    fn resident_builds_crosses_and_lands_without_swimming_damage() {
        let mut sim = Simulation::new(42);
        sim.organisms.truncate(1);
        sim.wildlife.clear_animals();
        for y in 90..=110 {
            for x in 90..=120 {
                sim.grid.set(x, y, Tile::Rock);
            }
        }
        sim.grid.set(100, 100, Tile::Grass);
        for x in 101..108 {
            sim.grid.set(x, 100, Tile::Water);
        }
        sim.grid.set(108, 100, Tile::Grass);
        let person = &mut sim.organisms[0];
        person.x = 100.;
        person.y = 100.;
        person.age = person.max_age / 2;
        person.inv_wood = 4;
        person.energy = 1.;
        person.hydration = 1.;
        person.health = 1.;
        sim.tick();
        assert_eq!(sim.transport.vehicles.len(), 1);
        assert_eq!(sim.organisms[0].inv_wood, 0);
        assert_eq!(sim.organisms[0].x, 100.);
        for _ in 0..26 {
            sim.tick();
        }
        let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
        let mut sim = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
        for _ in 0..5 {
            sim.tick();
        }
        assert_eq!(sim.organisms[0].x, 108.);
        assert_eq!(sim.organisms[0].water_ticks, 0);
        assert!(sim.organisms[0].health > 0.9);
        assert!(sim.transport.vehicles[0].occupants.is_empty());
        assert_eq!(sim.transport.vehicles[0].x, 108);
        let frame = sim.state_json();
        assert_eq!(frame["vehicles"][0]["kind"], "boat");
    }
}

#[cfg(test)]
mod storm_tests {
    use super::*;

    #[test]
    fn a_boat_on_the_water_sits_out_a_storm_then_sails_on() {
        let mut sim = Simulation::new(0x5708);
        let person = sim.organisms[0].id;
        let lineage = sim.organisms[0].lineage_id;
        sim.organisms[0].x = 45.0;
        sim.organisms[0].y = 45.0;
        sim.transport.vehicles.clear();
        sim.transport.vehicles.push(Vehicle {
            id: 1,
            kind: TransportKind::Boat,
            owner_lineage: lineage.to_string(),
            x: 45,
            y: 45,
            occupants: vec![person.to_string()],
            cargo: 0,
            route: vec![(46, 45)],
            ready_tick: 0,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        });
        sim.tick_count = 500;
        sim.nature.weather_mut().kind = 2;
        let (_, thought, origin) = sim.boat_action(0).expect("the passenger is aboard");
        assert_eq!(origin, "boat_wait");
        assert_eq!(thought.as_deref(), Some("sheltering from the storm"));
        assert_eq!(
            (sim.transport.vehicles[0].x, sim.transport.vehicles[0].y),
            (45, 45),
            "the boat holds still"
        );

        sim.nature.weather_mut().kind = 0;
        let (_, thought, _) = sim.boat_action(0).expect("the passenger is aboard");
        assert_ne!(thought.as_deref(), Some("sheltering from the storm"));
    }
}

#[cfg(test)]
mod deck_tests {
    use super::*;

    #[test]
    fn a_boat_takes_on_its_passengers_goods_and_the_frame_names_its_owners_era() {
        let mut sim = Simulation::new(42);
        sim.organisms.truncate(1);
        sim.wildlife.clear_animals();
        for y in 95..=105 {
            for x in 95..=120 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for x in 101..=110 {
            sim.grid.set(x, 100, Tile::Water);
        }
        let lineage = sim.organisms[0].lineage_id;
        let person = &mut sim.organisms[0];
        person.x = 100.;
        person.y = 100.;
        person.age = person.max_age / 2;
        person.energy = 1.;
        person.hydration = 1.;
        person.health = 1.;
        person.inv_wood = 2;
        person.inv_food = 1;
        sim.transport.vehicles.push(Vehicle {
            id: 7,
            kind: TransportKind::Boat,
            owner_lineage: lineage.to_string(),
            x: 100,
            y: 100,
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: 0,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        });
        let (_, _, origin) = sim.boat_action(0).expect("a resident takes the moored boat");
        assert_eq!(origin, "boat_travel");
        assert_eq!(sim.transport.vehicles[0].cargo, 3, "wood and food come aboard");
        let frame = sim.state_json();
        assert_eq!(frame["vehicles"][0]["era"], "pre-stone");
        assert_eq!(frame["vehicles"][0]["cargo"], 3);
    }
}

#[cfg(test)]
mod stranded_tests {
    use super::*;

    fn stranded(owner: &str, at: (i32, i32)) -> Vehicle {
        Vehicle {
            id: 77,
            kind: TransportKind::Boat,
            owner_lineage: owner.to_string(),
            x: at.0,
            y: at.1,
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: 0,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        }
    }

    #[test]
    fn a_stranded_boat_is_claimed_by_the_tribe_living_nearest_to_it() {
        let mut sim = Simulation::new(42);
        for o in sim.organisms.iter_mut() {
            o.alive = false;
        }
        sim.organisms[0].alive = true;
        sim.organisms[0].x = 200.0;
        sim.organisms[0].y = 150.0;
        sim.organisms[0].lineage_id = "locals".to_string().into();
        sim.transport.vehicles = vec![stranded("sailors", (202, 150))];
        sim.tick_count = 300;
        sim.tick_stranded_boats();
        assert_eq!(sim.transport.vehicles.len(), 1);
        assert_eq!(sim.transport.vehicles[0].owner_lineage, "locals");
    }

    #[test]
    fn a_stranded_boat_nobody_lives_near_is_broken_up_after_a_while() {
        let mut sim = Simulation::new(42);
        for o in sim.organisms.iter_mut() {
            o.alive = false;
        }
        sim.transport.vehicles = vec![stranded("sailors", (5, 5))];
        sim.tick_count = 300;
        sim.tick_stranded_boats();
        assert_eq!(
            sim.transport.vehicles.len(),
            1,
            "a boat is kept for a while after landing"
        );
        sim.tick_count = 1500;
        sim.tick_stranded_boats();
        assert!(sim.transport.vehicles.is_empty());
    }
}

#[cfg(test)]
mod aboard_tests {
    use super::*;

    /// Someone in a boat at (100, 100) on a strait eleven tiles wide, bound for the far bank.
    fn aboard(hut: bool) -> Simulation {
        let mut sim = Simulation::new(42);
        sim.organisms.truncate(1);
        sim.wildlife.clear_animals();
        for y in 90..=110 {
            for x in 90..=125 {
                sim.grid.set(x, y, Tile::Rock);
            }
        }
        for x in 101..112 {
            sim.grid.set(x, 100, Tile::Water);
        }
        sim.grid.set(112, 100, Tile::Grass);
        // A shore the village has built up, so there is no open ground beside the boat.
        for (x, y) in [(100, 100), (99, 100), (100, 99), (100, 101)] {
            sim.grid.set(x, y, if hut { Tile::Hut } else { Tile::Grass });
        }
        sim.tick_count = 50;
        let o = &mut sim.organisms[0];
        (o.x, o.y) = (100.0, 100.0);
        (o.age, o.max_age) = (6_000, 20_000);
        (o.energy, o.hydration, o.health) = (1.0, 1.0, 1.0);
        let (id, lineage) = (o.id.to_string(), o.lineage_id.to_string());
        let route = crossing(&sim.grid, (100, 100), 8).unwrap();
        sim.transport.vehicles = vec![Vehicle {
            id: 1,
            kind: TransportKind::Boat,
            owner_lineage: lineage,
            x: 100,
            y: 100,
            occupants: vec![id],
            cargo: 0,
            route,
            ready_tick: 0,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: None,
        }];
        sim
    }

    #[test]
    fn a_boat_carries_its_passenger_away_from_a_built_up_shore() {
        let mut sim = aboard(true);
        for step in 1..=5 {
            sim.tick();
            let (o, v) = (&sim.organisms[0], &sim.transport.vehicles[0]);
            assert_eq!((v.x, v.y), (100 + step, 100), "the boat sails on");
            assert_eq!((o.x as i32, o.y as i32), (v.x, v.y), "with its passenger in it");
        }
    }

    #[test]
    fn a_racing_world_sails_a_boat_across_and_its_passenger_eats_on_landing() {
        let mut sim = aboard(false);
        sim.pace.stride = 256;
        for x in 113..=118 {
            sim.grid.set(x, 100, Tile::Food);
        }
        // Hungry and with an errand elsewhere: neither takes them off a boat that can sail.
        let o = &mut sim.organisms[0];
        (o.energy, o.inv_food, o.wander_target) = (0.3, 0, Some((92, 100)));
        sim.tick();
        let v = &sim.transport.vehicles[0];
        assert_eq!((v.x, v.y), (112, 100), "the boat reached the far bank");
        assert!(v.occupants.is_empty(), "and landed its passenger");
        let o = &sim.organisms[0];
        assert_eq!((o.home_x as i32, o.home_y as i32), (112, 100));
        assert!(o.alive && (o.energy > 0.3 || o.inv_food > 0), "who found a meal");
    }

    #[test]
    fn a_passenger_waits_out_a_storm_in_a_racing_world_unless_they_go_hungry() {
        for (energy, stays) in [(1.0, true), (0.3, false)] {
            let mut sim = aboard(false);
            for x in 92..=98 {
                sim.grid.set(x, 100, Tile::Food);
            }
            sim.nature.weather_mut().kind = 2;
            sim.tick_count = 300;
            let o = &mut sim.organisms[0];
            (o.energy, o.inv_food, o.wander_target) = (energy, 0, Some((92, 100)));
            (o.inv_water, o.intent) = (4, None);
            // They have somewhere to be, and on foot they would set off for it.
            o.journey = Some(crate::organism::organism::Journey {
                wedding: None,
                target: (92, 100),
                description: "walking".to_string(),
                expires_at: 2_000,
            });
            let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
            sim.carry_walks(20, &spatial);
            assert_eq!(sim.organisms[0].x == 100.0, stays, "energy {energy}");
        }
    }

    #[test]
    fn loading_a_save_frees_someone_counted_aboard_a_boat_that_is_elsewhere() {
        for (at, still_aboard) in [(98.0, false), (100.0, true)] {
            let mut sim = aboard(false);
            sim.organisms[0].x = at;
            let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
            let sim = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
            assert_eq!(!sim.transport.vehicles[0].occupants.is_empty(), still_aboard);
            assert_eq!(!sim.transport.vehicles[0].route.is_empty(), still_aboard);
        }
    }

    #[test]
    fn a_thirsty_passenger_drinks_over_the_side() {
        let mut sim = aboard(false);
        sim.nature.weather_mut().kind = 2;
        sim.organisms[0].hydration = 0.3;
        assert_eq!(sim.boat_action(0).map(|c| (c.0, c.2)), Some((9, "boat_drink")));
        assert_eq!(sim.transport.vehicles[0].occupants.len(), 1, "still aboard");
        sim.organisms[0].hydration = 0.9;
        assert_eq!(sim.boat_action(0).map(|c| c.2), Some("boat_wait"));
    }

    #[test]
    fn someone_parted_from_their_boat_is_no_longer_aboard() {
        let mut sim = aboard(false);
        sim.organisms[0].x = 98.0;
        assert!(sim.boat_action(0).is_none(), "free to see to themselves");
        assert!(sim.transport.vehicles[0].occupants.is_empty() && sim.transport.vehicles[0].route.is_empty());
    }
}
