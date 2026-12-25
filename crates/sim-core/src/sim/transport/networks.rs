use super::ports::*;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::railways::{station_at, stop_of, RailLine, BUSY_TRAIL};
use super::transportation::TransportKind;
use crate::hashing::{FxHashMap, FxHashSet};

pub(crate) const POWER_SOURCES: [BuildingKind; 6] = [
    BuildingKind::PowerPlant,
    BuildingKind::FusionPlant,
    BuildingKind::WindFarm,
    BuildingKind::SolarArray,
    BuildingKind::WindTurbine,
    BuildingKind::SolarPanel,
];

const STATION_REACH: i32 = 4;
const RAIL_TO_TRACK_DAYS: u8 = 1;
const REMNANT_GONE_DAYS: u8 = 4;
pub(crate) const ORPHAN_WEAR: f32 = 0.35;
pub(crate) const CLUTTER_WEAR: f32 = 0.05;
const PROP_REACH: i32 = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RailRemnant {
    pub at: [i32; 2],
    pub days: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NetworkStrays {
    pub stray_rail: usize,
    pub stations_without_line: usize,
    pub substations_without_grid: usize,
    pub ways_under_buildings: usize,
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

fn footprint_tiles(b: &impl Site) -> impl Iterator<Item = (i32, i32)> + '_ {
    let (w, h) = b.footprint();
    (b.y()..b.y() + i32::from(h)).flat_map(move |y| (b.x()..b.x() + i32::from(w)).map(move |x| (x, y)))
}

fn covered_tiles(sim: &impl World) -> FxHashSet<(i32, i32)> {
    sim.buildings()
        .iter()
        .filter(|b| !b.decorative())
        .flat_map(footprint_tiles)
        .collect()
}

fn living_lineages(sim: &impl World) -> FxHashSet<&str> {
    sim.people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().as_str())
        .collect()
}

fn rail_cells(line: &RailLine) -> impl Iterator<Item = [i32; 2]> + '_ {
    std::iter::once(line.a).chain(line.path.iter().copied())
}

fn line_is_live(
    sim: &impl World,
    line: &RailLine,
    living: &FxHashSet<&str>,
    covered: &FxHashSet<(i32, i32)>,
) -> bool {
    let alive = |lineage: &str| lineage.is_empty() || living.contains(lineage);
    alive(&line.lineage)
        && line.towns.iter().all(|town| alive(town))
        && station_at(sim, &line.lineage, line.a)
        && station_at(sim, &line.lineage, line.b)
        && !rail_cells(line).any(|[x, y]| covered.contains(&(x, y)))
}

fn owned_cells<'a>(lines: impl Iterator<Item = &'a RailLine>) -> FxHashSet<usize> {
    lines
        .flat_map(rail_cells)
        .filter(|&[x, y]| Map::in_bounds(x, y))
        .map(|[x, y]| Map::idx(x, y))
        .collect()
}

fn near_a_line_end(stop: [i32; 2], ends: &[[i32; 2]]) -> bool {
    ends.iter().any(|&end| chebyshev(end, stop) <= STATION_REACH)
}

fn powered_lineages(sim: &impl World) -> FxHashSet<&str> {
    sim.buildings()
        .iter()
        .filter(|b| !b.decorative() && !b.is_ruined() && POWER_SOURCES.contains(&b.kind()))
        .filter_map(|b| b.owner())
        .collect()
}

fn unpowered(b: &impl Site, powered: &FxHashSet<&str>) -> bool {
    b.owner().is_none_or(|l| !powered.contains(l))
}

#[cfg(test)]
pub(crate) fn orphaned_infrastructure(sim: &impl World) -> FxHashSet<u32> {
    orphans(sim).into_keys().collect()
}

fn kept_in_use(b: &impl Site) -> bool {
    let kind = b.kind();
    b.home()
        || b.needs_shore()
        || matches!(
            kind,
            BuildingKind::Shipyard | BuildingKind::Warehouse | BuildingKind::Well | BuildingKind::Bridge
        )
}

