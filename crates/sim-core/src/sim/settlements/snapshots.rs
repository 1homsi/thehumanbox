use super::ports::*;
use crate::hashing::FxHashMap as HashMap;
use std::collections::BTreeMap;

use super::buildings::BuildingFunction;

pub const TIER_NAMES: [&str; 6] = ["wilderness", "camp", "hamlet", "village", "town", "city"];

// A settlement must satisfy all three dimensions. Population alone cannot
// turn an unhoused crowd into a city, and one oversized structure cannot turn
// a nearly empty lineage into one either.
const POPULATION_REQUIREMENTS: [usize; 6] = [0, 1, 4, 8, 15, 25];
const BUILDING_REQUIREMENTS: [usize; 6] = [0, 1, 2, 4, 8, 12];
const SCORE_REQUIREMENTS: [u32; 6] = [0, 8, 24, 56, 120, 240];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementSnapshot {
    pub lineage_id: String,
    pub name: String,
    pub tier: u8,
    pub tier_name: &'static str,
    pub center: [i32; 2],
    pub population: usize,
    pub building_count: usize,
    /// Raw capacity across all completed, functional buildings.
    pub capacity: u32,
    /// Population plus category-weighted capacity and a modest building-count
    /// contribution. Housing is weighted most strongly; civic and industry
    /// capacity are the next strongest foundations of durable settlement.
    pub score: u32,
}

#[derive(Default)]
struct SettlementAccumulator {
    population: usize,
    building_count: usize,
    capacity: u32,
    weighted_capacity: u32,
    x_sum: f64,
    y_sum: f64,
    center_weight: u32,
    /// Where the tribe actually is: its buildings' middles, or its people on dry land while it has none.
    anchors: Vec<[i32; 2]>,
    /// Its people's dry-land tiles, used as anchors only when it has no buildings.
    resident_tiles: Vec<[i32; 2]>,
}

fn capacity_weight(function: BuildingFunction) -> u32 {
    match function {
        BuildingFunction::Housing => 3,
        BuildingFunction::Civic | BuildingFunction::Industry => 2,
        _ => 1,
    }
}

fn tier_for(population: usize, building_count: usize, score: u32) -> u8 {
    let mut tier = 0u8;
    for candidate in 1..TIER_NAMES.len() {
        if population >= POPULATION_REQUIREMENTS[candidate]
            && building_count >= BUILDING_REQUIREMENTS[candidate]
            && score >= SCORE_REQUIREMENTS[candidate]
        {
            tier = candidate as u8;
        }
    }
    tier
}

/// Build one deterministic, authoritative census from current residents and
/// operational lineage-owned buildings. Decorative props, unfinished sites,
/// unowned buildings, and structures belonging to extinct lineages contribute
/// nothing. BTreeMap keeps wire ordering stable across runs and save reloads.
pub(crate) fn snapshots(world: &impl World) -> Vec<SettlementSnapshot> {
    let mut by_lineage: BTreeMap<crate::intern::Sym, SettlementAccumulator> = BTreeMap::new();

    for resident in world.people().iter().filter(|org| org.alive()) {
        let entry = by_lineage.entry(resident.lineage_id()).or_default();
        entry.population += 1;
        // Residents anchor the center more strongly than a single small
        // building, while major completed buildings still pull it toward the
        // physical settlement below.
        entry.x_sum += f64::from(resident.x()) * 2.0;
        entry.y_sum += f64::from(resident.y()) * 2.0;
        entry.center_weight += 2;
        let at = [resident.x() as i32, resident.y() as i32];
        if !matches!(
            world.tile(at[0], at[1]),
            crate::world::tiles::Tile::Water | crate::world::tiles::Tile::Void
        ) {
            entry.resident_tiles.push(at);
        }
    }

    for building in world
        .settlements()
        .buildings
        .iter()
        .filter(|building| building.is_operational())
    {
        let Some(lineage_id) = building.owner_lineage else {
            continue;
        };
        let Some(entry) = by_lineage.get_mut(&lineage_id) else {
            // A dead lineage's ruins remain world history, not a live
            // settlement or a stale client/sidebar entry.
            continue;
        };
        let capacity = u32::from(building.kind.capacity());
        entry.building_count += 1;
        entry.capacity = entry.capacity.saturating_add(capacity);
        entry.weighted_capacity = entry
            .weighted_capacity
            .saturating_add(capacity.saturating_mul(capacity_weight(building.function())));

        let (width, height) = building.footprint();
        let center_x = building.x as f64 + (f64::from(width) - 1.0) * 0.5;
        let center_y = building.y as f64 + (f64::from(height) - 1.0) * 0.5;
        let building_weight = 1 + capacity.div_ceil(4).min(8);
        entry.x_sum += center_x * f64::from(building_weight);
        entry.y_sum += center_y * f64::from(building_weight);
        entry.center_weight += building_weight;
        entry
            .anchors
            .push([center_x.floor() as i32, center_y.floor() as i32]);
    }
    for entry in by_lineage.values_mut() {
        if entry.anchors.is_empty() {
            entry.anchors = std::mem::take(&mut entry.resident_tiles);
        }
    }

    by_lineage
        .into_iter()
        .map(|(lineage_id, entry)| {
            let score = (entry.population as u32)
                .saturating_mul(2)
                .saturating_add(entry.weighted_capacity)
                .saturating_add((entry.building_count as u32).saturating_mul(2));
            let tier = tier_for(entry.population, entry.building_count, score);
            let center = if entry.center_weight == 0 {
                [0, 0]
            } else {
                let mean = [
                    (entry.x_sum / f64::from(entry.center_weight)).round() as i32,
                    (entry.y_sum / f64::from(entry.center_weight)).round() as i32,
                ];
                // The weighted mean of a tribe spread over two islands lies in the sea between them, where its
                // name hung over open water and its roads set out from. The centre is the tribe's own place
                // nearest that mean: one of its buildings, or with none, one of its people on dry land.
                entry
                    .anchors
                    .iter()
                    .min_by_key(|&&[x, y]| ((x - mean[0]).abs().max((y - mean[1]).abs()), x, y))
                    .copied()
                    .unwrap_or(mean)
            };
            let name = world.tribe_name(&lineage_id, &lineage_id);
            SettlementSnapshot {
                lineage_id: lineage_id.to_string(),
                name,
                tier,
                tier_name: TIER_NAMES[tier as usize],
                center,
                population: entry.population,
                building_count: entry.building_count,
                capacity: entry.capacity,
                score,
            }
        })
        .collect()
}

