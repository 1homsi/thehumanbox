use super::*;
use crate::sim::simulation::History;
use crate::sim::test_support::living_index;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Biome;
use rand::{rngs::StdRng, SeedableRng};
use std::collections::VecDeque;

fn test_organism(id: &str, sex: Sex, alive: bool, rng: &mut StdRng) -> Organism {
    let mut organism = Organism::new(
        id.to_string(),
        id.to_string(),
        20.0,
        20.0,
        0,
        String::new(),
        "lineage".to_string(),
        10_000,
        Traits::random(rng),
    );
    organism.sex = sex;
    organism.alive = alive;
    organism
}

fn pending_child(mother_id: &str, rng: &mut StdRng) -> Organism {
    let mut child = test_organism("child", Sex::Female, false, rng);
    child.parent_id = mother_id.to_string();
    child.father_id = Some("father".to_string());
    child.age = 0;
    child
}

#[test]
fn bonded_partner_lookup_rechecks_current_state() {
    let mut rng = StdRng::seed_from_u64(1);
    let mut mother = test_organism("mother", Sex::Female, true, &mut rng);
    mother.partner_id = Some("father".to_string());
    let nearby = test_organism("unrelated", Sex::Male, true, &mut rng);
    let father = test_organism("father", Sex::Male, true, &mut rng);
    let mut organisms = vec![mother, nearby, father];
    let ids = living_index(&organisms);
    // Appending an unborn child doesn't invalidate the tick's indices.
    organisms.push(pending_child("mother", &mut rng));
    let partner = |orgs: &[Organism], distance| reproduction_partner_index(0, orgs, &ids, false, distance);
    assert_eq!(partner(&organisms, 40.0), Some(2));
    organisms[2].x = 60.0;
    assert_eq!(partner(&organisms, 40.0), None); // strict distance boundary
    assert_eq!(partner(&organisms, 100.0), Some(2)); // low-population range
    organisms[2].x = 120.0;
    assert_eq!(partner(&organisms, 100.0), None);
    organisms[2].x = 20.0;
    organisms[2].alive = false; // died after the index was built
    assert_eq!(partner(&organisms, 40.0), None);
    organisms[2].alive = true;
    organisms[2].sex = Sex::Female;
    assert_eq!(partner(&organisms, 40.0), None);
    organisms[2].sex = Sex::Male;
    organisms[0].partner_id = Some("missing".to_string());
    assert_eq!(partner(&organisms, 40.0), None);
    organisms[0].partner_id = None;
    assert_eq!(partner(&organisms, 40.0), None);
    // A new bond formed during this tick is visible immediately.
    organisms[0].partner_id = Some("unrelated".to_string());
    assert_eq!(partner(&organisms, 40.0), Some(1));
}

#[test]
fn emergency_partner_lookup_keeps_nearest_adult_and_tie_order() {
    let mut rng = StdRng::seed_from_u64(2);
    let mother = test_organism("mother", Sex::Female, true, &mut rng);
    let mut first = test_organism("first", Sex::Male, true, &mut rng);
    first.age = 4_000;
    first.x = 40.0;
    let mut second = test_organism("second", Sex::Male, true, &mut rng);
    second.age = 4_000;
    second.x = 30.0;
    let mut organisms = vec![mother, first, second];
    let ids = living_index(&organisms);
    let partner = |orgs: &[Organism]| reproduction_partner_index(0, orgs, &ids, true, 200.0);
    assert_eq!(partner(&organisms), Some(2));
    organisms[2].x = 40.0;
    assert_eq!(partner(&organisms), Some(1));
    organisms[1].alive = false;
    assert_eq!(partner(&organisms), Some(2));
    organisms[2].age = 1000;
    assert_eq!(partner(&organisms), None);
    organisms[2].age = 1001;
    organisms[2].sex = Sex::Female;
    assert_eq!(partner(&organisms), None);
    organisms[2].sex = Sex::Male;
    organisms[2].x = 220.0;
    assert_eq!(partner(&organisms), None);
}

#[test]
fn seeded_reproduction_preserves_father_inheritance() {
    seeded_reproduction(80, 350, 2);
}

#[test]
fn browser_births_above_old_world_and_family_limits() {
    seeded_reproduction(350, crate::sim::config::BROWSER_POPULATION, 61);
    seeded_reproduction(999, crate::sim::config::BROWSER_POPULATION, 666);
}

