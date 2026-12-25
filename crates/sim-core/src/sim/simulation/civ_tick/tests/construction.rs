//! Construction sites, labour, housing, bridges and infrastructure.

use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::targets::devout_target;
use crate::sim::settlements::targets::research_target;
use crate::sim::settlements::targets::DEVOUT_FAITH;
use crate::sim::simulation::HashSet;
use crate::sim::test_support::grass_patch;

#[test]
fn devout_tribes_raise_a_place_of_worship_first() {
    let mut sim = Simulation::new(3);
    let lid = sim.organisms[0].lineage_id;
    let none = HashSet::default();
    assert_eq!(
        devout_target(&sim, &lid, Era::Stone.into(), 10, &none),
        None,
        "not devout yet"
    );
    sim.divine.set_faith(lid.to_string(), DEVOUT_FAITH);
    assert_eq!(
        devout_target(&sim, &lid, Era::Stone.into(), 10, &none),
        Some(BuildingKind::Shrine)
    );
    assert_eq!(
        devout_target(&sim, &lid, Era::Bronze.into(), 40, &none),
        Some(BuildingKind::Temple)
    );
    let mut has_shrine = HashSet::default();
    has_shrine.insert(BuildingKind::Shrine);
    assert_eq!(
        devout_target(&sim, &lid, Era::Bronze.into(), 40, &has_shrine),
        None
    );
    assert_eq!(construction_population_requirement(100, 350), 60);
    assert_eq!(construction_population_requirement(240, 500), 240);
}

#[test]
fn construction_reservation_is_atomic_and_charges_materials_and_wealth() {
    let mut sim = Simulation::new(0xC057);
    sim.organisms.clear();
    let mut builder = test_org("builder", "Builder", "lineage-a", 10.0, 10.0);
    let cost = BuildingKind::Factory.construction_cost();
    builder.belongings.set_wood(cost.wood as u8);
    builder.belongings.set_stone(cost.stone as u8);
    builder.belongings.set_wealth(cost.wealth.saturating_sub(1));
    sim.organisms.push(builder);

    assert!(!reserve_construction_cost(
        &mut sim,
        "lineage-a",
        BuildingKind::Factory
    ));
    assert_eq!(sim.organisms[0].belongings.wood(), cost.wood as u8);
    assert_eq!(sim.organisms[0].belongings.stone(), cost.stone as u8);

    sim.organisms[0].belongings.set_wealth(cost.wealth);
    assert!(reserve_construction_cost(
        &mut sim,
        "lineage-a",
        BuildingKind::Factory
    ));
    assert_eq!(sim.organisms[0].belongings.wood(), 0);
    assert_eq!(sim.organisms[0].belongings.stone(), 0);
    assert_eq!(sim.organisms[0].belongings.wealth(), 0);
}

#[test]
fn invalid_construction_site_does_not_charge_the_lineage() {
    let mut sim = Simulation::new(0x51_7E);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let mut builder = test_org("builder", "Builder", "lineage-a", 10.0, 10.0);
    let cost = BuildingKind::Hut.construction_cost();
    builder.belongings.set_wood(cost.wood as u8);
    builder.belongings.set_stone(cost.stone as u8);
    builder.belongings.set_wealth(cost.wealth);
    sim.organisms.push(builder);

    assert!(!try_start_building(
        &mut sim,
        "lineage-a",
        BuildingKind::Hut,
        -1_000,
        -1_000,
    ));
    assert!(sim.settlements.buildings().is_empty());
    assert_eq!(sim.organisms[0].belongings.wood(), cost.wood as u8);
    assert_eq!(sim.organisms[0].belongings.stone(), cost.stone as u8);
    assert_eq!(sim.organisms[0].belongings.wealth(), cost.wealth);
}

#[test]
fn fallback_construction_site_remains_within_worker_reach() {
    let mut sim = Simulation::new(0x51_7F);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    grass_patch(&mut sim.grid, 5..=35, 5..=15);
    let mut builder = test_org("builder", "Builder", "lineage-a", 10.0, 10.0);
    builder.age = 10_000;
    let cost = BuildingKind::Hut.construction_cost();
    builder.belongings.set_wood(cost.wood as u8);
    builder.belongings.set_stone(cost.stone as u8);
    builder.belongings.set_wealth(cost.wealth);
    sim.organisms.push(builder);
    sim.settlements.buildings_mut().push(Building::new(
        900,
        BuildingKind::Hut,
        28,
        10,
        Some("lineage-b".into()),
        0,
    ));

    assert!(try_start_building(
        &mut sim,
        "lineage-a",
        BuildingKind::Hut,
        28,
        10,
    ));
    let project = sim
        .settlements
        .buildings()
        .iter()
        .find(|building| building.owner_lineage.as_deref() == Some("lineage-a"))
        .expect("reachable fallback project");
    let distance =
        (project.x as f32 - sim.organisms[0].x).abs() + (project.y as f32 - sim.organisms[0].y).abs();
    assert!(distance <= CONSTRUCTION_WORKER_REACH);
}

#[test]
fn builders_walk_to_the_site_before_contributing_labor() {
    let mut sim = Simulation::new(704);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let mut worker = test_org("builder", "Builder", "lineage-a", 20.0, 10.0);
    worker.age = 10_000;
    sim.organisms.push(worker);
    sim.grid.set(9, 10, crate::world::tiles::Tile::Grass);
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Hut,
        10,
        10,
        Some("lineage-a".into()),
        0,
    ));
    tick_building_progress(&mut sim);
    assert_eq!(sim.settlements.buildings()[0].condition, 0.0);
    assert!(sim.organisms[0].journey.is_some());
    sim.organisms[0].x = 9.0;
    tick_building_progress(&mut sim);
    assert!(sim.settlements.buildings()[0].condition > 0.0);
    assert!(sim.organisms[0].thought.contains("building a hut"));
}

