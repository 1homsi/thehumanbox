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
    pub fn name(self) -> &'static str {
        match self {
            Trigger::Desert => "desert",
            Trigger::Ice => "ice",
            Trigger::Forest => "forest",
            Trigger::Water => "water",
            Trigger::Mountain => "mountain",
            Trigger::Steppe => "steppe",
            Trigger::Famine => "famine",
            Trigger::Plague => "plague",
            Trigger::WarLost => "war_lost",
            Trigger::WarWon => "war_won",
            Trigger::Tyrant => "tyrant",
            Trigger::Faith => "faith",
            Trigger::Fallout => "fallout",
            Trigger::Ash => "ash",
            Trigger::Trade => "trade",
            Trigger::Isolated => "isolated",
            Trigger::Collapse => "collapse",
            Trigger::Peace => "peace",
        }
    }

    pub fn rank(self) -> usize {
        PRIORITY.iter().position(|t| *t == self).unwrap_or(PRIORITY.len())
    }

    pub fn is_land(self) -> bool {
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
mod tests {
    use super::super::LADDER;
    use super::*;
    use crate::hashing::FxHashSet as HashSet;

    #[test]
    fn there_are_302_branches_with_unique_names_and_at_least_six_per_era() {
        let all: Vec<&Branch> = LADDER.iter().flat_map(|era| era.branches()).collect();
        assert_eq!(all.len(), 302);
        let names: HashSet<&str> = all.iter().map(|b| b.name).collect();
        assert_eq!(names.len(), 302);
        for era in LADDER {
            assert!(era.branches().len() >= 6, "{} has too few branches", era.name());
            let triggers: HashSet<Trigger> = era.branches().iter().map(|b| b.trigger).collect();
            assert_eq!(
                triggers.len(),
                era.branches().len(),
                "{} repeats a trigger",
                era.name()
            );
            for b in era.branches() {
                assert!(Era::from_name(b.name).is_none(), "{} is an era name", b.name);
                assert!(LADDER.iter().all(|e| e.name().replace('-', "_") != b.name));
                assert!(b.flavour.ends_with('.') && !b.flavour.is_empty());
                assert_eq!(era.branch(b.name), Some(b));
            }
        }
    }

    #[test]
    fn dark_events_win_over_bright_ones_and_events_win_over_land() {
        assert!(Trigger::Fallout.rank() < Trigger::Tyrant.rank());
        assert!(Trigger::Tyrant.rank() < Trigger::Isolated.rank());
        assert!(Trigger::Peace.rank() < Trigger::Desert.rank());
        assert!(PRIORITY.iter().filter(|t| t.is_land()).all(|t| t.rank() >= 12));
        let pre = Era::PreStone;
        assert_eq!(pre.choose_branch(|_| false), None);
        let pick = pre.choose_branch(|t| matches!(t, Trigger::Desert | Trigger::Famine | Trigger::WarLost));
        assert_eq!(pick.map(|b| b.name), Some("the_hungry"));
        let land = pre.choose_branch(|t| t == Trigger::Water);
        assert_eq!(land.map(|b| b.name), Some("shell_gatherers"));
        assert_eq!(pre.choose_branch(|t| t == Trigger::Trade), None);
    }

    #[test]
    fn a_branch_lasts_at_least_a_year_and_longer_in_later_eras() {
        assert_eq!(Era::PreStone.branch_stay(), 15_000);
        assert!(LADDER.windows(2).all(|w| w[0].branch_stay() < w[1].branch_stay()));
    }
}
