//! Saving and loading.

use super::*;

#[test]
fn save_result_writes_schema_version_and_cleans_temp_file() {
    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-save-test-{}.json", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let tmp_s = format!("{}.tmp", path_s);
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(&tmp_s);

    let sim = Simulation::new(11);
    sim.save_result(&path_s).unwrap();

    let saved = crate::sim::persistence::container::unpack(std::fs::read(&path_s).unwrap()).unwrap();
    let parsed = crate::sim::persistence::SaveState::from_bytes(&saved).unwrap();
    assert_eq!(parsed.version, SAVE_SCHEMA_VERSION);
    assert!(!std::path::Path::new(&tmp_s).exists());

    let _ = std::fs::remove_file(&path_s);
}

/// The save is streamed into the file; the bytes must equal what building the
/// whole document in memory (the previous implementation) produced, on a world
/// that has run long enough to have vocabularies, memories and trails.
#[test]
fn streamed_save_matches_the_in_memory_document() {
    let mut sim = Simulation::new(23);
    for _ in 0..600 {
        sim.tick();
    }
    let state = sim.to_save_state();
    let expected = state.to_bytes();

    let mut path = std::env::temp_dir();
    path.push(format!(
        "thehumanbox-stream-save-test-{}.json",
        std::process::id()
    ));
    let path_s = path.to_string_lossy().to_string();
    let tmp_s = format!("{}.tmp", path_s);
    crate::sim::persistence::write_save_to_disk(&state, &path_s).unwrap();
    let written = std::fs::read(&path_s).unwrap();
    assert!(written.len() > 100_000, "the world should produce a real save");
    assert_eq!(&written[..6], &[0x89, b'T', b'H', b'B', 1, 1]);
    assert!(written.len() < expected.len());
    assert!(
        crate::sim::persistence::container::unpack(written).unwrap() == expected,
        "streamed save differs from the in-memory one"
    );
    assert!(!std::path::Path::new(&tmp_s).exists());
    let _ = std::fs::remove_file(&path_s);

    // A destination that cannot be created is an error and leaves nothing behind.
    let mut missing = std::env::temp_dir();
    missing.push(format!("thehumanbox-no-such-dir-{}", std::process::id()));
    missing.push("world.save");
    assert!(crate::sim::persistence::write_save_to_disk(&state, &missing.to_string_lossy()).is_err());
    assert!(!missing.exists());
}

#[test]
fn save_load_preserves_social_continuity_and_rng_stream() {
    use rand::RngExt;

    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-continuity-test-{}.json", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let tmp_s = format!("{}.tmp", path_s);
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(&tmp_s);

    let mut sim = Simulation::new(17);
    sim.tick_count = 12_345;
    let guided_lineage = sim
        .organisms
        .iter()
        .find(|organism| organism.alive)
        .unwrap()
        .lineage_id;
    sim.tribes
        .lineage_strategies
        .insert(guided_lineage.to_string(), ("settle".to_string(), 13_000));
    sim.tribes.lineage_strategy_objectives.insert(
        guided_lineage.to_string(),
        StrategyObjective {
            strategy: "settle".to_string(),
            started_tick: 12_000,
            expires_tick: 13_000,
            progress: 27,
            target: 90,
            completed_tick: None,
            failed_tick: None,
        },
    );
    sim.tribes
        .lineage_strategy_history
        .push_back(StrategyCampaignRecord {
            lineage_id: "lineage-a".to_string(),
            lineage_name: "Lineage A".to_string(),
            strategy: "trade".to_string(),
            started_tick: 11_000,
            ended_tick: 11_800,
            progress: 80,
            target: 80,
            outcome: "completed".to_string(),
            reason: None,
        });
    sim.tribes
        .lineage_elders
        .insert("lineage-a".to_string(), "elder-a".to_string());

    let mut expected_rng = sim.rng.clone();
    let expected_next: u64 = expected_rng.random();

    sim.save_result(&path_s).unwrap();
    let mut loaded = Simulation::load_or_new(999, &path_s);

    assert_eq!(
        loaded.tribes.lineage_strategies.get(guided_lineage.as_str()),
        Some(&("settle".to_string(), 13_000))
    );
    let objective = loaded
        .tribes
        .lineage_strategy_objectives
        .get(guided_lineage.as_str())
        .unwrap();
    assert_eq!(objective.strategy, "settle");
    assert_eq!(objective.started_tick, 12_000);
    assert_eq!(objective.expires_tick, 13_000);
    assert_eq!(objective.progress, 27);
    assert_eq!(objective.target, 90);
    assert_eq!(objective.completed_tick, None);
    assert_eq!(objective.failed_tick, None);
    assert_eq!(loaded.tribes.lineage_strategy_history.len(), 1);
    let campaign = loaded.tribes.lineage_strategy_history.back().unwrap();
    assert_eq!(campaign.lineage_id, "lineage-a");
    assert_eq!(campaign.strategy, "trade");
    assert_eq!(campaign.outcome, "completed");
    assert_eq!(campaign.ended_tick, 11_800);
    assert_eq!(
        loaded.tribes.lineage_elders.get("lineage-a"),
        Some(&"elder-a".to_string())
    );
    assert_eq!(loaded.rng.random::<u64>(), expected_next);

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(&tmp_s);
}

