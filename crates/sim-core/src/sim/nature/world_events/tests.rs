use super::*;
use crate::physics::engine::PhysicsEngine;
use crate::world::grid::WorldGrid;
use std::collections::VecDeque;

#[test]
fn news_is_flagged_on_the_event_itself() {
    let mut events = std::collections::VecDeque::new();
    push_event(&mut events, 1, "prayer", "a tribe", "prays for rain");
    push_event(&mut events, 2, "died", "someone", "old age");
    assert!(events[0].news);
    assert!(!events[1].news);
    let json = serde_json::to_value(&events[1]).unwrap();
    assert!(json.get("news").is_none(), "chatter carries no flag on the wire");
}

#[test]
fn drought_never_dries_ocean_or_border() {
    use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
    use rand::SeedableRng;
    let mut grid = WorldGrid::new(42);
    let mut drought = DroughtState::default();
    let mut waters = crate::sim::nature::waters::Waters::default();
    let held = vec![false; WIDTH * HEIGHT];
    let mut history = crate::sim::simulation::History::default();
    let mut events = VecDeque::new();
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);

    for _ in 0..40 {
        start_drought(&mut drought, &mut grid, 0, &mut history, &mut events, &mut rng);
        end_drought(&mut drought, &mut waters, &held, &mut grid, 0, &mut events);
    }

    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            if WorldGrid::is_edge_border(x, y) {
                assert_eq!(grid.get(x, y), Tile::Water, "border tile ({x},{y}) was dried");
            }
        }
    }
}

#[test]
fn news_outlasts_a_flood_of_everyday_chatter() {
    let mut events = std::collections::VecDeque::new();
    push_event(&mut events, 1, "prayer", "Ashari", "pray for food");
    for t in 0..5_000 {
        push_event(&mut events, t, "social", "someone", "said hello");
    }
    assert_eq!(events.len(), MAX_RECENT_EVENTS);
    assert!(events.iter().any(|e| e.etype == "prayer"));
    // Order stays chronological.
    assert!(events
        .iter()
        .zip(events.iter().skip(1))
        .all(|(a, b)| a.tick <= b.tick || a.etype == "prayer"));
}

#[test]
fn a_log_full_of_news_drops_the_oldest() {
    let mut events = std::collections::VecDeque::new();
    for t in 0..(MAX_RECENT_EVENTS as u64 + 10) {
        push_event(&mut events, t, "weather", "the sky", "rain");
    }
    assert_eq!(events.len(), MAX_RECENT_EVENTS);
    assert_eq!(events.front().unwrap().tick, 10);
}

/// One lava pass, on the tick it runs on.
fn lava_pass(sim: &mut crate::sim::simulation::Simulation, pass: u64) {
    tick_lava(
        &mut sim.grid,
        &mut sim.physics,
        &mut sim.organisms,
        sim.wildlife.animals_mut(),
        pass * LAVA_EVERY,
        &mut sim.events,
        &mut sim.rng,
    );
}

#[test]
fn lava_only_runs_on_its_pass() {
    use crate::world::tiles::Tile;
    let mut sim = crate::sim::simulation::Simulation::new(42);
    sim.grid.set(120, 120, Tile::Lava);
    tick_lava(
        &mut sim.grid,
        &mut sim.physics,
        &mut sim.organisms,
        sim.wildlife.animals_mut(),
        LAVA_EVERY + 1,
        &mut sim.events,
        &mut sim.rng,
    );
    assert_eq!(sim.grid.get(120, 120), Tile::Lava, "off-cadence ticks do nothing");
}

#[test]
fn lava_never_runs_uphill_and_takes_a_lower_cell() {
    use crate::world::tiles::Tile;
    let mut sim = crate::sim::simulation::Simulation::new(42);
    for (x, y) in [(100, 100), (101, 100), (99, 100), (100, 101), (100, 99)] {
        sim.grid.set(x, y, Tile::Grass);
        sim.grid.elevation[WorldGrid::idx(x, y)] = 0.8;
    }
    sim.grid.set(100, 100, Tile::Lava);
    sim.grid.elevation[WorldGrid::idx(100, 100)] = 0.5;
    // Every neighbour is higher than the lava: it may cool, but it must never run uphill.
    for pass in 1..=200 {
        if sim.grid.get(100, 100) != Tile::Lava {
            break;
        }
        lava_pass(&mut sim, pass);
        for (x, y) in [(101, 100), (99, 100), (100, 101), (100, 99)] {
            assert_ne!(sim.grid.get(x, y), Tile::Lava, "lava ran uphill at {x},{y}");
        }
    }
    // A lower cell beside lava takes it. The source is kept molten (a spring) so cooling
    // does not decide the outcome.
    // Sand does not burn, so the lower cell is not set alight before the lava reaches it.
    sim.grid.set(101, 100, Tile::Sand);
    sim.grid.elevation[WorldGrid::idx(100, 100)] = 0.5;
    sim.grid.elevation[WorldGrid::idx(101, 100)] = 0.1;
    let mut moved = false;
    for pass in 300..700 {
        sim.grid.set(100, 100, Tile::Lava);
        lava_pass(&mut sim, pass);
        if sim.grid.get(101, 100) == Tile::Lava {
            moved = true;
            break;
        }
    }
    assert!(moved, "lava ran downhill onto the lower cell");
}

