use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;
use crate::sim::tribes::government::LawKind;

/// Four adults of one tribe on open grass at (100, 100), the first of them a smith with a forge at (110, 100).
fn smith_town() -> Simulation {
    let mut sim = Simulation::new(91);
    sim.organisms.truncate(4);
    grass_patch(&mut sim.grid, 85..=125, 85..=115);
    sim.tribes.settle("clan".into(), [100, 100, 0]);
    for o in sim.organisms.iter_mut() {
        o.alive = true;
        o.lineage_id = "clan".into();
        o.energy = 0.9;
        o.hydration = 0.9;
        o.health = 0.9;
        o.age = 2000;
        o.max_age = 4000;
        o.journey = None;
        o.wander_target = None;
        o.home_x = 100.0;
        o.home_y = 100.0;
        o.x = 100.0;
        o.y = 100.0;
        o.belongings.set_specialty(None);
    }
    sim.organisms[0].belongings.set_specialty(Some("smith".into()));
    sim
}

/// A tick in the morning window whose minute matches person `idx`.
fn morning_tick(idx: usize) -> u64 {
    let base = 3 * DAY_LENGTH + (DAY_LENGTH as f32 * MORNING.0) as u64;
    base + (idx as u64 + 60 - base % 60) % 60
}

#[test]
fn children_use_their_own_neighborhood_school() {
    let mut s = smith_town();
    s.tick_count = DAY_LENGTH / 2;
    for (id, x) in [(10, 100), (11, 180)] {
        let mut school = Building::new(id, BuildingKind::School, x, 100, Some("clan".into()), 0);
        school.condition = 1.;
        s.settlements.buildings_mut().push(school);
    }
    s.organisms[1].home_x = 185.;
    s.tick_school_places();
    assert!(crate::sim::people::working_day::local_school(&s, 0).unwrap().0 < 110);
    assert!(crate::sim::people::working_day::local_school(&s, 1).is_none());
    s.organisms[1].x = 185.;
    assert!(crate::sim::people::working_day::local_school(&s, 1).unwrap().0 >= 180);
    s.settlements.buildings_mut().last_mut().unwrap().damage = 0.7;
    s.tick_school_places();
    assert!(crate::sim::people::working_day::local_school(&s, 1).is_none());
}

#[test]
fn a_displaced_smith_checks_the_walk_from_here_before_leaving_in_winter() {
    let mut sim = smith_town();
    let mut forge = Building::new(1, BuildingKind::Forge, 110, 100, Some("clan".into()), 0);
    forge.condition = 1.;
    sim.settlements.buildings_mut().push(forge);
    sim.tick_count = 10 * DAY_LENGTH + 60;
    let o = &mut sim.organisms[0];
    o.x = 70.;
    o.belongings.set_food(0);
    o.belongings.tools_mut().clear();
    sim.keep_routine(0);
    sim.assign_working_day(0);
    assert!(sim.organisms[0].wander_target.is_none());
    assert!(sim.routine_step(0).is_none());
    sim.organisms[0].belongings.set_food(1);
    sim.assign_working_day(0);
    assert!(sim.organisms[0].wander_target.is_none());
    sim.organisms[0].x = 90.;
    sim.assign_working_day(0);
    assert!(sim.organisms[0].wander_target.take().is_some());
    assert_eq!(sim.organisms[0].belongings.food(), 1);
    sim.organisms[0].belongings.set_food(0);
    sim.organisms[0]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    assert!(sim.routine_step(0).is_some_and(|s| s.action < 8));
    sim.organisms[0].belongings.tools_mut().clear();
    assert!(sim.routine_step(0).is_none());
    sim.organisms[0].x = 105.;
    assert!(sim.routine_step(0).is_some_and(|s| s.action < 8));
}

#[test]
fn a_retired_smith_keeps_the_trade_without_a_morning_shift() {
    let mut sim = smith_town();
    let mut forge = Building::new(1, BuildingKind::Forge, 110, 100, Some("clan".into()), 0);
    forge.condition = 1.;
    sim.settlements.buildings_mut().push(forge);
    sim.tick_count = morning_tick(0);
    sim.organisms[0].age = 3500;
    sim.assign_working_day(0);
    assert!(sim.organisms[0].wander_target.is_none());
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("smith"));
    sim.organisms[0].age = 2000;
    sim.assign_working_day(0);
    assert!(sim.organisms[0].wander_target.is_some());
}

#[test]
fn doctor_walks_to_a_sick_neighbor() {
    let mut sim = smith_town();
    sim.organisms[0].belongings.set_specialty(Some("doctor".into()));
    sim.organisms[1].sickness.set_infection(0.6);
    sim.organisms[1].x = 110.0;
    sim.tick_count = morning_tick(0);
    sim.assign_working_day(0);
    assert_eq!(sim.organisms[0].wander_target, Some((110, 100)));
}

#[test]
fn a_smith_walks_to_the_forge_in_the_morning_and_others_stay() {
    let mut sim = smith_town();
    let mut forge = Building::new(900, BuildingKind::Forge, 110, 100, Some("clan".into()), 0);
    forge.condition = 1.0;
    sim.settlements.buildings_mut().push(forge);
    sim.tick_count = morning_tick(0);
    sim.assign_working_day(0);
    let target = sim.organisms[0].wander_target.expect("the smith sets out");
    assert!(chebyshev(target, (110, 100)) <= 2, "target {target:?}");
    sim.tick_count = morning_tick(1);
    sim.assign_working_day(1);
    assert!(
        sim.organisms[1].wander_target.is_none(),
        "a person with no trade stays put"
    );
}

#[test]
fn at_midday_a_worker_away_from_home_walks_back() {
    let mut sim = smith_town();
    sim.organisms[0].x = 120.0;
    sim.organisms[0].energy = 0.3;
    let base = 3 * DAY_LENGTH + (DAY_LENGTH as f32 * MIDDAY.0) as u64;
    sim.tick_count = base + (60 - base % 60) % 60;
    sim.assign_working_day(0);
    let target = sim.organisms[0]
        .wander_target
        .expect("the smith walks home to eat");
    assert!(chebyshev(target, (100, 100)) <= HOME_REACH);
}

#[test]
fn a_child_labour_ban_sends_a_teen_to_school_instead_of_the_forge() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law};
    for banned in [false, true] {
        let mut sim = smith_town();
        for (id, kind, y) in [(1, BuildingKind::Forge, 100), (2, BuildingKind::School, 108)] {
            let mut b = Building::new(id, kind, 110, y, Some("clan".into()), 0);
            b.condition = 1.0;
            sim.settlements.buildings_mut().push(b);
        }
        let mut government = Government::new("clan".into(), GovernmentKind::Democracy, 0);
        if banned {
            government.laws.push(Law {
                kind: LawKind::ChildLabour,
                enacted_tick: 0,
            });
        }
        sim.tribes.establish("clan".into(), government);
        sim.organisms[0].age = 1200;
        assert_eq!(sim.organisms[0].age_stage(), AgeStage::Teen);
        sim.tick_count = morning_tick(0);
        sim.assign_working_day(0);
        assert_eq!(sim.organisms[0].wander_target.is_none(), banned);
        sim.organisms[0].routine = None;
        sim.keep_routine(0);
        let day = sim.organisms[0].routine.expect("a plan for the day");
        assert_eq!(day.group == Group::Child, banned);
        assert_eq!(day.school.is_some(), banned);
        assert_eq!(day.workshop.is_none(), banned);
        sim.organisms[0].age = 2000;
        assert!(!sim.barred_from_work(&sim.organisms[0]), "grown people work on");
    }
}
