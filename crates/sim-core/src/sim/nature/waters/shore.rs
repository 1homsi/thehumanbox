//! The shoreline. Every path that turns land to water has one that gives as much back: a dried bed fills
//! again, a river that eats one bank silts the other, and the sea takes as much coast as it lays down.
//! None of them touches a building, a field or a road.

use super::*;
use crate::hashing::FxHashSet;
use crate::sim::nature::world_events::{push_event, FLOOD_SILT};
use crate::sim::simulation::Simulation;
use crate::world::grid::ROAD_NONE;
use crate::world::tiles::Biome;
use rand::{Rng, RngExt};

/// Most dried beds remembered. Past this the water stays where it is.
const MAX_DRY_BEDS: usize = 4096;
/// Widest water that still counts as a river, in tiles.
pub(crate) const RIVER_WIDTH: i32 = 8;
const COAST_EVERY: u64 = 6000;
const MEANDER_EVERY: u64 = 1800;
/// A river that threatens a town is news once a year.
const WARN_EVERY: u64 = crate::sim::cosmos::YEAR_LENGTH_TICKS;

impl Waters {
    /// Lets the water at (x, y) dry up, remembering the bed so that rain fills it again.
    pub(crate) fn dry_up(&mut self, grid: &mut WorldGrid, x: i32, y: i32, to: Tile) -> bool {
        if self.dry_beds.len() >= MAX_DRY_BEDS || grid.get(x, y) != Tile::Water {
            return false;
        }
        self.dry_beds.push(DryBed {
            at: [x, y],
            depth: grid.depth_at(x, y),
        });
        grid.set(x, y, to);
        grid.depth[WorldGrid::idx(x, y)] = 0.0;
        true
    }

    /// Remembers ground a drought left dry when it ended.
    pub(crate) fn stays_dry(&mut self, grid: &WorldGrid, x: i32, y: i32) {
        if self.dry_beds.len() < MAX_DRY_BEDS && WorldGrid::in_bounds(x, y) {
            self.dry_beds.push(DryBed {
                at: [x, y],
                depth: grid.depth_at(x, y),
            });
        }
    }

    /// Rain fills dried beds again, each with `chance`. One that has been built on, sown or paved waits
    /// until it is free.
    pub(crate) fn refill(&mut self, grid: &mut WorldGrid, held: &[bool], chance: f32, rng: &mut impl Rng) {
        self.dry_beds.retain(|bed| {
            let [x, y] = bed.at;
            let tile = grid.get(x, y);
            if held[WorldGrid::idx(x, y)] || tile == Tile::Flooded {
                return true;
            }
            if !soft(tile) {
                return false;
            }
            if rng.random::<f32>() >= chance {
                return true;
            }
            grid.set(x, y, Tile::Water);
            grid.depth[WorldGrid::idx(x, y)] = bed.depth;
            false
        });
    }
}

/// Whether filling (x, y) with land would part the water around it. The water touching it along its sides
/// must still be joined through the eight cells around it, whatever the banks are made of.
fn parts_water(wet: impl Fn(i32, i32) -> bool, x: i32, y: i32) -> bool {
    // Clockwise from north, so that neighbours in the list touch along a side.
    const RING: [(i32, i32); 8] = [
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
    ];
    let ring = RING.map(|(dx, dy)| wet(x + dx, y + dy));
    let Some(gap) = ring.iter().position(|&w| !w) else {
        return false;
    };
    let (mut stretches, mut counted) = (0, false);
    for i in (1..=8).map(|k| (gap + k) % 8) {
        if !ring[i] {
            counted = false;
        } else if i % 2 == 0 && !counted {
            counted = true;
            stretches += 1;
        }
    }
    stretches > 1
}

fn holds_water(grid: &WorldGrid, x: i32, y: i32) -> bool {
    matches!(grid.get(x, y), Tile::Water | Tile::Ice)
}

