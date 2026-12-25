use super::*;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;
use crate::world::grid::ROAD_TRACK;

const YEAR: u64 = crate::sim::calendar::YEAR_TICKS;

fn steppe() -> WorldGrid {
    let mut grid = WorldGrid::blank();
    for y in 100..300 {
        for x in 300..400 {
            let i = WorldGrid::idx(x, y);
            grid.biome[i] = Biome::Desert as u8;
            grid.tiles[i] = Tile::Sand as i8;
            grid.fertility[i] = Biome::Desert.base_fertility();
        }
    }
    grid
}

fn count(grid: &WorldGrid, biome: Biome) -> usize {
    grid.biome.iter().filter(|&&b| b == biome as u8).count()
}

fn steady(wet: f32, warm: f32) -> impl Fn(i32, i32) -> Climate {
    move |_, _| Climate { wet, warm }
}

fn open(grid: &WorldGrid, i: usize) -> bool {
    matches!(
        Tile::from_i8(grid.tiles[i]),
        Tile::Grass | Tile::Food | Tile::Sand | Tile::Snow
    )
}

fn clashes(grid: &WorldGrid) -> usize {
    let mut found = 0;
    for y in 0..HEIGHT as i32 - 1 {
        for x in 0..WIDTH as i32 - 1 {
            let i = WorldGrid::idx(x, y);
            for j in [WorldGrid::idx(x + 1, y), WorldGrid::idx(x, y + 1)] {
                if open(grid, i)
                    && open(grid, j)
                    && biomes_clash(Biome::from_u8(grid.biome[i]), Biome::from_u8(grid.biome[j]))
                {
                    found += 1;
                }
            }
        }
    }
    found
}

fn drift_years(sim: &mut Simulation, from_year: u64, years: u64) {
    for pass in from_year * 4..(from_year + years) * 4 {
        sim.tick_count = pass * DRIFT_EVERY;
        sim.tick_land_drift();
    }
}

#[test]
fn the_climate_is_the_same_for_a_seed_and_stays_in_range() {
    for seed in [1u64, 42, 1234] {
        for year in 0..200u64 {
            let tick = year * YEAR + 517;
            for (x, y) in [(10, 10), (400, 200), (790, 390)] {
                let a = climate_at(seed, tick, x, y);
                let b = climate_at(seed, tick, x, y);
                assert_eq!(a, b);
                assert!((-1.0..=1.0).contains(&a.wet) && (-1.0..=1.0).contains(&a.warm));
            }
        }
    }
    let differs = (0..50u64).any(|year| {
        let tick = year * YEAR;
        climate_at(42, tick, 400, 200) != climate_at(43, tick, 400, 200)
    });
    assert!(differs);
}

#[test]
fn the_climate_turns_over_decades_and_not_in_lockstep() {
    let seed = 42;
    let mut wet_turns = 0;
    let mut warm_turns = 0;
    let mut apart = 0.0f32;
    let mut before = climate_at(seed, 0, 400, 200);
    for year in 1..=200u64 {
        let now = climate_at(seed, year * YEAR, 400, 200);
        assert!((now.wet - before.wet).abs() < 0.25);
        assert!((now.warm - before.warm).abs() < 0.25);
        wet_turns += usize::from((now.wet > 0.0) != (before.wet > 0.0));
        warm_turns += usize::from((now.warm > 0.0) != (before.warm > 0.0));
        let far = climate_at(seed, year * YEAR, 60, 40);
        apart = apart.max((now.wet - far.wet).abs());
        before = now;
    }
    assert!((4..=40).contains(&wet_turns), "wet turned {wet_turns} times");
    assert!((4..=40).contains(&warm_turns), "warm turned {warm_turns} times");
    assert!(apart > 0.1 && apart <= 0.5);
}

#[test]
fn drift_never_draws_from_the_world_rng() {
    let mut drifted = Simulation::new(42);
    let fresh = Simulation::new(42);
    drift_years(&mut drifted, 0, 1);
    assert_eq!(drifted.grid.biome, fresh.grid.biome, "the first year is still");
    drift_years(&mut drifted, 1, 30);
    assert_ne!(drifted.grid.biome, fresh.grid.biome);
    assert_eq!(drifted.rng, fresh.rng);

    let mut again = Simulation::new(42);
    drift_years(&mut again, 0, 31);
    assert_eq!(again.grid.biome, drifted.grid.biome);
    assert_eq!(again.grid.tiles, drifted.grid.tiles);
    assert_eq!(again.grid.fertility, drifted.grid.fertility);
}

