use super::flood::*;
use super::*;
use crate::hashing::FxHashSet;
use crate::sim::farming::agriculture::{CropKind, Farm};
use crate::sim::nature::world_events::{tick_world_evolution, WeatherState};
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;
use crate::world::grid::{ROAD_NONE, ROAD_TRACK};
use crate::world::tiles::Biome;
use rand::SeedableRng;

type Rng = rand::rngs::StdRng;

/// A world with no people in the way: grass at one height from (60, 60) to (140, 140), a river three tiles
/// wide running north to south at x = 99..=101, and a hill along its east bank.
fn valley() -> Simulation {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    sim.settlements.buildings.clear();
    sim.farming.clear_fields();
    sim.organisms.clear();
    for y in 60..=140 {
        for x in 60..=140 {
            let i = WorldGrid::idx(x, y);
            let river = (99..=101).contains(&x);
            sim.grid.set(x, y, if river { Tile::Water } else { Tile::Grass });
            sim.grid.biome[i] = Biome::Grassland as u8;
            sim.grid.fertility[i] = 0.4;
            sim.grid.road[i] = ROAD_NONE;
            sim.grid.depth[i] = if river { 0.08 } else { 0.0 };
            sim.grid.elevation[i] = if x > 101 { 0.6 } else { 0.4 };
        }
    }
    sim
}

fn field(id: u32, x: i32, y: i32, ready_tick: u64) -> Farm {
    Farm {
        id,
        x,
        y,
        owner_lineage: "riverfolk".into(),
        crop: CropKind::Wheat,
        planted_tick: 0,
        ready_tick,
        harvested: false,
        prepared: false,
        season_timed: false,
        withered: false,
    }
}

fn count(grid: &WorldGrid, tile: Tile) -> usize {
    grid.tiles.iter().filter(|&&t| t == tile as i8).count()
}

fn evolve(sim: &mut Simulation, passes: u64, season: &str) {
    for _ in 0..passes {
        sim.tick_count += 300;
        let held = sim.shore_held_cells();
        tick_world_evolution(
            &mut sim.grid,
            &mut sim.organisms,
            &mut sim.nature.flood_tiles,
            &mut sim.nature.waters,
            &held,
            sim.tick_count,
            season,
            false,
            &sim.nature.weather,
            &mut sim.events,
            &mut sim.rng,
        );
        sim.tick_shores(&held);
    }
}

#[test]
fn rain_raises_water_that_drains_away_again() {
    let mut sim = Simulation::new(42);
    let before = count(&sim.grid, Tile::Water);
    sim.nature.weather = WeatherState {
        kind: 1,
        duration: 1_000_000,
        intensity: 1.0,
        ..WeatherState::default()
    };
    evolve(&mut sim, 4, "abundance");
    assert!(
        count(&sim.grid, Tile::Flooded) > 0,
        "rain raises the water's edge"
    );
    evolve(&mut sim, 40, "abundance");
    sim.nature.weather.kind = 0;
    evolve(&mut sim, 12, "abundance");
    assert_eq!(count(&sim.grid, Tile::Flooded), 0);
    assert_eq!(count(&sim.grid, Tile::Water), before, "rain took land for good");
}

#[test]
fn a_river_wanders_without_growing_or_touching_what_is_held() {
    let mut sim = valley();
    let mut held = vec![false; WIDTH * HEIGHT];
    for y in 60..=140 {
        held[WorldGrid::idx(98, y)] = true;
    }
    let before = sim.grid.tiles.clone();
    let water = count(&sim.grid, Tile::Water);
    let mut rng = Rng::seed_from_u64(5);
    let mut threatened = 0;
    for _ in 0..3_000 {
        threatened += usize::from(meander(&mut sim.grid, &held, &mut rng).is_some());
    }
    assert_eq!(
        count(&sim.grid, Tile::Water),
        water,
        "a river that moves keeps its width"
    );
    let moved = (60..=140)
        .filter(|&y| sim.grid.get(102, y) == Tile::Water)
        .count();
    assert!(moved > 0, "the river never moved");
    for (i, &was) in before.iter().enumerate() {
        assert!(!held[i] || sim.grid.tiles[i] == was, "the river took held ground");
    }
    assert!(threatened > 0, "nobody was warned of the bank it was cutting");
}

