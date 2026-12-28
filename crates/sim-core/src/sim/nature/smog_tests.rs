use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::LawKind;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Biome;

fn factory_world(trees: bool) -> Simulation {
    let mut sim = Simulation::new(71);
    sim.settlements.buildings_mut().clear();
    for y in 80..120 {
        for x in 80..120 {
            let i = WorldGrid::idx(x, y);
            sim.grid.biome[i] = if trees {
                Biome::Forest as u8
            } else {
                Biome::Grassland as u8
            };
            sim.grid.fertility[i] = 0.7;
        }
    }
    let mut f = Building::new(1, BuildingKind::Factory, 100, 100, None, 0);
    f.condition = 1.0;
    sim.settlements.buildings_mut().push(f);
    sim
}

#[test]
fn fish_follow_cleaner_water_and_stop_retreating_after_shutdown() {
    use crate::organism::animal::{Animal, AnimalKind};
    let mut sim = factory_world(false);
    grass_patch(&mut sim.grid, 95..=118, 95..=105);
    for x in 102..=116 {
        sim.grid.set(x, 101, Tile::Water);
    }
    sim.wildlife
        .replace_animals(vec![Animal::new(1, 105., 101., AnimalKind::Fish)]);
    sim.tick_count = DAY_LENGTH;
    sim.tick_smog();
    assert_eq!(
        (sim.wildlife.animals()[0].x, sim.wildlife.animals()[0].y),
        (106., 101.)
    );
    sim.settlements.buildings_mut().clear();
    sim.tick_count += DAY_LENGTH;
    sim.tick_smog();
    assert_eq!(sim.wildlife.animals()[0].x, 106.);
}

#[test]
fn runoff_does_not_cross_dry_land() {
    let mut sim = factory_world(false);
    grass_patch(&mut sim.grid, 95..=118, 95..=105);
    for x in [100, 101, 102, 104] {
        sim.grid.set(x, 101, Tile::Water);
    }
    let mut cells = FxHashMap::default();
    cells.insert((100, 101), 1.);
    sim.runoff(&mut cells);
    assert!(cells[&(102, 101)] < cells[&(101, 101)]);
    assert!(!cells.contains_key(&(104, 101)));
}

#[test]
fn a_factory_fouls_the_air_and_sours_the_soil() {
    let mut sim = factory_world(false);
    let far = sim.grid.fertility_at(130, 130);
    sim.tick_count = DAY_LENGTH;
    sim.tick_smog();
    assert!(sim.smog_at(101.0, 101.0) > 0.5);
    assert_eq!(sim.smog_at(140.0, 140.0), 0.0);
    assert!(
        sim.grid.fertility_at(101, 101) < 0.7,
        "the soil under the smoke never soured"
    );
    assert_eq!(sim.grid.fertility_at(130, 130), far, "the smoke reached too far");
}

/// A factory beside a river that runs downhill to the east, in still air.
fn millstream() -> Simulation {
    let mut sim = factory_world(false);
    (sim.nature.weather.wind_x, sim.nature.weather.wind_y) = (0.0, 0.0);
    grass_patch(&mut sim.grid, 95..=140, 95..=105);
    for x in 95..=135 {
        sim.grid.set(x, 103, Tile::Water);
        sim.grid.elevation[WorldGrid::idx(x, 103)] = 0.6 - 0.002 * x as f32;
    }
    sim.tick_count = DAY_LENGTH;
    sim.tick_smog();
    sim
}

#[test]
fn the_wind_carries_the_smoke_to_one_side() {
    let mut sim = factory_world(false);
    (sim.nature.weather.wind_x, sim.nature.weather.wind_y) = (0.8, 0.0);
    sim.tick_count = DAY_LENGTH;
    sim.tick_smog();
    let (down, up) = (sim.smog_at(107.0, 101.0), sim.smog_at(95.0, 101.0));
    assert!(down > up * 2.0, "downwind {down}, upwind {up}");
    assert!(sim.smog_at(113.0, 101.0) > 0.0, "the plume is drawn out");
    assert!(sim.grid.fertility_at(107, 101) < sim.grid.fertility_at(95, 101));
}

