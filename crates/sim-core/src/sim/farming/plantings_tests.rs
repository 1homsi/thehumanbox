use super::*;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Biome;

fn flat_sim() -> Simulation {
    let mut sim = Simulation::new(7);
    for y in 80..120 {
        for x in 80..120 {
            sim.grid.set(x, y, Tile::Grass);
            let i = WorldGrid::idx(x, y);
            sim.grid.biome[i] = Biome::Grassland as u8;
            sim.grid.fertility[i] = 0.8;
        }
    }
    sim.organisms.clear();
    sim.farming.plantings.clear();
    sim.nature.drought_mut().active = false;
    sim
}

fn run(sim: &mut Simulation, steps: u64) {
    for _ in 0..steps {
        sim.tick_count += PLANT_STEP_TICKS;
        sim.tick_plantings();
    }
}

#[test]
fn crops_ripen_into_food_and_regrow_after_eating() {
    let mut sim = flat_sim();
    assert!(sim.apply_command_json(r#"{"cmd":"plant","x":100,"y":100,"kind":"crop","radius":2}"#));
    let i = WorldGrid::idx(100, 100) as u32;
    assert_eq!(sim.farming.plantings[&i].stage(), 0);
    run(&mut sim, 120);
    assert!(sim.farming.plantings[&i].ripe);
    assert_eq!(sim.grid.get(100, 100), Tile::Food);
    // Eaten: the tile goes back to grass and the field starts over.
    sim.grid.set(100, 100, Tile::Grass);
    run(&mut sim, 1);
    let p = &sim.farming.plantings[&i];
    assert!(!p.ripe);
    assert_eq!(p.harvests, 1);
}

#[test]
fn saplings_grow_into_forest_and_fire_kills_plantings() {
    let mut sim = flat_sim();
    assert!(sim.apply_command_json(r#"{"cmd":"plant","x":90,"y":90,"kind":"sapling","radius":0}"#));
    assert!(sim.apply_command_json(r#"{"cmd":"plant","x":110,"y":110,"kind":"crop","radius":0}"#));
    sim.grid.set(110, 110, Tile::Fire);
    run(&mut sim, 400);
    assert_eq!(sim.grid.biome_at(90, 90), Biome::Forest);
    assert!(sim.farming.plantings.is_empty());
}

#[test]
fn harvest_ripens_and_blight_withers_plantings() {
    let mut sim = flat_sim();
    assert!(sim.apply_command_json(r#"{"cmd":"plant","x":100,"y":100,"kind":"orchard","radius":3}"#));
    let n = sim.farming.plantings.len();
    assert!(n > 4);
    sim.ripen_plantings(100, 100, 3);
    run(&mut sim, 1);
    assert!(sim.farming.plantings.values().all(|p| p.ripe));
    assert_eq!(sim.wither_plantings(100, 100, 3), n);
}

#[test]
fn frost_kills_crops_but_not_trees_and_meteors_kill_both() {
    let mut sim = flat_sim();
    sim.apply_command_json(r#"{"cmd":"plant","x":95,"y":95,"kind":"crop","radius":1}"#);
    sim.apply_command_json(r#"{"cmd":"plant","x":97,"y":95,"kind":"orchard","radius":0}"#);
    sim.apply_command_json(r#"{"cmd":"blizzard","x":96,"y":95,"radius":4}"#);
    assert!(sim
        .farming
        .plantings
        .values()
        .all(|p| p.kind == PlantKind::Orchard));
    assert_eq!(sim.farming.plantings.len(), 1);
    sim.apply_command_json(r#"{"cmd":"meteor","x":97,"y":95,"radius":2}"#);
    assert!(sim.farming.plantings.is_empty());
}

#[test]
fn crops_wait_out_winter_and_a_hard_winter_kills_unripe_fields() {
    use crate::sim::config::SEASON_LENGTH;
    let mut sim = flat_sim();
    sim.apply_command_json(r#"{"cmd":"plant","x":100,"y":100,"kind":"crop","radius":2}"#);
    sim.apply_command_json(r#"{"cmd":"plant","x":110,"y":100,"kind":"sapling","radius":0}"#);
    let crop = WorldGrid::idx(100, 100) as u32;
    let tree = WorldGrid::idx(110, 100) as u32;
    // Midwinter in an ordinary year: crops stand still, the tree grows.
    sim.tick_count = SEASON_LENGTH * 2;
    for _ in 0..30 {
        sim.tick_count += PLANT_STEP_TICKS;
        sim.tick_plantings();
    }
    assert_eq!(sim.farming.plantings[&crop].growth, 0);
    assert!(sim.farming.plantings[&tree].growth > 0);
    // A hard winter's frost kills the unripe field.
    sim.nature.set_hard_winter(true);
    let fields = sim
        .farming
        .plantings
        .values()
        .filter(|p| p.kind == PlantKind::Crop)
        .count();
    for _ in 0..250 {
        sim.tick_count += PLANT_STEP_TICKS;
        sim.tick_plantings();
    }
    let left = sim
        .farming
        .plantings
        .values()
        .filter(|p| p.kind == PlantKind::Crop)
        .count();
    assert!(
        left * 4 < fields,
        "{left} of {fields} fields survived a hard winter"
    );
}

#[test]
fn flowers_bloom_cheer_people_nearby_and_wilt_in_winter() {
    use crate::sim::config::SEASON_LENGTH;
    let mut sim = flat_sim();
    sim.apply_command_json(r#"{"cmd":"plant","x":100,"y":100,"kind":"flowers","radius":0}"#);
    let i = WorldGrid::idx(100, 100) as u32;
    run(&mut sim, 40);
    assert!(sim.farming.plantings[&i].ripe, "in bloom");
    assert_eq!(sim.grid.get(100, 100), Tile::Grass, "flowers are not food");
    let mut fresh = Simulation::new(7);
    let mut person = fresh.organisms.remove(0);
    person.x = 101.0;
    person.y = 100.0;
    person.hope = 0.2;
    person.alive = true;
    sim.organisms.push(person);
    sim.flowers_cheer();
    assert!(sim.organisms[0].hope > 0.2);
    // Winter takes the blooms.
    sim.tick_count = SEASON_LENGTH * 2;
    run(&mut sim, 300);
    assert!(!sim.farming.plantings[&i].ripe);
}

#[test]
fn plantings_survive_save_and_load() {
    let mut sim = flat_sim();
    sim.apply_command_json(r#"{"cmd":"plant","x":100,"y":100,"kind":"crop","radius":1}"#);
    run(&mut sim, 10);
    let json = serde_json::to_string(&sim.to_save_state()).expect("save");
    let loaded = Simulation::from_save(7, serde_json::from_str(&json).expect("load"));
    assert_eq!(loaded.farming.plantings, sim.farming.plantings);
}