/// A river moves sideways by one cell: it cuts into one bank and leaves silt on the other, so it keeps its
/// width. Returns a bank it would have cut if something had not been standing there.
pub(crate) fn meander(grid: &mut WorldGrid, held: &[bool], rng: &mut impl Rng) -> Option<(i32, i32)> {
    let mut threatened = None;
    for _ in 0..60 {
        let x = rng.random_range(RIVER_WIDTH..WIDTH as i32 - RIVER_WIDTH);
        let y = rng.random_range(RIVER_WIDTH..HEIGHT as i32 - RIVER_WIDTH);
        let wet = |x: i32, y: i32| grid.get(x, y) == Tile::Water;
        if !wet(x, y) {
            continue;
        }
        let (fx, fy) = if wet(x - 1, y) && wet(x + 1, y) {
            (1, 0)
        } else if wet(x, y - 1) && wet(x, y + 1) {
            (0, 1)
        } else {
            continue;
        };
        let dir = if rng.random::<bool>() { 1 } else { -1 };
        // `k` steps across the river, counted toward the bank being cut.
        let across = |k: i32| (x + fy * k * dir, y + fx * k * dir);
        let bank = |sign: i32| {
            (1..=RIVER_WIDTH).find(|&d| {
                let (bx, by) = across(d * sign);
                !wet(bx, by)
            })
        };
        let (Some(out), Some(back)) = (bank(1), bank(-1)) else {
            continue;
        };
        if out + back - 1 > RIVER_WIDTH {
            continue;
        }
        let (cut, silt) = (across(out), across(1 - back));
        if !soft(grid.get(cut.0, cut.1)) || held[WorldGrid::idx(silt.0, silt.1)] {
            continue;
        }
        if held[WorldGrid::idx(cut.0, cut.1)] {
            threatened.get_or_insert(cut);
            continue;
        }
        // The moved reach must still meet the water above and below it.
        let joined = |side: i32| {
            (2 - back..=out).any(|k| {
                let (cx, cy) = across(k);
                wet(cx + fx * side, cy + fy * side)
            })
        };
        let after = |x: i32, y: i32| (x, y) == cut || holds_water(grid, x, y);
        if !joined(1) || !joined(-1) || parts_water(after, silt.0, silt.1) {
            continue;
        }
        let (c, s) = (WorldGrid::idx(cut.0, cut.1), WorldGrid::idx(silt.0, silt.1));
        grid.set(cut.0, cut.1, Tile::Water);
        grid.depth[c] = grid.depth[s];
        grid.depth[s] = 0.0;
        grid.set(silt.0, silt.1, Tile::Grass);
        grid.enrich_soil(silt.0, silt.1, FLOOD_SILT);
        break;
    }
    threatened
}

/// The sea wears the coast back in some places and builds it up in as many others: headlands go and bays
/// fill. Returns how many cells moved each way.
pub(crate) fn drift_coast(grid: &mut WorldGrid, held: &[bool], rng: &mut impl Rng) -> usize {
    let sides = |grid: &WorldGrid, x: i32, y: i32, water: bool| {
        SIDES.map(|(dx, dy)| {
            let tile = grid.get(x + dx, y + dy);
            if water {
                tile == Tile::Water
            } else {
                soft(tile)
            }
        })
    };
    let count = |s: [bool; 4]| s.iter().filter(|&&b| b).count();
    // Filling a cell with any kind of land on opposite sides would dam a river or close a strait, and so
    // would filling the corner where a channel bends.
    let dams = |grid: &WorldGrid, x: i32, y: i32| {
        let s = SIDES.map(|(dx, dy)| !holds_water(grid, x + dx, y + dy));
        (s[0] && s[1]) || (s[2] && s[3]) || parts_water(|x, y| holds_water(grid, x, y), x, y)
    };
    let (mut wear, mut build) = (Vec::new(), Vec::new());
    for y in 1..HEIGHT as i32 - 1 {
        for x in 1..WIDTH as i32 - 1 {
            let tile = grid.get(x, y);
            if held[WorldGrid::idx(x, y)] || WorldGrid::is_edge_border(x, y) {
                continue;
            }
            if soft(tile) {
                let wet = sides(grid, x, y, true);
                if count(wet) > 0 {
                    wear.push((x, y, count(wet)));
                }
            } else if tile == Tile::Water {
                let dry = sides(grid, x, y, false);
                if count(dry) > 0 && !dams(grid, x, y) {
                    build.push((x, y, count(dry)));
                }
            }
        }
    }
    let wanted = rng.random_range(10..=30usize);
    let mut pick = |from: &mut Vec<(i32, i32, usize)>| {
        let a = rng.random_range(0..from.len());
        let b = rng.random_range(0..from.len());
        let (x, y, _) = from.swap_remove(if from[b].2 > from[a].2 { b } else { a });
        (x, y)
    };
    let mut moved = 0;
    while moved < wanted && !wear.is_empty() && !build.is_empty() {
        let (wx, wy) = pick(&mut wear);
        let (bx, by) = pick(&mut build);
        let dry = sides(grid, bx, by, false);
        // Water let in only by the cell being filled would be cut off at once.
        let touching = (wx - bx).abs() + (wy - by).abs() == 1;
        // An earlier change in this pass may have altered what stands beside these cells.
        if touching || count(sides(grid, wx, wy, true)) == 0 || count(dry) == 0 || dams(grid, bx, by) {
            continue;
        }
        let depth = SIDES
            .iter()
            .filter(|&&(dx, dy)| grid.get(wx + dx, wy + dy) == Tile::Water)
            .map(|&(dx, dy)| grid.depth_at(wx + dx, wy + dy))
            .fold(1.0f32, f32::min);
        let side = dry.iter().position(|&b| b).unwrap_or(0);
        let shore = WorldGrid::idx(bx + SIDES[side].0, by + SIDES[side].1);
        let (w, b) = (WorldGrid::idx(wx, wy), WorldGrid::idx(bx, by));
        let biome = Biome::from_u8(grid.biome[shore]);
        grid.set(wx, wy, Tile::Water);
        grid.depth[w] = depth;
        let land = match biome {
            Biome::Desert | Biome::Badlands => Tile::Sand,
            Biome::Tundra => Tile::Snow,
            _ => Tile::Grass,
        };
        grid.set(bx, by, land);
        grid.depth[b] = 0.0;
        grid.biome[b] = biome as u8;
        grid.fertility[b] = grid.fertility[b].max(biome.base_fertility() * 0.7);
        grid.elevation[b] = grid.elevation[shore];
        moved += 1;
    }
    moved
}

