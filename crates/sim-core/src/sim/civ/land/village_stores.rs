//! Village stores. A tribe that farms builds a granary beside its houses once it has
//! a few fields, and a windmill later, once it has the Medieval era. The harvest of
//! its fields goes into the granary (up to a cap per granary) instead of the hands of
//! whoever brought it in; a granary raises each harvest by a quarter and a windmill by
//! half again. People with no food of their own take a ration from the stores each
//! village pass, so a hungry tribe lives on what it has stored.
//!
//! The stock is kept on the granary itself (`Building::stock`), so it saves with the
//! world. Everything here walks buildings and people in a fixed order and draws no
//! random numbers.

use crate::hashing::FxHashSet;
use crate::sim::civ::land::village_fields::Tribe;
use crate::sim::civ::land::village_livestock;
use crate::sim::era::Era;
use crate::sim::simulation::Simulation;
use crate::sim::tech::buildings::{Building, BuildingKind};
use crate::world::grid::{HEIGHT, WIDTH};
use crate::world::tiles::Tile;

/// Measures of grain one granary holds.
pub(crate) const GRANARY_CAP: u32 = 60;
/// Most rations one village takes from its stores in one pass.
const RATIONS_PER_PASS: usize = 4;
/// Loaves a bakery keeps at most.
pub(crate) const BAKERY_CAP: u32 = 12;
/// Measures of grain a bakery bakes in one pass; each measure becomes one loaf.
pub(crate) const BAKE_GRAIN: u32 = 2;
/// Meals one loaf feeds: a loaf is worth two measures of raw grain eaten whole.
const LOAF_MEALS: u8 = 2;
/// Fields a village needs before it builds a granary.
const GRANARY_MIN_PLOTS: usize = 1;
/// Fields a village needs before it builds a windmill (and the era for it).
const MILL_MIN_PLOTS: usize = 4;
/// How far from a house a granary or a mill may stand, in tiles.
const BUILD_REACH: (i32, i32) = (2, 4);
/// Fields a village needs before it builds a watermill (from the Iron age, on a river bank).
const WATERMILL_MIN_PLOTS: usize = 2;
/// Livestock a village needs before it builds a barn.
const BARN_MIN_HEAD: usize = 2;
/// How far from a house a watermill may stand on a river bank, in tiles.
const WATER_REACH: i32 = 8;

/// Grain in a tribe's operational granaries and warehouses (a harbour's warehouse holds trade food too).
pub(crate) fn stock_of(sim: &Simulation, lineage: &str) -> u32 {
    sim.buildings
        .iter()
        .filter(|b| {
            matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
                && b.is_operational()
                && b.owner_lineage.as_deref() == Some(lineage)
        })
        .map(|b| b.stock)
        .sum()
}

/// Loaves in a tribe's operational bakeries.
pub(crate) fn bread_of(sim: &Simulation, lineage: &str) -> u32 {
    sim.buildings
        .iter()
        .filter(|b| {
            b.kind == BuildingKind::Bakery
                && b.is_operational()
                && b.owner_lineage.as_deref() == Some(lineage)
        })
        .map(|b| b.stock)
        .sum()
}

/// The loaves every tribe holds, as (lineage, loaves), sorted by lineage. Only tribes
/// with any bread are listed.
pub(crate) fn bread_stores(sim: &Simulation) -> Vec<(String, u32)> {
    let mut by_tribe: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for b in sim.buildings.iter() {
        if b.kind == BuildingKind::Bakery && b.is_operational() && b.stock > 0 {
            if let Some(owner) = b.owner_lineage.as_deref() {
                *by_tribe.entry(owner.to_string()).or_insert(0) += b.stock;
            }
        }
    }
    by_tribe.into_iter().collect()
}

/// The stock every tribe holds, as (lineage, measures), sorted by lineage. Only tribes
/// that hold any grain are listed.
pub(crate) fn food_stores(sim: &Simulation) -> Vec<(String, u32)> {
    let mut by_tribe: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for b in sim.buildings.iter() {
        if matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
            && b.is_operational()
            && b.stock > 0
        {
            if let Some(owner) = b.owner_lineage.as_deref() {
                *by_tribe.entry(owner.to_string()).or_insert(0) += b.stock;
            }
        }
    }
    by_tribe.into_iter().collect()
}

/// True when the tribe has an operational building of this kind.
pub(crate) fn owns(sim: &Simulation, lineage: &str, kind: BuildingKind) -> bool {
    sim.buildings
        .iter()
        .any(|b| b.kind == kind && b.is_operational() && b.owner_lineage.as_deref() == Some(lineage))
}

/// The factor a tribe's harvest is multiplied by: a granary adds a quarter, a barn a fifth
/// (fodder and tools), and each mill half again: a watermill and a windmill grind separately.
pub(crate) fn yield_factor(sim: &Simulation, lineage: &str) -> f32 {
    let mut factor = 1.0;
    if owns(sim, lineage, BuildingKind::Granary) {
        factor += 0.25;
    }
    if owns(sim, lineage, BuildingKind::Barn) {
        factor += 0.2;
    }
    if owns(sim, lineage, BuildingKind::Windmill) {
        factor += 0.5;
    }
    if owns(sim, lineage, BuildingKind::Watermill) {
        factor += 0.5;
    }
    factor
}

