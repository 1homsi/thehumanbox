use super::*;
use crate::organism::animal::AnimalKind;
use crate::sim::simulation::Simulation;

/// One working adult on open grass at (100, 100), water to the east from x = 110.
fn shore() -> Simulation {
    let mut sim = Simulation::new(77);
    sim.organisms.truncate(1);
    sim.wildlife.clear_animals();
    for x in 80..=125 {
        for y in 80..=120 {
            sim.grid
                .set(x, y, if x >= 110 { Tile::Water } else { Tile::Sand });
        }
    }
    let o = &mut sim.organisms[0];
    o.alive = true;
    o.x = 100.0;
    o.y = 100.0;
    o.home_x = 100.0;
    o.home_y = 100.0;
    o.age = 2000;
    o.max_age = 4000;
    o.energy = 0.9;
    o.hydration = 0.9;
    o.health = 0.9;
    o.sleep_debt = 0.0;
    o.fear_level = 0.0;
    o.belongings.set_specialty(None);
    o.journey = None;
    o.wander_target = None;
    o.work = None;
    sim
}

fn morning(idx: usize) -> u64 {
    let base = 5 * DAY_LENGTH + (DAY_LENGTH as f32 * 0.15) as u64;
    base + ((idx as u64 + 30) % 60 + 60 - base % 60) % 60
}

#[test]
fn a_skilled_fisher_goes_to_the_shore_in_the_morning() {
    let mut sim = shore();
    sim.organisms[0].skills.set(Skill::Fishing, 0.7);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    let plan = sim.organisms[0].work.expect("set out to work");
    assert_eq!(plan.skill, Skill::Fishing);
    assert_eq!(plan.spot, (109, 100), "the spot is the shore tile nearest home");
    assert_eq!(sim.organisms[0].thought, "going fishing");
}

#[test]
fn redirection_skips_a_nearer_site_outside_the_workers_range() {
    let mut sim = shore();
    let rejected = (118, 100);
    for x in 110..=125 {
        for y in 90..=110 {
            sim.grid.set(x, y, Tile::Sand);
        }
    }
    sim.grid.set(121, 100, Tile::Grass);
    assert_eq!(
        spot_further_along(&sim, 0, Skill::Woodcutting, rejected, rejected, 3),
        None
    );
    sim.grid.set(114, 100, Tile::Grass);
    assert_eq!(
        spot_further_along(&sim, 0, Skill::Woodcutting, rejected, rejected, 3),
        Some((114, 100))
    );
}

#[test]
fn a_warning_redirects_the_worker_to_another_live_animal() {
    use crate::organism::animal::Animal;
    let mut sim = shore();
    sim.tick_count = morning(0);
    sim.wildlife
        .release(Animal::new(0, 102., 100., AnimalKind::Rabbit));
    sim.wildlife
        .release(Animal::new(1, 106., 100., AnimalKind::Rabbit));
    sim.organisms[0].skills.set(Skill::Hunting, 1.);
    sim.assign_daily_work(0);
    assert_eq!(sim.organisms[0].work.unwrap().spot, (102, 100));
    sim.organisms[0].danger_memory.insert((102, 100), 0.9);
    tend_daily_work(&mut sim, 0);
    assert_eq!(sim.organisms[0].work.unwrap().spot, (106, 100));
}

#[test]
fn fishing_changes_with_warnings_without_erasing_experience() {
    let mut sim = shore();
    sim.tick_count = morning(0);
    let home_shore = (109, 100);
    let o = &mut sim.organisms[0];
    o.skills.set(Skill::Fishing, 0.9);
    o.skills.note_spot(Skill::Fishing, home_shore, true);
    o.danger_memory.insert(home_shore, 0.9);
    sim.assign_daily_work(0);
    let first = sim.organisms[0].work.unwrap();
    assert_eq!(first.skill, Skill::Fishing);
    assert!(manhattan(first.spot, home_shore) >= 3);
    sim.organisms[0].danger_memory.insert(first.spot, 0.8);
    sim.tick_count += 1;
    sim.assign_daily_work(0);
    let second = sim.organisms[0].work.unwrap();
    assert_ne!(second.spot, first.spot);
    assert_ne!(second.spot, home_shore);
    sim.organisms[0].danger_memory.insert(home_shore, 0.1);
    sim.organisms[0].work = None;
    sim.tick_count = morning(0) + DAY_LENGTH;
    sim.assign_daily_work(0);
    assert_eq!(sim.organisms[0].work.unwrap().spot, home_shore);
}

