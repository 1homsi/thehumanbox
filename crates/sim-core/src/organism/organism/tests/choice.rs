//! Choosing an action: survival filters, directives, ties and wander targets.

use super::*;

#[test]
fn choice_uses_experience_from_a_similar_situation() {
    let mut rng = StdRng::seed_from_u64(0);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = learning_test_org(0.5, 0.5, 0.5, 0.5);
    org.x = 50.0;
    org.y = 50.0;
    org.energy = 0.8;
    org.hydration = 0.8;
    org.health = 0.9;
    org.age = 1500;
    let original = "000000000000000000000";
    let similar = "000000010000000000000";
    for _ in 0..30 {
        org.learn_transition(original, 24, 1.0, "missing", None, Some(true), false);
    }
    assert!(!org.q_table.contains_key(similar));
    let (chosen, _) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        similar,
        &[12, 24],
    );
    assert_eq!(chosen, 24);

    // Direct experience in this particular situation overrides the prior.
    org.q_table.insert(similar.into(), vec![(12, 2.0), (24, -1.0)]);
    let (chosen, _) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        similar,
        &[12, 24],
    );
    assert_eq!(chosen, 12);
}

#[test]
fn transferred_experience_keeps_novelty_and_limits_optimism() {
    let novelty = 0.01;
    let score = crate::organism::choose_action::transferred_action_score;
    assert_eq!(score(0.0, novelty), novelty);
    assert!(score(0.1, novelty) > novelty);
    assert!(score(100.0, novelty) <= novelty * 1.5 + f32::EPSILON);
    assert!(score(-0.1, novelty) < 0.0);
}

#[test]
fn hungry_organism_filters_learned_choice_to_survival_actions() {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = Organism::new(
        "id",
        "Hungry".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.32;
    org.hydration = 0.80;
    org.q_table
        .insert("state".into(), vec![(3000, 9.0), (1140, 0.4), (0, 0.2)]);

    let (action, _) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1140, 3000],
    );

    assert_eq!(action, 1140);
}

#[test]
fn injured_organism_filters_learned_choice_to_recovery_actions() {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Grass);
        }
    }
    let mut org = Organism::new(
        "id",
        "Injured".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.80;
    org.hydration = 0.80;
    org.health = 0.42;
    org.q_table
        .insert("state".into(), vec![(3000, 9.0), (17, 0.4), (0, 0.2)]);

    let (action, _) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 17, 3000],
    );

    assert_eq!(action, 17);
}

#[test]
fn active_directive_does_not_override_stronger_learned_choice() {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = Organism::new(
        "id",
        "SelfDirected".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.80;
    org.hydration = 0.80;
    org.health = 0.90;
    org.age = 1500;
    org.directive = "hunt".to_string();
    org.directive_until = 1_000;
    org.q_table.insert("state".into(), vec![(24, 5.0), (12, 0.1)]);

    let (action, _) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[12, 24],
    );

    assert_eq!(action, 24);
}

#[test]
fn active_directive_biases_tie_without_forcing_action() {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = Organism::new(
        "id",
        "Influenced".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.80;
    org.hydration = 0.80;
    org.health = 0.90;
    org.age = 1500;
    org.directive = "trade".to_string();
    org.directive_until = 1_000;
    org.q_table.insert("state".into(), vec![(13, 0.0), (24, 0.0)]);

    let (action, _) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[13, 24],
    );

    assert_eq!(action, 13);
}

#[test]
fn equal_q_actions_do_not_always_choose_the_highest_id() {
    let mut chosen = crate::hashing::FxHashSet::default();
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    for seed in 0..32 {
        let mut rng = StdRng::seed_from_u64(seed);
        let traits = Traits::random(&mut rng);
        let mut org = Organism::new(
            format!("id-{seed}"),
            "Tied".into(),
            50.0,
            50.0,
            0,
            "".into(),
            "lin",
            5000,
            traits,
        );
        org.energy = 0.80;
        org.hydration = 0.80;
        org.health = 0.90;
        org.age = 1500;
        org.q_table.insert("state".into(), vec![(3000, 1.0), (3001, 1.0)]);

        let (action, _) = org.choose_action(
            &grid,
            &BuildingList::new(),
            100,
            0.0,
            &[],
            false,
            0,
            &mut rng,
            false,
            "state",
            &[3000, 3001],
        );
        if matches!(action, 3000 | 3001) {
            chosen.insert(action);
        }
    }

    assert_eq!(
        chosen.len(),
        2,
        "seeded tie-breaking should reach both equal actions"
    );
}

