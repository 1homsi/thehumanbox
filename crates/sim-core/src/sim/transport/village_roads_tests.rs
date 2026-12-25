use super::*;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;

/// A rock wall with its only gap far to the north: a walk must go round it.
fn walled() -> WorldGrid {
    let mut grid = WorldGrid::new(1);
    for y in 60..140 {
        for x in 60..140 {
            grid.set(x, y, Tile::Grass);
        }
    }
    for y in 70..=130 {
        grid.set(100, y, Tile::Rock);
    }
    grid
}

#[test]
fn a_road_goes_round_a_wall_over_open_ground() {
    let grid = walled();
    let path = plan_road(&grid, [90, 100], [110, 100]).expect("a road round the wall");
    assert_eq!(path.last(), Some(&[110, 100]));
    assert!(path.iter().all(|&[x, y]| grid.get(x, y).walkable()));
    assert!(
        path.iter().any(|&[_, y]| !(70..=130).contains(&y)),
        "the way round goes past the wall's ends"
    );
}

#[test]
fn a_road_does_not_cross_deep_water() {
    let mut grid = WorldGrid::new(1);
    for y in 60..140 {
        for x in 60..140 {
            grid.set(x, y, Tile::Grass);
        }
    }
    for y in 60..140 {
        grid.set(100, y, Tile::Water);
        grid.depth[WorldGrid::idx(100, y)] = 0.5;
    }
    assert!(
        plan_road(&grid, [90, 100], [110, 100]).is_none(),
        "no road over a river with no bridge"
    );
}

#[test]
fn a_bridge_runs_straight_from_bank_to_bank() {
    // A strait four tiles wide, crossed at a slant: the bridge still goes straight across it.
    let mut grid = WorldGrid::new(1);
    for y in 80..140 {
        for x in 80..140 {
            grid.set(x, y, Tile::Grass);
        }
    }
    for y in 80..140 {
        for x in 108..112 {
            grid.set(x, y, Tile::Water);
        }
    }
    let path = plan_bridge(&grid, [100, 100], [120, 112]).expect("a bridge");
    let wet: Vec<[i32; 2]> = path
        .iter()
        .copied()
        .filter(|&[x, y]| grid.get(x, y) == Tile::Water)
        .collect();
    assert_eq!(
        wet.len(),
        4,
        "the bridge spans the strait once, square to it: {wet:?}"
    );
    assert!(
        wet.iter().all(|&[_, y]| y == wet[0][1]),
        "the bridge turns over the water: {wet:?}"
    );
    // Each end of the span lands on the bank straight ahead.
    let first = path.iter().position(|&p| p == wet[0]).unwrap();
    let last = path.iter().position(|&p| p == wet[3]).unwrap();
    assert_eq!(path[first - 1][1], wet[0][1]);
    assert_eq!(path[last + 1][1], wet[3][1]);
}

/// Grass on both banks, and a river `width` tiles wide running north to south at x = 100.
fn river(width: i32) -> WorldGrid {
    let mut grid = WorldGrid::new(1);
    for y in 60..140 {
        for x in 60..140 {
            grid.set(x, y, Tile::Grass);
        }
    }
    for y in 60..140 {
        for x in 100..100 + width {
            grid.set(x, y, Tile::Water);
            grid.depth[WorldGrid::idx(x, y)] = 0.5;
        }
    }
    grid
}

#[test]
fn a_narrow_river_is_crossed_on_a_bridge() {
    let mut grid = river(4);
    assert!(
        plan_road(&grid, [90, 100], [110, 100]).is_none(),
        "no dry way across"
    );
    let path = plan_bridge(&grid, [90, 100], [110, 100]).expect("a bridge over the river");
    assert_eq!(path.last(), Some(&[110, 100]));
    let laid = lay_bridges(&mut grid, &path);
    let wet: Vec<[i32; 2]> = path
        .iter()
        .copied()
        .filter(|p| grid.get(p[0], p[1]) == Tile::Water)
        .collect();
    assert_eq!(
        laid,
        wet.len(),
        "one bridge cell on each tile of water the way crosses"
    );
    assert!(!wet.is_empty());
    for &[x, y] in &wet {
        assert_eq!(grid.road_at(x, y), ROAD_BRIDGE);
        assert!(!grid.wet_at(x, y), "a bridge is walked, not waded");
    }
}

#[test]
fn a_wide_river_is_not_bridged() {
    let grid = river(MAX_SPAN as i32 + 2);
    assert!(
        plan_bridge(&grid, [90, 100], [120, 100]).is_none(),
        "too wide for a bridge"
    );
}

#[test]
fn only_tribes_that_know_roads_are_listed() {
    let mut sim = Simulation::new(3);
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    sim.organisms[0].alive = true;
    sim.organisms[0].lineage_id = "road-builders".to_string().into();
    assert!(lineages_that_build_roads(&sim).is_empty());
    sim.organisms[0].discover("road_building");
    assert!(lineages_that_build_roads(&sim).contains("road-builders"));
}