#[test]
fn the_sea_gives_back_as_much_coast_as_it_takes() {
    let mut sim = Simulation::new(7);
    let mut held = vec![false; WIDTH * HEIGHT];
    for (i, cell) in held.iter_mut().enumerate() {
        *cell = i % 3 == 0;
    }
    let before = sim.grid.tiles.clone();
    let water = count(&sim.grid, Tile::Water);
    let mut rng = Rng::seed_from_u64(5);
    let moved: usize = (0..200)
        .map(|_| drift_coast(&mut sim.grid, &held, &mut rng))
        .sum();
    assert!(moved > 1_000);
    assert_eq!(count(&sim.grid, Tile::Water), water);
    assert!((0..held.len()).all(|i| !held[i] || sim.grid.tiles[i] == before[i]));
}

#[test]
fn a_dried_bed_fills_again_unless_people_have_taken_it() {
    let mut sim = valley();
    for y in [80, 81] {
        assert!(sim.nature.waters.dry_up(&mut sim.grid, 100, y, Tile::Sand));
    }
    let mut held = vec![false; WIDTH * HEIGHT];
    held[WorldGrid::idx(100, 80)] = true;
    let mut rng = Rng::seed_from_u64(1);
    sim.nature.waters.refill(&mut sim.grid, &held, 1.0, &mut rng);
    assert_eq!(sim.grid.get(100, 80), Tile::Sand, "a sown bed is left alone");
    assert_eq!(sim.grid.get(100, 81), Tile::Water);
    assert_eq!(sim.grid.depth_at(100, 81), 0.08);
    held[WorldGrid::idx(100, 80)] = false;
    sim.nature.waters.refill(&mut sim.grid, &held, 1.0, &mut rng);
    assert_eq!(sim.grid.get(100, 80), Tile::Water);
    assert!(sim.nature.waters.dry_beds.is_empty());
}

#[test]
fn a_snowmelt_fills_the_river_and_the_same_snow_left_lying_does_not() {
    let level = |melts: bool| {
        let mut sim = valley();
        let basin = basin_of(110, 110);
        for y in 100..150 {
            for x in 102..150 {
                sim.grid.set(x, y, Tile::Snow);
            }
        }
        sim.tick_count = RIVER_STEP;
        sim.tick_rivers();
        if melts {
            for y in 100..130 {
                for x in 102..150 {
                    sim.grid.set(x, y, Tile::Grass);
                }
            }
        }
        sim.fill_rivers(1.0);
        sim.nature.waters.rivers[basin]
    };
    assert!(level(true) > 1.0, "the melt of a whole valley fills its river");
    assert!(level(false) < 0.1);
}

#[test]
fn a_burst_river_drowns_low_fields_spares_high_ground_and_leaves_silt() {
    let mut sim = valley();
    sim.farming.clear_fields();
    for plot in [
        field(1, 97, 100, 90_000),
        field(2, 96, 100, 0),
        field(3, 103, 100, 90_000),
    ] {
        sim.farming.open_plot(plot);
    }
    sim.grid.road[WorldGrid::idx(98, 100)] = ROAD_TRACK;
    let water = count(&sim.grid, Tile::Water);
    assert!(sim.flood_from((100, 100), 2.0));
    assert_eq!(sim.grid.get(97, 100), Tile::Flooded);
    assert_eq!(sim.grid.get(103, 100), Tile::Grass, "the hill stays dry");
    let ruined: Vec<bool> = sim.farming.farms().iter().map(|f| f.withered).collect();
    assert_eq!(ruined, [true, false, false], "growing, ripe, on the hill");
    assert_eq!(
        sim.grid.road_at(98, 100),
        ROAD_NONE,
        "the track by the river is gone"
    );
    evolve(&mut sim, 12, "abundance");
    assert_eq!(count(&sim.grid, Tile::Flooded), 0);
    assert_eq!(count(&sim.grid, Tile::Water), water);
    assert!(sim.grid.fertility_at(97, 100) > sim.grid.fertility_at(80, 100) + 0.1);
}

