//! Wild kinds with a habitat: where foxes and cats are placed in the world.

use super::*;
use crate::world::grid::{HEIGHT, WIDTH};
use crate::world::tiles::Biome;

#[test]
fn wild_foxes_are_placed_in_their_habitat_and_cats_anywhere() {
    let mut sim = Simulation::new(11);
    sim.wildlife.clear_animals();
    // Desert everywhere, forest on the western half: a fox should always find
    // the woods, while a cat has no such preference.
    for x in 0..WIDTH as i32 {
        for y in 0..HEIGHT as i32 {
            let forest = x < WIDTH as i32 / 2;
            sim.grid.biome[WorldGrid::idx(x, y)] = if forest { Biome::Forest } else { Biome::Desert } as u8;
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for _ in 0..40 {
        sim.spawn_animal_of_kind(AnimalKind::Fox, 1);
    }
    assert_eq!(sim.wildlife.animals().len(), 40);
    for fox in sim.wildlife.animals() {
        assert_eq!(
            sim.grid.biome_at(fox.x as i32, fox.y as i32),
            Biome::Forest,
            "fox at ({}, {})",
            fox.x,
            fox.y
        );
    }

    sim.wildlife.clear_animals();
    for _ in 0..200 {
        sim.spawn_animal_of_kind(AnimalKind::Cat, 1);
    }
    let biomes: Vec<Biome> = sim
        .wildlife
        .animals()
        .iter()
        .map(|cat| sim.grid.biome_at(cat.x as i32, cat.y as i32))
        .collect();
    assert!(biomes.contains(&Biome::Desert), "cats reach the desert");
    assert!(biomes.contains(&Biome::Forest), "cats reach the forest");
}

#[test]
fn released_camels_land_in_the_desert_and_whales_only_in_water() {
    let mut sim = Simulation::new(5);
    sim.wildlife.clear_animals();
    // Sand desert on the western half, grass on the eastern half, with a lake in the middle of the desert.
    for x in 0..WIDTH as i32 {
        for y in 0..HEIGHT as i32 {
            let desert = x < WIDTH as i32 / 2;
            sim.grid.biome[WorldGrid::idx(x, y)] =
                if desert { Biome::Desert } else { Biome::Grassland } as u8;
            sim.grid.set(x, y, if desert { Tile::Sand } else { Tile::Grass });
        }
    }
    for x in 40..46 {
        for y in 40..46 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    assert!(sim.apply_command_json(
        r#"{"cmd":"spawn_animal","x":60.0,"y":60.0,"kind":"camel","count":12,"radius":12}"#
    ));
    assert!(sim.wildlife.animals().len() >= 12);
    for camel in sim.wildlife.animals() {
        assert_eq!(
            sim.grid.biome_at(camel.x as i32, camel.y as i32),
            Biome::Desert,
            "camel at ({}, {})",
            camel.x,
            camel.y
        );
    }

    sim.wildlife.clear_animals();
    assert!(sim.apply_command_json(
        r#"{"cmd":"spawn_animal","x":43.0,"y":43.0,"kind":"whale","count":3,"radius":4}"#
    ));
    assert!(!sim.wildlife.animals().is_empty(), "a whale finds the lake");
    for whale in sim.wildlife.animals() {
        assert_eq!(
            sim.grid.get(whale.x as i32, whale.y as i32),
            Tile::Water,
            "whale stays in water"
        );
    }
}

#[test]
fn a_wild_cat_that_stays_by_a_person_takes_to_them() {
    let mut sim = Simulation::new(7);
    for x in 95..=105 {
        for y in 95..=105 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    sim.organisms[0].alive = true;
    sim.organisms[0].x = 100.0;
    sim.organisms[0].y = 100.0;
    sim.organisms[0].health = 1.0;
    sim.wildlife.clear_animals();
    sim.wildlife.release(crate::organism::animal::Animal::new(
        9_001,
        101.0,
        100.0,
        AnimalKind::Cat,
    ));
    let owner = sim.organisms[0].id;
    for _ in 0..4000 {
        // Keep the person and the cat beside each other, so only the chance decides the bond.
        sim.organisms[0].x = 100.0;
        sim.organisms[0].y = 100.0;
        sim.organisms[0].alive = true;
        sim.organisms[0].energy = 1.0;
        sim.organisms[0].hydration = 1.0;
        sim.organisms[0].health = 1.0;
        sim.wildlife.animals_mut()[0].alive = true;
        sim.wildlife.animals_mut()[0].x = 101.0;
        sim.wildlife.animals_mut()[0].y = 100.0;
        sim.tick();
        if sim.wildlife.animals()[0].bonded_org.is_some() {
            break;
        }
    }
    assert_eq!(
        sim.wildlife.animals()[0].bonded_org.as_deref(),
        Some(owner.as_str()),
        "the cat took to the person beside it"
    );
    assert!(
        matches!(sim.wildlife.animals()[0].kind, AnimalKind::Cat),
        "it stays a cat"
    );
    assert!(sim.wildlife.animals()[0].name.is_some(), "the cat has a name");
}

#[test]
fn released_monkeys_swing_through_the_jungle_and_no_other_ground() {
    assert!(
        !AnimalKind::Monkey.hostile(),
        "monkeys are not a danger to people"
    );
    assert!(!AnimalKind::Monkey.is_prey(), "monkeys are not game");
    assert!(
        AnimalKind::Monkey.flee_radius() > 0.0,
        "monkeys keep away from people"
    );
    assert!(AnimalKind::Monkey.drain() > 0.0 && AnimalKind::Monkey.step_size() > 0);
    assert_eq!(AnimalKind::Monkey.name(), "monkey");
    assert_eq!(AnimalKind::Monkey.a_name(), "a monkey");
    assert_eq!(AnimalKind::Monkey.habitat(), &[Biome::Jungle.into()]);

    let mut sim = Simulation::new(19);
    sim.wildlife.clear_animals();
    // Jungle on the western half, desert on the eastern half, all of it grass.
    for x in 0..WIDTH as i32 {
        for y in 0..HEIGHT as i32 {
            let jungle = x < WIDTH as i32 / 2;
            sim.grid.biome[WorldGrid::idx(x, y)] = if jungle { Biome::Jungle } else { Biome::Desert } as u8;
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    assert!(sim.apply_command_json(
        r#"{"cmd":"spawn_animal","x":60.0,"y":60.0,"kind":"monkey","count":12,"radius":12}"#
    ));
    assert!(sim.wildlife.animals().len() >= 12);
    for monkey in sim.wildlife.animals() {
        assert_eq!(
            sim.grid.biome_at(monkey.x as i32, monkey.y as i32),
            Biome::Jungle,
            "monkey at ({}, {})",
            monkey.x,
            monkey.y
        );
    }
}