/// Puts grain into the tribe's granaries, the first with room first. Returns the grain
/// that did not fit.
pub(crate) fn deposit(sim: &mut Simulation, lineage: &str, mut grain: u32) -> u32 {
    for b in sim.buildings.iter_mut() {
        if grain == 0 {
            break;
        }
        if b.kind == BuildingKind::Granary
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(lineage)
        {
            let room = GRANARY_CAP.saturating_sub(b.stock);
            let put = room.min(grain);
            b.stock += put;
            grain -= put;
        }
    }
    grain
}

/// Divide an issued loaf at handoff. A child with a portion in hand
/// will be skipped when the ration round reaches them.
fn share_loaf(sim: &mut Simulation, tribe: &Tribe, giver: usize) {
    use crate::sim::age_stage::AgeStage;
    let adult = &sim.organisms[giver];
    if !adult.age_stage().can_teach() || adult.water_ticks > 0 || adult.mounted_vehicle.is_some() {
        return;
    }
    let child = tribe
        .members
        .iter()
        .copied()
        .filter(|&i| {
            let o = &sim.organisms[i];
            o.alive
                && o.age_stage() == AgeStage::Child
                && o.energy < 0.30
                && o.inv_food == 0
                && !o.has_tool("winter_provisions")
                && o.water_ticks == 0
                && o.mounted_vehicle.is_none()
                && (o.x - adult.x).abs().max((o.y - adult.y).abs()) <= 1.
        })
        .min_by(|&a, &b| {
            let own = |i: usize| {
                let o = &sim.organisms[i];
                o.parent_id == adult.id || o.father_id.as_deref() == Some(adult.id.as_str())
            };
            sim.organisms[a]
                .energy
                .total_cmp(&sim.organisms[b].energy)
                .then_with(|| own(b).cmp(&own(a)))
                .then(a.cmp(&b))
        });
    let Some(i) = child else {
        return;
    };
    let tick = sim.tick_count;
    let id = adult.id.to_string();
    let name = adult.name.clone();
    sim.organisms[giver].inv_food -= 1;
    sim.organisms[giver].think("sharing my bread ration", tick);
    let recipient = &mut sim.organisms[i];
    recipient.inv_food += 1;
    let trust = recipient.org_trust.entry(id.clone()).or_default();
    *trust = (*trust + 0.05).min(1.);
    recipient.log_life_rel(
        tick,
        "gift",
        format!("{name} shared a loaf with me"),
        Some(id),
        Some(name),
    );
    recipient.think("saving my half of the loaf", tick);
    sim.history.gifts_total += 1;
}

/// People with no food of their own take a ration, lowest index first: a loaf from the bakery
/// when there is one (two meals), otherwise a measure of grain from the granary (one meal).
pub(crate) fn ration(sim: &mut Simulation, tribe: &Tribe) {
    if stock_of(sim, &tribe.lineage) == 0 && bread_of(sim, &tribe.lineage) == 0 {
        return;
    }
    let mut taken = 0usize;
    for &idx in &tribe.members {
        if taken >= RATIONS_PER_PASS {
            break;
        }
        if !sim.organisms[idx].alive || sim.organisms[idx].inv_food > 0 {
            continue;
        }
        let tick = sim.tick_count;
        if take_loaf(sim, &tribe.lineage) {
            sim.organisms[idx].inv_food = LOAF_MEALS;
            sim.organisms[idx].think("eating bread from the bakery", tick);
            share_loaf(sim, tribe, idx);
        } else if take_one(sim, &tribe.lineage) {
            sim.organisms[idx].inv_food = 1;
            sim.organisms[idx].think("eating from the granary", tick);
        } else {
            continue;
        }
        taken += 1;
    }
}

pub(crate) fn take_loaf(sim: &mut Simulation, lineage: &str) -> bool {
    for b in sim.buildings.iter_mut() {
        if b.kind == BuildingKind::Bakery
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(lineage)
            && b.stock > 0
        {
            b.stock -= 1;
            return true;
        }
    }
    false
}