#[test]
fn nobody_sets_out_at_night_or_while_hungry() {
    let mut sim = shore();
    sim.tick_count = 5 * DAY_LENGTH + (DAY_LENGTH as f32 * 0.8) as u64;
    sim.tick_count += (30 + 60 - sim.tick_count % 60) % 60;
    sim.assign_daily_work(0);
    assert!(sim.organisms[0].work.is_none());
    sim.tick_count = morning(0);
    sim.organisms[0].energy = 0.4;
    sim.assign_daily_work(0);
    assert!(sim.organisms[0].work.is_none());
}

#[test]
fn full_hands_end_the_stint_and_send_them_home() {
    let mut sim = shore();
    sim.organisms[0].x = 109.0;
    sim.organisms[0].work = Some(WorkPlan {
        skill: Skill::Fishing,
        spot: (109, 100),
        until: u64::MAX,
        harvest: false,
        misses: 0,
    });
    sim.organisms[0].belongings.set_food(FOOD_LOAD);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert!(sim.organisms[0].work.is_none());
    assert_eq!(sim.organisms[0].wander_target, Some((100, 100)));
}

#[test]
fn nobody_goes_out_for_what_their_hands_are_already_full_of() {
    let mut sim = shore();
    sim.organisms[0].skills.set(Skill::Fishing, 0.9);
    sim.organisms[0].belongings.set_food(FOOD_LOAD);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert!(
        sim.organisms[0]
            .work
            .is_none_or(|p| !matches!(p.skill, Skill::Fishing | Skill::Foraging | Skill::Hunting)),
        "went out for food with full hands"
    );
}

#[test]
fn hurt_at_work_they_swear_off_it_and_choose_other_work() {
    use crate::organism::organism::Harm;
    let mut sim = shore();
    sim.organisms[0].skills.set(Skill::Fishing, 0.7);
    sim.organisms[0].work = Some(WorkPlan {
        skill: Skill::Fishing,
        spot: (109, 100),
        until: u64::MAX,
        harvest: false,
        misses: 0,
    });
    sim.organisms[0].mark_harm(Harm::Drowning, 50);
    assert!(
        sim.organisms[0].work.is_none(),
        "kept working after nearly drowning"
    );
    assert!(sim.organisms[0].skills.feeling(Skill::Fishing) <= crate::organism::skills::DREAD);
    assert!(sim.organisms[0]
        .life_log
        .iter()
        .any(|e| e.text == "swore off fishing after nearly drowning"));
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert!(
        sim.organisms[0].work.is_none_or(|p| p.skill != Skill::Fishing),
        "went fishing again the next morning"
    );
}

fn teen_of(sim: &Simulation, id: &str, parent: &str) -> crate::organism::organism::Organism {
    let mut teen = crate::organism::organism::Organism::new(
        id,
        "Teen".into(),
        102.0,
        101.0,
        1,
        parent.into(),
        sim.organisms[0].lineage_id,
        4000,
        Default::default(),
    );
    teen.age = 1200;
    teen.energy = 0.9;
    teen.hydration = 0.9;
    teen
}