#[test]
fn untried_actions_are_not_ranked_by_numeric_id() {
    let mut chosen = crate::hashing::FxHashSet::default();
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    for seed in 0..64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut traits = Traits::random(&mut rng);
        traits.curiosity = 0.5;
        let mut org = Organism::new(
            format!("id-{seed}"),
            "Unbiased".into(),
            50.0,
            50.0,
            0,
            "".into(),
            "lin",
            5000,
            traits,
        );
        org.energy = 0.80;
        org.hydration = 0.80;
        org.health = 0.90;
        org.age = 1500;

        let (action, _) = org.choose_action(
            &grid,
            &BuildingList::new(),
            100,
            0.0,
            &[],
            false,
            0,
            &mut rng,
            false,
            "state",
            &[24, 3001],
        );
        if matches!(action, 24 | 3001) {
            chosen.insert(action);
        }
    }

    assert_eq!(
        chosen.len(),
        2,
        "cold-start selection should not privilege the higher action id"
    );
}

#[test]
fn serialized_learning_summary_reports_experience() {
    let mut org = learning_test_org(0.5, 0.9, 0.5, 0.5);
    org.learn("foraging", 8, 0.2, "next");
    org.learn("foraging", 9, -0.1, "next");

    let learning = org.to_json().learning.expect("learning summary");
    assert!(learning.states >= 2);
    assert!(learning.tried_actions >= 3);
    assert!(learning.promising_states >= 1);
    assert!(learning.confidence > 0.0);
}

#[test]
fn wander_target_does_not_override_stronger_learned_choice() {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = Organism::new(
        "id",
        "SelfDirectedWanderer".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.80;
    org.hydration = 0.80;
    org.health = 0.90;
    org.age = 1500;
    org.wander_target = Some((80, 50));
    org.q_table.insert("state".into(), vec![(3, 0.1), (24, 5.0)]);

    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[3, 24],
    );

    assert_eq!(action, 24);
    assert_ne!(thought.as_deref(), Some("wandering"));
}

#[test]
fn wander_target_biases_tie_without_forcing_action() {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = Organism::new(
        "id",
        "SuggestibleWanderer".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.80;
    org.hydration = 0.80;
    org.health = 0.90;
    org.age = 1500;
    org.wander_target = Some((80, 50));
    org.q_table.insert("state".into(), vec![(3, 0.0), (24, 0.0)]);

    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[3, 24],
    );

    assert_eq!(action, 3);
    assert_eq!(thought.as_deref(), Some("wandering"));
}

#[test]
fn at_night_a_person_walks_home_and_sleeps_there_not_in_any_shelter() {
    let mut rng = StdRng::seed_from_u64(3);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = Organism::new(
        "id",
        "Homeward".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        9000,
        traits,
    );
    org.energy = 0.8;
    org.hydration = 0.8;
    org.health = 0.9;
    org.age = 1500;
    org.sleep_debt = 0.4;
    org.home_x = 40.0;
    org.home_y = 50.0;
    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        true,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7, 17],
    );
    assert_ne!(action, 17, "not resting where it stands");
    assert_eq!(thought.as_deref(), Some("going home for the night"));

    // At the door it sleeps.
    org.x = 40.0;
    org.y = 50.0;
    let mut slept = false;
    for _ in 0..20 {
        let (a, t) = org.choose_action(
            &grid,
            &BuildingList::new(),
            100,
            0.0,
            &[],
            true,
            0,
            &mut rng,
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 17],
        );
        if a == 17 && t.as_deref() == Some("sleeping at home") {
            slept = true;
            break;
        }
    }
    assert!(slept, "the person sleeps at home once there");
}

fn parched_at(tiles: &[((i32, i32), Tile)], hydration: f32) -> (Organism, WorldGrid) {
    let mut rng = StdRng::seed_from_u64(5);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    for &((x, y), t) in tiles {
        grid.set(x, y, t);
    }
    let mut org = Organism::new("dry", "Dry".into(), 50.0, 50.0, 0, "".into(), "lin", 5000, traits);
    org.energy = 0.8;
    org.hydration = hydration;
    (org, grid)
}

#[test]
fn someone_thirsty_beside_a_frozen_lake_breaks_the_ice_to_drink() {
    let (org, grid) = parched_at(&[((51, 50), Tile::Ice)], 0.25);
    let mut rng = StdRng::seed_from_u64(0);
    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7, 9],
    );
    assert_eq!(action, 9);
    assert_eq!(thought.as_deref(), Some("breaking the ice to drink"));
}

#[test]
fn only_someone_parched_cuts_through_the_houses_between_them_and_water() {
    // Houses built all the way round, with water just beyond.
    let mut tiles: Vec<((i32, i32), Tile)> = (-1i32..=1)
        .flat_map(|dx| (-1i32..=1).map(move |dy| (dx, dy)))
        .filter(|&d| d != (0, 0))
        .map(|(dx, dy)| ((50 + dx, 50 + dy), Tile::Hut))
        .collect();
    tiles.extend((40..=60).map(|x| ((x, 53), Tile::Water)));
    let (parched, grid) = parched_at(&tiles, 0.2);
    let step = parched.toward((50, 53), &grid);
    assert_eq!(
        crate::organism::organism::DIRECTIONS[step].1,
        1,
        "steps toward the water"
    );
    // Someone only thirsty is still held by the houses: no step leads through.
    let (thirsty, grid) = parched_at(&tiles, 0.5);
    let step = thirsty.toward((50, 53), &grid);
    assert_ne!(crate::organism::organism::DIRECTIONS[step], (0, 1));
}

