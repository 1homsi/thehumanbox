use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;

fn routine(group: Group, season: u8) -> Routine {
    Routine {
        day: 0,
        group,
        season,
        home: (10, 10),
        play: (14, 10),
        workshop: Some((20, 10)),
        work_spot: None,
        gather: Some((15, 15)),
        school: None,
        festival: None,
        centre: Some((12, 12)),
        water: None,
    }
}

#[test]
fn a_working_day_runs_from_dawn_through_the_meal_to_the_evening_and_home() {
    let r = routine(Group::Worker, 0);
    let day: Vec<Activity> = [0, 100, 300, 400, 450, 550]
        .iter()
        .map(|&p| r.activity_at(p))
        .collect();
    assert_eq!(
        day,
        [
            Activity::Sleep,
            Activity::Work,
            Activity::Meal,
            Activity::Work,
            Activity::Gather,
            Activity::Sleep
        ]
    );
    assert_eq!(r.place_of(Activity::Work), Some((20, 10)));
    assert_eq!(r.place_of(Activity::Gather), Some((15, 15)));
    assert_eq!(r.place_of(Activity::Sleep), Some((10, 10)));
}

#[test]
fn the_midday_meal_is_taken_where_people_are() {
    let r = routine(Group::Worker, WINTER);
    assert_eq!(r.activity_at(300), Activity::Meal);
    assert_eq!(r.place_of(Activity::Meal), None);
    assert_eq!(r.activity_at(400), Activity::Work);
    let mut child = routine(Group::Child, WINTER);
    for school in [None, Some((14, 14))] {
        child.school = school;
        let usual = if school.is_some() {
            Activity::School
        } else {
            Activity::Play
        };
        assert_eq!(child.activity_at(269), usual);
        assert_eq!(child.activity_at(270), Activity::Meal);
        assert_eq!(child.activity_at(329), Activity::Meal);
        assert_eq!(child.activity_at(330), usual);
    }
}

#[test]
fn a_festival_takes_the_evening_and_children_without_a_school_play() {
    let mut r = routine(Group::Child, 0);
    assert_eq!(r.activity_at(200), Activity::Play);
    r.school = Some((30, 30));
    assert_eq!(r.activity_at(200), Activity::School);
    r.festival = Some((40, 40));
    assert_eq!(r.activity_at(450), Activity::Festival);
    assert_eq!(r.place_of(Activity::Festival), Some((40, 40)));
}

#[test]
fn a_household_draws_water_from_the_nearest_well_or_river() {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(3);
    grass_patch(&mut sim.grid, 60..=140, 60..=140);
    sim.grid.set(130, 100, Tile::Water);
    sim.grid.set(100, 88, Tile::Water);
    assert_eq!(water_near_home(&sim, (100, 100)), Some((100, 88)));
    sim.grid.set(100, 88, Tile::Grass);
    assert_eq!(water_near_home(&sim, (100, 100)), Some((130, 100)));
    sim.grid.set(130, 100, Tile::Grass);
    assert_eq!(water_near_home(&sim, (100, 100)), None);
}

#[test]
fn the_thirsty_pass_foul_water_for_clean_and_drink_it_when_there_is_no_other() {
    use crate::sim::nature::waters::Fouled;
    use crate::world::tiles::Tile;
    let mut sim = village(Group::Child);
    sim.organisms[0].hydration = 0.3;
    sim.organisms[0].routine = None;
    sim.organisms[0].water_memory.clear();
    sim.grid.set(101, 100, Tile::Water);
    sim.grid.set(94, 100, Tile::Water);
    let stop = |sim: &Simulation| water_stop(sim, &sim.organisms[0], (100, 100)).map(|step| step.action);
    assert_eq!(stop(&sim), Some(9), "clean water beside them");
    sim.set_fouled(vec![Fouled {
        at: [101, 100],
        level: 0.8,
    }]);
    let action = stop(&sim).expect("they go to the clean water");
    assert_eq!(crate::organism::organism::DIRECTIONS[action].0, -1);
    sim.grid.set(94, 100, Tile::Grass);
    assert_eq!(stop(&sim), Some(9), "bad water is better than none");
    // The same when what they stand beside is foul ice.
    sim.grid.set(101, 100, Tile::Ice);
    assert_eq!(stop(&sim), Some(9), "foul ice is better than nothing");
    sim.grid.set(94, 100, Tile::Water);
    let action = stop(&sim).expect("they leave the foul ice for clean water");
    assert_eq!(crate::organism::organism::DIRECTIONS[action].0, -1);
}