#[test]
fn a_dry_spell_moves_the_desert_out_and_a_wet_one_moves_it_back() {
    let mut grid = steppe();
    let start = count(&grid, Biome::Desert);
    let edge = WorldGrid::idx(400, 200);
    let grass_soil = grid.fertility[edge];
    let dry = steady(-0.8, 0.0);
    for pass in 0..40 {
        drift_pass(&mut grid, &[], 7, pass, &dry, drift_budget());
    }
    let peak = count(&grid, Biome::Desert);
    let east: usize = (100..300)
        .map(|y| {
            (400..WIDTH as i32)
                .filter(|&x| Ground::biome_at(&grid, x, y) == Biome::Desert)
                .count()
        })
        .sum();
    let advance = east as f32 / 200.0;
    assert!(peak > start);
    assert!(
        (2.0..=20.0).contains(&advance),
        "the east front moved {advance} cells"
    );
    assert_eq!(Ground::biome_at(&grid, 400, 200), Biome::Desert);
    assert_eq!(grid.get(400, 200), Tile::Sand);
    assert!(grid.fertility[edge] < 0.2);
    assert_eq!(Ground::biome_at(&grid, 460, 200), Biome::Grassland);

    let wet = steady(0.8, 0.0);
    for pass in 40..120 {
        drift_pass(&mut grid, &[], 7, pass, &wet, drift_budget());
    }
    assert!(count(&grid, Biome::Desert) < start);
    assert_eq!(Ground::biome_at(&grid, 400, 200), Biome::Grassland);
    assert_eq!(grid.get(400, 200), Tile::Grass);
    assert!((grid.fertility[edge] - grass_soil).abs() < 1e-4);
}

#[test]
fn a_calm_climate_moves_nothing() {
    let mut grid = steppe();
    let before = grid.biome.clone();
    for pass in 0..40 {
        let changed = drift_pass(&mut grid, &[], 7, pass, &steady(0.05, -0.05), drift_budget());
        assert!(changed.is_empty());
    }
    assert_eq!(grid.biome, before);
}

#[test]
fn held_and_road_cells_never_change() {
    let mut grid = steppe();
    let mut held = vec![false; WIDTH * HEIGHT];
    for y in 150..160 {
        held[WorldGrid::idx(400, y)] = true;
    }
    grid.road[WorldGrid::idx(400, 170)] = ROAD_TRACK;
    for pass in 0..80 {
        drift_pass(&mut grid, &held, 7, pass, &steady(-1.0, 0.0), drift_budget());
    }
    for y in (150..160).chain([170]) {
        assert_eq!(Ground::biome_at(&grid, 400, y), Biome::Grassland);
        assert_eq!(grid.get(400, y), Tile::Grass);
    }
    let moved = (100..300)
        .filter(|&y| Ground::biome_at(&grid, 400, y) == Biome::Desert)
        .count();
    assert!(moved > 150, "only {moved} open cells of the front moved");
}

#[test]
fn what_people_built_and_what_other_systems_own_is_held() {
    use crate::sim::farming::agriculture::{CropKind, Farm};
    use crate::sim::farming::land_memory::ClearedForest;
    use crate::sim::farming::plantings::{PlantKind, Planting};
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    let mut sim = Simulation::new_blank(3);
    sim.settlements
        .buildings_mut()
        .push(Building::new(1, BuildingKind::House, 50, 50, None, 0));
    sim.farming.open_plot(Farm {
        id: 1,
        x: 60,
        y: 60,
        owner_lineage: "clan".to_string(),
        crop: CropKind::Wheat,
        planted_tick: 0,
        ready_tick: 1200,
        harvested: false,
        prepared: false,
        season_timed: false,
        withered: false,
    });
    sim.farming
        .add_planting(WorldGrid::idx(70, 70) as u32, Planting::new(PlantKind::Orchard));
    sim.farming.land_mut().cleared.push(ClearedForest {
        at: [75, 75],
        biome: Biome::Forest as u8,
        tick: 0,
    });
    sim.lay_fallout(80.5, 80.5, 3.0);
    sim.nature.flood_tiles.push((90, 90, 999));
    let held = sim.drift_held_cells();
    let (w, h) = BuildingKind::House.footprint();
    for y in 50..50 + i32::from(h) {
        for x in 50..50 + i32::from(w) {
            assert!(held[WorldGrid::idx(x, y)]);
        }
    }
    for (x, y) in [(60, 60), (70, 70), (75, 75), (80, 80), (82, 80), (90, 90)] {
        assert!(held[WorldGrid::idx(x, y)], "({x},{y}) is held");
    }
    assert!(!held[WorldGrid::idx(120, 120)]);
    assert!(!held[WorldGrid::idx(86, 80)]);
}

