use super::*;

#[test]
fn lookahead_uses_the_same_safe_tick_bounds_as_the_runtime() {
    assert!((lookahead_ticks_for_values(Some("150"), Some("100")) - 1.5).abs() < f32::EPSILON);
    assert!((lookahead_ticks_for_values(Some("150"), Some("0")) - 1.5).abs() < f32::EPSILON);
    assert!((lookahead_ticks_for_values(Some("150"), Some("8")) - 9.375).abs() < f32::EPSILON);
    assert_eq!(lookahead_ticks_for_values(Some("-5"), Some("100")), 0.0);
}

#[test]
fn full_payload_carries_each_tribes_history_with_its_place_dead_or_alive() {
    let mut sim = Simulation::new(42);
    let lid = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .expect("founder exists")
        .lineage_id
        .to_string();
    sim.chronicle(&lid, "famine", None, None, Some((12, 34)));
    sim.chronicle("a tribe that died out", "war", Some(&lid), None, None);

    let payload = sim.state_json();
    let rows = payload["tribe_chronicle"][lid.as_str()]
        .as_array()
        .expect("the living tribe has a history");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "famine");
    assert_eq!(rows[0]["x"], 12);
    assert_eq!(rows[0]["y"], 34);
    // A tribe that has died out keeps its history, so its card can still be read.
    let dead = payload["tribe_chronicle"]["a tribe that died out"]
        .as_array()
        .expect("the tribe that died out keeps its history");
    assert_eq!(dead.len(), 1);
    assert_eq!(dead[0]["kind"], "war");
}

#[test]
fn tribe_work_counts_only_stints_still_running_by_trade() {
    use crate::organism::skills::Skill;
    use crate::sim::people::daily_work::WorkPlan;

    let mut sim = Simulation::new(42);
    sim.tick_count = 100;
    let lid = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .expect("founder exists")
        .lineage_id
        .to_string();
    let plan = |skill, until| WorkPlan {
        skill,
        spot: (0, 0),
        until,
        harvest: false,
        misses: 0,
    };
    let mut members = sim
        .organisms
        .iter_mut()
        .filter(|o| o.alive && o.lineage_id == lid);
    let first = members.next().expect("a member");
    first.work = Some(plan(Skill::Fishing, 400));
    let second = members.next().expect("a second member");
    second.work = Some(plan(Skill::Fishing, 400));
    let third = members.next().expect("a third member");
    third.work = Some(plan(Skill::Woodcutting, 400));
    let fourth = members.next().expect("a fourth member");
    fourth.work = Some(plan(Skill::Hunting, 50));

    let payload = sim.state_json_incremental();
    let work = &payload["tribe_work"][lid.as_str()];
    assert_eq!(work["fishing"], 2);
    assert_eq!(work["woodcutting"], 1);
    assert!(
        work.get("hunting").is_none(),
        "a stint that ran out is not counted"
    );
}

/// Lock the delta payload's top-level shape. The client wire
/// round-trip test in client/src/simulation/wire.roundtrip.test.ts
/// expects these exact keys; if a refactor here removes one
/// without coordinating the rename, this test catches it before
/// it reaches the wire.
#[test]
fn delta_payload_has_expected_top_level_keys() {
    let mut sim = Simulation::new(42);
    // Bump tick past the boot-time "include all entities" cutoff so
    // we exercise the actual delta path the client sees in steady
    // state. Boot frames are conceptually a full snapshot anyway.
    sim.tick_count = 5;
    let payload = sim.state_json_incremental();
    let obj = payload.as_object().expect("payload must be a JSON object");
    for key in &[
        "tick",
        "grid",
        "organisms_complete",
        "animals",
        "animals_complete",
        "is_day",
        "day_progress",
        "season",
        "season_progress",
        "drought",
        "weather",
        "lineage_strategies",
        "lineage_strategy_history",
    ] {
        assert!(obj.contains_key(*key), "delta payload missing key `{}`", key);
    }
    // The hot-SoA path is what the client decodes for deltas.
    assert!(
        obj.contains_key("organisms_hot"),
        "delta payload must carry organisms_hot"
    );
    // Wind made it into the weather object.
    let weather = obj["weather"].as_object().unwrap();
    for key in &["kind", "intensity", "wind_x", "wind_y"] {
        assert!(weather.contains_key(*key), "weather missing key `{}`", key);
    }
}

