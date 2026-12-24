use crate::hashing::FxHashMap as HashMap;
use std::collections::BTreeMap;

use crate::sim::nature::world_events::push_event;
use crate::sim::settlements::buildings::BuildingFunction;
use crate::sim::simulation::Simulation;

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
pub fn snapshots(sim: &Simulation) -> Vec<SettlementSnapshot> {
    let mut by_lineage: BTreeMap<crate::intern::Sym, SettlementAccumulator> = BTreeMap::new();

    for resident in sim.organisms.iter().filter(|org| org.alive) {
        let entry = by_lineage.entry(resident.lineage_id).or_default();
        entry.population += 1;
        // Residents anchor the center more strongly than a single small
        // building, while major completed buildings still pull it toward the
        // physical settlement below.
        entry.x_sum += f64::from(resident.x) * 2.0;
        entry.y_sum += f64::from(resident.y) * 2.0;
        entry.center_weight += 2;
        let at = [resident.x as i32, resident.y as i32];
        if !matches!(
            sim.grid.get(at[0], at[1]),
            crate::world::tiles::Tile::Water | crate::world::tiles::Tile::Void
        ) {
            entry.resident_tiles.push(at);
        }
    }

    for building in sim
        .settlements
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
            let name = sim
                .tribes
                .lineage_names
                .get(lineage_id.as_str())
                .cloned()
                .unwrap_or_else(|| lineage_id.to_string());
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
    sim: &Simulation,
    mut snapshots: Vec<SettlementSnapshot>,
) -> Vec<SettlementSnapshot> {
    for s in &mut snapshots {
        if let Some(town) = crate::sim::settlements::town::main_town(sim, &s.lineage_id) {
            s.center = town.center;
        }
    }
    snapshots
}

pub fn snapshots_this_tick(sim: &Simulation) -> std::sync::Arc<Vec<SettlementSnapshot>> {
    let mut cache = sim
        .settlements
        .settlement_snapshots
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((tick, snapshots)) = cache.as_ref() {
        if *tick == sim.tick_count {
            return snapshots.clone();
        }
    }
    let fresh = std::sync::Arc::new(snapshots(sim));
    *cache = Some((sim.tick_count, fresh.clone()));
    fresh
}

pub(crate) fn rebuild_tiers(sim: &mut Simulation) {
    sim.settlements.settlement_tiers = snapshots(sim)
        .into_iter()
        .map(|settlement| (settlement.lineage_id, settlement.tier))
        .collect();
}

