//! Industry leaves its mark. Factories, refineries and coal plants foul the
//! air around them: the soil sours, and people who live in the smoke wear
//! down. Woodland drinks the smoke in, so a tribe or a god who plants trees
//! around its mills breathes easier, and the later ages learn to build clean.

use crate::hashing::FxHashMap;
use crate::math::DetMath;
use crate::sim::civ::eras::Era;
use crate::sim::civ::government::LawKind;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::simulation::Simulation;
use crate::sim::tech::buildings::BuildingKind;
use crate::world::tiles::Tile;
use serde::{Deserialize, Serialize};

/// How far a source's smoke reaches, in tiles.
pub const SMOG_REACH: f32 = 9.0;
/// Smog thicker than this wears on the people living in it.
const BREATHLESS: f32 = 0.25;
/// Health a day in the thickest smoke costs.
const SMOG_HARM: f32 = 0.03;
/// Fertility a day at a source's heart costs the soil.
const SMOG_SOURING: f32 = 0.004;
/// Share of its smoke a building still gives off where the law protects the land.
const PROTECTED_EMISSION: f32 = 0.6;
/// Most smoke the trees around a source can drink in.
const MAX_ABSORB: f32 = 0.7;

/// A chimney or pit fouling the air, with the trees around it accounted for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SmogSource {
    pub x: f32,
    pub y: f32,
    pub strength: f32,
}

/// How much smoke a building gives off in its owner's age.
pub fn emission(kind: BuildingKind, era: Era) -> f32 {
    use BuildingKind::*;
    let base = match kind {
        PowerPlant => 1.5,
        Refinery => 1.2,
        Factory => 1.0,
        Mine => 0.3,
        _ => return 0.0,
    };
    // The information age learns to filter its chimneys; the solar age is clean.
    if era >= Era::Solar {
        0.0
    } else if era >= Era::Information {
        base * 0.4
    } else {
        base
    }
}

impl Simulation {
    /// How thick the smog is at (x, y): 0 clear, 1 and up choking.
    pub(crate) fn smog_at(&self, x: f32, y: f32) -> f32 {
        self.smog
            .iter()
            .map(|s| {
                let d = (s.x - x).det_hypot(s.y - y);
                if d >= SMOG_REACH {
                    0.0
                } else {
                    s.strength * (1.0 - d / SMOG_REACH)
                }
            })
            .sum()
    }

    fn smog_sources(&self) -> Vec<SmogSource> {
        let mut out = Vec::new();
        for b in self.buildings.iter().filter(|b| b.is_operational()) {
            let owner_era = b
                .owner_lineage
                .as_deref()
                .map_or(Era::Industrial, |l| self.era(l));
            let mut raw = emission(b.kind, owner_era);
            if raw <= 0.0 {
                continue;
            }
            if b.owner_lineage
                .is_some_and(|l| self.has_law(&l, LawKind::EnvironmentalProtection))
            {
                raw *= PROTECTED_EMISSION;
            }
            let (fw, fh) = b.kind.footprint();
            let (x, y) = (b.x as f32 + fw as f32 / 2.0, b.y as f32 + fh as f32 / 2.0);
            let mut trees = 0u32;
            for dy in -4..=4 {
                for dx in -4..=4 {
                    if self.grid.biome_at(x as i32 + dx, y as i32 + dy).wooded() {
                        trees += 1;
                    }
                }
            }
            let absorbed = (trees as f32 * 0.025).min(MAX_ABSORB);
            out.push(SmogSource {
                x,
                y,
                strength: raw * (1.0 - absorbed),
            });
        }
        out
    }

