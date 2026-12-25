use super::*;

fn farm(crop: CropKind) -> Farm {
    Farm {
        id: 1,
        x: 12,
        y: 18,
        owner_lineage: "lineage-a".to_string(),
        crop,
        planted_tick: 100,
        ready_tick: 100 + crop.growth_ticks() as u64,
        harvested: false,
        prepared: false,
        season_timed: false,
        withered: false,
    }
}

#[test]
fn farm_deadline_adjustments_are_bounded() {
    let mut wheat = farm(CropKind::Wheat);
    for _ in 0..100 {
        wheat.adjust_ready_tick(101, -100);
    }
    assert_eq!(wheat.ready_tick, 100 + 1200 * 3 / 5);

    for _ in 0..100 {
        wheat.adjust_ready_tick(101, 100);
    }
    assert_eq!(wheat.ready_tick, 100 + 1200 * 9 / 5);
}

#[test]
fn weather_moves_deadlines_in_bounded_opposite_directions() {
    let mut wet = farm(CropKind::Wheat);
    let mut dry = wet.clone();

    tick_farm_weather(std::slice::from_mut(&mut wet), 120, false, true, "abundance");
    tick_farm_weather(std::slice::from_mut(&mut dry), 120, true, false, "scarcity");

    assert_eq!(wet.ready_tick, 1_287);
    assert_eq!(dry.ready_tick, 1_324);
}

#[test]
fn crop_era_and_fertility_scale_yield_and_depletion() {
    let wheat = farm(CropKind::Wheat);
    let potato = farm(CropKind::Potato);
    let poor_early = wheat.projected_yield(Era::Bronze, 0.2);
    let fertile_early = wheat.projected_yield(Era::Bronze, 0.9);
    let fertile_late = wheat.projected_yield(Era::Industrial, 0.9);

    assert!(fertile_early > poor_early);
    assert!(fertile_late > fertile_early);
    assert!(potato.projected_yield(Era::Bronze, 0.9) > fertile_early);
    assert!(wheat.soil_depletion(Era::Bronze, 0.9) > wheat.soil_depletion(Era::Bronze, 0.2));
    assert!((0.03..=0.20).contains(&wheat.soil_depletion(Era::Industrial, 0.9)));
}

#[test]
fn farm_stage_tracks_seed_to_fallow_lifecycle() {
    let mut wheat = farm(CropKind::Wheat);
    assert_eq!(wheat.stage(100), "seeded");
    assert_eq!(wheat.stage(700), "growing");
    assert_eq!(wheat.stage(wheat.ready_tick), "mature");
    wheat.harvested = true;
    assert_eq!(wheat.stage(wheat.ready_tick), "fallow");
    assert_eq!(wheat.progress(wheat.ready_tick), 0.0);
}

#[test]
fn farm_deadline_and_preparation_survive_json_save_reload() {
    let mut sim = crate::sim::simulation::Simulation::new(91);
    let mut saved_farm = farm(CropKind::Beans);
    saved_farm.ready_tick = 2_345;
    saved_farm.prepared = true;
    sim.farming.farms.push(saved_farm);
    sim.farming.next_farm_id = 2;

    let json = serde_json::to_string(&sim.to_save_state()).unwrap();
    let state: crate::sim::persistence::SaveState = serde_json::from_str(&json).unwrap();
    let loaded = crate::sim::simulation::Simulation::from_save(91, state);

    assert_eq!(loaded.farming.farms.len(), 1);
    assert_eq!(loaded.farming.farms[0].ready_tick, 2_345);
    assert!(loaded.farming.farms[0].prepared);
    assert_eq!(loaded.farming.next_farm_id, 2);
}

#[test]
fn duplicate_imported_plots_keep_live_newest_crop() {
    let mut old_fallow = farm(CropKind::Wheat);
    old_fallow.id = 1;
    old_fallow.harvested = true;
    let mut old_live = farm(CropKind::Barley);
    old_live.id = 2;
    let mut new_live = farm(CropKind::Beans);
    new_live.id = 3;
    let mut farms = vec![old_fallow, old_live, new_live];

    deduplicate_farm_plots(&mut farms);

    assert_eq!(farms.len(), 1);
    assert_eq!(farms[0].id, 3);
    assert_eq!(farms[0].crop, CropKind::Beans);
}

#[test]
fn legacy_farm_without_prepared_flag_loads_unprepared() {
    let legacy = serde_json::json!({
        "id": 5,
        "x": 12,
        "y": 18,
        "owner_lineage": "lineage-a",
        "crop": "Wheat",
        "planted_tick": 10,
        "ready_tick": 100,
        "harvested": true
    });

    let loaded: Farm = serde_json::from_value(legacy).unwrap();

    assert!(!loaded.prepared);
}
