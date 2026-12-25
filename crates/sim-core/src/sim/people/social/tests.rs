use super::*;
use crate::sim::simulation::History;
use crate::sim::spatial::SpatialIndex;
use crate::sim::test_support::{grass_patch, person};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn test_org(id: &str, name: &str, lineage: &str, x: f32, y: f32) -> Organism {
    person(id, name, lineage, (x, y), 0, 5000)
}

#[test]
fn family_meals_follow_children_across_lineages_and_keep_orphan_priority() {
    let mut people = vec![
        test_org("giver", "Ada", "oak", 10., 10.),
        test_org("neighbor", "Bo", "oak", 11., 10.),
        test_org("child", "Cy", "elm", 12., 10.),
    ];
    people[0].energy = 0.95;
    people[1].energy = 0.12;
    people[2].energy = 0.22;
    people[2].parent_id = "other".into();
    people[2].father_id = Some("giver".into());
    let index = SpatialIndex::build(&people, 10);
    let pick = |p: &[Organism]| pick_food_recipient(0, p, &index, 900, &mut Vec::new());
    people[1].orphaned_tick = 850;
    assert_eq!(pick(&people), Some(1));
    people[1].orphaned_tick = 200;
    assert_eq!(pick(&people), Some(2));
    assert!(
        share_food(
            0,
            &mut people,
            &index,
            900,
            &mut std::collections::VecDeque::<crate::sim::simulation::Event>::new(),
            &mut Vec::new()
        ) > 0.
    );
    assert_eq!(people[1].energy, 0.12);
    assert!((people[2].energy - 0.31).abs() < 1e-6);
    assert!((people[0].energy - 0.86).abs() < 1e-6);
    assert!(people[2].org_trust["giver"] > 0.);
    assert_eq!(pick(&people), Some(1));
}

#[test]
fn family_meals_require_known_parents_or_a_current_mutual_partnership() {
    let mut people = vec![
        test_org("a", "Ada", "oak", 10., 10.),
        test_org("b", "Bo", "elm", 11., 10.),
    ];
    people[1].energy = 0.1;
    let index = SpatialIndex::build(&people, 10);
    let pick = |p: &[Organism]| pick_food_recipient(0, p, &index, 900, &mut Vec::new());
    assert_eq!(pick(&people), None);
    people[0].partner_id = Some("b".into());
    assert_eq!(pick(&people), None);
    people[1].partner_id = Some("a".into());
    assert_eq!(pick(&people), Some(1));
    people[0].partner_id = None;
    people[0].father_id = Some("dad".into());
    people[1].father_id = Some("dad".into());
    assert_eq!(pick(&people), Some(1));
    people[1].father_id = None;
    people[0].parent_id = "b".into();
    assert_eq!(pick(&people), Some(1));
    people[1].x = 17.;
    assert_eq!(pick(&people), None);
}

#[test]
fn food_calls_prefer_visible_patches_and_listeners_check_directions() {
    use crate::world::grid::WorldGrid;
    let mut grid = WorldGrid::new(81);
    grass_patch(&mut grid, 90..=120, 95..=105);
    let mut people = vec![
        test_org("a", "Ada", "oak", 100., 100.),
        test_org("b", "Bo", "oak", 110., 100.),
    ];
    people[0].food_memory.insert((101, 100), 1.);
    people[0].food_memory.insert((111, 100), 0.9);
    let index = SpatialIndex::build(&people, 10);
    let call = |p: &mut [Organism], grid: &WorldGrid, tick| {
        signal_food(
            0,
            p,
            &index,
            grid,
            tick,
            &mut std::collections::VecDeque::<crate::sim::simulation::Event>::new(),
            &mut StdRng::seed_from_u64(7),
        );
    };
    call(&mut people, &grid, 100);
    assert!(people[1].food_memory.is_empty());
    grid.set(102, 100, Tile::Food);
    call(&mut people, &grid, 120);
    assert!(people[1].food_memory[&(102, 100)] > 0.);
    assert_eq!(people[1].food_memory.len(), 1);
    people[1].food_memory.clear();
    call(&mut people, &grid, 500);
    assert!(!people[1].food_memory.contains_key(&(102, 100)));
}