#[test]
fn lava_sets_flammable_neighbours_alight_and_cools_to_rock() {
    use crate::world::tiles::Tile;
    let mut sim = crate::sim::simulation::Simulation::new(42);
    sim.grid.set(200, 200, Tile::Lava);
    sim.grid.set(201, 200, Tile::Grass);
    let mut lit = false;
    for pass in 1..=100 {
        if sim.grid.get(200, 200) != Tile::Lava {
            break;
        }
        lava_pass(&mut sim, pass);
        if sim.grid.get(201, 200) == Tile::Fire {
            lit = true;
            break;
        }
    }
    assert!(lit, "grass beside lava catches fire");

    sim.grid.set(250, 250, Tile::Lava);
    for pass in 1000..6000 {
        if sim.grid.get(250, 250) != Tile::Lava {
            break;
        }
        lava_pass(&mut sim, pass);
    }
    assert_eq!(sim.grid.get(250, 250), Tile::Rock, "lava cools to rock over time");
}

#[test]
fn lava_kills_whoever_stands_on_it() {
    use crate::world::tiles::Tile;
    let mut sim = crate::sim::simulation::Simulation::new(42);
    let idx = sim.organisms.iter().position(|o| o.alive).expect("a person");
    sim.organisms[idx].x = 300.5;
    sim.organisms[idx].y = 150.5;
    sim.grid.set(300, 150, Tile::Lava);
    lava_pass(&mut sim, 1);
    assert!(sim.organisms[idx].health < 0.0, "the person on lava dies");
}

/// Of 600 clear stretches of 256 ticks, the share in which `begins` came true.
fn share_begun(stride: u64, mut begins: impl FnMut(u64, &mut rand_chacha::ChaCha8Rng) -> bool) -> f32 {
    use rand::SeedableRng;
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(5);
    crate::sim::beat::set_span(stride);
    let begun = (0..600u64)
        .filter(|n| (1..=256 / stride).any(|call| begins(n * 256 + call * stride, &mut rng)))
        .count();
    crate::sim::beat::set_span(1);
    begun as f32 / 600.0
}

#[test]
fn rain_starts_as_often_in_a_raced_world() {
    let mut grid = WorldGrid::new(42);
    let share = |stride: u64, grid: &mut WorldGrid| {
        let mut physics = PhysicsEngine::new();
        share_begun(stride, |tick, rng| {
            let mut weather = WeatherState::default();
            tick_weather(
                &mut weather,
                grid,
                &mut physics,
                &mut [] as &mut [crate::organism::organism::Organism],
                tick,
                "recovery",
                &mut VecDeque::new(),
                rng,
            );
            weather.kind != 0
        })
    };
    let expected = 1.0 - (1.0 - RAIN_BASE_PROB * 2.2).powi(256);
    let (walked, raced) = (share(1, &mut grid), share(256, &mut grid));
    assert!((walked - expected).abs() < 0.05, "{walked}, not {expected}");
    assert!((raced - expected).abs() < 0.05, "{raced}, not {expected}");
}

#[test]
fn rain_after_a_wet_spell_only_has_the_dry_ticks_to_start_in() {
    let mut grid = WorldGrid::new(42);
    let mut physics = PhysicsEngine::new();
    let share = share_begun(256, |tick, rng| {
        let mut weather = WeatherState {
            wet_until: tick - 9,
            ..Default::default()
        };
        tick_weather(
            &mut weather,
            &mut grid,
            &mut physics,
            &mut [] as &mut [crate::organism::organism::Organism],
            tick,
            "recovery",
            &mut VecDeque::new(),
            rng,
        );
        weather.kind != 0
    });
    assert!(share < 0.04, "{share}");
}

