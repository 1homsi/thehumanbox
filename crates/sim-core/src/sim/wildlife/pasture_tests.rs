use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;

use super::*;
use crate::hashing::FxHashMap;
use crate::sim::config::SEASON_LENGTH;
use crate::world::tiles::Biome;

/// `deer` on a walled 16-tile meadow.
fn meadow(deer: usize) -> Simulation {
    let mut sim = Simulation::new(0x6A2);
    sim.organisms.clear();
    sim.wildlife.animals.clear();
    sim.grid.tiles.fill(Tile::Rock as i8);
    sim.grid.biome.fill(Biome::Grassland as u8);
    sim.grid.fertility.fill(Biome::Grassland.base_fertility());
    for y in 200..216 {
        for x in 200..216 {
            let food = (x + y) % 5 == 0;
            sim.grid.set(x, y, if food { Tile::Food } else { Tile::Grass });
        }
    }
    for k in 0..deer {
        let (x, y) = (202 + (k % 6) as i32 * 2, 202 + (k / 6) as i32 * 2);
        sim.wildlife
            .animals
            .push(Animal::new(k + 1, x as f32, y as f32, AnimalKind::Deer));
    }
    sim
}

fn graze_through_autumn(sim: &mut Simulation, stride: u64) {
    sim.tick_count = SEASON_LENGTH;
    sim.pace.set_stride(stride);
    beat::set_span(stride);
    for _ in 0..SEASON_LENGTH / stride {
        sim.tick_count += stride;
        sim.tick_animals(&FxHashMap::default());
    }
    beat::set_span(1);
}

/// `deer` on the meadow through an autumn: the wild food left, the grazing and the soil.
fn autumn(deer: usize, stride: u64) -> (Simulation, usize, f32, f32) {
    let mut sim = meadow(deer);
    graze_through_autumn(&mut sim, stride);
    let food = left(&sim);
    let (grazing, soil) = (
        sim.wildlife.pasture.quality(&sim.grid, 209, 210),
        sim.grid.fertility_at(208, 209),
    );
    (sim, food, grazing, soil)
}

fn left(sim: &Simulation) -> usize {
    sim.grid.tiles.iter().filter(|&&t| t == Tile::Food as i8).count()
}

#[test]
fn a_big_herd_strips_ground_a_small_one_lives_on_and_it_recovers() {
    for stride in [1, 256] {
        let (_, few_food, few_grass, _) = autumn(3, stride);
        let (mut sim, many_food, many_grass, many_soil) = autumn(30, stride);
        assert!(
            few_food > 35,
            "stride {stride}: three deer left {few_food} food tiles"
        );
        assert!(
            many_food * 2 < few_food,
            "stride {stride}: thirty deer left {many_food}, three {few_food}"
        );
        assert!(
            many_grass < few_grass * 0.7,
            "stride {stride}: grazing {many_grass} against {few_grass}"
        );
        assert!(
            many_soil < Biome::Grassland.base_fertility() - 0.03,
            "soil {many_soil}"
        );

        sim.wildlife.animals.clear();
        for step in 0..120 {
            sim.tick_count = step * REGROW_STEP + 40;
            if sim.season() == "abundance" {
                sim.tick_pasture();
            }
        }
        assert!(sim.wildlife.pasture.quality(&sim.grid, 209, 210) > 0.9);
        let soil = sim.grid.fertility_at(208, 209);
        assert!(
            (soil - Biome::Grassland.base_fertility()).abs() < 0.02,
            "soil {soil}"
        );
    }
}

#[test]
fn a_herd_strips_wild_food_but_not_what_people_planted() {
    use crate::sim::farming::agriculture::{CropKind, Farm};
    use crate::sim::farming::plantings::{PlantKind, Planting};
    for stride in [1, 256] {
        let mut sim = meadow(30);
        let orchard = [(205, 205), (210, 205), (205, 210), (210, 210)];
        for (x, y) in orchard {
            let mut tree = Planting::new(PlantKind::Orchard);
            tree.ripe = true;
            sim.farming.add_planting(WorldGrid::idx(x, y) as u32, tree);
            sim.grid.set(x, y, Tile::Food);
        }
        // Ripe plots, one of them on a tile where wild food also came up.
        let plots = [(207, 208), (208, 208)];
        for (id, (x, y)) in (1..).zip(plots) {
            sim.farming.open_plot(Farm {
                id,
                x,
                y,
                owner_lineage: "clan".into(),
                crop: CropKind::Wheat,
                planted_tick: 0,
                ready_tick: 1,
                harvested: false,
                prepared: false,
                season_timed: false,
                withered: false,
            });
        }
        let wild = |sim: &Simulation| left(sim) - orchard.len();
        let before = wild(&sim);
        graze_through_autumn(&mut sim, stride);

        for (x, y) in orchard {
            assert_eq!(
                sim.grid.get(x, y),
                Tile::Food,
                "stride {stride}: orchard ({x}, {y})"
            );
        }
        let after = wild(&sim);
        assert!(
            after * 4 < before * 3,
            "stride {stride}: the herd left {after} of {before} wild food tiles"
        );
        for f in sim.farming.farms() {
            assert!(
                f.is_mature(sim.tick_count),
                "stride {stride}: plot {} was eaten",
                f.id
            );
            let soil = sim.grid.fertility_at(f.x, f.y);
            assert_eq!(
                soil,
                Biome::Grassland.base_fertility(),
                "stride {stride}: field soil"
            );
        }
        assert!(
            sim.grid.fertility_at(208, 209) < Biome::Grassland.base_fertility() - 0.03,
            "stride {stride}: the pasture beside the fields was not worn"
        );
    }
}
