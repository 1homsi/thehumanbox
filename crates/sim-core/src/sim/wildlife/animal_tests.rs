use crate::world::grid::WorldGrid;

use super::*;
use rand::SeedableRng;

#[test]
fn a_newborn_is_young_until_it_has_grown_and_placed_animals_never_are() {
    let mut child = Animal::new(9, 10.0, 10.0, AnimalKind::Deer);
    assert!(!child.is_young(5_000), "an animal placed by the world is grown");
    child.born_tick = 4_000;
    assert!(child.is_young(4_000));
    assert!(child.is_young(4_000 + YOUNG_ANIMAL_TICKS - 1));
    assert!(!child.is_young(4_000 + YOUNG_ANIMAL_TICKS));
    assert!(child.to_json(4_500).young);
    assert!(!child.to_json(20_000).young);
    let json = serde_json::to_value(child.to_json(4_500)).unwrap();
    assert_eq!(json["young"], serde_json::json!(true));
    let grown = serde_json::to_value(child.to_json(20_000)).unwrap();
    assert!(
        grown.get("young").is_none(),
        "grown animals leave the flag out of the frame"
    );
}

#[test]
fn the_frame_says_whether_an_animal_is_tame_hungry_or_hunting() {
    let frame = |a: &Animal| serde_json::to_value(a.to_json(5_000)).unwrap();

    let mut wolf = Animal::new(2, 10.0, 10.0, AnimalKind::Wolf);
    wolf.energy = 0.95;
    let rested = frame(&wolf);
    assert!(rested.get("tame").is_none() && rested.get("hungry").is_none());
    assert!(
        rested.get("hunting").is_none(),
        "a rested wolf is not out hunting"
    );

    wolf.energy = 0.5;
    let hungry = frame(&wolf);
    assert_eq!(hungry["hungry"], serde_json::json!(true));
    assert_eq!(hungry["hunting"], serde_json::json!(true));

    wolf.sleeping = true;
    assert!(
        frame(&wolf).get("hunting").is_none(),
        "a sleeping wolf does not hunt"
    );
    wolf.sleeping = false;

    let mut deer = Animal::new(3, 10.0, 10.0, AnimalKind::Deer);
    deer.energy = 0.5;
    let grazing = frame(&deer);
    assert_eq!(grazing["hungry"], serde_json::json!(true));
    assert!(
        grazing.get("hunting").is_none(),
        "prey looks for food, it does not hunt"
    );

    let mut zombie = Animal::new(4, 10.0, 10.0, AnimalKind::Zombie);
    zombie.energy = 0.95;
    assert_eq!(
        frame(&zombie)["hunting"],
        serde_json::json!(true),
        "a monster always hunts"
    );
    assert!(
        frame(&zombie).get("hungry").is_none(),
        "a monster is never hungry"
    );

    let mut dog = Animal::new(5, 10.0, 10.0, AnimalKind::Dog);
    dog.bonded_org = Some("someone".into());
    assert_eq!(frame(&dog)["tame"], serde_json::json!(true));
    let mut cow = Animal::new(6, 10.0, 10.0, AnimalKind::Cow);
    cow.keeper = Some("red".into());
    cow.pen = Some((10, 10));
    assert_eq!(frame(&cow)["tame"], serde_json::json!(true));
    assert!(frame(&Animal::new(7, 10.0, 10.0, AnimalKind::Deer))
        .get("tame")
        .is_none());
}

#[test]
fn a_wolf_leaves_game_beside_people_alone_until_it_starves() {
    let mut grid = WorldGrid::new(7);
    for x in 30..=70 {
        for y in 30..=70 {
            grid.set(x, y, Tile::Grass);
        }
    }
    let hunt = |energy: f32, people: &[(f32, f32)]| {
        let mut wolf = Animal::new(1, 40.0, 50.0, AnimalKind::Wolf);
        wolf.energy = energy;
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(3);
        for _ in 0..12 {
            wolf.tick(&grid, people, &[(52.0, 50.0)], &[], &[], &mut rng);
        }
        wolf.x
    };
    let person = [(54.0, 50.0)];
    assert!(hunt(0.5, &[]) > 49.0, "a hungry wolf runs down game");
    assert!(hunt(0.5, &person) < 49.0, "it came for game beside a person");
    assert!(hunt(0.2, &person) > 49.0, "a starving wolf has no fear");
}

#[test]
fn rabbits_and_deer_flee_the_nearest_wolf_instead_of_wandering_toward_it() {
    let mut grid = WorldGrid::new(7);
    for x in 45..=55 {
        for y in 45..=55 {
            grid.set(x, y, Tile::Grass);
        }
    }

    for kind in [AnimalKind::Rabbit, AnimalKind::Deer] {
        let mut without_wolf = Animal::new(1, 50.0, 50.0, kind);
        let mut with_wolf = Animal::new(2, 50.0, 50.0, kind);
        let mut calm_rng = rand_chacha::ChaCha8Rng::seed_from_u64(3);
        let mut wary_rng = rand_chacha::ChaCha8Rng::seed_from_u64(3);

        without_wolf.tick(&grid, &[(46.0, 50.0)], &[], &[], &[], &mut calm_rng);
        with_wolf.tick(&grid, &[(46.0, 50.0)], &[], &[], &[(53.0, 50.0)], &mut wary_rng);

        assert!(
            without_wolf.x > 50.0,
            "{} should flee the nearby person",
            kind.name()
        );
        assert!(with_wolf.x < 50.0, "{} should flee the closer wolf", kind.name());
    }
}
