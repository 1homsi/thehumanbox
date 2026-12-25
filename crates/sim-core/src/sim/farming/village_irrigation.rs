//! Irrigation by the tribe. When a growing field of a tribe has no water within reach, the tribe digs a
//! channel from the nearest open shore to that field. The channel is a `ROAD_CANAL` run over open ground,
//! and every field within two cells of it is watered (see `village_fields::irrigated`): it yields more and
//! lives through a dry spell.

use super::ports::*;
use super::village_fields::{irrigated, Tribe};

use crate::world::tiles::Tile;

/// The tribes consider digging on this calendar step (the village passes run every tick).
pub(crate) const DIG_STEP: u64 = 600;
/// Shores this close to a dry field (Chebyshev tiles) are candidates for its channel.
const SHORE_REACH: i32 = 12;
/// A channel longer than this is not worth digging.
const MAX_CHANNEL: usize = 16;
/// How many shores are tried, nearest first, before giving up for this pass.
const SHORES_TRIED: usize = 6;

const CARDINAL: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

/// Open ground a channel can be cut through: grass with no road, no building and no field on it.
fn open(sim: &impl Countryside, x: i32, y: i32) -> bool {
    sim.soil().get(x, y) == Tile::Grass && sim.soil().road_at(x, y) == ROAD_NONE
}

/// Open ground with water on one of its four sides: where a channel starts.
fn on_shore(sim: &impl Countryside, x: i32, y: i32) -> bool {
    CARDINAL
        .iter()
        .any(|&(dx, dy)| sim.soil().get(x + dx, y + dy) == Tile::Water)
}

/// The cells a channel along `path` is cut through: the path itself, plus a corner cell wherever the path
/// steps diagonally, so the channel is unbroken from one cell to the next. None when the path leaves the
/// grass, or a corner cannot be cut.
fn channel_cells(
    sim: &impl Countryside,
    blocked: &impl Fn(i32, i32) -> bool,
    path: &[[i32; 2]],
) -> Option<Vec<[i32; 2]>> {
    let cut = |x: i32, y: i32| open(sim, x, y) && !blocked(x, y);
    let mut cells: Vec<[i32; 2]> = Vec::new();
    let mut prev: Option<[i32; 2]> = None;
    for &[x, y] in path {
        if !cut(x, y) {
            return None;
        }
        if let Some([px, py]) = prev {
            if px != x && py != y {
                let corner = if cut(x, py) {
                    [x, py]
                } else if cut(px, y) {
                    [px, y]
                } else {
                    return None;
                };
                cells.push(corner);
            }
        }
        cells.push([x, y]);
        prev = Some([x, y]);
    }
    (!cells.is_empty()).then_some(cells)
}

/// One pass for one tribe: if its nearest growing field that water does not reach has an open shore within
/// reach, the tribe cuts a channel from that shore to the field. Chronicled when it is dug.
pub(crate) fn dig_for_fields(sim: &mut impl Countryside, tribe: &Tribe) {
    let now = sim.tick();
    if !crate::sim::beat::falls(now, DIG_STEP) {
        return;
    }
    // The first dry field of the tribe, by id, so the same field is served every time.
    let mut dry: Vec<(u32, i32, i32)> = sim
        .fields()
        .farms
        .iter()
        .filter(|f| f.owner_lineage == tribe.lineage && !f.harvested && !f.withered)
        .filter(|f| !irrigated(sim, f.x, f.y))
        .map(|f| (f.id, f.x, f.y))
        .collect();
    dry.sort_unstable();
    let Some(&(_, fx, fy)) = dry.first() else {
        return;
    };

    let blocked_tiles = sim.occupied();
    let mut shores: Vec<(i32, i32)> = Vec::new();
    for dy in -SHORE_REACH..=SHORE_REACH {
        for dx in -SHORE_REACH..=SHORE_REACH {
            let (x, y) = (fx + dx, fy + dy);
            if open(sim, x, y) && !blocked_tiles.contains(x, y) && on_shore(sim, x, y) {
                shores.push((x, y));
            }
        }
    }
    shores.sort_by_key(|&(x, y)| ((x - fx).abs().max((y - fy).abs()), x, y));

    for &(tx, ty) in shores.iter().take(SHORES_TRIED) {
        // A channel is cut through open ground only: it keeps off roads and buildings.
        let blocked = |x: i32, y: i32| blocked_tiles.contains(x, y) || sim.soil().road_at(x, y) != ROAD_NONE;
        let Some(path) = sim.soil().path([fx, fy], [tx, ty], &blocked) else {
            continue;
        };
        if path.len() > MAX_CHANNEL {
            continue;
        }
        let Some(cells) = channel_cells(sim, &blocked, &path) else {
            continue;
        };
        let dug = cells.len();
        for [x, y] in cells {
            sim.soil_mut().channel(x, y);
        }
        let name = sim
            .lineage_name(&tribe.lineage)
            .unwrap_or_else(|| "a tribe".to_string());
        sim.event(
            "life",
            &name,
            &format!("dug a {dug}-cell irrigation channel to its fields"),
        );
        return;
    }
}

#[cfg(test)]
#[path = "village_irrigation_tests.rs"]
mod tests;