#[test]
fn thirsty_with_frozen_water_nearer_than_open_water_heads_for_the_ice() {
    // Open water 23 tiles south, a frozen patch 18 tiles away to the south-east. Both are in reach
    // at this thirst, and the nearer one is the goal from every tile on the way.
    let (org, grid) = parched_at(&[((50, 73), Tile::Water), ((62, 56), Tile::Ice)], 0.19);
    let mut rng = StdRng::seed_from_u64(0);
    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7],
    );
    assert_eq!(thought.as_deref(), Some("heading for the frozen water"));
    assert!(
        crate::organism::organism::DIRECTIONS[action].0 > 0,
        "steps east toward the ice"
    );
}

#[test]
fn someone_dying_of_thirst_keeps_the_walk_to_water_in_view() {
    let (mut org, _grid) = parched_at(&[], 0.2);
    org.think("moving to water", 100);
    // Teaching and mourning think on the same tick; the bubble keeps the need.
    org.think("teaching Neni", 101);
    assert_eq!(org.thought, "moving to water");
    org.think("dying", 102);
    assert_eq!(org.thought, "dying", "death is always shown");
    // Once the thirst is gone, other thoughts show again.
    let (mut watered, _grid) = parched_at(&[], 0.9);
    watered.think("moving to water", 100);
    watered.think("teaching Neni", 101);
    assert_eq!(watered.thought, "teaching Neni");
}

#[test]
fn hunger_keeps_the_walk_to_food_in_view_up_to_the_food_branch_threshold() {
    // The food branch of the choice of action runs below 0.42 energy; the thought must hold there too.
    let (mut org, _grid) = parched_at(&[], 0.9);
    org.energy = 0.40;
    org.think("moving to food", 100);
    org.think("teaching Neni", 101);
    assert_eq!(org.thought, "moving to food");
}

#[test]
fn a_reflection_does_not_replace_the_walk_to_water() {
    let (mut org, _grid) = parched_at(&[], 0.2);
    org.energy = 0.9;
    org.think("moving to water", 100);
    org.reflect_internally(101);
    assert_eq!(org.thought, "moving to water");
}

#[test]
fn a_need_eased_gives_way_even_while_another_need_is_urgent() {
    // Thirst has eased but hunger is urgent: the old walk to water no longer holds the bubble.
    let (mut org, _grid) = parched_at(&[], 0.9);
    org.energy = 0.2;
    org.think("moving to water", 100);
    org.think("teaching Neni", 101);
    assert_eq!(org.thought, "teaching Neni");
    // A thought that only mentions water is not a walk to it.
    let (mut thirsty, _grid) = parched_at(&[], 0.2);
    thirsty.think("sitting by the water", 100);
    thirsty.think("teaching Neni", 101);
    assert_eq!(thirsty.thought, "teaching Neni");
}

fn worker_on_sand(name: &str) -> (Organism, WorldGrid, StdRng) {
    let mut rng = StdRng::seed_from_u64(0);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    // A pool close by, so fishing is a choice they can make here.
    grid.set(52, 52, Tile::Water);
    let mut org = Organism::new("id", name.into(), 50.0, 50.0, 0, "".into(), "lin", 5000, traits);
    org.energy = 0.80;
    org.hydration = 0.95;
    org.health = 0.90;
    org.age = 1500;
    (org, grid, rng)
}

fn learned_pick(org: &Organism, grid: &WorldGrid, rng: &mut StdRng, available: &[usize]) -> usize {
    org.choose_action(
        grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        rng,
        false,
        "state",
        available,
    )
    .0
}

#[test]
fn dreaded_work_loses_a_close_learned_choice() {
    use crate::organism::skills::{Skill, DREAD};
    let (mut org, grid, mut rng) = worker_on_sand("Wary");
    // Fishing (28) has served a little better than resting (17) here.
    org.q_table.insert("state".into(), vec![(28, 0.30), (17, 0.27)]);
    assert_eq!(learned_pick(&org, &grid, &mut rng, &[17, 28]), 28);

    org.skills.set_feeling(Skill::Fishing, DREAD);
    assert_eq!(learned_pick(&org, &grid, &mut rng, &[17, 28]), 17);
}

#[test]
fn liked_work_wins_a_near_tie_but_not_a_clear_loss() {
    use crate::organism::skills::{Skill, LIKING_CAP};
    let (mut org, grid, mut rng) = worker_on_sand("Keen");
    org.skills.set_feeling(Skill::Fishing, LIKING_CAP);
    org.q_table.insert("state".into(), vec![(28, 0.28), (17, 0.30)]);
    assert_eq!(learned_pick(&org, &grid, &mut rng, &[17, 28]), 28);

    org.q_table.insert("state".into(), vec![(28, 0.28), (17, 0.50)]);
    assert_eq!(learned_pick(&org, &grid, &mut rng, &[17, 28]), 17);
}