#[test]
fn repeated_food_calls_preserve_firsthand_knowledge_and_danger_warnings() {
    let mut grid = crate::world::grid::WorldGrid::new(81);
    grass_patch(&mut grid, 95..=105, 95..=105);
    let mut people = vec![
        test_org("a", "Ada", "oak", 100., 100.),
        test_org("b", "Bo", "oak", 101., 100.),
    ];
    let site = (130, 100);
    people[0].food_memory.insert(site, 0.95);
    let index = SpatialIndex::build(&people, 10);
    let mut rng = StdRng::seed_from_u64(9);
    let mut call = |p: &mut [Organism]| {
        signal_food(
            0,
            p,
            &index,
            &grid,
            100,
            &mut std::collections::VecDeque::<crate::sim::simulation::Event>::new(),
            &mut rng,
        );
    };
    people[1].danger_memory.insert(site, 0.9);
    call(&mut people);
    assert!(people[1].food_memory.is_empty());
    people[1].danger_memory.clear();
    for _ in 0..30 {
        call(&mut people);
    }
    assert!((0.001..=0.30).contains(&people[1].food_memory[&site]));
    people[1].food_memory.insert(site, 0.85);
    call(&mut people);
    assert_eq!(people[1].food_memory[&site], 0.85);
}

#[test]
fn social_knowledge_share_spreads_memories_to_trusted_friend() {
    let mut rng = StdRng::seed_from_u64(0);
    let mut organisms = vec![
        test_org("teacher", "Teacher", "lineage-a", 10.0, 10.0),
        test_org("student", "Student", "lineage-b", 12.0, 10.0),
    ];
    organisms[0].org_trust.insert("student".into(), 0.65);
    organisms[0].conflict.feel("lineage-b".into(), 0.25);
    organisms[0].food_memory.insert((40, 10), 0.9);
    organisms[0].water_memory.insert((12, 50), 0.8);
    organisms[0].danger_memory.insert((20, 20), 0.7);

    let spatial = SpatialIndex::build(&organisms, 10);
    social_knowledge_share(0, &mut organisms, &spatial, 42, &mut rng);

    assert!(organisms[1].food_memory.get(&(40, 10)).copied().unwrap_or(0.0) > 0.04);
    assert!(organisms[1].water_memory.get(&(12, 50)).copied().unwrap_or(0.0) > 0.03);
    assert!(organisms[1].danger_memory.get(&(20, 20)).copied().unwrap_or(0.0) > 0.04);
    assert_eq!(organisms[0].thought, "sharing what I know");
    assert_eq!(organisms[1].thought, "Teacher warned me about danger near 20, 20");
}

#[test]
fn repeated_hearsay_does_not_amplify_the_same_warning() {
    let mut rng = StdRng::seed_from_u64(0);
    let mut organisms = vec![
        test_org("teacher", "Teacher", "a", 10.0, 10.0),
        test_org("student", "Student", "a", 11.0, 10.0),
    ];
    organisms[0].danger_memory.insert((20, 20), 0.8);
    let spatial = SpatialIndex::build(&organisms, 10);
    social_knowledge_share(0, &mut organisms, &spatial, 42, &mut rng);
    let first = organisms[1].danger_memory[&(20, 20)];
    social_knowledge_share(0, &mut organisms, &spatial, 43, &mut rng);
    assert_eq!(organisms[1].danger_memory[&(20, 20)], first);
}

#[test]
fn social_knowledge_share_does_not_inform_hostile_stranger() {
    let mut rng = StdRng::seed_from_u64(0);
    let mut organisms = vec![
        test_org("speaker", "Speaker", "lineage-a", 10.0, 10.0),
        test_org("stranger", "Stranger", "lineage-b", 11.0, 10.0),
    ];
    organisms[0].conflict.feel("lineage-b".into(), -0.50);
    organisms[0].food_memory.insert((40, 10), 0.9);
    organisms[0].danger_memory.insert((20, 20), 0.7);

    let spatial = SpatialIndex::build(&organisms, 10);
    social_knowledge_share(0, &mut organisms, &spatial, 42, &mut rng);

    assert!(organisms[1].food_memory.is_empty());
    assert!(organisms[1].danger_memory.is_empty());
}