#[test]
fn a_lone_crew_works_the_school_before_older_huts_and_wonders() {
    let mut sim = Simulation::new(0x5C01);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let mut worker = test_org("worker", "Worker", "lineage-a", 10.0, 10.0);
    worker.age = 10_000;
    sim.organisms.push(worker);
    // The hut was started first and sits first in the list.
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Hut,
        10,
        10,
        Some("lineage-a".into()),
        0,
    ));
    sim.settlements.buildings_mut().push(Building::new(
        2,
        BuildingKind::School,
        11,
        10,
        Some("lineage-a".into()),
        0,
    ));
    sim.tick_count = 20;
    tick_building_progress(&mut sim);
    assert!(
        sim.settlements.buildings()[1].condition > 0.0,
        "the school got no crew"
    );
    assert_eq!(
        sim.settlements.buildings()[0].condition,
        0.0,
        "the hut took the only worker"
    );
}

#[test]
fn a_lone_crew_finishes_the_market_before_an_older_wall_or_house() {
    let mut sim = Simulation::new(0x5C02);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let mut worker = test_org("worker", "Worker", "lineage-a", 10.0, 10.0);
    worker.age = 10_000;
    sim.organisms.push(worker);
    // A wall and a house were started first; the market came after them.
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Wall,
        10,
        10,
        Some("lineage-a".into()),
        0,
    ));
    sim.settlements.buildings_mut().push(Building::new(
        2,
        BuildingKind::House,
        12,
        10,
        Some("lineage-a".into()),
        0,
    ));
    sim.settlements.buildings_mut().push(Building::new(
        3,
        BuildingKind::Market,
        11,
        10,
        Some("lineage-a".into()),
        10,
    ));
    sim.tick_count = 20;
    tick_building_progress(&mut sim);
    assert!(
        sim.settlements.buildings()[2].condition > 0.0,
        "the market got no crew"
    );
    assert_eq!(
        sim.settlements.buildings()[0].condition,
        0.0,
        "the wall took the only worker"
    );
    assert_eq!(
        sim.settlements.buildings()[1].condition,
        0.0,
        "the house took the only worker"
    );
}

#[test]
fn a_started_craft_or_civic_project_comes_first_until_it_is_too_old() {
    let mut sim = Simulation::new(0x5C03);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    sim.tick_count = 1_000;
    assert!(!civic_project_first(&sim, "lineage-a"), "nothing started yet");
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Market,
        10,
        10,
        Some("lineage-a".into()),
        1_000,
    ));
    assert!(
        civic_project_first(&sim, "lineage-a"),
        "a fresh market holds back homes"
    );
    assert!(
        !civic_project_first(&sim, "lineage-b"),
        "another tribe's market does not"
    );
    sim.settlements.buildings_mut()[0].condition = 1.0;
    assert!(
        !civic_project_first(&sim, "lineage-a"),
        "a finished market no longer holds back homes"
    );
    sim.settlements.buildings_mut()[0].condition = 0.5;
    sim.settlements.buildings_mut()[0].built_at_tick = 1_000 - CIVIC_FIRST_TICKS - 1;
    assert!(
        !civic_project_first(&sim, "lineage-a"),
        "a project no builder finishes cannot stop housing"
    );
    sim.settlements.buildings_mut()[0].built_at_tick = 1_000 - CIVIC_FIRST_TICKS;
    assert!(civic_project_first(&sim, "lineage-a"));
    assert!(!is_civic_project(BuildingKind::House));
    assert!(is_home_kind(BuildingKind::House) && !is_home_kind(BuildingKind::Temple));
}

#[test]
fn a_full_project_limit_does_not_keep_a_farming_tribe_from_the_bakery_it_lacks() {
    let mut sim = Simulation::new(0xBA4E);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    grass_patch(&mut sim.grid, 10..=40, 10..=40);
    for i in 0..12 {
        let mut o = test_org(
            &format!("p{i}"),
            "Person",
            "lineage-a",
            20.0 + (i % 4) as f32,
            20.0 + (i / 4) as f32,
        );
        o.age = 10_000;
        o.belongings.set_wood(60);
        o.belongings.set_stone(60);
        o.belongings.set_wealth(1_000);
        o.discover("agriculture");
        sim.organisms.push(o);
    }
    sim.tribes.enter_era("lineage-a".into(), Era::Bronze);
    // The craft and civic buildings it has, so a bakery is the one it lacks.
    for (id, kind) in [
        (1, BuildingKind::Workshop),
        (2, BuildingKind::Workshop),
        (3, BuildingKind::Forge),
        (4, BuildingKind::Temple),
    ] {
        let mut b = Building::new(id, kind, 30, 30, Some("lineage-a".into()), 0);
        b.condition = 1.0;
        sim.settlements.buildings_mut().push(b);
    }
    // Two recently started houses, inside the abandonment window: the project limit for twelve builders is full. (Palisade
    // pieces have their own small batch and do not count against it.)
    sim.settlements.buildings_mut().push(Building::new(
        5,
        BuildingKind::House,
        20,
        20,
        Some("lineage-a".into()),
        950,
    ));
    sim.settlements.buildings_mut().push(Building::new(
        6,
        BuildingKind::House,
        21,
        20,
        Some("lineage-a".into()),
        950,
    ));
    // A craft goes on the town's plaza corners, and a plaza starts its market first: a finished
    // market means no civic project is waiting, so the bakery is the one that goes outside the limit.
    sim.settlements
        .towns_mut()
        .push(crate::sim::settlements::town::Town {
            lineage: "lineage-a".into(),
            center: [36, 36],
            streets: Vec::new(),
            id: 1,
            founded_tick: 0,
            planned: true,
            growth: 0,
            ..Default::default()
        });
    let mut market = Building::new(7, BuildingKind::Market, 36, 36, Some("lineage-a".into()), 0);
    market.condition = 1.0;
    sim.settlements.buildings_mut().push(market);
    sim.tick_count = 1_000;
    tick_buildings_construct(&mut sim);
    crate::sim::settlements::construction::arrive_at_planned_sites(&mut sim);
    assert!(
        sim.settlements
            .buildings()
            .iter()
            .any(|b| b.kind == BuildingKind::Bakery && b.owner_lineage.as_deref() == Some("lineage-a")),
        "the bakery was not raised outside the full project limit"
    );
}