#[test]
fn passing_over_food_across_the_water_they_go_for_food_they_can_reach() {
    let mut rng = StdRng::seed_from_u64(9);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    // Close food across the water to the south, farther food on dry land to the west.
    for (dx, dy) in [(-1, 1), (1, 1), (1, -1), (1, 0), (0, -1)] {
        grid.set(50 + dx, 50 + dy, Tile::Rock);
    }
    grid.set(50, 51, Tile::Water);
    grid.set(50, 52, Tile::Food);
    grid.set(45, 50, Tile::Food);
    let mut org = Organism::new(
        "weak",
        "Weak".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.3;
    org.hydration = 0.9;
    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7, 8],
    );
    assert_eq!(thought.as_deref(), Some("moving to food"));
    assert!(action < 8);
    assert!(
        crate::organism::organism::DIRECTIONS[action].0 < 0,
        "heads west to the reachable food"
    );
}

#[test]
fn someone_too_weak_to_swim_does_not_wade_toward_food_across_the_water() {
    let mut rng = StdRng::seed_from_u64(9);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    // Rock on three sides; the only way toward the food is through the water.
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (1, 1)] {
        grid.set(50 + dx, 50 + dy, Tile::Rock);
    }
    grid.set(50, 51, Tile::Water);
    grid.set(50, 52, Tile::Water);
    grid.set(50, 53, Tile::Food);
    let mut org = Organism::new(
        "weak",
        "Weak".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.3;
    org.hydration = 0.9;
    // Asked again and again: a crossing planned on the way to rejecting the
    // food must not be taken up the next time.
    for tick in 100..104 {
        let (action, thought) = org.choose_action(
            &grid,
            &BuildingList::new(),
            tick,
            0.0,
            &[],
            false,
            0,
            &mut rng,
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8],
        );
        if action < 8 {
            let (dx, dy) = crate::organism::organism::DIRECTIONS[action];
            assert_ne!(grid.get(50 + dx, 50 + dy), Tile::Water, "waded in ({thought:?})");
        }
    }
}

#[test]
fn someone_who_saw_a_burning_flees_a_fire_even_at_night() {
    use crate::organism::lessons::Lesson;
    let mut rng = StdRng::seed_from_u64(13);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    grid.set(52, 50, Tile::Fire);
    let mut org = Organism::new(
        "wary",
        "Wary".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.9;
    org.hydration = 0.9;
    org.traits.fear = 0.0;
    org.knowledge.lessons_mut().learn(Lesson::Fire, 1.0);
    let (action, thought) = org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        true,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7],
    );
    assert_eq!(thought.as_deref(), Some("heat dangerous"));
    assert!(
        crate::organism::organism::DIRECTIONS[action].0 < 0,
        "steps away from the fire"
    );
}

fn hungry_with_nothing_known(tile_here: Tile, grass_at: Option<(i32, i32)>) -> (usize, Option<String>) {
    let mut rng = StdRng::seed_from_u64(11);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Sand);
        }
    }
    grid.set(50, 50, tile_here);
    if let Some((x, y)) = grass_at {
        grid.set(x, y, Tile::Grass);
    }
    let mut org = Organism::new(
        "hungry",
        "Hungry".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.3;
    org.hydration = 0.9;
    org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 32],
    )
}

#[test]
fn an_exhausted_forager_stops_chasing_distant_memories_for_local_roots() {
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut o = Organism::new(
        "forager",
        "Ada".into(),
        50.,
        50.,
        0,
        String::new(),
        "oak",
        5000,
        Traits::default(),
    );
    o.energy = 0.09;
    o.hydration = 0.85;
    o.food_memory.insert((90, 50), 1.);
    let choose = |o: &Organism, g: &WorldGrid| {
        o.choose_action(
            g,
            &BuildingList::new(),
            100,
            0.,
            &[],
            false,
            0,
            &mut StdRng::seed_from_u64(11),
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 32],
        )
    };
    grid.set(49, 50, Tile::Grass);
    let (dir, thought) = choose(&o, &grid);
    assert_eq!(thought.as_deref(), Some("looking for roots"));
    assert_eq!(crate::organism::organism::DIRECTIONS[dir], (-1, 0));
    o.danger_memory.insert((49, 50), 0.9);
    assert_ne!(choose(&o, &grid).1.as_deref(), Some("looking for roots"));
    o.danger_memory.clear();
    grid.set(50, 50, Tile::Grass);
    assert_eq!(choose(&o, &grid).0, 32);
    o.energy = 0.3;
    assert_eq!(choose(&o, &grid).1.as_deref(), Some("moving to known food"));
    o.energy = 0.09;
    o.give_tool("winter_provisions");
    assert_eq!(choose(&o, &grid).1.as_deref(), Some("moving to known food"));
    o.belongings.tools_mut().clear();
    grid.set(52, 50, Tile::Food);
    assert_eq!(choose(&o, &grid).1.as_deref(), Some("moving to food"));
    o.hydration = 0.1;
    grid.set(50, 51, Tile::Water);
    assert_eq!(choose(&o, &grid).0, 9);
}

