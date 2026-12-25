//! At each station the train unloads, then loads. Grain goes from the stores that hold more to the stores
//! that hold less. People who are waiting on the platform ride to the other end: each station calls on the
//! townsfolk who live near it (of its own town) to come and wait for the next train.

use super::ports::*;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::harbours::WAREHOUSE_CAP;
use super::transportation::{TransportKind, Vehicle};
use super::village_roads::plan_road_avoiding;
use crate::hashing::FxHashSet;

/// Ticks between passes that look for a new line.
pub(crate) const RAIL_STEP: u64 = 400;
/// Ticks between train moves: one tile per `TRAIN_STEP_TICKS` ticks.
pub(crate) const TRAIN_STEP_TICKS: u64 = 2;
/// The era a tribe must have reached to lay track.
const RAIL_ERA: Era = Era::Industrial;
/// Shortest and longest distance between two ends of a line (Chebyshev, in tiles).
const MIN_RAIL: i32 = 10;
const MAX_RAIL: i32 = 80;
/// Longest track a line may be, in tiles.
const MAX_PATH: usize = 110;
/// The share of a line's tiles that must be a busy way (a road, or a path people have trodden) for the line
/// to be laid, and the trodden strength a bare path needs to count (walkers leave 0.06 a step).
const BUSY_SHARE: f32 = 0.4;
pub(crate) const BUSY_TRAIL: f32 = 0.3;
const MAX_LINES_PER_TRIBE: usize = 3;
const MAX_LINES: usize = 16;
/// Path searches one pass may run.
const PLANS_PER_PASS: usize = 12;
/// How far from a town's centre its station is raised, in tiles.
const STATION_RING: i32 = 6;
const STOP_REACH: i32 = 6;
const STOP_DWELL_TICKS: u64 = 16;
const CORRIDOR: i32 = 1;
/// Ticks a train waits at a station after it arrives.
const DWELL_TICKS: u64 = 40;
/// Ticks a train waits when one of its stations is no longer operational.
const STALLED_TICKS: u64 = 300;
const TRAIN_CAP_PEOPLE: usize = 6;
/// Grain a train carries in one trip, in measures.
const TRAIN_CAP_GOODS: u32 = 24;
/// Stores must differ by this much before a train takes grain across.
const GOODS_MARGIN: u32 = 10;
/// How far a station calls its townsfolk from, and how many it calls at each departure.
const CALL_REACH: i32 = 8;
const CALL_MAX: usize = 2;
/// How near a person must stand to board, in tiles.
const BOARD_REACH: i32 = 2;
/// How far a town's stores reach from its station, in tiles.
const TOWN_REACH: i32 = 12;
/// The journey a person takes to the platform to ride the next train.
pub(crate) const WAIT_FOR_TRAIN: &str = "waiting for the train to ride";

/// A line of track between two towns. `lineage` is the tribe that laid it and runs its train; `towns` names
/// the tribe whose town stands at each end (`a` and `b`). `path` runs from `a` (not included) to `b`
/// (included), in order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RailLine {
    pub id: u32,
    pub lineage: String,
    #[serde(default)]
    pub towns: [String; 2],
    pub a: [i32; 2],
    pub b: [i32; 2],
    pub path: Vec<[i32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stops: Vec<[i32; 2]>,
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn near(p: (f32, f32), at: [i32; 2], reach: i32) -> bool {
    (p.0 as i32 - at[0]).abs().max((p.1 as i32 - at[1]).abs()) <= reach
}

/// The stop of a station: the middle of the cells below its footprint.
pub(crate) fn stop_of(b: &impl Site) -> [i32; 2] {
    let (fw, fh) = b.size();
    [b.x() + i32::from(fw) / 2, b.y() + i32::from(fh)]
}

/// The stop of a station whose anchor (its top-left cell) is `anchor`.
fn stop_of_anchor(anchor: (i32, i32)) -> [i32; 2] {
    let (fw, fh) = Map::station_size();
    [anchor.0 + i32::from(fw) / 2, anchor.1 + i32::from(fh)]
}

pub(crate) fn station_at(sim: &impl World, lineage: &str, stop: [i32; 2]) -> bool {
    sim.buildings().iter().any(|b| {
        b.kind() == BuildingKind::TrainStation
            && b.is_operational()
            && b.owner() == Some(lineage)
            && stop_of(b) == stop
    })
}

/// Indices of the grain stores (granaries and warehouses) a tribe holds within reach of `at`.
fn stores_near(sim: &impl World, lineage: &str, at: [i32; 2]) -> Vec<usize> {
    sim.buildings()
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            matches!(b.kind(), BuildingKind::Granary | BuildingKind::Warehouse)
                && b.is_operational()
                && b.owner() == Some(lineage)
                && (b.x() - at[0]).abs().max((b.y() - at[1]).abs()) <= TOWN_REACH
        })
        .map(|(i, _)| i)
        .collect()
}

