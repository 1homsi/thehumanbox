//! Industry leaves its mark. Factories, refineries and coal plants foul the
//! air around them: the soil sours, and people who live in the smoke wear
//! down. Woodland drinks the smoke in, so a tribe or a god who plants trees
//! around its mills breathes easier, and the later ages learn to build clean.
//! The wind carries the smoke, so the downwind side of a mill is the bad one,
//! and rain washes it into the water, where it stays a while after the mill
//! has gone and sickens what drinks or swims there.

use crate::hashing::FxHashMap;
use crate::math::DetMath;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::nature::waters::Fouled;
use crate::sim::pace::town_lod::chance;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::LawKind;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;
use rand::RngExt;
use serde::{Deserialize, Serialize};

/// How far a source's smoke reaches, in tiles.
pub const SMOG_REACH: f32 = 9.0;
/// How far a gale draws a plume out: at 0 the smoke spreads evenly, near 1 it all goes downwind.
const WIND_DRAW: f32 = 0.7;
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
/// Share of its foulness water keeps from one day to the next once nothing fouls it.
const STAYS_FOUL: f32 = 0.7;
/// Water less foul than this is clean again.
const CLEAN: f32 = 0.08;
/// Most fouled water cells kept.
const MAX_FOULED: usize = 6000;
/// Water fouler than this is seen to be bad, and avoided while there is any other.
pub(crate) const LOOKS_FOUL: f32 = 0.2;
/// The infection a drink of the foulest water leaves in someone with no resilience.
const FOUL_DOSE: f32 = 0.7;
/// Chance a day that a fish in the foulest water dies.
const FISH_TOLL: f32 = 0.2;
/// Chance a day that a kept animal watered at the foulest water dies.
const STOCK_TOLL: f32 = 0.05;
/// How far livestock go to drink.
const STOCK_DRINKS: i32 = 4;

/// A chimney or pit fouling the air, with the trees around it accounted for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SmogSource {
    pub x: f32,
    pub y: f32,
    pub strength: f32,
    /// The wind when the smoke was last looked at.
    #[serde(default)]
    pub wind: [f32; 2],
}

impl SmogSource {
    /// How thick this source's smoke is `dx`, `dy` tiles from it. The plume is an ellipse with the source
    /// at one focus, longer and narrower the harder the wind blows.
    fn smoke(&self, dx: f32, dy: f32) -> f32 {
        let d = dx.det_hypot(dy);
        let force = self.wind[0].det_hypot(self.wind[1]);
        let reach = if d < 0.01 || force < 0.01 {
            SMOG_REACH
        } else {
            let draw = WIND_DRAW * force.min(1.0);
            let along = (dx * self.wind[0] + dy * self.wind[1]) / (d * force);
            SMOG_REACH * (1.0 - draw * draw) / (1.0 - draw * along)
        };
        if d >= reach {
            0.0
        } else {
            self.strength * (1.0 - d / reach)
        }
    }