#[test]
fn the_research_building_a_tribe_lacks_is_always_next() {
    let mut have: HashSet<BuildingKind> = HashSet::default();
    for expect in [
        BuildingKind::School,
        BuildingKind::Library,
        BuildingKind::Observatory,
        BuildingKind::University,
    ] {
        assert_eq!(
            research_target(Era::Renaissance.into(), 45, 350, &have),
            Some(expect)
        );
        have.insert(expect);
    }
    assert_eq!(research_target(Era::Renaissance.into(), 45, 350, &have), None);
    assert_eq!(
        research_target(Era::Iron.into(), 45, 350, &HashSet::default()),
        None
    );
}

#[test]
fn construction_stalls_without_active_workers_then_completes_with_labor() {
    let mut sim = Simulation::new(0x1AB0);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let mut worker = test_org("worker", "Worker", "lineage-a", 50.0, 50.0);
    worker.age = 10_000;
    worker.belongings.set_specialty(Some("builder".into()));
    sim.organisms.push(worker);
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Hut,
        10,
        10,
        Some("lineage-a".into()),
        0,
    ));

    tick_building_progress(&mut sim);
    assert_eq!(sim.settlements.buildings()[0].condition, 0.0);
    assert!(sim.settlements.buildings()[0].occupants.is_empty());

    sim.organisms[0].x = 10.0;
    sim.organisms[0].y = 10.0;
    let starting_energy = sim.organisms[0].energy;
    for tick in 1..=10 {
        sim.tick_count = tick * 20;
        tick_building_progress(&mut sim);
        if sim.settlements.buildings()[0].is_complete() {
            break;
        }
    }
    assert!(sim.settlements.buildings()[0].is_complete());
    assert_eq!(sim.settlements.buildings()[0].built_at_tick, sim.tick_count);
    assert!(sim.settlements.buildings()[0].occupants.is_empty());
    assert!(sim.organisms[0].energy < starting_energy);
    assert!(sim
        .events
        .iter()
        .any(|event| event.etype == "built" && event.detail.contains("hut")));
}

#[test]
fn completed_housing_is_shelter_and_unfinished_projects_are_not() {
    use crate::world::grid::WorldGrid;
    use crate::world::tiles::Tile;

    let mut sim = Simulation::new(0x005E_17E2);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let resident = test_org("resident", "Resident", "lineage-a", 80.0, 80.0);
    sim.organisms.push(resident);
    for y in 75..=85 {
        for x in 75..=85 {
            sim.grid.set(x, y, Tile::Grass);
            sim.grid.structure[WorldGrid::idx(x, y)] = 0.0;
        }
    }

    let mut hut = Building::new(1, BuildingKind::Hut, 81, 80, Some("lineage-a".into()), 0);
    hut.condition = 0.99;
    sim.settlements.buildings_mut().push(hut);

    assert!(!sim.organisms[0].near_shelter(&sim.grid, sim.settlements.buildings()));
    assert!(sim.organisms[0].has_shelter_project_within(sim.settlements.buildings(), 3));

    sim.settlements.buildings_mut()[0].condition = 1.0;
    assert!(sim.organisms[0].near_shelter(&sim.grid, sim.settlements.buildings()));
    assert!(!sim.organisms[0].has_shelter_project_within(sim.settlements.buildings(), 3));

    let mut path = std::env::temp_dir();
    path.push(format!(
        "thehumanbox-shelter-save-test-{}.json",
        std::process::id()
    ));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));

    sim.save_result(&path_s).unwrap();
    let loaded = Simulation::load_or_new(0x0BAD_5EED, &path_s);
    let loaded_resident = loaded
        .organisms
        .iter()
        .find(|org| org.id == "resident")
        .expect("resident survives save/load");
    assert!(loaded_resident.near_shelter(&loaded.grid, loaded.settlements.buildings()));

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
}

#[test]
fn bridge_requires_a_crossing_and_only_changes_terrain_on_completion() {
    use crate::world::grid::{TrailKind, WorldGrid};
    use crate::world::tiles::Tile;

    let mut sim = Simulation::new(0x00B2_1D6E);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let (x, y) = (120, 120);
    for tile_y in y - 2..=y + 4 {
        for tile_x in x - 2..=x + 8 {
            sim.grid.set(tile_x, tile_y, Tile::Grass);
            sim.grid.structure[WorldGrid::idx(tile_x, tile_y)] = 0.0;
        }
    }
    sim.grid.set(x + 1, y, Tile::Water);
    sim.grid.set(x + 2, y, Tile::Water);
    sim.grid.depth[WorldGrid::idx(x + 1, y)] = 0.8;
    sim.grid.depth[WorldGrid::idx(x + 2, y)] = 0.7;

    let mut builder = test_org("bridge-builder", "Builder", "lineage-a", x as f32, y as f32);
    builder.age = 10_000;
    builder.energy = 1.0;
    let cost = BuildingKind::Bridge.construction_cost();
    builder.belongings.set_wood(cost.wood as u8);
    builder.belongings.set_stone(cost.stone as u8);
    builder.belongings.set_wealth(cost.wealth);
    sim.organisms.push(builder);

    assert!(construction_site_is_valid(&sim, BuildingKind::Bridge, x, y));
    assert!(!construction_site_is_valid(&sim, BuildingKind::Bridge, x, y + 2));
    assert!(!construction_site_is_valid(&sim, BuildingKind::Hut, x + 1, y));
    assert!(try_start_building_at(
        &mut sim,
        "lineage-a",
        BuildingKind::Bridge,
        x,
        y
    ));
    assert_eq!(sim.grid.get(x + 1, y), Tile::Water);
    assert_eq!(sim.grid.trail_at(x + 1, y, TrailKind::Path), 0.0);

    sim.settlements.buildings_mut()[0].condition = 0.99;
    sim.tick_count = 20;
    tick_building_progress(&mut sim);

    assert!(sim.settlements.buildings()[0].is_operational());
    for tile_x in x..=x + 3 {
        assert_eq!(sim.grid.trail_at(tile_x, y, TrailKind::Path), 5.0);
    }
    for tile_x in x + 1..=x + 2 {
        assert_eq!(sim.grid.get(tile_x, y), Tile::Sand);
        assert_eq!(sim.grid.depth_at(tile_x, y), 0.0);
        assert!(sim.grid.get(tile_x, y).walkable());
    }

    let mut path = std::env::temp_dir();
    path.push(format!(
        "thehumanbox-bridge-save-test-{}.json",
        std::process::id()
    ));
    let path_s = path.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));

    sim.save_result(&path_s).unwrap();
    let loaded = Simulation::load_or_new(0x0BAD_5EED, &path_s);
    assert!(loaded
        .settlements
        .buildings()
        .iter()
        .any(|building| building.kind == BuildingKind::Bridge && building.is_operational()));
    assert_eq!(loaded.grid.get(x + 1, y), Tile::Sand);
    assert!(loaded.grid.trail_at(x + 1, y, TrailKind::Path) > 0.0);

    let _ = std::fs::remove_file(&path_s);
    let _ = std::fs::remove_file(format!("{}.tmp", path_s));
}