fn grain_near(sim: &impl World, lineage: &str, at: [i32; 2]) -> u32 {
    stores_near(sim, lineage, at)
        .iter()
        .map(|&i| sim.buildings()[i].stock())
        .sum()
}

/// Puts grain into the stores near `at`, the first with room first. Returns what did not fit.
fn put_near(sim: &mut impl World, lineage: &str, at: [i32; 2], mut grain: u32) -> u32 {
    for i in stores_near(sim, lineage, at) {
        if grain == 0 {
            break;
        }
        let b = sim.site_mut(i);
        let cap = if b.kind() == BuildingKind::Warehouse {
            WAREHOUSE_CAP
        } else {
            Map::GRANARY_CAP
        };
        let put = cap.saturating_sub(b.stock()).min(grain);
        b.store(b.stock() + put);
        grain -= put;
    }
    grain
}

/// Takes up to `want` grain out of the stores near `at`. Returns what it took.
fn take_near(sim: &mut impl World, lineage: &str, at: [i32; 2], want: u32) -> u32 {
    let mut got = 0;
    for i in stores_near(sim, lineage, at) {
        if got == want {
            break;
        }
        let b = sim.site_mut(i);
        let take = b.stock().min(want - got);
        b.store(b.stock() - take);
        got += take;
    }
    got
}

/// Calls up to `CALL_MAX` townsfolk of `town` who live and stand near `at` to the platform, to wait for the
/// next train. The train dwells long enough for them to walk there. Someone who has just stepped off here
/// lives at the other end, so is not called back.
fn call_townsfolk(sim: &mut impl World, town: &str, at: [i32; 2]) {
    let now = sim.now();
    let mut called = 0;
    for o in sim.people_mut().iter_mut() {
        if called >= CALL_MAX {
            break;
        }
        let here_now = near((o.x(), o.y()), at, CALL_REACH);
        let lives_here = near((o.home_x(), o.home_y()), at, CALL_REACH);
        if o.alive() && o.lineage_id() == town && o.journey().is_none() && here_now && lives_here {
            o.begin_journey((at[0], at[1]), WAIT_FOR_TRAIN, now);
            called += 1;
        }
    }
}

/// The track a train runs along from one end of `line` to the other, last cell first, so the train pops the
/// next cell off the end. `at_a` says the train starts at `a`.
fn route_from(line: &RailLine, at_a: bool) -> Vec<(i32, i32)> {
    let cells: Vec<[i32; 2]> = if at_a {
        line.path.iter().rev().copied().collect()
    } else {
        std::iter::once(line.a)
            .chain(line.path[..line.path.len().saturating_sub(1)].iter().copied())
            .collect()
    };
    cells.into_iter().map(|[x, y]| (x, y)).collect()
}

pub(crate) trait RailwaysRules: World + super::networks::NetworksRules {
    /// Lays track on busy trade routes when the era allows it, and runs the trains every `TRAIN_STEP_TICKS`.
    fn tick_rails(&mut self) {
        let now = self.now();
        if now > 0 && crate::sim::beat::falls(now, RAIL_STEP) {
            self.plan_rail_lines();
        }
        if now > 0 && crate::sim::beat::falls(now, crate::sim::cosmos::DAY_LENGTH) {
            self.tend_rail();
        }
        if !self.network().vehicles.is_empty() {
            for _ in 0..crate::sim::beat::beats(now, TRAIN_STEP_TICKS, 0) {
                self.run_trains();
            }
        }
    }