    /// Rain washes industrial fallout into surface water. Rebuild from live
    /// emitters so that closing a plant or filtering its smoke clears the plume.
    fn runoff(&self, exposure: &mut FxHashMap<(i32, i32), f32>) {
        let mut edge: Vec<_> = exposure
            .iter()
            .filter(|&(&(x, y), &v)| v > BREATHLESS && self.grid.get(x, y) == Tile::Water)
            .map(|(&p, &v)| (p, v))
            .collect();
        for _ in 0..6 {
            let mut next = Vec::new();
            for ((x, y), value) in edge {
                let diluted = value * 0.82;
                if diluted < 0.05 {
                    continue;
                }
                for point in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if self.grid.get(point.0, point.1) != Tile::Water {
                        continue;
                    }
                    let old = exposure.entry(point).or_default();
                    if diluted > *old {
                        *old = diluted;
                        next.push((point, diluted));
                    }
                }
            }
            edge = next;
        }
    }

    fn avoid_pollution(&mut self, exposure: &FxHashMap<(i32, i32), f32>) {
        for animal in &mut self.animals {
            if !animal.alive || animal.is_tame() || animal.sleeping || animal.away || animal.kind.monster() {
                continue;
            }
            let (x, y) = (animal.x as i32, animal.y as i32);
            let mut best = exposure.get(&(x, y)).copied().unwrap_or_default();
            if best <= BREATHLESS {
                continue;
            }
            let mut step = (0, 0);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = (x + dx, y + dy);
                let level = exposure.get(&p).copied().unwrap_or_default();
                if level < best && animal.kind.fits_ground(self.grid.get(p.0, p.1)) {
                    best = level;
                    step = (dx, dy);
                }
            }
            animal.x += step.0 as f32;
            animal.y += step.1 as f32;
        }
    }

    /// Once a day: recompute the smoke, sour the soil under it, and wear on
    /// the people breathing it.
    pub(crate) fn tick_smog(&mut self) {
        if !crate::sim::beat::falls(self.tick_count, DAY_LENGTH) {
            return;
        }
        self.smog = self.smog_sources();
        if self.smog.is_empty() {
            return;
        }
        let mut exposure = FxHashMap::default();
        let reach = SMOG_REACH as i32;
        for s in &self.smog {
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    if d >= SMOG_REACH {
                        continue;
                    }
                    let smoke = s.strength * (1.0 - d / SMOG_REACH);
                    *exposure.entry((s.x as i32 + dx, s.y as i32 + dy)).or_default() += smoke;
                    let amount = SMOG_SOURING * smoke;
                    self.grid
                        .reduce_fertility(s.x as i32 + dx, s.y as i32 + dy, amount);
                }
            }
        }
        self.runoff(&mut exposure);
        self.avoid_pollution(&exposure);
        let now = self.tick_count;
        let thick: Vec<(usize, f32)> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive)
            .map(|(i, o)| (i, self.smog_at(o.x, o.y)))
            .filter(|&(_, s)| s > BREATHLESS)
            .collect();
        for (i, smog) in thick {
            let o = &mut self.organisms[i];
            o.health = (o.health - SMOG_HARM * smog.min(2.0)).max(0.0);
            o.mark_harm(crate::organism::organism::Harm::Sickness, now);
            o.think("the air is thick with smoke", now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::tech::buildings::Building;
    use crate::world::grid::WorldGrid;
    use crate::world::tiles::Biome;

    fn factory_world(trees: bool) -> Simulation {
        let mut sim = Simulation::new(71);
        sim.buildings.clear();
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
        sim.buildings.push(f);
        sim
    }

    #[test]
    fn fish_follow_cleaner_water_and_stop_retreating_after_shutdown() {
        use crate::organism::animal::{Animal, AnimalKind};
        let mut sim = factory_world(false);
        for y in 95..=105 {
            for x in 95..=118 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for x in 102..=116 {
            sim.grid.set(x, 101, Tile::Water);
        }
        sim.animals = vec![Animal::new(1, 105., 101., AnimalKind::Fish)];
        sim.tick_count = DAY_LENGTH;
        sim.tick_smog();
        assert_eq!((sim.animals[0].x, sim.animals[0].y), (106., 101.));
        sim.buildings.clear();
        sim.tick_count += DAY_LENGTH;
        sim.tick_smog();
        assert_eq!(sim.animals[0].x, 106.);
    }

    #[test]
    fn runoff_does_not_cross_dry_land() {
        let mut sim = factory_world(false);
        for y in 95..=105 {
            for x in 95..=118 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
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
        use crate::sim::civ::government::{Government, GovernmentKind, Law};
        let smoke = |protected: bool| {
            let mut sim = factory_world(false);
            sim.buildings[0].owner_lineage = Some("mill".into());
            let mut government = Government::new("mill".into(), GovernmentKind::Federation, 0);
            if protected {
                government.laws.push(Law {
                    kind: LawKind::EnvironmentalProtection,
                    enacted_tick: 0,
                });
            }
            sim.lineage_eras.insert("mill".into(), Era::Information);
            sim.governments.insert("mill".into(), government);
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
            emission(BuildingKind::Factory, Era::Industrial)
                > emission(BuildingKind::Factory, Era::Information)
        );
        assert_eq!(emission(BuildingKind::Factory, Era::Solar), 0.0);
        assert_eq!(emission(BuildingKind::House, Era::Industrial), 0.0);
    }
}
