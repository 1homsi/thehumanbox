//! Carcasses: where a wolf or a bear makes a kill, the prey lies for a while
//! and birds gather over it. A bird that can see a carcass turns to fly to it,
//! picks at it while it is there, and the carcass rots away or is picked clean.

use super::animal::AnimalKind;
use super::flocks::HEADINGS;
use super::ports::*;
use rand::RngExt;

/// How far (Manhattan tiles) a bird notices a carcass.
pub(crate) const SCAVENGE_RANGE: f32 = 20.0;
/// How close (Manhattan tiles) a bird must be to feed on a carcass.
pub(crate) const FEED_RANGE: f32 = 1.5;
/// Ticks a carcass lies before it has rotted away.
pub(crate) const CARCASS_TICKS: u32 = 360;
/// Bird-ticks spent on a carcass that pick it clean.
pub(crate) const PICKED_CLEAN: u32 = 40;
/// Chance a bird that sees a carcass turns toward it this tick.
const SCAVENGE_CHANCE: f32 = 0.35;

/// The remains of prey a predator killed.
#[derive(Clone)]
pub struct Carcass {
    pub x: f32,
    pub y: f32,
    /// The kind of the prey.
    pub kind: AnimalKind,
    /// Ticks since the kill.
    pub age: u32,
    /// Bird-ticks spent feeding on it so far.
    pub picked: u32,
}

impl<W: Habitat + People + Hunt> Turn<'_, W> {
    /// Ages the carcasses, counts the birds feeding on them, turns the birds
    /// that can see one toward the nearest, and clears the ones that have rotted
    /// or been picked clean. Runs after the flocks, so a flock still wheels as one
    /// except for the birds that have seen a meal.
    pub(crate) fn tick_scavengers(&mut self) {
        if self.wildlife.carcasses.is_empty() {
            return;
        }
        for c in &mut self.wildlife.carcasses {
            c.age += 1;
        }
        let birds: Vec<usize> = (0..self.wildlife.animals.len())
            .filter(|&i| {
                let a = &self.wildlife.animals[i];
                a.alive && a.kind == AnimalKind::Bird && !a.sleeping && !a.away
            })
            .collect();
        for c in self.wildlife.carcasses.iter_mut() {
            let feeding = birds
                .iter()
                .filter(|&&bi| {
                    let a = &self.wildlife.animals[bi];
                    (a.x - c.x).abs() + (a.y - c.y).abs() <= FEED_RANGE
                })
                .count();
            c.picked += feeding as u32;
        }
        for &bi in &birds {
            let (x, y) = (self.wildlife.animals[bi].x, self.wildlife.animals[bi].y);
            let mut nearest: Option<(f32, f32, f32)> = None;
            for c in &self.wildlife.carcasses {
                let d = (c.x - x).abs() + (c.y - y).abs();
                if d <= SCAVENGE_RANGE && nearest.is_none_or(|n| d < n.0) {
                    nearest = Some((d, c.x, c.y));
                }
            }
            let Some((d, cx, cy)) = nearest else {
                continue;
            };
            if d <= FEED_RANGE || self.world.rng().random::<f32>() >= SCAVENGE_CHANCE {
                continue;
            }
            let dx = if cx - x > 0.5 {
                1
            } else if cx - x < -0.5 {
                -1
            } else {
                0
            };
            let dy = if cy - y > 0.5 {
                1
            } else if cy - y < -0.5 {
                -1
            } else {
                0
            };
            if let Some(h) = HEADINGS.iter().position(|&step| step == (dx, dy)) {
                self.wildlife.animals[bi].heading = h as u8;
            }
        }
        self.wildlife
            .carcasses
            .retain(|c| c.age < CARCASS_TICKS && c.picked < PICKED_CLEAN);
    }
}

#[cfg(test)]
#[path = "carcasses_tests.rs"]
mod tests;
