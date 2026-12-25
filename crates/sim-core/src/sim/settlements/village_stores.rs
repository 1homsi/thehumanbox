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
use crate::sim::farming::village_fields::Tribe;
use crate::sim::farming::village_livestock;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::world::grid::{HEIGHT, WIDTH};
use crate::world::tiles::Tile;

/// Measures of grain one granary holds.
pub(crate) const GRANARY_CAP: u32 = 60;
/// Most rations one village takes from its stores in one pass.
pub(crate) const RATIONS_PER_PASS: usize = 4;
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
    sim.settlements
        .buildings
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
    sim.settlements
        .buildings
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
    for b in sim.settlements.buildings.iter() {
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
    for b in sim.settlements.buildings.iter() {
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
    sim.settlements
        .buildings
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
    for b in sim.settlements.buildings.iter_mut() {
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
    use crate::sim::people::age_stage::AgeStage;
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

fn ration_line(sim: &Simulation, tribe: &Tribe) -> Vec<usize> {
    let mut line: Vec<_> = tribe
        .members
        .iter()
        .copied()
        .filter(|&i| {
            let o = &sim.organisms[i];
            o.alive
                && o.lineage_id.as_str() == tribe.lineage
                && o.inv_food == 0
                && o.tools.get("winter_provisions").copied().unwrap_or_default() == 0
        })
        .collect();
    let priority = |i: usize| {
        let o = &sim.organisms[i];
        let vulnerable = o.health < 0.5
            || o.sickness.infection() > 0.3
            || !matches!(o.age_stage(), crate::sim::people::age_stage::AgeStage::Adult);
        // Keep the existing queue order for ordinary restocking.
        if o.energy < 0.45 {
            (false, (o.energy * 20.) as u32, !vulnerable, o.wealth)
        } else {
            (true, 0, false, 0)
        }
    };
    line.sort_by_cached_key(|&i| priority(i));
    line
}

/// How far (in tiles) someone starving walks to a store on their own.
const PICKUP_REACH: i32 = 6;

/// The tribe's nearest stocked store within reach, the lowest id on a tie.
fn nearest_open_store(sim: &Simulation, lineage: crate::intern::Sym, at: (i32, i32)) -> Option<usize> {
    let (x, y) = at;
    let mut best: Option<(i32, u32, usize)> = None;
    sim.settlements.buildings.visit_near(x, y, PICKUP_REACH, |i, b| {
        if b.stock > 0
            && matches!(
                b.kind,
                BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
            )
            && b.owner_lineage == Some(lineage)
            && b.is_operational()
        {
            let (bx, by) = b.closest_footprint_tile(x, y);
            let d = (bx - x).abs().max((by - y).abs());
            let key = (d, b.id, i);
            if d <= PICKUP_REACH && best.is_none_or(|old| key < old) {
                best = Some(key);
            }
        }
        false
    });
    best.map(|(_, _, i)| i)
}

/// Between harvest passes a person in serious trouble can collect a meal
/// from a nearby open store. Leave distant stores to their own neighborhood.
pub(crate) fn emergency_pickup(sim: &mut Simulation, idx: usize) {
    let o = &sim.organisms[idx];
    if !o.alive
        || o.health <= 0.
        || o.energy >= 0.28
        || o.inv_food > 0
        || o.water_ticks > 0
        || o.tools.get("winter_provisions").is_some_and(|&n| n > 0)
    {
        return;
    }
    let Some(i) = nearest_open_store(sim, o.lineage_id, (o.x as i32, o.y as i32)) else {
        return;
    };
    let store = &mut sim.settlements.buildings[i];
    store.stock -= 1;
    sim.organisms[idx].inv_food = if store.kind == BuildingKind::Bakery {
        LOAF_MEALS
    } else {
        1
    };
}

/// Empty cupboards are served in order of need. A second hungry resident can
/// share a loaf before a household puts the second portion away.
pub(crate) fn ration(sim: &mut Simulation, tribe: &Tribe) {
    // Regular rounds happen only once a day. Never close the line on
    // residents already below the threshold for eating an emergency meal.
    let counters = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| {
            b.owner_lineage.as_deref() == Some(&tribe.lineage)
                && b.is_operational()
                && b.stock > 0
                && matches!(
                    b.kind,
                    BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
                )
        })
        .count()
        .min(4);
    if counters == 0 {
        return;
    }
    let mut line = ration_line(sim, tribe).into_iter().peekable();
    // Reserve one portion per resident for emergencies. A full store can
    // still supply tomorrow's meals before people become hungry.
    let winter = sim.season() == "scarcity";
    let mut spare = if winter {
        stock_of(sim, &tribe.lineage)
            .saturating_add(bread_of(sim, &tribe.lineage).saturating_mul(u32::from(LOAF_MEALS)))
            .saturating_sub(tribe.members.len() as u32)
    } else {
        u32::MAX
    };
    let mut slot = 0;
    while let Some(idx) = line.next() {
        let person = &sim.organisms[idx];
        if person.inv_food > 0 {
            continue;
        }
        if (slot >= RATIONS_PER_PASS * counters && person.energy >= 0.28)
            || (slot >= RATIONS_PER_PASS && person.energy >= 0.45)
            || (person.energy >= 0.55 && spare == 0)
        {
            continue;
        }
        slot += 1;
        let tick = sim.tick_count;
        if (person.energy < 0.55 || spare >= u32::from(LOAF_MEALS)) && take_loaf(sim, &tribe.lineage) {
            spare = spare.saturating_sub(u32::from(LOAF_MEALS));
            sim.organisms[idx].inv_food = LOAF_MEALS;
            sim.organisms[idx].think("eating bread from the bakery", tick);
            // Whoever was already handed a portion this round is served.
            while line.peek().is_some_and(|&next| sim.organisms[next].inv_food > 0) {
                line.next();
            }
            // An adult at the front can hand off a portion when that does
            // not bypass a more urgent claim in the line.
            if line.peek().is_some_and(|&next| {
                let child = &sim.organisms[next];
                let adult = &sim.organisms[idx];
                child.energy < 0.30
                    && child.age_stage() == crate::sim::people::age_stage::AgeStage::Child
                    && child.water_ticks == 0
                    && child.mounted_vehicle.is_none()
                    && (child.x - adult.x).abs().max((child.y - adult.y).abs()) <= 1.
            }) {
                share_loaf(sim, tribe, idx);
            }
            if sim.organisms[idx].inv_food < LOAF_MEALS {
                slot += 1;
                continue;
            }
            let split = line.peek().is_some_and(|&next| {
                let energy = sim.organisms[next].energy;
                energy < 0.28 || (energy < 0.45 && slot < RATIONS_PER_PASS * counters)
            });
            if split {
                slot += 1;
                let next = line.next().unwrap();
                sim.organisms[next].inv_food = 1;
                sim.organisms[next].think("sharing a loaf from the bakery", tick);
            }
            sim.organisms[idx].inv_food = LOAF_MEALS - u8::from(split);
        } else if take_one(sim, &tribe.lineage) {
            spare = spare.saturating_sub(1);
            sim.organisms[idx].inv_food = 1;
            sim.organisms[idx].think("eating from the granary", tick);
        } else {
            break;
        }
    }
}

pub(crate) fn take_loaf(sim: &mut Simulation, lineage: &str) -> bool {
    for b in sim.settlements.buildings.iter_mut() {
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
    // Each oven owns its shelf space. Refill the emptiest neighborhoods
    // first and withdraw only the grain that fits in each batch.
    let mut ovens: Vec<_> = sim
        .settlements
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            b.kind == BuildingKind::Bakery
                && b.is_operational()
                && b.owner_lineage.as_deref() == Some(tribe.lineage.as_str())
                && b.stock < BAKERY_CAP
        })
        .flat_map(|(i, b)| {
            (b.stock..(b.stock + BAKE_GRAIN).min(BAKERY_CAP)).map(move |level| (level, b.id, i))
        })
        .collect();
    ovens.sort_unstable();
    let mut loaves = 0;
    for (_, _, i) in ovens {
        if !take_one(sim, &tribe.lineage) {
            break;
        }
        sim.settlements.buildings[i].stock += 1;
        loaves += 1;
    }
    if before == 0 && loaves > 0 {
        let name = sim
            .tribes
            .lineage_names
            .get(&tribe.lineage)
            .cloned()
            .unwrap_or_else(|| "a tribe".to_string());
        let tick = sim.tick_count;
        crate::sim::nature::world_events::push_event(
            &mut sim.events,
            tick,
            "build",
            &name,
            "the bakery began baking bread from the granary's grain",
        );
    }
}

fn take_one(sim: &mut Simulation, lineage: &str) -> bool {
    for b in sim.settlements.buildings.iter_mut() {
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
        .farming
        .farms()
        .iter()
        .filter(|f| f.owner_lineage == tribe.lineage)
        .count();
    let has = |sim: &Simulation, kind: BuildingKind| {
        sim.settlements
            .buildings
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
        for f in sim.farming.farms() {
            mark(f.x, f.y);
        }
        for b in &sim.settlements.buildings {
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
    let mut tiles: FxHashSet<(i32, i32)> = sim.farming.farms().iter().map(|f| (f.x, f.y)).collect();
    for b in &sim.settlements.buildings {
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
    let id = sim.settlements.next_building_id;
    sim.settlements.next_building_id = id.saturating_add(1);
    let tick = sim.tick_count;
    let mut building = Building::new(id, kind, x, y, Some(tribe.lineage.clone()), tick);
    building.condition = 1.0;
    sim.settlements.buildings.push(building);
    let name = sim
        .tribes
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
    crate::sim::nature::world_events::push_event(&mut sim.events, tick, "build", &name, what);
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
    use crate::sim::settlements::town::{main_town, Zone};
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
        sim.farming.clear_fields();
        sim.settlements.buildings.clear();
        for y in 8..16 {
            for x in 8..24 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.settlements
            .buildings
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
            sim.settlements
                .buildings
                .push(Building::new(1000 + id as u32, BuildingKind::Pen, x, y, None, 0));
            sim.settlements.buildings.push(Building::new(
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
        sim.settlements.buildings.clear();
        sim.settlements.buildings.push(granary(1, "t", 50));
        sim.settlements.buildings.push(granary(2, "t", 0));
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
        sim.settlements.buildings.clear();
        let mut b = granary(1, "t", 0);
        b.condition = 0.4;
        sim.settlements.buildings.push(b);
        assert_eq!(deposit(&mut sim, "t", 10), 10);
        assert!(food_stores(&sim).is_empty());
    }

    #[test]
    fn stores_and_factors_follow_the_buildings_a_tribe_owns() {
        let mut sim = Simulation::new(5_003);
        sim.settlements.buildings.clear();
        sim.settlements.buildings.push(granary(1, "a", 12));
        sim.settlements.buildings.push(granary(2, "b", 7));
        assert_eq!(
            food_stores(&sim),
            vec![("a".to_string(), 12), ("b".to_string(), 7)]
        );
        assert!((yield_factor(&sim, "a") - 1.25).abs() < 1e-6);
        assert!((yield_factor(&sim, "c") - 1.0).abs() < 1e-6);
    }

    #[test]
    fn winter_pickups_use_only_the_surplus_until_someone_is_hungry() {
        let mut sim = Simulation::new(5015);
        sim.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
        sim.settlements.buildings.clear();
        sim.settlements.buildings.push(granary(1, "oak", 5));
        let tribe = Tribe {
            lineage: "oak".into(),
            members: (0..4).collect(),
            dwellings: vec![],
        };
        for &i in &tribe.members {
            let o = &mut sim.organisms[i];
            o.lineage_id = "oak".into();
            o.inv_food = 0;
            o.energy = 0.8;
        }
        ration(&mut sim, &tribe);
        assert_eq!(sim.organisms[0].inv_food, 1);
        assert_eq!(stock_of(&sim, "oak"), 4);
        sim.organisms[3].energy = 0.2;
        ration(&mut sim, &tribe);
        assert_eq!(sim.organisms[3].inv_food, 1);
        assert_eq!(stock_of(&sim, "oak"), 3);
    }

    #[test]
    fn winter_rations_cover_immediate_need_beyond_the_daily_limit() {
        let mut sim = Simulation::new(5014);
        sim.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
        sim.settlements.buildings.clear();
        sim.settlements.buildings.push(granary(1, "oak", 10));
        let tribe = Tribe {
            lineage: "oak".into(),
            members: (0..8).collect(),
            dwellings: vec![],
        };
        for &i in &tribe.members {
            let o = &mut sim.organisms[i];
            o.lineage_id = "oak".into();
            o.inv_food = 0;
            o.energy = 0.2;
        }
        sim.organisms[0].energy = 0.9;
        sim.organisms[1].tools.insert("winter_provisions".into(), 1);
        ration(&mut sim, &tribe);
        assert!(sim.organisms[2..8].iter().all(|o| o.inv_food == 1));
        assert_eq!(sim.organisms[0].inv_food, 0);
        assert_eq!(sim.organisms[1].inv_food, 0);
        assert_eq!(stock_of(&sim, "oak"), 4);
        ration(&mut sim, &tribe);
        assert_eq!(stock_of(&sim, "oak"), 4);
    }

    #[test]
    fn emergency_pickup_requires_local_need_and_debits_only_once() {
        let mut s = Simulation::new(5013);
        s.settlements.buildings.clear();
        s.settlements.buildings.push(granary(1, "oak", 3));
        s.settlements.buildings.push(granary(2, "elm", 3));
        let o = &mut s.organisms[0];
        o.lineage_id = "oak".into();
        o.energy = 0.1;
        o.inv_food = 0;
        o.x = s.settlements.buildings[0].x as f32 + 12.;
        o.y = s.settlements.buildings[0].y as f32;
        emergency_pickup(&mut s, 0);
        assert_eq!(s.organisms[0].inv_food, 0);
        s.organisms[0].x -= 10.;
        s.organisms[0].tools.insert("winter_provisions".into(), 1);
        emergency_pickup(&mut s, 0);
        assert_eq!(s.organisms[0].inv_food, 0);
        s.organisms[0].tools.remove("winter_provisions");
        emergency_pickup(&mut s, 0);
        emergency_pickup(&mut s, 0);
        assert_eq!(s.organisms[0].inv_food, 1);
        assert_eq!(s.settlements.buildings[0].stock, 2);
        assert_eq!(s.settlements.buildings[1].stock, 3);
    }

    #[test]
    fn the_nearby_store_search_picks_the_same_store_as_a_full_scan() {
        // The search as it was before it used the position index.
        fn scan(sim: &Simulation, lineage: &str, (x, y): (i32, i32)) -> Option<usize> {
            sim.settlements
                .buildings
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.stock > 0
                        && matches!(
                            b.kind,
                            BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
                        )
                        && b.owner_lineage.as_deref() == Some(lineage)
                        && b.is_operational()
                })
                .map(|(i, b)| {
                    let (bx, by) = b.closest_footprint_tile(x, y);
                    (i, (bx - x).abs().max((by - y).abs()), b.id)
                })
                .filter(|&(_, d, _)| d <= 6)
                .min_by_key(|&(_, d, id)| (d, id))
                .map(|(i, _, _)| i)
        }
        let mut sim = Simulation::new(5016);
        sim.settlements.buildings.clear();
        // Ids run against list order so ties are settled by id, not position.
        for n in 0..60u32 {
            let kind = [
                BuildingKind::Granary,
                BuildingKind::Warehouse,
                BuildingKind::Bakery,
                BuildingKind::Hut,
            ][n as usize % 4];
            let (x, y) = (100 + (n * 7 % 40) as i32, 100 + (n * 11 % 36) as i32);
            let owner = if n % 5 == 0 { "elm" } else { "oak" };
            let mut b = Building::new(200 - n, kind, x, y, Some(owner.into()), 0);
            b.condition = if n % 9 == 0 { 0. } else { 1. };
            b.stock = u32::from(!n.is_multiple_of(7));
            sim.settlements.buildings.push(b);
        }
        let mut found = 0;
        for x in 90..150 {
            for y in 90..145 {
                let near = nearest_open_store(&sim, "oak".into(), (x, y));
                assert_eq!(near, scan(&sim, "oak", (x, y)), "at {x},{y}");
                found += usize::from(near.is_some());
            }
        }
        assert!(found > 500, "stores were in reach {found} times");
    }

    #[test]
    fn urgent_cases_go_first_without_reordering_ordinary_pickups() {
        let mut sim = Simulation::new(5012);
        let tribe = Tribe {
            lineage: "t".into(),
            members: vec![0, 1, 2, 3],
            dwellings: vec![],
        };
        for i in 0..4 {
            sim.organisms[i].lineage_id = "t".into();
            sim.organisms[i].inv_food = 0;
            sim.organisms[i].energy = [0.9, 0.55, 0.3, 0.1][i];
        }
        assert_eq!(ration_line(&sim, &tribe), vec![3, 2, 0, 1]);
        sim.organisms[3].tools.insert("winter_provisions".into(), 1);
        assert_eq!(ration_line(&sim, &tribe), vec![2, 0, 1]);
    }

    #[test]
    fn a_hungry_member_takes_a_ration_from_the_granary() {
        let mut sim = Simulation::new(5_004);
        sim.settlements.buildings.clear();
        sim.settlements.buildings.push(granary(1, "t", 3));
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
        sim.settlements.buildings.clear();
        sim.farming.clear_fields();
        for dy in -6..=6 {
            for dx in -6..=6 {
                sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
            }
        }
        let mut house = Building::new(1, BuildingKind::Hut, 120, 120, Some("t".to_string()), 0);
        house.condition = 1.0;
        sim.settlements.buildings.push(house);
        for i in 0..2 {
            sim.farming.open_plot(crate::sim::farming::agriculture::Farm {
                id: i + 1,
                x: 130 + i as i32,
                y: 130,
                owner_lineage: "t".to_string(),
                crop: crate::sim::farming::agriculture::CropKind::Wheat,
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
            .settlements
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
        sim.farming.clear_fields();
        sim.settlements.buildings.clear();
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
            .settlements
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
        assert!(dry.settlements.buildings.is_empty());
    }

    #[test]
    fn placing_a_store_advances_the_building_id_counter() {
        let (mut sim, tribe) = tribe_by_a_house(5_205, &[]);
        sim.settlements.next_building_id = 7;
        place_at(&mut sim, &tribe, BuildingKind::Granary, 126, 120);
        place_at(&mut sim, &tribe, BuildingKind::Windmill, 126, 122);
        let ids: Vec<u32> = sim.settlements.buildings.iter().map(|b| b.id).collect();
        assert_eq!(ids, vec![7, 8], "each store takes the next id");
        assert_eq!(
            sim.settlements.next_building_id, 9,
            "and leaves the counter clear of every id it gave out"
        );
    }

    #[test]
    fn a_barn_adds_a_fifth_to_the_harvest_on_top_of_the_granary() {
        let (mut sim, tribe) = tribe_by_a_house(5_203, &[]);
        sim.settlements.buildings.push(granary(1, &tribe.lineage, 0));
        assert_eq!(yield_factor(&sim, &tribe.lineage), 1.25);
        let mut barn = Building::new(2, BuildingKind::Barn, 130, 130, Some(tribe.lineage.clone()), 0);
        barn.condition = 1.0;
        sim.settlements.buildings.push(barn);
        assert!((yield_factor(&sim, &tribe.lineage) - 1.45).abs() < 1e-6);
    }

    #[test]
    fn a_medieval_farming_village_with_a_watermill_still_gets_a_windmill() {
        let (mut sim, tribe) = tribe_by_a_house(5_204, &[(124, 120), (124, 121)]);
        sim.settlements.buildings.push(granary(1, &tribe.lineage, 0));
        for i in 0..MILL_MIN_PLOTS as u32 {
            sim.farming.open_plot(crate::sim::farming::agriculture::Farm {
                id: i + 1,
                x: 116 + i as i32,
                y: 116,
                owner_lineage: tribe.lineage.clone(),
                crop: crate::sim::farming::agriculture::CropKind::Wheat,
                planted_tick: 0,
                ready_tick: 100,
                harvested: false,
                prepared: false,
                season_timed: false,
                withered: false,
            });
        }
        // The Iron-age watermill comes first, on the river bank.
        sim.tribes
            .lineage_eras
            .insert(tribe.lineage.clone().into(), Era::Iron);
        build_stores(&mut sim, &tribe);
        assert!(owns(&sim, &tribe.lineage, BuildingKind::Watermill));
        assert!(!owns(&sim, &tribe.lineage, BuildingKind::Windmill));
        // The Medieval era brings the windmill beside it, and each mill adds its own half.
        sim.tribes
            .lineage_eras
            .insert(tribe.lineage.clone().into(), Era::Medieval);
        build_stores(&mut sim, &tribe);
        assert!(owns(&sim, &tribe.lineage, BuildingKind::Windmill));
        assert!((yield_factor(&sim, &tribe.lineage) - 2.25).abs() < 1e-6);
        build_stores(&mut sim, &tribe);
        let mills = sim
            .settlements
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
    use crate::sim::tribes::eras::Era;
    use crate::world::tiles::Tile;

    /// A farming tribe with a house, a granary holding `grain`, and optionally a bakery and a mill.
    fn village(seed: u64, grain: u32, bakery: bool, mill: Option<BuildingKind>) -> (Simulation, Tribe) {
        let mut sim = Simulation::new(seed);
        let lineage = sim.organisms[0].lineage_id;
        for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
            o.knowledge.discoveries_mut().insert("agriculture".to_string());
            o.inv_food = 0;
        }
        sim.tribes
            .lineage_eras
            .insert(lineage.to_string().into(), Era::Medieval);
        for dy in -6..=6 {
            for dx in -6..=6 {
                sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
            }
        }
        sim.farming.clear_fields();
        sim.settlements.buildings.clear();
        let mut house = Building::new(900, BuildingKind::House, 120, 120, Some(lineage.to_string()), 0);
        house.condition = 1.0;
        sim.settlements.buildings.push(house);
        let mut granary = Building::new(901, BuildingKind::Granary, 121, 121, Some(lineage.to_string()), 0);
        granary.condition = 1.0;
        granary.stock = grain;
        sim.settlements.buildings.push(granary);
        if bakery {
            let mut oven = Building::new(902, BuildingKind::Bakery, 117, 117, Some(lineage.to_string()), 0);
            oven.condition = 1.0;
            sim.settlements.buildings.push(oven);
        }
        if let Some(kind) = mill {
            let mut m = Building::new(903, kind, 117, 121, Some(lineage.to_string()), 0);
            m.condition = 1.0;
            sim.settlements.buildings.push(m);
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
        sim.settlements
            .buildings
            .iter()
            .find(|b| b.kind == BuildingKind::Granary)
            .map_or(0, |b| b.stock)
    }

    fn loaves(sim: &Simulation) -> u32 {
        sim.settlements
            .buildings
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
    fn empty_bakery_gets_grain_even_if_another_shelf_is_full() {
        let (mut sim, tribe) = village(7501, 3, true, Some(BuildingKind::Windmill));
        sim.settlements
            .buildings
            .iter_mut()
            .find(|b| b.kind == BuildingKind::Bakery)
            .unwrap()
            .stock = BAKERY_CAP;
        for id in [950, 951] {
            let mut oven = Building::new(id, BuildingKind::Bakery, 125, 120, Some(tribe.lineage.clone()), 0);
            oven.condition = 1.;
            sim.settlements.buildings.push(oven);
        }
        bake(&mut sim, &tribe);
        assert_eq!(bread_of(&sim, &tribe.lineage), BAKERY_CAP + 3);
        assert_eq!(grain(&sim), 0);
        assert!(sim
            .settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Bakery)
            .all(|b| b.stock <= BAKERY_CAP));
    }

    #[test]
    fn two_empty_bakeries_share_the_last_batch() {
        let (mut sim, tribe) = village(7503, 2, true, Some(BuildingKind::Windmill));
        let mut oven = Building::new(
            952,
            BuildingKind::Bakery,
            125,
            120,
            Some(tribe.lineage.clone()),
            0,
        );
        oven.condition = 1.;
        sim.settlements.buildings.push(oven);
        bake(&mut sim, &tribe);
        assert_eq!(grain(&sim), 0);
        assert_eq!(loaves(&sim), 1);
        assert_eq!(sim.settlements.buildings.last().unwrap().stock, 1);
    }

    #[test]
    fn split_loaves_count_each_guest_against_the_counter_limit() {
        let (mut sim, mut tribe) = village(7504, 0, true, None);
        sim.settlements
            .buildings
            .iter_mut()
            .find(|b| b.kind == BuildingKind::Bakery)
            .unwrap()
            .stock = 4;
        tribe.members = (0..6).collect();
        for &i in &tribe.members {
            let o = &mut sim.organisms[i];
            o.lineage_id = tribe.lineage.as_str().into();
            o.energy = 0.35;
            o.inv_food = 0;
            o.tools.clear();
        }
        ration(&mut sim, &tribe);
        assert_eq!(loaves(&sim), 2);
        assert_eq!(
            tribe
                .members
                .iter()
                .filter(|&&i| sim.organisms[i].inv_food == 1)
                .count(),
            4
        );
    }

    #[test]
    fn one_loaf_reaches_two_hungry_people_before_a_well_fed_neighbor() {
        let (mut sim, mut tribe) = village(7502, 0, true, None);
        sim.settlements
            .buildings
            .iter_mut()
            .find(|b| b.kind == BuildingKind::Bakery)
            .unwrap()
            .stock = 1;
        tribe.members = vec![0, 1, 2, 3];
        for (i, energy) in [0.9, 0.3, 0.1, 0.05].into_iter().enumerate() {
            let o = &mut sim.organisms[i];
            o.lineage_id = tribe.lineage.as_str().into();
            o.energy = energy;
            o.inv_food = 0;
        }
        sim.organisms[3].tools.insert("winter_provisions".into(), 1);
        ration(&mut sim, &tribe);
        assert_eq!(
            tribe
                .members
                .iter()
                .map(|&i| sim.organisms[i].inv_food)
                .collect::<Vec<_>>(),
            [0, 1, 1, 0]
        );
        assert_eq!(bread_of(&sim, &tribe.lineage), 0);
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
            o.energy = [0.05, 0.15, 0.15, 0.4][i];
            o.tools.clear();
        }
        let parent = sim.organisms[0].id.to_string();
        sim.organisms[2].father_id = Some(parent.clone());
        sim.settlements.buildings[2].stock = 1;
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
        sim.settlements.buildings[2].stock = 1;
        tribe.members = vec![0, 2];
        ration(&mut sim, &tribe);
        assert_eq!(loaves(&sim), 1);
    }

    #[test]
    fn a_child_holding_a_shared_portion_is_not_served_again_over_it() {
        let (mut sim, mut tribe) = village(7505, 0, true, None);
        tribe.members = vec![0, 1, 2];
        for (i, o) in sim.organisms.iter_mut().take(3).enumerate() {
            o.lineage_id = tribe.lineage.clone().into();
            o.age = if i == 0 { 5000 } else { 1500 };
            o.max_age = 10000;
            o.x = 120.;
            o.y = 120.;
            o.wealth = 0;
            o.inv_food = 0;
            o.tools.clear();
            // Equally urgent in the line, but the second child is hungrier: the
            // adult's spare portion goes past the first child to the second.
            o.energy = [0.05, 0.18, 0.16][i];
        }
        sim.settlements.buildings[2].stock = 2;
        ration(&mut sim, &tribe);
        assert_eq!(loaves(&sim), 0);
        assert_eq!(
            sim.organisms[..3].iter().map(|o| o.inv_food).collect::<Vec<_>>(),
            [1, 2, 1],
            "two loaves are four meals"
        );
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
            o.energy = [0.05, 0.22, 0.12, 0.08][i];
        }
        sim.organisms[1].parent_id = sim.organisms[0].id.to_string();
        sim.organisms[3].give_tool("winter_provisions");
        sim.settlements.buildings[2].stock = 1;
        ration(&mut sim, &tribe);
        assert_eq!(
            sim.organisms[..4].iter().map(|o| o.inv_food).collect::<Vec<_>>(),
            [1, 0, 1, 0]
        );
    }

    #[test]
    fn a_loaf_feeds_two_meals_so_a_hungry_person_takes_bread_before_grain() {
        let (mut sim, tribe) = village(7_003, 10, true, Some(BuildingKind::Watermill));
        sim.settlements.buildings.iter_mut().for_each(|b| {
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
        sim.settlements
            .buildings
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
        sim.settlements.buildings.iter_mut().for_each(|b| {
            if b.kind == BuildingKind::Bakery {
                b.stock = BAKERY_CAP;
            }
        });
        bake(&mut sim, &tribe);
        assert_eq!(grain(&sim), 10);
        assert_eq!(loaves(&sim), BAKERY_CAP);
    }
}