#[test]
fn the_thirsty_go_to_the_clean_water_they_remember_not_the_foul_water_they_remember_better() {
    use crate::sim::nature::waters::Fouled;
    use crate::world::tiles::Tile;
    let mut sim = village(Group::Child);
    sim.organisms[0].hydration = 0.4;
    for (x, strength) in [(120, 1.0), (80, 0.6)] {
        sim.grid.set(x, 100, Tile::Water);
        sim.organisms[0].water_memory.insert((x, 100), strength);
    }
    let heads = |sim: &Simulation| {
        let step = water_stop(sim, &sim.organisms[0], (100, 100)).expect("they know of water");
        crate::organism::organism::DIRECTIONS[step.action].0
    };
    assert_eq!(heads(&sim), 1);
    let foul = |x| Fouled {
        at: [x, 100],
        level: 0.8,
    };
    sim.set_fouled(vec![foul(120)]);
    assert_eq!(heads(&sim), -1);
    sim.set_fouled(vec![foul(80), foul(120)]);
    assert_eq!(
        heads(&sim),
        1,
        "foul water is still fetched when there is no other"
    );
}

fn village(group: Group) -> Simulation {
    let mut sim = Simulation::new(3);
    grass_patch(&mut sim.grid, 60..=140, 60..=140);
    sim.tick_count = 5 * DAY_LENGTH + 200;
    sim.nature.weather_mut().kind = 0;
    let o = &mut sim.organisms[0];
    o.alive = true;
    o.x = 100.0;
    o.y = 100.0;
    o.energy = 0.9;
    o.hydration = 0.9;
    o.health = 0.9;
    o.fear_level = 0.0;
    o.water_ticks = 0;
    o.journey = None;
    o.work = None;
    o.travel.set_mounted_vehicle(None);
    o.routine = Some(Routine {
        day: 5,
        group,
        season: 0,
        home: (100, 100),
        play: (103, 100),
        workshop: None,
        work_spot: None,
        gather: None,
        school: None,
        festival: None,
        centre: Some((104, 104)),
        water: None,
    });
    sim
}

#[test]
fn a_child_attends_the_local_school_and_stops_when_it_closes() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    let mut sim = village(Group::Child);
    let o = &mut sim.organisms[0];
    o.age = 400;
    o.max_age = 4000;
    o.home_x = 100.;
    o.home_y = 100.;
    let lid = o.lineage_id;
    sim.tribes.settle(lid.to_string(), [180, 100, 1]);
    for (id, x) in [(1, 180), (2, 110)] {
        let mut b = Building::new(id, BuildingKind::School, x, 100, Some(lid.to_string()), 0);
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    sim.tick_school_places();
    let plan = plan_routine(&sim, 0, 5);
    assert!(plan.school.is_some_and(|p| chebyshev(p, (110, 100)) <= 3));
    sim.organisms[0].routine = Some(plan);
    assert!(sim.routine_step(0).is_some_and(|s| s.action < 8));
    assert_eq!(
        crate::sim::people::working_day::local_school(&sim, 0),
        plan.school
    );
    sim.organisms[0].x = 70.;
    assert_eq!(crate::sim::people::working_day::local_school(&sim, 0), None);
    assert!(sim.routine_step(0).is_none());
    sim.organisms[0].x = 100.;
    sim.settlements.buildings_mut()[1].damage = 0.8;
    sim.tick_school_places();
    assert_eq!(sim.routine_post(0, Activity::School), None);
    assert!(sim.routine_step(0).is_none());
    assert_eq!(plan_routine(&sim, 0, 5).school, None);
}