#[test]
fn full_frame_sends_lineage_words_instead_of_per_organism_vocabularies() {
    let mut sim = Simulation::new(42);
    let payload = sim.state_json();
    let organisms = payload["organisms"].as_array().expect("full organism list");
    assert!(!organisms.is_empty());
    assert!(organisms.iter().all(|org| org.get("vocabulary").is_none()));

    let words = payload["lineage_words"]
        .as_object()
        .expect("lineage word summaries");
    assert!(!words.is_empty());
    assert!(words.values().all(serde_json::Value::is_object));
}

#[test]
fn a_full_frame_lists_discoveries_once_and_each_person_by_index() {
    let mut sim = Simulation::new(42);
    for org in sim.organisms.iter_mut().take(3) {
        org.knowledge.discoveries_mut().insert("fire".to_string());
        org.knowledge.discoveries_mut().insert("pottery".to_string());
    }
    let payload = sim.state_json();
    let names: Vec<&str> = payload["discovery_names"]
        .as_array()
        .expect("a discovery table")
        .iter()
        .map(|n| n.as_str().unwrap())
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    assert!(names.iter().all(|n| seen.insert(*n)), "each name once: {names:?}");
    for (org, model) in payload["organisms"]
        .as_array()
        .unwrap()
        .iter()
        .zip(&sim.organisms)
    {
        let back: Vec<&str> = org["discoveries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| names[i.as_u64().unwrap() as usize])
            .collect();
        let expected: Vec<&str> = model.knowledge.discoveries().iter().map(String::as_str).collect();
        assert_eq!(back, expected, "{}", model.id);
    }
}

/// A client that patches the layer it holds with each hot frame's `structure_delta` must end up
/// with exactly what a full frame says.
#[test]
fn structure_deltas_rebuild_the_full_layer() {
    use std::collections::BTreeMap;
    let cells = |v: &serde_json::Value| -> BTreeMap<(u64, u64), u64> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|c| {
                (
                    (c[0].as_u64().unwrap(), c[1].as_u64().unwrap()),
                    c[2].as_u64().unwrap(),
                )
            })
            .filter(|(_, pct)| *pct != 0)
            .collect()
    };
    let mut sim = Simulation::new(42);
    for _ in 0..40 {
        sim.tick();
    }
    let mut held = cells(&sim.state_json_periodic_full()["grid"]["structure"]);
    let mut deltas = 0;
    for step in 0..30 {
        sim.tick();
        if step % 7 == 3 {
            sim.grid.add_structure(10 + step, 20, 0.4);
            *sim.grid.structure_at_mut(30, 30 + step) = 0.0;
        }
        let frame = sim.state_json_incremental();
        let grid = &frame["grid"];
        if let Some(full) = grid.get("structure") {
            held = cells(full);
            continue;
        }
        deltas += 1;
        for (cell, pct) in cells(&serde_json::json!(grid["structure_delta"])) {
            held.insert(cell, pct);
        }
        for c in grid["structure_delta"].as_array().unwrap() {
            if c[2] == 0 {
                held.remove(&(c[0].as_u64().unwrap(), c[1].as_u64().unwrap()));
            }
        }
        let truth = cells(&sim.state_json_periodic_full()["grid"]["structure"]);
        assert_eq!(held, truth, "step {step}");
    }
    assert!(deltas > 20, "most hot frames send a delta, not the layer");
}

#[test]
fn building_wire_contract_separates_construction_from_damage() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};

    let mut sim = Simulation::new(420);
    sim.settlements.buildings.clear();
    let mut building = Building::new(9, BuildingKind::House, 40, 41, Some("wire".into()), 12);
    building.condition = 1.0;
    building.damage = 0.40;
    building.ruined_at_tick = Some(55);
    building.last_damage_tick = Some(56);
    building.last_repair_tick = Some(57);
    sim.settlements.buildings.push(building);
    sim.tick_count = 58;

    let payload = sim.state_json();
    let building = payload["buildings"][0].as_object().expect("building object");

    assert_eq!(building["condition"].as_f64(), Some(1.0));
    assert_eq!(building["construction_progress"].as_f64(), Some(1.0));
    assert!((building["damage"].as_f64().unwrap() - 0.40).abs() < 0.000_001);
    assert!((building["integrity"].as_f64().unwrap() - 0.60).abs() < 0.000_001);
    assert_eq!(building["ruined"].as_bool(), Some(true));
    assert_eq!(building["repairing"].as_bool(), Some(true));
    assert_eq!(building["ruined_at_tick"].as_u64(), Some(55));
    assert_eq!(building["last_damage_tick"].as_u64(), Some(56));
    assert_eq!(building["last_repair_tick"].as_u64(), Some(57));
}