#[test]
fn operational_infrastructure_recovers_after_hydrology_changes() {
    use crate::world::grid::WorldGrid;
    use crate::world::tiles::Tile;

    let mut sim = Simulation::new(0x1AF2_A57A);
    sim.settlements.buildings_mut().clear();
    let (bridge_x, bridge_y) = (140, 140);
    grass_patch(
        &mut sim.grid,
        bridge_x - 2..=bridge_x + 8,
        bridge_y - 2..=bridge_y + 6,
    );

    let mut bridge = Building::new(
        1,
        BuildingKind::Bridge,
        bridge_x,
        bridge_y,
        Some("lineage-a".into()),
        1,
    );
    bridge.condition = 1.0;
    sim.settlements.buildings_mut().push(bridge);
    sim.grid.set(bridge_x + 1, bridge_y, Tile::Water);
    sim.grid.set(bridge_x + 2, bridge_y, Tile::Flooded);
    sim.grid.depth[WorldGrid::idx(bridge_x + 1, bridge_y)] = 0.8;
    sim.grid.depth[WorldGrid::idx(bridge_x + 2, bridge_y)] = 0.6;

    let well_x = bridge_x;
    let well_y = bridge_y + 3;
    let mut well = Building::new(2, BuildingKind::Well, well_x, well_y, Some("lineage-a".into()), 1);
    well.condition = 1.0;
    sim.settlements.buildings_mut().push(well);
    sim.grid.set(well_x, well_y, Tile::Grass);
    sim.grid.depth[WorldGrid::idx(well_x, well_y)] = 0.9;

    let unfinished_x = well_x + 3;
    let mut unfinished_well = Building::new(
        3,
        BuildingKind::Well,
        unfinished_x,
        well_y,
        Some("lineage-a".into()),
        1,
    );
    unfinished_well.condition = 0.99;
    sim.settlements.buildings_mut().push(unfinished_well);
    sim.grid.set(unfinished_x, well_y, Tile::Grass);

    reconcile_operational_infrastructure(&mut sim);

    for tile_x in bridge_x..bridge_x + 4 {
        assert!(sim.grid.get(tile_x, bridge_y).walkable());
        assert_eq!(sim.grid.depth_at(tile_x, bridge_y), 0.0);
    }
    assert_eq!(sim.grid.get(well_x, well_y), Tile::Water);
    assert_eq!(sim.grid.depth_at(well_x, well_y), 0.0);
    assert_eq!(sim.grid.get(unfinished_x, well_y), Tile::Grass);
}

#[test]
fn incomplete_buildings_grant_no_aura() {
    let mut sim = Simulation::new(0xA0AA);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let mut patient = test_org("patient", "Patient", "lineage-a", 10.0, 10.0);
    patient.sickness.set_infection(0.8);
    patient.health = 0.5;
    sim.organisms.push(patient);
    let mut hospital = Building::new(1, BuildingKind::Hospital, 10, 10, Some("lineage-a".into()), 0);
    hospital.condition = 0.99;
    sim.settlements.buildings_mut().push(hospital);

    tick_building_auras(&mut sim);
    assert_eq!(sim.organisms[0].sickness.infection(), 0.8);
    assert_eq!(sim.organisms[0].health, 0.5);

    sim.settlements.buildings_mut()[0].condition = 1.0;
    tick_building_auras(&mut sim);
    assert!(sim.organisms[0].sickness.infection() < 0.8);
    assert!(sim.organisms[0].health > 0.5);

    sim.organisms[0].sickness.set_infection(0.8);
    sim.organisms[0].health = 0.5;
    sim.settlements.buildings_mut()[0].decorative = true;
    tick_building_auras(&mut sim);
    assert_eq!(sim.organisms[0].sickness.infection(), 0.8);
    assert_eq!(sim.organisms[0].health, 0.5);
}

#[test]
fn a_project_no_builder_can_reach_moves_to_where_the_tribe_lives() {
    let mut sim = Simulation::new(0x57A1);
    sim.settlements.buildings_mut().clear();
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 45..=75, 45..=75);
    let mut builder = test_org("builder", "Builder", "lineage-a", 60.0, 60.0);
    builder.age = 10_000;
    sim.organisms.push(builder);
    // A workshop its builders started long ago, far from everyone now.
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Workshop,
        10,
        10,
        Some("lineage-a".into()),
        1,
    ));

    relocate_stalled_projects(&mut sim, "lineage-a");

    let moved = &sim.settlements.buildings()[0];
    let distance = (moved.x - 60).abs() + (moved.y - 60).abs();
    assert!(
        distance <= CONSTRUCTION_WORKER_REACH as i32,
        "stalled project still {distance} tiles from the tribe"
    );
    assert_eq!(moved.condition, 0.0, "no progress was made, none is lost");
}