#[test]
fn social_knowledge_share_discounts_distrusted_source_claims() {
    let mut rng = StdRng::seed_from_u64(0);
    let mut organisms = vec![
        test_org("speaker", "Speaker", "lineage-a", 10.0, 10.0),
        test_org("trusting", "Trusting", "lineage-b", 11.0, 10.0),
        test_org("skeptic", "Skeptic", "lineage-b", 12.0, 10.0),
    ];
    organisms[0].org_trust.insert("trusting".into(), 0.70);
    organisms[0].org_trust.insert("skeptic".into(), 0.70);
    organisms[0].conflict.feel("lineage-b".into(), 0.45);
    organisms[0].food_memory.insert((40, 10), 0.9);
    organisms[0].danger_memory.insert((20, 20), 0.7);
    organisms[1].org_trust.insert("speaker".into(), 0.60);
    organisms[2].org_trust.insert("speaker".into(), -0.60);

    let spatial = SpatialIndex::build(&organisms, 10);
    social_knowledge_share(0, &mut organisms, &spatial, 42, &mut rng);

    let trusting_food = organisms[1].food_memory.get(&(40, 10)).copied().unwrap_or(0.0);
    let skeptic_food = organisms[2].food_memory.get(&(40, 10)).copied().unwrap_or(0.0);
    let trusting_danger = organisms[1].danger_memory.get(&(20, 20)).copied().unwrap_or(0.0);
    let skeptic_danger = organisms[2].danger_memory.get(&(20, 20)).copied().unwrap_or(0.0);

    assert!(trusting_food > skeptic_food);
    assert!(trusting_danger > skeptic_danger);
    assert!(skeptic_danger > skeptic_food);
}

#[test]
fn groom_cares_for_trusted_cross_lineage_friend() {
    let mut organisms = vec![
        test_org("caregiver", "Caregiver", "lineage-a", 10.0, 10.0),
        test_org("friend", "Friend", "lineage-b", 11.0, 10.0),
    ];
    organisms[0].add_friend("friend", "Friend", 1);
    organisms[0].org_trust.insert("friend".into(), 0.60);
    organisms[0].conflict.feel("lineage-b".into(), 0.10);
    organisms[1].sickness.set_infection(0.40);
    organisms[1].grief_ticks = 20;

    let mut events = std::collections::VecDeque::new();
    let spatial = SpatialIndex::build(&organisms, 10);
    let reward = groom(0, &mut organisms, &spatial, 120, &mut events);

    assert_eq!(reward, 0.018);
    assert!(organisms[1].sickness.infection() < 0.40);
    assert_eq!(organisms[1].grief_ticks, 12);
    assert!(organisms[1].org_trust.get("caregiver").copied().unwrap_or(0.0) >= 0.06);
    assert!(organisms[0].attitude_toward("lineage-b") > 0.10);
    assert!(organisms[1].attitude_toward("lineage-a") > 0.0);
    assert!(events
        .iter()
        .any(|event| event.etype == "social" && event.detail.contains("trusted care")));
}

#[test]
fn groom_ignores_hostile_stranger_without_bond() {
    let mut organisms = vec![
        test_org("caregiver", "Caregiver", "lineage-a", 10.0, 10.0),
        test_org("stranger", "Stranger", "lineage-b", 11.0, 10.0),
    ];
    organisms[0].conflict.feel("lineage-b".into(), -0.50);
    organisms[1].sickness.set_infection(0.40);

    let mut events = std::collections::VecDeque::new();
    let spatial = SpatialIndex::build(&organisms, 10);
    let reward = groom(0, &mut organisms, &spatial, 120, &mut events);

    assert_eq!(reward, 0.0);
    assert_eq!(organisms[1].sickness.infection(), 0.40);
    assert!(events.is_empty());
    assert_eq!(organisms[0].thought, "grooming (alone)");
}