#[test]
fn the_wire_sends_the_decorative_flag_for_props() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};

    let mut sim = Simulation::new(422);
    sim.settlements.buildings.clear();
    let mut prop = Building::new(3, BuildingKind::Lamppost, 40, 41, Some("wire".into()), 1);
    prop.condition = 1.0;
    prop.decorative = true;
    sim.settlements.buildings.push(prop);
    let mut house = Building::new(4, BuildingKind::House, 44, 41, Some("wire".into()), 1);
    house.condition = 1.0;
    sim.settlements.buildings.push(house);

    let payload = sim.state_json();

    assert_eq!(payload["buildings"][0]["decorative"].as_bool(), Some(true));
    assert_eq!(payload["buildings"][1]["decorative"].as_bool(), Some(false));
}

#[test]
fn incremental_payload_only_resends_buildings_after_state_changes() {
    let mut sim = Simulation::new(421);
    sim.tick_count = 5;

    let initial = sim.state_json_incremental();
    assert!(
        initial.get("buildings").is_none(),
        "unchanged building state should stay off the hot wire"
    );

    sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    let changed = sim.state_json_incremental();
    assert!(changed["buildings"].is_array());

    let unchanged = sim.state_json_incremental();
    assert!(
        unchanged.get("buildings").is_none(),
        "building state should only be sent once per revision"
    );
}

