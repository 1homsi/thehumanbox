//! Fallout: the poisoned ground a bomb leaves behind. For two seasons after the blast everyone who
//! stands in it sickens (health drains and they fear the place), plantings in it wither and the soil
//! stays barren. It weakens as it settles, so the land is safe again once it has run its course.

use super::*;
use crate::math::DetMath;
use serde::{Deserialize, Serialize};

/// How long fallout lingers: two seasons.
pub const FALLOUT_TICKS: u64 = 6_000;
/// The fallout acts every this many ticks.
pub const FALLOUT_STEP: u64 = 30;
/// Health a person loses each step at the heart of fresh fallout.
const FALLOUT_HARM: f32 = 0.025;
/// Most fallout zones that may stand at once; a new bomb past this replaces the oldest.
pub const MAX_FALLOUT: usize = 16;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fallout {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub cast: u64,
    pub until: u64,
}

impl Fallout {
    /// How strong the fallout is at `tick`: 1 when fresh, falling to 0 as it settles.
    pub fn strength(&self, tick: u64) -> f32 {
        if tick >= self.until {
            return 0.0;
        }
        let span = self.until.saturating_sub(self.cast).max(1) as f32;
        (self.until - tick) as f32 / span
    }

    pub fn covers(&self, x: f32, y: f32) -> bool {
        (x - self.x).det_hypot(y - self.y) <= self.radius
    }
}

pub(crate) trait Radiation: World {
    /// Lays fallout over a disc of the land.
    fn lay_fallout(&mut self, x: f32, y: f32, radius: f32) {
        if self.state().fallout.len() >= MAX_FALLOUT {
            self.state_mut().fallout.remove(0);
        }
        let now = self.now();
        self.state_mut().fallout.push(Fallout {
            x,
            y,
            radius,
            cast: now,
            until: now + FALLOUT_TICKS,
        });
    }

    /// The fallout's slow harm: people in it sicken, plantings in it wither, and spent zones lift.
    fn tick_fallout(&mut self) {
        if self.state().fallout.is_empty() {
            return;
        }
        let now = self.now();
        self.state_mut().fallout.retain(|f| now < f.until);
        if !crate::sim::beat::falls(now, FALLOUT_STEP) {
            return;
        }
        let zones = self.state().fallout.clone();
        for zone in &zones {
            let strength = zone.strength(now);
            if strength <= 0.0 {
                continue;
            }
            for o in self.people_mut().iter_mut() {
                if !o.alive() {
                    continue;
                }
                let d = (o.x() - zone.x).det_hypot(o.y() - zone.y);
                if d > zone.radius {
                    continue;
                }
                // Worst at the heart of the zone, milder at its rim.
                let near = 1.0 - 0.6 * (d / zone.radius.max(1.0));
                o.set_health(o.health() - FALLOUT_HARM * strength * near);
                o.set_energy((o.energy() - 0.01 * strength).max(0.02));
                o.set_fear_level((o.fear_level() + 0.05).min(1.0));
                o.sick(now);
                if crate::sim::beat::falls(now, FALLOUT_STEP * 20) {
                    o.think("sick from the poisoned ground", now);
                }
            }
            // The soil stays barren, and what is planted in it dies.
            let r = zone.radius.ceil() as i32;
            let (cx, cy) = (zone.x.round() as i32, zone.y.round() as i32);
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if !Map::in_bounds(nx, ny) || ((dx * dx + dy * dy) as f32) > zone.radius * zone.radius {
                        continue;
                    }
                    let i = Map::idx(nx, ny);
                    self.land_mut().fertility_mut()[i] =
                        self.land().fertility()[i].min(0.1 + 0.6 * (1.0 - strength));
                }
            }
            if self.wither(cx, cy, r) > 0 {
                self.changed_plantings();
            }
        }
    }
}

#[cfg(test)]
#[path = "fallout_tests.rs"]
mod tests;