#[test]
fn save_load_preserves_experiment_evidence() {
    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-cooldown-test-{}.json", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));

    let mut sim = Simulation::new(42);
    sim.tick_count = 50_000;
    let idx = sim.organisms.iter().position(|o| o.alive).unwrap();
    sim.organisms[idx].knowledge.experimented(3_000);
    let org_id = sim.organisms[idx].id;

    sim.save_result(&path_s).unwrap();
    let loaded = Simulation::load_or_new(999, &path_s);

    let loaded_org = loaded.organisms.iter().find(|o| o.id == org_id).unwrap();
    assert_eq!(
        loaded_org.knowledge.last_experiment_tick(),
        3_000,
        "experiment evidence was lost on load"
    );

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
}

#[test]
fn save_load_preserves_tribe_customs() {
    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-customs-test-{}.json", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));

    let mut sim = Simulation::new(7);
    sim.tick_count = 100;
    sim.learn_custom("river", "200000000000000000000", 8, 0.4, 0.0, false);
    sim.learn_custom("river", "020000000000000000000", 9, 0.3, 0.1, false);
    sim.learn_custom("hill", "200000000000000000000", 12, -0.2, 0.0, true);

    sim.save_result(&path_s).unwrap();
    let loaded = Simulation::load_or_new(999, &path_s);

    assert_eq!(loaded.tribes.lineage_customs, sim.tribes.lineage_customs);
    assert_eq!(loaded.tribes.lineage_customs["river"].len(), 2);

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
}

#[test]
fn save_load_preserves_in_progress_flood_tiles() {
    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-flood-test-{}.json", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));

    let mut sim = Simulation::new(7);
    sim.tick_count = 100;
    sim.nature.set_flooding(vec![(10, 20, 200), (30, 40, 250)]);

    sim.save_result(&path_s).unwrap();
    let loaded = Simulation::load_or_new(999, &path_s);

    assert_eq!(loaded.nature.flooding(), vec![(10, 20, 200), (30, 40, 250)]);

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
}

#[test]
fn save_load_preserves_civilization_and_personal_progress() {
    use crate::sim::culture::works::{Religion, ReligionKind};
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::tribes::government::{Government, GovernmentKind};
    use crate::sim::war::warfare::FieldFortification;

    let mut path = std::env::temp_dir();
    path.push(format!(
        "thehumanbox-world-continuity-test-{}.json",
        std::process::id()
    ));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));

    let mut sim = Simulation::new(23);
    sim.tick_count = 42_000;
    sim.settlements.buildings.push(Building::new(
        41,
        BuildingKind::Library,
        100,
        80,
        Some("lineage-a".to_string()),
        40_000,
    ));
    sim.settlements.next_building_id = 42;
    sim.tribes.governments.insert(
        "lineage-a".to_string(),
        Government::new("lineage-a".to_string(), GovernmentKind::Republic, 30_000),
    );
    sim.tribes
        .governments
        .get_mut("lineage-a")
        .unwrap()
        .tax_receipts_pending = 17;
    sim.culture.seed_faith(Religion {
        id: "faith-a".to_string(),
        kind: ReligionKind::Animism,
        name: "The River Way".to_string(),
        founded_tick: 20_000,
        founder_lineage: "lineage-a".to_string(),
        adherents: 12,
        last_milestone: Some(10),
    });
    sim.milestones_achieved.insert("first_library".to_string());
    sim.headlines.push_back((41_500, "A library opened".to_string()));
    sim.nature.water_use_mut().insert((100, 80), 17);
    sim.grid.add_structure(101, 80, 0.12);
    sim.settlements.active_structure_tiles.insert((101, 80));
    sim.war.fortify(FieldFortification {
        x: 101,
        y: 80,
        lineage_id: "lineage-a".to_string(),
    });

    let idx = sim.organisms.iter().position(|o| o.alive).unwrap();
    let org_id = sim.organisms[idx].id;
    sim.organisms[idx].wealth = 321;
    sim.organisms[idx].knowledge.set_literacy(0.84);
    sim.organisms[idx].mood = 0.73;
    sim.organisms[idx].specialty = Some("scholar".to_string());
    sim.organisms[idx].heritage.follow(Some("faith-a".to_string()));
    sim.organisms[idx].is_leader = true;

    sim.save_result(&path_s).unwrap();
    let loaded = Simulation::load_or_new(999, &path_s);

    assert_eq!(loaded.settlements.buildings.len(), 1);
    assert_eq!(loaded.settlements.buildings[0].kind, BuildingKind::Library);
    assert_eq!(loaded.settlements.next_building_id, 42);
    assert_eq!(
        loaded.tribes.governments["lineage-a"].kind,
        GovernmentKind::Republic
    );
    assert_eq!(loaded.tribes.governments["lineage-a"].tax_receipts_pending, 17);
    assert_eq!(loaded.culture.religions()[0].name, "The River Way");
    assert!(loaded.milestones_achieved.contains("first_library"));
    assert_eq!(loaded.headlines.back().unwrap().1, "A library opened");
    assert_eq!(loaded.nature.water_use().get(&(100, 80)), Some(&17));
    assert_eq!(
        loaded.war.fortifications(),
        vec![FieldFortification {
            x: 101,
            y: 80,
            lineage_id: "lineage-a".to_string(),
        }]
    );
    assert_eq!(loaded.physics.tick_count, 8_400);

    let loaded_org = loaded.organisms.iter().find(|o| o.id == org_id).unwrap();
    assert_eq!(loaded_org.wealth, 321);
    assert_eq!(loaded_org.knowledge.literacy(), 0.84);
    assert_eq!(loaded_org.mood, 0.73);
    assert_eq!(loaded_org.specialty.as_deref(), Some("scholar"));
    assert_eq!(loaded_org.heritage.faith(), Some("faith-a"));
    assert!(loaded_org.is_leader);

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
}

