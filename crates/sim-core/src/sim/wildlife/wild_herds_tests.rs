use crate::sim::simulation::Simulation;
use crate::world::tiles::Biome;

use super::*;
use crate::world::tiles::Tile;

/// A world that is one grassland or forest, with nobody in it and an even climate.
fn empty_land(biome: Biome) -> Simulation {
    let mut sim = Simulation::new(0x4E2D);
    sim.organisms.clear();
    sim.wildlife.animals.clear();
    sim.grid.tiles.fill(Tile::Grass as i8);
    sim.grid.biome.fill(biome as u8);
    sim.grid.fertility.fill(biome.base_fertility());
    sim.grid.temperature.fill(18.0);
    sim
}

fn place(sim: &mut Simulation, kind: AnimalKind, count: usize, x: i32, y: i32) {
    for k in 0..count as i32 {
        let id = sim.wildlife.next_animal_id;
        sim.wildlife.next_animal_id += 1;
        let at = ((x + k % 4) as f32, (y + k / 4) as f32);
        sim.wildlife.animals.push(Animal::new(id, at.0, at.1, kind));
    }
}

/// Runs the animals alone for `ticks`, `stride` at a time.
fn run(sim: &mut Simulation, ticks: u64, stride: u64) {
    sim.pace.set_stride(stride);
    beat::set_span(stride);
    for _ in 0..ticks / stride {
        sim.tick_count += stride;
        sim.tick_animals(&FxHashMap::default());
    }
    beat::set_span(1);
}

fn count(sim: &Simulation, kind: AnimalKind) -> usize {
    sim.wildlife
        .animals
        .iter()
        .filter(|a| a.alive && a.kind == kind)
        .count()
}

#[test]
fn a_herd_bears_young_at_any_speed_and_a_lone_animal_does_not() {
    for stride in [1, 256] {
        let mut sim = empty_land(Biome::Forest);
        place(&mut sim, AnimalKind::Deer, 10, 200, 200);
        place(&mut sim, AnimalKind::Horse, 1, 500, 200);
        sim.tick_count = 3 * SEASON_LENGTH;
        run(&mut sim, 2 * SEASON_LENGTH, stride);
        let deer = count(&sim, AnimalKind::Deer);
        assert!(
            (13..=60).contains(&deer),
            "stride {stride}: ten deer became {deer}"
        );
        let foals = sim
            .wildlife
            .animals
            .iter()
            .filter(|a| a.kind == AnimalKind::Horse && a.x > 400.0 && a.y > 100.0 && a.y < 300.0)
            .filter(|a| a.born_tick > 0)
            .count();
        assert_eq!(foals, 0, "stride {stride}: the lone horse bore young");
    }
}

#[test]
fn released_animals_breed_at_home() {
    for (kind, biome) in [
        (AnimalKind::Fox, Biome::Taiga),
        (AnimalKind::Camel, Biome::Desert),
        (AnimalKind::Zebra, Biome::Savanna),
        (AnimalKind::Penguin, Biome::Tundra),
    ] {
        let mut sim = empty_land(biome);
        place(&mut sim, kind, 4, 300, 200);
        for a in &mut sim.wildlife.animals {
            a.range = Some((301, 200));
        }
        for year in 0..3 {
            sim.tick_count = (4 * year + 3) * SEASON_LENGTH;
            for _ in 0..2 * SEASON_LENGTH / BREED_STEP {
                sim.tick_count += BREED_STEP;
                sim.tick_count = sim.tick_count / BREED_STEP * BREED_STEP + 17;
                sim.tick_wild_births();
            }
        }
        assert!(count(&sim, kind) > 4, "{} never bred", kind.name());
    }
}

#[test]
fn a_pack_without_game_bears_no_pups() {
    let pups = |game: usize| {
        let mut sim = empty_land(Biome::Forest);
        place(&mut sim, AnimalKind::Wolf, 3, 300, 200);
        place(&mut sim, AnimalKind::Deer, game, 310, 200);
        sim.tick_count = 3 * SEASON_LENGTH + 17;
        for _ in 0..2 * SEASON_LENGTH / BREED_STEP {
            sim.tick_count += BREED_STEP;
            sim.tick_wild_births();
        }
        count(&sim, AnimalKind::Wolf) - 3
    };
    assert_eq!(pups(1), 0);
    assert!(pups(40) > 0);
}

