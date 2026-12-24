//! River floods. Rain and melting snow raise the rivers of each basin, and they drain again between. A
//! river that stands above its banks bursts along a stretch: low ground beside it goes under, high ground
//! does not. It drowns unripe fields, washes tracks away, damages what stands at the water's edge and
//! drives people uphill, then drains and leaves silt.

use super::*;
use crate::hashing::FxHashSet;
use crate::sim::nature::world_events::{push_event, FLOOD_RIM_TICKS, MAX_FLOOD_TILES};
use crate::sim::pace::town_lod::chance;
use crate::sim::settlements::building_damage::{strike_buildings, DamageCause};
use crate::sim::simulation::Simulation;
use crate::world::grid::{ROAD_NONE, ROAD_TRACK};
use rand::RngExt;
use std::collections::VecDeque;

/// How often the rivers are looked at.
pub(crate) const RIVER_STEP: u64 = 300;
/// A basin is a square of this many tiles.
pub(crate) const BASIN: usize = 50;
const COLUMNS: usize = WIDTH / BASIN;
pub(crate) const BASINS: usize = COLUMNS * (HEIGHT / BASIN);
/// What a step of steady rain at full strength adds. A storm adds more. The longest storm there is fills a
/// river that stood empty to its banks and no further, so a flood takes rain on rain, or rain on snowmelt.
const RAIN_FILLS: f32 = 0.2;
const STORM: f32 = 1.6;
/// What it adds when snow over the whole basin melts.
const MELT_FILLS: f32 = 2.5;
/// Share of the water still in the rivers a step later: half drains away in two and a half days.
const KEPT: f32 = 0.87;
const KEPT_IN_DROUGHT: f32 = 0.6;
/// Most rivers that burst in one step.
const BURSTS: usize = 3;
/// How far above the river a flood climbs, as a height: at bankfull, and for each level above it.
const RISE: f32 = 0.012;
const RISE_PER_LEVEL: f32 = 0.03;
/// A dyke holds a flood up to this level.
const DYKE_HOLDS: f32 = 1.5;
/// Fewer cells than this under water is a wet bank, not a flood.
const SMALLEST: usize = 6;
/// People this near a flood remember where it reached.
const WITNESS: i32 = 20;
const MAX_HIGH_WATER: usize = 6000;
/// How long people remember how high the water came: four years.
const REMEMBERED: u64 = 4 * crate::sim::cosmos::YEAR_LENGTH_TICKS;

pub(crate) fn basin_of(x: i32, y: i32) -> usize {
    y as usize / BASIN * COLUMNS + x as usize / BASIN
}

/// Water with land on both sides within a river's width: a river or a small lake, not the sea.
pub(crate) fn is_river(grid: &WorldGrid, x: i32, y: i32) -> bool {
    let wet = |x: i32, y: i32| grid.get(x, y) == Tile::Water;
    let narrow = |dx: i32, dy: i32| {
        let to_land = |s: i32| (1..=RIVER_WIDTH).find(|&d| !wet(x + dx * d * s, y + dy * d * s));
        matches!((to_land(1), to_land(-1)), (Some(a), Some(b)) if a + b - 1 <= RIVER_WIDTH)
    };
    wet(x, y) && (narrow(1, 0) || narrow(0, 1))
}