pub(crate) fn orphans<W: World>(sim: &W) -> FxHashMap<u32, f32> {
    let mut out = FxHashMap::default();
    let ends: Vec<[i32; 2]> = sim
        .network()
        .rail_lines
        .iter()
        .flat_map(|l| [l.a, l.b].into_iter().chain(l.stops.iter().copied()))
        .collect();
    let powered = powered_lineages(sim);
    let living = living_lineages(sim);
    let towns: FxHashMap<u32, &W::Town> = sim.towns().iter().map(|t| (t.id(), t)).collect();
    let settled: FxHashSet<&str> = sim.towns().iter().map(|t| t.lineage().as_str()).collect();
    for b in sim.buildings() {
        let owner = b.owner();
        let unanchored = owner.is_some_and(|l| living.contains(l) && !settled.contains(l));
        let wear = if b.decorative() {
            let near = b
                .town()
                .and_then(|id| towns.get(&id))
                .is_some_and(|t| t.distance(b.x(), b.y()) <= PROP_REACH);
            (!near && !unanchored).then_some(CLUTTER_WEAR)
        } else {
            match b.kind() {
                BuildingKind::TrainStation if !near_a_line_end(stop_of(b), &ends) => Some(ORPHAN_WEAR),
                BuildingKind::Substation if unpowered(b, &powered) => Some(ORPHAN_WEAR),
                _ if b.town().is_none()
                    && !kept_in_use(b)
                    && owner.is_some_and(|l| settled.contains(l) && living.contains(l)) =>
                {
                    Some(CLUTTER_WEAR)
                }
                _ => None,
            }
        };
        if let Some(wear) = wear {
            out.insert(b.id(), wear);
        }
    }
    out
}

pub fn unowned_infrastructure<B: Site>(sim: &impl World<Building = B>) -> Vec<(B::Label, i32, i32)> {
    let living = living_lineages(sim);
    let fading = orphans(sim);
    let settled = 2 * crate::sim::cosmos::DAY_LENGTH;
    sim.buildings()
        .iter()
        .filter(|b| !b.decorative() && !b.is_ruined() && !kept_in_use(*b))
        .filter(|b| b.owner().is_some_and(|l| living.contains(l)))
        .filter(|b| sim.now().saturating_sub(b.built_at_tick()) > settled)
        .filter(|b| {
            let orphan = b.town().is_none() || fading.contains_key(&b.id());
            orphan && !(fading.contains_key(&b.id()) && b.damage_fraction() > 0.0)
        })
        .map(|b| (b.label(), b.x(), b.y()))
        .collect()
}

pub(crate) fn way_blocks(kind: BuildingKind, road: u8) -> bool {
    match road {
        ROAD_NONE => false,
        ROAD_RAIL => true,
        ROAD_TRACK if matches!(kind, BuildingKind::Gate | BuildingKind::Fountain) => false,
        ROAD_TRACK | ROAD_BRIDGE if kind == BuildingKind::Bridge => false,
        _ => true,
    }
}

pub fn network_strays(sim: &impl World) -> NetworkStrays {
    let living = living_lineages(sim);
    let covered = covered_tiles(sim);
    let live: Vec<&RailLine> = sim
        .network()
        .rail_lines
        .iter()
        .filter(|l| line_is_live(sim, l, &living, &covered))
        .collect();
    let owned = owned_cells(live.iter().copied());
    let stray_rail = sim
        .land()
        .road()
        .iter()
        .enumerate()
        .filter(|&(i, &r)| r == ROAD_RAIL && !owned.contains(&i))
        .count();
    let ends: Vec<[i32; 2]> = live
        .iter()
        .flat_map(|l| [l.a, l.b].into_iter().chain(l.stops.iter().copied()))
        .collect();
    let powered = powered_lineages(sim);
    let standing = |kind: BuildingKind| {
        sim.buildings()
            .iter()
            .filter(move |b| !b.decorative() && !b.is_ruined() && b.kind() == kind)
    };
    let stations_without_line = standing(BuildingKind::TrainStation)
        .filter(|b| !near_a_line_end(stop_of(*b), &ends))
        .count();
    let substations_without_grid = standing(BuildingKind::Substation)
        .filter(|b| unpowered(*b, &powered))
        .count();
    let under: FxHashSet<(i32, i32)> = sim
        .buildings()
        .iter()
        .filter(|b| {
            !matches!(
                b.kind(),
                BuildingKind::Gate | BuildingKind::Bridge | BuildingKind::Fountain
            )
        })
        .flat_map(footprint_tiles)
        .filter(|&(x, y)| {
            Map::in_bounds(x, y) && matches!(sim.land().road_at(x, y), ROAD_TRACK | ROAD_BRIDGE | ROAD_RAIL)
        })
        .collect();
    NetworkStrays {
        stray_rail,
        stations_without_line,
        substations_without_grid,
        ways_under_buildings: under.len(),
    }
}