#[test]
fn a_dyke_holds_a_small_flood_and_breaks_in_a_great_one() {
    for (level, holds) in [(1.2, true), (2.0, false)] {
        let mut sim = valley();
        for y in 60..=140 {
            assert!(sim.raise_dyke(98, y));
        }
        let burst = sim.flood_from((100, 100), level);
        assert_eq!(burst, !holds, "at {level}");
        assert_eq!(sim.nature.waters.dyke_at(98, 100), holds, "at {level}");
        assert_eq!(sim.grid.get(97, 100) == Tile::Flooded, !holds, "at {level}");
    }
}

#[test]
fn people_flee_a_flood_remember_it_and_raise_the_bank() {
    let mut sim = valley();
    let mut person = Simulation::new(42).organisms.swap_remove(0);
    (person.x, person.y, person.age, person.max_age) = (97.0, 100.0, 10_000, 20_000);
    (person.energy, person.health, person.inv_stone) = (0.9, 0.9, 1);
    sim.organisms.push(person);
    let kind = BuildingKind::House;
    assert!(!sim.flood_ground(kind, 96, 100));
    assert!(sim.flood_from((100, 100), 1.6));
    let person = &sim.organisms[0];
    assert!(person.alive && person.health < 0.9);
    let (tx, ty) = person.water.escape().expect("they run for dry ground");
    assert!(sim.grid.get(tx, ty).road_ground());
    assert!(sim.flood_ground(kind, 96, 100), "nobody builds a house there now");
    assert!(!sim.flood_ground(kind, 120, 100));
    evolve(&mut sim, 12, "abundance");
    sim.raise_dykes();
    assert_eq!(sim.nature.waters.dykes.len(), 1);
    assert_eq!(sim.organisms[0].inv_stone, 0);
    // In time the flood passes out of memory.
    sim.tick_count += 5 * crate::sim::cosmos::YEAR_LENGTH_TICKS;
    sim.tick_count -= sim.tick_count % RIVER_STEP;
    sim.nature.waters.rivers.clear();
    sim.tick_rivers();
    assert!(!sim.flood_ground(kind, 96, 100));
}

#[test]
fn water_keeps_off_buildings_fields_and_roads() {
    let mut sim = valley();
    sim.settlements
        .buildings
        .push(Building::new(1, BuildingKind::House, 95, 100, None, 0));
    sim.farming.open_plot(field(1, 97, 90, 90_000));
    sim.grid.road[WorldGrid::idx(98, 110)] = ROAD_TRACK;
    let held = sim.shore_held_cells();
    for (x, y) in [(95, 100), (94, 99), (97, 90), (98, 110)] {
        assert!(held[WorldGrid::idx(x, y)], "({x}, {y}) is not held");
    }
    assert!(!held[WorldGrid::idx(98, 120)]);
}

#[test]
fn what_the_water_did_survives_a_save_and_old_saves_load_without_it() {
    let mut sim = valley();
    sim.nature.waters.dry_up(&mut sim.grid, 100, 80, Tile::Sand);
    sim.raise_dyke(98, 90);
    let cells: FxHashSet<(i32, i32)> = [(98, 91), (97, 91)].into_iter().collect();
    sim.mark_high_water(&cells);
    sim.set_fouled(vec![Fouled {
        at: [100, 100],
        level: 0.5,
    }]);
    let saved = serde_json::to_value(sim.to_save_state()).unwrap();
    let loaded = Simulation::from_save(42, serde_json::from_value(saved.clone()).unwrap());
    assert_eq!(loaded.nature.waters.dry_beds, sim.nature.waters.dry_beds);
    assert!(loaded.nature.waters.dyke_at(98, 90));
    assert!(loaded.nature.waters.flooded_since(97, 91).is_some());
    assert_eq!(loaded.nature.waters.foulness(100, 100), 0.5);
    assert!(loaded.grid.looks_foul(100, 100), "the thirsty can tell");
    let mut old = saved;
    old.as_object_mut().unwrap().remove("waters");
    let loaded = Simulation::from_save(42, serde_json::from_value(old).unwrap());
    assert!(loaded.nature.waters.is_empty());
}

