//! What the world remembers about its water: beds that dried and will fill again, how high the rivers
//! stand, how far their floods reached, the dykes people raised against them, and the water that
//! industry has fouled.

mod banks;
mod flood;
pub(crate) use flood::Flooding;
mod shore;
#[cfg(test)]
mod tests;

pub(crate) use banks::*;
pub(crate) use shore::*;

use super::ports::*;
use super::world_events::{ClimateChange, FLOOD_RIM_TICKS, FLOOD_SILT, MAX_FLOOD_TILES};
use crate::world::tiles::Tile;
use serde::{Deserialize, Serialize};

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// A lake or river bed that fell dry, and how deep the water in it was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DryBed {
    pub at: [i32; 2],
    pub depth: f32,
}

/// A cell a flood reached while people lived nearby, and when it last did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighWater {
    pub at: [i32; 2],
    pub tick: u64,
}

/// A stretch of river bank raised against the water.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dyke {
    pub at: [i32; 2],
    pub tick: u64,
}

/// A water cell industry has fouled, and how badly (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fouled {
    pub at: [i32; 2],
    pub level: f32,
}

/// Counts since the world was loaded, for the headless report.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterStats {
    pub bursts: u32,
    pub flooded: u32,
    pub fields_ruined: u32,
    pub buildings_hit: u32,
    pub people_caught: u32,
    pub dykes_raised: u32,
    pub dykes_broken: u32,
    pub rescues: u32,
    pub fords: u32,
    pub swims: u32,
    pub foul_drinks: u32,
    pub fish_killed: u32,
    pub stock_killed: u32,
    pub boats_made: u32,
    pub boat_crossings: u32,
    pub passengers: u32,
    pub boats_wrecked: u32,
}

/// `high_water`, `dykes` and `fouled` are kept in order of their cell.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Waters {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dry_beds: Vec<DryBed>,
    /// How high the rivers of each basin stand: at 1 they are full to the bank.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rivers: Vec<f32>,
    /// Snow cells in each basin when it was last looked at, to tell how much has melted since.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub snow: Vec<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub high_water: Vec<HighWater>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dykes: Vec<Dyke>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fouled: Vec<Fouled>,
    /// When a town was last warned that the river is cutting toward it.
    pub warned: u64,
    #[serde(skip)]
    pub stats: WaterStats,
}

impl Waters {
    pub fn is_empty(&self) -> bool {
        self.dry_beds.is_empty()
            && self.rivers.is_empty()
            && self.snow.is_empty()
            && self.high_water.is_empty()
            && self.dykes.is_empty()
            && self.fouled.is_empty()
            && self.warned == 0
    }

    pub fn shift(&mut self, dx: i32, dy: i32) {
        let move_by = |p: &mut [i32; 2]| {
            p[0] += dx;
            p[1] += dy;
        };
        self.dry_beds.iter_mut().for_each(|b| move_by(&mut b.at));
        self.high_water.iter_mut().for_each(|h| move_by(&mut h.at));
        self.dykes.iter_mut().for_each(|d| move_by(&mut d.at));
        self.fouled.iter_mut().for_each(|f| move_by(&mut f.at));
        self.rivers.clear();
        self.snow.clear();
    }

    /// How foul the water at (x, y) is: 0 clean, 1 poison.
    pub fn foulness(&self, x: i32, y: i32) -> f32 {
        self.fouled
            .binary_search_by_key(&[x, y], |f| f.at)
            .map_or(0.0, |i| self.fouled[i].level)
    }

    pub fn dyke_at(&self, x: i32, y: i32) -> bool {
        self.dykes.binary_search_by_key(&[x, y], |d| d.at).is_ok()
    }

    pub fn flooded_since(&self, x: i32, y: i32) -> Option<u64> {
        self.high_water
            .binary_search_by_key(&[x, y], |h| h.at)
            .ok()
            .map(|i| self.high_water[i].tick)
    }
}

/// Ground water can cover or wear away: open land, not rock and nothing built.
fn soft(tile: Tile) -> bool {
    tile.road_ground() || tile == Tile::Scorched
}
