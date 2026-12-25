use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;

fn settlement_sim(population: usize) -> (Simulation, String) {
    let mut sim = Simulation::new(601);
    let lineage_id = "settlers".to_string();
    sim.tribes.seed_names().clear();
    sim.tribes
        .name_tribe(lineage_id.clone(), "River Folk".to_string());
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