#[test]
fn full_payload_includes_lineage_era_progress() {
    let mut sim = Simulation::new(42);
    let lid = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .expect("founder exists")
        .lineage_id
        .to_string();
    for org in sim.organisms.iter_mut().filter(|o| o.lineage_id == lid) {
        org.knowledge.discoveries_mut().insert("fire".to_string());
        org.knowledge.discoveries_mut().insert("stone_tools".to_string());
        org.knowledge.discoveries_mut().insert("shelter".to_string());
        org.knowledge.discoveries_mut().insert("smelting".to_string());
    }
    let mut kept_one_lineage_member = false;
    for org in sim.organisms.iter_mut().filter(|o| o.lineage_id == lid) {
        if kept_one_lineage_member {
            org.alive = false;
        } else {
            kept_one_lineage_member = true;
        }
    }
    sim.tribes
        .lineage_eras
        .insert(lid.to_string().into(), crate::sim::tribes::eras::Era::Stone);

    let world_population = sim.organisms.iter().filter(|o| o.alive).count();

    let payload = sim.state_json();
    let rows = payload
        .get("lineage_era_progress")
        .and_then(|v| v.as_array())
        .expect("lineage_era_progress array");
    let row = rows
        .iter()
        .find(|row| row.get("lineage_id").and_then(|v| v.as_str()) == Some(lid.as_str()))
        .expect("progress for lineage");

    assert_eq!(row.get("era_name").and_then(|v| v.as_str()), Some("stone"));
    assert_eq!(row.get("next_era").and_then(|v| v.as_str()), Some("bronze"));
    assert_eq!(row.get("pop").and_then(|v| v.as_u64()), Some(1));
    assert_eq!(row.get("pop_ready").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(row.get("lineage_population").and_then(|v| v.as_u64()), Some(1));
    assert_eq!(
        row.get("world_population").and_then(|v| v.as_u64()),
        Some(world_population as u64)
    );
    assert_eq!(
        row.get("world_population_required").and_then(|v| v.as_u64()),
        Some(crate::sim::tribes::eras::Era::Bronze.pop_threshold() as u64)
    );
    assert_eq!(
        row.get("world_population_ready").and_then(|v| v.as_bool()),
        Some(true)
    );
    assert_eq!(row.get("known").and_then(|v| v.as_array()).unwrap().len(), 1);
    assert!(row
        .get("missing")
        .and_then(|v| v.as_array())
        .unwrap()
        .iter()
        .any(|v| v.as_str() == Some("agriculture")));
}

/// Verify that ages was actually dropped from the SoA payload -
/// the wire-slim-down work is only worth committing if the
/// serialised payload actually omits the field.
#[test]
fn organisms_hot_does_not_include_ages() {
    let mut sim = Simulation::new(7);
    sim.tick_count = 5;
    // Need at least one alive org so the SoA isn't empty.
    // The default `new` constructor seeds a small starter pop.
    let payload = sim.state_json_incremental();
    let hot = payload
        .as_object()
        .unwrap()
        .get("organisms_hot")
        .expect("organisms_hot present");
    let obj = hot.as_object().expect("organisms_hot is an object");
    assert!(
        !obj.contains_key("ages"),
        "ages must NOT be serialized in delta SoA - saves 4 bytes/org/tick"
    );
    // Spot-check that we still have the fields the client expects.
    for key in &["ids", "xs", "ys", "vxs", "vys", "energies", "thoughts"] {
        assert!(
            obj.contains_key(*key),
            "organisms_hot missing required key `{}`",
            key
        );
    }
}

#[test]
fn every_payload_exposes_only_active_player_guidance() {
    let mut sim = Simulation::new(43);
    let lid = sim
        .organisms
        .iter()
        .find(|org| org.alive)
        .unwrap()
        .lineage_id
        .to_string();
    sim.tick_count = 500;
    sim.tribes
        .lineage_strategies
        .insert(lid.to_string(), ("trade".into(), 900));
    sim.tribes.lineage_strategy_objectives.insert(
        lid.to_string(),
        crate::sim::simulation::StrategyObjective {
            strategy: "trade".into(),
            started_tick: 450,
            expires_tick: 900,
            progress: 17,
            target: 80,
            completed_tick: None,
            failed_tick: None,
        },
    );
    sim.tribes
        .lineage_strategies
        .insert("expired".into(), ("hunt".into(), 400));
    sim.tribes
        .lineage_strategy_history
        .push_back(crate::sim::simulation::StrategyCampaignRecord {
            lineage_id: lid.to_string(),
            lineage_name: "Wayfinders".into(),
            strategy: "explore".into(),
            started_tick: 100,
            ended_tick: 420,
            progress: 60,
            target: 60,
            outcome: "completed".into(),
            reason: None,
        });

    let payload = sim.state_json();
    let strategies = payload["lineage_strategies"].as_object().unwrap();
    assert_eq!(strategies[&lid]["strategy"].as_str(), Some("trade"));
    assert_eq!(strategies[&lid]["started_tick"].as_u64(), Some(450));
    assert_eq!(strategies[&lid]["progress"].as_u64(), Some(17));
    assert_eq!(strategies[&lid]["target"].as_u64(), Some(80));
    assert_eq!(strategies[&lid]["completed"].as_bool(), Some(false));
    assert_eq!(strategies[&lid]["status"].as_str(), Some("active"));
    assert!(!strategies.contains_key("expired"));
    let history = payload["lineage_strategy_history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["lineage_id"].as_str(), Some(lid.as_str()));
    assert_eq!(history[0]["strategy"].as_str(), Some("explore"));
    assert_eq!(history[0]["outcome"].as_str(), Some("completed"));

    let incremental = sim.state_json_incremental();
    let strategies = incremental["lineage_strategies"].as_object().unwrap();
    assert_eq!(strategies[&lid]["strategy"].as_str(), Some("trade"));
    assert!(!strategies.contains_key("expired"));
    let history = incremental["lineage_strategy_history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
}

#[test]
fn full_payload_exposes_farm_lifecycle_contract() {
    let mut sim = Simulation::new(44);
    let lineage_id = sim
        .organisms
        .iter()
        .find(|org| org.alive)
        .unwrap()
        .lineage_id
        .to_string();
    sim.tick_count = 1_300;
    sim.tribes.lineage_eras.insert(
        lineage_id.to_string().into(),
        crate::sim::tribes::eras::Era::Bronze,
    );
    sim.farming.open_plot(crate::sim::farming::agriculture::Farm {
        id: 7,
        x: 120,
        y: 120,
        owner_lineage: lineage_id.to_string(),
        crop: crate::sim::farming::agriculture::CropKind::Wheat,
        planted_tick: 100,
        ready_tick: 1_300,
        harvested: false,
        prepared: false,
        season_timed: false,
        withered: false,
    });

    let payload = sim.state_json();
    let farm = payload["farms"][0].as_object().expect("farm object");
    let actual: std::collections::BTreeSet<&str> = farm.keys().map(String::as_str).collect();
    let expected: std::collections::BTreeSet<&str> = [
        "id",
        "x",
        "y",
        "crop",
        "lineage_id",
        "planted_tick",
        "ready_tick",
        "harvested",
        "withered",
        "plough",
        "stage",
        "progress",
        "yield",
    ]
    .into_iter()
    .collect();

    assert_eq!(actual, expected);
    assert_eq!(farm["id"].as_u64(), Some(7));
    assert_eq!(farm["crop"].as_str(), Some("wheat"));
    assert_eq!(farm["lineage_id"].as_str(), Some(lineage_id.as_str()));
    assert_eq!(farm["stage"].as_str(), Some("mature"));
    assert_eq!(farm["progress"].as_f64(), Some(1.0));
    assert!(farm["yield"].as_u64().is_some_and(|value| value > 0));
}

#[test]
fn full_payload_exposes_authoritative_settlement_contract() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};

    let mut sim = Simulation::new(45);
    let lineage_id = "settlement-wire".to_string();
    sim.tribes.lineage_names.clear();
    sim.tribes
        .lineage_names
        .insert(lineage_id.clone(), "Harbor Folk".to_string());
    for (index, org) in sim.organisms.iter_mut().enumerate() {
        org.alive = index < 4;
        if org.alive {
            org.lineage_id = lineage_id.clone().into();
            org.x = 100.0 + index as f32;
            org.y = 110.0;
        }
    }
    sim.settlements.buildings.clear();
    for (id, kind, x) in [(1, BuildingKind::House, 100), (2, BuildingKind::Hut, 104)] {
        let mut building = Building::new(id, kind, x, 110, Some(lineage_id.clone()), 1);
        building.condition = 1.0;
        sim.settlements.buildings.push(building);
    }

    let payload = sim.state_json();
    let settlement = payload["settlements"][0].as_object().expect("settlement object");
    let actual: std::collections::BTreeSet<&str> = settlement.keys().map(String::as_str).collect();
    let expected: std::collections::BTreeSet<&str> = [
        "lineage_id",
        "name",
        "tier",
        "tier_name",
        "center",
        "population",
        "building_count",
        "capacity",
        "score",
        "town_center",
    ]
    .into_iter()
    .collect();

    assert_eq!(actual, expected);
    assert_eq!(settlement["lineage_id"].as_str(), Some(lineage_id.as_str()));
    assert_eq!(settlement["name"].as_str(), Some("Harbor Folk"));
    assert_eq!(settlement["tier"].as_u64(), Some(2));
    assert_eq!(settlement["tier_name"].as_str(), Some("hamlet"));
    assert_eq!(settlement["population"].as_u64(), Some(4));
    assert_eq!(settlement["building_count"].as_u64(), Some(2));
    assert_eq!(settlement["capacity"].as_u64(), Some(6));
    assert!(settlement["score"].as_u64().is_some_and(|score| score >= 24));
    assert_eq!(settlement["center"].as_array().map(Vec::len), Some(2));
}

/// The typed buildings section must equal the `json!` objects it replaced,
/// as values and as JSON text, for every kind and for the odd states a
/// building can be in: owned or not, damaged, ruined, repairing, unfinished,
/// NaN damage and condition.
#[test]
fn typed_buildings_match_the_value_reference() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    let mut sim = Simulation::new(42);
    sim.settlements.buildings.clear();
    sim.tick_count = 5_000;
    for (i, kind) in BuildingKind::all().iter().enumerate() {
        let owner = (i % 3 != 0).then(|| format!("lineage-{}", i % 5));
        let mut b = Building::new(
            i as u32 + 1,
            *kind,
            i as i32 * 7 % 600,
            i as i32 * 3 % 300,
            owner,
            12,
        );
        b.condition = match i % 5 {
            0 => 1.0,
            1 => 0.37,
            2 => f32::NAN,
            3 => 0.999,
            _ => 0.0,
        };
        match i % 7 {
            1 => b.damage = 0.3,
            2 => {
                b.damage = 1.0;
                b.ruined_at_tick = Some(4_000);
            }
            3 => {
                b.damage = 0.5;
                b.last_damage_tick = Some(4_960);
                b.last_repair_tick = Some(4_990);
                b.condition = 1.0;
            }
            4 => b.damage = f32::NAN,
            5 => {
                b.damage = 0.0001;
                b.last_repair_tick = Some(1);
            }
            _ => {}
        }
        sim.settlements.buildings.push(b);
    }
    // Shipyards with a hull at each stage on the slip, and one with an empty slip.
    for (n, work) in [None, Some(300), Some(150), Some(0)].into_iter().enumerate() {
        let id = sim.settlements.buildings.len() as u32 + 1;
        let mut b = Building::new(
            id,
            BuildingKind::Shipyard,
            10 + n as i32 * 4,
            20,
            Some("lineage-1".into()),
            12,
        );
        b.condition = 1.0;
        b.hull_work = work;
        sim.settlements.buildings.push(b);
    }
    assert!(sim.settlements.buildings.len() > 50);
    let reference = sim.buildings_value_reference();
    let slips: Vec<_> = reference.as_array().unwrap()[sim.settlements.buildings.len() - 4..]
        .iter()
        .map(|b| b.get("slip").cloned())
        .collect();
    assert_eq!(
        slips,
        vec![None, Some(json!(1)), Some(json!(2)), Some(json!(3))],
        "an empty slip sends nothing; a hull sends its stage"
    );
    let frame = sim.state_frame().into_value();
    assert_eq!(frame["buildings"], reference);
    assert_eq!(
        serde_json::to_string(&frame["buildings"]).unwrap(),
        serde_json::to_string(&reference).unwrap()
    );
    // And the typed section serialises like its `Value`.
    let typed = sim.state_frame();
    let entries = typed.entries();
    let (_, entry) = entries.iter().find(|(k, _)| *k == "buildings").unwrap();
    assert_eq!(
        serde_json::to_string(entry).unwrap(),
        serde_json::to_string(&reference).unwrap()
    );
}