#[test]
fn sick_residents_seek_food_and_water_before_resuming_isolation() {
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    let person = |id: &str, x| {
        Organism::new(
            id,
            id.into(),
            x,
            50.,
            0,
            String::new(),
            "oak",
            5000,
            Traits::default(),
        )
    };
    let mut patient = person("Ada", 50.);
    patient.sickness.set_infection(0.6);
    patient.energy = 0.12;
    patient.hydration = 0.8;
    let family = [person("Bo", 49.), person("Cy", 51.)];
    let choose = |o: &Organism, g: &WorldGrid| {
        o.choose_action(
            g,
            &BuildingList::new(),
            100,
            0.,
            &family,
            false,
            0,
            &mut StdRng::seed_from_u64(17),
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 32],
        )
    };
    assert_eq!(choose(&patient, &grid).0, 32);
    grid.set(52, 50, Tile::Food);
    assert_eq!(choose(&patient, &grid).1.as_deref(), Some("moving to food"));
    patient.energy = 0.8;
    patient.hydration = 0.1;
    grid.set(50, 49, Tile::Water);
    assert_eq!(choose(&patient, &grid).0, 9);
    patient.hydration = 0.8;
    let (dir, thought) = choose(&patient, &grid);
    assert_eq!(thought.as_deref(), Some("isolating (sick)"));
    assert_eq!(crate::organism::organism::DIRECTIONS[dir], (0, 1));
    patient.danger_memory.insert((50, 51), 0.9);
    assert_ne!(choose(&patient, &grid).1.as_deref(), Some("isolating (sick)"));
    patient.danger_memory.clear();
    grid.set(50, 51, Tile::Fire);
    assert_ne!(choose(&patient, &grid).1.as_deref(), Some("isolating (sick)"));
}

#[test]
fn hungry_foragers_pass_over_spent_trails_without_erasing_other_peoples_clues() {
    use crate::world::grid::TrailKind;
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    let mut o = Organism::new(
        "a",
        "Ada".into(),
        50.,
        50.,
        0,
        String::new(),
        "oak",
        5000,
        Traits::default(),
    );
    o.energy = 0.3;
    o.hydration = 0.9;
    let choose = |o: &Organism, g: &WorldGrid| {
        o.choose_action(
            g,
            &BuildingList::new(),
            100,
            0.,
            &[],
            false,
            0,
            &mut StdRng::seed_from_u64(11),
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 32],
        )
    };
    grid.leave_trail(50, 50, TrailKind::Food, 2.);
    grid.leave_trail(51, 50, TrailKind::Food, 2.);
    assert_eq!(choose(&o, &grid).0, 32);
    assert_eq!(grid.trail_at(50, 50, TrailKind::Food), 2.);
    grid.leave_trail(60, 50, TrailKind::Food, 1.);
    grid.leave_trail(39, 50, TrailKind::Food, 1.5);
    o.danger_memory.insert((39, 50), 0.9);
    let (dir, thought) = choose(&o, &grid);
    assert_eq!(thought.as_deref(), Some("following food trail"));
    assert_eq!(crate::organism::organism::DIRECTIONS[dir].0, 1);
    o.route.borrow_mut().mark_blocked((60, 50));
    assert_eq!(choose(&o, &grid).0, 32);
    grid.set(51, 50, Tile::Food);
    assert_eq!(choose(&o, &grid).1.as_deref(), Some("moving to food"));
}

#[test]
fn a_blocked_food_memory_does_not_hide_the_next_safe_patch() {
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    let mut o = Organism::new(
        "forager",
        "Ada".into(),
        50.,
        50.,
        0,
        String::new(),
        "oak",
        5000,
        Traits::default(),
    );
    o.energy = 0.3;
    o.hydration = 0.9;
    let choose = |o: &Organism| {
        o.choose_action(
            &grid,
            &BuildingList::new(),
            100,
            0.,
            &[],
            false,
            0,
            &mut StdRng::seed_from_u64(11),
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 32],
        )
    };
    o.food_memory.insert((38, 50), 1.);
    o.food_memory.insert((63, 50), 0.6);
    o.route.borrow_mut().mark_blocked((38, 50));
    let (dir, thought) = choose(&o);
    assert_eq!(thought.as_deref(), Some("moving to known food"));
    assert_eq!(crate::organism::organism::DIRECTIONS[dir].0, 1);
    o.danger_memory.insert((63, 50), 0.9);
    assert_eq!(choose(&o).0, 32);
    assert_eq!(o.food_memory.len(), 2);
    for _ in 0..60 {
        o.route.borrow_mut().decay_blocked();
    }
    let (dir, thought) = choose(&o);
    assert_eq!(thought.as_deref(), Some("moving to known food"));
    assert_eq!(crate::organism::organism::DIRECTIONS[dir].0, -1);
}

#[test]
fn someone_hungry_with_no_food_known_digs_for_roots_in_the_grass() {
    let (action, thought) = hungry_with_nothing_known(Tile::Grass, None);
    assert_eq!(action, 32);
    assert_eq!(thought.as_deref(), Some("digging for roots"));
}

