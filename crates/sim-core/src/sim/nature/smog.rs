//! Industry leaves its mark. Factories, refineries and coal plants foul the
//! air around them: the soil sours, and people who live in the smoke wear
//! down. Woodland drinks the smoke in, so a tribe or a god who plants trees
//! around its mills breathes easier, and the later ages learn to build clean.
//! The wind carries the smoke, so the downwind side of a mill is the bad one,
//! and rain washes it into the water, where it stays a while after the mill
//! has gone and sickens what drinks or swims there.

use super::ports::*;
use super::waters::Fouled;
use crate::hashing::FxHashMap;
use crate::math::DetMath;
use crate::sim::cosmos::DAY_LENGTH;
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
/// Tiles from which people fetch clean water at their tribe's water tower or reservoir.
const WATERWORKS_REACH: i32 = 30;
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

pub(crate) trait Pollution: World {
    /// How thick the smog is at (x, y): 0 clear, 1 and up choking.
    fn smog_at(&self, x: f32, y: f32) -> f32 {
        self.state().smog.iter().map(|s| s.smoke(x - s.x, y - s.y)).sum()
    }

    fn smog_sources(&self) -> Vec<SmogSource> {
        let mut out = Vec::new();
        for b in self.buildings().iter().filter(|b| b.operational()) {
            let owner_era = b.owner().as_deref().map_or(Era::Industrial, |l| self.age(l));
            let mut raw = emission(b.kind(), owner_era);
            if raw <= 0.0 {
                continue;
            }
            if b.owner().is_some_and(|l| self.protected(&l)) {
                raw *= PROTECTED_EMISSION;
            }
            let (fw, fh) = b.size();
            let (x, y) = (b.x() as f32 + fw as f32 / 2.0, b.y() as f32 + fh as f32 / 2.0);
            let mut trees = 0u32;
            for dy in -4..=4 {
                for dx in -4..=4 {
                    if self.land().biome_at(x as i32 + dx, y as i32 + dy).wooded() {
                        trees += 1;
                    }
                }
            }
            let absorbed = (trees as f32 * 0.025).min(MAX_ABSORB);
            out.push(SmogSource {
                x,
                y,
                strength: raw * (1.0 - absorbed),
                wind: [self.state().weather.wind_x, self.state().weather.wind_y],
            });
        }
        out
    }

