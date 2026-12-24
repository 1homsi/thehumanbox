//! Pasture: wild animals eat the land they stand on. A mouthful of wild food
//! is one people no longer find, grazers crop the grass of the patch they
//! rest on, and cropped ground is poorer soil: less grows there until the herd
//! has moved on and the grass is back.
//!
//! Kept per patch of land and saved with the world.

use crate::organism::animal::AnimalKind;
use crate::organism::animal::{Animal, HUNGRY_ENERGY};
use crate::sim::beat;
use crate::sim::simulation::*;
use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
use crate::world::tiles::Tile;
use rand::RngExt;

/// The side of a patch of pasture, in tiles.
pub(crate) const PATCH: usize = 8;
const COLS: usize = WIDTH.div_ceil(PATCH);
const ROWS: usize = HEIGHT.div_ceil(PATCH);
pub(crate) const PATCHES: usize = COLS * ROWS;
/// Ticks between two rounds of regrowth.
const REGROW_STEP: u64 = 100;
/// Ticks in which bare pasture grows back in an ordinary growing season (`seasons::food_season` 1.0).
const REGROW_TICKS: f32 = 4000.0;
/// Energy a full patch of grass holds.
const PATCH_ENERGY: f32 = 3.0;
/// Energy from a tick of grazing on good, uncropped grass. A grazer rests to eat about half the time,
/// which makes this about three times what it needs: it holds its own down to a third of that.
const GRASS_BITE: f32 = 0.0027;
/// The soil that gives the full bite: ordinary grassland.
const GOOD_SOIL: f32 = 0.72;
/// Energy from a tick on a wild food tile.
const FOOD_BITE: f32 = 0.04;
/// Energy a wild food tile holds.
const FOOD_ENERGY: f32 = 0.6;
/// Fertility that ground cropped bare has lost.
const BARE_SOIL_LOSS: f32 = 0.2;
/// An animal this well fed leaves the food alone.
const FULL: f32 = 0.95;
/// Share of a long turn an animal spends walking over what it can eat rather than fleeing or resting.
const FORAGING_SHARE: f32 = 0.5;
/// How far (tiles) an animal forages in one long turn, and how far a hungry one walks to wild food.
const FORAGE_REACH: i32 = 5;
const HUNGRY_REACH: i32 = 10;

/// How cropped each patch is (0 lush, 1 bare), and how much of that its soil already shows.
pub struct Pasture {
    pub(crate) cropped: Vec<f32>,
    pub(crate) soil: Vec<f32>,
}

impl Default for Pasture {
    fn default() -> Self {
        Pasture {
            cropped: vec![0.0; PATCHES],
            soil: vec![0.0; PATCHES],
        }
    }
}

pub(crate) fn patch(x: i32, y: i32) -> Option<usize> {
    WorldGrid::in_bounds(x, y).then(|| (y as usize / PATCH) * COLS + x as usize / PATCH)
}

impl Pasture {
    /// The patches that are not lush, for the save: (patch, cropped, soil).
    pub(crate) fn to_save(&self) -> Vec<(u32, f32, f32)> {
        (0..self.cropped.len())
            .filter(|&p| self.cropped[p] > 0.0 || self.soil[p] > 0.0)
            .map(|p| (p as u32, self.cropped[p], self.soil[p]))
            .collect()
    }

    pub(crate) fn from_save(saved: &[(u32, f32, f32)]) -> Self {
        let mut pasture = Pasture::default();
        for &(p, cropped, soil) in saved {
            let p = p as usize;
            if p < pasture.cropped.len() && cropped.is_finite() && soil.is_finite() {
                pasture.cropped[p] = cropped.clamp(0.0, 1.0);
                pasture.soil[p] = soil.clamp(0.0, 1.0);
            }
        }
        pasture
    }

    /// How good the grazing is at (`x`, `y`): 0 for bare or grassless ground, 1 for lush grassland.
    pub(crate) fn quality(&self, grid: &WorldGrid, x: i32, y: i32) -> f32 {
        match patch(x, y) {
            Some(p) if matches!(grid.get(x, y), Tile::Grass | Tile::Food) => {
                (grid.fertility_at(x, y) / GOOD_SOIL).min(1.0) * (1.0 - self.cropped[p])
            }
            _ => 0.0,
        }
    }