/// `entity_head` moves the grid, organism and animal sections into the
/// frame; the old `json!` construction deep-copied them. On a world that
/// has run for a while both must give the same bytes for every frame kind.
#[test]
fn entity_head_matches_the_deep_copy_reference() {
    use crate::organism::organism::OrgsHotSoa;
    use crate::world::grid::{VP_H, VP_W};
    let mut sim = Simulation::new(42);
    for _ in 0..400 {
        sim.tick();
    }
    let grid = |sim: &Simulation| sim.grid.to_json_viewport(300, 150, VP_W, VP_H, true, true, true);
    let animals: Vec<serde_json::Value> = sim
        .wildlife
        .animals()
        .iter()
        .map(|a| serde_json::to_value(a.to_json(0)).unwrap())
        .collect();
    let animals = serde_json::Value::Array(animals);

    // Full frame: the organism list is a `Value` section.
    let list: Vec<serde_json::Value> = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .map(|o| serde_json::to_value(o.to_json_with(false)).unwrap())
        .collect();
    assert!(!list.is_empty());
    let new = sim
        .entity_head(
            grid(&sim),
            HeadOrganisms::Full(list.clone()),
            animals.clone(),
            true,
        )
        .into_value();
    let old = sim.entity_head_reference(
        serde_json::to_value(grid(&sim)).unwrap(),
        serde_json::Value::Array(list),
        animals.clone(),
        true,
    );
    assert_eq!(new, old);
    assert_eq!(
        serde_json::to_vec(&new).unwrap(),
        serde_json::to_vec(&old).unwrap()
    );

    // Delta frame: the hot arrays stay typed until the encoder.
    let mut soa = OrgsHotSoa::with_capacity(sim.organisms.len());
    for o in sim.organisms.iter_mut().filter(|o| o.alive) {
        soa.push(o, 0.0);
    }
    let hot_value = serde_json::to_value(&soa).unwrap();
    let new = sim
        .entity_head(
            grid(&sim),
            HeadOrganisms::Hot(Box::new(soa)),
            animals.clone(),
            false,
        )
        .into_value();
    let old = sim.entity_head_reference(
        serde_json::to_value(grid(&sim)).unwrap(),
        hot_value,
        animals,
        false,
    );
    assert_eq!(new, old);
    assert_eq!(
        serde_json::to_vec(&new).unwrap(),
        serde_json::to_vec(&old).unwrap()
    );
}