#[test]
fn a_pack_follows_the_game() {
    let mut sim = empty_land(Biome::Forest);
    place(&mut sim, AnimalKind::Wolf, 3, 300, 200);
    place(&mut sim, AnimalKind::Deer, 12, 348, 200);
    sim.tick_count = 110;
    sim.tick_wild_ranges();
    let wolves = || sim.wildlife.animals.iter().filter(|a| a.kind == AnimalKind::Wolf);
    assert!(wolves().all(|a| a.range.unwrap().0 > 310 && a.homing));
}

#[test]
fn a_pack_moves_off_land_people_settle() {
    let mut sim = Simulation::new(0x4E2D);
    let mut settler = sim.organisms.swap_remove(0);
    (settler.home_x, settler.home_y) = (300.0, 200.0);
    let mut sim = empty_land(Biome::Forest);
    sim.organisms.push(settler);
    place(&mut sim, AnimalKind::Wolf, 3, 300, 200);
    place(&mut sim, AnimalKind::Deer, 12, 300, 206);
    let ranges = |sim: &Simulation, kind: AnimalKind| -> Vec<(i32, i32)> {
        let of_kind = sim.wildlife.animals.iter().filter(|a| a.kind == kind);
        of_kind.map(|a| a.range.unwrap()).collect()
    };
    sim.tick_count = 110;
    sim.tick_wild_ranges();
    let off = |&(x, y): &(i32, i32)| (x - 300).abs().max((y - 200).abs()) > HOME_LAND;
    assert!(ranges(&sim, AnimalKind::Wolf).iter().all(off));
    assert!(!ranges(&sim, AnimalKind::Deer).iter().any(off), "game stays");
}

#[test]
fn hunted_out_land_fills_only_by_animals_walking_in() {
    let mut sim = empty_land(Biome::Forest);
    place(&mut sim, AnimalKind::Deer, 14, 200, 200);
    // The deer beyond x = 230 have all been hunted.
    let mut seen: FxHashMap<usize, (f32, f32)> = FxHashMap::default();
    let mut arrived = false;
    for _ in 0..2 * YEAR_LENGTH_TICKS {
        sim.tick_count += 1;
        sim.tick_animals(&FxHashMap::default());
        for a in sim.wildlife.animals.iter().filter(|a| a.kind == AnimalKind::Deer) {
            if let Some(&(x, y)) = seen.get(&a.id) {
                assert!((a.x - x).abs() <= 2.0 && (a.y - y).abs() <= 2.0, "a deer jumped");
            } else if a.x > 240.0 && sim.tick_count > 1 {
                assert!(a.born_tick > 0, "a deer came from nowhere at ({}, {})", a.x, a.y);
                let parent = |&(x, y): &(f32, f32)| (x - a.x).abs() <= 6.0 && (y - a.y).abs() <= 6.0;
                assert!(seen.values().any(parent), "a deer was born with no deer near");
            }
            arrived |= a.x > 240.0;
        }
        seen = sim
            .wildlife
            .animals
            .iter()
            .filter(|a| a.kind == AnimalKind::Deer)
            .map(|a| (a.id, (a.x, a.y)))
            .collect();
    }
    assert!(arrived, "the crowded herd never sent anyone out");
}

#[test]
fn a_kind_gone_from_the_world_returns_after_a_year_at_the_edge() {
    let mut sim = empty_land(Biome::Grassland);
    for k in 0..6 {
        place(&mut sim, AnimalKind::Rabbit, 10, 100 + 90 * k, 200);
    }
    let mut since = 600;
    sim.tick_count = since;
    sim.tick_newcomers();
    while count(&sim, AnimalKind::Deer) == 0 {
        sim.tick_count += 600;
        sim.tick_newcomers();
        assert!(sim.tick_count < 3 * YEAR_LENGTH_TICKS);
    }
    since = sim.tick_count - since;
    assert_eq!(since, ABSENCE);
    assert_eq!(
        count(&sim, AnimalKind::Rabbit),
        60,
        "kinds that live on get no help"
    );
    assert!(sim
        .wildlife
        .animals
        .iter()
        .filter(|a| a.kind == AnimalKind::Deer)
        .all(|a| { a.x < 60.0 || a.y < 60.0 || a.x > WIDTH as f32 - 60.0 || a.y > HEIGHT as f32 - 60.0 }));
}