#[test]
fn a_pass_stays_inside_its_budget_and_only_moves_borders() {
    let harsh = steady(-1.0, -1.0);
    for budget in [1usize, 25, drift_budget()] {
        let mut grid = WorldGrid::new(42);
        let before = grid.biome.clone();
        let changed = drift_pass(&mut grid, &[], 42, 9, &harsh, budget);
        assert!(!changed.is_empty() && changed.len() <= budget);
        let differing = (0..before.len()).filter(|&i| before[i] != grid.biome[i]).count();
        assert_eq!(differing, changed.len());
        for &cell in &changed {
            let i = cell as usize;
            let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
            let from_a_side = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| before[WorldGrid::idx(x + dx, y + dy)] == grid.biome[i]);
            assert!(from_a_side);
        }
    }
    assert_eq!(drift_budget(), WIDTH * HEIGHT / DRIFT_BUDGET_DIVISOR);
}

#[test]
fn volcanic_land_water_and_rock_never_drift_and_no_absurd_borders_appear() {
    let mut grid = WorldGrid::new(42);
    let start = grid.biome.clone();
    let tiles = grid.tiles.clone();
    let clashes_before = clashes(&grid);
    let mut moved = 0;
    for pass in 0..200u64 {
        let swing = if (pass / 25) % 2 == 0 { 1.0 } else { -1.0 };
        let flip = if (pass / 40) % 2 == 0 { -1.0 } else { 1.0 };
        moved += drift_pass(&mut grid, &[], 42, pass, &steady(swing, flip), drift_budget()).len();
    }
    assert!(moved > 1000);
    assert!(clashes(&grid) <= clashes_before);
    for i in 0..start.len() {
        let was = Biome::from_u8(start[i]);
        let is = Biome::from_u8(grid.biome[i]);
        if was == Biome::Volcanic || is == Biome::Volcanic || !open(&grid, i) {
            assert_eq!(was, is);
        }
        let ground = |t: i8| {
            matches!(
                Tile::from_i8(t),
                Tile::Grass | Tile::Food | Tile::Sand | Tile::Snow
            )
        };
        if !ground(tiles[i]) {
            assert_eq!(tiles[i], grid.tiles[i]);
        }
    }
}

#[test]
fn a_raced_stride_runs_each_pass_once() {
    let mut walked = Simulation::new(7);
    drift_years(&mut walked, 0, 12);
    let mut raced = Simulation::new(7);
    crate::sim::beat::set_span(256);
    let mut tick = 0;
    while tick < 12 * YEAR - DRIFT_EVERY {
        tick += 256;
        raced.tick_count = tick;
        raced.tick_land_drift();
    }
    crate::sim::beat::set_span(1);
    assert_eq!(raced.grid.biome, walked.grid.biome);
    assert_ne!(raced.grid.biome, Simulation::new(7).grid.biome);
}

#[test]
fn an_old_save_loads_and_drifts_from_its_tick() {
    use crate::sim::persistence::SaveState;
    let mut sim = Simulation::new(42);
    sim.tick_count = 30 * YEAR + 17;
    let encoded = serde_json::to_string(&sim.to_save_state()).expect("serialize");
    let load = || {
        let state: SaveState = serde_json::from_str(&encoded).expect("old save");
        Simulation::from_save(42, state)
    };
    let mut loaded = load();
    assert_eq!(loaded.grid.biome, sim.grid.biome);
    assert_eq!(loaded.tick_count, 30 * YEAR + 17);
    drift_years(&mut loaded, 31, 20);
    assert_ne!(loaded.grid.biome, sim.grid.biome);
    let mut twin = load();
    drift_years(&mut twin, 31, 20);
    assert_eq!(twin.grid.biome, loaded.grid.biome);
}

#[test]
fn the_deep_frame_carries_the_drifted_biomes_and_the_stream_frame_none() {
    let mut sim = Simulation::new(42);
    let fresh = sim.grid.biome.clone();
    drift_years(&mut sim, 1, 30);
    assert_ne!(sim.grid.biome, fresh);
    let deep = sim.state_json();
    let sent: Vec<u8> = deep["grid"]["biomes"]
        .as_array()
        .expect("biomes on the deep frame")
        .iter()
        .map(|b| b.as_u64().expect("a biome id") as u8)
        .collect();
    assert_eq!(sent, sim.grid.biome);
    let stream = sim.state_json_incremental();
    assert!(stream["grid"]
        .get("biomes")
        .is_none_or(serde_json::Value::is_null));
}
