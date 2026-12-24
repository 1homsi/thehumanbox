use super::*;
use crate::math::DetMath;
use crate::sim::calendar::YEAR_TICKS;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::simulation::Simulation;
use crate::world::grid::ROAD_NONE;

pub const DRIFT_EVERY: u64 = SEASON_LENGTH;
pub const DRIFT_STARTS: u64 = YEAR_TICKS;
pub const DRIFT_BUDGET_DIVISOR: usize = 1000;
pub const WET_YEARS: [f64; 3] = [23.0, 37.0, 59.0];
pub const WARM_YEARS: [f64; 3] = [29.0, 43.0, 53.0];
const TIDE_WEIGHTS: [f64; 3] = [0.5, 0.3, 0.2];
const REGION_SHARE: f64 = 0.25;
const REGION_YEARS: [f64; 2] = [31.0, 41.0];
const REGION_CELLS: [f64; 2] = [300.0, 360.0];
const DEADBAND: f32 = 0.1;
const DRIFT_RATE: f32 = 0.25;
const SPELL: f32 = 0.3;
const COLD_REACH: f32 = 12.0;
const HOT_REACH: f32 = 16.0;
const THAW_FLOOR: f32 = crate::physics::engine::SNOW_LINE;
const TUNDRA_SNOW: f32 = 0.4;
const TURN: f64 = std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    pub wet: f32,
    pub warm: f32,
}