#[test]
fn herds_winter_on_milder_ground_in_both_hemispheres_and_go_home_in_spring() {
    for stride in [1, 256] {
        let mut sim = empty_land(Biome::Grassland);
        for y in 0..HEIGHT {
            let lat = (y as f32 / HEIGHT as f32 - 0.5).abs() * 2.0;
            for x in 0..WIDTH {
                sim.grid.temperature[y * WIDTH + x] = 33.0 - 44.0 * lat;
            }
        }
        place(&mut sim, AnimalKind::Deer, 5, 200, 50);
        place(&mut sim, AnimalKind::Deer, 5, 500, 350);
        let mean_y = |sim: &Simulation, west: bool| {
            let ys: Vec<f32> = sim
                .wildlife
                .animals
                .iter()
                .filter(|a| a.kind == AnimalKind::Deer && (a.x < 350.0) == west)
                .map(|a| a.y)
                .collect();
            ys.iter().sum::<f32>() / ys.len() as f32
        };
        sim.tick_count = SEASON_LENGTH;
        run(&mut sim, SEASON_LENGTH, stride);
        let (n, s) = (mean_y(&sim, true), mean_y(&sim, false));
        assert!(
            (85.0..170.0).contains(&n),
            "stride {stride}: the northern herd is at {n}"
        );
        assert!(
            (230.0..315.0).contains(&s),
            "stride {stride}: the southern herd is at {s}"
        );
        sim.tick_count = 3 * SEASON_LENGTH;
        run(&mut sim, SEASON_LENGTH, stride);
        let (n, s) = (mean_y(&sim, true), mean_y(&sim, false));
        assert!(n < 80.0, "stride {stride}: the northern herd stayed at {n}");
        assert!(s > 320.0, "stride {stride}: the southern herd stayed at {s}");
    }
}

#[test]
fn an_animal_settles_when_water_cuts_it_off_from_its_land() {
    let mut sim = empty_land(Biome::Grassland);
    for y in 0..HEIGHT as i32 {
        sim.grid.set(250, y, Tile::Water);
    }
    place(&mut sim, AnimalKind::Boar, 1, 200, 200);
    sim.wildlife.animals[0].range = Some((300, 200));
    run(&mut sim, 900, 1);
    let a = &sim.wildlife.animals[0];
    let (x, _) = a.range.unwrap();
    assert!(x < 250, "it still heads for land across the water");
}

#[test]
fn ranges_pasture_and_absences_survive_a_save() {
    let mut sim = empty_land(Biome::Grassland);
    place(&mut sim, AnimalKind::Deer, 2, 200, 200);
    sim.wildlife.animals[0].range = Some((210, 200));
    sim.wildlife.animals[0].summer_range = Some((210, 120));
    sim.wildlife.pasture.cropped[7] = 0.5;
    sim.wildlife.pasture.soil[7] = 0.4;
    sim.wildlife.wild_gone_since.insert(AnimalKind::Wolf, 900);
    let dir = std::env::temp_dir().join(format!("wild-herds-{}.json", std::process::id()));
    let path = dir.to_str().unwrap();
    sim.save_result(path).unwrap();
    let back = Simulation::load_strict(0x4E2D, path).unwrap();
    std::fs::remove_file(path).ok();
    assert_eq!(back.wildlife.animals[0].range, Some((210, 200)));
    assert_eq!(back.wildlife.animals[0].summer_range, Some((210, 120)));
    assert_eq!(
        (back.wildlife.pasture.cropped[7], back.wildlife.pasture.soil[7]),
        (0.5, 0.4)
    );
    assert_eq!(back.wildlife.wild_gone_since.get(&AnimalKind::Wolf), Some(&900));
}