/// The site search as it ran before it gathered its buildings once: each ring
/// tile goes through the single-site rules in turn.
fn reference_site(
    sim: &Simulation,
    lineage: &str,
    kind: BuildingKind,
    preferred_x: i32,
    preferred_y: i32,
) -> Option<(i32, i32)> {
    let (width, height) = kind.footprint();
    let ok = |x: i32, y: i32| {
        construction_site_is_valid(sim, kind, x, y)
            && automatic_site_has_clearance(sim, kind, x, y)
            && !(y..y + i32::from(height)).any(|cy| {
                (x..x + i32::from(width)).any(|cx| crate::sim::settlements::town::town_reserved(sim, cx, cy))
            })
            && construction_site_has_reachable_worker(sim, lineage, x, y)
    };
    if ok(preferred_x, preferred_y) {
        return Some((preferred_x, preferred_y));
    }
    for radius in 1i32..=12 {
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx.abs() != radius && dy.abs() != radius {
                    continue;
                }
                if ok(preferred_x + dx, preferred_y + dy) {
                    return Some((preferred_x + dx, preferred_y + dy));
                }
            }
        }
    }
    None
}

/// Runs `seed` and, every `every` ticks from `from` to `to`, checks that the
/// site search picks the tile the single-site rules pick. Probes sit around
/// each tribe's centre and beside standing buildings, where overlap, clearance,
/// the ring edge and town plazas and streets all decide the answer. Returns
/// (sites compared, sites found, checkpoints where some town had a plaza).
fn check_site_search_parity(seed: u64, from: u64, to: u64, every: u64) -> (usize, usize, usize) {
    let kinds = [
        BuildingKind::House,
        BuildingKind::Hut,
        BuildingKind::Fence,
        BuildingKind::Wall,
        BuildingKind::Bridge,
        BuildingKind::Temple,
        BuildingKind::Market,
        BuildingKind::Manor,
        BuildingKind::Castle,
    ];
    let mut sim = Simulation::new(seed);
    let (mut compared, mut found, mut with_plazas) = (0, 0, 0);
    while sim.tick_count < to {
        sim.tick();
        if sim.tick_count < from || !crate::sim::beat::falls(sim.tick_count, every) {
            continue;
        }
        if !sim.settlements.towns().is_empty() {
            with_plazas += 1;
        }
        let mut lineages: Vec<String> = sim
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| o.lineage_id.to_string())
            .collect();
        lineages.sort();
        lineages.dedup();
        let mut probes: Vec<(String, i32, i32)> = Vec::new();
        for lid in &lineages {
            let (cx, cy) = lineage_center(&sim, lid);
            if (cx, cy) == (0, 0) {
                continue;
            }
            for dy in (-14..=14).step_by(7) {
                for dx in (-14..=14).step_by(7) {
                    probes.push((lid.clone(), cx + dx, cy + dy));
                }
            }
        }
        for building in sim
            .settlements
            .buildings()
            .iter()
            .filter(|b| !b.decorative)
            .take(40)
        {
            if let Some(lid) = lineages.first() {
                probes.push((lid.clone(), building.x + 1, building.y));
                probes.push((lid.clone(), building.x, building.y + 2));
            }
        }
        for (lid, x, y) in &probes {
            for &kind in &kinds {
                let expected = reference_site(&sim, lid, kind, *x, *y);
                assert_eq!(
                    find_construction_site(&sim, lid, kind, *x, *y),
                    expected,
                    "seed {seed} tick {} lineage {lid} {kind:?} preferred ({x}, {y})",
                    sim.tick_count
                );
                compared += 1;
                found += usize::from(expected.is_some());
            }
        }
    }
    (compared, found, with_plazas)
}

/// The long run: four seeds to tick 18000, checked every 240 ticks. It takes
/// several minutes in release, so run it on demand with
/// `cargo test --release -p sim-core site_search_matches_the_single_site_rules_to_tick_18000 -- --ignored --nocapture`.
#[test]
#[ignore = "several minutes in release, run on demand"]
fn site_search_matches_the_single_site_rules_to_tick_18000() {
    for seed in [42u64, 1337, 2026, 7] {
        let (compared, found, with_plazas) = check_site_search_parity(seed, 1_500, 18_000, 240);
        eprintln!("seed {seed}: compared {compared}, found {found}, checkpoints with a plaza {with_plazas}");
        assert!(with_plazas > 0, "seed {seed} never had a town plaza");
    }
}

#[test]
fn a_house_site_skips_the_plaza_it_was_placed_on() {
    // A tribe of ten standing on its own plaza centre, with no buildings. The
    // single-site rules keep the plaza open, so the house goes beside it.
    let mut sim = Simulation::new(0x5117);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    // The first open ground with a clear square around it, so the plaza sits on land.
    let (cx, cy) = (30..270)
        .flat_map(|y| (30..570).map(move |x| (x, y)))
        .find(|&(x, y)| (-3..=3).all(|dy| (-3..=3).all(|dx| sim.grid.get(x + dx, y + dy).road_ground())))
        .expect("open ground for a plaza");
    for i in 0..10 {
        let mut org = test_org(
            &format!("plaza-{i}"),
            "Person",
            "plaza-town",
            cx as f32,
            cy as f32,
        );
        org.age = 10_000;
        org.belongings.set_wood(10);
        org.belongings.set_stone(10);
        sim.organisms.push(org);
    }
    sim.settlements
        .towns_mut()
        .push(crate::sim::settlements::town::Town {
            lineage: "plaza-town".into(),
            center: [cx, cy],
            streets: Vec::new(),
            id: 1,
            founded_tick: 0,
            planned: true,
            growth: 0,
            ..Default::default()
        });
    let expected = reference_site(&sim, "plaza-town", BuildingKind::House, cx, cy);
    let found = find_construction_site(&sim, "plaza-town", BuildingKind::House, cx, cy);
    assert_eq!(found, expected);
    let (x, y) = found.expect("a house site beside the plaza");
    let (width, height) = BuildingKind::House.footprint();
    for cy in y..y + i32::from(height) {
        for cx in x..x + i32::from(width) {
            assert!(
                !crate::sim::settlements::town::town_reserved(&sim, cx, cy),
                "house at ({x}, {y}) covers plaza tile ({cx}, {cy})"
            );
        }
    }
}

