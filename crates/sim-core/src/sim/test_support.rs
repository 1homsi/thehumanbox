//! Fixtures shared by simulation tests.
use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::organism::organism::Organism;
use crate::sim::farming::plantings::PLANT_STEP_TICKS;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::settlements::town::Town;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::world::grid::WorldGrid;
use crate::world::tiles::{Biome, Tile};

pub(crate) fn town(id: u32, lineage: &str, center: [i32; 2]) -> Town {
    Town {
        id,
        lineage: lineage.into(),
        center,
        ..Default::default()
    }
}

pub(crate) fn hut(id: u32, x: i32, y: i32, owner: &str, tick: u64) -> Building {
    let mut building = Building::new(id, BuildingKind::Hut, x, y, Some(owner.into()), tick);
    building.condition = 1.0;
    building
}

pub(crate) fn granary_stock(sim: &Simulation) -> u32 {
    sim.settlements
        .buildings()
        .iter()
        .find(|b| b.kind == BuildingKind::Granary)
        .map(|b| b.stock)
        .unwrap_or(0)
}

pub(crate) fn person(
    id: impl Into<Sym>,
    name: &str,
    lineage: &str,
    (x, y): (f32, f32),
    generation: u32,
    max_age: u32,
) -> Organism {
    Organism::new(
        id,
        name.into(),
        x,
        y,
        generation,
        String::new(),
        lineage,
        max_age,
        Default::default(),
    )
}

pub(crate) fn index_of(sim: &Simulation) -> FxHashMap<Sym, usize> {
    sim.organisms.iter().enumerate().map(|(i, o)| (o.id, i)).collect()
}

pub(crate) fn living_index(organisms: &[Organism]) -> FxHashMap<Sym, usize> {
    organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive)
        .map(|(i, o)| (o.id, i))
        .collect()
}

pub(crate) fn grass_patch(
    grid: &mut WorldGrid,
    xs: impl Iterator<Item = i32> + Clone,
    ys: impl Iterator<Item = i32>,
) {
    for y in ys {
        for x in xs.clone() {
            grid.set(x, y, Tile::Grass);
        }
    }
}

pub(crate) fn fertile_ground(sim: &mut Simulation, (hx, hy): (i32, i32), radius: i32) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            sim.grid.set(hx + dx, hy + dy, Tile::Grass);
            sim.grid.fertility[WorldGrid::idx(hx + dx, hy + dy)] = 0.8;
        }
    }
}

pub(crate) fn flat_sim(biome: Biome) -> Simulation {
    let mut sim = Simulation::new(7);
    for y in 80..120 {
        for x in 80..120 {
            sim.grid.set(x, y, Tile::Grass);
            let i = WorldGrid::idx(x, y);
            sim.grid.biome[i] = biome as u8;
            sim.grid.fertility[i] = 0.8;
        }
    }
    sim.organisms.clear();
    sim.farming.clear_plantings();
    sim.nature.drought_mut().active = false;
    sim
}

pub(crate) fn run_plantings(sim: &mut Simulation, steps: u64) {
    for _ in 0..steps {
        sim.tick_count += PLANT_STEP_TICKS;
        sim.tick_plantings();
    }
}

/// A Bronze Age farming tribe with one hut and fertile ground around it.
pub(crate) fn farming_tribe(seed: u64, food: u8, radius: i32) -> (Simulation, String, (i32, i32)) {
    let mut sim = Simulation::new(seed);
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
        o.knowledge.discoveries_mut().insert("agriculture".to_string());
        o.belongings.set_food(food);
    }
    sim.tribes.enter_era(lineage.to_string().into(), Era::Bronze);
    let home = (120, 120);
    fertile_ground(&mut sim, home, radius);
    sim.farming.clear_fields();
    let buildings = sim.settlements.buildings_mut();
    buildings.clear();
    buildings.push(hut(900, home.0, home.1, lineage.as_str(), 0));
    (sim, lineage.to_string(), home)
}