#[test]
fn a_separated_child_does_not_start_a_game_out_in_the_wilderness() {
    let mut sim = village(Group::Child);
    sim.organisms[0].x = 136.;
    for phase in 180..240 {
        sim.tick_count = 5 * DAY_LENGTH + phase;
        assert!(sim.pastime(0).is_none());
    }
    sim.organisms[0].x = 115.;
    sim.organisms[0].routine.as_mut().unwrap().centre = Some((132, 100));
    let mut games = 0;
    for phase in 180..240 {
        sim.tick_count = 5 * DAY_LENGTH + phase;
        if let Some(game) = sim.pastime(0) {
            assert!(chebyshev(game.target, (100, 100)) <= PLAYGROUND_REACH);
            games += 1;
        }
    }
    assert!(games > 0);
}

#[test]
fn children_choose_a_local_evening_gathering_or_head_home() {
    let mut sim = village(Group::Child);
    let o = &mut sim.organisms[0];
    let r = o.routine.as_mut().unwrap();
    r.festival = Some((138, 100));
    r.gather = Some((109, 100));
    assert_eq!(o.post(Activity::Festival).unwrap().0, (109, 100));
    o.routine.as_mut().unwrap().festival = Some((106, 100));
    assert_eq!(o.post(Activity::Festival).unwrap().0, (106, 100));
    o.x = 136.;
    assert_eq!(o.post(Activity::Festival).unwrap().0, (100, 100));
    assert_eq!(o.post(Activity::Gather).unwrap().0, (100, 100));
    o.routine.as_mut().unwrap().group = Group::Worker;
    assert_eq!(o.post(Activity::Festival).unwrap().0, (106, 100));
}

#[test]
fn a_traveler_uses_local_ice_instead_of_crossing_the_map_for_water() {
    use crate::world::tiles::Tile;
    let mut sim = village(Group::Worker);
    let o = &mut sim.organisms[0];
    o.hydration = 0.5;
    o.water_memory.clear();
    o.routine.as_mut().unwrap().water = Some((61, 100));
    sim.grid.set(61, 100, Tile::Water);
    let fetch = |s: &Simulation| water_stop(s, &s.organisms[0], (100, 100)).map(|step| step.action);
    assert_eq!(fetch(&sim), None);
    sim.grid.set(106, 100, Tile::Ice);
    sim.grid.set(90, 100, Tile::Water);
    sim.organisms[0].water_memory.insert((90, 100), 1.);
    let dx = |s: &Simulation| crate::organism::organism::DIRECTIONS[fetch(s).unwrap()].0;
    assert_eq!(dx(&sim), 1);
    sim.organisms[0].route.borrow_mut().mark_blocked((106, 100));
    assert_eq!(dx(&sim), -1);
    sim.grid.set(90, 100, Tile::Grass);
    sim.organisms[0].routine.as_mut().unwrap().water = Some((90, 100));
    assert_eq!(fetch(&sim), None);
    sim.grid.set(100, 101, Tile::Ice);
    assert_eq!(fetch(&sim), Some(9));
}

#[test]
fn children_with_nothing_to_do_run_a_game_on_the_village_ground() {
    use crate::organism::mind::Purpose;
    let sim = village(Group::Child);
    let game = sim.pastime(0).expect("a child at play time finds a game");
    assert_eq!(game.purpose, Purpose::Play);
    assert!(GAMES.contains(&game.thought));
    assert!(chebyshev(game.target, (104, 104)) <= GAME_GROUND);
    assert!(Purpose::Play.is_leisure() && !Purpose::Play.fits_night());
}

#[test]
fn nobody_plays_hungry_or_in_a_storm() {
    let mut sim = village(Group::Child);
    sim.organisms[0].energy = 0.3;
    assert!(sim.pastime(0).is_none());
    sim.organisms[0].energy = 0.9;
    sim.nature.weather_mut().kind = 2;
    assert!(sim.pastime(0).is_none());
}

#[test]
fn a_worker_with_no_work_looks_round_the_village_and_one_with_work_does_not() {
    let mut sim = village(Group::Worker);
    let round = sim.pastime(0).expect("someone with no work goes looking");
    assert_eq!(round.thought, "seeing what needs doing in the village");
    assert!(chebyshev(round.target, (104, 104)) <= VILLAGE + 1);
    sim.organisms[0].routine.as_mut().unwrap().workshop = Some((110, 100));
    assert!(sim.pastime(0).is_none());
}