/// A fast-forward emits a frame every few ticks, so the stream may never land on a multiple of 60:
/// the static layers (and tiles) still arrive once 60 ticks have passed since the last frame that
/// carried them, and a deep full in between does not reset that count.
#[test]
fn static_layers_arrive_every_sixty_ticks_whatever_the_emit_cadence() {
    let mut sim = Simulation::new(42);
    let mut carried = Vec::new();
    for round in 1..=60u64 {
        for _ in 0..7 {
            sim.tick();
        }
        if round == 20 {
            let deep = sim.state_json();
            assert!(
                deep["grid"].get("tiles").is_some(),
                "a deep full carries the tiles"
            );
        }
        let frame = sim.state_json_incremental();
        let grid = &frame["grid"];
        if grid.get("trails").is_some() {
            assert!(grid.get("tiles").is_some(), "tiles ride with the static layers");
            assert!(grid.get("fertility_dense").is_some());
            carried.push(sim.tick_count);
        }
    }
    // 420 ticks emitted every 7: one multiple of 60 lands (420), but the layers come every 63.
    assert_eq!(carried, vec![63, 126, 189, 252, 315, 378]);
}

#[test]
fn full_payload_carries_each_nation_with_its_towns_and_relations() {
    use crate::sim::settlements::town::Town;
    use crate::sim::tribes::nations::Nation;
    use crate::sim::war::relations::MemoryKind;

    let mut sim = Simulation::new(46);
    for (index, org) in sim.organisms.iter_mut().enumerate() {
        org.alive = index < 6;
        org.lineage_id = (["east", "west", "far"][index % 3].to_string()).into();
    }
    sim.tribes.lineage_names.insert("far".into(), "Farfolk".into());
    sim.settlements.towns = ["east", "west", "far"]
        .iter()
        .enumerate()
        .map(|(i, l)| Town {
            id: i as u32 + 1,
            lineage: (*l).into(),
            center: [40 + 30 * i as i32, 60],
            streets: Vec::new(),
            founded_tick: 0,
            planned: false,
            growth: 0,
            ..Default::default()
        })
        .collect();
    sim.tribes.crowns.nations.push(Nation {
        id: 2,
        name: "Ovarra".into(),
        capital: 1,
        ruler: "east".into(),
        members: vec!["east".into(), "west".into()],
        colour: 4,
        founded_tick: 7,
        cohesion: 0.9,
        sovereign: None,
    });
    sim.index_nations();
    sim.war
        .scenario()
        .relations
        .remember("east", "far", MemoryKind::Raid, -0.5, 0);

    let payload = sim.state_json();
    let nation = payload["nations"][0].as_object().expect("a nation");
    let keys: std::collections::BTreeSet<&str> = nation.keys().map(String::as_str).collect();
    let expected: std::collections::BTreeSet<&str> = [
        "id",
        "name",
        "colour",
        "capital",
        "capital_at",
        "ruler",
        "members",
        "towns",
        "founded_tick",
        "cohesion",
        "relations",
        "sovereign",
        "claims",
    ]
    .into_iter()
    .collect();
    assert_eq!(keys, expected);
    assert_eq!(nation["name"].as_str(), Some("Ovarra"));
    assert_eq!(nation["colour"].as_u64(), Some(4));
    assert_eq!(nation["capital_at"], serde_json::json!([40, 60]));
    assert_eq!(nation["towns"], serde_json::json!([1, 2]));
    let relation = &nation["relations"][0];
    assert_eq!(relation["with"].as_str(), Some("far"));
    assert_eq!(relation["name"].as_str(), Some("Farfolk"));
    assert!(relation["opinion"].as_f64().is_some_and(|o| o < -0.2));
}