/// A crowd of hungry and fed people with kin, friends, trust and orphans
/// scattered through it. Energies come from a short list so that exact
/// ties exercise the lowest-index rule.
fn crowd(seed: u64, n: usize) -> Vec<Organism> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let lineages = ["lineage-a", "lineage-b", "lineage-c"];
    let energies = [0.05f32, 0.10, 0.10, 0.20, 0.29, 0.30, 0.55, 0.90];
    let mut organisms: Vec<Organism> = (0..n)
        .map(|i| {
            let lineage = lineages[(next() % 3) as usize];
            let x = 20.0 + (next() % 160) as f32 / 10.0;
            let y = 20.0 + (next() % 160) as f32 / 10.0;
            let mut o = test_org(&format!("id-{i}"), &format!("Name{i}"), lineage, x, y);
            o.energy = energies[(next() % energies.len() as u64) as usize];
            o.alive = next() % 11 != 0;
            o.parent_id = format!("id-{}", next() % n as u64);
            if next() % 3 == 0 {
                o.father_id = Some(format!("id-{}", next() % n as u64));
            }
            if next() % 4 == 0 {
                o.orphaned_tick = 1000 + next() % 900;
            }
            o
        })
        .collect();
    for i in 0..n {
        for _ in 0..(next() % 4) {
            let other = format!("id-{}", next() % n as u64);
            match next() % 3 {
                0 => {
                    organisms[i].friends.insert(other, "friend".to_string());
                }
                1 => {
                    organisms[i]
                        .org_trust
                        .insert(other, 0.54 + (next() % 5) as f32 * 0.01);
                }
                _ => {
                    organisms[i].org_trust.insert(other, 0.2);
                }
            }
        }
    }
    organisms
}

#[test]
fn food_recipient_matches_the_ordered_neighborhood_scan() {
    let mut picked = 0;
    for seed in 1..=40u64 {
        let organisms = crowd(seed, 70);
        let spatial = SpatialIndex::build(&organisms, 10);
        let mut candidates = Vec::new();
        for tick in [1_000u64, 1_300, 1_599, 1_650, 2_500] {
            for giver in 0..organisms.len() {
                let fast = pick_food_recipient(giver, &organisms, &spatial, tick, &mut candidates);
                let reference = pick_food_recipient_reference(giver, &organisms, &spatial, tick);
                assert_eq!(fast, reference, "seed {seed} tick {tick} giver {giver}");
                picked += usize::from(fast.is_some());
            }
        }
    }
    assert!(picked > 1_000, "the crowds rarely had anyone to feed: {picked}");
}

#[test]
fn founders_are_not_siblings_and_family_survives_migration() {
    let mut people = vec![
        test_org("a", "Ada", "oak", 10., 10.),
        test_org("b", "Bo", "oak", 11., 10.),
        test_org("c", "Cy", "elm", 12., 10.),
    ];
    people[0].parent_id = "genesis".into();
    people[1].parent_id = "genesis".into();
    people[2].father_id = Some("a".into());
    people[1].energy = 0.17;
    people[2].energy = 0.25;
    let spatial = SpatialIndex::build(&people, 10);
    let pick = |p: &[Organism]| pick_food_recipient(0, p, &spatial, 600, &mut Vec::new());
    assert_eq!(pick(&people), Some(2));
    people[1].energy = 0.05;
    assert_eq!(pick(&people), Some(1));
    people[1]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    assert_eq!(pick(&people), Some(2));
}

#[test]
fn sharing_spends_spare_meals_before_energy_and_keeps_the_last_ration() {
    let mut p = vec![
        test_org("a", "Ada", "oak", 10., 10.),
        test_org("b", "Bo", "oak", 11., 10.),
    ];
    p[0].belongings.set_food(2);
    p[0].energy = 0.9;
    p[1].energy = 0.1;
    let spatial = SpatialIndex::build(&p, 10);
    let give = |p: &mut [Organism], tick| {
        share_food(
            0,
            p,
            &spatial,
            tick,
            &mut std::collections::VecDeque::<crate::sim::simulation::Event>::new(),
            &mut vec![],
        )
    };
    assert!(give(&mut p, 200) > 0.);
    assert_eq!(p[0].belongings.food(), 1);
    assert_eq!(p[0].energy, 0.9);
    assert!((p[1].energy - 0.4).abs() < 1e-5);
    p[1].energy = 0.1;
    assert!(give(&mut p, 400) > 0.);
    assert_eq!(p[0].belongings.food(), 1);
    assert!((p[0].energy + p[1].energy - 1.).abs() < 1e-5);
    p[0].energy = 0.2;
    assert_eq!(give(&mut p, 600), 0.);
    assert_eq!(p[0].last_fed_kin, 400);
}

