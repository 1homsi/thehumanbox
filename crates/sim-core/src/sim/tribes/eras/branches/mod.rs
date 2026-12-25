use super::Era;

mod table;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Trigger {
    Desert,
    Ice,
    Forest,
    Water,
    Mountain,
    Steppe,
    Famine,
    Plague,
    WarLost,
    WarWon,
    Tyrant,
    Faith,
    Fallout,
    Ash,
    Trade,
    Isolated,
    Collapse,
    Peace,
}

pub const LAND: [Trigger; 6] = [
    Trigger::Desert,
    Trigger::Ice,
    Trigger::Forest,
    Trigger::Water,
    Trigger::Mountain,
    Trigger::Steppe,
];

const PRIORITY: [Trigger; 18] = [
    Trigger::Fallout,
    Trigger::Ash,
    Trigger::Plague,
    Trigger::Famine,
    Trigger::WarLost,
    Trigger::Collapse,
    Trigger::Tyrant,
    Trigger::Isolated,
    Trigger::WarWon,
    Trigger::Faith,
    Trigger::Trade,
    Trigger::Peace,
    Trigger::Desert,
    Trigger::Ice,
    Trigger::Forest,
    Trigger::Water,
    Trigger::Mountain,
    Trigger::Steppe,
];

impl Trigger {
    pub fn rank(self) -> usize {
        PRIORITY.iter().position(|t| *t == self).unwrap_or(PRIORITY.len())
    }

    #[cfg(test)]
    pub(crate) fn is_land(self) -> bool {
        LAND.contains(&self)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Branch {
    pub name: &'static str,
    pub trigger: Trigger,
    pub flavour: &'static str,
}

impl Era {
    pub fn branches(self) -> &'static [Branch] {
        table::of(self)
    }

    pub fn branch(self, name: &str) -> Option<&'static Branch> {
        self.branches().iter().find(|b| b.name == name)
    }

    pub fn branch_stay(self) -> u64 {
        crate::sim::cosmos::YEAR_LENGTH_TICKS + self.minimum_stay()
    }

    pub fn choose_branch(self, holds: impl Fn(Trigger) -> bool) -> Option<&'static Branch> {
        self.branches()
            .iter()
            .filter(|b| holds(b.trigger))
            .min_by_key(|b| b.trigger.rank())
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