#[test]
fn off_the_grass_they_walk_to_the_nearest_green_ground_for_roots() {
    let (action, thought) = hungry_with_nothing_known(Tile::Sand, Some((53, 50)));
    assert_eq!(thought.as_deref(), Some("looking for roots"));
    assert!(action < 8);
    assert_eq!(
        crate::organism::organism::DIRECTIONS[action].0,
        1,
        "toward the grass to the east"
    );
}

fn fire_beside_remembered_food(energy: f32) -> (usize, Option<String>) {
    let mut rng = StdRng::seed_from_u64(17);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    grid.set(52, 50, Tile::Fire);
    let mut org = Organism::new(
        "starving",
        "Starving".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = energy;
    org.hydration = 0.9;
    org.traits.fear = 0.0;
    org.food_memory.insert((54, 50), 0.9);
    org.choose_action(
        &grid,
        &BuildingList::new(),
        100,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "state",
        &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    )
}

#[test]
fn hungry_someone_goes_on_to_food_beside_a_fire_instead_of_stepping_back() {
    let (action, thought) = fire_beside_remembered_food(0.3);
    assert_eq!(thought.as_deref(), Some("moving to known food"));
    assert!(
        crate::organism::organism::DIRECTIONS[action].0 > 0,
        "turned back from the food for the fire"
    );
}

#[test]
fn someone_not_hungry_still_keeps_their_distance_from_a_fire() {
    let (action, thought) = fire_beside_remembered_food(0.6);
    assert_eq!(thought.as_deref(), Some("heat dangerous"));
    assert!(crate::organism::organism::DIRECTIONS[action].0 < 0);
}

#[test]
fn grass_across_the_water_is_no_place_to_dig_for_someone_too_weak_to_swim() {
    let mut rng = StdRng::seed_from_u64(15);
    let traits = Traits::random(&mut rng);
    let mut grid = WorldGrid::new(4);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Sand);
        }
    }
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (1, 1)] {
        grid.set(50 + dx, 50 + dy, Tile::Rock);
    }
    grid.set(50, 51, Tile::Water);
    grid.set(50, 52, Tile::Grass);
    let mut org = Organism::new(
        "weak",
        "Weak".into(),
        50.0,
        50.0,
        0,
        "".into(),
        "lin",
        5000,
        traits,
    );
    org.energy = 0.3;
    org.hydration = 0.9;
    for tick in 100..103 {
        let (action, thought) = org.choose_action(
            &grid,
            &BuildingList::new(),
            tick,
            0.0,
            &[],
            false,
            0,
            &mut rng,
            false,
            "state",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 32],
        );
        if action < 8 {
            let (dx, dy) = crate::organism::organism::DIRECTIONS[action];
            assert_ne!(grid.get(50 + dx, 50 + dy), Tile::Water, "waded in ({thought:?})");
        }
    }
}

#[test]
fn a_habit_of_mining_is_not_followed_where_there_is_no_rock() {
    let (mut org, mut grid, mut rng) = worker_on_sand("Miner");
    // Mining (26) has served them best, resting (17) less.
    org.q_table.insert("state".into(), vec![(26, 0.9), (17, 0.1)]);
    assert_eq!(
        learned_pick(&org, &grid, &mut rng, &[17, 26]),
        17,
        "no rock beside them"
    );
    grid.set(51, 50, Tile::Rock);
    assert_eq!(
        learned_pick(&org, &grid, &mut rng, &[17, 26]),
        26,
        "beside a rock face"
    );
}

#[test]
fn with_only_unworkable_work_on_offer_they_walk_on() {
    let (mut org, grid, mut rng) = worker_on_sand("Miner");
    // Only mining (26) and quarrying (29) are on offer, and there is no rock beside them.
    org.q_table.insert("state".into(), vec![(26, 0.9), (29, 0.5)]);
    for _ in 0..20 {
        let pick = learned_pick(&org, &grid, &mut rng, &[26, 29]);
        assert!(pick < 8, "picked {pick} with no rock beside them");
    }
}

fn thinker(tile_at_goal: Option<((i32, i32), Tile)>) -> (Organism, WorldGrid, StdRng) {
    let mut grid = WorldGrid::new(4);
    for x in 20..=160 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Sand);
        }
    }
    if let Some((at, tile)) = tile_at_goal {
        grid.set(at.0, at.1, tile);
    }
    let mut org = learning_test_org(0.5, 0.5, 0.5, 0.5);
    org.x = 50.0;
    org.y = 50.0;
    org.home_x = 50.0;
    org.home_y = 50.0;
    org.energy = 0.9;
    org.hydration = 0.9;
    org.health = 1.0;
    org.age = 1500;
    (org, grid, StdRng::seed_from_u64(7))
}

