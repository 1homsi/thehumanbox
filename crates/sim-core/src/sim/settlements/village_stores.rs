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

use super::ports::*;

use super::buildings::{Building, BuildingKind};
use crate::hashing::FxHashSet;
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
pub(crate) fn stock_of(world: &impl World, lineage: &str) -> u32 {
    world
        .settlements()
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
pub(crate) fn bread_of(world: &impl World, lineage: &str) -> u32 {
    world
        .settlements()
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
pub(crate) fn bread_stores(world: &impl World) -> Vec<(String, u32)> {
    let mut by_tribe: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for b in world.settlements().buildings.iter() {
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
pub(crate) fn food_stores(world: &impl World) -> Vec<(String, u32)> {
    let mut by_tribe: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for b in world.settlements().buildings.iter() {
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
pub(crate) fn owns(world: &impl World, lineage: &str, kind: BuildingKind) -> bool {
    world
        .settlements()
        .buildings
        .iter()
        .any(|b| b.kind == kind && b.is_operational() && b.owner_lineage.as_deref() == Some(lineage))
}

/// Buildings that add a little food of their own: grain kept from spoiling, fish ponds, mushrooms, pigeons, beds
/// under glass and the better seed a biolab breeds.
const FOOD_WORKS: [BuildingKind; 6] = [
    BuildingKind::Silo,
    BuildingKind::Aquaculture,
    BuildingKind::MushroomFarm,
    BuildingKind::Dovecote,
    BuildingKind::Greenhouse,
    BuildingKind::Greenhouse2,
];

/// The factor a tribe's harvest is multiplied by: a granary adds a quarter, a barn a fifth
/// (fodder and tools), and each mill half again: a watermill and a windmill grind separately. A plain mill, worked
/// by hand or beast, does half as much as those. Each kind of food works beside them adds a twentieth.
pub(crate) fn yield_factor(world: &impl World, lineage: &str) -> f32 {
    let mut factor = 1.0;
    if owns(world, lineage, BuildingKind::Granary) {
        factor += 0.25;
    }
    if owns(world, lineage, BuildingKind::Barn) {
        factor += 0.2;
    }
    if owns(world, lineage, BuildingKind::Windmill) {
        factor += 0.5;
    }
    if owns(world, lineage, BuildingKind::Watermill) {
        factor += 0.5;
    }
    if owns(world, lineage, BuildingKind::Mill) {
        factor += 0.25;
    }
    for kind in FOOD_WORKS {
        if owns(world, lineage, kind) {
            factor += 0.05;
        }
    }
    factor
}

/// Puts grain into the tribe's granaries, the first with room first. Returns the grain
/// that did not fit.
pub(crate) fn deposit(world: &mut impl World, lineage: &str, mut grain: u32) -> u32 {
    for b in world.settlements_mut().buildings.iter_mut() {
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
fn share_loaf(world: &mut impl World, tribe: &Tribe, giver: usize) {
    let adult = &world.people()[giver];
    if !adult.can_teach() || adult.water_ticks() > 0 || adult.riding() {
        return;
    }
    let child = tribe
        .members
        .iter()
        .copied()
        .filter(|&i| {
            let o = &world.people()[i];
            o.alive()
                && o.is_child()
                && o.energy() < 0.30
                && o.inv_food() == 0
                && !o.has_tool("winter_provisions")
                && o.water_ticks() == 0
                && !o.riding()
                && (o.x() - adult.x()).abs().max((o.y() - adult.y()).abs()) <= 1.
        })
        .min_by(|&a, &b| {
            let own = |i: usize| {
                let o = &world.people()[i];
                o.child_of(adult.id())
            };
            world.people()[a]
                .energy()
                .total_cmp(&world.people()[b].energy())
                .then_with(|| own(b).cmp(&own(a)))
                .then(a.cmp(&b))
        });
    let Some(i) = child else {
        return;
    };
    let tick = world.now();
    let id = adult.id().to_string();
    let name = adult.name().to_owned();
    world.people_mut()[giver].take_food(1);
    world.people_mut()[giver].think("sharing my bread ration", tick);
    let recipient = &mut world.people_mut()[i];
    recipient.add_food(1);
    recipient.trust_more(&id, 0.05);
    recipient.log_life_rel(
        tick,
        "gift",
        format!("{name} shared a loaf with me"),
        Some(id),
        Some(name),
    );
    recipient.think("saving my half of the loaf", tick);
    world.count_gift();
}

fn ration_line(world: &impl World, tribe: &Tribe) -> Vec<usize> {
    let mut line: Vec<_> = tribe
        .members
        .iter()
        .copied()
        .filter(|&i| {
            let o = &world.people()[i];
            o.alive() && o.lineage_id().as_str() == tribe.lineage && o.inv_food() == 0 && o.provisions() == 0
        })
        .collect();
    let priority = |i: usize| {
        let o = &world.people()[i];
        let vulnerable = o.health() < 0.5 || o.infection() > 0.3 || !o.grown();
        // Keep the existing queue order for ordinary restocking.
        if o.energy() < 0.45 {
            (false, (o.energy() * 20.) as u32, !vulnerable, o.wealth())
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
fn nearest_open_store(world: &impl World, lineage: crate::intern::Sym, at: (i32, i32)) -> Option<usize> {
    let (x, y) = at;
    let mut best: Option<(i32, u32, usize)> = None;
    world
        .settlements()
        .buildings
        .visit_near(x, y, PICKUP_REACH, |i, b| {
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
pub(crate) fn emergency_pickup(world: &mut impl World, idx: usize) {
    let o = &world.people()[idx];
    if !o.alive()
        || o.health() <= 0.
        || o.energy() >= 0.28
        || o.inv_food() > 0
        || o.water_ticks() > 0
        || o.provisions() > 0
    {
        return;
    }
    let Some(i) = nearest_open_store(world, o.lineage_id(), (o.x() as i32, o.y() as i32)) else {
        return;
    };
    let store = &mut world.settlements_mut().buildings[i];
    store.stock -= 1;
    let meals = if store.kind == BuildingKind::Bakery {
        LOAF_MEALS
    } else {
        1
    };
    world.people_mut()[idx].hold_food(meals);
}

/// Empty cupboards are served in order of need. A second hungry resident can
/// share a loaf before a household puts the second portion away.
pub(crate) fn ration(world: &mut impl World, tribe: &Tribe) {
    // Regular rounds happen only once a day. Never close the line on
    // residents already below the threshold for eating an emergency meal.
    let counters = world
        .settlements()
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
    let mut line = ration_line(world, tribe).into_iter().peekable();
    // Reserve one portion per resident for emergencies. A full store can
    // still supply tomorrow's meals before people become hungry.
    let winter = world.scarce_season();
    let mut spare = if winter {
        stock_of(world, &tribe.lineage)
            .saturating_add(bread_of(world, &tribe.lineage).saturating_mul(u32::from(LOAF_MEALS)))
            .saturating_sub(tribe.members.len() as u32)
    } else {
        u32::MAX
    };
    let mut slot = 0;
    while let Some(idx) = line.next() {
        let person = &world.people()[idx];
        if person.inv_food() > 0 {
            continue;
        }
        if (slot >= RATIONS_PER_PASS * counters && person.energy() >= 0.28)
            || (slot >= RATIONS_PER_PASS && person.energy() >= 0.45)
            || (person.energy() >= 0.55 && spare == 0)
        {
            continue;
        }
        slot += 1;
        let tick = world.now();
        if (person.energy() < 0.55 || spare >= u32::from(LOAF_MEALS)) && take_loaf(world, &tribe.lineage) {
            spare = spare.saturating_sub(u32::from(LOAF_MEALS));
            world.people_mut()[idx].hold_food(LOAF_MEALS);
            world.people_mut()[idx].think("eating bread from the bakery", tick);
            // Whoever was already handed a portion this round is served.
            while line
                .peek()
                .is_some_and(|&next| world.people()[next].inv_food() > 0)
            {
                line.next();
            }
            // An adult at the front can hand off a portion when that does
            // not bypass a more urgent claim in the line.
            if line.peek().is_some_and(|&next| {
                let child = &world.people()[next];
                let adult = &world.people()[idx];
                child.energy() < 0.30
                    && child.is_child()
                    && child.water_ticks() == 0
                    && !child.riding()
                    && (child.x() - adult.x()).abs().max((child.y() - adult.y()).abs()) <= 1.
            }) {
                share_loaf(world, tribe, idx);
            }
            if world.people()[idx].inv_food() < LOAF_MEALS {
                slot += 1;
                continue;
            }
            let split = line.peek().is_some_and(|&next| {
                let energy = world.people()[next].energy();
                energy < 0.28 || (energy < 0.45 && slot < RATIONS_PER_PASS * counters)
            });
            if split {
                slot += 1;
                let next = line.next().unwrap();
                world.people_mut()[next].hold_food(1);
                world.people_mut()[next].think("sharing a loaf from the bakery", tick);
            }
            world.people_mut()[idx].hold_food(LOAF_MEALS - u8::from(split));
        } else if take_one(world, &tribe.lineage) {
            spare = spare.saturating_sub(1);
            world.people_mut()[idx].hold_food(1);
            world.people_mut()[idx].think("eating from the granary", tick);
        } else {
            break;
        }
    }
}

pub(crate) fn take_loaf(world: &mut impl World, lineage: &str) -> bool {
    for b in world.settlements_mut().buildings.iter_mut() {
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

/// A bakery bakes the tribe's grain into loaves, once it has a mill of any kind to grind for
/// it. Two measures of grain become two loaves, kept by the bakery up to its cap.
pub(crate) fn bake(world: &mut impl World, tribe: &Tribe) {
    let milled = owns(world, &tribe.lineage, BuildingKind::Windmill)
        || owns(world, &tribe.lineage, BuildingKind::Watermill)
        || owns(world, &tribe.lineage, BuildingKind::Mill);
    if !milled
        || !owns(world, &tribe.lineage, BuildingKind::Bakery)
        || stock_of(world, &tribe.lineage) < BAKE_GRAIN
    {
        return;
    }
    let before = bread_of(world, &tribe.lineage);
    // Each oven owns its shelf space. Refill the emptiest neighborhoods
    // first and withdraw only the grain that fits in each batch.
    let mut ovens: Vec<_> = world
        .settlements()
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
        if !take_one(world, &tribe.lineage) {
            break;
        }
        world.settlements_mut().buildings[i].stock += 1;
        loaves += 1;
    }
    if before == 0 && loaves > 0 {
        let name = world.tribe_name(&tribe.lineage, "a tribe");
        world.event(
            "build",
            &name,
            "the bakery began baking bread from the granary's grain",
        );
    }
}

fn take_one(world: &mut impl World, lineage: &str) -> bool {
    for b in world.settlements_mut().buildings.iter_mut() {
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
pub(crate) fn build_stores<W: World>(world: &mut W, tribe: &Tribe) {
    let plots = world.fields_of(&tribe.lineage);
    let has = |world: &W, kind: BuildingKind| {
        world
            .settlements()
            .buildings
            .iter()
            .any(|b| b.kind == kind && b.owner_lineage.as_deref() == Some(tribe.lineage.as_str()))
    };
    if plots >= GRANARY_MIN_PLOTS && !has(world, BuildingKind::Granary) {
        place(world, tribe, BuildingKind::Granary);
    }
    if has(world, BuildingKind::Granary)
        && world.herd(&tribe.lineage) >= BARN_MIN_HEAD
        && !has(world, BuildingKind::Barn)
    {
        place(world, tribe, BuildingKind::Barn);
    }
    let era = world.age(&tribe.lineage);
    if plots >= WATERMILL_MIN_PLOTS
        && era >= Age::Iron
        && has(world, BuildingKind::Granary)
        && !has(world, BuildingKind::Windmill)
        && !has(world, BuildingKind::Watermill)
        && place_watermill(world, tribe)
    {
        return;
    }
    // A windmill comes once the Medieval era does, beside a watermill too: a river village that
    // built its watermill in the Iron age still grinds with a windmill (each mill adds its own share).
    if plots >= MILL_MIN_PLOTS
        && era >= Age::Medieval
        && has(world, BuildingKind::Granary)
        && !has(world, BuildingKind::Windmill)
    {
        place(world, tribe, BuildingKind::Windmill);
    }
}

/// Builds a watermill on a river bank near the houses. False when no bank is near enough.
fn place_watermill(world: &mut impl World, tribe: &Tribe) -> bool {
    let occupied = OccupiedMap::of(world);
    let Some((x, y)) = water_site(world, &tribe.dwellings, &occupied) else {
        return false;
    };
    place_at(world, tribe, BuildingKind::Watermill, x, y);
    true
}

/// Every tile a field or a building covers. A 2x2 pen or barn takes all four of its tiles, so a
/// new building cannot stand over a neighbour's footprint (its sheep graze there).
pub(crate) struct OccupiedMap {
    inside: Vec<u64>,
    outside: FxHashSet<(i32, i32)>,
}

impl OccupiedMap {
    pub(crate) fn of(world: &impl World) -> Self {
        let mut map = OccupiedMap {
            inside: vec![0; (WIDTH * HEIGHT).div_ceil(64)],
            outside: FxHashSet::default(),
        };
        let mut mark = |x: i32, y: i32| {
            if Map::in_bounds(x, y) {
                let i = Map::idx(x, y);
                map.inside[i / 64] |= 1 << (i % 64);
            } else {
                map.outside.insert((x, y));
            }
        };
        for (x, y) in world.fields() {
            mark(x, y);
        }
        for b in &world.settlements().buildings {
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
        if Map::in_bounds(x, y) {
            let i = Map::idx(x, y);
            self.inside[i / 64] |= 1 << (i % 64);
        } else {
            self.outside.insert((x, y));
        }
    }

    #[inline]
    pub(crate) fn contains(&self, x: i32, y: i32) -> bool {
        if Map::in_bounds(x, y) {
            let i = Map::idx(x, y);
            self.inside[i / 64] & (1 << (i % 64)) != 0
        } else {
            self.outside.contains(&(x, y))
        }
    }
}

#[cfg(test)]
pub(crate) fn occupied_tiles(world: &impl World) -> FxHashSet<(i32, i32)> {
    let mut tiles: FxHashSet<(i32, i32)> = world.fields().collect();
    for b in &world.settlements().buildings {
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
pub(crate) fn fits(world: &impl World, x: i32, y: i32, kind: BuildingKind, occupied: &OccupiedMap) -> bool {
    let (fw, fh) = kind.footprint();
    (0..fh as i32).all(|dy| (0..fw as i32).all(|dx| open_grass(world, x + dx, y + dy, occupied)))
}

pub(crate) fn place(world: &mut impl World, tribe: &Tribe, kind: BuildingKind) {
    let occupied = OccupiedMap::of(world);
    let Some((x, y)) = edge_site(world, &tribe.lineage, kind, &occupied)
        .or_else(|| site(world, &tribe.dwellings, kind, &occupied))
    else {
        return;
    };
    place_at(world, tribe, kind, x, y);
}

fn place_at(world: &mut impl World, tribe: &Tribe, kind: BuildingKind, x: i32, y: i32) {
    let id = world.settlements().next_building_id;
    world.settlements_mut().next_building_id = id.saturating_add(1);
    let tick = world.now();
    let mut building = Building::new(id, kind, x, y, Some(tribe.lineage.clone()), tick);
    building.condition = 1.0;
    world.settlements_mut().buildings.push(building);
    let name = world.tribe_name(&tribe.lineage, "a tribe");
    let what = match kind {
        BuildingKind::Granary => "built a granary beside the houses to keep the harvest dry",
        BuildingKind::Pen => "fenced a pasture beside the houses for the wild animals",
        BuildingKind::Barn => "raised a barn for the fodder, the tools and the herd",
        BuildingKind::Watermill => "built a watermill on the river bank to grind the grain",
        _ => "raised a windmill to grind the grain",
    };
    world.event("build", &name, what);
}

/// The first open grass tile 2 to `WATER_REACH` tiles from a house that has water within two
/// tiles: a river bank for a watermill.
fn water_site(world: &impl World, dwellings: &[(i32, i32)], occupied: &OccupiedMap) -> Option<(i32, i32)> {
    let (near, far) = (BUILD_REACH.0, WATER_REACH);
    for &(hx, hy) in dwellings {
        for reach in near..=far {
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    if dx.abs().max(dy.abs()) != reach {
                        continue;
                    }
                    let (x, y) = (hx + dx, hy + dy);
                    if fits(world, x, y, BuildingKind::Watermill, occupied) && water_within(world, x, y, 2) {
                        return Some((x, y));
                    }
                }
            }
        }
    }
    None
}

fn water_within(world: &impl World, x: i32, y: i32, reach: i32) -> bool {
    (-reach..=reach).any(|dy| (-reach..=reach).any(|dx| world.tile(x + dx, y + dy) == Tile::Water))
}

/// True for open grass that is not a road and not taken by a field or a building.
fn open_grass(world: &impl World, x: i32, y: i32, occupied: &OccupiedMap) -> bool {
    x >= 0
        && y >= 0
        && (x as usize) < WIDTH
        && (y as usize) < HEIGHT
        && !occupied.contains(x, y)
        && matches!(world.tile(x, y), Tile::Grass)
        && world.road_at(x, y) == ROAD_NONE
}

fn edge_site(
    world: &impl World,
    lineage: &str,
    kind: BuildingKind,
    occupied: &OccupiedMap,
) -> Option<(i32, i32)> {
    use super::town::{main_town, Zone};
    let [cx, cy] = main_town(world, lineage)?.center;
    let (lo, _) = Zone::Edge.ring()?;
    for reach in lo..=lo + 6 {
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                if dx.abs().max(dy.abs()) != reach {
                    continue;
                }
                if fits(world, cx + dx, cy + dy, kind, occupied) {
                    return Some((cx + dx, cy + dy));
                }
            }
        }
    }
    None
}

/// The first open grass tile 2 to 4 tiles from a house, off the roads and off the fields.
fn site(
    world: &impl World,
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
                    if fits(world, x, y, kind, occupied) {
                        return Some((x, y));
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "village_stores_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "village_stores_bread_tests.rs"]
mod bread_tests;