#[test]
fn a_rich_town_raises_a_manor_and_a_poor_one_does_not() {
    let mut sim = Simulation::new(0x3A);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    for (lineage, wealth) in [("rich", 12), ("poor", 5)] {
        for i in 0..30 {
            let mut org = test_org(&format!("{lineage}-{i}"), "Person", lineage, 10.0, 10.0);
            org.belongings.set_wealth(wealth);
            org.belongings.set_wood(10);
            org.belongings.set_stone(10);
            sim.organisms.push(org);
        }
    }
    assert!(
        wants_manor(&sim, "rich", Era::Medieval.into(), 30),
        "a rich town of thirty wants a manor"
    );
    assert!(
        !wants_manor(&sim, "poor", Era::Medieval.into(), 30),
        "a poor town keeps to cheaper homes"
    );
    assert!(
        !wants_manor(&sim, "rich", Era::Iron.into(), 30),
        "no manors before the Medieval age"
    );
    assert!(
        !wants_manor(&sim, "rich", Era::Medieval.into(), 12),
        "a village of twelve builds no manor"
    );
    // One manor per twenty-four people: a second waits until the town has grown.
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Manor,
        20,
        20,
        Some("rich".into()),
        0,
    ));
    assert!(wants_manor(&sim, "rich", Era::Medieval.into(), 30));
    assert!(!wants_manor(&sim, "rich", Era::Medieval.into(), 24));
}

/// A tribe of ten with a plaza on open ground, in the given era.
fn plaza_town(seed: u64, lineage: &str, era: Era) -> Simulation {
    let mut sim = Simulation::new(seed);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    let (cx, cy) = (30..270)
        .flat_map(|y| (30..570).map(move |x| (x, y)))
        .find(|&(x, y)| (-3..=3).all(|dy| (-3..=3).all(|dx| sim.grid.get(x + dx, y + dy).road_ground())))
        .expect("open ground for a plaza");
    for i in 0..10 {
        let mut org = test_org(&format!("{lineage}-{i}"), "Person", lineage, cx as f32, cy as f32);
        org.age = 10_000;
        org.belongings.set_wood(10);
        org.belongings.set_stone(10);
        sim.organisms.push(org);
    }
    sim.settlements
        .towns_mut()
        .push(crate::sim::settlements::town::Town {
            lineage: lineage.into(),
            center: [cx, cy],
            streets: Vec::new(),
            id: 1,
            founded_tick: 0,
            planned: true,
            growth: 0,
            ..Default::default()
        });
    sim.tribes.enter_era(lineage.into(), era);
    sim
}

#[test]
fn a_classical_town_puts_a_fountain_in_its_plaza_and_the_basin_holds_water() {
    use crate::world::tiles::Tile;
    let mut sim = plaza_town(0xF0_07, "fountain-town", Era::Classical);
    // Establish the civic prerequisites so this pass can focus on the fountain.
    for (id, kind) in [(10, BuildingKind::Workshop), (11, BuildingKind::Market)] {
        let mut b = Building::new(id, kind, 10 * id as i32, 10, Some("fountain-town".into()), 0);
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    let (cx, cy) = (
        sim.settlements.towns()[0].center[0],
        sim.settlements.towns()[0].center[1],
    );
    tick_buildings_construct(&mut sim);
    let fountain = sim
        .settlements
        .buildings()
        .iter()
        .find(|b| b.kind == BuildingKind::Fountain)
        .expect("a fountain is started on the plaza");
    assert_eq!(
        (fountain.x, fountain.y),
        (cx, cy),
        "the fountain stands on the plaza centre"
    );
    for _ in 0..40 {
        tick_building_progress(&mut sim);
    }
    assert!(
        sim.settlements
            .buildings()
            .iter()
            .any(|b| b.kind == BuildingKind::Fountain && b.is_complete()),
        "the fountain is finished by the people on the plaza"
    );
    assert_eq!(sim.grid.get(cx, cy), Tile::Water, "the finished basin is water");
    // One fountain per town: a later pass starts no second one.
    tick_buildings_construct(&mut sim);
    assert_eq!(
        sim.settlements
            .buildings()
            .iter()
            .filter(|b| b.kind == BuildingKind::Fountain)
            .count(),
        1
    );
}

#[test]
fn a_bronze_town_has_no_fountain_yet() {
    let mut sim = plaza_town(0xF0_08, "bronze-town", Era::Bronze);
    for _ in 0..4 {
        tick_buildings_construct(&mut sim);
    }
    assert!(
        !sim.settlements
            .buildings()
            .iter()
            .any(|b| b.kind == BuildingKind::Fountain),
        "no fountain before the classical age"
    );
}

#[test]
fn a_clan_short_of_beds_in_the_iron_age_raises_a_longhouse() {
    let mut sim = Simulation::new(0x4C);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    for i in 0..12 {
        let mut org = test_org(&format!("clan-{i}"), "Person", "clan", 10.0, 10.0);
        org.belongings.set_wood(200);
        org.belongings.set_stone(200);
        sim.organisms.push(org);
    }
    assert!(
        wants_longhouse(&sim, "clan", Era::Iron.into(), 12),
        "a clan of twelve with no beds raises a longhouse"
    );
    assert!(
        !wants_longhouse(&sim, "clan", Era::Bronze.into(), 12),
        "no longhouses before the Iron age"
    );
    // Two houses seat eight, four short of twelve: still a longhouse.
    for id in 1..=2 {
        sim.settlements.buildings_mut().push(Building::new(
            id,
            BuildingKind::House,
            20,
            20,
            Some("clan".into()),
            0,
        ));
    }
    assert!(wants_longhouse(&sim, "clan", Era::Iron.into(), 12));
    // Three houses seat twelve: nobody is four beds short, so no longhouse.
    sim.settlements.buildings_mut().push(Building::new(
        3,
        BuildingKind::House,
        24,
        20,
        Some("clan".into()),
        0,
    ));
    assert!(
        !wants_longhouse(&sim, "clan", Era::Iron.into(), 12),
        "a clan with beds for all does not"
    );
}

#[test]
fn building_is_learned_on_site_from_the_work_and_from_the_crew() {
    use crate::organism::skills::Skill;
    let mut sim = Simulation::new(0x1AB1);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    for (id, skill) in [("master", 0.9), ("hand", 0.0)] {
        let mut worker = test_org(id, id, "lineage-a", 10.0, 10.0);
        worker.age = 10_000;
        worker.energy = 1.0;
        worker.skills.set(Skill::Building, skill);
        sim.organisms.push(worker);
    }
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Temple,
        10,
        10,
        Some("lineage-a".into()),
        0,
    ));
    sim.tick_count = 20;
    assert!(BuildingKind::Temple.construction_crew_capacity() >= 2);
    tick_building_progress(&mut sim);
    let hand = sim.organisms[1].skills.level(Skill::Building);
    assert!(hand > 0.0, "a pass of work is building practice");

    // Alone on a site, the same work teaches a raw hand less than beside a master.
    let mut solo = Simulation::new(0x1AB1);
    solo.organisms.clear();
    solo.settlements.buildings_mut().clear();
    let mut worker = test_org("hand", "hand", "lineage-a", 10.0, 10.0);
    worker.age = 10_000;
    worker.energy = 1.0;
    solo.organisms.push(worker);
    solo.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Temple,
        10,
        10,
        Some("lineage-a".into()),
        0,
    ));
    solo.tick_count = 20;
    tick_building_progress(&mut solo);
    assert!(hand > solo.organisms[0].skills.level(Skill::Building));
}

