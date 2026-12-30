//! Town layout. A settlement of tier 2 or more (a hamlet and up, see
//! `settlements::TIER_NAMES`) keeps a central plaza of paved tiles, four
//! streets that run out from it along the axes, civic buildings in the corners
//! between the streets, and homes built along the streets.
//!
//! The plaza and streets are road tiles (`grid.road`), so they are paved and
//! walked like any road and persist with the world. The plaza and streets
//! themselves are reserved for automatic placement: no home or civic building
//! is started on them, so a town keeps its open square and its lanes.

use super::ports::*;

use serde::{Deserialize, Serialize};

use super::buildings::BuildingKind;
use super::construction::*;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::world::tiles::Tile;

/// The lowest settlement tier that lays out a town (tier 2, a hamlet).
pub(crate) const TOWN_TIER: u8 = 2;
/// The plaza is a square of `2 * PLAZA_RADIUS + 1` tiles on a side, centred on its centre tile.
const PLAZA_RADIUS: i32 = 1;
/// Distance from the plaza centre to the first tile of a street.
const STREET_START: i32 = PLAZA_RADIUS + 1;
/// Most tiles one street runs for, counted from the plaza outwards.
const STREET_LENGTH: i32 = 9;
/// Distance from the plaza centre to the nearest edge of a civic corner building.
const CORNER_DISTANCE: i32 = STREET_START + 1;
/// The homes a town builds along its streets.
const HOME_KINDS: [BuildingKind; 6] = [
    BuildingKind::Hut,
    BuildingKind::House,
    BuildingKind::Longhouse,
    BuildingKind::Manor,
    BuildingKind::TownHouse,
    BuildingKind::Apartment,
];
/// The civic buildings a town builds in the corners round its plaza.
const CIVIC_KINDS: [BuildingKind; 7] = [
    BuildingKind::Market,
    BuildingKind::Temple,
    BuildingKind::Tavern,
    BuildingKind::CityHall,
    BuildingKind::GuildHall,
    BuildingKind::Courthouse,
    BuildingKind::Cathedral,
];
/// Unit steps from the plaza centre along the four streets: east, south, west, north.
const ARMS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn town_limit(residents: usize) -> usize {
    (5 + residents / 60).min(16)
}
const FIRST_TOWN_PEOPLE: usize = 1;
const NEW_TOWN_PEOPLE: usize = 6;
const TOWN_SPACING: i32 = 28;
const CLUSTER_CELL: i32 = 12;
const PLAN_PEOPLE: usize = 6;
const ABANDON_REACH: i32 = 30;
pub(crate) const PARENT_REACH: i32 = 30;
const HOME_REACH: i32 = 16;
const HOME_WEIGHT: usize = 3;
const CROSS_STREETS: [(usize, i32); 5] = [(12, 5), (24, 9), (48, 13), (96, 17), (192, 21)];
const CROSS_LENGTH: i32 = 8;

type HomesByLineage = std::collections::BTreeMap<crate::intern::Sym, Vec<[i32; 2]>>;