    /// The farthest the smoke goes, straight downwind.
    fn farthest(&self) -> i32 {
        let force = self.wind[0].det_hypot(self.wind[1]).min(1.0);
        (SMOG_REACH * (1.0 + WIND_DRAW * force)).ceil() as i32
    }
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
        self.nature.smog.iter().map(|s| s.smoke(x - s.x, y - s.y)).sum()
    }

    fn smog_sources(&self) -> Vec<SmogSource> {
        let mut out = Vec::new();
        for b in self.settlements.buildings.iter().filter(|b| b.is_operational()) {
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
                wind: [self.nature.weather.wind_x, self.nature.weather.wind_y],
            });
        }
        out
    }

    /// Rain washes industrial fallout into surface water, and the stream carries it: far downhill, a little
    /// way across still water, hardly at all upstream.
    fn runoff(&self, exposure: &mut FxHashMap<(i32, i32), f32>) {
        let mut edge: Vec<_> = exposure
            .iter()
            .filter(|&(&(x, y), &v)| v > BREATHLESS && self.grid.get(x, y) == Tile::Water)
            .map(|(&p, &v)| (p, v))
            .collect();
        edge.sort_unstable_by_key(|&(p, _)| p);
        for _ in 0..24 {
            let mut next = Vec::new();
            for ((x, y), value) in edge {
                let height = self.grid.elevation[WorldGrid::idx(x, y)];
                for point in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if self.grid.get(point.0, point.1) != Tile::Water {
                        continue;
                    }
                    let fall = height - self.grid.elevation[WorldGrid::idx(point.0, point.1)];
                    let diluted = value
                        * if fall > 0.0005 {
                            0.94
                        } else if fall < -0.0005 {
                            0.6
                        } else {
                            0.82
                        };
                    if diluted < 0.05 {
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

    /// The water takes up what runs into it today and rinses out some of what was there.
    fn foul_the_water(&mut self, days: u64, exposure: &FxHashMap<(i32, i32), f32>) {
        let mut levels: std::collections::BTreeMap<[i32; 2], f32> = self
            .nature
            .waters
            .fouled
            .iter()
            .map(|f| (f.at, f.level * STAYS_FOUL.det_powf(days as f32)))
            .collect();
        for (&(x, y), &smoke) in exposure {
            if smoke > BREATHLESS && self.grid.get(x, y) == Tile::Water {
                let level = levels.entry([x, y]).or_default();
                *level = level.max(smoke.min(1.0));
            }
        }
        let fouled = levels
            .into_iter()
            .filter(|&([x, y], level)| {
                level > CLEAN && matches!(self.grid.get(x, y), Tile::Water | Tile::Ice)
            })
            .map(|(at, level)| Fouled { at, level })
            .take(MAX_FOULED)
            .collect();
        self.set_fouled(fouled);
    }

    /// The water industry has fouled is now this. The grid keeps which of it looks foul, for the thirsty.
    pub(crate) fn set_fouled(&mut self, fouled: Vec<Fouled>) {
        self.nature.waters.fouled = fouled;
        let foul = self.nature.waters.fouled.iter().filter(|f| f.level > LOOKS_FOUL);
        self.grid.set_foul_water(foul.map(|f| (f.at[0], f.at[1])));
    }

    /// Foul water kills some of the fish in it and of the livestock watered at it.
    fn foul_water_takes_its_toll(&mut self, days: u64) {
        if self.nature.waters.fouled.is_empty() {
            return;
        }
        for a in self.wildlife.animals.iter_mut().filter(|a| a.alive && !a.away) {
            let (x, y) = (a.x as i32, a.y as i32);
            if a.kind.aquatic() {
                let foul = self.nature.waters.foulness(x, y);
                if foul > LOOKS_FOUL && self.rng.random::<f32>() < chance(foul * FISH_TOLL, days) {
                    a.alive = false;
                    self.nature.waters.stats.fish_killed += 1;
                }
            } else if a.is_kept() {
                let nearest = (-STOCK_DRINKS..=STOCK_DRINKS)
                    .flat_map(|dx| (-STOCK_DRINKS..=STOCK_DRINKS).map(move |dy| (dx, dy)))
                    .filter(|&(dx, dy)| self.grid.get(x + dx, y + dy) == Tile::Water)
                    .min_by_key(|&(dx, dy)| (dx * dx + dy * dy, dx, dy));
                if let Some((dx, dy)) = nearest {
                    let foul = self.nature.waters.foulness(x + dx, y + dy);
                    if foul > LOOKS_FOUL && self.rng.random::<f32>() < chance(foul * STOCK_TOLL, days) {
                        a.alive = false;
                        self.nature.waters.stats.stock_killed += 1;
                    }
                }
            }
        }
    }

    /// Someone drinks at (x, y). Foul water makes them ill; a second mouthful of it makes them no worse
    /// than the first. True when the water was foul.
    pub(crate) fn drink_foul_water(&mut self, idx: usize, x: i32, y: i32) -> bool {
        let foul = self.nature.waters.foulness(x, y);
        if foul <= LOOKS_FOUL {
            return false;
        }
        let o = &mut self.organisms[idx];
        let dose = foul * FOUL_DOSE * (1.0 - 0.6 * o.traits.resilience.clamp(0.0, 1.0));
        if o.sickness.infection() < 0.15 && dose >= 0.15 {
            self.history.sickness_events += 1;
        }
        o.sickness.worsen_to(dose);
        // Nobody is sent to bad water, and they would rather not come back.
        for place in [(x, y), (o.x as i32, o.y as i32)] {
            if let Some(v) = o.water_memory.get_mut(&place) {
                *v *= 0.3;
            }
        }
        o.think("the water tastes foul", self.tick_count);
        self.nature.waters.stats.foul_drinks += 1;
        true
    }

    fn avoid_pollution(&mut self, exposure: &FxHashMap<(i32, i32), f32>) {
        for animal in &mut self.wildlife.animals {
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
        let days = crate::sim::beat::beats(self.tick_count, DAY_LENGTH, 0);
        if days == 0 {
            return;
        }
        self.nature.smog = self.smog_sources();
        if self.nature.smog.is_empty() && self.nature.waters.fouled.is_empty() {
            return;
        }
        let mut exposure = FxHashMap::default();
        for s in &self.nature.smog {
            let reach = s.farthest();
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let smoke = s.smoke(dx as f32, dy as f32);
                    if smoke <= 0.0 {
                        continue;
                    }
                    *exposure.entry((s.x as i32 + dx, s.y as i32 + dy)).or_default() += smoke;
                    let amount = SMOG_SOURING * smoke;
                    self.grid
                        .reduce_fertility(s.x as i32 + dx, s.y as i32 + dy, amount);
                }
            }
        }
        self.runoff(&mut exposure);
        self.foul_the_water(days, &exposure);
        self.foul_water_takes_its_toll(days);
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
    use crate::sim::settlements::buildings::Building;
    use crate::world::tiles::Biome;

    fn factory_world(trees: bool) -> Simulation {
        let mut sim = Simulation::new(71);
        sim.settlements.buildings.clear();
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
        sim.settlements.buildings.push(f);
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
        sim.wildlife.animals = vec![Animal::new(1, 105., 101., AnimalKind::Fish)];
        sim.tick_count = DAY_LENGTH;
        sim.tick_smog();
        assert_eq!(
            (sim.wildlife.animals[0].x, sim.wildlife.animals[0].y),
            (106., 101.)
        );
        sim.settlements.buildings.clear();
        sim.tick_count += DAY_LENGTH;
        sim.tick_smog();
        assert_eq!(sim.wildlife.animals[0].x, 106.);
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

    /// A factory beside a river that runs downhill to the east, in still air.
    fn millstream() -> Simulation {
        let mut sim = factory_world(false);
        (sim.nature.weather.wind_x, sim.nature.weather.wind_y) = (0.0, 0.0);
        for y in 95..=105 {
            for x in 95..=140 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for x in 95..=135 {
            sim.grid.set(x, 103, Tile::Water);
            sim.grid.elevation[WorldGrid::idx(x, 103)] = 0.6 - 0.002 * x as f32;
        }
        sim.tick_count = DAY_LENGTH;
        sim.tick_smog();
        sim
    }

    #[test]
    fn the_wind_carries_the_smoke_to_one_side() {
        let mut sim = factory_world(false);
        (sim.nature.weather.wind_x, sim.nature.weather.wind_y) = (0.8, 0.0);
        sim.tick_count = DAY_LENGTH;
        sim.tick_smog();
        let (down, up) = (sim.smog_at(107.0, 101.0), sim.smog_at(95.0, 101.0));
        assert!(down > up * 2.0, "downwind {down}, upwind {up}");
        assert!(sim.smog_at(113.0, 101.0) > 0.0, "the plume is drawn out");
        assert!(sim.grid.fertility_at(107, 101) < sim.grid.fertility_at(95, 101));
    }

    #[test]
    fn drinking_below_the_works_sickens_and_drinking_above_does_not() {
        let mut sim = millstream();
        let drink = |sim: &mut Simulation, x: i32| {
            sim.organisms[0].sickness.set_infection(0.0);
            sim.organisms[0].traits.resilience = 0.3;
            for _ in 0..3 {
                sim.drink_foul_water(0, x, 103);
            }
            sim.organisms[0].sickness.infection()
        };
        let below = drink(&mut sim, 112);
        assert!(below > 0.15, "{below}");
        assert!(below < 0.6, "one bad drink should not kill: {below}");
        assert_eq!(drink(&mut sim, 135), 0.0);
        assert_eq!(drink(&mut sim, 96).max(below), below);
    }

    #[test]
    fn the_water_clears_after_the_works_close() {
        let mut sim = millstream();
        assert!(sim.nature.waters.foulness(108, 103) > LOOKS_FOUL);
        sim.settlements.buildings.clear();
        sim.tick_count += DAY_LENGTH;
        sim.tick_smog();
        assert!(
            sim.nature.waters.foulness(108, 103) > 0.0,
            "it stays foul for a while"
        );
        for _ in 0..12 {
            sim.tick_count += DAY_LENGTH;
            sim.tick_smog();
        }
        assert!(sim.nature.waters.fouled.is_empty());
    }

    #[test]
    fn fish_die_in_foul_water() {
        use crate::organism::animal::{Animal, AnimalKind};
        let mut sim = millstream();
        let fish = |x: f32| -> Vec<Animal> {
            (0..200)
                .map(|id| Animal::new(id, x, 103.0, AnimalKind::Fish))
                .collect()
        };
        for (x, dies) in [(104.0, true), (135.0, false)] {
            sim.wildlife.animals = fish(x);
            sim.foul_water_takes_its_toll(1);
            assert_eq!(sim.wildlife.animals.iter().any(|a| !a.alive), dies, "at {x}");
        }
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
        use crate::sim::tribes::government::{Government, GovernmentKind, Law};
        let smoke = |protected: bool| {
            let mut sim = factory_world(false);
            sim.settlements.buildings[0].owner_lineage = Some("mill".into());
            let mut government = Government::new("mill".into(), GovernmentKind::Federation, 0);
            if protected {
                government.laws.push(Law {
                    kind: LawKind::EnvironmentalProtection,
                    enacted_tick: 0,
                });
            }
            sim.tribes.lineage_eras.insert("mill".into(), Era::Information);
            sim.tribes.governments.insert("mill".into(), government);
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