/// A dry field with a lake whose west shore is column `shore_x` (water from there east).
fn lakeside(shore_x: i32) -> Simulation {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(0xD0C5);
    sim.settlements.buildings_mut().clear();
    for y in 60..120 {
        for x in 60..160 {
            sim.grid
                .set(x, y, if x >= shore_x { Tile::Water } else { Tile::Grass });
        }
    }
    sim
}

#[test]
fn harbour_buildings_need_open_water_along_an_edge() {
    let sim = lakeside(100);
    for kind in [
        BuildingKind::Dock,
        BuildingKind::Port,
        BuildingKind::Marina,
        BuildingKind::Lighthouse,
    ] {
        let (w, _) = kind.footprint();
        let beside = 100 - i32::from(w);
        assert!(
            construction_site_is_valid(&sim, kind, beside, 80),
            "{kind:?} right on the shore"
        );
        assert!(
            !construction_site_is_valid(&sim, kind, beside - 6, 80),
            "{kind:?} inland"
        );
    }
    // Ordinary buildings keep standing inland.
    assert!(construction_site_is_valid(&sim, BuildingKind::House, 70, 80));
}

#[test]
fn one_wet_tile_is_not_a_shore() {
    use crate::world::tiles::Tile;
    let mut sim = lakeside(200);
    sim.grid.set(92, 80, Tile::Water);
    assert_eq!(sim.grid.open_water_around(90, 80, 2, 2), 1);
    assert!(!construction_site_is_valid(&sim, BuildingKind::Dock, 90, 80));
}

#[test]
fn a_harbour_is_aimed_at_the_nearest_shore_and_found_there() {
    let mut sim = lakeside(100);
    sim.organisms.clear();
    let mut builder = test_org("builder", "Builder", "lineage-a", 96.0, 80.0);
    builder.age = 10_000;
    builder.health = 1.0;
    sim.organisms.push(builder);
    let point =
        crate::sim::settlements::town::shore_point(&sim, BuildingKind::Dock, (80, 80)).expect("a shore");
    assert_eq!(
        point,
        (98, 80),
        "the corner of a dock on the dry shore straight east of the centre, its side on the water"
    );
    let (x, y) = find_construction_site(&sim, "lineage-a", BuildingKind::Dock, point.0, point.1)
        .expect("a shore site in reach of the builder");
    assert!(
        sim.grid.open_water_around(x, y, 2, 2) >= crate::sim::settlements::buildings::SHORE_WATER_TILES,
        "site ({x}, {y}) sits on the shore"
    );
}

#[test]
fn water_only_at_the_corners_is_not_a_shore() {
    use crate::world::tiles::Tile;
    let mut sim = lakeside(200);
    for (x, y) in [(89, 79), (92, 79), (89, 82)] {
        sim.grid.set(x, y, Tile::Water);
    }
    assert_eq!(sim.grid.open_water_around(90, 80, 2, 2), 3);
    assert_eq!(sim.grid.open_water_on_sides(90, 80, 2, 2), 0);
    assert!(!construction_site_is_valid(&sim, BuildingKind::Dock, 90, 80));
}

#[test]
fn a_harbour_does_not_stand_on_ice() {
    use crate::world::tiles::Tile;
    let mut sim = lakeside(100);
    assert!(construction_site_is_valid(&sim, BuildingKind::Dock, 98, 80));
    sim.grid.set(99, 80, Tile::Ice);
    assert!(
        !construction_site_is_valid(&sim, BuildingKind::Dock, 98, 80),
        "half the footprint is frozen lake"
    );
}

#[test]
fn a_cramped_shore_is_passed_over_for_one_a_harbour_fits() {
    use crate::world::tiles::Tile;
    let mut sim = lakeside(100);
    // The shore straight east is a one-tile gap in a row of huts; the harbour fits further down the coast.
    for y in 70..=90 {
        sim.grid.set(99, y, Tile::Hut);
        sim.grid.set(98, y, Tile::Hut);
    }
    sim.grid.set(99, 80, Tile::Grass);
    let point =
        crate::sim::settlements::town::shore_point(&sim, BuildingKind::Dock, (80, 80)).expect("a shore");
    assert!(
        construction_terrain_is_valid(&sim, BuildingKind::Dock, point.0, point.1),
        "{point:?} fits a dock"
    );
    assert!((point.1 - 80).abs() > 10, "{point:?} is past the huts");
}