/// `snapshots`, taken once per tick and shared: the trade checks ask for the settlements once for every
/// person and each neighbour from another tribe, and building them walks every person and building.
/// Within a tick they describe the world as the first asker found it.
pub(crate) fn at_town_centres(
    world: &impl World,
    mut snapshots: Vec<SettlementSnapshot>,
) -> Vec<SettlementSnapshot> {
    for s in &mut snapshots {
        if let Some(town) = super::town::main_town(world, &s.lineage_id) {
            s.center = town.center;
        }
    }
    snapshots
}

pub(crate) fn snapshots_this_tick(world: &impl World) -> std::sync::Arc<Vec<SettlementSnapshot>> {
    let mut cache = world
        .settlements()
        .settlement_snapshots
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((tick, snapshots)) = cache.as_ref() {
        if *tick == world.now() {
            return snapshots.clone();
        }
    }
    let fresh = std::sync::Arc::new(snapshots(world));
    *cache = Some((world.now(), fresh.clone()));
    fresh
}

pub(crate) fn rebuild_tiers(world: &mut impl World) {
    world.settlements_mut().settlement_tiers = snapshots(world)
        .into_iter()
        .map(|settlement| (settlement.lineage_id, settlement.tier))
        .collect();
}

/// Reconcile the persisted tier cache with the authoritative census and emit
/// transition events. Replacing the map, rather than mutating only rows seen in
/// this pass, is what removes extinct and imported stale lineages.
pub(crate) fn tick(world: &mut impl World) {
    let settlements = snapshots(world);
    let previous = std::mem::take(&mut world.settlements_mut().settlement_tiers);
    let next: HashMap<String, u8> = settlements
        .iter()
        .map(|settlement| (settlement.lineage_id.clone(), settlement.tier))
        .collect();

    for settlement in &settlements {
        let old_tier = previous.get(&settlement.lineage_id).copied().unwrap_or(0);
        if settlement.tier > old_tier {
            let message = format!(
                "{}'s settlement grew from {} to {}",
                settlement.name,
                TIER_NAMES[usize::from(old_tier.min((TIER_NAMES.len() - 1) as u8))],
                settlement.tier_name
            );
            world.event("build", &settlement.name, &message);
        } else if settlement.tier < old_tier {
            let message = format!(
                "{}'s settlement declined from {} to {} after losing residents or buildings",
                settlement.name,
                TIER_NAMES[usize::from(old_tier.min((TIER_NAMES.len() - 1) as u8))],
                settlement.tier_name
            );
            world.event("build", &settlement.name, &message);
        }
    }

    let mut abandoned: Vec<(String, u8)> = previous
        .into_iter()
        .filter(|(lineage_id, tier)| *tier > 0 && !next.contains_key(lineage_id))
        .collect();
    abandoned.sort_by(|a, b| a.0.cmp(&b.0));
    for (lineage_id, old_tier) in abandoned {
        let name = world.tribe_name(&lineage_id, &lineage_id);
        let message = format!(
            "{}'s {} was abandoned after its last residents disappeared",
            name,
            TIER_NAMES[usize::from(old_tier.min((TIER_NAMES.len() - 1) as u8))]
        );
        world.event("build", &name, &message);
    }

    world.settlements_mut().settlement_tiers = next;
}

#[cfg(test)]
#[path = "snapshots_tests.rs"]
mod tests;