impl Simulation {
    /// Cells the water may not take: what land drift leaves alone, plus every road and the doorsteps
    /// around each building.
    pub(crate) fn shore_held_cells(&self) -> Vec<bool> {
        let mut held = self.drift_held_cells();
        for (cell, &road) in held.iter_mut().zip(&self.grid.road) {
            *cell |= road != ROAD_NONE;
        }
        for b in self.settlements.buildings.iter() {
            let (w, h) = b.footprint();
            for y in b.y - 1..=b.y + i32::from(h) {
                for x in b.x - 1..=b.x + i32::from(w) {
                    if WorldGrid::in_bounds(x, y) {
                        held[WorldGrid::idx(x, y)] = true;
                    }
                }
            }
        }
        for d in &self.nature.waters.dykes {
            if WorldGrid::in_bounds(d.at[0], d.at[1]) {
                held[WorldGrid::idx(d.at[0], d.at[1])] = true;
            }
        }
        held
    }

    /// The slow work of the water on the land: every so often a river shifts and the coast moves.
    pub(crate) fn tick_shores(&mut self, held: &[bool]) {
        let now = self.tick_count;
        for _ in crate::sim::beat::ticks(now, COAST_EVERY, 0).filter(|&at| at > 0) {
            drift_coast(&mut self.grid, held, &mut self.rng);
        }
        for _ in crate::sim::beat::ticks(now, MEANDER_EVERY, 0).filter(|&at| at > 0) {
            if let Some(bank) = meander(&mut self.grid, held, &mut self.rng) {
                self.warn_of_the_river(bank);
            }
        }
    }

    /// The river is cutting into the ground a town stands on. People there are warned, and the bank is
    /// marked as one to raise (see `raise_dykes`).
    pub(crate) fn warn_of_the_river(&mut self, (x, y): (i32, i32)) {
        let now = self.tick_count;
        let reach = 6;
        if self.nature.waters.dyke_at(x, y)
            || (self.nature.waters.warned != 0 && now.saturating_sub(self.nature.waters.warned) < WARN_EVERY)
        {
            return;
        }
        let Some(owner) = self
            .settlements
            .buildings
            .iter()
            .filter(|b| !b.decorative && !b.is_ruined())
            .filter(|b| (b.x - x).abs().max((b.y - y).abs()) <= reach)
            .find_map(|b| b.owner_lineage)
        else {
            return;
        };
        self.nature.waters.warned = now.max(1);
        let banks: FxHashSet<(i32, i32)> = (-reach..=reach)
            .flat_map(|dx| (-reach..=reach).map(move |dy| (x + dx, y + dy)))
            .filter(|&(bx, by)| is_bank(&self.grid, bx, by))
            .collect();
        self.mark_high_water(&banks);
        let name = self
            .tribes
            .lineage_names
            .get(owner.as_str())
            .cloned()
            .unwrap_or_else(|| "a tribe".to_string());
        push_event(
            &mut self.events,
            now,
            "weather",
            &name,
            "see the river cutting into the bank below their homes",
        );
    }
}
