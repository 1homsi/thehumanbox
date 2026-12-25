use super::*;
use crate::sim::settlements::town::Town;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{hut, town};
use crate::world::grid::WorldGrid;
use crate::world::tiles::Biome;

fn world(people: usize, at: [i32; 2]) -> Simulation {
    let mut sim = Simulation::new(51);
    sim.organisms.truncate(people);
    for (k, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.age = o.max_age / 3;
        o.lineage_id = "clan".into();
        o.x = (at[0] + (k % 3) as i32) as f32;
        o.y = (at[1] + (k / 3) as i32) as f32;
        o.home_x = o.x;
        o.home_y = o.y;
    }
    sim.tribes.name_tribe("clan".into(), "Clanfolk".into());
    sim.settlements.towns_mut().clear();
    sim.settlements.buildings_mut().clear();
    sim.farming.farms.clear();
    sim.farming.land = Default::default();
    for y in at[1] - 25..=at[1] + 25 {
        for x in at[0] - 25..=at[0] + 25 {
            sim.grid.set(x, y, Tile::Grass);
            sim.grid.road[WorldGrid::idx(x, y)] = ROAD_NONE;
            sim.grid.biome[WorldGrid::idx(x, y)] = Biome::Forest as u8;
        }
    }
    sim
}

#[test]
fn a_town_thins_the_forest_round_it_and_the_trees_come_back_once_it_is_gone() {
    let at = [100, 100];
    let mut sim = world(8, at);
    *sim.settlements.towns_mut() = vec![Town {
        planned: true,
        ..town(1, "clan", at)
    }];
    for _ in 0..40 {
        tick_forests(&mut sim);
    }
    let cleared = sim.farming.land.cleared.len();
    assert!(cleared >= 10, "cleared {cleared}");
    assert!(sim
        .farming
        .land
        .cleared
        .iter()
        .all(|c| chebyshev(c.at, at) <= CLEAR_REACH));
    assert!(sim
        .farming
        .land
        .cleared
        .iter()
        .all(|c| sim.grid.biome_at(c.at[0], c.at[1]) == Biome::Grassland));
    sim.tick_count = REGROW_TICKS + LAND_PHASE + 10 * LAND_STEP;
    sim.tick_land_memory();
    assert_eq!(
        sim.farming.land.cleared.len(),
        cleared,
        "a living town keeps its clearings"
    );
    sim.settlements.towns_mut().clear();
    sim.tick_land_memory();
    assert!(sim.farming.land.cleared.is_empty());
    assert_eq!(sim.farming.land.stats.forest_regrown as usize, cleared);
    assert_eq!(sim.grid.biome_at(at[0] + 1, at[1]), Biome::Forest);
}

#[test]
fn an_empty_town_falls_to_ruin_by_stages_and_grass_covers_it() {
    let at = [100, 100];
    let mut sim = world(1, at);
    sim.organisms[0].alive = false;
    sim.tick_count = 5 * DAY_LENGTH;
    sim.note_abandoned_towns(&[
        Town {
            planned: true,
            ..town(7, "clan", at)
        },
        town(8, "clan", [140, 100]),
    ]);
    assert_eq!(
        sim.farming.land.ruins.len(),
        1,
        "only a planned town leaves a ruin"
    );
    let ruin = sim.farming.land.ruins[0].clone();
    assert_eq!(ruin.stage(sim.tick_count), 0);
    assert_eq!(ruin.stage(sim.tick_count + 6 * DAY_LENGTH), 1);
    assert_eq!(ruin.stage(sim.tick_count + 21 * DAY_LENGTH), 2);
    assert_eq!(ruin.stage(sim.tick_count + 41 * DAY_LENGTH), 3);
    let mut hall = hut(5, at[0] + 3, at[1], "clan", 0);
    hall.damage = 1.0;
    hall.ruined_at_tick = Some(sim.tick_count);
    sim.settlements.buildings_mut().push(hall);
    let start = sim.tick_count;
    sim.tick_count = start + 30 * DAY_LENGTH - start % DAY_LENGTH + LAND_PHASE;
    sim.tick_land_memory();
    assert_eq!(sim.farming.land.ruins.len(), 1);
    sim.tick_count += 15 * DAY_LENGTH;
    sim.tick_land_memory();
    assert!(sim.farming.land.ruins.is_empty());
    assert!(
        sim.settlements.buildings().is_empty(),
        "the fallen hut is gone under the grass"
    );
    assert_eq!(sim.farming.land.stats.ruins_overgrown, 1);
    assert!(sim.events.iter().any(|e| e.detail.contains("stands empty")));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("Grass has grown over")));
}

