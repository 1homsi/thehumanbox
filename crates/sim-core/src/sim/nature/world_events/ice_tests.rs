use crate::world::grid::WorldGrid;

use super::*;

/// A strip of shallow water (dry land on its north side) and a deep patch of water well inside a lake.
fn lake() -> WorldGrid {
    let mut grid = WorldGrid::new(42);
    for x in 0..WIDTH as i32 {
        for y in 0..HEIGHT as i32 {
            grid.set(x, y, Tile::Grass);
        }
    }
    for x in 100..120 {
        grid.set(x, 50, Tile::Water);
        grid.set(x, 51, Tile::Water);
    }
    for x in 200..210 {
        for y in 200..210 {
            grid.set(x, y, Tile::Water);
        }
    }
    grid
}

#[test]
fn shallow_water_freezes_in_the_cold_and_deep_water_does_not() {
    use rand::SeedableRng;
    let mut grid = lake();
    let mut rng = rand::rngs::StdRng::seed_from_u64(3);
    for pass in 1..=300 {
        tick_ice(&mut grid, -12.0, pass * ICE_EVERY, &mut rng);
    }
    assert!(
        (100..120).any(|x| grid.get(x, 50) == Tile::Ice),
        "the shore freezes"
    );
    assert_eq!(grid.get(205, 205), Tile::Water, "deep water stays open");
}

#[test]
fn ice_melts_back_to_water_when_it_warms() {
    use rand::SeedableRng;
    let mut grid = lake();
    let mut rng = rand::rngs::StdRng::seed_from_u64(5);
    for x in 100..120 {
        grid.set(x, 50, Tile::Ice);
    }
    for pass in 1..=400 {
        tick_ice(&mut grid, 3.0, pass * ICE_EVERY, &mut rng);
    }
    assert!(
        (100..120).all(|x| grid.get(x, 50) == Tile::Water),
        "the ice melts"
    );
}

#[test]
fn the_gap_between_freezing_and_thawing_holds_the_ice() {
    use rand::SeedableRng;
    let mut grid = lake();
    let mut rng = rand::rngs::StdRng::seed_from_u64(9);
    grid.set(110, 50, Tile::Ice);
    for pass in 1..=200 {
        tick_ice(&mut grid, -4.0, pass * ICE_EVERY, &mut rng);
    }
    assert_eq!(
        grid.get(110, 50),
        Tile::Ice,
        "a decline season neither freezes nor thaws"
    );
}
