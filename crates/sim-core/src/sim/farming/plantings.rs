//! Crops, orchards and saplings the player plants by hand. They grow on
//! their own (faster in the rain, slower in a drought or on poor ground),
//! ripen into food anyone can eat, and regrow once eaten. Saplings grow up
//! into forest. Fire, flood and new buildings destroy them.

use super::ports::*;
use crate::world::tiles::Tile;

use serde::{Deserialize, Serialize};

/// Plantings advance in steps this many ticks apart.
pub const PLANT_STEP_TICKS: u64 = 10;
/// How often blooming flowers cheer the people around them.
const BLOOM_STEP: u64 = 60;
/// Most plantings the world keeps, so a long brush stroke can't grow
/// without bound.
pub const MAX_PLANTINGS: usize = 4000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlantKind {
    Crop,
    Orchard,
    Sapling,
    /// Blooms in place instead of fruiting; people nearby are happier.
    Flower,
    /// A bush that fruits, is picked and fruits again; it sleeps through winter.
    Berry,
    /// Grows only in shade (woods, taiga, jungle, wetland); fast in autumn.
    Mushroom,
    /// A broadleaf sapling that grows into a forest of oaks.
    Oak,
    /// A conifer sapling that grows into a taiga of pines; slow, but grows in winter.
    Pine,
    /// A palm that takes root only near water and grows into jungle.
    Palm,
}