fn planned_by_default() -> bool {
    true
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Town {
    #[serde(default)]
    pub id: u32,
    pub lineage: crate::intern::Sym,
    pub center: [i32; 2],
    #[serde(default)]
    pub streets: Vec<[i32; 2]>,
    #[serde(default)]
    pub founded_tick: u64,
    #[serde(default = "planned_by_default")]
    pub planned: bool,
    #[serde(default)]
    pub growth: u8,
    #[serde(default)]
    pub role: super::town_roles::TownRole,
    #[serde(default, skip_serializing_if = "is_zero_tick")]
    pub role_tick: u64,
    #[serde(default, skip_serializing_if = "is_zero_mask")]
    pub short: u8,
    #[serde(default, skip_serializing_if = "is_zero_mask")]
    pub spare: u8,
}

fn is_zero_tick(v: &u64) -> bool {
    *v == 0
}

fn is_zero_mask(v: &u8) -> bool {
    *v == 0
}

impl Town {
    fn on_plaza(&self, x: i32, y: i32) -> bool {
        (x - self.center[0]).abs() <= PLAZA_RADIUS && (y - self.center[1]).abs() <= PLAZA_RADIUS
    }

    pub(crate) fn reserves(&self, x: i32, y: i32) -> bool {
        self.on_plaza(x, y) || self.streets.contains(&[x, y])
    }

    pub(crate) fn each_reserved_tile(&self, mut visit: impl FnMut(i32, i32)) {
        let [cx, cy] = self.center;
        for dy in -PLAZA_RADIUS..=PLAZA_RADIUS {
            for dx in -PLAZA_RADIUS..=PLAZA_RADIUS {
                visit(cx + dx, cy + dy);
            }
        }
        for &[x, y] in &self.streets {
            visit(x, y);
        }
    }

    pub(crate) fn reserved_tiles(&self) -> Vec<(i32, i32)> {
        let [cx, cy] = self.center;
        let mut tiles: Vec<(i32, i32)> = (-PLAZA_RADIUS..=PLAZA_RADIUS)
            .flat_map(|dy| (-PLAZA_RADIUS..=PLAZA_RADIUS).map(move |dx| (cx + dx, cy + dy)))
            .collect();
        tiles.extend(self.streets.iter().map(|&[x, y]| (x, y)));
        tiles
    }

    pub(crate) fn distance(&self, x: i32, y: i32) -> i32 {
        (x - self.center[0]).abs().max((y - self.center[1]).abs())
    }
}

pub(crate) fn town_reserved(world: &impl World, x: i32, y: i32) -> bool {
    world.settlements().towns.iter().any(|town| town.reserves(x, y))
}

fn reserved_by_other(world: &impl World, x: i32, y: i32, id: u32) -> bool {
    world
        .settlements()
        .towns
        .iter()
        .any(|town| town.id != id && town.reserves(x, y))
}

fn built_tiles(world: &impl World) -> HashSet<(i32, i32)> {
    super::props::footprint_set(world.settlements().buildings.iter().filter(|b| !b.decorative))
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn homes_by_lineage(world: &impl World) -> HomesByLineage {
    let mut out = HomesByLineage::new();
    for o in world.people().iter().filter(|o| o.alive()) {
        out.entry(o.lineage_id())
            .or_default()
            .push([o.home_x() as i32, o.home_y() as i32]);
    }
    out
}

fn settled_points(world: &impl World, homes: &HomesByLineage) -> HomesByLineage {
    let mut out = homes.clone();
    for b in world
        .settlements()
        .buildings
        .iter()
        .filter(|b| !b.decorative && !b.is_ruined() && super::vacancy::is_home(b.kind))
    {
        if let Some(points) = b.owner_lineage.as_ref().and_then(|l| out.get_mut(l.as_str())) {
            points.extend(std::iter::repeat_n([b.x, b.y], HOME_WEIGHT));
        }
    }
    out
}

fn clusters(homes: &[[i32; 2]]) -> Vec<(usize, [i32; 2])> {
    let mut cells: std::collections::BTreeMap<(i32, i32), (usize, i64, i64)> =
        std::collections::BTreeMap::new();
    for &[x, y] in homes {
        let cell = cells
            .entry((x.div_euclid(CLUSTER_CELL), y.div_euclid(CLUSTER_CELL)))
            .or_insert((0, 0, 0));
        cell.0 += 1;
        cell.1 += i64::from(x);
        cell.2 += i64::from(y);
    }
    let mut seen: HashSet<(i32, i32)> = HashSet::default();
    let mut out = Vec::new();
    for &start in cells.keys() {
        if !seen.insert(start) {
            continue;
        }
        let (mut n, mut sx, mut sy) = (0usize, 0i64, 0i64);
        let mut stack = vec![start];
        while let Some((cx, cy)) = stack.pop() {
            let (c, x, y) = cells[&(cx, cy)];
            n += c;
            sx += x;
            sy += y;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let next = (cx + dx, cy + dy);
                    if cells.contains_key(&next) && seen.insert(next) {
                        stack.push(next);
                    }
                }
            }
        }
        out.push((n, [(sx / n as i64) as i32, (sy / n as i64) as i32]));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    out
}

fn residents(world: &impl World, homes: &HomesByLineage) -> HashMap<u32, usize> {
    let mut out: HashMap<u32, usize> = HashMap::default();
    let mut by_lineage: HashMap<crate::intern::Sym, Vec<&Town>> = HashMap::default();
    for t in &world.settlements().towns {
        by_lineage.entry(t.lineage).or_default().push(t);
    }
    for (lineage, list) in homes {
        let Some(towns) = by_lineage.get(lineage) else {
            continue;
        };
        if towns.is_empty() {
            continue;
        }
        for &home in list {
            if let Some(t) = towns
                .iter()
                .filter(|t| chebyshev(t.center, home) <= ABANDON_REACH)
                .min_by_key(|t| (chebyshev(t.center, home), t.id))
            {
                *out.entry(t.id).or_insert(0) += 1;
            }
        }
    }
    out
}

fn residents_of(world: &impl World, lineage: &str) -> HashMap<u32, usize> {
    let mut out: HashMap<u32, usize> = HashMap::default();
    let Some(lineage) = crate::intern::Sym::existing(lineage) else {
        return out;
    };
    let towns: Vec<&Town> = world
        .settlements()
        .towns
        .iter()
        .filter(|t| t.lineage == lineage)
        .collect();
    for (_, o) in world.living().filter(|(_, o)| o.lineage_id() == lineage) {
        let home = [o.home_x() as i32, o.home_y() as i32];
        if let Some(t) = towns
            .iter()
            .filter(|t| chebyshev(t.center, home) <= ABANDON_REACH)
            .min_by_key(|t| (chebyshev(t.center, home), t.id))
        {
            *out.entry(t.id).or_insert(0) += 1;
        }
    }
    out
}

pub(crate) fn town_residents(world: &impl World) -> HashMap<u32, usize> {
    residents(world, &homes_by_lineage(world))
}

/// Whether a place is out on open water. A well or a pond in the square is not.
pub(crate) fn adrift(tile: impl Fn(i32, i32) -> Tile, [x, y]: [i32; 2]) -> bool {
    (-2..=2).all(|dx| (-2..=2).all(|dy| matches!(tile(x + dx, y + dy), Tile::Water | Tile::Ice | Tile::Void)))
}

/// Forgets towns that older worlds founded out at sea. Nothing ever stood there, so they leave no ruin.
/// Says whether any were forgotten.
fn forget_sea_towns(world: &mut impl World) -> bool {
    let mut towns = std::mem::take(&mut world.settlements_mut().towns);
    let before = towns.len();
    towns.retain(|t| !adrift(|x, y| world.tile(x, y), t.center));
    let forgot = towns.len() < before;
    world.settlements_mut().towns = towns;
    forgot
}

pub(crate) fn tick_towns(world: &mut impl World) {
    let homes = homes_by_lineage(world);
    let people = residents(world, &homes);
    let standing: HashSet<u32> = world
        .settlements()
        .buildings
        .iter()
        .filter(|b| !b.decorative && !b.is_ruined())
        .filter_map(|b| b.town)
        .collect();
    let (kept, dropped): (Vec<Town>, Vec<Town>) = std::mem::take(&mut world.settlements_mut().towns)
        .into_iter()
        .partition(|town| {
            homes.contains_key(town.lineage.as_str())
                && (people.get(&town.id).copied().unwrap_or(0) > 0 || standing.contains(&town.id))
        });
    world.settlements_mut().towns = kept;
    let paving: Vec<[i32; 2]> = dropped
        .iter()
        .flat_map(|t| t.reserved_tiles())
        .map(|(x, y)| [x, y])
        .collect();
    world.wear_road(&paving);
    world.note_abandoned_towns(&dropped);
    found_towns(world, &homes);
    let people = residents(world, &homes);
    plan_towns(world, &people);
    grow_towns(world, &people);
    assign_parents(world);
    super::town_roles::score_town_roles(world);
}

fn found_towns(world: &mut impl World, homes: &HomesByLineage) {
    let settlements = &settled_points(world, homes);
    let mut covered = None;
    let mut founded: Vec<(String, [i32; 2])> = Vec::new();
    for (lineage, list) in settlements {
        let limit = town_limit(homes.get(lineage).map_or(0, Vec::len));
        let mut centres: Vec<[i32; 2]> = world
            .settlements()
            .towns
            .iter()
            .filter(|t| &t.lineage == lineage)
            .map(|t| t.center)
            .collect();
        if centres.len() >= limit {
            continue;
        }
        for (count, at) in clusters(list) {
            if centres.len() >= limit {
                break;
            }
            let need = if centres.is_empty() {
                FIRST_TOWN_PEOPLE
            } else {
                NEW_TOWN_PEOPLE
            };
            if count < need || centres.iter().any(|&c| chebyshev(c, at) <= TOWN_SPACING) {
                continue;
            }
            let covered = covered.get_or_insert_with(|| built_tiles(world));
            let site = find_plaza_site(world, covered, at[0], at[1], 0);
            let Some(centre) = site.or_else(|| (!adrift(|x, y| world.tile(x, y), at)).then_some(at)) else {
                continue;
            };
            centres.push(centre);
            founded.push((lineage.to_string(), centre));
        }
    }
    let Some(covered) = covered else {
        return;
    };
    let founded: Vec<(String, [i32; 2])> = founded
        .into_iter()
        .map(|(lineage, centre)| {
            let centre = world
                .resettle_ruin(&lineage, centre)
                .and_then(|ruin| find_plaza_site(world, &covered, ruin[0], ruin[1], 0))
                .unwrap_or(centre);
            (lineage, centre)
        })
        .collect();
    let now = world.now();
    for (lineage, center) in founded {
        let id = world.settlements().next_town_id.max(1);
        world.settlements_mut().next_town_id = id + 1;
        world.settlements_mut().towns.push(Town {
            id,
            lineage: lineage.into(),
            center,
            streets: Vec::new(),
            founded_tick: now,
            planned: false,
            growth: 0,
            ..Default::default()
        });
    }
}

fn plan_towns(world: &mut impl World, people: &HashMap<u32, usize>) {
    for i in 0..world.settlements().towns.len() {
        let town = &world.settlements().towns[i];
        if town.planned
            || world
                .settlements()
                .settlement_tiers
                .get(town.lineage.as_str())
                .copied()
                .unwrap_or(0)
                < TOWN_TIER
        {
            continue;
        }
        let first = !world
            .settlements()
            .towns
            .iter()
            .any(|t| t.planned && t.lineage == town.lineage);
        if !first && people.get(&town.id).copied().unwrap_or(0) < PLAN_PEOPLE {
            continue;
        }
        let (id, [cx, cy]) = (town.id, town.center);
        let covered = built_tiles(world);
        let Some(center) = find_plaza_site(world, &covered, cx, cy, id) else {
            continue;
        };
        world.settlements_mut().towns[i].center = center;
        let streets = lay_town(world, &covered, center, id);
        world.settlements_mut().towns[i].streets = streets;
        world.settlements_mut().towns[i].planned = true;
        let paved: HashSet<(i32, i32)> = world.settlements().towns[i]
            .reserved_tiles()
            .into_iter()
            .collect();
        world.settlements_mut().buildings.retain(|b| {
            let (w, h) = b.footprint();
            !b.decorative
                || !(b.y..b.y + i32::from(h))
                    .any(|y| (b.x..b.x + i32::from(w)).any(|x| paved.contains(&(x, y))))
        });
    }
}

fn grow_towns(world: &mut impl World, people: &HashMap<u32, usize>) {
    for i in 0..world.settlements().towns.len() {
        let town = &world.settlements().towns[i];
        let Some(&(need, step)) = CROSS_STREETS.get(usize::from(town.growth)) else {
            continue;
        };
        if !town.planned || people.get(&town.id).copied().unwrap_or(0) < need {
            continue;
        }
        let (id, [cx, cy]) = (town.id, town.center);
        let covered = built_tiles(world);
        let mut added = Vec::new();
        for (ux, uy) in ARMS {
            // Extend only from an existing arm. A blocked street must not resume beyond an obstacle.
            let end = STREET_START + STREET_LENGTH - 1;
            let mut tip = end.min(step);
            while tip < step
                && world.settlements().towns[i]
                    .streets
                    .contains(&[cx + ux * tip, cy + uy * tip])
            {
                tip += 1;
                let (x, y) = (cx + ux * tip, cy + uy * tip);
                if world.settlements().towns[i].streets.contains(&[x, y]) {
                    continue;
                }
                if !Map::in_bounds(x, y)
                    || !world.tile(x, y).road_ground()
                    || !pavable(world, x, y)
                    || covered.contains(&(x, y))
                    || reserved_by_other(world, x, y, id)
                {
                    break;
                }
                pave(world, x, y);
                world.settlements_mut().towns[i].streets.push([x, y]);
            }
            let root = [cx + ux * step, cy + uy * step];
            if !world.settlements().towns[i].streets.contains(&root) {
                continue;
            }
            for (px, py) in [(-uy, ux), (uy, -ux)] {
                for k in 1..=CROSS_LENGTH {
                    let (x, y) = (root[0] + px * k, root[1] + py * k);
                    if !Map::in_bounds(x, y)
                        || !world.tile(x, y).road_ground()
                        || !pavable(world, x, y)
                        || covered.contains(&(x, y))
                        || reserved_by_other(world, x, y, id)
                    {
                        break;
                    }
                    pave(world, x, y);
                    added.push([x, y]);
                }
            }
        }
        world.settlements_mut().towns[i].streets.extend(added);
        world.settlements_mut().towns[i].growth += 1;
    }
}

pub(crate) fn parent_for(world: &impl World, lineage: &str, x: i32, y: i32) -> Option<u32> {
    world
        .settlements()
        .towns
        .iter()
        .filter(|t| t.lineage == lineage)
        .map(|t| (t.distance(x, y), t.id))
        .filter(|&(d, _)| d <= PARENT_REACH)
        .min()
        .map(|(_, id)| id)
}

pub(crate) fn assign_parents(world: &mut impl World) {
    let mut by_lineage: HashMap<String, Vec<(u32, [i32; 2])>> = HashMap::default();
    for t in &world.settlements().towns {
        by_lineage
            .entry(t.lineage.to_string())
            .or_default()
            .push((t.id, t.center));
    }
    let mut changed = false;
    for b in world.settlements_mut().buildings.iter_mut() {
        let towns = b.owner_lineage.as_ref().and_then(|l| by_lineage.get(l.as_str()));
        let keep = b
            .town
            .is_some_and(|id| towns.is_some_and(|ts| ts.iter().any(|t| t.0 == id)));
        if keep {
            continue;
        }
        let parent = towns.and_then(|ts| {
            ts.iter()
                .map(|&(id, c)| (chebyshev(c, [b.x, b.y]), id))
                .filter(|&(d, _)| d <= PARENT_REACH)
                .min()
                .map(|(_, id)| id)
        });
        if b.town != parent {
            b.town = parent;
            changed = true;
        }
    }
    if changed {
        world.settlements_mut().buildings_changed();
    }
}

pub(crate) fn settle_loaded_towns(world: &mut impl World) {
    let forgot = forget_sea_towns(world);
    let old = world.settlements().next_town_id == 0;
    let mut next = world
        .settlements()
        .towns
        .iter()
        .map(|t| t.id)
        .max()
        .unwrap_or(0)
        .max(world.settlements().next_town_id.saturating_sub(1))
        + 1;
    for town in world.settlements_mut().towns.iter_mut().filter(|t| t.id == 0) {
        town.id = next;
        next += 1;
    }
    world.settlements_mut().next_town_id = next;
    if old {
        let homes = homes_by_lineage(world);
        found_towns(world, &homes);
    }
    if old || forgot {
        assign_parents(world);
    }
}

fn find_plaza_site(
    world: &impl World,
    covered: &HashSet<(i32, i32)>,
    cx: i32,
    cy: i32,
    own: u32,
) -> Option<[i32; 2]> {
    for radius in 0..=SITE_SEARCH_RADIUS {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs() != radius && dy.abs() != radius {
                    continue;
                }
                let center = [cx + dx, cy + dy];
                if plaza_fits(world, covered, center, own) {
                    return Some(center);
                }
            }
        }
    }
    None
}

