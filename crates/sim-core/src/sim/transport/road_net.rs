use super::ports::*;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::networks::POWER_SOURCES;
use super::railways::stop_of;
use super::village_roads::{lineages_that_build_roads, plan_way, StepCost, Way};
use crate::hashing::{FxHashMap, FxHashSet};
use crate::world::tiles::Tile;

pub const NET_STEP: u64 = 300;
const VILLAGE_TIER: u8 = 3;
const TOWN_LINK_REACH: i32 = 90;
const PARTNER_REACH: i32 = 70;
const RESOURCE_REACH: i32 = 24;
const RESOURCE_NEAR: i32 = 5;
const FIELD_GAP: i32 = 8;
const MAX_EDGES_PER_OWNER: usize = 16;
const MAX_EDGES: usize = 320;
const PLANS_PER_PASS: usize = 6;
const FAILED_PASSES: u64 = 8;
const MAX_CELLS_PER_PASS: u32 = 12;
const MIN_CELLS_PER_PASS: u32 = 2;
const CELLS_PER_STONE: u16 = 4;
const UNWANTED_TICKS: u64 = 4 * crate::sim::cosmos::DAY_LENGTH;
const UNUSED_TICKS: u64 = 10 * crate::sim::cosmos::DAY_LENGTH;
const LEGACY_PER_PASS: usize = 24;
const WEAR_GONE_PASSES: u8 = 8;
const TRODDEN: f32 = 0.3;
const WALKED: f32 = 0.15;
const TRIP: u32 = 16;
const ROAD_TRAFFIC: u32 = 10 * TRIP;
const PAVED_TRAFFIC: u32 = 40 * TRIP;
pub(crate) const RAIL_TRAFFIC: u32 = 30 * TRIP;
pub(crate) const CARAVAN_TRAFFIC: u32 = 4 * TRIP;
const COST_ROAD: u32 = 1;
const COST_GROUND: u32 = 3;
const COST_ROUGH: u32 = 5;
const COST_FIELD: u32 = 6;
const COST_CROSSING: u32 = 4;
const COST_BRIDGE: u32 = 6;
const SLOPE_COST: f32 = 80.0;
const MAX_SLOPE_COST: u32 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetKind {
    #[default]
    Road,
    Power,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dest {
    #[default]
    Town,
    Partner,
    Quarry,
    Mine,
    Forest,
    Harbour,
    Well,
    Fields,
    Legacy,
}

impl Dest {
    pub fn name(self) -> &'static str {
        match self {
            Dest::Town => "town",
            Dest::Partner => "partner",
            Dest::Quarry => "quarry",
            Dest::Mine => "mine",
            Dest::Forest => "forest",
            Dest::Harbour => "harbour",
            Dest::Well => "well",
            Dest::Fields => "fields",
            Dest::Legacy => "legacy",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Dest::Town => 0,
            Dest::Partner => 1,
            Dest::Fields | Dest::Well => 3,
            _ => 2,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Dest::Town | Dest::Partner | Dest::Legacy => "",
            Dest::Quarry => "the quarry",
            Dest::Mine => "the mine",
            Dest::Forest => "the sawmill",
            Dest::Harbour => "the harbour",
            Dest::Well => "the well",
            Dest::Fields => "the fields",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NetEdge {
    pub id: u32,
    pub kind: NetKind,
    pub owner: String,
    pub dest: Dest,
    pub from_town: u32,
    pub to_town: Option<u32>,
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub path: Vec<[i32; 2]>,
    pub built: u16,
    pub traffic: u32,
    pub last_used: u64,
    pub last_wanted: u64,
    pub grade: u8,
    pub laid_tick: u64,
}

impl NetEdge {
    pub fn complete(&self) -> bool {
        usize::from(self.built) >= self.path.len()
    }

    pub fn built_cells(&self) -> &[[i32; 2]] {
        &self.path[..usize::from(self.built).min(self.path.len())]
    }

    fn joins(&self, a: [i32; 2], b: [i32; 2]) -> bool {
        (self.from == a && self.to == b) || (self.from == b && self.to == a)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoadWear {
    pub at: [i32; 2],
    pub passes: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedPlan {
    pub from: [i32; 2],
    pub to: [i32; 2],
    pub tick: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NetStats {
    pub caravans_on_roads: u64,
    pub caravans_off_roads: u64,
    pub caravan_path: f64,
    pub caravan_straight: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RoadNet {
    pub edges: Vec<NetEdge>,
    pub next_id: u32,
    pub wear: Vec<RoadWear>,
    pub failed: Vec<FailedPlan>,
    pub legacy_done: bool,
    #[serde(skip)]
    pub stats: NetStats,
    #[serde(skip)]
    index: Option<FxHashMap<u32, u32>>,
}

impl PartialEq for RoadNet {
    fn eq(&self, other: &Self) -> bool {
        self.edges == other.edges
            && self.next_id == other.next_id
            && self.wear == other.wear
            && self.failed == other.failed
            && self.legacy_done == other.legacy_done
    }
}

impl RoadNet {
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty() && self.wear.is_empty() && self.failed.is_empty() && !self.legacy_done
    }

    fn planned(&self) -> usize {
        self.edges
            .iter()
            .filter(|e| e.kind == NetKind::Road && e.dest != Dest::Legacy)
            .count()
    }

    fn touched(&mut self) {
        self.index = None;
    }

    fn cell_index(&mut self) -> &FxHashMap<u32, u32> {
        self.index.get_or_insert_with(|| {
            let mut index = FxHashMap::default();
            for edge in self.edges.iter().filter(|e| e.kind == NetKind::Road) {
                for &[x, y] in edge.built_cells() {
                    if Map::in_bounds(x, y) {
                        index.entry(Map::idx(x, y) as u32).or_insert(edge.id);
                    }
                }
            }
            index
        })
    }

    pub fn edge(&self, id: u32) -> Option<&NetEdge> {
        match self.edges.binary_search_by_key(&id, |e| e.id) {
            Ok(i) => Some(&self.edges[i]),
            Err(_) => self.edges.iter().find(|e| e.id == id),
        }
    }

    pub fn shift(&mut self, dx: i32, dy: i32) {
        let move_by = |p: &mut [i32; 2]| {
            p[0] += dx;
            p[1] += dy;
        };
        for edge in &mut self.edges {
            move_by(&mut edge.from);
            move_by(&mut edge.to);
            edge.path.iter_mut().for_each(move_by);
        }
        for wear in &mut self.wear {
            move_by(&mut wear.at);
        }
        for failed in &mut self.failed {
            move_by(&mut failed.from);
            move_by(&mut failed.to);
        }
        self.touched();
    }

    pub fn grades(&self) -> FxHashMap<usize, u8> {
        let mut out: FxHashMap<usize, u8> = FxHashMap::default();
        for edge in self.edges.iter().filter(|e| e.kind == NetKind::Road) {
            for &[x, y] in edge.built_cells() {
                if Map::in_bounds(x, y) {
                    let g = out.entry(Map::idx(x, y)).or_insert(0);
                    *g = (*g).max(edge.grade + 1);
                }
            }
        }
        out
    }
}

pub(crate) fn note_route(sim: &mut impl World, cells: &[(i32, i32)], amount: u32) {
    if sim.network().road_net.edges.is_empty() {
        return;
    }
    let now = sim.now();
    let index = sim.network_mut().road_net.cell_index();
    let used: BTreeSet<u32> = cells
        .iter()
        .filter(|&&(x, y)| Map::in_bounds(x, y))
        .filter_map(|&(x, y)| index.get(&(Map::idx(x, y) as u32)).copied())
        .collect();
    for edge in sim
        .network_mut()
        .road_net
        .edges
        .iter_mut()
        .filter(|e| used.contains(&e.id))
    {
        edge.traffic = edge.traffic.saturating_add(amount * TRIP);
        edge.last_used = now;
    }
}

pub(crate) fn wear_cells(sim: &mut impl World, cells: &[[i32; 2]]) {
    if cells.is_empty() {
        return;
    }
    let mut known: FxHashSet<[i32; 2]> = sim.network().road_net.wear.iter().map(|w| w.at).collect();
    let reserved = reserved_tiles(sim);
    for &[x, y] in cells {
        if Map::in_bounds(x, y)
            && sim.land().road_at(x, y) == ROAD_TRACK
            && !reserved.contains(&(x, y))
            && known.insert([x, y])
        {
            sim.network_mut().road_net.wear.push(RoadWear {
                at: [x, y],
                passes: 0,
            });
        }
    }
}

fn reserved_tiles(sim: &impl World) -> FxHashSet<(i32, i32)> {
    sim.towns().iter().flat_map(|t| t.reserved_tiles()).collect()
}

pub(crate) struct CaravanWay {
    pub legs: Vec<(u32, bool)>,
    pub walk: u64,
    pub length: f64,
    pub grade: u8,
}

fn walk_of(path: &[[i32; 2]]) -> u64 {
    path.windows(2)
        .map(|w| u64::from((w[1][0] - w[0][0]).unsigned_abs() + (w[1][1] - w[0][1]).unsigned_abs()))
        .sum()
}

pub(crate) fn caravan_way(sim: &impl World, from: [i32; 2], to: [i32; 2]) -> Option<CaravanWay> {
    if from == to {
        return None;
    }
    let roads: Vec<&NetEdge> = sim
        .network()
        .road_net
        .edges
        .iter()
        .filter(|e| {
            e.kind == NetKind::Road
                && matches!(e.dest, Dest::Town | Dest::Partner)
                && e.complete()
                && e.path.len() > 1
        })
        .collect();
    if !roads.iter().any(|e| e.from == from || e.to == from)
        || !roads.iter().any(|e| e.from == to || e.to == to)
    {
        return None;
    }
    let walks: Vec<u64> = roads.iter().map(|e| walk_of(&e.path)).collect();
    let mut links: BTreeMap<[i32; 2], Vec<usize>> = BTreeMap::new();
    for (i, e) in roads.iter().enumerate() {
        links.entry(e.from).or_default().push(i);
        links.entry(e.to).or_default().push(i);
    }
    let mut best: BTreeMap<[i32; 2], u64> = BTreeMap::new();
    let mut came: BTreeMap<[i32; 2], (usize, bool, [i32; 2])> = BTreeMap::new();
    let mut heap = std::collections::BinaryHeap::new();
    best.insert(from, 0);
    heap.push(std::cmp::Reverse((0u64, from)));
    while let Some(std::cmp::Reverse((d, at))) = heap.pop() {
        if best.get(&at).is_some_and(|&b| b < d) {
            continue;
        }
        if at == to {
            break;
        }
        for &i in links.get(&at).map(Vec::as_slice).unwrap_or(&[]) {
            let e = roads[i];
            let (next, reverse) = if e.from == at {
                (e.to, false)
            } else if e.to == at {
                (e.from, true)
            } else {
                continue;
            };
            let nd = d + walks[i];
            if best.get(&next).is_none_or(|&b| nd < b) {
                best.insert(next, nd);
                came.insert(next, (i, reverse, at));
                heap.push(std::cmp::Reverse((nd, next)));
            }
        }
    }
    let walk = *best.get(&to)?;
    let mut legs = Vec::new();
    let mut at = to;
    while at != from {
        let &(i, reverse, prev) = came.get(&at)?;
        legs.push((roads[i].id, reverse));
        at = prev;
    }
    legs.reverse();
    let used = |id: u32| roads.iter().find(|e| e.id == id);
    let length = legs
        .iter()
        .filter_map(|&(id, _)| used(id))
        .flat_map(|e| e.path.windows(2))
        .map(|w| f64::from(w[1][0] - w[0][0]).hypot(f64::from(w[1][1] - w[0][1])))
        .sum();
    let grade = legs
        .iter()
        .filter_map(|&(id, _)| used(id))
        .map(|e| e.grade)
        .min()
        .unwrap_or(0);
    Some(CaravanWay {
        legs,
        walk,
        length,
        grade,
    })
}

pub(crate) fn cells_along(sim: &impl World, legs: &[(u32, bool)]) -> Vec<[i32; 2]> {
    let mut out: Vec<[i32; 2]> = Vec::new();
    for &(id, reverse) in legs {
        let Some(edge) = sim.network().road_net.edge(id) else {
            return Vec::new();
        };
        let cells: Box<dyn Iterator<Item = &[i32; 2]>> = if reverse {
            Box::new(edge.path.iter().rev())
        } else {
            Box::new(edge.path.iter())
        };
        for &cell in cells {
            if out.last() != Some(&cell) {
                out.push(cell);
            }
        }
    }
    out
}

pub(crate) fn point_along(sim: &impl World, legs: &[(u32, bool)], progress: f64) -> Option<[i32; 2]> {
    let paths: Vec<(&[[i32; 2]], bool)> = legs
        .iter()
        .map(|&(id, reverse)| {
            sim.network()
                .road_net
                .edge(id)
                .map(|e| (e.path.as_slice(), reverse))
        })
        .collect::<Option<_>>()?;
    let total: usize = paths.iter().map(|(p, _)| p.len()).sum();
    if total == 0 {
        return None;
    }
    let mut at = ((progress.clamp(0.0, 1.0) * (total - 1) as f64).round() as usize).min(total - 1);
    for (path, reverse) in paths {
        if at < path.len() {
            return Some(path[if reverse { path.len() - 1 - at } else { at }]);
        }
        at -= path.len();
    }
    None
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn footprint_cells(sim: &impl World) -> FxHashSet<(i32, i32)> {
    sim.covered()
}

pub(crate) fn road_cost<'a>(
    grid: &'a impl Ground,
    covered: &'a FxHashSet<(i32, i32)>,
    fields: &'a FxHashSet<(i32, i32)>,
) -> impl Fn(i32, i32, i32, i32, bool) -> Option<u32> + 'a {
    move |x, y, px, py, target| {
        let road = grid.road_at(x, y);
        let tile = grid.get(x, y);
        let base = match road {
            ROAD_TRACK | ROAD_BRIDGE => COST_ROAD,
            ROAD_RAIL | ROAD_CANAL if tile.road_ground() => COST_CROSSING,
            _ if !tile.road_ground() => {
                if target {
                    COST_GROUND
                } else {
                    return None;
                }
            }
            _ if fields.contains(&(x, y)) => COST_FIELD,
            _ if matches!(tile, Tile::Snow | Tile::Ash) => COST_ROUGH,
            _ => COST_GROUND,
        };
        if !target && covered.contains(&(x, y)) {
            return None;
        }
        let rise = (grid.elevation()[Map::idx(x, y)] - grid.elevation()[Map::idx(px, py)]).abs();
        let slope = ((rise * SLOPE_COST).round() as u32).min(MAX_SLOPE_COST);
        Some(base + slope)
    }
}

pub(crate) fn plan_road_way(
    grid: &impl Ground,
    from: [i32; 2],
    to: [i32; 2],
    covered: &FxHashSet<(i32, i32)>,
    fields: &FxHashSet<(i32, i32)>,
) -> Option<Vec<[i32; 2]>> {
    let cost = road_cost(grid, covered, fields);
    let step: &StepCost = &cost;
    let way = Way {
        step,
        bridge: Some((COST_BRIDGE, None)),
        weight: 2,
    };
    let mut path = plan_way(grid, from, to, &way)?;
    path.insert(0, from);
    let mut run = 0;
    for &[x, y] in &path {
        if grid.get(x, y) == Tile::Water && grid.road_at(x, y) != ROAD_BRIDGE {
            run += 1;
            if run > super::village_roads::MAX_SPAN {
                return None;
            }
        } else {
            run = 0;
        }
    }
    Some(path)
}

pub(crate) struct Want {
    owner: String,
    dest: Dest,
    from_town: u32,
    to_town: Option<u32>,
    from: [i32; 2],
    to: [i32; 2],
}

fn resource_dest(kind: BuildingKind, shore: bool) -> Option<Dest> {
    match kind {
        BuildingKind::Quarry => Some(Dest::Quarry),
        BuildingKind::Mine => Some(Dest::Mine),
        BuildingKind::SawMill => Some(Dest::Forest),
        BuildingKind::Well => Some(Dest::Well),
        k if shore && k != BuildingKind::Lighthouse && k != BuildingKind::Lighthouse2 => Some(Dest::Harbour),
        _ => None,
    }
}

fn allied(sim: &impl World, a: &str, b: &str) -> bool {
    sim.agreements().any(|t| {
        matches!(
            t.kind,
            TreatyKind::Alliance | TreatyKind::Trade | TreatyKind::Defensive
        ) && ((t.lineage_a == a && t.lineage_b == b) || (t.lineage_a == b && t.lineage_b == a))
    })
}

fn wanted(sim: &impl World, knowing: &BTreeSet<String>) -> Vec<Want> {
    let tiers: BTreeMap<String, u8> = sim.tiers();
    let capitals: BTreeMap<&str, u32> = sim
        .towns()
        .iter()
        .map(|t| t.lineage().as_str())
        .collect::<BTreeSet<&str>>()
        .into_iter()
        .filter_map(|l| sim.capital(l).map(|id| (l, id)))
        .collect();
    let town = |id: u32| sim.towns().iter().find(|t| t.id() == id);
    let mut resources: BTreeMap<&str, Vec<(Dest, [i32; 2])>> = BTreeMap::new();
    for b in sim
        .buildings()
        .iter()
        .filter(|b| b.is_operational() && !b.decorative())
    {
        let (Some(owner), Some(dest)) = (b.owner(), resource_dest(b.kind(), b.needs_shore())) else {
            continue;
        };
        if knowing.contains(owner) {
            resources.entry(owner).or_default().push((dest, stop_of(b)));
        }
    }
    let mut out = Vec::new();
    for owner in knowing {
        if tiers.get(owner).copied().unwrap_or(0) < VILLAGE_TIER {
            continue;
        }
        let Some(&capital) = capitals.get(owner.as_str()) else {
            continue;
        };
        let mut mine: Vec<_> = sim.towns().iter().filter(|t| &t.lineage() == owner).collect();
        mine.sort_by_key(|t| (t.id() != capital, t.id()));
        let mut joined = vec![mine[0]];
        let mut left: Vec<_> = mine[1..].to_vec();
        while !left.is_empty() {
            let best = left
                .iter()
                .enumerate()
                .flat_map(|(i, t)| {
                    joined
                        .iter()
                        .map(move |j| (chebyshev(t.center(), j.center()), t.id(), j.id(), i))
                })
                .min();
            let Some((d, child, parent, i)) = best else { break };
            let t = left.remove(i);
            joined.push(t);
            if d > TOWN_LINK_REACH {
                continue;
            }
            let (Some(p), Some(c)) = (town(parent), town(child)) else {
                continue;
            };
            out.push(Want {
                owner: owner.clone(),
                dest: Dest::Town,
                from_town: p.id(),
                to_town: Some(c.id()),
                from: p.center(),
                to: c.center(),
            });
        }
        for t in &mine {
            let mut best: BTreeMap<Dest, (i32, [i32; 2])> = BTreeMap::new();
            for &(dest, at) in resources.get(owner.as_str()).map(Vec::as_slice).unwrap_or(&[]) {
                let d = chebyshev(t.center(), at);
                if d <= RESOURCE_NEAR || d > RESOURCE_REACH || !Map::in_bounds(at[0], at[1]) {
                    continue;
                }
                let entry = best.entry(dest).or_insert((i32::MAX, at));
                if (d, at) < *entry {
                    *entry = (d, at);
                }
            }
            let mut fields: Vec<(i32, [i32; 2])> = sim
                .fields()
                .filter(|f| f.owner_lineage == owner)
                .map(|f| (chebyshev(t.center(), [f.x, f.y]), [f.x, f.y]))
                .filter(|&(d, _)| d > RESOURCE_NEAR && d <= RESOURCE_REACH)
                .collect();
            fields.sort();
            let mut picked: Vec<[i32; 2]> = Vec::new();
            for (_, at) in fields {
                if picked.len() >= 2 {
                    break;
                }
                if picked.iter().all(|&p| chebyshev(p, at) >= FIELD_GAP) {
                    picked.push(at);
                }
            }
            let resources = best
                .into_iter()
                .map(|(dest, (_, at))| (dest, at))
                .chain(picked.into_iter().map(|at| (Dest::Fields, at)));
            for (dest, at) in resources {
                out.push(Want {
                    owner: owner.clone(),
                    dest,
                    from_town: t.id(),
                    to_town: None,
                    from: t.center(),
                    to: at,
                });
            }
        }
    }
    let mut partners: BTreeSet<(String, String)> = BTreeSet::new();
    let recent = sim.now().saturating_sub(UNUSED_TICKS);
    for route in sim
        .routes()
        .filter(|r| r.deliveries >= 1 && r.last_dispatch_tick >= recent)
    {
        partners.insert((route.lineage_a.to_owned(), route.lineage_b.to_owned()));
    }
    for t in sim.agreements() {
        if allied(sim, &t.lineage_a, &t.lineage_b) {
            let (a, b) = if t.lineage_a <= t.lineage_b {
                (t.lineage_a, t.lineage_b)
            } else {
                (t.lineage_b, t.lineage_a)
            };
            partners.insert((a.to_string(), b.to_string()));
        }
    }
    for (a, b) in partners {
        let owner = if knowing.contains(&a) && tiers.get(&a).copied().unwrap_or(0) >= VILLAGE_TIER {
            a.clone()
        } else if knowing.contains(&b) && tiers.get(&b).copied().unwrap_or(0) >= VILLAGE_TIER {
            b.clone()
        } else {
            continue;
        };
        let partner = if owner == a { &b } else { &a };
        let (Some(&home), Some(_)) = (capitals.get(owner.as_str()), capitals.get(partner.as_str())) else {
            continue;
        };
        let Some(home) = town(home) else { continue };
        let Some(there) = sim
            .towns()
            .iter()
            .filter(|t| &t.lineage() == partner)
            .min_by_key(|t| (chebyshev(t.center(), home.center()), t.id()))
        else {
            continue;
        };
        if chebyshev(home.center(), there.center()) > PARTNER_REACH {
            continue;
        }
        out.push(Want {
            owner,
            dest: Dest::Partner,
            from_town: home.id(),
            to_town: Some(there.id()),
            from: home.center(),
            to: there.center(),
        });
    }
    out
}

fn take_stone(sim: &mut impl World, owner: &str, want: u32) -> u32 {
    let mut got = 0;
    for org in sim
        .people_mut()
        .iter_mut()
        .filter(|o| o.alive() && o.lineage_id() == owner)
    {
        if got == want {
            break;
        }
        let take = (want - got).min(u32::from(org.inv_stone()));
        org.set_inv_stone(org.inv_stone() - take as u8);
        got += take;
    }
    got
}

fn stone_of(sim: &impl World, owner: &str) -> u32 {
    sim.people()
        .iter()
        .filter(|o| o.alive() && o.lineage_id() == owner)
        .map(|o| u32::from(o.inv_stone()))
        .sum()
}

fn name_of(sim: &impl World, lineage: &str) -> String {
    sim.name(lineage).unwrap_or_else(|| lineage.to_string())
}

fn edge_label(sim: &impl World, edge: &NetEdge) -> String {
    match edge
        .to_town
        .and_then(|id| sim.towns().iter().find(|t| t.id() == id))
    {
        Some(t) if t.lineage() != edge.owner => format!("the town of {}", name_of(sim, &t.lineage())),
        Some(_) => "their other town".to_string(),
        None => edge.dest.label().to_string(),
    }
}

pub(crate) trait RoadNetRules: World {
    fn tick_road_net(&mut self) {
        let living: FxHashSet<String> = self
            .people()
            .iter()
            .filter(|o| o.alive())
            .map(|o| o.lineage_id().to_string())
            .collect();
        let knowing: BTreeSet<String> = lineages_that_build_roads(self).into_iter().collect();
        let wants = wanted(self, &knowing);
        self.retire_edges(&living, &wants);
        self.migrate_legacy_roads();
        self.note_walkers();
        self.grade_roads();
        self.plan_new_edges(&wants);
        self.build_edges();
        self.sync_power_edges();
        self.wear_roads();
        self.form_footpaths();
        self.network_mut().road_net.touched();
    }

    fn retire_edges(&mut self, living: &FxHashSet<String>, wants: &[Want]) {
        let now = self.now();
        let towns: FxHashSet<u32> = self.towns().iter().map(|t| t.id()).collect();
        for edge in self.network_mut().road_net.edges.iter_mut() {
            if wants
                .iter()
                .any(|w| w.owner == edge.owner && edge.joins(w.from, w.to))
            {
                edge.last_wanted = now;
            }
        }
        let mut gone: Vec<NetEdge> = Vec::new();
        let mut kept: Vec<NetEdge> = Vec::with_capacity(self.network().road_net.edges.len());
        for edge in std::mem::take(&mut self.network_mut().road_net.edges) {
            let dead_owner = !living.contains(&edge.owner);
            let dead_town =
                !towns.contains(&edge.from_town) || edge.to_town.is_some_and(|t| !towns.contains(&t));
            let unwanted = edge.kind == NetKind::Road
                && edge.dest != Dest::Legacy
                && now.saturating_sub(edge.last_wanted) > UNWANTED_TICKS;
            let unused = edge.kind == NetKind::Road
                && edge.dest == Dest::Legacy
                && now.saturating_sub(edge.last_used.max(edge.laid_tick)) > UNUSED_TICKS;
            if dead_owner || (dead_town && edge.dest != Dest::Legacy) || unwanted || unused {
                gone.push(edge);
            } else {
                kept.push(edge);
            }
        }
        self.network_mut().road_net.edges = kept;
        if gone.is_empty() {
            return;
        }
        self.network_mut().road_net.touched();
        let live: FxHashSet<usize> = self
            .network()
            .road_net
            .edges
            .iter()
            .filter(|e| e.kind == NetKind::Road)
            .flat_map(|e| e.built_cells().iter())
            .filter(|&&[x, y]| Map::in_bounds(x, y))
            .map(|&[x, y]| Map::idx(x, y))
            .collect();
        let mut fresh: Vec<[i32; 2]> = Vec::new();
        for edge in gone.iter().filter(|e| e.kind == NetKind::Road) {
            for &[x, y] in edge.built_cells() {
                if Map::in_bounds(x, y) && !live.contains(&Map::idx(x, y)) {
                    fresh.push([x, y]);
                }
            }
        }
        wear_cells(self, &fresh);
    }

    fn migrate_legacy_roads(&mut self) {
        if self.network().road_net.legacy_done {
            return;
        }
        let batch = self.network().village_roads.len().min(LEGACY_PER_PASS);
        let legacy: Vec<_> = self.network_mut().village_roads.drain(..batch).collect();
        self.network_mut().road_net.legacy_done = self.network().village_roads.is_empty();
        if legacy.is_empty() {
            return;
        }
        let covered = FxHashSet::default();
        let fields = FxHashSet::default();
        let now = self.now();
        for road in legacy {
            let Some(town) = self
                .towns()
                .iter()
                .filter(|t| t.lineage() == road.lineage)
                .min_by_key(|t| (chebyshev(t.center(), road.from), t.id()))
            else {
                continue;
            };
            let (from_town, from) = (town.id(), town.center());
            let Some(path) = plan_road_way(self.land(), road.from, road.to, &covered, &fields) else {
                continue;
            };
            let owned: Vec<[i32; 2]> = path
                .into_iter()
                .filter(|&[x, y]| {
                    Map::in_bounds(x, y) && matches!(self.land().road_at(x, y), ROAD_TRACK | ROAD_BRIDGE)
                })
                .collect();
            if owned.is_empty() {
                continue;
            }
            let id = self.network().road_net.next_id.max(1);
            self.network_mut().road_net.next_id = id + 1;
            self.network_mut().road_net.edges.push(NetEdge {
                id,
                kind: NetKind::Road,
                owner: road.lineage,
                dest: Dest::Legacy,
                from_town,
                to_town: None,
                from,
                to: road.to,
                built: owned.len().min(usize::from(u16::MAX)) as u16,
                path: owned,
                traffic: 0,
                last_used: now,
                last_wanted: now,
                grade: 0,
                laid_tick: now,
            });
        }
        self.network_mut().road_net.touched();
    }

    fn note_walkers(&mut self) {
        let now = self.now();
        let (network, ground) = self.roads_and_ground();
        let grid = ground;
        for edge in network
            .road_net
            .edges
            .iter_mut()
            .filter(|e| e.kind == NetKind::Road)
        {
            let cells = edge.built_cells();
            if cells.is_empty() {
                continue;
            }
            let walked = cells
                .iter()
                .filter(|&&[x, y]| grid.trail_at(x, y) >= WALKED)
                .count();
            if walked * 8 >= cells.len() {
                let trips = (8 * walked as u32 * TRIP / cells.len() as u32).min(4 * TRIP);
                edge.traffic = edge.traffic.saturating_add(trips);
                edge.last_used = now;
            }
        }
    }

    fn grade_roads(&mut self) {
        let mut upgrades: Vec<(usize, u32)> = Vec::new();
        for i in 0..self.network().road_net.edges.len() {
            let edge = &self.network().road_net.edges[i];
            if edge.kind != NetKind::Road || edge.dest == Dest::Legacy {
                continue;
            }

            // Industry maintains its main routes even between caravan trips.
            // They still pay the ordinary stone cost for each surface upgrade.
            let maintained = edge.complete()
                && edge.path.len() >= 5
                && self
                    .recorded_age(edge.owner.as_str())
                    .is_some_and(|era| era >= Era::Industrial);
            let edge = &mut self.network_mut().road_net.edges[i];
            edge.traffic -= edge.traffic.div_ceil(16);
            let floor = match edge.grade {
                2 => PAVED_TRAFFIC / 3,
                1 => ROAD_TRAFFIC / 3,
                _ => 0,
            };
            if !maintained && edge.grade > 0 && edge.traffic < floor {
                edge.grade -= 1;
                continue;
            }
            let next = match edge.grade {
                0 if maintained || edge.traffic >= ROAD_TRAFFIC => Some(1),
                1 if maintained || edge.traffic >= PAVED_TRAFFIC => Some(2),
                _ => None,
            };
            if next.is_some() && edge.complete() {
                let per = if edge.grade == 0 { 8 } else { 4 };
                upgrades.push((i, (edge.path.len() as u32).div_ceil(per)));
            }
        }
        for (i, stone) in upgrades {
            let owner = self.network().road_net.edges[i].owner.clone();
            let era = self.age(&owner);
            let ready = match self.network().road_net.edges[i].grade {
                0 => era >= Era::Bronze,
                _ => era >= Era::Medieval,
            };
            if !ready || stone_of(self, &owner) < stone {
                continue;
            }
            take_stone(self, &owner, stone);
            self.network_mut().road_net.edges[i].grade += 1;
        }
    }

    fn plan_new_edges(&mut self, wants: &[Want]) {
        let now = self.now();
        self.network_mut()
            .road_net
            .failed
            .retain(|f| now.saturating_sub(f.tick) < FAILED_PASSES * NET_STEP);
        if self.network().road_net.planned() >= MAX_EDGES {
            return;
        }
        let owners: Vec<&str> = wants
            .iter()
            .map(|w| w.owner.as_str())
            .collect::<BTreeSet<&str>>()
            .into_iter()
            .collect();
        if owners.is_empty() {
            return;
        }
        let turn = ((now / NET_STEP) as usize) % owners.len();
        let mut picks: Vec<&Want> = Vec::new();
        for owner in owners[turn..].iter().chain(owners[..turn].iter()) {
            if picks.len() >= PLANS_PER_PASS {
                break;
            }
            let held = self
                .network()
                .road_net
                .edges
                .iter()
                .filter(|e| e.kind == NetKind::Road && e.dest != Dest::Legacy && e.owner == *owner)
                .count();
            if held >= MAX_EDGES_PER_OWNER {
                continue;
            }
            let next = wants.iter().filter(|w| w.owner == *owner).filter(|w| {
                !self
                    .network()
                    .road_net
                    .edges
                    .iter()
                    .any(|e| e.kind == NetKind::Road && e.dest != Dest::Legacy && e.joins(w.from, w.to))
                    && !self
                        .network()
                        .road_net
                        .failed
                        .iter()
                        .any(|f| (f.from == w.from && f.to == w.to) || (f.from == w.to && f.to == w.from))
            });
            let next = next.min_by_key(|w| w.dest.rank());
            if let Some(w) = next {
                picks.push(w);
            }
        }
        if picks.is_empty() {
            return;
        }
        let covered = footprint_cells(self);
        let fields: FxHashSet<(i32, i32)> = self.fields().map(|f| (f.x, f.y)).collect();
        for w in picks {
            if self.network().road_net.planned() >= MAX_EDGES {
                break;
            }
            let Some(path) = plan_road_way(self.land(), w.from, w.to, &covered, &fields) else {
                self.network_mut().road_net.failed.push(FailedPlan {
                    from: w.from,
                    to: w.to,
                    tick: now,
                });
                continue;
            };
            let id = self.network().road_net.next_id.max(1);
            self.network_mut().road_net.next_id = id + 1;
            let built = path
                .iter()
                .take_while(|&&[x, y]| {
                    matches!(self.land().road_at(x, y), ROAD_TRACK | ROAD_BRIDGE | ROAD_RAIL)
                })
                .count()
                .min(usize::from(u16::MAX)) as u16;
            self.network_mut().road_net.edges.push(NetEdge {
                id,
                kind: NetKind::Road,
                owner: w.owner.clone(),
                dest: w.dest,
                from_town: w.from_town,
                to_town: w.to_town,
                from: w.from,
                to: w.to,
                path,
                built,
                traffic: 0,
                last_used: now,
                last_wanted: now,
                grade: 0,
                laid_tick: now,
            });
            if matches!(w.dest, Dest::Town | Dest::Partner) {
                let edge = self.network().road_net.edges.last().cloned().unwrap_or_default();
                let line = format!(
                    "The people of {} began a road to {}.",
                    name_of(self, &w.owner),
                    edge_label(self, &edge)
                );
                self.headline((now, line));
            }
        }
    }

    fn build_edges(&mut self) {
        if self.network().road_net.edges.iter().all(|e| e.complete()) {
            return;
        }
        let mut labour: BTreeMap<String, u32> = BTreeMap::new();
        for o in self.people().iter().filter(|o| o.alive()) {
            *labour.entry(o.lineage_id().to_string()).or_insert(0) += 1;
        }
        let mut budget: BTreeMap<String, u32> = labour
            .into_iter()
            .map(|(l, n)| {
                let cells = (n / 3).clamp(MIN_CELLS_PER_PASS, MAX_CELLS_PER_PASS);
                let builder = self.builder(&l);
                let cells = if builder { cells * BUILDER_ROADS } else { cells };
                (l, cells)
            })
            .collect();
        let covered = footprint_cells(self);
        let now = self.now();
        let mut finished: Vec<usize> = Vec::new();
        for i in 0..self.network().road_net.edges.len() {
            if self.network().road_net.edges[i].complete()
                || self.network().road_net.edges[i].kind != NetKind::Road
            {
                continue;
            }
            let owner = self.network().road_net.edges[i].owner.clone();
            let mut left = budget.get(&owner).copied().unwrap_or(0);
            while left > 0 && !self.network().road_net.edges[i].complete() {
                let built = self.network().road_net.edges[i].built;
                let [x, y] = self.network().road_net.edges[i].path[usize::from(built)];
                let laid = write_road_cell(self.land_mut(), x, y, &covered);
                let paid =
                    !laid || !built.is_multiple_of(CELLS_PER_STONE) || take_stone(self, &owner, 1) == 1;
                left = left.saturating_sub(if paid { 1 } else { 2 });
                self.network_mut().road_net.edges[i].built = built + 1;
            }
            budget.insert(owner, left);
            if self.network().road_net.edges[i].complete() {
                self.network_mut().road_net.edges[i].last_used = now;
                finished.push(i);
            }
        }
        for i in finished {
            let edge = self.network().road_net.edges[i].clone();
            if matches!(edge.dest, Dest::Town | Dest::Partner) {
                let line = format!(
                    "The road of {} reached {}.",
                    name_of(self, &edge.owner),
                    edge_label(self, &edge)
                );
                self.headline((now, line));
            }
        }
    }

    fn sync_power_edges(&mut self) {
        let sources: Vec<(String, [i32; 2])> = self
            .buildings()
            .iter()
            .filter(|b| !b.decorative() && b.is_operational() && POWER_SOURCES.contains(&b.kind()))
            .filter_map(|b| b.owner().map(String::from).map(|l| (l, [b.x(), b.y()])))
            .collect();
        let towns: FxHashMap<u32, [i32; 2]> = self.towns().iter().map(|t| (t.id(), t.center())).collect();
        let powered = |owner: &str, town: u32| {
            towns.get(&town).is_some_and(|&c| {
                sources
                    .iter()
                    .any(|(l, at)| l == owner && chebyshev(*at, c) <= RESOURCE_REACH)
            })
        };
        let roads: Vec<NetEdge> = self
            .network()
            .road_net
            .edges
            .iter()
            .filter(|e| e.kind == NetKind::Road && e.dest == Dest::Town && e.complete())
            .filter(|e| powered(&e.owner, e.from_town) || e.to_town.is_some_and(|t| powered(&e.owner, t)))
            .cloned()
            .collect();
        let before = self.network().road_net.edges.len();
        self.network_mut().road_net.edges.retain(|e| {
            e.kind != NetKind::Power || roads.iter().any(|r| r.joins(e.from, e.to) && r.owner == e.owner)
        });
        let mut changed = before != self.network().road_net.edges.len();
        for road in roads {
            let exists =
                self.network().road_net.edges.iter().any(|e| {
                    e.kind == NetKind::Power && e.owner == road.owner && e.joins(road.from, road.to)
                });
            if exists {
                continue;
            }
            let id = self.network().road_net.next_id.max(1);
            self.network_mut().road_net.next_id = id + 1;
            self.network_mut().road_net.edges.push(NetEdge {
                id,
                kind: NetKind::Power,
                traffic: 0,
                grade: 0,
                ..road
            });
            changed = true;
        }
        if changed {
            self.network_mut().road_net.touched();
        }
    }

    /// Only a connected run of repeated footsteps breaks the turf. Pressure
    /// comes from walkers, so a single trail marker cannot create a road.
    fn form_footpaths(&mut self) {
        const BUSY: f32 = 0.65;
        const LIMIT: usize = 24;
        let mut candidates = Vec::new();
        for &cell in self.land().trail_dirty() {
            let i = cell as usize;
            if self.land().road()[i] != ROAD_NONE
                || self.land().path_trail()[i] < BUSY
                || self.land().pressure()[i] < 0.15
            {
                continue;
            }
            let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
            if !matches!(
                self.land().get(x, y),
                Tile::Grass | Tile::Sand | Tile::Snow | Tile::Ash
            ) || self.planted(cell)
            {
                continue;
            }
            let neighbors = [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
            ];
            let connected = neighbors
                .iter()
                .filter(|&&(dx, dy)| self.land().trail_at(x + dx, y + dy) >= TRODDEN)
                .take(2)
                .count()
                == 2;
            if connected {
                candidates.push([x, y]);
            }
        }
        if candidates.is_empty() {
            return;
        }
        let mut busy = footprint_cells(self);
        busy.extend(reserved_tiles(self));
        busy.extend(self.fields().map(|f| (f.x, f.y)));
        candidates.retain(|&[x, y]| !busy.contains(&(x, y)));
        // A reloaded save may visit dirty cells in a different order.
        candidates
            .sort_unstable_by_key(|&[x, y]| (Reverse((self.land().trail_at(x, y) * 100.) as u32), x, y));
        candidates.truncate(LIMIT);
        for &[x, y] in &candidates {
            self.land_mut().road_mut()[Map::idx(x, y)] = ROAD_TRACK;
        }
        wear_cells(self, &candidates);
    }

    fn wear_roads(&mut self) {
        if self.network().road_net.wear.is_empty() {
            return;
        }
        let live: FxHashSet<usize> = self
            .network()
            .road_net
            .edges
            .iter()
            .filter(|e| e.kind == NetKind::Road)
            .flat_map(|e| e.built_cells().iter())
            .filter(|&&[x, y]| Map::in_bounds(x, y))
            .map(|&[x, y]| Map::idx(x, y))
            .collect();
        let reserved = reserved_tiles(self);
        let mut kept = Vec::with_capacity(self.network().road_net.wear.len());
        for mut wear in std::mem::take(&mut self.network_mut().road_net.wear) {
            let [x, y] = wear.at;
            if !Map::in_bounds(x, y) {
                continue;
            }
            let i = Map::idx(x, y);
            if self.land().road()[i] != ROAD_TRACK || live.contains(&i) || reserved.contains(&(x, y)) {
                continue;
            }
            wear.passes = wear.passes.saturating_add(1);
            if wear.passes >= WEAR_GONE_PASSES {
                if self.land().trail_at(x, y) < TRODDEN {
                    self.land_mut().road_mut()[i] = ROAD_NONE;
                    continue;
                }
                wear.passes = WEAR_GONE_PASSES / 2;
            }
            kept.push(wear);
        }
        self.network_mut().road_net.wear = kept;
    }
}

fn write_road_cell(grid: &mut impl Ground, x: i32, y: i32, covered: &FxHashSet<(i32, i32)>) -> bool {
    if !Map::in_bounds(x, y) {
        return false;
    }
    let i = Map::idx(x, y);
    let tile = grid.get(x, y);
    match grid.road()[i] {
        ROAD_NONE if tile == Tile::Water => {
            grid.road_mut()[i] = ROAD_BRIDGE;
            true
        }
        ROAD_NONE if tile.road_ground() && !covered.contains(&(x, y)) => {
            grid.road_mut()[i] = ROAD_TRACK;
            true
        }
        _ => false,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetCounts {
    pub edges: usize,
    pub complete: usize,
    pub paved: usize,
    pub graded: usize,
    pub power: usize,
    pub connecting_cells: usize,
    pub building_cells: usize,
    pub street_cells: usize,
    pub stub_cells: usize,
    pub wearing_cells: usize,
    pub old_road_cells: usize,
    pub rail_cells: usize,
    pub rail_on_roads: usize,
    pub upgraded_rail_cells: usize,
}

pub fn net_counts(sim: &impl World) -> NetCounts {
    let mut c = NetCounts::default();
    let mut complete: FxHashSet<usize> = FxHashSet::default();
    let mut partial: FxHashSet<usize> = FxHashSet::default();
    let mut legacy: FxHashSet<usize> = FxHashSet::default();
    for edge in &sim.network().road_net.edges {
        if edge.kind == NetKind::Power {
            c.power += 1;
            continue;
        }
        c.edges += 1;
        if edge.complete() {
            c.complete += 1;
        }
        match edge.grade {
            2 => c.paved += 1,
            1 => c.graded += 1,
            _ => {}
        }
        let set = if edge.dest == Dest::Legacy {
            &mut legacy
        } else if edge.complete() {
            &mut complete
        } else {
            &mut partial
        };
        for &[x, y] in edge.built_cells() {
            if Map::in_bounds(x, y) {
                set.insert(Map::idx(x, y));
            }
        }
    }
    let wearing: FxHashSet<usize> = sim
        .network()
        .road_net
        .wear
        .iter()
        .filter(|w| Map::in_bounds(w.at[0], w.at[1]))
        .map(|w| Map::idx(w.at[0], w.at[1]))
        .collect();
    let streets: FxHashSet<usize> = sim
        .towns()
        .iter()
        .flat_map(|t| t.reserved_tiles())
        .filter(|&(x, y)| Map::in_bounds(x, y))
        .map(|(x, y)| Map::idx(x, y))
        .collect();
    for (i, &road) in sim.land().road().iter().enumerate() {
        match road {
            ROAD_TRACK | ROAD_BRIDGE => {
                if complete.contains(&i) {
                    c.connecting_cells += 1;
                } else if partial.contains(&i) {
                    c.building_cells += 1;
                } else if legacy.contains(&i) {
                    c.old_road_cells += 1;
                } else if streets.contains(&i) {
                    c.street_cells += 1;
                } else if wearing.contains(&i) {
                    c.wearing_cells += 1;
                } else {
                    c.stub_cells += 1;
                }
            }
            ROAD_RAIL => c.rail_cells += 1,
            _ => {}
        }
    }
    for line in &sim.network().rail_lines {
        let Some(road) = line.road.and_then(|id| sim.network().road_net.edge(id)) else {
            continue;
        };
        let corridor: FxHashSet<[i32; 2]> = road.path.iter().copied().collect();
        let track: Vec<[i32; 2]> = std::iter::once(line.a)
            .chain(line.path.iter().copied())
            .filter(|&[x, y]| Map::in_bounds(x, y) && sim.land().road_at(x, y) == ROAD_RAIL)
            .collect();
        c.upgraded_rail_cells += track.len();
        c.rail_on_roads += track
            .iter()
            .filter(|&&[x, y]| (-1..=1).any(|dy| (-1..=1).any(|dx| corridor.contains(&[x + dx, y + dy]))))
            .count();
    }
    c
}

#[cfg(test)]
#[path = "road_net_tests.rs"]
mod tests;