#[test]
fn an_old_plain_save_loads_and_is_migrated_to_the_container_on_the_next_save() {
    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-migrate-test-{}.save", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let tmp_s = format!("{}.tmp", path_s);
    let mut sim = Simulation::new(29);
    sim.tick_n(50);
    let plain = sim.to_save_state().to_bytes();
    std::fs::write(&path_s, &plain).unwrap();

    let loaded = Simulation::load_strict(29, &path_s).unwrap();
    assert_eq!(loaded.tick_count, sim.tick_count);
    assert_eq!(
        std::fs::read(&path_s).unwrap(),
        plain,
        "loading leaves the old file as it was"
    );

    let resaved = loaded.to_save_state().to_bytes();
    loaded.save_result(&path_s).unwrap();
    let migrated = std::fs::read(&path_s).unwrap();
    assert!(migrated.starts_with(&crate::sim::persistence::container::SAVE_MAGIC));
    assert!(crate::sim::persistence::container::unpack(migrated).unwrap() == resaved);
    assert!(!std::path::Path::new(&tmp_s).exists());
    assert_eq!(
        Simulation::load_strict(29, &path_s).unwrap().tick_count,
        sim.tick_count
    );

    let json = serde_json::to_vec(&sim.to_save_state()).unwrap();
    std::fs::write(&path_s, &json).unwrap();
    assert_eq!(
        Simulation::load_strict(29, &path_s).unwrap().tick_count,
        sim.tick_count
    );
    let _ = std::fs::remove_file(&path_s);
}

#[test]
fn a_bare_gzip_save_loads() {
    use std::io::Write;
    let mut path = std::env::temp_dir();
    path.push(format!("thehumanbox-gzip-test-{}.save", std::process::id()));
    let path_s = path.to_string_lossy().to_string();
    let sim = Simulation::new(31);
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(&sim.to_save_state().to_bytes()).unwrap();
    std::fs::write(&path_s, gzip.finish().unwrap()).unwrap();
    assert_eq!(
        Simulation::load_strict(31, &path_s).unwrap().world_seed,
        sim.world_seed
    );
    let _ = std::fs::remove_file(&path_s);
}

fn kept_originals(path: &std::path::Path) -> Vec<std::path::PathBuf> {
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    let mut kept: Vec<_> = std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&format!("{name}.before-update-")))
        })
        .collect();
    kept.sort();
    kept
}

#[test]
fn a_save_from_an_older_build_is_kept_as_it_was_before_it_is_migrated() {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "thehumanbox-before-update-test-{}.sav",
        std::process::id()
    ));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    kept_originals(&path)
        .into_iter()
        .for_each(|p| drop(std::fs::remove_file(p)));

    let mut sim = Simulation::new(31);
    sim.tick_count = 777;
    let mut older = sim.to_save_state();
    older.version = SAVE_SCHEMA_VERSION - 1;
    let original = serde_json::to_vec(&older).unwrap();
    std::fs::write(&path_s, &original).unwrap();

    let loaded = Simulation::load_or_new(999, &path_s);
    assert_eq!(loaded.tick_count, 777);
    let kept = kept_originals(&path);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(std::fs::read(&kept[0]).unwrap(), original);

    // Saved again in this build's form, it loads without another copy.
    loaded.save_result(&path_s).unwrap();
    let again = Simulation::load_or_new(999, &path_s);
    assert_eq!(again.tick_count, 777);
    assert_eq!(kept_originals(&path).len(), 1);

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
    kept_originals(&path)
        .into_iter()
        .for_each(|p| drop(std::fs::remove_file(p)));
}