fn think(
    org: &Organism,
    grid: &WorldGrid,
    rng: &mut StdRng,
    tick: u64,
) -> (usize, Option<String>, crate::organism::mind::IntentOp) {
    let mut mind = crate::organism::mind::IntentOp::Keep;
    let (action, thought) = org.decide(
        grid,
        &BuildingList::new(),
        tick,
        0.0,
        &[],
        false,
        0,
        rng,
        false,
        "000000000000000000000",
        &[12, 24],
        None,
        None,
        &mut mind,
        None,
    );
    (action, thought, mind)
}

#[test]
fn someone_new_to_a_situation_follows_the_tribes_customs_until_they_know_better() {
    use crate::organism::organism::generalization_key;
    use crate::sim::tribes::customs::Customs;
    let mut rng = StdRng::seed_from_u64(0);
    let mut grid = WorldGrid::new(4);
    for x in 40..=60 {
        for y in 40..=60 {
            grid.set(x, y, Tile::Sand);
        }
    }
    let mut org = learning_test_org(0.5, 0.5, 0.5, 0.5);
    org.x = 50.0;
    org.y = 50.0;
    org.energy = 0.8;
    org.hydration = 0.8;
    org.health = 0.9;
    org.age = 1500;
    let state = "000000010000000000000";
    let choose = |org: &Organism, rng: &mut StdRng, customs: Option<&Customs>| {
        let mut mind = crate::organism::mind::IntentOp::Keep;
        org.decide(
            &grid,
            &BuildingList::new(),
            100,
            0.0,
            &[],
            false,
            0,
            rng,
            false,
            state,
            &[12, 24],
            None,
            None,
            &mut mind,
            customs,
        )
        .0
    };
    let key = generalization_key(state).unwrap();
    let mut customs = Customs::new();
    customs.insert(key.clone(), vec![(12, -0.4), (24, 0.3)]);
    for _ in 0..20 {
        assert_eq!(choose(&org, &mut rng, Some(&customs)), 24);
    }
    customs.insert(key, vec![(12, 0.3), (24, -0.4)]);
    for _ in 0..20 {
        assert_eq!(choose(&org, &mut rng, Some(&customs)), 12);
    }
    org.q_table.insert(state.into(), vec![(12, -1.0), (24, 2.0)]);
    for _ in 0..20 {
        assert_eq!(choose(&org, &mut rng, Some(&customs)), 24);
    }
}

#[test]
fn a_goal_is_walked_in_a_straight_line_until_it_is_reached_and_then_acted_on() {
    use crate::organism::mind::{Intent, IntentOp, Purpose};
    let (mut org, grid, mut rng) = thinker(Some(((56, 50), Tile::Grass)));
    org.intent = Some(Intent::new(
        Purpose::Wood,
        (50, 50),
        (56, 50),
        0,
        Some(14),
        "seeking wood",
        100,
    ));
    for step in 0..6 {
        let (action, thought, mind) = think(&org, &grid, &mut rng, 100 + step);
        assert_eq!(action, 3, "step {step}");
        assert_eq!(thought.as_deref(), Some("seeking wood"));
        assert_eq!(mind, IntentOp::Keep);
        org.x += 1.0;
    }
    let (action, thought, mind) = think(&org, &grid, &mut rng, 106);
    assert_eq!(action, 14);
    assert_eq!(thought.as_deref(), Some("gathering wood"));
    assert_eq!(mind, IntentOp::Done);
}

#[test]
fn hunger_outranks_an_errand_and_a_goal_past_its_time_is_dropped() {
    use crate::organism::mind::{Intent, IntentOp, Purpose};
    let (mut org, grid, mut rng) = thinker(None);
    let stroll = Intent::new(Purpose::Roam, (50, 50), (60, 50), 1, None, "taking a walk", 100);
    org.intent = Some(stroll);
    org.energy = 0.3;
    let (_, thought, mind) = think(&org, &grid, &mut rng, 101);
    assert_ne!(thought.as_deref(), Some("taking a walk"));
    assert_ne!(mind, IntentOp::Keep);
    org.energy = 0.9;
    let (_, _, mind) = think(&org, &grid, &mut rng, stroll.until + 1);
    assert_ne!(mind, IntentOp::Keep);
}

#[test]
fn far_water_is_set_off_for_while_there_is_still_time_to_reach_it() {
    use crate::organism::mind::{IntentOp, Purpose};
    let (mut org, grid, mut rng) = thinker(Some(((130, 50), Tile::Water)));
    org.water_memory.insert((130, 50), 1.0);
    org.hydration = 0.58;
    let (action, thought, mind) = think(&org, &grid, &mut rng, 100);
    assert_eq!(action, 3);
    assert_eq!(thought.as_deref(), Some("setting off for water in good time"));
    assert!(
        matches!(mind, IntentOp::Set(intent) if intent.purpose == Purpose::Water && intent.target == (130, 50))
    );

    let (mut near, grid, mut rng) = thinker(Some(((62, 50), Tile::Water)));
    near.water_memory.insert((62, 50), 1.0);
    near.hydration = 0.7;
    let (_, thought, _) = think(&near, &grid, &mut rng, 100);
    assert_ne!(thought.as_deref(), Some("setting off for water in good time"));
}