/// A bakery bakes the tribe's grain into loaves, once it has a mill to grind for it (a windmill or
/// a watermill). Two measures of grain become two loaves, kept by the bakery up to its cap.
pub(crate) fn bake(sim: &mut Simulation, tribe: &Tribe) {
    let milled = owns(sim, &tribe.lineage, BuildingKind::Windmill)
        || owns(sim, &tribe.lineage, BuildingKind::Watermill);
    if !milled
        || !owns(sim, &tribe.lineage, BuildingKind::Bakery)
        || stock_of(sim, &tribe.lineage) < BAKE_GRAIN
    {
        return;
    }
    let before = bread_of(sim, &tribe.lineage);
    if before >= BAKERY_CAP {
        return;
    }
    let mut baked = 0u32;
    for _ in 0..BAKE_GRAIN.min(BAKERY_CAP - before) {
        if take_one(sim, &tribe.lineage) {
            baked += 1;
        }
    }
    let Some(oven) = sim.buildings.iter_mut().find(|b| {
        b.kind == BuildingKind::Bakery
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(tribe.lineage.as_str())
    }) else {
        return;
    };
    let loaves = baked.min(BAKERY_CAP - before);
    oven.stock += loaves;
    if before == 0 && loaves > 0 {
        let name = sim
            .lineage_names
            .get(&tribe.lineage)
            .cloned()
            .unwrap_or_else(|| "a tribe".to_string());
        let tick = sim.tick_count;
        crate::sim::world_events::push_event(
            &mut sim.events,
            tick,
            "build",
            &name,
            "the bakery began baking bread from the granary's grain",
        );
    }
}

fn take_one(sim: &mut Simulation, lineage: &str) -> bool {
    for b in sim.buildings.iter_mut() {
        if matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(lineage)
            && b.stock > 0
        {
            b.stock -= 1;
            return true;
        }
    }
    false
}

/// Builds a granary, then a barn once the herd and the fields are there, then a mill once
/// the era allows it: a watermill on a river bank when one is near the houses, otherwise a
/// windmill. One of each per tribe; the new building is complete at once.
pub(crate) fn build_stores(sim: &mut Simulation, tribe: &Tribe) {
    let plots = sim
        .farms
        .iter()
        .filter(|f| f.owner_lineage == tribe.lineage)
        .count();
    let has = |sim: &Simulation, kind: BuildingKind| {
        sim.buildings
            .iter()
            .any(|b| b.kind == kind && b.owner_lineage.as_deref() == Some(tribe.lineage.as_str()))
    };
    if plots >= GRANARY_MIN_PLOTS && !has(sim, BuildingKind::Granary) {
        place(sim, tribe, BuildingKind::Granary);
    }
    if has(sim, BuildingKind::Granary)
        && village_livestock::head_of(sim, &tribe.lineage) >= BARN_MIN_HEAD
        && !has(sim, BuildingKind::Barn)
    {
        place(sim, tribe, BuildingKind::Barn);
    }
    let era = sim.era(&tribe.lineage);
    if plots >= WATERMILL_MIN_PLOTS
        && era >= Era::Iron
        && has(sim, BuildingKind::Granary)
        && !has(sim, BuildingKind::Windmill)
        && !has(sim, BuildingKind::Watermill)
        && place_watermill(sim, tribe)
    {
        return;
    }
    // A windmill comes once the Medieval era does, beside a watermill too: a river village that
    // built its watermill in the Iron age still grinds with a windmill (each mill adds its own share).
    if plots >= MILL_MIN_PLOTS
        && era >= Era::Medieval
        && has(sim, BuildingKind::Granary)
        && !has(sim, BuildingKind::Windmill)
    {
        place(sim, tribe, BuildingKind::Windmill);
    }
}

/// Builds a watermill on a river bank near the houses. False when no bank is near enough.
fn place_watermill(sim: &mut Simulation, tribe: &Tribe) -> bool {
    let occupied = OccupiedMap::of(sim);
    let Some((x, y)) = water_site(sim, &tribe.dwellings, &occupied) else {
        return false;
    };
    place_at(sim, tribe, BuildingKind::Watermill, x, y);
    true
}

/// Every tile a field or a building covers. A 2x2 pen or barn takes all four of its tiles, so a
/// new building cannot stand over a neighbour's footprint (its sheep graze there).
pub(crate) struct OccupiedMap {
    inside: Vec<u64>,
    outside: FxHashSet<(i32, i32)>,
}

impl OccupiedMap {
    pub(crate) fn of(sim: &Simulation) -> Self {
        use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
        let mut map = OccupiedMap {
            inside: vec![0; (WIDTH * HEIGHT).div_ceil(64)],
            outside: FxHashSet::default(),
        };
        let mut mark = |x: i32, y: i32| {
            if WorldGrid::in_bounds(x, y) {
                let i = WorldGrid::idx(x, y);
                map.inside[i / 64] |= 1 << (i % 64);
            } else {
                map.outside.insert((x, y));
            }
        };
        for f in &sim.farms {
            mark(f.x, f.y);
        }
        for b in &sim.buildings {
            let (fw, fh) = b.kind.footprint();
            for dy in 0..fh as i32 {
                for dx in 0..fw as i32 {
                    mark(b.x + dx, b.y + dy);
                }
            }
        }
        map
    }

    #[cfg(test)]
    pub(crate) fn insert(&mut self, x: i32, y: i32) {
        use crate::world::grid::WorldGrid;
        if WorldGrid::in_bounds(x, y) {
            let i = WorldGrid::idx(x, y);
            self.inside[i / 64] |= 1 << (i % 64);
        } else {
            self.outside.insert((x, y));
        }
    }