fn plaza_fits(world: &impl World, covered: &HashSet<(i32, i32)>, center: [i32; 2], own: u32) -> bool {
    (-PLAZA_RADIUS..=PLAZA_RADIUS).all(|dy| {
        (-PLAZA_RADIUS..=PLAZA_RADIUS).all(|dx| {
            let (x, y) = (center[0] + dx, center[1] + dy);
            Map::in_bounds(x, y)
                && world.tile(x, y).road_ground()
                && pavable(world, x, y)
                && !covered.contains(&(x, y))
                && !reserved_by_other(world, x, y, own)
        })
    })
}

fn pavable(world: &impl World, x: i32, y: i32) -> bool {
    matches!(world.road_at(x, y), ROAD_NONE | ROAD_TRACK)
}

fn pave(world: &mut impl World, x: i32, y: i32) {
    if pavable(world, x, y) {
        world.ground_mut().lay_track(x, y);
    }
}

fn lay_town(
    world: &mut impl World,
    covered: &HashSet<(i32, i32)>,
    center: [i32; 2],
    own: u32,
) -> Vec<[i32; 2]> {
    let [cx, cy] = center;
    for dy in -PLAZA_RADIUS..=PLAZA_RADIUS {
        for dx in -PLAZA_RADIUS..=PLAZA_RADIUS {
            pave(world, cx + dx, cy + dy);
        }
    }
    let mut streets = Vec::new();
    for (ux, uy) in ARMS {
        for step in STREET_START..STREET_START + STREET_LENGTH {
            let (x, y) = (cx + ux * step, cy + uy * step);
            if !Map::in_bounds(x, y)
                || !world.tile(x, y).road_ground()
                || covered.contains(&(x, y))
                || reserved_by_other(world, x, y, own)
            {
                break;
            }
            pave(world, x, y);
            streets.push([x, y]);
        }
    }
    streets
}