    fn plan_rail_lines(&mut self) {
        if self.network().rail_lines.len() >= MAX_LINES {
            return;
        }
        type Candidate = (
            std::cmp::Reverse<u32>,
            u32,
            String,
            (String, [i32; 2]),
            (String, [i32; 2]),
            Vec<[i32; 2]>,
        );
        let town = |id: u32| self.towns().iter().find(|t| t.id() == id);
        let mut candidates: Vec<Candidate> = Vec::new();
        for edge in &self.network().road_net.edges {
            use super::road_net::{Dest, NetKind, RAIL_TRAFFIC};
            if edge.kind != NetKind::Road
                || !matches!(edge.dest, Dest::Town | Dest::Partner)
                || !edge.complete()
                || edge.grade < 1
                || edge.traffic < RAIL_TRAFFIC
            {
                continue;
            }
            let (Some(ta), Some(tb)) = (town(edge.from_town), edge.to_town.and_then(town)) else {
                continue;
            };
            let a = (ta.lineage().to_string(), ta.center());
            let b = (tb.lineage().to_string(), tb.center());
            let (owner, a, b) = if self.age(&a.0) >= RAIL_ERA {
                (a.0.clone(), a, b)
            } else if self.age(&b.0) >= RAIL_ERA {
                (b.0.clone(), b, a)
            } else {
                continue;
            };
            candidates.push((
                std::cmp::Reverse(edge.traffic),
                edge.id,
                owner.to_string(),
                a,
                b,
                edge.path.clone(),
            ));
        }
        candidates.sort();
        let mut plans = 0;
        for (_, road, owner, a, b, corridor) in candidates {
            if self.network().rail_lines.len() >= MAX_LINES || plans >= PLANS_PER_PASS {
                break;
            }
            let served = self.network().rail_lines.iter().any(|l| {
                l.road == Some(road)
                    || (l.lineage == owner
                        && chebyshev(l.a, a.1) <= STATION_RING + 3
                        && chebyshev(l.b, b.1) <= STATION_RING + 3)
            });
            if served || (a.0 != b.0 && self.rail_connects(&owner, &b.0)) {
                continue;
            }
            plans += 1;
            self.plan_rail_between(&owner, (&a.0, a.1), (&b.0, b.1), Some((road, &corridor)));
        }
    }

