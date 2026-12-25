//! Hunted game grows wary. Every animal people catch makes the rest in that
//! stretch of land more skittish: they bolt from people further off and are
//! harder to get close to. Hunters who keep taking game near home find it
//! slipping away and have to range further; left alone, the animals settle
//! again: a lightly hunted patch in days, the most hunted in under a month.
//!
//! Kept per patch of land and saved with the world.

use super::ports::*;
use crate::hashing::FxHashMap as HashMap;
use crate::sim::cosmos::DAY_LENGTH;

/// The side of a patch of land, in tiles.
pub const PATCH: i32 = 16;
/// How much one catch adds to the wariness of its patch.
const PER_CATCH: f32 = 0.12;
/// How much wariness fades each day.
const DAILY_FADE: f32 = 0.04;
/// Game this wary is told of, and hunters notice it.
pub const WARY: f32 = 0.6;
/// How much harder the warest game is to catch: half the usual chance.
pub const ESCAPE_AT_FULL: f32 = 0.5;

pub fn patch(x: f32, y: f32) -> (i32, i32) {
    ((x as i32).div_euclid(PATCH), (y as i32).div_euclid(PATCH))
}

/// How wary the game is at (`x`, `y`), 0 to 1.
pub fn wariness_in(map: &HashMap<(i32, i32), f32>, x: f32, y: f32) -> f32 {
    map.get(&patch(x, y)).copied().unwrap_or(0.0)
}

impl super::Wildlife {
    pub(crate) fn game_wariness(&self, x: f32, y: f32) -> f32 {
        wariness_in(&self.game_wariness, x, y)
    }
}
impl<W: Habitat + People + Hunt> Turn<'_, W> {
    /// `hunter` took an animal at (`x`, `y`): the rest of the game there grows warier.
    pub(crate) fn spook_game(&mut self, x: f32, y: f32, hunter: usize) {
        let entry = self.wildlife.game_wariness.entry(patch(x, y)).or_insert(0.0);
        let before = *entry;
        *entry = (*entry + PER_CATCH).min(1.0);
        if before >= WARY || *entry < WARY {
            return;
        }
        let tick = self.tick_count;
        self.world
            .person_mut(hunter)
            .think("the game here has grown wary", tick);
        let lineage = self.world.people()[hunter].lineage_id();
        let name = self.world.tribe_name(&lineage);
        self.world.event(
            "life",
            &name,
            "find the game near them grown wary of their hunters",
        );
    }

    /// Once a day, the game everywhere settles a little.
    pub(crate) fn tick_game_wariness(&mut self) {
        let days = crate::sim::beat::beats(self.tick_count, DAY_LENGTH, DAY_LENGTH / 3);
        if days == 0 {
            return;
        }
        self.wildlife.game_wariness.retain(|_, w| {
            *w -= DAILY_FADE * days as f32;
            *w > 0.0
        });
    }
}

#[cfg(test)]
#[path = "wary_game_tests.rs"]
mod tests;