fn mix(value: u64) -> u64 {
    let mut z = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn unit(seed: u64, salt: u64) -> f64 {
    (mix(seed ^ mix(salt)) >> 11) as f64 / (1u64 << 53) as f64
}

fn cell_roll(seed: u64, pass: u64, cell: usize) -> u64 {
    mix(mix(seed ^ mix(pass)) ^ cell as u64)
}

fn share(roll: u64) -> f32 {
    (roll >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Clone, Copy, Debug)]
struct Wave {
    kx: f64,
    ky: f64,
    phase: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct ClimateField {
    wet_tide: f64,
    warm_tide: f64,
    wet_wave: Wave,
    warm_wave: Wave,
}

impl ClimateField {
    pub fn new(seed: u64, tick: u64) -> Self {
        let years = tick as f64 / YEAR_TICKS as f64;
        let tide = |periods: &[f64; 3], salt: u64| {
            periods
                .iter()
                .zip(TIDE_WEIGHTS)
                .enumerate()
                .map(|(k, (period, weight))| {
                    weight * (TURN * (years / period + unit(seed, salt + k as u64))).det_sin()
                })
                .sum::<f64>()
        };
        let wave = |axis: usize, salt: u64| {
            let heading = TURN * unit(seed, salt);
            Wave {
                kx: heading.det_cos() / REGION_CELLS[axis],
                ky: heading.det_sin() / REGION_CELLS[axis],
                phase: years / REGION_YEARS[axis] + unit(seed, salt + 1),
            }
        };
        ClimateField {
            wet_tide: tide(&WET_YEARS, 0x11),
            warm_tide: tide(&WARM_YEARS, 0x21),
            wet_wave: wave(0, 0x31),
            warm_wave: wave(1, 0x41),
        }
    }

    pub fn tide(&self) -> Climate {
        Climate {
            wet: self.wet_tide as f32,
            warm: self.warm_tide as f32,
        }
    }

    pub fn at(&self, x: i32, y: i32) -> Climate {
        let blend = |tide: f64, wave: &Wave| {
            let region = (TURN * (f64::from(x) * wave.kx + f64::from(y) * wave.ky + wave.phase)).det_sin();
            ((1.0 - REGION_SHARE) * tide + REGION_SHARE * region) as f32
        };
        Climate {
            wet: blend(self.wet_tide, &self.wet_wave),
            warm: blend(self.warm_tide, &self.warm_wave),
        }
    }
}

#[cfg(test)]
pub(crate) fn climate_at(seed: u64, tick: u64, x: i32, y: i32) -> Climate {
    ClimateField::new(seed, tick).at(x, y)
}

pub fn drift_pull(from: Biome, to: Biome, climate: Climate) -> f32 {
    use Biome::*;
    match (from, to) {
        (Savanna, Desert | Badlands)
        | (Grassland, Savanna | Desert)
        | (Forest | Wetland, Grassland)
        | (Jungle, Forest | Grassland) => -climate.wet,
        (Desert | Badlands, Savanna)
        | (Desert | Savanna, Grassland)
        | (Grassland, Forest | Wetland | Jungle)
        | (Forest, Jungle) => climate.wet,
        (Taiga, Tundra) | (Forest | Grassland, Taiga) | (Grassland, Tundra) => -climate.warm,
        (Tundra, Taiga | Grassland) | (Taiga, Forest | Grassland) => climate.warm,
        _ => 0.0,
    }
}

fn cold(biome: Biome) -> bool {
    matches!(biome, Biome::Tundra | Biome::Taiga)
}

fn hot(biome: Biome) -> bool {
    matches!(
        biome,
        Biome::Desert | Biome::Badlands | Biome::Savanna | Biome::Jungle
    )
}

pub fn biomes_clash(a: Biome, b: Biome) -> bool {
    (cold(a) && hot(b)) || (hot(a) && cold(b))
}

fn suits(from: Biome, to: Biome, usual_temp: f32) -> bool {
    if cold(to) && usual_temp > COLD_REACH {
        return false;
    }
    if matches!(to, Biome::Jungle | Biome::Savanna) && usual_temp < HOT_REACH {
        return false;
    }
    !(cold(from) && !cold(to) && usual_temp < THAW_FLOOR)
}

fn drifting_ground(tile: Tile, biome: Biome) -> bool {
    match tile {
        Tile::Grass | Tile::Food | Tile::Sand => true,
        Tile::Snow => cold(biome),
        _ => false,
    }
}

fn open_ground(tile: Tile) -> bool {
    matches!(tile, Tile::Grass | Tile::Food | Tile::Sand | Tile::Snow)
}

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn drift_budget() -> usize {
    (WIDTH * HEIGHT / DRIFT_BUDGET_DIVISOR).max(1)
}

pub fn drift_pass(
    grid: &mut WorldGrid,
    held: &[bool],
    seed: u64,
    pass: u64,
    climate: &dyn Fn(i32, i32) -> Climate,
    budget: usize,
) -> Vec<u32> {
    let mut picked: Vec<(u64, u32, Biome)> = Vec::new();
    for y in 1..HEIGHT as i32 - 1 {
        for x in 1..WIDTH as i32 - 1 {
            let i = WorldGrid::idx(x, y);
            let own = Biome::from_u8(grid.biome[i]);
            if own == Biome::Volcanic || !drifting_ground(Tile::from_i8(grid.tiles[i]), own) {
                continue;
            }
            let mut beside = [own; 4];
            let mut foreign = false;
            for (slot, (dx, dy)) in beside.iter_mut().zip(SIDES) {
                let j = WorldGrid::idx(x + dx, y + dy);
                if open_ground(Tile::from_i8(grid.tiles[j])) {
                    *slot = Biome::from_u8(grid.biome[j]);
                    foreign |= *slot != own;
                }
            }
            if !foreign
                || grid.road[i] != ROAD_NONE
                || held.get(i).copied().unwrap_or(false)
                || (own == Biome::Wetland && grid.water_beside(x, y).is_some())
            {
                continue;
            }
            let here = climate(x, y);
            let mut best: Option<(f32, Biome)> = None;
            for to in beside {
                if to == own || best.is_some_and(|(_, seen)| seen == to) {
                    continue;
                }
                let pull = drift_pull(own, to, here);
                if pull <= DEADBAND
                    || !suits(own, to, grid.temperature[i])
                    || beside.iter().any(|&side| biomes_clash(to, side))
                {
                    continue;
                }
                let front = beside.iter().filter(|&&side| side == to).count();
                let chance =
                    DRIFT_RATE * (pull - DEADBAND) / (1.0 - DEADBAND) * if front >= 2 { 1.0 } else { 0.5 };
                if best.is_none_or(|(most, _)| chance > most) {
                    best = Some((chance, to));
                }
            }
            let Some((chance, to)) = best else {
                continue;
            };
            let roll = cell_roll(seed, pass, i);
            if share(roll) < chance {
                picked.push((roll, i as u32, to));
            }
        }
    }
    if picked.len() > budget {
        picked.sort_unstable_by_key(|&(roll, cell, _)| (roll, cell));
        picked.truncate(budget);
        picked.sort_unstable_by_key(|&(_, cell, _)| cell);
    }
    picked.retain(|&(roll, cell, to)| {
        let i = cell as usize;
        let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
        let clashes = SIDES.iter().any(|&(dx, dy)| {
            let j = WorldGrid::idx(x + dx, y + dy);
            open_ground(Tile::from_i8(grid.tiles[j])) && biomes_clash(to, Biome::from_u8(grid.biome[j]))
        });
        if !clashes {
            settle(grid, i, to, share(mix(roll)));
        }
        !clashes
    });
    picked.into_iter().map(|(_, cell, _)| cell).collect()
}

fn settle(grid: &mut WorldGrid, i: usize, to: Biome, roll: f32) {
    let from = Biome::from_u8(grid.biome[i]);
    let dry = |biome: Biome| matches!(biome, Biome::Desert | Biome::Badlands);
    let (x, y) = ((i % WIDTH) as i32, (i / WIDTH) as i32);
    grid.biome[i] = to as u8;
    grid.fertility[i] = (grid.fertility[i] + to.base_fertility() - from.base_fertility()).clamp(0.0, 1.0);
    let tile = Tile::from_i8(grid.tiles[i]);
    let ground = if dry(to) {
        Tile::Sand
    } else if dry(from) && tile == Tile::Sand && grid.water_beside(x, y).is_none() {
        Tile::Grass
    } else if to == Biome::Tundra && tile == Tile::Grass && roll < TUNDRA_SNOW {
        Tile::Snow
    } else {
        tile
    };
    if ground != tile {
        grid.set(x, y, ground);
    }
}

fn spell_news(before: Climate, now: Climate) -> Vec<&'static str> {
    let mut news = Vec::new();
    let rose = |was: f32, is: f32| was <= SPELL && is > SPELL;
    if rose(-before.wet, -now.wet) {
        news.push("dry years set in: the deserts and badlands creep outward");
    }
    if rose(before.wet, now.wet) {
        news.push("wet years set in: grass and forest push into the dry lands");
    }
    if rose(-before.warm, -now.warm) {
        news.push("cold years set in: the tundra and taiga spread");
    }
    if rose(before.warm, now.warm) {
        news.push("warm years set in: the tundra and taiga draw back");
    }
    news
}

impl Simulation {
    pub(crate) fn drift_held_cells(&self) -> Vec<bool> {
        let mut held = vec![false; WIDTH * HEIGHT];
        let mut hold = |x: i32, y: i32| {
            if WorldGrid::in_bounds(x, y) {
                held[WorldGrid::idx(x, y)] = true;
            }
        };
        for b in self.settlements.buildings.iter() {
            let (w, h) = b.footprint();
            for y in b.y..b.y + i32::from(h) {
                for x in b.x..b.x + i32::from(w) {
                    hold(x, y);
                }
            }
        }
        for farm in &self.farming.farms {
            hold(farm.x, farm.y);
        }
        for cleared in &self.farming.land.cleared {
            hold(cleared.at[0], cleared.at[1]);
        }
        for &(x, y, _) in &self.nature.flood_tiles {
            hold(x, y);
        }
        for zone in &self.nature.fallout {
            let reach = zone.radius.ceil() as i32;
            let (cx, cy) = (zone.x.floor() as i32, zone.y.floor() as i32);
            for y in cy - reach..=cy + reach {
                for x in cx - reach..=cx + reach {
                    if zone.covers(x as f32 + 0.5, y as f32 + 0.5) {
                        hold(x, y);
                    }
                }
            }
        }
        for &cell in self.farming.plantings.keys() {
            if let Some(slot) = held.get_mut(cell as usize) {
                *slot = true;
            }
        }
        held
    }

    pub(crate) fn tick_land_drift(&mut self) {
        let now = self.tick_count;
        let beats = crate::sim::beat::beats(now, DRIFT_EVERY, 0);
        if beats == 0 || now < DRIFT_STARTS {
            return;
        }
        let last = now / DRIFT_EVERY;
        for pass in (last + 1).saturating_sub(beats)..=last {
            let at = pass * DRIFT_EVERY;
            if at < DRIFT_STARTS {
                continue;
            }
            let field = ClimateField::new(self.world_seed, at);
            let held = self.drift_held_cells();
            drift_pass(
                &mut self.grid,
                &held,
                self.world_seed,
                pass,
                &|x, y| field.at(x, y),
                drift_budget(),
            );
            let before = ClimateField::new(self.world_seed, at - DRIFT_EVERY).tide();
            for line in spell_news(before, field.tide()) {
                push_event(&mut self.events, now, "weather", "the climate", line);
            }
        }
    }
}