#[test]
fn knowledge_gift_between_non_ascii_lineages_does_not_panic() {
    use crate::sim::simulation::Simulation;
    let mut sim = Simulation::new(3);
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":100.0,"y":100.0,"count":2,"lineage":"aéé"}"#));
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":101.0,"y":100.0,"count":2,"lineage":"zé€x"}"#));
    let giver = sim
        .organisms
        .iter()
        .position(|o| o.alive && o.lineage_id == "aéé")
        .expect("spawned");
    let taker = sim
        .organisms
        .iter()
        .position(|o| o.alive && o.lineage_id == "zé€x")
        .expect("spawned");
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = i == giver || i == taker;
    }
    let organisms = &mut sim.organisms;
    organisms[giver].x = 100.0;
    organisms[giver].y = 100.0;
    organisms[taker].x = 102.0;
    organisms[taker].y = 100.0;
    organisms[giver].food_memory.insert((105, 100), 0.9);
    organisms[giver].conflict.feel("zé€x".into(), 0.24);

    let spatial = SpatialIndex::build(organisms, 10);
    let mut events = std::collections::VecDeque::new();
    let mut history = History::default();
    let mut rng = StdRng::seed_from_u64(0);
    gift_knowledge(
        giver,
        organisms,
        &spatial,
        500,
        &mut events,
        &mut history,
        &mut rng,
    );

    assert_eq!(history.gifts_total, 1);
    assert!(organisms[giver].thought.starts_with("gifting"));
    assert!(
        events.iter().any(|e| e.detail.contains("aéé ↔ zé€x")),
        "treaty/gift events: {:?}",
        events.iter().map(|e| e.detail.clone()).collect::<Vec<_>>()
    );
}

#[test]
fn a_challenge_with_nobody_in_reach_leaves_no_trace() {
    let mut organisms = vec![
        test_org("guard", "Guard", "lineage-a", 10.0, 10.0),
        test_org("far", "Far", "lineage-b", 30.0, 10.0),
    ];
    organisms[0].age = 2500;
    organisms[1].age = 2500;
    organisms[0].thought = "fishing".into();
    let spatial = SpatialIndex::build(&organisms, 10);
    let mut events = std::collections::VecDeque::new();
    let mut history = History::default();
    let reward = challenge_stranger(0, &mut organisms, &spatial, 500, &mut events, &mut history);
    assert_eq!(reward, 0.0);
    assert_eq!(organisms[0].thought, "fishing");
    assert_eq!(organisms[0].conflict.last_challenged(), 0);
    assert!(events.is_empty());

    organisms[1].x = 11.0;
    let spatial = SpatialIndex::build(&organisms, 10);
    challenge_stranger(0, &mut organisms, &spatial, 500, &mut events, &mut history);
    assert_eq!(organisms[0].thought, "challenging alone");
    assert_eq!(organisms[0].conflict.last_challenged(), 500);
}

#[test]
fn infants_and_children_neither_challenge_strangers_nor_get_struck() {
    let (infant, child, teen, adult, elder) = (400, 1000, 1500, 2500, 4500);
    for (challenger, stranger, fights) in [
        (infant, adult, false),
        (child, adult, false),
        (child, child, false),
        (adult, infant, false),
        (adult, child, false),
        (teen, adult, true),
        (adult, adult, true),
        (elder, teen, true),
    ] {
        let mut organisms = vec![
            test_org("one", "One", "lineage-a", 10.0, 10.0),
            test_org("two", "Two", "lineage-b", 11.0, 10.0),
        ];
        organisms[0].age = challenger;
        organisms[1].age = stranger;
        let before = organisms[1].health;
        let spatial = SpatialIndex::build(&organisms, 10);
        let mut events = std::collections::VecDeque::new();
        let mut history = History::default();
        challenge_stranger(0, &mut organisms, &spatial, 500, &mut events, &mut history);
        let who = format!("aged {challenger} against {stranger}");
        assert_eq!(history.challenges_total, u64::from(fights), "{who}");
        assert_eq!(history.tribe_quarrels.len(), usize::from(fights), "{who}");
        assert_eq!(organisms[1].health < before, fights, "{who}");
        assert_eq!(organisms[1].attitude_toward("lineage-a") < 0.0, fights, "{who}");
    }
}

