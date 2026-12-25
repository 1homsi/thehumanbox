//! A tribe remembers the winter it went hungry. Every death by starvation in
//! winter deepens the memory; each autumn after, the tribe lays food by and
//! sends more of its people out to gather, whatever the elders' omen says.
//! The memory fades a little each year, so a tribe that has eaten well for a
//! generation grows careless again, until the next hungry winter.
//!
//! The memory is kept per tribe and saved with the world.

use super::ports::*;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::cosmos::current_year;
use serde::{Deserialize, Serialize};

/// How much one death by starvation in winter adds to the memory.
const PER_DEATH: f32 = 0.3;
/// How much of the memory is lost each year it is not renewed.
const YEARLY_FADE: f32 = 0.15;
/// Below this the tribe no longer acts on the memory.
pub const REMEMBERED: f32 = 0.2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WinterMemory {
    /// How vividly the tribe remembers, 0 to 1.
    pub strength: f32,
    /// The year of the worst winter they remember.
    pub year: u64,
}

pub(crate) trait Winters: World {
    /// Called when someone starves: in winter, their tribe will remember it.
    fn remember_hungry_winter(&mut self, lineage: &str) {
        if self.season() != "scarcity" || lineage.is_empty() {
            return;
        }
        let year = current_year(self.now());
        let memory = self
            .tribes_mut()
            .lineage_winter_memory
            .entry(lineage.to_string())
            .or_default();
        memory.strength = (memory.strength + PER_DEATH).min(1.0);
        memory.year = year;
    }

    /// How vividly `lineage` remembers a hungry winter (0 when it does not).
    fn winter_memory(&self, lineage: &str) -> f32 {
        self.tribes()
            .lineage_winter_memory
            .get(lineage)
            .map_or(0.0, |m| m.strength)
    }

    /// At the start of each autumn: memories fade a little, and every tribe that
    /// still remembers says so as it begins to lay food by.
    fn tick_winter_memories(&mut self) {
        for _ in 0..crate::sim::beat::beats(self.now(), SEASON_LENGTH * 4, SEASON_LENGTH) {
            self.winter_memories_year();
        }
    }

    fn winter_memories_year(&mut self) {
        let tick = self.now();
        let mut told: Vec<(String, u64)> = Vec::new();
        self.tribes_mut().lineage_winter_memory.retain(|lineage, memory| {
            memory.strength -= YEARLY_FADE;
            if memory.strength >= REMEMBERED {
                told.push((lineage.clone(), memory.year));
            }
            memory.strength > 0.0
        });
        for (lineage, year) in told {
            let name = self
                .tribes()
                .lineage_names
                .get(&lineage)
                .cloned()
                .unwrap_or_else(|| "a tribe".to_string());
            self.event(
                tick,
                "life",
                Who::Named(&name),
                &format!("remember the hungry winter of year {} and lay food by", year + 1),
            );
            for o in self
                .people_mut()
                .iter_mut()
                .filter(|o| o.alive() && o.lineage_id() == lineage)
            {
                if o.office().is_elder() {
                    o.think("telling of the hungry winter", tick);
                }
            }
        }
    }
}
impl<T: World> Winters for T {}

#[cfg(test)]
#[path = "hard_winters_tests.rs"]
mod tests;