    /// Lays one line from the town of `a` (lineage, centre) to the town of `b`, run by `owner`, if the way is
    /// busy. Returns whether it did.
    fn plan_rail_between(
        &mut self,
        owner: &str,
        a: (&str, [i32; 2]),
        b: (&str, [i32; 2]),
        road: Option<(u32, &[[i32; 2]])>,
    ) -> bool {
        let built = self
            .network()
            .rail_lines
            .iter()
            .filter(|l| l.lineage == owner)
            .count();
        if built >= MAX_LINES_PER_TRIBE || self.network().rail_lines.len() >= MAX_LINES {
            return false;
        }
        let d = chebyshev(a.1, b.1);
        if !(MIN_RAIL..=MAX_RAIL).contains(&d) {
            return false;
        }
        let occupied = self.occupied();
        let mut extra: Vec<(i32, i32)> = Vec::new();
        let Some((sa, new_a)) = self.station_for(owner, a.1, &occupied, &mut extra) else {
            return false;
        };
        let Some((sb, new_b)) = self.station_for(owner, b.1, &occupied, &mut extra) else {
            return false;
        };
        let (sa_stop, sb_stop) = (stop_of_anchor(sa), stop_of_anchor(sb));
        if sa_stop == sb_stop {
            return false;
        }
        let blocked = |x: i32, y: i32| occupied.contains(x, y) || extra.contains(&(x, y));
        let corridor: FxHashSet<[i32; 2]> = road
            .map(|(_, cells)| {
                cells
                    .iter()
                    .flat_map(|&[x, y]| {
                        (-CORRIDOR..=CORRIDOR)
                            .flat_map(move |dy| (-CORRIDOR..=CORRIDOR).map(move |dx| [x + dx, y + dy]))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let busy_way = |x: i32, y: i32| {
            if road.is_some() {
                corridor.contains(&[x, y])
            } else {
                self.is_busy_way(x, y)
            }
        };
        let Some(path) = plan_road_avoiding(self.land(), sa_stop, sb_stop, &blocked, &busy_way, None) else {
            return false;
        };
        if path.len() > MAX_PATH {
            return false;
        }
        let busy = path.iter().filter(|p| busy_way(p[0], p[1])).count();
        if (busy as f32) < BUSY_SHARE * path.len() as f32 {
            return false;
        }
        let now = self.now();
        if new_a {
            self.raise_station(owner, sa);
        }
        if new_b {
            self.raise_station(owner, sb);
        }
        for &[x, y] in std::iter::once(&sa_stop).chain(path.iter()) {
            if self.land().get(x, y).road_ground() {
                self.land_mut().road_mut()[Map::idx(x, y)] = ROAD_RAIL;
            }
        }
        let stops = if road.is_some() {
            self.raise_stops(owner, [a.0, b.0], [a.1, b.1], &path)
        } else {
            Vec::new()
        };
        let id = self.network().rail_lines.iter().map(|l| l.id).max().unwrap_or(0) + 1;
        self.network_mut().rail_lines.push(RailLine {
            id,
            lineage: owner.to_string(),
            towns: [a.0.to_string(), b.0.to_string()],
            a: sa_stop,
            b: sb_stop,
            path,
            road: road.map(|(id, _)| id),
            stops,
        });
        let train = self.network().next_vehicle_id;
        self.network_mut().next_vehicle_id += 1;
        let vehicle = Vehicle {
            id: train,
            kind: TransportKind::Train,
            owner_lineage: owner.to_string(),
            x: sa_stop[0],
            y: sa_stop[1],
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: now + DWELL_TICKS,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: Some(id),
            keeper: None,
        };
        self.network_mut().vehicles.push(vehicle);
        // The first train waits at its own platform while the townsfolk there walk to it.
        call_townsfolk(self, a.0, sa_stop);
        let name = self.name(owner).unwrap_or_else(|| owner.to_string());
        self.event(
            now,
            "build",
            &name,
            "laid a railway along its busiest road, and a train runs along it",
        );
        true
    }

    fn raise_stops(
        &mut self,
        owner: &str,
        lineages: [&str; 2],
        ends: [[i32; 2]; 2],
        path: &[[i32; 2]],
    ) -> Vec<[i32; 2]> {
        let on_line: FxHashSet<[i32; 2]> = path.iter().copied().collect();
        let towns: Vec<[i32; 2]> = self
            .towns()
            .iter()
            .filter(|t| lineages.contains(&t.lineage().as_str()))
            .map(|t| t.center())
            .filter(|&c| ends.iter().all(|&e| chebyshev(e, c) > STATION_RING * 2))
            .collect();
        let (fw, fh) = Map::station_size();
        let mut stops = Vec::new();
        for centre in towns {
            let mut near: Vec<(i32, [i32; 2])> = path
                .iter()
                .map(|&p| (chebyshev(p, centre), p))
                .filter(|&(d, _)| d <= STOP_REACH)
                .collect();
            near.sort();
            let occupied = self.occupied();
            let site = near.into_iter().find_map(|(_, [px, py])| {
                let anchor = (px - i32::from(fw) / 2, py - i32::from(fh));
                let clear = (0..i32::from(fh)).all(|oy| {
                    (0..i32::from(fw)).all(|ox| !on_line.contains(&[anchor.0 + ox, anchor.1 + oy]))
                });
                (clear && self.fits(anchor.0, anchor.1, BuildingKind::TrainStation, &occupied))
                    .then_some((anchor, [px, py]))
            });
            if let Some((anchor, stop)) = site {
                self.raise_station(owner, anchor);
                stops.push(stop);
            }
        }
        stops
    }

    /// The track cell a train heads for next: the end of its route while it runs, otherwise the first cell
    /// of its line from where it stands. `None` for a vehicle that is not on a line.
    fn train_next_cell(&self, v: &Vehicle) -> Option<(i32, i32)> {
        if let Some(&cell) = v.route.last() {
            return Some(cell);
        }
        let line = self
            .network()
            .rail_lines
            .iter()
            .find(|l| Some(l.id) == v.rail_line)?;
        if [v.x, v.y] == line.a {
            line.path.first().map(|&[x, y]| (x, y))
        } else {
            let n = line.path.len();
            if n >= 2 {
                let [x, y] = line.path[n - 2];
                Some((x, y))
            } else {
                Some((line.a[0], line.a[1]))
            }
        }
    }

    /// A cell people use: a road or track they built, or a path they have trodden.
    fn is_busy_way(&self, x: i32, y: i32) -> bool {
        self.land().road_at(x, y) != ROAD_NONE || self.land().trail_at(x, y) >= BUSY_TRAIL
    }

    /// Whether `owner` already runs a line to the town of `partner`.
    fn rail_connects(&self, owner: &str, partner: &str) -> bool {
        self.network()
            .rail_lines
            .iter()
            .any(|l| l.lineage == owner && l.towns.iter().any(|t| t == partner))
    }

    /// The anchor of the station a town's trains use, and whether it is new: an operational station of the
    /// owner within reach of the centre, or else the first open site near the centre. `extra` collects the
    /// cells a new station covers so the next search keeps off them.
    fn stop_is_clear(&self, stop: [i32; 2], occupied: &Self::Space, extra: &[(i32, i32)]) -> bool {
        let (x, y) = (stop[0], stop[1]);
        Map::in_bounds(x, y)
            && self.land().get(x, y).road_ground()
            && !occupied.contains(x, y)
            && !extra.contains(&(x, y))
    }

    fn station_for(
        &self,
        owner: &str,
        centre: [i32; 2],
        occupied: &Self::Space,
        extra: &mut Vec<(i32, i32)>,
    ) -> Option<((i32, i32), bool)> {
        if let Some(b) = self.buildings().iter().find(|b| {
            b.kind() == BuildingKind::TrainStation
                && b.is_operational()
                && b.owner() == Some(owner)
                && chebyshev(stop_of(*b), centre) <= STATION_RING
                && self.stop_is_clear(stop_of(*b), occupied, extra)
        }) {
            return Some(((b.x(), b.y()), false));
        }
        let (fw, fh) = Map::station_size();
        for r in 0..=STATION_RING {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (x, y) = (centre[0] + dx, centre[1] + dy);
                    let overlaps = (0..i32::from(fh))
                        .any(|oy| (0..i32::from(fw)).any(|ox| extra.contains(&(x + ox, y + oy))));
                    if overlaps
                        || !self.fits(x, y, BuildingKind::TrainStation, occupied)
                        || !self.stop_is_clear(stop_of_anchor((x, y)), occupied, extra)
                    {
                        continue;
                    }
                    for oy in 0..i32::from(fh) {
                        for ox in 0..i32::from(fw) {
                            extra.push((x + ox, y + oy));
                        }
                    }
                    return Some(((x, y), true));
                }
            }
        }
        None
    }

    /// Raises a station at `anchor` for the tribe, complete at once like the harbour works.
    fn raise_station(&mut self, owner: &str, anchor: (i32, i32)) {
        let id = self.next_site();
        self.build(
            id,
            BuildingKind::TrainStation,
            anchor,
            owner.to_string(),
            self.now(),
            1.0,
        );
    }

    /// Moves every train one step, boards and lands passengers, and carries the riders along.
    fn run_trains(&mut self) {
        let now = self.now();
        // Where each rider is, and whether it steps off here.
        let mut riders: BTreeMap<String, ((i32, i32), bool)> = BTreeMap::new();
        for vi in 0..self.network().vehicles.len() {
            let v = &self.network().vehicles[vi];
            if v.kind != TransportKind::Train || now < v.ready_tick {
                continue;
            }
            let Some(line_id) = v.rail_line else { continue };
            let Some(line) = self
                .network()
                .rail_lines
                .iter()
                .find(|l| l.id == line_id)
                .cloned()
            else {
                continue;
            };
            if v.route.is_empty() {
                // At a station: leave for the other end.
                let at_a = [v.x, v.y] == line.a;
                self.depart(vi, &line, at_a);
                continue;
            }
            let (nx, ny) = self.network_mut().vehicles[vi]
                .route
                .pop()
                .unwrap_or((self.network().vehicles[vi].x, self.network().vehicles[vi].y));
            self.network_mut().vehicles[vi].x = nx;
            self.network_mut().vehicles[vi].y = ny;
            if self.network().vehicles[vi].route.is_empty() {
                // Arrived: everyone aboard steps off here, and the grain is put away in this town's stores.
                let town = if (nx, ny) == (line.b[0], line.b[1]) {
                    &line.towns[1]
                } else {
                    &line.towns[0]
                };
                for id in std::mem::take(&mut self.network_mut().vehicles[vi].occupants) {
                    riders.insert(id, ((nx, ny), true));
                }
                let cargo = std::mem::take(&mut self.network_mut().vehicles[vi].cargo);
                let left = put_near(self, town, [nx, ny], cargo);
                let _ = self.deposit(town, left);
                call_townsfolk(self, town, [nx, ny]);
                self.network_mut().vehicles[vi].ready_tick = now + DWELL_TICKS;
            } else {
                for id in &self.network().vehicles[vi].occupants {
                    riders.insert(id.clone(), ((nx, ny), false));
                }
                if line.stops.contains(&[nx, ny]) {
                    self.network_mut().vehicles[vi].ready_tick = now + STOP_DWELL_TICKS;
                }
            }
        }
        if riders.is_empty() {
            return;
        }
        for o in self.people_mut().iter_mut().filter(|o| o.alive()) {
            if let Some(&((x, y), alight)) = riders.get(o.id().as_str()) {
                o.set_x(x as f32);
                o.set_y(y as f32);
                if alight {
                    o.end_journey();
                    o.wander(None);
                }
            }
        }
    }

    /// At one end of `line`: calls the townsfolk of that end's town to the platform, takes grain across if
    /// the far town's stores are emptier, boards the people waiting here, and sets off.
    fn depart(&mut self, vi: usize, line: &RailLine, at_a: bool) {
        let now = self.now();
        let (here, there) = if at_a { (line.a, line.b) } else { (line.b, line.a) };
        let (town, far_town) = if at_a {
            (line.towns[0].clone(), line.towns[1].clone())
        } else {
            (line.towns[1].clone(), line.towns[0].clone())
        };
        let owner = self.network().vehicles[vi].owner_lineage.clone();
        if !station_at(self, &owner, here) || !station_at(self, &owner, there) {
            self.network_mut().vehicles[vi].ready_tick = now + STALLED_TICKS;
            return;
        }
        // Passengers waiting on the platform board, first come first served.
        let mut boarding: Vec<usize> = Vec::new();
        for (oi, o) in self.people().iter().enumerate() {
            if boarding.len() >= TRAIN_CAP_PEOPLE {
                break;
            }
            // Only people waiting at this platform: someone called to the other end does not ride from here.
            let waiting = o
                .journey()
                .is_some_and(|j| j.description == WAIT_FOR_TRAIN && j.target == (here[0], here[1]));
            if o.alive() && waiting && near((o.x(), o.y()), here, BOARD_REACH) {
                boarding.push(oi);
            }
        }
        for oi in boarding {
            let o = &mut self.people_mut()[oi];
            o.end_journey();
            o.wander(None);
            o.set_x(here[0] as f32);
            o.set_y(here[1] as f32);
            let id = o.id();
            self.network_mut().vehicles[vi].occupants.push(id.to_string());
        }
        // Grain goes across when the far town's stores are emptier by more than the margin.
        let origin = grain_near(self, &town, here);
        let far = grain_near(self, &far_town, there);
        let cargo = if origin > far + GOODS_MARGIN {
            take_near(self, &town, here, ((origin - far) / 2).min(TRAIN_CAP_GOODS))
        } else {
            0
        };
        self.network_mut().vehicles[vi].cargo = cargo;
        self.network_mut().vehicles[vi].route = route_from(line, at_a);
    }
}

#[cfg(test)]
#[path = "railways_tests.rs"]
mod tests;