fn owned_count(world: &impl World, lineage: &str, kinds: &[BuildingKind]) -> usize {
    let Some(tribe) = crate::intern::Sym::existing(lineage) else {
        return 0;
    };
    world
        .settlements()
        .buildings
        .iter()
        .filter(|b| b.owner_lineage == Some(tribe) && !b.decorative && kinds.contains(&b.kind))
        .count()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Civic,
    Core,
    Edge,
    Free,
}

impl Zone {
    pub fn ring(self) -> Option<(i32, i32)> {
        match self {
            Zone::Civic => Some((2, 8)),
            Zone::Core => Some((2, 14)),
            Zone::Edge => Some((10, 26)),
            Zone::Free => None,
        }
    }
}

pub fn zone_of(kind: BuildingKind) -> Zone {
    use BuildingKind::*;
    if CIVIC_KINDS.contains(&kind) || kind == Fountain {
        return Zone::Civic;
    }
    if kind.needs_shore()
        || matches!(
            kind,
            Fence
                | Wall
                | Gate
                | Tower
                | Bridge
                | Aqueduct
                | Well
                | Cart
                | Signpost
                | GraveStone
                | Bench
                | Lamppost
                | StreetLight
                | TelephonePole
                | FlagPole
                | BillBoard
                | NeonSign
                | Kiosk
                | FoodCart
                | FoodTruck
                | MarketStall
                | Crosswalk
                | BusStop
                | ChargingStation
                | Drone
                | SolarPanel
                | RoboticArm
                | ArcadeBox
                | HoloBoard
                | Statue
                | TrainStation
                | Watchtower
                | Tent
                | Plaza
        )
    {
        return Zone::Free;
    }
    if matches!(kind, Forge | Smithy | Goldsmith | OfficeTower | Datacenter) {
        return Zone::Core;
    }
    if kind.function() == super::buildings::BuildingFunction::Industry
        || matches!(
            kind,
            Cemetery
                | Pyramid
                | Ziggurat
                | Mausoleum
                | Coliseum
                | Stadium
                | Airport
                | Castle
                | Barracks
                | WaterTower
                | Reservoir
                | ParkingLot
                | Orchard
                | Garden
                | Pond
        )
    {
        return Zone::Edge;
    }
    Zone::Core
}