/// The low ground a river at `level` (above 1) covers when it bursts at `from`, each cell with how many
/// steps it lies from the water. `closed` cells keep the water out.
pub(crate) fn flood_plain(
    grid: &WorldGrid,
    from: (i32, i32),
    level: f32,
    closed: impl Fn(i32, i32) -> bool,
) -> Vec<((i32, i32), i32)> {
    let over = (level - 1.0).clamp(0.0, 1.0);
    let stretch = 30 + (60.0 * over) as usize;
    let reach = 2 + (4.0 * over).round() as i32;
    let rise = RISE + RISE_PER_LEVEL * over;
    let mut seen: FxHashSet<(i32, i32)> = FxHashSet::default();
    let mut river = vec![from];
    seen.insert(from);
    let mut at = 0;
    while at < river.len() && river.len() < stretch {
        let (x, y) = river[at];
        at += 1;
        for (dx, dy) in crate::organism::organism::DIRECTIONS {
            let next = (x + dx, y + dy);
            if !seen.contains(&next) && is_river(grid, next.0, next.1) {
                seen.insert(next);
                river.push(next);
            }
        }
    }
    let mut queue: VecDeque<((i32, i32), i32, f32)> = river
        .iter()
        .map(|&(x, y)| ((x, y), 0, grid.elevation[WorldGrid::idx(x, y)] + rise))
        .collect();
    let mut wet = Vec::new();
    while let Some(((x, y), steps, surface)) = queue.pop_front() {
        if steps == reach {
            continue;
        }
        for (dx, dy) in SIDES {
            let (nx, ny) = (x + dx, y + dy);
            if !soft(grid.get(nx, ny))
                || grid.elevation[WorldGrid::idx(nx, ny)] > surface
                || closed(nx, ny)
                || !seen.insert((nx, ny))
            {
                continue;
            }
            wet.push(((nx, ny), steps + 1));
            queue.push_back(((nx, ny), steps + 1, surface));
        }
    }
    wet
}