#[test]
fn an_elder_in_the_square_and_an_infant_are_at_ease_not_idle() {
    let mut sim = village(Group::Elder);
    sim.organisms[0].x = 104.0;
    sim.organisms[0].y = 104.0;
    assert_eq!(sim.at_ease(0), Some("sitting in the square"));
    sim.organisms[0].routine.as_mut().unwrap().group = Group::Infant;
    assert_eq!(sim.at_ease(0), Some("napping"));
    sim.organisms[0].routine.as_mut().unwrap().group = Group::Worker;
    sim.organisms[0].last_action = Some(28);
    assert_eq!(sim.at_ease(0), None);
}

#[test]
fn a_worker_with_the_days_work_done_rests_in_the_village_and_is_not_called_back() {
    let mut sim = village(Group::Worker);
    sim.organisms[0].routine.as_mut().unwrap().work_spot = Some((120, 100));
    sim.organisms[0].last_action = Some(3);
    let o = &sim.organisms[0];
    assert!(o.has_no_work(Activity::Work));
    assert_eq!(o.post(Activity::Work), Some(((104, 104), VILLAGE + 1)));
    assert_eq!(sim.at_ease(0), Some("resting, the day's work done"));
    let step = sim.routine_step(0).expect("a worker has a routine");
    assert_eq!(step.action, usize::MAX);
    sim.organisms[0].x = 80.0;
    let step = sim.routine_step(0).expect("a worker has a routine");
    assert!(step.action < 8, "someone far from the village walks back to it");
    assert_eq!(sim.at_ease(0), None);
}

#[test]
fn work_that_still_gives_something_goes_on_at_the_usual_spot() {
    use crate::organism::organism::Carried;
    let mut sim = village(Group::Worker);
    sim.organisms[0].routine.as_mut().unwrap().work_spot = Some((101, 100));
    sim.organisms[0].last_action = Some(28);
    let o = &sim.organisms[0];
    assert_eq!(o.work_in_hand(), Some(28));
    assert!(!o.has_no_work(Activity::Work));
    assert_eq!(o.post(Activity::Work), Some(((101, 100), AT_PLACE)));
    assert_eq!(sim.routine_step(0).map(|s| s.action), Some(28));

    let o = &mut sim.organisms[0];
    o.last_action = Some(27);
    o.belongings.set_wood(0);
    o.belongings.set_stone(200);
    assert!(
        o.room_for(Carried::Wood) > 0,
        "a heap of stone leaves room for wood"
    );
    assert_eq!(o.work_in_hand(), Some(27));
    o.belongings.set_wood(o.carry_max() as u8);
    assert_eq!(o.room_for(Carried::Wood), 0);
    assert_eq!(
        o.work_in_hand(),
        None,
        "felling with no room for wood is not work"
    );
    assert!(o.has_no_work(Activity::Work));
}

#[test]
fn a_rite_or_a_levy_is_not_work_to_go_on_with() {
    let mut sim = village(Group::Worker);
    for action in [204, 301, 464] {
        sim.organisms[0].last_action = Some(action);
        assert_eq!(sim.organisms[0].work_in_hand(), None, "action {action}");
        assert_ne!(sim.routine_step(0).map(|s| s.action), Some(usize::from(action)));
    }
}

#[test]
fn settled_people_are_rooted_and_a_band_without_a_town_is_not() {
    let mut sim = village(Group::Worker);
    assert!(sim.organisms[0].is_rooted());
    sim.organisms[0].routine.as_mut().unwrap().centre = None;
    assert!(!sim.organisms[0].is_rooted());
    sim.organisms[0].routine.as_mut().unwrap().group = Group::Child;
    assert!(sim.organisms[0].is_rooted());
}

#[test]
fn elders_sit_at_the_town_centre_by_day() {
    let r = routine(Group::Elder, 0);
    assert_eq!(r.activity_at(200), Activity::Sit);
    assert_eq!(r.place_of(Activity::Sit), Some((12, 12)));
}