pub(crate) fn town_for(world: &impl World, lineage: &str, kind: BuildingKind) -> Option<usize> {
    let tribe = crate::intern::Sym::existing(lineage)?;
    let mine: Vec<usize> = (0..world.settlements().towns.len())
        .filter(|&i| world.settlements().towns[i].lineage == tribe)
        .collect();
    if mine.len() <= 1 {
        return mine.first().copied();
    }
    let people = residents_of(world, lineage);
    let score = |i: usize| -> i64 {
        let t = &world.settlements().towns[i];
        let residents = people.get(&t.id).copied().unwrap_or(0) as i64;
        if HOME_KINDS.contains(&kind) {
            let beds: i64 = world
                .settlements()
                .buildings
                .iter()
                .filter(|b| {
                    !b.decorative
                        && !b.is_ruined()
                        && b.owner_lineage == Some(tribe)
                        && super::vacancy::is_home(b.kind)
                        && t.distance(b.x, b.y) <= HOME_REACH
                })
                .map(|b| i64::from(b.kind.capacity()))
                .sum();
            residents - beds
        } else {
            residents
        }
    };
    mine.into_iter().max_by(|&a, &b| {
        score(a).cmp(&score(b)).then(
            world.settlements().towns[b]
                .id
                .cmp(&world.settlements().towns[a].id),
        )
    })
}