    #[inline]
    pub(crate) fn contains(&self, x: i32, y: i32) -> bool {
        use crate::world::grid::WorldGrid;
        if WorldGrid::in_bounds(x, y) {
            let i = WorldGrid::idx(x, y);
            self.inside[i / 64] & (1 << (i % 64)) != 0
        } else {
            self.outside.contains(&(x, y))
        }
    }
}

#[cfg(test)]
pub(crate) fn occupied_tiles(sim: &Simulation) -> FxHashSet<(i32, i32)> {
    let mut tiles: FxHashSet<(i32, i32)> = sim.farms.iter().map(|f| (f.x, f.y)).collect();
    for b in &sim.buildings {
        let (fw, fh) = b.kind.footprint();
        for dy in 0..fh as i32 {
            for dx in 0..fw as i32 {
                tiles.insert((b.x + dx, b.y + dy));
            }
        }
    }
    tiles
}

/// True when every tile a building of `kind` would cover, from its origin `(x, y)`, is open grass.
pub(crate) fn fits(sim: &Simulation, x: i32, y: i32, kind: BuildingKind, occupied: &OccupiedMap) -> bool {
    let (fw, fh) = kind.footprint();
    (0..fh as i32).all(|dy| (0..fw as i32).all(|dx| open_grass(sim, x + dx, y + dy, occupied)))
}

pub(crate) fn place(sim: &mut Simulation, tribe: &Tribe, kind: BuildingKind) {
    let occupied = OccupiedMap::of(sim);
    let Some((x, y)) = edge_site(sim, &tribe.lineage, kind, &occupied)
        .or_else(|| site(sim, &tribe.dwellings, kind, &occupied))
    else {
        return;
    };
    place_at(sim, tribe, kind, x, y);
}

fn place_at(sim: &mut Simulation, tribe: &Tribe, kind: BuildingKind, x: i32, y: i32) {
    let id = sim.next_building_id;
    sim.next_building_id = id.saturating_add(1);
    let tick = sim.tick_count;
    let mut building = Building::new(id, kind, x, y, Some(tribe.lineage.clone()), tick);
    building.condition = 1.0;
    sim.buildings.push(building);
    let name = sim
        .lineage_names
        .get(&tribe.lineage)
        .cloned()
        .unwrap_or_else(|| "a tribe".to_string());
    let what = match kind {
        BuildingKind::Granary => "built a granary beside the houses to keep the harvest dry",
        BuildingKind::Pen => "fenced a pasture beside the houses for the wild animals",
        BuildingKind::Barn => "raised a barn for the fodder, the tools and the herd",
        BuildingKind::Watermill => "built a watermill on the river bank to grind the grain",
        _ => "raised a windmill to grind the grain",
    };
    crate::sim::world_events::push_event(&mut sim.events, tick, "build", &name, what);
}

/// The first open grass tile 2 to `WATER_REACH` tiles from a house that has water within two
/// tiles: a river bank for a watermill.
fn water_site(sim: &Simulation, dwellings: &[(i32, i32)], occupied: &OccupiedMap) -> Option<(i32, i32)> {
    let (near, far) = (BUILD_REACH.0, WATER_REACH);
    for &(hx, hy) in dwellings {
        for reach in near..=far {
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    if dx.abs().max(dy.abs()) != reach {
                        continue;
                    }
                    let (x, y) = (hx + dx, hy + dy);
                    if fits(sim, x, y, BuildingKind::Watermill, occupied) && water_within(sim, x, y, 2) {
                        return Some((x, y));
                    }
                }
            }
        }
    }
    None
}

fn water_within(sim: &Simulation, x: i32, y: i32, reach: i32) -> bool {
    (-reach..=reach).any(|dy| (-reach..=reach).any(|dx| sim.grid.get(x + dx, y + dy) == Tile::Water))
}

/// True for open grass that is not a road and not taken by a field or a building.
fn open_grass(sim: &Simulation, x: i32, y: i32, occupied: &OccupiedMap) -> bool {
    x >= 0
        && y >= 0
        && (x as usize) < WIDTH
        && (y as usize) < HEIGHT
        && !occupied.contains(x, y)
        && matches!(sim.grid.get(x, y), Tile::Grass)
        && sim.grid.road_at(x, y) == crate::world::grid::ROAD_NONE
}

fn edge_site(
    sim: &Simulation,
    lineage: &str,
    kind: BuildingKind,
    occupied: &OccupiedMap,
) -> Option<(i32, i32)> {
    use crate::sim::civ::civ_tick::town::{main_town, Zone};
    let [cx, cy] = main_town(sim, lineage)?.center;
    let (lo, _) = Zone::Edge.ring()?;
    for reach in lo..=lo + 6 {
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                if dx.abs().max(dy.abs()) != reach {
                    continue;
                }
                if fits(sim, cx + dx, cy + dy, kind, occupied) {
                    return Some((cx + dx, cy + dy));
                }
            }
        }
    }
    None
}