    /// The grazing around (`x`, `y`), over the patches a herd there would use.
    pub(crate) fn quality_around(&self, grid: &WorldGrid, x: i32, y: i32) -> f32 {
        let step = PATCH as i32;
        let mut sum = 0.0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                sum += self.quality(grid, x + dx * step, y + dy * step);
            }
        }
        sum / 9.0
    }

    /// The patches with grazing on them round (`x`, `y`), and how good each is.
    fn patches_around(&self, grid: &WorldGrid, x: i32, y: i32) -> Vec<(i32, i32, f32)> {
        let step = PATCH as i32;
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx * step, y + dy * step)))
            .map(|(px, py)| (px, py, self.quality(grid, px, py)))
            .filter(|p| p.2 > 0.0)
            .collect()
    }

    fn crop(&mut self, x: i32, y: i32, energy: f32) {
        if let Some(p) = patch(x, y) {
            self.cropped[p] = (self.cropped[p] + energy / PATCH_ENERGY).min(1.0);
        }
    }
}

/// The rows of tiles within `reach` of (`x`, `y`), each with where it starts.
fn rows_around(
    grid: &WorldGrid,
    x: i32,
    y: i32,
    reach: i32,
) -> impl Iterator<Item = ((i32, i32), &[i8])> + '_ {
    let (left, right) = ((x - reach).max(0), (x + reach).min(WIDTH as i32 - 1));
    ((y - reach).max(0)..=(y + reach).min(HEIGHT as i32 - 1)).map(move |ry| {
        (
            (left, ry),
            &grid.tiles[WorldGrid::idx(left, ry)..=WorldGrid::idx(right, ry)],
        )
    })
}

/// How much an animal of this kind eats beside a deer for the same share of its strength.
fn appetite(kind: AnimalKind) -> f32 {
    match kind {
        AnimalKind::Elephant => 3.0,
        AnimalKind::Cow | AnimalKind::Horse | AnimalKind::Zebra | AnimalKind::Camel => 1.5,
        AnimalKind::Deer
        | AnimalKind::Sheep
        | AnimalKind::Goat
        | AnimalKind::Boar
        | AnimalKind::Kangaroo
        | AnimalKind::Monkey => 1.0,
        _ => 0.25,
    }
}

/// Animals that find their own food on the land. The rest are fed by people or live in the water.
fn forages(a: &Animal) -> bool {
    a.alive && !a.is_tame() && !a.kind.aquatic() && !a.kind.monster() && !a.sleeping && !a.away
}

impl Simulation {
    /// Every wild animal eats what this turn gave it, and the land gives it up. Predators pick up small
    /// game off a wild food tile, which leaves the plants standing.
    pub(crate) fn tick_foraging(&mut self) {
        let span = self.pace.stride.max(1);
        for i in 0..self.wildlife.animals.len() {
            if !forages(&self.wildlife.animals[i]) {
                continue;
            }
            if span > 1 {
                self.forage_long_turn(i, span as f32);
            } else {
                self.forage_here(i);
            }
        }
    }

    fn forage_here(&mut self, i: usize) {
        let a = &self.wildlife.animals[i];
        let (x, y, kind) = (a.x as i32, a.y as i32, a.kind);
        if kind.predator() || a.energy >= FULL {
            return;
        }
        let tile = self.grid.get(x, y);
        let mut gain = 0.0;
        if tile == Tile::Food {
            gain += FOOD_BITE;
            if self.rng.random::<f32>() < FOOD_BITE * appetite(kind) / FOOD_ENERGY {
                self.strip_food(x, y);
            }
        } else if a.grazing && tile == Tile::Grass {
            let bite = GRASS_BITE * self.wildlife.pasture.quality(&self.grid, x, y);
            gain += bite;
            self.wildlife.pasture.crop(x, y, bite * appetite(kind));
        }
        let a = &mut self.wildlife.animals[i];
        a.energy = (a.energy + gain).min(1.0);
    }