#[test]
fn a_skilled_fisher_takes_on_a_teen_of_the_tribe_drawn_to_the_work() {
    let mut sim = shore();
    let keen = (0..200)
        .map(|n| format!("teen{n}"))
        .find(|id| liking(id, Skill::Fishing) >= DRAWN_TO)
        .expect("some id likes fishing");
    let cool = (0..200)
        .map(|n| format!("teen{n}"))
        .find(|id| liking(id, Skill::Fishing) < 0.3)
        .expect("some id does not");
    let (keen_teen, cool_teen) = (
        teen_of(&sim, &keen, "elsewhere"),
        teen_of(&sim, &cool, "elsewhere"),
    );
    sim.organisms.push(keen_teen);
    sim.organisms.push(cool_teen);
    assert_eq!(sim.organisms[1].age_stage(), AgeStage::Teen);
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert!(sim.organisms[0].work.is_some_and(|p| p.skill == Skill::Fishing));
    assert!(sim.organisms[1].thought.ends_with("to learn fishing"));
    assert!(sim.organisms[1]
        .life_log
        .iter()
        .any(|e| e.text.starts_with("went to learn from") && e.text.ends_with("a skilled fisher")));
    assert!(
        sim.organisms[2].wander_target.is_none(),
        "a teen not drawn to it stayed"
    );

    // Another day at it, having learned nothing yet: the line is not told twice.
    sim.organisms[1].wander_target = None;
    sim.organisms[0].work = None;
    sim.tick_count = morning(0) + DAY_LENGTH;
    sim.assign_daily_work(0);
    let told = sim.organisms[1]
        .life_log
        .iter()
        .filter(|e| e.text.starts_with("went to learn from"))
        .count();
    assert_eq!(told, 1);
}

#[test]
fn a_teen_with_a_handy_parent_learns_at_home_not_from_a_stranger() {
    let mut sim = shore();
    let keen = (0..200)
        .map(|n| format!("teen{n}"))
        .find(|id| liking(id, Skill::Fishing) >= DRAWN_TO)
        .expect("some id likes fishing");
    let mut parent = teen_of(&sim, "parent", "grandparent");
    parent.age = 3000;
    parent.x = 60.0;
    parent.skills.set(Skill::Fishing, 0.5);
    sim.organisms.push(parent);
    let teen = teen_of(&sim, &keen, "parent");
    sim.organisms.push(teen);
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert!(sim.organisms[2].wander_target.is_none());
}

#[test]
fn a_parent_going_fishing_takes_the_children_along_to_learn() {
    let mut sim = shore();
    let mut child = crate::organism::organism::Organism::new(
        "kid",
        "Kid".into(),
        101.0,
        100.0,
        1,
        sim.organisms[0].id.to_string(),
        sim.organisms[0].lineage_id,
        4000,
        Default::default(),
    );
    child.age = 900;
    child.energy = 0.9;
    child.hydration = 0.9;
    sim.organisms.push(child);
    assert_eq!(sim.organisms[1].age_stage(), AgeStage::Child);
    sim.organisms[0].skills.set(Skill::Fishing, 0.7);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert!(sim.organisms[0].work.is_some());
    let target = sim.organisms[1].wander_target.expect("the child came along");
    assert!(manhattan(target, (109, 100)) <= 2, "{target:?}");
    assert!(sim.organisms[1].thought.starts_with("following"));
    assert!(sim.organisms[1].thought.ends_with("to learn fishing"));
}

#[test]
fn a_ripe_field_calls_someone_out_to_bring_it_in() {
    use crate::sim::farming::agriculture::{CropKind, Farm};
    let mut sim = shore();
    let lineage = sim.organisms[0].lineage_id;
    sim.tick_count = morning(0);
    sim.farming.open_plot(Farm {
        id: 1,
        x: 96,
        y: 100,
        owner_lineage: lineage.to_string(),
        crop: CropKind::Wheat,
        planted_tick: 0,
        ready_tick: 1,
        harvested: false,
        prepared: true,
        season_timed: false,
        withered: false,
    });
    sim.assign_daily_work(0);
    let plan = sim.organisms[0].work.expect("set out to work");
    assert_eq!(plan.skill, Skill::Farming);
    assert!(plan.harvest);
    assert_eq!(plan.spot, (96, 100));
    assert_eq!(plan.action(), (35, "harvesting the field"));
}