impl PlantKind {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "crop" | "crops" | "seeds" => Some(PlantKind::Crop),
            "orchard" | "fruit" => Some(PlantKind::Orchard),
            "sapling" | "tree" | "trees" => Some(PlantKind::Sapling),
            "flower" | "flowers" => Some(PlantKind::Flower),
            "berry" | "berries" | "bush" => Some(PlantKind::Berry),
            "mushroom" | "mushrooms" => Some(PlantKind::Mushroom),
            "oak" | "oaks" => Some(PlantKind::Oak),
            "pine" | "pines" | "conifer" => Some(PlantKind::Pine),
            "palm" | "palms" | "coconut" => Some(PlantKind::Palm),
            _ => None,
        }
    }

    pub fn id(self) -> u8 {
        match self {
            PlantKind::Crop => 0,
            PlantKind::Orchard => 1,
            PlantKind::Sapling => 2,
            PlantKind::Flower => 3,
            PlantKind::Berry => 4,
            PlantKind::Mushroom => 5,
            PlantKind::Oak => 6,
            PlantKind::Pine => 7,
            PlantKind::Palm => 8,
        }
    }

    /// Growth points needed to ripen (or, for a sapling, to become forest).
    /// Normal conditions add 10 points every step.
    fn ripe_at(self) -> u16 {
        match self {
            PlantKind::Crop => 500,
            PlantKind::Orchard => 1100,
            PlantKind::Sapling => 1600,
            PlantKind::Flower => 250,
            PlantKind::Berry => 600,
            PlantKind::Mushroom => 400,
            PlantKind::Oak => 1800,
            PlantKind::Pine => 1400,
            PlantKind::Palm => 1200,
        }
    }

    /// Where growth restarts after the food has been eaten.
    fn regrow_from(self) -> u16 {
        match self {
            PlantKind::Crop => 150,
            PlantKind::Orchard => 700,
            PlantKind::Sapling => 0,
            PlantKind::Flower => 0,
            PlantKind::Berry => 200,
            PlantKind::Mushroom => 120,
            PlantKind::Oak | PlantKind::Pine | PlantKind::Palm => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Planting {
    pub kind: PlantKind,
    pub growth: u16,
    pub ripe: bool,
    #[serde(default)]
    pub harvests: u16,
}

impl Planting {
    pub fn new(kind: PlantKind) -> Self {
        Planting {
            kind,
            growth: 0,
            ripe: false,
            harvests: 0,
        }
    }

    /// 0-3 for growing plants, 4 when ripe. The client draws one sprite
    /// per stage.
    pub fn stage(&self) -> u8 {
        if self.ripe {
            return 4;
        }
        ((self.growth as u32 * 4) / self.kind.ripe_at() as u32).min(3) as u8
    }
}

/// A round brush: slightly fuller than a strict circle so small radii
/// don't come out as plus signs.
fn in_disc(dx: i32, dy: i32, r: i32) -> bool {
    // Widened: command points are clamped to +/-100_000, so dx*dx can pass i32::MAX.
    let (dx, dy, r) = (i64::from(dx), i64::from(dy), i64::from(r));
    dx * dx + dy * dy <= r * r + r / 2
}

fn xy(i: u32) -> (i32, i32) {
    ((i as usize % WIDTH) as i32, (i as usize / WIDTH) as i32)
}

/// Ground a plant can grow on.
fn plantable(tile: Tile) -> bool {
    matches!(tile, Tile::Grass | Tile::Sand | Tile::Ash | Tile::Food)
}

/// Ground that kills a planting outright.
fn destroys(tile: Tile) -> bool {
    matches!(
        tile,
        Tile::Water
            | Tile::Fire
            | Tile::Flooded
            | Tile::Rock
            | Tile::Hut
            | Tile::Mineral
            | Tile::Scorched
            | Tile::Void
            | Tile::Campfire
    )
}

/// How fast each kind grows in each season: crops and fruit wait out the
/// winter, young trees creep along.
fn season_growth(kind: PlantKind, season: &str) -> f32 {
    match (kind, season) {
        (PlantKind::Flower, "abundance" | "recovery") => 1.4,
        (_, "abundance") => 1.2,
        (PlantKind::Mushroom, "scarcity") => 0.2,
        (PlantKind::Mushroom, "decline") => 1.5,
        (PlantKind::Pine, "scarcity") => 0.6,
        (PlantKind::Oak, "scarcity") => 0.3,
        (PlantKind::Sapling, "scarcity") => 0.3,
        (_, "scarcity") => 0.0,
        (PlantKind::Crop, "decline") => 0.7,
        _ => 1.0,
    }
}

impl PlantKind {
    /// Trees grow into a wood of their own kind when they mature.
    pub fn is_tree(self) -> bool {
        matches!(
            self,
            PlantKind::Sapling | PlantKind::Oak | PlantKind::Pine | PlantKind::Palm
        )
    }
}

/// The biome a tree leaves behind when it matures.
fn species_biome(kind: PlantKind, biome: Biome) -> Biome {
    match kind {
        PlantKind::Oak => Biome::Forest,
        PlantKind::Pine => Biome::Taiga,
        PlantKind::Palm => Biome::Jungle,
        _ => forest_for(biome),
    }
}

/// Whether water lies within `r` tiles of a point (palms need it).
fn near_water(grid: &impl Soil, x: i32, y: i32, r: i32) -> bool {
    (-r..=r).any(|dy| {
        (-r..=r).any(|dx| Map::in_bounds(x + dx, y + dy) && grid.get(x + dx, y + dy) == Tile::Water)
    })
}

/// Woods and wet ground where mushrooms grow.
fn shaded(biome: Biome) -> bool {
    matches!(
        biome,
        Biome::Forest | Biome::Taiga | Biome::Jungle | Biome::Wetland
    )
}

fn biome_growth(biome: Biome) -> f32 {
    match biome {
        Biome::Wetland | Biome::Jungle => 1.25,
        Biome::Grassland | Biome::Forest | Biome::Savanna => 1.0,
        Biome::Taiga | Biome::Volcanic => 0.8,
        Biome::Tundra | Biome::Desert | Biome::Badlands => 0.45,
    }
}

/// The forest a sapling matures into, matched to its climate.
fn forest_for(biome: Biome) -> Biome {
    match biome {
        Biome::Tundra | Biome::Taiga => Biome::Taiga,
        Biome::Jungle | Biome::Wetland => Biome::Jungle,
        _ => Biome::Forest,
    }
}

impl<W: Countryside> Turn<'_, W> {
    /// Plant inside the radius. Crops fill every tile, orchards every
    /// other tile, saplings a loose scatter so a planted wood looks wild.
    pub(crate) fn plant(&mut self, x: i32, y: i32, kind: PlantKind, radius: i32) -> usize {
        let r = radius.clamp(0, 12);
        let mut planted = 0;
        for dy in -r..=r {
            for dx in -r..=r {
                if !in_disc(dx, dy, r) {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if !Map::in_bounds(nx, ny) || !plantable(self.world.soil().get(nx, ny)) {
                    continue;
                }
                if kind == PlantKind::Palm && !near_water(self.world.soil(), nx, ny, 4) {
                    continue;
                }
                if kind == PlantKind::Mushroom && !shaded(self.world.soil().biome_at(nx, ny)) {
                    continue;
                }
                let spaced = match kind {
                    PlantKind::Crop => true,
                    PlantKind::Orchard => (nx + ny) % 2 == 0,
                    PlantKind::Sapling | PlantKind::Oak | PlantKind::Pine => {
                        r == 0 || self.world.roll() < 0.45
                    }
                    PlantKind::Palm => (nx + ny) % 3 == 0,
                    PlantKind::Flower => r == 0 || self.world.roll() < 0.7,
                    PlantKind::Berry => (nx + ny) % 2 == 0,
                    PlantKind::Mushroom => r == 0 || self.world.roll() < 0.5,
                };
                if !spaced || self.farming.plantings.len() >= MAX_PLANTINGS {
                    continue;
                }
                let i = Map::idx(nx, ny) as u32;
                if self.farming.plantings.get(&i).is_some_and(|p| p.kind == kind) {
                    continue;
                }
                if self.world.soil().get(nx, ny) == Tile::Food {
                    self.world.soil_mut().set(nx, ny, Tile::Grass);
                }
                self.farming.plantings.insert(i, Planting::new(kind));
                planted += 1;
            }
        }
        if planted > 0 {
            self.farming.planting_revision = self.farming.planting_revision.wrapping_add(1);
        }
        planted
    }

    /// Make every planting inside the radius ripe at once.
    pub(crate) fn ripen_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        let mut ripened = 0;
        let keys: Vec<u32> = self.farming.plantings.keys().copied().collect();
        for i in keys {
            let (px, py) = xy(i);
            if !in_disc(px - x, py - y, radius) {
                continue;
            }
            if let Some(p) = self.farming.plantings.get_mut(&i) {
                if !p.ripe {
                    p.growth = p.kind.ripe_at();
                    ripened += 1;
                }
            }
        }
        ripened
    }

    /// Sunshine on the fields: every planting in the disc that is still growing
    /// gains a stretch of growth. It never ripens one by itself.
    pub(crate) fn warm_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        let mut warmed = 0;
        let keys: Vec<u32> = self.farming.plantings.keys().copied().collect();
        for i in keys {
            let (px, py) = xy(i);
            if !in_disc(px - x, py - y, radius) {
                continue;
            }
            if let Some(p) = self.farming.plantings.get_mut(&i) {
                let cap = p.kind.ripe_at() - 1;
                if !p.ripe && p.growth < cap {
                    p.growth = (p.growth + 150).min(cap);
                    warmed += 1;
                }
            }
        }
        if warmed > 0 {
            self.farming.planting_revision = self.farming.planting_revision.wrapping_add(1);
        }
        warmed
    }

    /// Kill every planting inside the radius.
    pub(crate) fn wither_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        let before = self.farming.plantings.len();
        self.farming.plantings.retain(|&i, _| {
            let (px, py) = xy(i);
            !in_disc(px - x, py - y, radius)
        });
        let withered = before - self.farming.plantings.len();
        if withered > 0 {
            self.farming.planting_revision = self.farming.planting_revision.wrapping_add(1);
        }
        withered
    }

    /// Frost kills fields of crops; orchards and saplings ride it out.
    pub(crate) fn frost_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        let before = self.farming.plantings.len();
        self.farming.plantings.retain(|&i, p| {
            let (px, py) = xy(i);
            p.kind != PlantKind::Crop || !in_disc(px - x, py - y, radius)
        });
        let killed = before - self.farming.plantings.len();
        if killed > 0 {
            self.farming.planting_revision = self.farming.planting_revision.wrapping_add(1);
        }
        killed
    }

    pub(crate) fn tick_plantings(&mut self) {
        if self.farming.plantings.is_empty() || !crate::sim::beat::falls(self.tick_count, PLANT_STEP_TICKS) {
            return;
        }
        let wet = self.world.wet();
        let weather = if self.world.drought() {
            0.3
        } else if wet {
            1.6
        } else {
            1.0
        };
        let season_name = self.world.season();
        let hard_winter = self.world.hard_winter();
        let mut dead: Vec<u32> = Vec::new();
        let mut eaten: Vec<(i32, i32)> = Vec::new();
        let mut forests = 0;
        let mut changed = false;
        let keys: Vec<u32> = self.farming.plantings.keys().copied().collect();
        for i in keys {
            let (x, y) = xy(i);
            let tile = self.world.soil().get(x, y);
            if destroys(tile) {
                dead.push(i);
                continue;
            }
            let biome = self.world.soil().biome_at(x, y);
            let Some(p) = self.farming.plantings.get_mut(&i) else {
                continue;
            };
            let stage = p.stage();
            let winter = season_name == "scarcity";
            if p.kind == PlantKind::Flower && p.ripe {
                // Blooms last until the cold, then die back to the root.
                if winter && self.world.roll() < 0.02 {
                    p.ripe = false;
                    p.growth = 0;
                    changed = true;
                }
                continue;
            }
            if p.ripe {
                if tile == Tile::Food {
                    // Produce left in the field through winter rots away.
                    if winter && !p.kind.is_tree() && self.world.roll() < 0.003 {
                        self.world.soil_mut().set(x, y, Tile::Grass);
                        p.ripe = false;
                        p.growth = p.kind.regrow_from();
                        changed = true;
                    }
                    continue;
                }
                // Someone ate it: start the next crop.
                p.ripe = false;
                p.growth = p.kind.regrow_from();
                p.harvests = p.harvests.saturating_add(1);
                eaten.push((x, y));
                changed = true;
                continue;
            }
            // A hard winter's frost kills fields that have not ripened.
            if winter && hard_winter && p.kind == PlantKind::Crop && self.world.roll() < 0.01 {
                dead.push(i);
                continue;
            }
            let season = season_growth(p.kind, season_name);
            if tile == Tile::Snow || season <= 0.0 {
                continue;
            }
            let near_water = [
                (-2i32, 0i32),
                (2, 0),
                (0, -2),
                (0, 2),
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
            ]
            .iter()
            .any(|&(dx, dy)| {
                Map::in_bounds(x + dx, y + dy) && self.world.soil().get(x + dx, y + dy) == Tile::Water
            });
            let water = if near_water { 1.3 } else { 1.0 };
            let soil = 0.6 + self.world.soil().fertility(i as usize).clamp(0.0, 1.0) * 0.6;
            let step = 10.0 * weather * season * water * soil * biome_growth(biome);
            p.growth = p.growth.saturating_add(step.round().max(1.0) as u16);
            if p.growth < p.kind.ripe_at() {
                changed |= p.stage() != stage;
                continue;
            }
            changed = true;
            match p.kind {
                PlantKind::Crop | PlantKind::Orchard | PlantKind::Berry | PlantKind::Mushroom => {
                    p.ripe = true;
                    self.world.soil_mut().set(x, y, Tile::Food);
                }
                PlantKind::Flower => p.ripe = true,
                PlantKind::Sapling | PlantKind::Oak | PlantKind::Pine | PlantKind::Palm => {
                    let idx = i as usize;
                    self.world
                        .soil_mut()
                        .change_biome(idx, species_biome(p.kind, biome) as u8);
                    let fertile = self.world.soil().fertility(idx).max(0.7);
                    self.world.soil_mut().set_fertility(idx, fertile);
                    if tile != Tile::Grass {
                        self.world.soil_mut().set(x, y, Tile::Grass);
                    }
                    dead.push(i);
                    forests += 1;
                }
            }
        }
        changed |= !dead.is_empty();
        for i in dead {
            self.farming.plantings.remove(&i);
        }
        if changed {
            self.farming.planting_revision = self.farming.planting_revision.wrapping_add(1);
        }
        if crate::sim::beat::falls(self.tick_count, BLOOM_STEP) {
            self.flowers_cheer();
        }
        if forests >= 6 {
            self.world.event("bless", "the gods", "a planted wood grew tall");
        }
        self.learn_farming_from(&eaten);
    }

    /// People near blooming flowers grow a little happier.
    pub(crate) fn flowers_cheer(&mut self) {
        let blooms: std::collections::BTreeSet<u32> = self
            .farming
            .plantings
            .iter()
            .filter(|(_, p)| p.kind == PlantKind::Flower && p.ripe)
            .map(|(&i, _)| i)
            .collect();
        if blooms.is_empty() {
            return;
        }
        for o in self.world.people_mut().iter_mut().filter(|o| o.alive()) {
            let (ox, oy) = (o.x() as i32, o.y() as i32);
            let near = (-3..=3).any(|dy| {
                (-3..=3).any(|dx| {
                    let (x, y) = (ox + dx, oy + dy);
                    Map::in_bounds(x, y) && blooms.contains(&(Map::idx(x, y) as u32))
                })
            });
            if near {
                o.cheer((o.hope() + 0.02).min(1.0), (o.comfort() + 0.02).min(1.0));
            }
        }
    }

    /// Tribes that eat from the gods' fields may learn to farm themselves.
    fn learn_farming_from(&mut self, eaten: &[(i32, i32)]) {
        for &(x, y) in eaten {
            if self.world.roll() > 0.04 {
                continue;
            }
            let Some(o) =
                self.world.people_mut().iter_mut().find(|o| {
                    o.alive() && (o.x() - x as f32).abs() <= 2.0 && (o.y() - y as f32).abs() <= 2.0
                })
            else {
                continue;
            };
            if o.knows("agriculture") {
                continue;
            }
            o.learn("agriculture");
            o.think("the gods' fields taught me to sow", self.tick_count);
            let who = o.name().to_owned();
            self.world
                .event("discovery", &who, "learned to farm from the gods' fields");
        }
    }
}

#[cfg(test)]
#[path = "plantings_tests.rs"]
mod tests;