/// How many separate bodies of water, joined along sides, lie in the valley.
fn bodies(grid: &WorldGrid) -> usize {
    let mut seen: FxHashSet<(i32, i32)> = FxHashSet::default();
    let mut found = 0;
    for start in (60..=140).flat_map(|y| (60..=140).map(move |x| (x, y))) {
        if grid.get(start.0, start.1) != Tile::Water || !seen.insert(start) {
            continue;
        }
        found += 1;
        let mut queue = vec![start];
        while let Some((x, y)) = queue.pop() {
            for (dx, dy) in SIDES {
                let next = (x + dx, y + dy);
                let inside = (60..=140).contains(&next.0) && (60..=140).contains(&next.1);
                if inside && grid.get(next.0, next.1) == Tile::Water && seen.insert(next) {
                    queue.push(next);
                }
            }
        }
    }
    found
}

/// All grass but for a lake to wear at in one corner and a channel one tile wide that turns every six
/// tiles, with `bank` along its west side.
fn winding(bank: Tile) -> Simulation {
    let mut sim = Simulation::new(42);
    sim.grid.tiles.fill(Tile::Grass as i8);
    let mut x = 70;
    for y in 62..=138 {
        sim.grid.set(x, y, Tile::Water);
        sim.grid.set(x - 1, y, bank);
        if y % 6 == 0 {
            x += 1;
            sim.grid.set(x, y, Tile::Water);
        }
    }
    for y in 100..=110 {
        for x in 110..=130 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    sim
}

#[test]
fn the_shore_never_grows_across_a_channel() {
    for bank in [Tile::Grass, Tile::Rock] {
        for seed in 0..20 {
            let mut sim = winding(bank);
            assert_eq!(bodies(&sim.grid), 2);
            let held = vec![false; WIDTH * HEIGHT];
            let mut rng = Rng::seed_from_u64(seed);
            assert!(
                (0..3)
                    .map(|_| drift_coast(&mut sim.grid, &held, &mut rng))
                    .sum::<usize>()
                    > 0
            );
            let channel = (62..=138).all(|y| (60..=95).any(|x| sim.grid.get(x, y) == Tile::Water));
            assert!(channel && bodies(&sim.grid) <= 2, "{bank:?} seed {seed}");
        }
    }
}

#[test]
fn a_river_that_wanders_stays_in_one_piece() {
    // Reaches two and three tiles wide that step sideways, with a side arm one tile wide.
    for seed in 0..10 {
        let mut sim = valley();
        sim.grid.tiles.fill(Tile::Grass as i8);
        for y in 60..=140 {
            for x in 95..=105 {
                let from = [98, 99, 100, 99][(y / 8 % 4) as usize];
                let wide = 2 + (y / 11) % 2;
                let wet = (from..from + wide).contains(&x) || (y % 20 == 10 && x < from);
                sim.grid.set(x, y, if wet { Tile::Water } else { Tile::Grass });
            }
        }
        assert_eq!(bodies(&sim.grid), 1);
        let held = vec![false; WIDTH * HEIGHT];
        let mut rng = Rng::seed_from_u64(seed);
        for _ in 0..2_000 {
            meander(&mut sim.grid, &held, &mut rng);
        }
        assert_eq!(bodies(&sim.grid), 1, "seed {seed}");
    }
}

#[test]
fn a_pond_that_cannot_dry_is_not_said_to_have_dried() {
    let mut sim = valley();
    sim.grid.set(80, 80, Tile::Water);
    sim.nature.waters.dry_beds = vec![DryBed::default(); 4096];
    sim.nature.water_use.insert((80, 80), 500);
    let news = |sim: &Simulation| {
        sim.events
            .iter()
            .filter(|e| e.detail.contains("dried out"))
            .count()
    };
    let before = news(&sim);
    sim.tick_water_depletion();
    assert_eq!(sim.grid.get(80, 80), Tile::Water);
    assert_eq!(news(&sim), before);
    assert_eq!(
        sim.nature.water_use.get(&(80, 80)),
        Some(&300),
        "it is still being drunk from"
    );
    sim.nature.waters.dry_beds.clear();
    sim.tick_water_depletion();
    assert_eq!(sim.grid.get(80, 80), Tile::Sand);
    assert_eq!(news(&sim), before + 1);
}

#[test]
fn a_person_in_a_flood_is_still_running_after_a_save() {
    let mut sim = Simulation::new(42);
    sim.organisms[0].water.flee_to(Some((97, 100)));
    let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
    let loaded = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
    assert_eq!(loaded.organisms[0].water.escape(), Some((97, 100)));
}