#[test]
fn winter_traveler_without_a_meal_takes_nearby_cover_before_dark() {
    use crate::organism::mind::{IntentOp, Purpose};
    let (mut org, mut grid, mut rng) = thinker(Some(((96, 50), Tile::Campfire)));
    org.x = 90.;
    org.belongings.set_food(0);
    org.belongings.tools_mut().clear();
    let late = 2 * crate::sim::config::SEASON_LENGTH + 400;
    org.x = 95.;
    let (action, _, mind) = think(&org, &grid, &mut rng, late);
    assert_eq!(action, 17);
    assert!(matches!(mind,IntentOp::Set(i) if i.stays && i.target==(96,50)));
    org.x = 90.;
    let (_, _, mind) = think(&org, &grid, &mut rng, late);
    assert!(matches!(mind,IntentOp::Set(i) if i.purpose==Purpose::Shelter && i.stays && i.target==(96,50)));
    org.belongings.set_food(1);
    assert_eq!(
        think(&org, &grid, &mut rng, late).1.as_deref(),
        Some("heading home before dark")
    );
    org.belongings.set_food(0);
    org.route.borrow_mut().mark_blocked((96, 50));
    grid.set(90, 58, Tile::Hut);
    let (_, _, mind) = think(&org, &grid, &mut rng, late);
    assert!(matches!(mind,IntentOp::Set(i) if i.purpose==Purpose::Shelter && i.target==(90,58)));
    grid.set(90, 57, Tile::Fire);
    assert_eq!(
        think(&org, &grid, &mut rng, late).1.as_deref(),
        Some("heading home before dark")
    );
}

#[test]
fn someone_out_late_starts_for_home_before_dark_and_stays_the_night() {
    use crate::organism::mind::{IntentOp, Purpose};
    let (mut org, grid, mut rng) = thinker(None);
    org.x = 90.0;
    let (action, thought, mind) = think(&org, &grid, &mut rng, 370);
    assert_eq!(action, 2);
    assert_eq!(thought.as_deref(), Some("heading home before dark"));
    assert!(matches!(mind, IntentOp::Set(intent) if intent.purpose == Purpose::Home && intent.stays));
    let (_, thought, _) = think(&org, &grid, &mut rng, 100);
    assert_ne!(thought.as_deref(), Some("heading home before dark"));
}

#[test]
fn the_thirsty_pass_foul_water_by_when_they_decide_for_themselves() {
    use crate::organism::mind::{Intent, Purpose, Pursuit};
    let (mut org, mut grid, mut rng) = thinker(Some(((51, 50), Tile::Water)));
    grid.set(44, 50, Tile::Water);
    org.hydration = 0.3;
    assert_eq!(think(&org, &grid, &mut rng, 100).0, 9);
    grid.set_foul_water([(51, 50)].into_iter());
    let west = |action: usize| DIRECTIONS[action].0 == -1;
    let (action, thought, _) = think(&org, &grid, &mut rng, 100);
    assert!(west(action), "{action} {thought:?}");
    // Foul ice is no better.
    grid.set(51, 50, Tile::Ice);
    assert!(west(think(&org, &grid, &mut rng, 100).0));
    // Nor do they stop at it on the way to clean water.
    let to = |x| {
        Intent::new(
            Purpose::Water,
            (50, 50),
            (x, 50),
            1,
            Some(9),
            "fetching water",
            100,
        )
    };
    assert!(matches!(org.pursue(&to(44), &grid, 101, true), Pursuit::Step(a) if west(a)));
    assert_eq!(org.pursue(&to(51), &grid, 101, true), Pursuit::Arrived(Some(9)));
    // Too weak with thirst to walk there, or with nowhere to walk to, they drink what there is.
    org.hydration = 0.05;
    assert_eq!(think(&org, &grid, &mut rng, 100).0, 9);
    org.hydration = 0.3;
    grid.set(44, 50, Tile::Grass);
    assert_eq!(think(&org, &grid, &mut rng, 100).0, 9);
}

#[test]
fn thirst_sends_people_to_the_clean_water_they_remember() {
    let (mut org, mut grid, _) = thinker(None);
    grid.set(90, 50, Tile::Water);
    grid.set(20, 50, Tile::Water);
    org.hydration = 0.2;
    org.water_memory.insert((90, 50), 1.0);
    org.water_memory.insert((20, 50), 0.8);
    let target = |org: &mut Organism, grid: &WorldGrid| {
        org.wander_target = None;
        org.tick_inner_state(0, false, false, 0, 101, false, grid);
        org.wander_target
    };
    assert_eq!(target(&mut org, &grid), Some((90, 50)));
    grid.set_foul_water([(90, 50)].into_iter());
    assert_eq!(target(&mut org, &grid), Some((20, 50)));
    grid.set_foul_water([(20, 50), (90, 50)].into_iter());
    assert_eq!(target(&mut org, &grid), Some((90, 50)));
}