#[test]
fn drinking_below_the_works_sickens_and_drinking_above_does_not() {
    let mut sim = millstream();
    let drink = |sim: &mut Simulation, x: i32| {
        sim.organisms[0].sickness.set_infection(0.0);
        sim.organisms[0].traits.resilience = 0.3;
        for _ in 0..3 {
            sim.drink_foul_water(0, x, 103);
        }
        sim.organisms[0].sickness.infection()
    };
    let below = drink(&mut sim, 112);
    assert!(below > 0.15, "{below}");
    assert!(below < 0.6, "one bad drink should not kill: {below}");
    assert_eq!(drink(&mut sim, 135), 0.0);
    assert_eq!(drink(&mut sim, 96).max(below), below);
}

#[test]
fn the_water_clears_after_the_works_close() {
    let mut sim = millstream();
    assert!(sim.nature.waters.foulness(108, 103) > LOOKS_FOUL);
    sim.settlements.buildings_mut().clear();
    sim.tick_count += DAY_LENGTH;
    sim.tick_smog();
    assert!(
        sim.nature.waters.foulness(108, 103) > 0.0,
        "it stays foul for a while"
    );
    for _ in 0..12 {
        sim.tick_count += DAY_LENGTH;
        sim.tick_smog();
    }
    assert!(sim.nature.waters.fouled.is_empty());
}

#[test]
fn fish_die_in_foul_water() {
    use crate::organism::animal::{Animal, AnimalKind};
    let mut sim = millstream();
    let fish = |x: f32| -> Vec<Animal> {
        (0..200)
            .map(|id| Animal::new(id, x, 103.0, AnimalKind::Fish))
            .collect()
    };
    for (x, dies) in [(104.0, true), (135.0, false)] {
        sim.wildlife.replace_animals(fish(x));
        sim.foul_water_takes_its_toll(1);
        assert_eq!(sim.wildlife.animals().iter().any(|a| !a.alive), dies, "at {x}");
    }
}

#[test]
fn woodland_drinks_the_smoke_in() {
    let mut bare = factory_world(false);
    let mut wooded = factory_world(true);
    for sim in [&mut bare, &mut wooded] {
        sim.tick_count = DAY_LENGTH;
        sim.tick_smog();
    }
    assert!(wooded.smog_at(101.0, 101.0) < bare.smog_at(101.0, 101.0) * 0.5);
}

#[test]
fn a_tribe_that_protects_the_land_gives_off_less_smoke() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law};
    let smoke = |protected: bool| {
        let mut sim = factory_world(false);
        sim.settlements.buildings_mut()[0].owner_lineage = Some("mill".into());
        let mut government = Government::new("mill".into(), GovernmentKind::Federation, 0);
        if protected {
            government.laws.push(Law {
                kind: LawKind::EnvironmentalProtection,
                enacted_tick: 0,
            });
        }
        sim.tribes.enter_era("mill".into(), Era::Information);
        sim.tribes.establish("mill".into(), government);
        sim.smog_sources().iter().map(|s| s.strength).sum::<f32>()
    };
    let (open, protected) = (smoke(false), smoke(true));
    assert!(open > 0.0);
    assert!((protected - open * PROTECTED_EMISSION).abs() < 1e-6);
}

#[test]
fn people_in_the_smoke_wear_down() {
    let mut sim = factory_world(false);
    let i = sim.organisms.iter().position(|o| o.alive).unwrap();
    sim.organisms[i].x = 101.0;
    sim.organisms[i].y = 101.0;
    sim.organisms[i].health = 1.0;
    sim.tick_count = DAY_LENGTH;
    sim.tick_smog();
    assert!(sim.organisms[i].health < 1.0);
    assert_eq!(sim.organisms[i].thought, "the air is thick with smoke");
}

#[test]
fn later_ages_build_clean() {
    assert!(
        emission(BuildingKind::Factory.into(), Era::Industrial.into())
            > emission(BuildingKind::Factory.into(), Era::Information.into())
    );
    assert_eq!(emission(BuildingKind::Factory.into(), Era::Solar.into()), 0.0);
    assert_eq!(emission(BuildingKind::House.into(), Era::Industrial.into()), 0.0);
}

#[test]
fn a_water_tower_keeps_its_people_from_foul_water() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    let mut sim = millstream();
    let tribe = sim.organisms[0].lineage_id.to_string();
    (sim.organisms[0].x, sim.organisms[0].y) = (112.0, 102.0);
    let mut tower = Building::new(990, BuildingKind::WaterTower, 118, 98, Some(tribe), 0);
    tower.condition = 1.0;
    sim.settlements.buildings_mut().push(tower);
    sim.organisms[0].sickness.set_infection(0.0);
    assert!(!sim.drink_foul_water(0, 112, 103));
    assert_eq!(sim.organisms[0].sickness.infection(), 0.0);
}
