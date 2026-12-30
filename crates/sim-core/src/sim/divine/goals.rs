//! Goals and difficulty for the player.
//!
//! Every world has two goals and one way to lose. Keep three tribes alive for
//! five years in a row (a tribe counts while it has at least eight living
//! people). Reach the Iron Age in any tribe. And the world is lost when no one
//! is left alive. Difficulty sets how hard the world is: a calm world has
//! fewer disasters and gentler hunger, a harsh one has more of both.

use super::ports::*;
use crate::sim::cosmos::{DAY_LENGTH, YEAR_LENGTH_TICKS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Tribes that must stay alive for the survival goal.
pub const TRIBES_NEEDED: usize = 3;
/// Years in a row the tribes must stay alive.
pub const SURVIVAL_YEARS: u32 = 5;
/// The Iron Age on the ladder of ages, the first age being 0.
pub(crate) const IRON_AGE: u8 = 3;
/// Living people a tribe needs to count as alive.
const MIN_TRIBE: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Calm,
    #[default]
    Normal,
    Harsh,
}

impl Difficulty {
    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Calm => "calm",
            Difficulty::Normal => "normal",
            Difficulty::Harsh => "harsh",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "calm" => Some(Difficulty::Calm),
            "normal" => Some(Difficulty::Normal),
            "harsh" => Some(Difficulty::Harsh),
            _ => None,
        }
    }

    /// Multiplies the energy a person loses to hunger each tick.
    pub fn hunger_mult(self) -> f32 {
        match self {
            Difficulty::Calm => 0.8,
            Difficulty::Normal => 1.0,
            Difficulty::Harsh => 1.3,
        }
    }

    /// Multiplies how often droughts, outbreaks and meteor showers begin.
    pub fn disaster_mult(self) -> f32 {
        match self {
            Difficulty::Calm => 0.5,
            Difficulty::Normal => 1.0,
            Difficulty::Harsh => 1.8,
        }
    }
}

/// The player's goals and how far they have got, saved with the world.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GoalBook {
    #[serde(default)]
    pub difficulty: Difficulty,
    /// Consecutive years so far with at least `TRIBES_NEEDED` tribes alive.
    #[serde(default)]
    pub tribe_years: u32,
    /// The longest such run this world has seen, so a lost world can say how close it came.
    #[serde(default)]
    pub best_tribe_years: u32,
    /// The furthest age any tribe has reached.
    #[serde(default)]
    pub best_age: u8,
    #[serde(default)]
    pub survival_done_tick: Option<u64>,
    #[serde(default)]
    pub iron_done_tick: Option<u64>,
    /// The tick at which the last person died, once it has happened.
    #[serde(default)]
    pub lost_tick: Option<u64>,
}

/// One goal as the Goals panel shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GoalStatus {
    pub id: &'static str,
    pub title: String,
    pub progress: u32,
    pub target: u32,
    pub done: bool,
    /// The closest the world ever came, and what would have been enough.
    pub best: u32,
    pub best_target: u32,
}

impl GoalBook {
    pub fn statuses(&self) -> Vec<GoalStatus> {
        vec![
            GoalStatus {
                id: "keep_three_tribes",
                title: format!(
                    "Keep {TRIBES_NEEDED} tribes of {MIN_TRIBE} or more alive for {SURVIVAL_YEARS} years in a row"
                ),
                progress: self.tribe_years.min(SURVIVAL_YEARS),
                target: SURVIVAL_YEARS,
                done: self.survival_done_tick.is_some(),
                best: self.best_tribe_years.max(self.tribe_years).min(SURVIVAL_YEARS),
                best_target: SURVIVAL_YEARS,
            },
            GoalStatus {
                id: "reach_iron_age",
                title: "Reach the Iron Age".to_string(),
                progress: u32::from(self.iron_done_tick.is_some()),
                target: 1,
                done: self.iron_done_tick.is_some(),
                best: u32::from(self.best_age.min(IRON_AGE)),
                best_target: u32::from(IRON_AGE),
            },
        ]
    }
}

pub(crate) trait GoalsRules: World {
    /// Checks the goals: the lost state each day, the tribes and eras each year.
    fn tick_goals(&mut self) {
        let tick = self.now();
        if tick == 0 {
            return;
        }
        if crate::sim::beat::falls(tick, DAY_LENGTH) {
            let age = self.furthest_age();
            let goals = &mut self.divine_mut().goals;
            goals.best_age = goals.best_age.max(age);
        }
        if crate::sim::beat::falls(tick, DAY_LENGTH)
            && self.divine().goals.lost_tick.is_none()
            && !self.people().iter().any(|o| o.alive())
        {
            self.divine_mut().goals.lost_tick = Some(tick);
        }
        if !crate::sim::beat::falls(tick, YEAR_LENGTH_TICKS) {
            return;
        }
        let mut people: BTreeMap<&str, usize> = BTreeMap::new();
        for o in self.people().iter().filter(|o| o.alive()) {
            *people.entry(o.lineage_id().as_str()).or_insert(0) += 1;
        }
        let tribes = people.values().filter(|&&n| n >= MIN_TRIBE).count();
        if tribes >= TRIBES_NEEDED {
            let goals = &mut self.divine_mut().goals;
            goals.tribe_years += 1;
            goals.best_tribe_years = goals.best_tribe_years.max(goals.tribe_years);
        } else {
            self.divine_mut().goals.tribe_years = 0;
        }
        if self.divine().goals.tribe_years >= SURVIVAL_YEARS
            && self.divine().goals.survival_done_tick.is_none()
        {
            self.divine_mut().goals.survival_done_tick = Some(tick);
        }
        if self.divine().goals.iron_done_tick.is_none() && self.reached_iron() {
            self.divine_mut().goals.iron_done_tick = Some(tick);
        }
    }

    #[cfg(test)]
    fn difficulty(&self) -> Difficulty {
        self.divine().goals.difficulty
    }

    fn set_difficulty(&mut self, level: Difficulty) {
        self.divine_mut().goals.difficulty = level;
    }
}

#[cfg(test)]
#[path = "goals_tests.rs"]
mod tests;