#[test]
fn a_child_beside_a_grown_stranger_does_not_shield_them() {
    let mut organisms = vec![
        test_org("guard", "Guard", "lineage-a", 10.0, 10.0),
        test_org("child", "Child", "lineage-b", 10.5, 10.0),
        test_org("grown", "Grown", "lineage-b", 12.0, 10.0),
    ];
    for (o, age) in organisms.iter_mut().zip([2500, 1000, 2500]) {
        o.age = age;
    }
    let spatial = SpatialIndex::build(&organisms, 10);
    let mut events = std::collections::VecDeque::new();
    let mut history = History::default();
    challenge_stranger(0, &mut organisms, &spatial, 500, &mut events, &mut history);
    assert_eq!(organisms[1].health, 1.0);
    assert!(organisms[2].health < 1.0);
}

#[test]
fn meals_pass_on_fishing_without_overwriting_local_knowledge() {
    use crate::organism::skills::Skill;
    let mut people = vec![
        test_org("parent", "Ada", "L", 10., 10.),
        test_org("pupil", "Bea", "L", 11., 10.),
    ];
    people[0].age = 2500;
    people[0].skills.set(Skill::Fishing, 0.8);
    for _ in 0..6 {
        people[0].skills.note_spot(Skill::Fishing, (12, 12), true);
    }
    people[1].age = 850;
    let spatial = SpatialIndex::build(&people, 10);
    let meal = |people: &mut [Organism], tick| {
        people[0].energy = 1.;
        people[1].energy = 0.18;
        assert!(
            share_food(
                0,
                people,
                &spatial,
                tick,
                &mut std::collections::VecDeque::<crate::sim::simulation::Event>::new(),
                &mut Vec::new()
            ) > 0.
        );
    };
    meal(&mut people, 200);
    assert_eq!(people[1].skills.level(Skill::Fishing), 0.);
    people[1].father_id = Some(people[0].id.to_string());
    people[1].danger_memory.insert((12, 12), 0.9);
    meal(&mut people, 400);
    assert!(people[1].skills.level(Skill::Fishing) > 0.);
    assert!(people[1].skills.good_spot(Skill::Fishing).is_none());
    people[1].danger_memory.clear();
    meal(&mut people, 600);
    assert_eq!(people[1].skills.good_spot(Skill::Fishing), Some(((12, 12), 0.2)));
    people[1].skills.note_spot(Skill::Fishing, (7, 8), true);
    meal(&mut people, 800);
    assert_eq!(people[1].skills.good_spot(Skill::Fishing).unwrap().0, (7, 8));
    people[0].skills.set(Skill::Fishing, 0.99);
    people[1].skills.set(Skill::Fishing, 0.8999);
    meal(&mut people, 1000);
    assert!(people[1]
        .attributes
        .contains(&format!("master {}", Skill::Fishing.worker())));
}

#[test]
fn a_meal_can_end_a_rivalry_but_one_gift_does_not_erase_a_deep_grudge() {
    for (trust, forgiven) in [(-0.25, true), (-0.8, false)] {
        let mut people = vec![
            test_org("giver", "Ada", "L", 10., 10.),
            test_org("guest", "Bea", "L", 11., 10.),
        ];
        people[0].energy = 1.;
        people[1].energy = 0.18;
        people[1].org_trust.insert("giver".into(), trust);
        let spatial = SpatialIndex::build(&people, 10);
        assert!(
            share_food(
                0,
                &mut people,
                &spatial,
                200,
                &mut std::collections::VecDeque::<crate::sim::simulation::Event>::new(),
                &mut Vec::new()
            ) > 0.
        );
        assert_eq!(
            people[1]
                .life_log
                .iter()
                .any(|e| e.text.contains("made peace with Ada")),
            forgiven
        );
        assert_eq!(
            people[1].org_trust["giver"] > crate::sim::people::relations::RIVAL_TRUST,
            forgiven
        );
    }
}