#[test]
fn a_field_that_ripens_while_tended_is_brought_in_straight_away() {
    use crate::sim::farming::agriculture::{CropKind, Farm};
    let mut sim = shore();
    let lineage = sim.organisms[0].lineage_id;
    sim.tick_count = morning(0);
    sim.farming.open_plot(Farm {
        id: 1,
        x: 96,
        y: 100,
        owner_lineage: lineage.to_string(),
        crop: CropKind::Wheat,
        planted_tick: 0,
        ready_tick: sim.tick_count + 5,
        harvested: false,
        prepared: true,
        season_timed: false,
        withered: false,
    });
    sim.organisms[0].skills.set(Skill::Farming, 0.8);
    sim.assign_daily_work(0);
    let plan = sim.organisms[0].work.expect("out tending the field");
    assert_eq!(plan.skill, Skill::Farming);
    assert!(!plan.harvest);
    // Off the hourly check-in, a few ticks after it ripened.
    sim.tick_count += 7;
    sim.assign_daily_work(0);
    assert!(sim.organisms[0].work.is_some_and(|p| p.harvest));
}

#[test]
fn food_in_hand_does_not_keep_a_farmer_from_a_ripe_field() {
    use crate::sim::farming::agriculture::{CropKind, Farm};
    let mut sim = shore();
    let lineage = sim.organisms[0].lineage_id;
    sim.organisms[0].belongings.set_food(255);
    sim.organisms[0].skills.set(Skill::Farming, 0.8);
    sim.tick_count = morning(0);
    sim.farming.open_plot(Farm {
        id: 1,
        x: 96,
        y: 100,
        owner_lineage: lineage.to_string(),
        crop: CropKind::Wheat,
        planted_tick: 0,
        ready_tick: 1,
        harvested: false,
        prepared: true,
        season_timed: false,
        withered: false,
    });
    sim.assign_daily_work(0);
    let plan = sim.organisms[0].work.expect("set out to work");
    assert_eq!(plan.skill, Skill::Farming);
    assert!(plan.harvest);
}

#[test]
fn a_spot_that_stops_giving_is_forgotten_however_sure_they_were() {
    let mut sim = shore();
    sim.organisms[0].x = 109.0;
    for _ in 0..10 {
        sim.organisms[0]
            .skills
            .note_spot(Skill::Fishing, (109, 100), true);
    }
    assert!(sim.organisms[0]
        .skills
        .good_spot(Skill::Fishing)
        .is_some_and(|(_, sure)| sure > 0.8));
    sim.organisms[0].work = Some(WorkPlan {
        skill: Skill::Fishing,
        spot: (109, 100),
        until: u64::MAX,
        harvest: false,
        misses: 0,
    });
    for _ in 0..MISSES_BEFORE_MOVING {
        crate::sim::people::daily_work::note_work_outcome(&mut sim, 0, Skill::Fishing, false);
    }
    assert_eq!(sim.organisms[0].skills.good_spot(Skill::Fishing), None);
}

#[test]
fn empty_tries_move_a_fisher_along_the_shore_and_a_good_catch_is_remembered() {
    let mut sim = shore();
    sim.organisms[0].x = 109.0;
    sim.organisms[0].work = Some(WorkPlan {
        skill: Skill::Fishing,
        spot: (109, 100),
        until: u64::MAX,
        harvest: false,
        misses: 0,
    });
    for _ in 0..MISSES_BEFORE_MOVING {
        crate::sim::people::daily_work::note_work_outcome(&mut sim, 0, Skill::Fishing, false);
    }
    let plan = sim.organisms[0].work.expect("still fishing, elsewhere");
    assert!(
        manhattan(plan.spot, (109, 100)) >= 4,
        "moved along to {:?}",
        plan.spot
    );
    assert_eq!(sim.organisms[0].thought, "nothing here; trying further along");
    // A catch at the new place is remembered, and next morning they go back.
    sim.organisms[0].x = plan.spot.0 as f32;
    sim.organisms[0].y = plan.spot.1 as f32;
    for _ in 0..3 {
        crate::sim::people::daily_work::note_work_outcome(&mut sim, 0, Skill::Fishing, true);
    }
    assert_eq!(
        sim.organisms[0].skills.good_spot(Skill::Fishing).map(|(p, _)| p),
        Some(plan.spot)
    );
    sim.organisms[0].work = None;
    sim.organisms[0].x = 100.0;
    sim.organisms[0].y = 100.0;
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    sim.tick_count = morning(0);
    sim.assign_daily_work(0);
    assert_eq!(sim.organisms[0].work.map(|p| p.spot), Some(plan.spot));
    assert_eq!(sim.organisms[0].thought, "going back to my fishing spot");
}
