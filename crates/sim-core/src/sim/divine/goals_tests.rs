use crate::sim::simulation::Simulation;

use super::*;

#[test]
fn three_tribes_for_five_years_completes_the_survival_goal() {
    let mut sim = Simulation::new(101);
    // Three tribes of eight living people each; everyone else is dead.
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = i < 3 * MIN_TRIBE;
        o.lineage_id = format!("tribe-{}", i / MIN_TRIBE).into();
    }
    for year in 1..=SURVIVAL_YEARS as u64 {
        sim.tick_count = year * YEAR_LENGTH_TICKS;
        sim.tick_goals();
    }
    assert_eq!(sim.divine.goals.tribe_years, SURVIVAL_YEARS);
    assert!(sim.divine.goals.survival_done_tick.is_some());
    assert!(sim.divine.goals.statuses()[0].done);
}

#[test]
fn losing_everyone_records_the_day_the_world_was_lost() {
    let mut sim = Simulation::new(103);
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    sim.tick_count = 4 * DAY_LENGTH;
    sim.tick_goals();
    assert_eq!(sim.divine.goals.lost_tick, Some(4 * DAY_LENGTH));
}

#[test]
fn the_difficulty_command_sets_the_level_and_unknown_names_are_refused() {
    use crate::sim::command::Command;
    let mut sim = Simulation::new(105);
    assert!(sim.apply_command(Command::SetDifficulty {
        level: "harsh".into(),
    }));
    assert_eq!(sim.difficulty(), Difficulty::Harsh);
    assert!(!sim.apply_command(Command::SetDifficulty {
        level: "nightmare".into(),
    }));
    assert_eq!(sim.difficulty(), Difficulty::Harsh);
}

#[test]
fn a_world_remembers_how_close_it_came_after_it_slips_back() {
    use crate::sim::tribes::eras::Era;
    assert_eq!(IRON_AGE, Era::Iron as u8);
    let mut sim = Simulation::new(7);
    let lineage = sim.organisms[0].lineage_id;
    sim.tribes.enter_era(lineage, Era::Bronze);
    sim.tick_count = DAY_LENGTH;
    sim.tick_goals();
    sim.tribes.enter_era(lineage, Era::Stone);
    sim.tick_count += DAY_LENGTH;
    sim.tick_goals();
    let iron = &sim.divine.goals().statuses()[1];
    assert_eq!((iron.best, iron.best_target, iron.done), (2, 3, false));

    let book = GoalBook {
        best_tribe_years: 4,
        tribe_years: 0,
        ..Default::default()
    };
    assert_eq!((book.statuses()[0].progress, book.statuses()[0].best), (0, 4));
}