fn seeded_reproduction(slots_used: usize, limit: usize, family: usize) {
    let mut rng = StdRng::seed_from_u64(42);
    let mut mother = test_organism("mother", Sex::Female, true, &mut rng);
    mother.age = 4_000;
    mother.traits = Traits::default();
    mother.partner_id = Some("father".to_string());
    let mut father = test_organism("father", Sex::Male, true, &mut rng);
    father.age = 4_000;
    father.traits = Traits {
        curiosity: 0.9,
        aggression: 0.1,
        fear: 0.9,
        memory_strength: 0.1,
        social_tendency: 0.9,
        resilience: 0.1,
    };
    father
        .attributes
        .extend(["amber-eyed".to_string(), "iron-willed".to_string()]);
    let mut organisms = vec![mother, father];
    let mut grid = WorldGrid::new(42);
    grid.tiles.fill(Tile::Grass as i8);
    grid.biome.fill(Biome::Grassland as u8);
    grid.fertility.fill(0.75);
    let mut events = VecDeque::new();
    let mut lineages = lineage_population_slots(&organisms);
    lineages.insert(organisms[0].lineage_id, family);
    let ids = living_index(&organisms);
    // A normal-sized world uses its bonded partner even with this small fixture.
    let mut rng = StdRng::seed_from_u64(42);
    try_reproduce(
        0,
        &mut organisms,
        &grid,
        4_000,
        &mut events,
        &mut rng,
        ReproductionPopulation {
            slots_used,
            limit,
            lineage_counts: &lineages,
            org_idx_by_id: &ids,
        },
    );
    assert_eq!(organisms.len(), 3);
    let child = &organisms[2];
    let mut attributes: Vec<_> = child.attributes.iter().collect();
    attributes.sort();
    // Captured from the population-scan implementation with the same seed,
    // and recaptured when the Gaussian sampler became the deterministic
    // Box-Muller in organism/traits.rs (rand_distr's ziggurat is not
    // identical across platforms).
    // Covers both genetic inheritance and the father's innate attributes,
    // and guards against changing subsequent random decisions.
    // The sign and nature they were born with then lean what they inherited.
    let mut born = test_organism("born", Sex::Female, true, &mut StdRng::seed_from_u64(1));
    born.zodiac = child.zodiac.clone();
    born.attributes = child.attributes.clone();
    born.traits = Traits {
        curiosity: 0.5063064,
        aggression: 0.5182168,
        fear: 0.54495406,
        memory_strength: 0.40637338,
        social_tendency: 0.8231731,
        resilience: 0.5024683,
    };
    crate::organism::attributes::shape_by_birth(&mut born);
    for (actual, expected) in [
        (child.traits.curiosity, born.traits.curiosity),
        (child.traits.aggression, born.traits.aggression),
        (child.traits.fear, born.traits.fear),
        (child.traits.memory_strength, born.traits.memory_strength),
        (child.traits.social_tendency, born.traits.social_tendency),
        (child.traits.resilience, born.traits.resilience),
    ] {
        assert!((actual - expected).abs() < 1e-6);
    }
    assert_eq!(
        attributes,
        [
            "forager",
            "freckled",
            "headstrong",
            "iron-willed",
            "learned",
            "night-walker",
            "secretive",
            "sharp-featured",
            "suspicious",
            "talkative",
            "tall",
            "wiry",
        ]
    );
    assert_eq!(rng.random::<u64>(), 14_977_164_611_009_984_470);
    assert_eq!(child.father_id.as_deref(), Some("father"));
    assert_eq!(child.parent_id, "mother");
    assert!(is_pending_birth(child));
    assert!(organisms[0].pregnant);
}

#[test]
fn pending_births_reserve_population_slots() {
    let mut rng = StdRng::seed_from_u64(1);
    let living = test_organism("mother", Sex::Female, true, &mut rng);
    let pending = pending_child("mother", &mut rng);
    let mut archived = test_organism("dead", Sex::Male, false, &mut rng);
    archived.age = 100;

    let organisms = vec![living, pending, archived];
    assert_eq!(population_slots_used(&organisms), 2);
    assert_eq!(lineage_population_slots(&organisms)["lineage"], 2);
    assert!(is_pending_birth(&organisms[1]));
    assert!(!is_pending_birth(&organisms[2]));
}

#[test]
fn dead_mother_cancels_pending_birth_and_releases_slot() {
    let mut rng = StdRng::seed_from_u64(2);
    let mut mother = test_organism("mother", Sex::Female, false, &mut rng);
    mother.pregnant = true;
    mother.pregnancy_start = 1;
    let child = pending_child("mother", &mut rng);
    let mut organisms = vec![mother, child];
    let mut events = VecDeque::new();
    let mut history = History::default();

    assert_eq!(population_slots_used(&organisms), 1);
    deliver_births(&mut organisms, PREGNANCY_DURATION + 1, &mut events, &mut history);

    assert_eq!(population_slots_used(&organisms), 0);
    assert!(!organisms[0].pregnant);
    assert!(!is_pending_birth(&organisms[1]));
    assert_eq!(organisms[1].thought, "lost before birth");
    assert_eq!(history.births, 0);
    assert!(events.iter().any(|event| event.etype == "loss"));
}

#[test]
fn delivery_consumes_the_already_reserved_slot() {
    let mut rng = StdRng::seed_from_u64(3);
    let mut mother = test_organism("mother", Sex::Female, true, &mut rng);
    mother.pregnant = true;
    mother.pregnancy_start = 1;
    let child = pending_child("mother", &mut rng);
    let mut organisms = vec![mother, child];
    let mut events = VecDeque::new();
    let mut history = History::default();

    assert_eq!(population_slots_used(&organisms), 2);
    deliver_births(&mut organisms, PREGNANCY_DURATION + 1, &mut events, &mut history);

    assert_eq!(population_slots_used(&organisms), 2);
    assert!(organisms[1].alive);
    assert!(!organisms[0].pregnant);
    assert_eq!(history.births, 1);
}