const ROLE_PEOPLE: usize = 8;
const ROLE_REACH: i32 = 16;

pub(crate) fn role_targets(
    world: &impl World,
    lineage: &str,
    era: Age,
    agriculture: bool,
) -> Vec<(usize, BuildingKind)> {
    let people = residents_of(world, lineage);
    let mut out = Vec::new();
    for (i, town) in world
        .settlements()
        .towns
        .iter()
        .enumerate()
        .filter(|(_, t)| t.lineage == lineage)
    {
        if people.get(&town.id).copied().unwrap_or(0) < ROLE_PEOPLE {
            continue;
        }
        for &(from, kind) in town.role.buildings() {
            if era < from
                || (!agriculture
                    && matches!(
                        kind,
                        BuildingKind::Mill | BuildingKind::Windmill | BuildingKind::Silo
                    ))
            {
                continue;
            }
            let has = world.settlements().buildings.iter().any(|b| {
                b.kind == kind
                    && !b.decorative
                    && !b.is_ruined()
                    && b.owner_lineage.as_deref() == Some(lineage)
                    && (b.town == Some(town.id) || town.distance(b.x, b.y) <= ROLE_REACH)
            });
            if !has {
                out.push((i, kind));
                break;
            }
        }
    }
    out
}

pub(crate) fn main_town<'a>(world: &'a impl World, lineage: &str) -> Option<&'a Town> {
    town_for(world, lineage, BuildingKind::Market).map(|i| &world.settlements().towns[i])
}

pub(crate) fn fronts_a_street(town: &Town, x: i32, y: i32, w: i32, h: i32) -> bool {
    (x..x + w).any(|cx| town.reserves(cx, y + h) || town.reserves(cx, y - 1))
        || (y..y + h).any(|cy| town.reserves(x - 1, cy) || town.reserves(x + w, cy))
}

