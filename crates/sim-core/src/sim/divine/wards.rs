//! A god's ward over a place: for a season no raid or battle begins inside
//! it, the beasts that prowl its edge do not strike, and no plague spreads
//! within it or finds a way in. It is how a player
//! shields a tribe on the brink without killing anyone to do it.

use super::ports::*;
use crate::math::DetMath;
use serde::{Deserialize, Serialize};

/// Ticks a ward holds: one season.
pub const WARD_TICKS: u64 = 3_000;
/// Widest a ward may be cast, in tiles.
pub const MAX_WARD_RADIUS: f32 = 20.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ward {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub cast: u64,
    pub until: u64,
}

impl Ward {
    pub fn covers(&self, x: f32, y: f32) -> bool {
        (x - self.x).det_hypot(y - self.y) <= self.radius
    }
}

pub(crate) trait WardsRules: World {
    /// True when a standing ward covers (x, y).
    fn warded(&self, x: f32, y: f32) -> bool {
        let now = self.now();
        self.divine()
            .wards
            .iter()
            .any(|w| now < w.until && w.covers(x, y))
    }

    /// Cast a ward. Always succeeds; a new ward over an old one renews it.
    fn cast_ward(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let radius = if radius <= 0.0 {
            8.0
        } else {
            radius.min(MAX_WARD_RADIUS)
        };
        let now = self.now();
        self.divine_mut()
            .wards
            .retain(|w| !(w.covers(x, y) && (w.x - x).det_hypot(w.y - y) < radius * 0.5));
        self.divine_mut().wards.push(Ward {
            x,
            y,
            radius,
            cast: now,
            until: now + WARD_TICKS,
        });
        let sheltered: Vec<String> = {
            let mut tribes: Vec<String> = self
                .people()
                .iter()
                .filter(|o| o.alive() && (o.x() - x).det_hypot(o.y() - y) <= radius)
                .map(|o| o.lineage_id().to_string())
                .collect();
            tribes.sort();
            tribes.dedup();
            tribes
        };
        for o in self
            .people_mut()
            .iter_mut()
            .filter(|o| o.alive() && (o.x() - x).det_hypot(o.y() - y) <= radius)
        {
            o.set_fear_level((o.fear_level() - 0.3).max(0.0));
            o.think("felt the gods' ward settle over us", now);
        }
        for lineage in sheltered {
            let name = self.name_of(&lineage).unwrap_or_else(|| "a tribe".to_string());
            self.event("life", &name, "rest under the gods' ward");
        }
        true
    }

    /// Battles about to begin inside a ward are turned away instead.
    fn turn_away_warded(&mut self, battles: Vec<Self::Battle>) -> Vec<Self::Battle> {
        if self.divine().wards.is_empty() {
            return battles;
        }
        let (kept, turned): (Vec<_>, Vec<_>) = battles
            .into_iter()
            .partition(|b| !self.warded(b.location().0 as f32, b.location().1 as f32));
        for b in turned {
            let defender = b
                .defender()
                .and_then(|l| self.name_of(l))
                .unwrap_or_else(|| "a tribe".to_string());
            self.event(
                "answered",
                "the gods' ward",
                &format!("turned an attack away from the {defender}"),
            );
        }
        kept
    }

    /// Drop wards that have run their course.
    fn tick_wards(&mut self) {
        let now = self.now();
        self.divine_mut().wards.retain(|w| now < w.until);
    }
}

#[cfg(test)]
#[path = "wards_tests.rs"]
mod tests;