pub(crate) trait NetworksRules: World {
    fn tend_rail(&mut self) {
        self.retire_dead_lines();
        self.mend_lines();
        self.decay_stray_rail();
    }

    fn retire_dead_lines(&mut self) {
        if self.network().rail_lines.is_empty() {
            return;
        }
        let dead: Vec<(u32, String)> = {
            let living = living_lineages(self);
            let covered = covered_tiles(self);
            self.network()
                .rail_lines
                .iter()
                .filter(|l| !line_is_live(self, l, &living, &covered))
                .map(|l| (l.id, l.lineage.clone()))
                .collect()
        };
        if dead.is_empty() {
            return;
        }
        let gone = |id: u32| dead.iter().any(|(d, _)| *d == id);
        self.network_mut().rail_lines.retain(|l| !gone(l.id));
        self.network_mut()
            .vehicles
            .retain(|v| !(v.kind == TransportKind::Train && v.rail_line.is_some_and(gone)));
        let now = self.now();
        for (_, owner) in &dead {
            let name = self.name(owner).unwrap_or_else(|| owner.clone());
            self.event(
                now,
                "build",
                &name,
                "closed a railway that no longer joins two towns, and its track is left to the weeds",
            );
        }
    }

    fn mend_lines(&mut self) {
        let gaps: Vec<usize> = self
            .network()
            .rail_lines
            .iter()
            .flat_map(rail_cells)
            .filter(|&[x, y]| {
                Map::in_bounds(x, y)
                    && self.land().get(x, y).road_ground()
                    && matches!(self.land().road_at(x, y), ROAD_NONE | ROAD_TRACK)
            })
            .map(|[x, y]| Map::idx(x, y))
            .collect();
        for i in gaps {
            self.land_mut().road_mut()[i] = ROAD_RAIL;
        }
    }

    fn decay_stray_rail(&mut self) {
        let owned = owned_cells(self.network().rail_lines.iter());
        let mut remnants: BTreeMap<usize, u8> = std::mem::take(&mut self.network_mut().rail_remnants)
            .into_iter()
            .filter(|r| Map::in_bounds(r.at[0], r.at[1]))
            .map(|r| (Map::idx(r.at[0], r.at[1]), r.days.saturating_add(1)))
            .collect();
        for (i, &road) in self.land().road().iter().enumerate() {
            if road == ROAD_RAIL && !owned.contains(&i) {
                remnants.entry(i).or_insert(0);
            }
        }
        let mut kept = Vec::with_capacity(remnants.len());
        for (i, days) in remnants {
            let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
            match self.land().road()[i] {
                ROAD_RAIL if owned.contains(&i) => continue,
                ROAD_RAIL if days >= RAIL_TO_TRACK_DAYS => self.land_mut().road_mut()[i] = ROAD_TRACK,
                ROAD_RAIL => {}
                ROAD_TRACK if days >= REMNANT_GONE_DAYS => {
                    let trodden = self.land().trail_at(x, y) >= BUSY_TRAIL;
                    if !trodden && !self.reserved(x, y) {
                        self.land_mut().road_mut()[i] = ROAD_NONE;
                    }
                    continue;
                }
                ROAD_TRACK => {}
                _ => continue,
            }
            kept.push(RailRemnant { at: [x, y], days });
        }
        self.network_mut().rail_remnants = kept;
    }
}

#[cfg(test)]
#[path = "networks_tests.rs"]
mod tests;