    /// Rain washes industrial fallout into surface water, and the stream carries it: far downhill, a little
    /// way across still water, hardly at all upstream.
    fn runoff(&self, exposure: &mut FxHashMap<(i32, i32), f32>) {
        let mut edge: Vec<_> = exposure
            .iter()
            .filter(|&(&(x, y), &v)| v > BREATHLESS && self.land().get(x, y) == Tile::Water)
            .map(|(&p, &v)| (p, v))
            .collect();
        edge.sort_unstable_by_key(|&(p, _)| p);
        for _ in 0..24 {
            let mut next = Vec::new();
            for ((x, y), value) in edge {
                let height = self.land().elevation()[Map::idx(x, y)];
                for point in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if self.land().get(point.0, point.1) != Tile::Water {
                        continue;
                    }
                    let fall = height - self.land().elevation()[Map::idx(point.0, point.1)];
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
            .state()
            .waters
            .fouled
            .iter()
            .map(|f| (f.at, f.level * STAYS_FOUL.det_powf(days as f32)))
            .collect();
        for (&(x, y), &smoke) in exposure {
            if smoke > BREATHLESS && self.land().get(x, y) == Tile::Water {
                let level = levels.entry([x, y]).or_default();
                *level = level.max(smoke.min(1.0));
            }
        }
        let fouled = levels
            .into_iter()
            .filter(|&([x, y], level)| {
                level > CLEAN && matches!(self.land().get(x, y), Tile::Water | Tile::Ice)
            })
            .map(|(at, level)| Fouled { at, level })
            .take(MAX_FOULED)
            .collect();
        self.set_fouled(fouled);
    }

    /// The water industry has fouled is now this. The grid keeps which of it looks foul, for the thirsty.
    fn set_fouled(&mut self, fouled: Vec<Fouled>) {
        self.state_mut().waters.fouled = fouled;
        self.refresh_water(|level| level > LOOKS_FOUL);
    }

    /// Foul water kills some of the fish in it and of the livestock watered at it.
    fn foul_water_takes_its_toll(&mut self, days: u64) {
        if self.state().waters.fouled.is_empty() {
            return;
        }
        for i in 0..self.beasts().len() {
            let a = &self.beasts()[i];
            if !a.alive() || a.away() {
                continue;
            }
            let (x, y) = (a.x() as i32, a.y() as i32);
            if a.aquatic() {
                let foul = self.state().waters.foulness(x, y);
                if foul > LOOKS_FOUL && self.rng().random::<f32>() < Map::chance(foul * FISH_TOLL, days) {
                    self.beasts_mut()[i].kill();
                    self.state_mut().waters.stats.fish_killed += 1;
                }
            } else if a.is_kept() {
                let nearest = (-STOCK_DRINKS..=STOCK_DRINKS)
                    .flat_map(|dx| (-STOCK_DRINKS..=STOCK_DRINKS).map(move |dy| (dx, dy)))
                    .filter(|&(dx, dy)| self.land().get(x + dx, y + dy) == Tile::Water)
                    .min_by_key(|&(dx, dy)| (dx * dx + dy * dy, dx, dy));
                if let Some((dx, dy)) = nearest {
                    let foul = self.state().waters.foulness(x + dx, y + dy);
                    if foul > LOOKS_FOUL && self.rng().random::<f32>() < Map::chance(foul * STOCK_TOLL, days)
                    {
                        self.beasts_mut()[i].kill();
                        self.state_mut().waters.stats.stock_killed += 1;
                    }
                }
            }
        }
    }

    /// Whether a water tower or reservoir of their own people's stands near enough to draw clean water from.
    fn has_waterworks(&self, idx: usize) -> bool {
        let o = &self.people()[idx];
        let (tribe, x, y) = (o.lineage_id(), o.x() as i32, o.y() as i32);
        self.buildings().iter().any(|b| {
            b.kind() == BuildingKind::Waterworks
                && b.operational()
                && b.owner() == Some(tribe)
                && (b.x() - x).abs().max((b.y() - y).abs()) <= WATERWORKS_REACH
        })
    }

    /// Someone drinks at (x, y). Foul water makes them ill; a second mouthful of it makes them no worse
    /// than the first. True when the water was foul.
    fn drink_foul_water(&mut self, idx: usize, x: i32, y: i32) -> bool {
        let foul = self.state().waters.foulness(x, y);
        if foul <= LOOKS_FOUL || self.has_waterworks(idx) {
            return false;
        }
        let now = self.now();
        let o = &self.people()[idx];
        let dose = foul * FOUL_DOSE * (1.0 - 0.6 * o.resilience().clamp(0.0, 1.0));
        if o.infection() < 0.15 && dose >= 0.15 {
            self.case();
        }
        let o = &mut self.people_mut()[idx];
        o.worsen_to(dose);
        // Nobody is sent to bad water, and they would rather not come back.
        for place in [(x, y), (o.x() as i32, o.y() as i32)] {
            if let Some(v) = o.water_memory(place) {
                *v *= 0.3;
            }
        }
        o.think("the water tastes foul", now);
        self.state_mut().waters.stats.foul_drinks += 1;
        true
    }

    fn avoid_pollution(&mut self, exposure: &FxHashMap<(i32, i32), f32>) {
        for i in 0..self.beasts().len() {
            let animal = &self.beasts()[i];
            if !animal.alive() || animal.is_tame() || animal.sleeping() || animal.away() || animal.monster() {
                continue;
            }
            let (x, y) = (animal.x() as i32, animal.y() as i32);
            let mut best = exposure.get(&(x, y)).copied().unwrap_or_default();
            if best <= BREATHLESS {
                continue;
            }
            let mut step = (0, 0);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = (x + dx, y + dy);
                let level = exposure.get(&p).copied().unwrap_or_default();
                if level < best && animal.fits_ground(self.land().get(p.0, p.1)) {
                    best = level;
                    step = (dx, dy);
                }
            }
            self.beasts_mut()[i].step(step.0 as f32, step.1 as f32);
        }
    }

    /// Once a day: recompute the smoke, sour the soil under it, and wear on
    /// the people breathing it.
    fn tick_smog(&mut self) {
        let days = crate::sim::beat::beats(self.now(), DAY_LENGTH, 0);
        if days == 0 {
            return;
        }
        self.state_mut().smog = self.smog_sources();
        if self.state().smog.is_empty() && self.state().waters.fouled.is_empty() {
            return;
        }
        let mut exposure = FxHashMap::default();
        let (state, ground) = self.smoky_ground();
        for s in &state.smog {
            let reach = s.farthest();
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let smoke = s.smoke(dx as f32, dy as f32);
                    if smoke <= 0.0 {
                        continue;
                    }
                    *exposure.entry((s.x as i32 + dx, s.y as i32 + dy)).or_default() += smoke;
                    let amount = SMOG_SOURING * smoke;
                    ground.reduce_fertility(s.x as i32 + dx, s.y as i32 + dy, amount);
                }
            }
        }
        self.runoff(&mut exposure);
        self.foul_the_water(days, &exposure);
        self.foul_water_takes_its_toll(days);
        self.avoid_pollution(&exposure);
        let now = self.now();
        let thick: Vec<(usize, f32)> = self
            .people()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive())
            .map(|(i, o)| (i, self.smog_at(o.x(), o.y())))
            .filter(|&(_, s)| s > BREATHLESS)
            .collect();
        for (i, smog) in thick {
            let o = &mut self.people_mut()[i];
            o.set_health((o.health() - SMOG_HARM * smog.min(2.0)).max(0.0));
            o.sick(now);
            o.think("the air is thick with smoke", now);
        }
    }
}

#[cfg(test)]
#[path = "smog_tests.rs"]
mod tests;