/// Reconcile the persisted tier cache with the authoritative census and emit
/// transition events. Replacing the map, rather than mutating only rows seen in
/// this pass, is what removes extinct and imported stale lineages.
pub(crate) fn tick(sim: &mut Simulation) {
    let settlements = snapshots(sim);
    let previous = std::mem::take(&mut sim.settlements.settlement_tiers);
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
            push_event(
                &mut sim.events,
                sim.tick_count,
                "build",
                &settlement.name,
                &message,
            );
        } else if settlement.tier < old_tier {
            let message = format!(
                "{}'s settlement declined from {} to {} after losing residents or buildings",
                settlement.name,
                TIER_NAMES[usize::from(old_tier.min((TIER_NAMES.len() - 1) as u8))],
                settlement.tier_name
            );
            push_event(
                &mut sim.events,
                sim.tick_count,
                "build",
                &settlement.name,
                &message,
            );
        }
    }

    let mut abandoned: Vec<(String, u8)> = previous
        .into_iter()
        .filter(|(lineage_id, tier)| *tier > 0 && !next.contains_key(lineage_id))
        .collect();
    abandoned.sort_by(|a, b| a.0.cmp(&b.0));
    for (lineage_id, old_tier) in abandoned {
        let name = sim
            .tribes
            .lineage_names
            .get(&lineage_id)
            .cloned()
            .unwrap_or(lineage_id);
        let message = format!(
            "{}'s {} was abandoned after its last residents disappeared",
            name,
            TIER_NAMES[usize::from(old_tier.min((TIER_NAMES.len() - 1) as u8))]
        );
        push_event(&mut sim.events, sim.tick_count, "build", &name, &message);
    }

    sim.settlements.settlement_tiers = next;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};

    fn settlement_sim(population: usize) -> (Simulation, String) {
        let mut sim = Simulation::new(601);
        let lineage_id = "settlers".to_string();
        sim.tribes.lineage_names.clear();
        sim.tribes
            .lineage_names
            .insert(lineage_id.clone(), "River Folk".to_string());
        for (index, org) in sim.organisms.iter_mut().enumerate() {
            org.alive = index < population;
            if org.alive {
                org.lineage_id = lineage_id.clone().into();
                org.x = 100.0 + (index % 4) as f32;
                org.y = 120.0 + (index / 4) as f32;
                org.home_x = 101.0;
                org.home_y = 121.0;
            }
        }
        sim.settlements.buildings.clear();
        sim.settlements.settlement_tiers.clear();
        (sim, lineage_id)
    }

    fn add_building(sim: &mut Simulation, lineage_id: &str, kind: BuildingKind, complete: bool) {
        let id = sim.settlements.buildings.len() as u32 + 1;
        let mut building = Building::new(
            id,
            kind,
            100 + sim.settlements.buildings.len() as i32 * 3,
            120,
            Some(lineage_id.to_string()),
            sim.tick_count,
        );
        building.condition = if complete { 1.0 } else { 0.75 };
        sim.settlements.buildings.push(building);
    }

    #[test]
    fn incomplete_and_decorative_buildings_contribute_nothing() {
        let (mut sim, lineage_id) = settlement_sim(4);
        add_building(&mut sim, &lineage_id, BuildingKind::House, false);
        add_building(&mut sim, &lineage_id, BuildingKind::Hut, true);
        sim.settlements.buildings[1].decorative = true;

        let snapshot = snapshots(&sim).pop().unwrap();

        assert_eq!(snapshot.population, 4);
        assert_eq!(snapshot.building_count, 0);
        assert_eq!(snapshot.capacity, 0);
        assert_eq!(snapshot.tier_name, "wilderness");
    }

    #[test]
    fn completed_capacity_advances_a_settlement() {
        let (mut sim, lineage_id) = settlement_sim(4);
        add_building(&mut sim, &lineage_id, BuildingKind::House, true);
        tick(&mut sim);
        assert_eq!(sim.settlements.settlement_tiers.get(&lineage_id), Some(&1));

        add_building(&mut sim, &lineage_id, BuildingKind::Hut, true);
        tick(&mut sim);
        let snapshot = snapshots(&sim).pop().unwrap();
        assert_eq!(snapshot.tier_name, "hamlet");
        assert_eq!(snapshot.building_count, 2);
        assert_eq!(snapshot.capacity, 6);
        assert!(snapshot.score >= SCORE_REQUIREMENTS[2]);
        assert_eq!(sim.settlements.settlement_tiers.get(&lineage_id), Some(&2));
    }

    #[test]
    fn housing_civic_and_industry_capacity_receive_explicit_weights() {
        let score_for = |kind| {
            let (mut sim, lineage_id) = settlement_sim(4);
            add_building(&mut sim, &lineage_id, kind, true);
            snapshots(&sim).pop().unwrap().score
        };

        // All three small buildings have raw capacity four. Their settlement
        // value differs only because durable housing is weighted above
        // productive industry, which is weighted above an ordinary shop.
        assert!(score_for(BuildingKind::House) > score_for(BuildingKind::Forge));
        assert!(score_for(BuildingKind::Forge) > score_for(BuildingKind::Bakery));
        // CityHall and School both carry raw capacity twenty; civic capacity
        // deliberately contributes more strongly than an unweighted service.
        assert!(score_for(BuildingKind::CityHall) > score_for(BuildingKind::School));
    }

    #[test]
    fn destroyed_building_downgrades_the_authoritative_tier() {
        let (mut sim, lineage_id) = settlement_sim(4);
        add_building(&mut sim, &lineage_id, BuildingKind::House, true);
        add_building(&mut sim, &lineage_id, BuildingKind::Hut, true);
        tick(&mut sim);
        assert_eq!(sim.settlements.settlement_tiers.get(&lineage_id), Some(&2));

        sim.settlements.buildings[1].damage = 1.0;
        sim.settlements.buildings[1].ruined_at_tick = Some(sim.tick_count);
        tick(&mut sim);

        let snapshot = snapshots(&sim).pop().unwrap();
        assert_eq!(snapshot.tier_name, "camp");
        assert_eq!(snapshot.building_count, 1);
        assert_eq!(sim.settlements.settlement_tiers.get(&lineage_id), Some(&1));
    }

    #[test]
    fn extinction_removes_current_and_stale_entries() {
        let (mut sim, lineage_id) = settlement_sim(4);
        add_building(&mut sim, &lineage_id, BuildingKind::House, true);
        sim.settlements.settlement_tiers.insert(lineage_id.clone(), 3);
        sim.settlements
            .settlement_tiers
            .insert("stale-import".to_string(), 4);
        for org in &mut sim.organisms {
            org.alive = false;
        }

        tick(&mut sim);

        assert!(snapshots(&sim).is_empty());
        assert!(sim.settlements.settlement_tiers.is_empty());
    }

    #[test]
    fn loading_rebuilds_the_cache_instead_of_trusting_stale_saved_tiers() {
        let (mut sim, lineage_id) = settlement_sim(4);
        add_building(&mut sim, &lineage_id, BuildingKind::House, true);
        add_building(&mut sim, &lineage_id, BuildingKind::Hut, true);
        sim.settlements.settlement_tiers.insert(lineage_id.clone(), 5);
        sim.settlements
            .settlement_tiers
            .insert("stale-save".to_string(), 4);

        let loaded = Simulation::from_save(601, sim.to_save_state());

        assert_eq!(loaded.settlements.settlement_tiers.len(), 1);
        assert_eq!(loaded.settlements.settlement_tiers.get(&lineage_id), Some(&2));
        assert!(!loaded.settlements.settlement_tiers.contains_key("stale-save"));
    }

    #[test]
    fn a_tribe_on_two_islands_is_centred_on_its_own_buildings_not_the_sea_between() {
        let (mut sim, lineage_id) = settlement_sim(8);
        // Half the tribe and its houses on one island, half on another forty tiles east; sea between.
        for (index, org) in sim.organisms.iter_mut().enumerate().take(8) {
            org.x = if index < 4 { 100.0 } else { 140.0 };
            org.y = 120.0;
        }
        for x in 105..=135 {
            for y in 110..=130 {
                sim.grid.set(x, y, crate::world::tiles::Tile::Water);
            }
        }
        for (x, kind) in [(100, BuildingKind::House), (140, BuildingKind::House)] {
            let id = sim.settlements.buildings.len() as u32 + 1;
            let mut b = Building::new(id, kind, x, 120, Some(lineage_id.clone()), sim.tick_count);
            b.condition = 1.0;
            sim.settlements.buildings.push(b);
        }
        let snap = snapshots(&sim)
            .into_iter()
            .find(|s| s.lineage_id == lineage_id)
            .unwrap();
        let [cx, cy] = snap.center;
        assert_ne!(
            sim.grid.get(cx, cy),
            crate::world::tiles::Tile::Water,
            "centre at sea: {:?}",
            snap.center
        );
        assert!(
            (cx - 100).abs() <= 2 || (cx - 140).abs() <= 2,
            "centre {cx},{cy} is on neither island"
        );
    }

    #[test]
    fn snapshots_are_built_once_per_tick_and_match_a_fresh_build() {
        let mut sim = Simulation::new(42);
        for _ in 0..50 {
            sim.tick();
        }
        let first = snapshots_this_tick(&sim);
        let again = snapshots_this_tick(&sim);
        assert!(
            std::sync::Arc::ptr_eq(&first, &again),
            "the same tick shares one build"
        );
        assert_eq!(*first, snapshots(&sim), "and it is the build a fresh call makes");
        sim.tick();
        let next = snapshots_this_tick(&sim);
        assert!(
            !std::sync::Arc::ptr_eq(&first, &next),
            "a new tick builds them again"
        );
        assert_eq!(*next, snapshots(&sim));
    }
}