#[test]
fn full_payload_carries_each_town_role_and_what_it_lacks_and_spares() {
    use crate::sim::adapters::economy::send_cargo;
    use crate::sim::economy::trade_routes::CaravanKind;
    use crate::sim::settlements::town::Town;
    use crate::sim::settlements::town_roles::TownRole;

    let mut sim = Simulation::new(47);
    sim.settlements.towns = vec![
        Town {
            id: 1,
            lineage: "east".into(),
            center: [40, 60],
            role: TownRole::Mining,
            short: 0b001,
            spare: 0b100,
            ..Default::default()
        },
        Town {
            id: 2,
            lineage: "east".into(),
            center: [60, 60],
            ..Default::default()
        },
    ];
    sim.economy.clear_caravans();
    assert!(send_cargo(
        &mut sim,
        "east",
        "east",
        [40, 60],
        [60, 60],
        "stone",
        9,
        CaravanKind::Supply
    ));
    let payload = sim.state_json();
    let town = &payload["towns"][0];
    assert_eq!(town["role"].as_str(), Some("mining"));
    assert_eq!(town["short"], serde_json::json!(["food"]));
    assert_eq!(town["spare"], serde_json::json!(["stone"]));
    assert_eq!(payload["towns"][1]["role"].as_str(), Some("mixed"));
    let caravan = &payload["caravans"][0];
    assert_eq!(caravan["kind"].as_str(), Some("supply"));
    assert_eq!(caravan["cargo"].as_str(), Some("stone"));
}

#[test]
fn full_payload_carries_ruins_by_stage_and_refugees_on_the_road() {
    use crate::sim::cosmos::DAY_LENGTH;
    use crate::sim::farming::land_memory::TownRuin;
    use crate::sim::settlements::migration::{Migration, MigrationCause};

    let mut sim = Simulation::new(48);
    sim.tick_count = 25 * DAY_LENGTH;
    sim.farming.land_mut().ruins.push(TownRuin {
        id: 3,
        name: "Wagepu".into(),
        center: [40, 60],
        ..Default::default()
    });
    let walker = sim.organisms[0].id;
    sim.farming.land_mut().migrations.push(Migration {
        id: 1,
        lineage: "east".into(),
        cause: MigrationCause::War,
        members: vec![walker.to_string(), "gone".into()],
        host: "west".into(),
        from: [10, 10],
        to: [12, 10],
        path: vec![[10, 10], [11, 10], [12, 10]],
        ..Default::default()
    });
    let payload = sim.state_json();
    let ruin = &payload["ruins"][0];
    assert_eq!(ruin["stage"].as_str(), Some("foundations"));
    assert_eq!(ruin["name"].as_str(), Some("Wagepu"));
    let migration = &payload["migrations"][0];
    assert_eq!(migration["cause"].as_str(), Some("war"));
    assert_eq!(migration["people"].as_u64(), Some(1));
    assert_eq!(migration["path"], serde_json::json!([10, 10, 11, 10, 12, 10]));
}