/// The first open grass tile 2 to 4 tiles from a house, off the roads and off the fields.
fn site(
    sim: &Simulation,
    dwellings: &[(i32, i32)],
    kind: BuildingKind,
    occupied: &OccupiedMap,
) -> Option<(i32, i32)> {
    let (near, far) = BUILD_REACH;
    for &(hx, hy) in dwellings {
        for reach in near..=far {
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    if dx.abs().max(dy.abs()) != reach {
                        continue;
                    }
                    let (x, y) = (hx + dx, hy + dy);
                    if fits(sim, x, y, kind, occupied) {
                        return Some((x, y));
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_barn_never_stands_over_a_standing_pen() {
        // A 2x2 pen at (10, 10) covers (10..=11, 10..=11). A barn (2x2) starting at (9, 10) or
        // (11, 11) would overlap it: those sites must not fit. A clear site must still fit.
        let mut sim = Simulation::new(9);
        sim.farms.clear();
        sim.buildings.clear();
        for y in 8..16 {
            for x in 8..24 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.buildings
            .push(Building::new(1, BuildingKind::Pen, 10, 10, None, 0));
        let occupied = OccupiedMap::of(&sim);
        for tile in [(10, 10), (11, 10), (10, 11), (11, 11)] {
            assert!(occupied.contains(tile.0, tile.1), "the pen covers {tile:?}");
        }
        assert!(!fits(&sim, 9, 10, BuildingKind::Barn, &occupied));
        assert!(!fits(&sim, 11, 11, BuildingKind::Barn, &occupied));
        assert!(fits(&sim, 13, 13, BuildingKind::Barn, &occupied));
    }

    #[test]
    fn the_occupied_map_holds_the_same_tiles_as_the_occupied_set() {
        use crate::world::grid::{HEIGHT, WIDTH};
        let mut sim = Simulation::new(4);
        let (w, h) = (WIDTH as i32, HEIGHT as i32);
        let spots = [
            (0, 0),
            (-1, 5),
            (w - 1, h - 1),
            (w - 2, 7),
            (17, h - 1),
            (40, 60),
            (-3, -3),
        ];
        for (id, &(x, y)) in spots.iter().enumerate() {
            sim.buildings
                .push(Building::new(1000 + id as u32, BuildingKind::Pen, x, y, None, 0));
            sim.buildings.push(Building::new(
                2000 + id as u32,
                BuildingKind::Hut,
                x + 3,
                y,
                None,
                0,
            ));
        }
        let set = occupied_tiles(&sim);
        let map = OccupiedMap::of(&sim);
        for y in -4..h + 4 {
            for x in -4..w + 4 {
                assert_eq!(map.contains(x, y), set.contains(&(x, y)), "({x}, {y})");
            }
        }
    }

    fn granary(id: u32, owner: &str, stock: u32) -> Building {
        let mut b = Building::new(
            id,
            BuildingKind::Granary,
            10 + id as i32,
            10,
            Some(owner.to_string()),
            0,
        );
        b.condition = 1.0;
        b.stock = stock;
        b
    }

    #[test]
    fn deposits_fill_granaries_in_order_and_return_the_rest() {
        let mut sim = Simulation::new(5_001);
        sim.buildings.clear();
        sim.buildings.push(granary(1, "t", 50));
        sim.buildings.push(granary(2, "t", 0));
        let left = deposit(&mut sim, "t", 30);
        assert_eq!(left, 0);
        assert_eq!(stock_of(&sim, "t"), 80);
        let left = deposit(&mut sim, "t", 100);
        assert_eq!(stock_of(&sim, "t"), 2 * GRANARY_CAP);
        assert_eq!(left, 100 - (2 * GRANARY_CAP - 80));
        assert_eq!(
            deposit(&mut sim, "other", 5),
            5,
            "another tribe's granary is no use"
        );
    }

    #[test]
    fn a_ruined_or_unfinished_granary_holds_nothing() {
        let mut sim = Simulation::new(5_002);
        sim.buildings.clear();
        let mut b = granary(1, "t", 0);
        b.condition = 0.4;
        sim.buildings.push(b);
        assert_eq!(deposit(&mut sim, "t", 10), 10);
        assert!(food_stores(&sim).is_empty());
    }

    #[test]
    fn stores_and_factors_follow_the_buildings_a_tribe_owns() {
        let mut sim = Simulation::new(5_003);
        sim.buildings.clear();
        sim.buildings.push(granary(1, "a", 12));
        sim.buildings.push(granary(2, "b", 7));
        assert_eq!(
            food_stores(&sim),
            vec![("a".to_string(), 12), ("b".to_string(), 7)]
        );
        assert!((yield_factor(&sim, "a") - 1.25).abs() < 1e-6);
        assert!((yield_factor(&sim, "c") - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_hungry_member_takes_a_ration_from_the_granary() {
        let mut sim = Simulation::new(5_004);
        sim.buildings.clear();
        sim.buildings.push(granary(1, "t", 3));
        let idx = sim.organisms.iter().position(|o| o.alive).unwrap();
        sim.organisms[idx].lineage_id = "t".to_string().into();
        sim.organisms[idx].inv_food = 0;
        let tribe = Tribe {
            lineage: "t".to_string(),
            members: vec![idx],
            dwellings: Vec::new(),
        };
        ration(&mut sim, &tribe);
        assert_eq!(sim.organisms[idx].inv_food, 1);
        assert_eq!(stock_of(&sim, "t"), 2);
        ration(&mut sim, &tribe);
        assert_eq!(sim.organisms[idx].inv_food, 1, "someone with food takes none");
    }

    #[test]
    fn a_tribe_with_two_fields_and_a_house_builds_one_granary_beside_it() {
        let mut sim = Simulation::new(5_005);
        sim.buildings.clear();
        sim.farms.clear();
        for dy in -6..=6 {
            for dx in -6..=6 {
                sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
            }
        }
        let mut house = Building::new(1, BuildingKind::Hut, 120, 120, Some("t".to_string()), 0);
        house.condition = 1.0;
        sim.buildings.push(house);
        for i in 0..2 {
            sim.farms.push(crate::sim::agriculture::Farm {
                id: i + 1,
                x: 130 + i as i32,
                y: 130,
                owner_lineage: "t".to_string(),
                crop: crate::sim::agriculture::CropKind::Wheat,
                planted_tick: 0,
                ready_tick: 100,
                harvested: false,
                prepared: false,
                season_timed: false,
                withered: false,
            });
        }
        let tribe = Tribe {
            lineage: "t".to_string(),
            members: Vec::new(),
            dwellings: vec![(120, 120)],
        };
        build_stores(&mut sim, &tribe);
        build_stores(&mut sim, &tribe);
        let granaries: Vec<&Building> = sim
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Granary && b.owner_lineage.as_deref() == Some("t"))
            .collect();
        assert_eq!(
            granaries.len(),
            1,
            "one granary per tribe, however often the pass runs"
        );
        assert!(granaries[0].is_operational());
        assert!((granaries[0].x - 120).abs().max((granaries[0].y - 120).abs()) >= BUILD_REACH.0);
    }

    /// A tribe with one house at (120, 120) and open grass round it.
    fn tribe_by_a_house(seed: u64, water: &[(i32, i32)]) -> (Simulation, Tribe) {
        use crate::world::grid::WorldGrid;
        let mut sim = Simulation::new(seed);
        let lineage = "river-folk".to_string();
        for dy in -10..=10 {
            for dx in -10..=10 {
                sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
                sim.grid.fertility[WorldGrid::idx(120 + dx, 120 + dy)] = 0.8;
            }
        }
        for &(x, y) in water {
            sim.grid.set(x, y, Tile::Water);
        }
        sim.farms.clear();
        sim.buildings.clear();
        let tribe = Tribe {
            lineage,
            members: Vec::new(),
            dwellings: vec![(120, 120)],
        };
        (sim, tribe)
    }

    #[test]
    fn a_watermill_stands_on_a_river_bank_and_only_there() {
        let (mut sim, tribe) = tribe_by_a_house(5_201, &[(124, 120), (124, 121)]);
        assert!(
            place_watermill(&mut sim, &tribe),
            "a bank is within reach of the house"
        );
        let mill = sim
            .buildings
            .iter()
            .find(|b| b.kind == BuildingKind::Watermill)
            .expect("a watermill is built");
        assert!(
            water_within(&sim, mill.x, mill.y, 2),
            "the mill is beside the water"
        );
        assert_eq!(
            yield_factor(&sim, &tribe.lineage),
            1.5,
            "a watermill adds half again"
        );

        let (mut dry, dry_tribe) = tribe_by_a_house(5_202, &[]);
        assert!(!place_watermill(&mut dry, &dry_tribe), "no river, no watermill");
        assert!(dry.buildings.is_empty());
    }

    #[test]
    fn placing_a_store_advances_the_building_id_counter() {
        let (mut sim, tribe) = tribe_by_a_house(5_205, &[]);
        sim.next_building_id = 7;
        place_at(&mut sim, &tribe, BuildingKind::Granary, 126, 120);
        place_at(&mut sim, &tribe, BuildingKind::Windmill, 126, 122);
        let ids: Vec<u32> = sim.buildings.iter().map(|b| b.id).collect();
        assert_eq!(ids, vec![7, 8], "each store takes the next id");
        assert_eq!(
            sim.next_building_id, 9,
            "and leaves the counter clear of every id it gave out"
        );
    }

    #[test]
    fn a_barn_adds_a_fifth_to_the_harvest_on_top_of_the_granary() {
        let (mut sim, tribe) = tribe_by_a_house(5_203, &[]);
        sim.buildings.push(granary(1, &tribe.lineage, 0));
        assert_eq!(yield_factor(&sim, &tribe.lineage), 1.25);
        let mut barn = Building::new(2, BuildingKind::Barn, 130, 130, Some(tribe.lineage.clone()), 0);
        barn.condition = 1.0;
        sim.buildings.push(barn);
        assert!((yield_factor(&sim, &tribe.lineage) - 1.45).abs() < 1e-6);
    }

    #[test]
    fn a_medieval_farming_village_with_a_watermill_still_gets_a_windmill() {
        let (mut sim, tribe) = tribe_by_a_house(5_204, &[(124, 120), (124, 121)]);
        sim.buildings.push(granary(1, &tribe.lineage, 0));
        for i in 0..MILL_MIN_PLOTS as u32 {
            sim.farms.push(crate::sim::agriculture::Farm {
                id: i + 1,
                x: 116 + i as i32,
                y: 116,
                owner_lineage: tribe.lineage.clone(),
                crop: crate::sim::agriculture::CropKind::Wheat,
                planted_tick: 0,
                ready_tick: 100,
                harvested: false,
                prepared: false,
                season_timed: false,
                withered: false,
            });
        }
        // The Iron-age watermill comes first, on the river bank.
        sim.lineage_eras.insert(tribe.lineage.clone().into(), Era::Iron);
        build_stores(&mut sim, &tribe);
        assert!(owns(&sim, &tribe.lineage, BuildingKind::Watermill));
        assert!(!owns(&sim, &tribe.lineage, BuildingKind::Windmill));
        // The Medieval era brings the windmill beside it, and each mill adds its own half.
        sim.lineage_eras
            .insert(tribe.lineage.clone().into(), Era::Medieval);
        build_stores(&mut sim, &tribe);
        assert!(owns(&sim, &tribe.lineage, BuildingKind::Windmill));
        assert!((yield_factor(&sim, &tribe.lineage) - 2.25).abs() < 1e-6);
        build_stores(&mut sim, &tribe);
        let mills = sim
            .buildings
            .iter()
            .filter(|b| matches!(b.kind, BuildingKind::Windmill | BuildingKind::Watermill))
            .count();
        assert_eq!(
            mills, 2,
            "one windmill and one watermill, however often the pass runs"
        );
    }
}

#[cfg(test)]
mod bread_tests {
    use super::*;
    use crate::sim::era::Era;
    use crate::world::tiles::Tile;

    /// A farming tribe with a house, a granary holding `grain`, and optionally a bakery and a mill.
    fn village(seed: u64, grain: u32, bakery: bool, mill: Option<BuildingKind>) -> (Simulation, Tribe) {
        let mut sim = Simulation::new(seed);
        let lineage = sim.organisms[0].lineage_id;
        for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
            o.discoveries.insert("agriculture".to_string());
            o.inv_food = 0;
        }
        sim.lineage_eras.insert(lineage.to_string().into(), Era::Medieval);
        for dy in -6..=6 {
            for dx in -6..=6 {
                sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
            }
        }
        sim.farms.clear();
        sim.buildings.clear();
        let mut house = Building::new(900, BuildingKind::House, 120, 120, Some(lineage.to_string()), 0);
        house.condition = 1.0;
        sim.buildings.push(house);
        let mut granary = Building::new(901, BuildingKind::Granary, 121, 121, Some(lineage.to_string()), 0);
        granary.condition = 1.0;
        granary.stock = grain;
        sim.buildings.push(granary);
        if bakery {
            let mut oven = Building::new(902, BuildingKind::Bakery, 117, 117, Some(lineage.to_string()), 0);
            oven.condition = 1.0;
            sim.buildings.push(oven);
        }
        if let Some(kind) = mill {
            let mut m = Building::new(903, kind, 117, 121, Some(lineage.to_string()), 0);
            m.condition = 1.0;
            sim.buildings.push(m);
        }
        let tribe = Tribe {
            lineage: lineage.to_string(),
            members: sim
                .organisms
                .iter()
                .enumerate()
                .filter(|(_, o)| o.lineage_id == lineage)
                .map(|(i, _)| i)
                .collect(),
            dwellings: vec![(120, 120)],
        };
        (sim, tribe)
    }

    fn grain(sim: &Simulation) -> u32 {
        sim.buildings
            .iter()
            .find(|b| b.kind == BuildingKind::Granary)
            .map_or(0, |b| b.stock)
    }

    fn loaves(sim: &Simulation) -> u32 {
        sim.buildings
            .iter()
            .find(|b| b.kind == BuildingKind::Bakery)
            .map_or(0, |b| b.stock)
    }

    #[test]
    fn a_bakery_bakes_nothing_without_a_mill() {
        let (mut sim, tribe) = village(7_001, 10, true, None);
        bake(&mut sim, &tribe);
        assert_eq!(grain(&sim), 10, "no grain ground, no grain baked");
        assert_eq!(loaves(&sim), 0);
    }

    #[test]
    fn a_mill_lets_the_bakery_turn_two_measures_into_two_loaves() {
        let (mut sim, tribe) = village(7_002, 10, true, Some(BuildingKind::Windmill));
        bake(&mut sim, &tribe);
        assert_eq!(grain(&sim), 8);
        assert_eq!(loaves(&sim), 2);
        assert_eq!(bread_of(&sim, &tribe.lineage), 2);
    }

    #[test]
    fn one_loaf_feeds_two_and_the_child_does_not_draw_again() {
        let (mut sim, mut tribe) = village(7003, 0, true, None);
        tribe.members = vec![0, 1, 2, 3];
        for (i, o) in sim.organisms.iter_mut().take(4).enumerate() {
            o.lineage_id = tribe.lineage.clone().into();
            o.age = if i == 0 { 5000 } else { 1500 };
            o.max_age = 10000;
            o.x = if i == 3 { 124. } else { 120. };
            o.y = 120.;
            o.inv_food = 0;
            o.energy = [0.4, 0.15, 0.15, 0.05][i];
            o.tools.clear();
        }
        let parent = sim.organisms[0].id.to_string();
        sim.organisms[2].father_id = Some(parent.clone());
        sim.buildings[2].stock = 1;
        let gifts = sim.history.gifts_total;
        ration(&mut sim, &tribe);
        assert_eq!(loaves(&sim), 0);
        assert_eq!(
            sim.organisms[..4].iter().map(|o| o.inv_food).collect::<Vec<_>>(),
            [1, 0, 1, 0]
        );
        assert_eq!(sim.history.gifts_total, gifts + 1);
        assert!(sim.organisms[2].org_trust[&parent] > 0.);
        assert!(sim.organisms[2]
            .life_log
            .iter()
            .any(|e| e.text.contains("shared a loaf")));
        sim.buildings[2].stock = 1;
        tribe.members = vec![0, 2];
        ration(&mut sim, &tribe);
        assert_eq!(loaves(&sim), 1);
    }

    #[test]
    fn bread_goes_to_the_hungriest_adjacent_child_without_reserves() {
        let (mut sim, mut tribe) = village(7003, 0, true, None);
        tribe.members = vec![0, 1, 2, 3];
        for (i, o) in sim.organisms.iter_mut().take(4).enumerate() {
            o.lineage_id = tribe.lineage.clone().into();
            o.age = if i == 0 { 8000 } else { 1500 };
            o.max_age = 10000;
            o.x = 120.;
            o.y = 120.;
            o.inv_food = 0;
            o.tools.clear();
            o.energy = [0.5, 0.22, 0.12, 0.08][i];
        }
        sim.organisms[1].parent_id = sim.organisms[0].id.to_string();
        sim.organisms[3].give_tool("winter_provisions");
        sim.buildings[2].stock = 1;
        ration(&mut sim, &tribe);
        assert_eq!(
            sim.organisms[..4].iter().map(|o| o.inv_food).collect::<Vec<_>>(),
            [1, 0, 1, 0]
        );
    }

    #[test]
    fn a_loaf_feeds_two_meals_so_a_hungry_person_takes_bread_before_grain() {
        let (mut sim, tribe) = village(7_003, 10, true, Some(BuildingKind::Watermill));
        sim.buildings.iter_mut().for_each(|b| {
            if b.kind == BuildingKind::Bakery {
                b.stock = 3;
            }
        });
        let hungry = tribe.members[0];
        for &m in &tribe.members[1..] {
            sim.organisms[m].inv_food = 1;
        }
        sim.organisms[hungry].inv_food = 0;
        ration(&mut sim, &tribe);
        assert_eq!(
            sim.organisms[hungry].inv_food, LOAF_MEALS,
            "two meals from one loaf"
        );
        assert_eq!(loaves(&sim), 2, "the loaf came off the bakery shelf");
        assert_eq!(grain(&sim), 10, "the granary was left alone");
        assert!(sim.organisms[hungry].thought.contains("bread"));
    }

    #[test]
    fn last_shelf_slot_only_costs_one_grain() {
        let (mut sim, tribe) = village(7_004, 10, true, Some(BuildingKind::Windmill));
        sim.buildings
            .iter_mut()
            .find(|b| b.kind == BuildingKind::Bakery)
            .unwrap()
            .stock = BAKERY_CAP - 1;
        bake(&mut sim, &tribe);
        assert_eq!(grain(&sim), 9);
        assert_eq!(loaves(&sim), BAKERY_CAP);
    }

    #[test]
    fn a_full_bakery_bakes_no_more() {
        let (mut sim, tribe) = village(7_004, 10, true, Some(BuildingKind::Windmill));
        sim.buildings.iter_mut().for_each(|b| {
            if b.kind == BuildingKind::Bakery {
                b.stock = BAKERY_CAP;
            }
        });
        bake(&mut sim, &tribe);
        assert_eq!(grain(&sim), 10);
        assert_eq!(loaves(&sim), BAKERY_CAP);
    }
}