#[test]
fn a_built_up_shore_is_passed_over_for_a_free_one() {
    let mut sim = lakeside(100);
    // Warehouses line the shore near the town; the dock goes past them.
    for (i, y) in (66..=94).step_by(2).enumerate() {
        sim.settlements.buildings_mut().push(Building::new(
            2000 + i as u32,
            BuildingKind::Warehouse,
            98,
            y,
            None,
            0,
        ));
    }
    let point =
        crate::sim::settlements::town::shore_point(&sim, BuildingKind::Dock, (80, 80)).expect("a shore");
    assert!(
        construction_site_is_valid(&sim, BuildingKind::Dock, point.0, point.1),
        "{point:?} is free shore"
    );
    assert!((point.1 - 80).abs() > 14, "{point:?} is past the warehouses");
}

#[test]
fn a_town_street_on_the_shore_is_passed_over() {
    let mut sim = lakeside(100);
    // A town's street runs along the shore near the centre; the dock goes past it.
    sim.settlements
        .towns_mut()
        .push(crate::sim::settlements::town::Town {
            lineage: "lineage-a".into(),
            center: [96, 80],
            streets: (66..=94)
                .map(|y| [98, y])
                .chain((66..=94).map(|y| [99, y]))
                .collect(),
            id: 1,
            founded_tick: 0,
            planned: true,
            growth: 0,
            ..Default::default()
        });
    let point =
        crate::sim::settlements::town::shore_point(&sim, BuildingKind::Dock, (80, 80)).expect("a shore");
    assert!(
        !(point.1..point.1 + 2)
            .any(|y| (point.0..point.0 + 2).any(|x| crate::sim::settlements::town::town_reserved(&sim, x, y))),
        "{point:?} keeps off the street"
    );
}

#[test]
fn no_building_goes_up_on_a_road_or_a_rail_line() {
    use crate::world::grid::{WorldGrid, ROAD_NONE, ROAD_RAIL, ROAD_TRACK};

    let mut sim = Simulation::new(0x7A_11);
    sim.organisms.clear();
    sim.settlements.buildings_mut().clear();
    grass_patch(&mut sim.grid, 40..=60, 40..=60);
    for x in 40..=60 {
        sim.grid.road[WorldGrid::idx(x, 50)] = ROAD_RAIL;
        sim.grid.road[WorldGrid::idx(x, 45)] = ROAD_TRACK;
    }
    assert!(!construction_site_is_valid(&sim, BuildingKind::Hut, 50, 50));
    assert!(!construction_site_is_valid(&sim, BuildingKind::House, 50, 49));
    assert!(!construction_site_is_valid(&sim, BuildingKind::Hut, 50, 45));
    assert!(!construction_site_is_valid(&sim, BuildingKind::Gate, 50, 50));
    assert!(construction_site_is_valid(&sim, BuildingKind::Gate, 50, 45));
    assert!(construction_site_is_valid(&sim, BuildingKind::Hut, 50, 52));

    let mut builder = test_org("builder", "Builder", "lineage-a", 50.0, 50.0);
    builder.age = 10_000;
    builder.belongings.set_wood(200);
    builder.belongings.set_stone(200);
    builder.belongings.set_wealth(200);
    sim.organisms.push(builder);
    let (x, y) =
        find_construction_site(&sim, "lineage-a", BuildingKind::House, 50, 50).expect("a site off the line");
    let (w, h) = BuildingKind::House.footprint();
    for ty in y..y + i32::from(h) {
        for tx in x..x + i32::from(w) {
            assert_eq!(sim.grid.road_at(tx, ty), ROAD_NONE, "{tx},{ty} is a way");
        }
    }
}

#[test]
fn a_bank_pays_its_traders_but_not_teens_barred_from_work() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
    for banned in [false, true] {
        let mut sim = Simulation::new(0xA0AA);
        sim.organisms.clear();
        sim.settlements.buildings_mut().clear();
        for (id, age) in [("teen", 1200), ("adult", 2000)] {
            let mut o = test_org(id, id, "lineage-a", 10.0, 10.0);
            (o.age, o.max_age) = (age, 4000);
            o.belongings.set_wealth(0);
            o.belongings.set_specialty(Some("merchant".into()));
            sim.organisms.push(o);
        }
        let mut bank = Building::new(1, BuildingKind::Bank, 10, 10, Some("lineage-a".into()), 0);
        bank.condition = 1.0;
        sim.settlements.buildings_mut().push(bank);
        let mut government = Government::new("lineage-a".into(), GovernmentKind::Republic, 0);
        if banned {
            government.laws.push(Law {
                kind: LawKind::ChildLabour,
                enacted_tick: 0,
            });
        }
        sim.tribes.establish("lineage-a".into(), government);
        tick_building_auras(&mut sim);
        assert_eq!(sim.organisms[0].belongings.wealth(), u32::from(!banned));
        assert_eq!(sim.organisms[1].belongings.wealth(), 1);
    }
}

#[test]
fn no_building_covers_a_mountain_tile() {
    use crate::world::tiles::Tile;
    for kind in [
        BuildingKind::House,
        BuildingKind::Castle,
        BuildingKind::Mine,
        BuildingKind::SawMill,
        BuildingKind::Plaza,
        BuildingKind::FoodCart,
        BuildingKind::Tent,
    ] {
        let mut sim = lakeside(100);
        assert!(
            construction_site_is_valid(&sim, kind, 70, 80),
            "{kind:?} on open land"
        );
        // One corner on the rock is enough to refuse it; right beside the rock is fine.
        let (w, h) = kind.footprint();
        let (right, bottom) = (70 + i32::from(w), 80 + i32::from(h));
        sim.grid.set(right, bottom - 1, Tile::Rock);
        assert!(
            construction_site_is_valid(&sim, kind, 70, 80),
            "{kind:?} at the foot"
        );
        sim.grid.set(right - 1, bottom - 1, Tile::Rock);
        assert!(
            !construction_site_is_valid(&sim, kind, 70, 80),
            "{kind:?} on the rock"
        );
    }
}