/// Run a short straight path from the nearest facade to an existing street.
/// Check the whole route before laying any track so obstacles never leave stubs.
pub(crate) fn connect_frontage(world: &mut impl World, kind: BuildingKind, x: i32, y: i32, lineage: &str) {
    if zone_of(kind) == Zone::Free {
        return;
    }
    let Some(id) = parent_for(world, lineage, x, y) else {
        return;
    };
    let Some(index) = world
        .settlements()
        .towns
        .iter()
        .position(|t| t.id == id && t.planned)
    else {
        return;
    };
    let (w, h) = kind.footprint();
    let (w, h) = (i32::from(w), i32::from(h));
    let doors = [
        (x + w / 2, y + h, 0, 1),
        (x - 1, y + h / 2, -1, 0),
        (x + w, y + h / 2, 1, 0),
        (x + w / 2, y - 1, 0, -1),
    ];
    let covered = built_tiles(world);
    let mut blocked = [false; 4];
    for d in 0..=12 {
        for (i, (sx, sy, dx, dy)) in doors.iter().copied().enumerate() {
            if blocked[i] {
                continue;
            }
            let (tx, ty) = (sx + dx * d, sy + dy * d);
            if !Map::in_bounds(tx, ty)
                || !world.tile(tx, ty).road_ground()
                || covered.contains(&(tx, ty))
                || !pavable(world, tx, ty)
                || reserved_by_other(world, tx, ty, id)
            {
                blocked[i] = true;
                continue;
            }
            if world.road_at(tx, ty) == ROAD_TRACK {
                for step in 0..d {
                    let (px, py) = (sx + dx * step, sy + dy * step);
                    pave(world, px, py);
                    world.settlements_mut().towns[index].streets.push([px, py]);
                }
                return;
            }
        }
    }
}

fn corner_anchor(town: &Town, kind: BuildingKind, corner: usize) -> (i32, i32) {
    let (width, height) = kind.footprint();
    let (width, height) = (i32::from(width), i32::from(height));
    let [cx, cy] = town.center;
    let x = if corner & 1 == 0 {
        cx + CORNER_DISTANCE
    } else {
        cx - CORNER_DISTANCE - (width - 1)
    };
    let y = if corner & 2 == 0 {
        cy - CORNER_DISTANCE - (height - 1)
    } else {
        cy + CORNER_DISTANCE
    };
    (x, y)
}

pub(crate) fn civic_anchors(world: &impl World, lineage: &str, kind: BuildingKind) -> Vec<(i32, i32)> {
    civic_anchors_in(world, lineage, kind, town_for(world, lineage, kind))
}

pub(crate) fn civic_anchors_in(
    world: &impl World,
    lineage: &str,
    kind: BuildingKind,
    index: Option<usize>,
) -> Vec<(i32, i32)> {
    let Some(town) = index.map(|i| &world.settlements().towns[i]).filter(|t| t.planned) else {
        return Vec::new();
    };
    let first = owned_count(world, lineage, &CIVIC_KINDS) % 4;
    (0..4)
        .map(|k| corner_anchor(town, kind, (first + k) % 4))
        .collect()
}

pub(crate) fn shore_point(world: &impl World, kind: BuildingKind, center: (i32, i32)) -> Option<(i32, i32)> {
    nearest_shore(world, kind, center)
}

/// How far from a town's centre it looks for a shore to put a harbour on.
const SHORE_SEARCH_RADIUS: i32 = 24;

/// The nearest place on the shore where `kind` fits the ground: a dry, unfrozen tile beside open
/// water that a footprint of `kind` covering it would pass the terrain check (water along its side
/// included) and no building or town street already covers. Searches square rings out from `center` and takes the
/// closest such tile of the first ring that has one; returns the footprint's corner. A shore too
/// cramped or already built on is passed over for one further along.
fn nearest_shore(world: &impl World, kind: BuildingKind, center: (i32, i32)) -> Option<(i32, i32)> {
    use crate::world::tiles::Tile;
    let (w, h) = kind.footprint();
    let dry_shore = |x: i32, y: i32| {
        Map::in_bounds(x, y)
            && !matches!(world.tile(x, y), Tile::Water | Tile::Ice)
            && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| world.tile(x + dx, y + dy) == Tile::Water)
    };
    // Free of standing buildings and of the plazas and streets towns keep open.
    let free = |fx: i32, fy: i32| {
        let (fw, fh) = (i32::from(w), i32::from(h));
        !world.settlements().buildings.any_near(fx, fy, fw.max(fh), |b| {
            !b.decorative && {
                let (bw, bh) = b.footprint();
                super::construction::building_footprints_overlap(fx, fy, w, h, b.x, b.y, bw, bh)
            }
        }) && (fy..fy + fh).all(|ty| (fx..fx + fw).all(|tx| !town_reserved(world, tx, ty)))
    };
    // The corner of a footprint covering (x, y) that the ground accepts and no building holds, if any.
    let fits_at = |x: i32, y: i32| {
        (0..i32::from(h))
            .flat_map(|oy| (0..i32::from(w)).map(move |ox| (x - ox, y - oy)))
            .find(|&(fx, fy)| {
                super::construction::construction_terrain_is_valid(world, kind, fx, fy) && free(fx, fy)
            })
    };
    (0..=SHORE_SEARCH_RADIUS).find_map(|radius| {
        let mut ring: Vec<(i32, i32)> = (-radius..=radius)
            .flat_map(|dy| (-radius..=radius).map(move |dx| (dx, dy)))
            .filter(|&(dx, dy)| dx.abs() == radius || dy.abs() == radius)
            .filter(|&(dx, dy)| dry_shore(center.0 + dx, center.1 + dy))
            .collect();
        // The closest tiles of the ring first, not the first ones scanned.
        ring.sort_by_key(|&(dx, dy)| dx * dx + dy * dy);
        ring.into_iter()
            .find_map(|(dx, dy)| fits_at(center.0 + dx, center.1 + dy))
    })
}