#[test]
fn droughts_and_sickness_come_as_often_in_a_raced_world() {
    let mut history = crate::sim::simulation::History::default();
    let mult = 40.0;
    let mut grid = WorldGrid::new(42);
    let mut drought = |stride: u64| {
        share_begun(stride, |tick, rng| {
            let mut drought = DroughtState::default();
            tick_drought(
                &mut drought,
                &mut grid,
                &[] as &[crate::organism::organism::Organism],
                &WeatherState::default(),
                tick,
                "abundance",
                mult,
                &mut history,
                &mut VecDeque::new(),
                rng,
            );
            drought.active
        })
    };
    let expected = 1.0 - (1.0 - DROUGHT_BASE_PROB * mult).powi(256);
    for stride in [1, 256] {
        let share = drought(stride);
        assert!(
            (share - expected).abs() < 0.06,
            "{share}, not {expected}, at {stride}"
        );
    }
    let mut sim = crate::sim::simulation::Simulation::new(42);
    sim.organisms.truncate(1);
    let mut outbreak = |stride: u64| {
        share_begun(stride, |tick, rng| {
            let before = rng.clone();
            sim.organisms[0].sickness.set_infection(0.0);
            tick_outbreak(
                &mut sim.organisms,
                &mut sim.grid,
                tick,
                "abundance",
                mult,
                &mut history,
                &mut VecDeque::new(),
                rng,
            );
            // A wave draws its centre and reach after the roll that starts it.
            let mut rolled = before;
            let _ = rolled.random::<f32>();
            rolled != *rng
        })
    };
    let expected = 1.0 - (1.0 - OUTBREAK_BASE_PROB * mult).powi(256);
    for stride in [1, 256] {
        let share = outbreak(stride);
        assert!(
            (share - expected).abs() < 0.06,
            "{share}, not {expected}, at {stride}"
        );
    }
}

#[test]
fn a_raced_rain_relieves_a_drought_by_every_tick_it_falls() {
    use rand::SeedableRng;
    let mut grid = WorldGrid::new(42);
    let mut history = crate::sim::simulation::History::default();
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);
    let rain = WeatherState {
        kind: 1,
        duration: 600,
        ..Default::default()
    };
    for stride in [1u64, 256] {
        let mut drought = DroughtState {
            active: true,
            ..Default::default()
        };
        crate::sim::beat::set_span(stride);
        for call in 1..=512 / stride {
            tick_drought(
                &mut drought,
                &mut grid,
                &[] as &[crate::organism::organism::Organism],
                &rain,
                call * stride,
                "abundance",
                1.0,
                &mut history,
                &mut VecDeque::new(),
                &mut rng,
            );
        }
        crate::sim::beat::set_span(1);
        assert_eq!(drought.rain_relief, 512, "at {stride}");
    }
}

#[test]
fn a_raced_rain_counts_only_while_it_falls() {
    use rand::SeedableRng;
    let mut grid = WorldGrid::new(42);
    let mut rng = rand::rngs::StdRng::seed_from_u64(7);
    let mut rain = WeatherState {
        kind: 1,
        start_tick: 256,
        duration: 300,
        ..Default::default()
    };
    let mut drought = DroughtState {
        active: true,
        start_tick: 512,
        ..Default::default()
    };
    crate::sim::beat::set_span(256);
    tick_drought(
        &mut drought,
        &mut grid,
        &[] as &[crate::organism::organism::Organism],
        &rain,
        768,
        "abundance",
        1.0,
        &mut crate::sim::simulation::History::default(),
        &mut VecDeque::new(),
        &mut rng,
    );
    tick_weather(
        &mut rain,
        &mut grid,
        &mut crate::physics::engine::PhysicsEngine::new(),
        &mut [] as &mut [crate::organism::organism::Organism],
        768,
        "abundance",
        &mut VecDeque::new(),
        &mut rng,
    );
    let storm = WeatherState {
        kind: 2,
        start_tick: 512,
        duration: 100,
        ..Default::default()
    };
    let stormed = storm.stormed(768);
    crate::sim::beat::set_span(1);
    assert_eq!(drought.rain_relief, 44, "the rain ended at 556");
    assert_eq!((rain.kind, rain.wet_until), (0, 556 + 1200));
    assert_eq!(stormed, 70, "a storm weakens into rain after 70% of its time");
}