impl Simulation {
    pub(crate) fn tick_rivers(&mut self) {
        let steps = crate::sim::beat::beats(self.tick_count, RIVER_STEP, 0);
        if steps == 0 {
            return;
        }
        let now = self.tick_count;
        self.nature
            .waters
            .high_water
            .retain(|h| now.saturating_sub(h.tick) <= REMEMBERED);
        self.fill_rivers(steps as f32);
        let mut full: Vec<(usize, f32)> = self
            .nature
            .waters
            .rivers
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, level)| level > 1.0)
            .collect();
        full.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut burst = 0;
        for (basin, level) in full {
            if burst == BURSTS {
                break;
            }
            if self.rng.random::<f32>() < chance((level - 0.65).clamp(0.0, 1.0), steps)
                && self.burst_banks(basin, level)
            {
                // The water that spread over the fields is no longer in the river.
                self.nature.waters.rivers[basin] *= 0.5;
                burst += 1;
            }
        }
        if crate::sim::beat::falls(now, crate::sim::cosmos::DAY_LENGTH) {
            self.raise_dykes();
        }
    }

    pub(crate) fn fill_rivers(&mut self, steps: f32) {
        let mut snow = vec![0u32; BASINS];
        for (i, &tile) in self.grid.tiles.iter().enumerate() {
            if tile == Tile::Snow as i8 {
                snow[basin_of((i % WIDTH) as i32, (i / WIDTH) as i32)] += 1;
            }
        }
        let waters = &mut self.nature.waters;
        if waters.rivers.len() != BASINS || waters.snow.len() != BASINS {
            waters.rivers = vec![0.0; BASINS];
            waters.snow = snow;
            return;
        }
        let strength = match self.nature.weather.kind {
            1 => 1.0,
            2 => STORM,
            _ => 0.0,
        };
        let rain = RAIN_FILLS * strength * self.nature.weather.effective_intensity(self.tick_count) * steps;
        let kept = if self.nature.drought.active {
            KEPT_IN_DROUGHT
        } else {
            KEPT
        };
        let drained = crate::math::DetMath::det_powf(kept, steps);
        for ((level, before), &left) in waters.rivers.iter_mut().zip(&mut waters.snow).zip(&snow) {
            let melted = before.saturating_sub(left) as f32 / (BASIN * BASIN) as f32;
            *level = (*level * drained + rain + melted * MELT_FILLS).min(3.0);
            *before = left;
        }
    }

    /// The river of a basin bursts its banks somewhere low. False when no bank there is low enough.
    pub(crate) fn burst_banks(&mut self, basin: usize, level: f32) -> bool {
        let (left, top) = ((basin % COLUMNS * BASIN) as i32, (basin / COLUMNS * BASIN) as i32);
        let mut lowest: Option<((i32, i32), f32)> = None;
        for _ in 0..80 {
            let x = left + self.rng.random_range(0..BASIN as i32);
            let y = top + self.rng.random_range(0..BASIN as i32);
            if is_river(&self.grid, x, y) {
                let height = self.grid.elevation[WorldGrid::idx(x, y)];
                if lowest.is_none_or(|(_, h)| height < h) {
                    lowest = Some(((x, y), height));
                }
            }
        }
        lowest.is_some_and(|(from, _)| self.flood_from(from, level))
    }

    pub(crate) fn flood_from(&mut self, from: (i32, i32), level: f32) -> bool {
        let mut walls: FxHashSet<(i32, i32)> = FxHashSet::default();
        for b in self.settlements.buildings.iter() {
            let (w, h) = b.footprint();
            for y in b.y..b.y + i32::from(h) {
                walls.extend((b.x..b.x + i32::from(w)).map(|x| (x, y)));
            }
        }
        let holds = level < DYKE_HOLDS;
        let plain = flood_plain(&self.grid, from, level, |x, y| {
            walls.contains(&(x, y)) || (holds && self.nature.waters.dyke_at(x, y))
        });
        if plain.len() < SMALLEST || self.nature.flood_tiles.len() + plain.len() > MAX_FLOOD_TILES {
            return false;
        }
        let now = self.tick_count;
        let deepest = plain.iter().map(|&(_, steps)| steps).max().unwrap_or(1) as u64;
        let wet: FxHashSet<(i32, i32)> = plain.iter().map(|&(at, _)| at).collect();
        self.nature.waters.stats.bursts += 1;
        self.nature.waters.stats.flooded += wet.len() as u32;
        let before = self.nature.waters.dykes.len();
        self.nature
            .waters
            .dykes
            .retain(|d| !wet.contains(&(d.at[0], d.at[1])));
        self.nature.waters.stats.dykes_broken += (before - self.nature.waters.dykes.len()) as u32;
        for &((x, y), steps) in &plain {
            self.grid.set(x, y, Tile::Flooded);
            *self.grid.fire_intensity_mut(x, y) = 0.0;
            // The current runs hard beside the channel and takes a dirt track with it.
            if steps == 1 && self.grid.road_at(x, y) == ROAD_TRACK {
                self.grid.road[WorldGrid::idx(x, y)] = ROAD_NONE;
            }
            // It drains from the edge back toward the river.
            let stay = FLOOD_RIM_TICKS / 2 + FLOOD_RIM_TICKS * (deepest - steps as u64) / deepest;
            self.nature.flood_tiles.push((x, y, now + stay));
        }
        self.flood_strikes(&wet, level);
        let witnessed = self
            .organisms
            .iter()
            .any(|o| o.alive && (o.x as i32 - from.0).abs().max((o.y as i32 - from.1).abs()) <= WITNESS);
        if witnessed {
            self.mark_high_water(&wet);
        }
        true
    }

    fn flood_strikes(&mut self, wet: &FxHashSet<(i32, i32)>, level: f32) {
        let now = self.tick_count;
        let fields = crate::sim::farming::village_failure::drown(self, wet);
        self.nature.waters.stats.fields_ruined += fields as u32;
        let force = 0.05 + 0.08 * (level - 1.0).clamp(0.0, 1.0);
        let struck: Vec<(i32, i32)> = self
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                let (w, h) = b.footprint();
                (b.y - 1..=b.y + i32::from(h))
                    .any(|y| (b.x - 1..=b.x + i32::from(w)).any(|x| wet.contains(&(x, y))))
            })
            .map(|b| (b.x, b.y))
            .collect();
        for (x, y) in struck {
            self.nature.waters.stats.buildings_hit +=
                strike_buildings(self, x, y, 0.5, force, force, DamageCause::Flood) as u32;
        }
        let caught: Vec<usize> = (0..self.organisms.len())
            .filter(|&i| {
                let o = &self.organisms[i];
                o.alive && wet.contains(&(o.x as i32, o.y as i32))
            })
            .collect();
        self.nature.waters.stats.people_caught += caught.len() as u32;
        let mut named = None;
        for i in caught {
            let (x, y) = (self.organisms[i].x as i32, self.organisms[i].y as i32);
            let high = self.high_ground(x, y, |_| true);
            let o = &mut self.organisms[i];
            named = named.or(Some(o.lineage_id));
            o.energy = (o.energy - 0.05).max(0.05);
            o.health = (o.health - 0.05).max(0.05);
            o.mark_harm(crate::organism::organism::Harm::Disaster, now);
            o.fear_level = (o.fear_level + 0.3).min(1.0);
            o.intent = None;
            o.journey = None;
            if high.is_some() {
                o.wander_target = high;
            }
            o.flood_escape = high;
            o.think("the river burst its banks", now);
            o.log_event("fled when the river burst its banks".into());
        }
        if let Some(tribe) = named {
            let name = self
                .tribes
                .lineage_names
                .get(tribe.as_str())
                .cloned()
                .unwrap_or_else(|| "a tribe".to_string());
            push_event(
                &mut self.events,
                now,
                "danger",
                &name,
                "fled uphill as the river burst its banks",
            );
        }
    }

    /// Someone caught by a flood keeps going until they stand on dry ground, and picks another way out when
    /// the one they were making for floods too or cannot be reached.
    pub(crate) fn keep_fleeing_the_flood(&mut self, idx: usize) {
        let o = &self.organisms[idx];
        let Some(to) = o.flood_escape else {
            return;
        };
        let (x, y) = (o.x as i32, o.y as i32);
        let open = |t: (i32, i32)| !o.route.borrow().recently_blocked(t);
        let still_wet = matches!(self.grid.get(x, y), Tile::Flooded | Tile::Water);
        let next = if !still_wet {
            None
        } else if self.grid.get(to.0, to.1).road_ground() && open(to) {
            Some(to)
        } else {
            self.high_ground(x, y, open).or(Some(to))
        };
        self.organisms[idx].flood_escape = next;
    }

    /// The next step out of the flood, for someone it caught who still stands in it.
    pub(crate) fn flood_step(&self, idx: usize) -> Option<usize> {
        let o = &self.organisms[idx];
        let to = o.flood_escape?;
        (self.grid.get(o.x as i32, o.y as i32) == Tile::Flooded)
            .then(|| o.toward(to, &self.grid))
            .filter(|&action| action < crate::organism::organism::DIRECTIONS.len())
    }

    /// The nearest dry ground to run to from a flood that is `open`, the higher of two as near.
    fn high_ground(&self, x: i32, y: i32, open: impl Fn((i32, i32)) -> bool) -> Option<(i32, i32)> {
        let mut best: Option<((i32, i32), i32, f32)> = None;
        for dy in -10i32..=10 {
            for dx in -10i32..=10 {
                let (nx, ny) = (x + dx, y + dy);
                if !self.grid.get(nx, ny).road_ground() || !open((nx, ny)) {
                    continue;
                }
                let far = dx.abs().max(dy.abs());
                let height = self.grid.elevation[WorldGrid::idx(nx, ny)];
                if best.is_none_or(|(_, d, h)| far < d || (far == d && height > h)) {
                    best = Some(((nx, ny), far, height));
                }
            }
        }
        best.map(|(at, ..)| at)
    }

    pub(crate) fn mark_high_water(&mut self, cells: &FxHashSet<(i32, i32)>) {
        let tick = self.tick_count;
        let marks = &mut self.nature.waters.high_water;
        marks.retain(|h| !cells.contains(&(h.at[0], h.at[1])));
        marks.extend(cells.iter().map(|&(x, y)| HighWater { at: [x, y], tick }));
        if marks.len() > MAX_HIGH_WATER {
            marks.sort_unstable_by_key(|h| (std::cmp::Reverse(h.tick), h.at));
            marks.truncate(MAX_HIGH_WATER);
        }
        marks.sort_unstable_by_key(|h| h.at);
    }
}