/// The era a town raises its market in, and the population it needs first.
const MARKET_ERA: Age = Age::Bronze;
const MARKET_POPULATION: usize = 8;

/// True when a town of this lineage has no market yet and has the people and
/// the era for one. Its market then goes on the plaza before more homes.
pub(crate) fn town_market_wanted(world: &impl World, lineage: &str, era: Age, pop: usize) -> bool {
    era >= MARKET_ERA
        && pop >= construction_population_requirement(MARKET_POPULATION, world.population_limit())
        && world
            .settlements()
            .towns
            .iter()
            .any(|town| town.lineage == lineage && town.planned)
        && owned_count(world, lineage, &[BuildingKind::Market]) == 0
}

/// True when a town wants its market and can pay for it now.
pub(crate) fn town_market_due(world: &impl World, lineage: &str, era: Age, pop: usize) -> bool {
    town_market_wanted(world, lineage, era, pop)
        && construction_cost_available(world, lineage, BuildingKind::Market)
}

/// The era a town raises its fountain in.
const FOUNTAIN_ERA: Age = Age::Classical;

/// The plaza centre a town wants its fountain on: the town has a plaza, has reached the classical
/// age, and has no fountain yet. The fountain's basin becomes water in the middle of the square.
pub(crate) fn town_fountain_site(world: &impl World, lineage: &str, era: Age) -> Option<(i32, i32)> {
    if era < FOUNTAIN_ERA || owned_count(world, lineage, &[BuildingKind::Fountain]) > 0 {
        return None;
    }
    main_town(world, lineage)
        .filter(|town| town.planned)
        .map(|town| (town.center[0], town.center[1]))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TownCounts {
    pub towns: usize,
    pub planned: usize,
    pub lineages_with_several: usize,
    pub buildings: usize,
    pub decorative: usize,
    pub without_town: usize,
    pub without_town_living: usize,
    pub without_town_functional: usize,
    pub outside_zone: usize,
}

pub(crate) fn town_counts(world: &impl World) -> TownCounts {
    let by_id: HashMap<u32, &Town> = world.settlements().towns.iter().map(|t| (t.id, t)).collect();
    let mut per_lineage: HashMap<&str, usize> = HashMap::default();
    for t in &world.settlements().towns {
        *per_lineage.entry(t.lineage.as_str()).or_insert(0) += 1;
    }
    let mut counts = TownCounts {
        towns: world.settlements().towns.len(),
        planned: world.settlements().towns.iter().filter(|t| t.planned).count(),
        lineages_with_several: per_lineage.values().filter(|&&n| n > 1).count(),
        ..TownCounts::default()
    };
    let living: HashSet<&str> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().as_str())
        .collect();
    for b in world.settlements().buildings.iter().filter(|b| !b.is_ruined()) {
        counts.buildings += 1;
        if b.decorative {
            counts.decorative += 1;
        }
        let Some(town) = b.town.and_then(|id| by_id.get(&id)) else {
            counts.without_town += 1;
            if b.owner_lineage.as_deref().is_some_and(|l| living.contains(l)) {
                counts.without_town_living += 1;
                if !b.decorative {
                    counts.without_town_functional += 1;
                }
            }
            continue;
        };
        if let Some((lo, hi)) = zone_of(b.kind).ring().filter(|_| !b.decorative) {
            let d = town.distance(b.x, b.y);
            if d < lo || d > hi {
                counts.outside_zone += 1;
            }
        }
    }
    counts
}

pub(crate) fn town_centres(world: &impl World) -> Vec<(u32, [i32; 2])> {
    world
        .settlements()
        .towns
        .iter()
        .map(|t| (t.id, t.center))
        .collect()
}

pub(crate) fn lineage_centres(world: &impl World) -> Vec<(String, [i32; 2])> {
    let mut lineages: Vec<String> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect();
    lineages.sort();
    lineages.dedup();
    lineages
        .into_iter()
        .map(|l| {
            let (x, y) = world.lineage_center(&l);
            (l, [x, y])
        })
        .collect()
}

#[cfg(test)]
#[path = "town_tests.rs"]
mod tests;
