//! What a miracle costs. Everyday help is free, but the greatest favours are paid for in the faith of the
//! tribe they are worked on: faith comes from answered prayers, never from waiting, so a god who wants to
//! raise the dead must first have listened to the living.

use super::ports::*;

/// The powers that cost faith, by command, and how much of the tribe's faith each spends.
pub const COSTS: &[(&str, i32)] = &[
    ("revive", 3),
    ("long_life", 3),
    ("talent", 2),
    ("guardian", 2),
    ("teach", 2),
];

/// The faith a command spends (0 for the powers that are free).
pub fn cost(command: &str) -> i32 {
    COSTS
        .iter()
        .find(|(id, _)| *id == command)
        .map_or(0, |&(_, cost)| cost)
}

pub(crate) trait FavourRules: World {
    fn faith_of(&self, lineage: &str) -> i32 {
        self.divine().prayers.faith.get(lineage).copied().unwrap_or(0)
    }

    /// Takes `cost` from what the tribe has. The caller has checked that it has enough.
    fn spend_faith(&mut self, lineage: &str, cost: i32) {
        if let Some(faith) = self.divine_mut().prayers.faith.get_mut(lineage) {
            *faith -= cost;
        }
    }
}

#[cfg(test)]
#[path = "favours_tests.rs"]
mod tests;