    /// A turn of many ticks: the hunger of all of them, met from the food and grass within a short walk.
    fn forage_long_turn(&mut self, i: usize, span: f32) {
        let (x, y, kind) = {
            let a = &mut self.wildlife.animals[i];
            a.energy -= a.kind.drain() * (span - 1.0);
            (a.x as i32, a.y as i32, a.kind)
        };
        let (mut food, mut grass) = (0.0, 0.0);
        for (_, row) in rows_around(&self.grid, x, y, FORAGE_REACH) {
            for &tile in row {
                food += f32::from(tile == Tile::Food as i8);
                grass += f32::from(tile == Tile::Grass as i8);
            }
        }
        let around = ((2 * FORAGE_REACH + 1) * (2 * FORAGE_REACH + 1)) as f32;
        let from_food = span * FORAGING_SHARE * FOOD_BITE * food / around;
        // So many ticks of grazing take it over the neighbouring patches too.
        let patches = if kind.grazes() {
            self.wildlife.pasture.patches_around(&self.grid, x, y)
        } else {
            Vec::new()
        };
        let lush: f32 = patches.iter().map(|p| p.2).sum();
        let from_grass =
            span * FORAGING_SHARE * GRASS_BITE * lush / patches.len().max(1) as f32 * grass / around;
        let share = ((1.0 - self.wildlife.animals[i].energy)
            / (from_food + from_grass).max(f32::MIN_POSITIVE))
        .min(1.0);
        for (px, py, good) in patches {
            self.wildlife
                .pasture
                .crop(px, py, from_grass * share * appetite(kind) * good / lush);
        }
        let mut energy = self.wildlife.animals[i].energy + (from_food + from_grass) * share;
        let mut picked = from_food * share;
        // What it came across was not enough: it goes to the wild food it can see.
        if energy < HUNGRY_ENERGY {
            let seen = self.food_near(x, y, HUNGRY_REACH).len() as f32;
            let more = (HUNGRY_ENERGY - energy).min(seen * FOOD_ENERGY / appetite(kind));
            energy += more;
            picked += more;
        }
        let a = &mut self.wildlife.animals[i];
        a.energy = energy.min(1.0);
        if a.energy <= 0.0 {
            a.alive = false;
        }
        if kind.predator() || picked <= 0.0 {
            return;
        }
        let tiles = picked * appetite(kind) / FOOD_ENERGY;
        let strip = tiles as usize + usize::from(self.rng.random::<f32>() < tiles.fract());
        if strip > 0 {
            for (_, fx, fy) in self.food_near(x, y, HUNGRY_REACH).into_iter().take(strip) {
                self.strip_food(fx, fy);
            }
        }
    }

    /// The wild food tiles near (`x`, `y`) as (distance, x, y), nearest first.
    fn food_near(&self, x: i32, y: i32, reach: i32) -> Vec<(i32, i32, i32)> {
        let mut food = Vec::new();
        for ((left, fy), row) in rows_around(&self.grid, x, y, reach) {
            for (fx, &tile) in (left..).zip(row) {
                if tile == Tile::Food as i8 {
                    food.push(((fx - x).abs() + (fy - y).abs(), fx, fy));
                }
            }
        }
        food.sort_unstable();
        food
    }

    /// Wild food eaten down to the grass. Planted crops and orchards (`plantings`) are left standing. The crop
    /// of a farm plot is not a food tile at all: grazers reach it only through `fields::raid_crops`, which a
    /// fence stops and the tribe hears of.
    fn strip_food(&mut self, x: i32, y: i32) {
        if !self
            .farming
            .plantings
            .contains_key(&(WorldGrid::idx(x, y) as u32))
        {
            self.grid.set(x, y, Tile::Grass);
        }
    }

    /// Cropped pasture grows back in the growing seasons, and the soil under it follows. The soil of a farm
    /// plot is its farmers' to wear out and to mend.
    pub(crate) fn tick_pasture(&mut self) {
        let steps = beat::beats(self.tick_count, REGROW_STEP, 40);
        if steps == 0 {
            return;
        }
        let regrown = crate::sim::nature::seasons::food_season(self.season()) * (steps * REGROW_STEP) as f32
            / REGROW_TICKS;
        let plots: crate::hashing::FxHashSet<(i32, i32)> =
            self.farming.farms.iter().map(|f| (f.x, f.y)).collect();
        for p in 0..self.wildlife.pasture.cropped.len() {
            let cropped = &mut self.wildlife.pasture.cropped[p];
            *cropped = (*cropped - regrown).max(0.0);
            let change = *cropped - self.wildlife.pasture.soil[p];
            if change == 0.0 || (change.abs() < 0.05 && *cropped > 0.0) {
                continue;
            }
            self.wildlife.pasture.soil[p] = *cropped;
            let (px, py) = ((p % COLS * PATCH) as i32, (p / COLS * PATCH) as i32);
            for y in py..py + PATCH as i32 {
                for x in px..px + PATCH as i32 {
                    if !matches!(self.grid.get(x, y), Tile::Grass | Tile::Food) || plots.contains(&(x, y)) {
                        continue;
                    }
                    if change > 0.0 {
                        self.grid.reduce_fertility(x, y, change * BARE_SOIL_LOSS);
                    } else if self.grid.fertility_at(x, y) < self.grid.biome_at(x, y).base_fertility() {
                        self.grid.restore_fertility(x, y, -change * BARE_SOIL_LOSS);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
        sim.pace.stride = stride;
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
                sim.farming.plantings.insert(WorldGrid::idx(x, y) as u32, tree);
                sim.grid.set(x, y, Tile::Food);
            }
            // Ripe plots, one of them on a tile where wild food also came up.
            let plots = [(207, 208), (208, 208)];
            for (id, (x, y)) in (1..).zip(plots) {
                sim.farming.farms.push(Farm {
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
            for f in &sim.farming.farms {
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
}