#[test]
fn a_new_town_near_a_ruin_is_built_in_it() {
    let at = [100, 100];
    let mut sim = world(4, at);
    sim.tribes.name_tribe("old".into(), "Oldfolk".into());
    sim.farming.land.ruins.push(TownRuin {
        id: 3,
        lineage: "old".into(),
        name: "Oldfolk".into(),
        center: [108, 104],
        abandoned_tick: 0,
        role: TownRole::Mining,
    });
    assert_eq!(sim.resettle_ruin("clan", [140, 140]), None);
    assert_eq!(sim.resettle_ruin("clan", at), Some([108, 104]));
    assert!(sim.farming.land.ruins.is_empty());
    assert_eq!(sim.farming.land.stats.ruins_resettled, 1);
    assert!(sim.events.iter().any(|e| e
        .detail
        .contains("settled in the ruins of an old town of the Oldfolk")));
    sim.farming.land.ruins.push(TownRuin {
        id: 4,
        lineage: "old".into(),
        name: "Oldfolk".into(),
        center: [60, 60],
        abandoned_tick: 0,
        role: TownRole::Farming,
    });
    *sim.settlements.towns_mut() = vec![Town {
        planned: true,
        ..town(5, "clan", [64, 58])
    }];
    sim.tick_count = LAND_STEP + LAND_PHASE;
    sim.tick_land_memory();
    assert!(
        sim.farming.land.ruins.is_empty(),
        "a town standing on a ruin has taken it over"
    );
    assert_eq!(sim.farming.land.stats.ruins_resettled, 2);
}

#[test]
fn industrial_pressure_changes_seasons_gradually_and_clean_air_recovers() {
    let mut sim = world(1, [100, 100]);
    sim.tick_count = LAND_PHASE;
    let baseline = sim.season_temperature_now();
    sim.nature.set_smoke(vec![crate::sim::nature::smog::SmogSource {
        x: 100.,
        y: 100.,
        strength: 1.,
        wind: [0.0; 2],
    }]);
    for _ in 0..6 {
        sim.tick_land_memory();
        sim.tick_count += LAND_STEP;
    }
    assert_eq!(sim.farming.land.warming, 4);
    sim.tick_count = LAND_PHASE;
    assert!(sim.season_temperature_now() > baseline);
    sim.nature.set_smoke(vec![]);
    for _ in 0..4 {
        sim.tick_count += LAND_STEP;
        sim.tick_land_memory();
    }
    assert_eq!(sim.farming.land.warming, 0);
}

#[test]
fn scholars_record_old_foundations_once() {
    let mut sim = world(1, [100, 100]);
    sim.organisms[0].belongings.set_specialty(Some("scholar".into()));
    sim.farming.land.ruins.push(TownRuin {
        id: 7,
        lineage: "old".into(),
        name: "Oldfolk".into(),
        center: [101, 100],
        abandoned_tick: 0,
        role: TownRole::Mining,
    });
    for day in [19, 20, 21] {
        sim.tick_count = day * DAY_LENGTH + LAND_PHASE;
        sim.tick_land_memory();
        let records = sim.organisms[0]
            .life_log
            .iter()
            .filter(|e| e.text.contains("Oldfolk"))
            .count();
        assert_eq!(records, usize::from(day >= 20));
    }
}
