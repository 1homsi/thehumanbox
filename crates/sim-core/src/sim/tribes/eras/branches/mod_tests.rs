use super::super::LADDER;
use super::*;
use crate::hashing::FxHashSet as HashSet;

#[test]
fn there_are_320_branches_with_unique_names_and_at_least_six_per_era() {
    let all: Vec<&Branch> = LADDER.iter().flat_map(|era| era.branches()).collect();
    assert_eq!(all.len(), 320);
    let names: HashSet<&str> = all.iter().map(|b| b.name).collect();
    assert_eq!(names.len(), 320);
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
