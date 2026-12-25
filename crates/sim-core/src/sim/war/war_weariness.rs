//! A tribe grows weary of war. Every one of its people killed in battle adds to
//! the weariness, and a weary tribe often calls off a raid it was about to
//! make. When two weary tribes have fought, they make peace. The weariness
//! fades a little each day, so a generation that has not buried its warriors
//! is ready to fight again.
//!
//! Kept per tribe and saved with the world.

use super::warfare::{establish_treaty_from, has_active_treaty, Battle, TreatyKind};
use crate::sim::cosmos::DAY_LENGTH;
use rand::RngExt;
use serde::{Deserialize, Serialize};

/// How much one of its people killed in battle adds to a tribe's weariness.
const PER_FALLEN: f32 = 0.08;
/// How much weariness fades each day.
const DAILY_FADE: f32 = 0.01;
/// A tribe this weary says so, and it shows on the tribe card.
pub const WEARY: f32 = 0.5;
/// Two tribes at least this weary make peace once they have fought.
const PEACE_AT: f32 = 0.35;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WarWeariness {
    /// How tired of fighting the tribe is, 0 to 1.
    pub weariness: f32,
    /// Its people killed in battle since it last knew peace.
    pub fallen: u32,
}

use super::ports::*;
pub(crate) trait Weariness: World {
    /// Someone of `lineage` was killed in battle.
    fn mourn_war_dead(&mut self, lineage: &str) {
        if lineage.is_empty() {
            return;
        }
        let entry = self
            .campaigns_mut()
            .weariness_mut()
            .entry(lineage.to_string())
            .or_default();
        let before = entry.weariness;
        entry.weariness = (entry.weariness + PER_FALLEN).min(1.0);
        entry.fallen += 1;
        let fallen = entry.fallen;
        if before < WEARY && entry.weariness >= WEARY {
            let name = self.tribe_name(lineage);
            self.event(
                self.now(),
                "life",
                &name,
                &format!("have buried {fallen} of their own in battle and are weary of war"),
            );
        }
    }

    /// How weary of war `lineage` is (0 when not at all).
    fn war_weariness(&self, lineage: &str) -> f32 {
        self.campaigns()
            .weariness()
            .get(lineage)
            .map_or(0.0, |w| w.weariness)
    }

    /// A weary tribe often calls off the attack it was about to make: the
    /// wearier it is, the likelier.
    fn weary_stay_home(&mut self, battles: Vec<Battle>) -> Vec<Battle> {
        if self.campaigns().weariness().is_empty() {
            return battles;
        }
        let mut kept = Vec::with_capacity(battles.len());
        for b in battles {
            let attacker = b.attackers.first().cloned().unwrap_or_default();
            let weariness = self.war_weariness(&attacker);
            if weariness <= 0.0 || self.draws().random::<f32>() >= weariness {
                kept.push(b);
                continue;
            }
            let (us, them) = (
                self.tribe_name(&attacker),
                self.tribe_name(b.defenders.first().map_or("", String::as_str)),
            );
            self.event(
                self.now(),
                "life",
                &us,
                &format!("are too weary of war to march on the {them}"),
            );
        }
        kept
    }

    /// After the day's fighting: two weary tribes that have just fought each
    /// other make peace.
    fn make_weary_peace(&mut self) {
        let tick = self.now();
        let ended: Vec<(String, String)> = self
            .campaigns()
            .battles()
            .iter()
            .filter(|b| b.ended_tick == Some(tick))
            .filter_map(|b| Some((b.attackers.first()?.clone(), b.defenders.first()?.clone())))
            .collect();
        for (a, b) in ended {
            if self.war_weariness(&a) < PEACE_AT
                || self.war_weariness(&b) < PEACE_AT
                || has_active_treaty(self.campaigns().treaties(), &a, &b, tick)
            {
                continue;
            }
            let expires = tick + 3000 + self.draws().random::<u64>() % 3000;
            if !establish_treaty_from(
                self.negotiators(),
                &a,
                &b,
                TreatyKind::NonAggression,
                tick,
                expires,
            ) {
                continue;
            }
            let (an, bn) = (self.tribe_name(&a), self.tribe_name(&b));
            self.event(
                tick,
                "treaty_signed",
                &a,
                &format!("worn out by war, the {an} and the {bn} make peace"),
            );
        }
    }

    /// Once a day the weariness fades; a tribe that has put it behind it
    /// forgets its count of the fallen.
    fn tick_war_weariness(&mut self) {
        let days = crate::sim::beat::beats(self.now(), DAY_LENGTH, DAY_LENGTH / 3);
        if days == 0 {
            return;
        }
        self.campaigns_mut().weariness_mut().retain(|_, w| {
            w.weariness -= DAILY_FADE * days as f32;
            w.weariness > 0.0
        });
    }
}
impl<T: World> Weariness for T {}

#[cfg(test)]
#[path = "war_weariness_tests.rs"]
mod tests;