/// The facts of one person in an incremental frame, if it reports any.
fn delta_facts(frame: &serde_json::Value, id: &str) -> Option<serde_json::Value> {
    let hot = &frame["organisms_hot"];
    let at = hot["ids"].as_array().unwrap().iter().position(|v| v == id)?;
    hot["facts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row[0] == serde_json::json!(at))
        .map(|row| row[1].clone())
}

/// A rename, a crowning, a sickness or a conversion rides the next delta once, as the person's whole
/// set of facts, so a recovery or a fall from office is told by what is missing.
#[test]
fn a_delta_reports_a_persons_facts_when_they_change_and_only_then() {
    let mut sim = Simulation::new(7);
    sim.tick_count = 5;
    for o in sim.organisms.iter_mut() {
        o.is_leader = false;
        o.sickness.clear();
        o.heritage.follow(None);
        o.knowledge.restore_education(
            o.knowledge.literacy(),
            o.knowledge.schooling_ticks(),
            o.knowledge.university_ticks(),
            vec![],
        );
    }
    sim.state_json_incremental();
    let id = sim.organisms.iter().find(|o| o.alive).unwrap().id;
    let person = |sim: &mut Simulation| sim.organisms.iter().position(|o| o.id == id).unwrap();
    assert_eq!(delta_facts(&sim.state_json_incremental(), id.as_str()), None);

    let i = person(&mut sim);
    let body = format!(r#"{{"cmd":"rename_person","id":"{id}","name":"Mira"}}"#);
    assert!(sim.apply_command_json(&body));
    sim.organisms[i].is_leader = true;
    sim.organisms[i].heritage.devotion(0.304);
    sim.organisms[i].sickness.inflict("plague", 3);
    // The deep full a joiner is handed is not on the stream: the delta still reports the change.
    sim.state_json();
    let facts = delta_facts(&sim.state_json_incremental(), id.as_str()).expect("reported");
    assert_eq!(
        facts,
        serde_json::json!({
            "custom_name": "Mira",
            "diseases": [{ "kind": "plague", "started_tick": 3 }],
            "is_leader": true,
            "piety": 0.3,
        })
    );
    assert_eq!(delta_facts(&sim.state_json_incremental(), id.as_str()), None);

    sim.organisms[i].is_leader = false;
    sim.organisms[i].sickness.clear();
    let facts = delta_facts(&sim.state_json_incremental(), id.as_str()).expect("reported");
    assert_eq!(facts, serde_json::json!({ "custom_name": "Mira", "piety": 0.3 }));

    // Back to nothing at all is a change too.
    sim.organisms[i].custom_name = None;
    sim.organisms[i].heritage.devotion(0.0);
    let facts = delta_facts(&sim.state_json_incremental(), id.as_str()).expect("reported");
    assert_eq!(facts, serde_json::json!({}));
    assert_eq!(delta_facts(&sim.state_json_incremental(), id.as_str()), None);
}

/// The server's stream only ever repeats the shallow full frame, so the facts (and the faiths and
/// governments they go with) have to be on it and not just on the deep one.
#[test]
fn every_full_frame_carries_the_facts_and_what_they_refer_to() {
    let mut sim = Simulation::new(7);
    let id = sim.organisms.iter().find(|o| o.alive).unwrap().id;
    let person = sim.organisms.iter_mut().find(|o| o.id == id).unwrap();
    person.custom_name = Some("Mira".into());
    person.heritage.follow(Some("rel1".into()));
    person.knowledge.restore_education(
        person.knowledge.literacy(),
        person.knowledge.schooling_ticks(),
        person.knowledge.university_ticks(),
        vec!["law".into()],
    );
    person.knowledge.set_literacy(0.71);
    for frame in [sim.state_json_periodic_full(), sim.state_json()] {
        let rows = frame["organisms"].as_array().unwrap();
        let row = rows.iter().find(|o| o["id"] == id.as_str()).unwrap();
        assert_eq!(row["custom_name"], "Mira");
        assert_eq!(row["religion_id"], "rel1");
        assert_eq!(row["degrees"], serde_json::json!(["law"]));
        assert_eq!(row["literacy"], 0.71);
        for absent in ["is_leader", "piety", "diseases"] {
            assert!(row.get(absent).is_none(), "{absent} is at its default");
        }
        assert!(frame["religions"].is_array());
        assert!(frame["governments"].is_array());
    }
}
