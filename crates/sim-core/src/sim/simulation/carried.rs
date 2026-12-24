use std::cell::RefCell;

use crate::organism::organism::DIRECTIONS;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;

const RADIUS: i32 = 40;
const SIDE: usize = (RADIUS * 2 + 1) as usize;
const FORDABLE: f32 = 0.18;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Want {
    Food,
    Water,
    CleanWater,
    Catch,
    /// Out of the water, for someone in it.
    Land,
    /// Ground no flood covers.
    Dry,
}

struct Scratch {
    seen: Vec<u32>,
    from: Vec<u8>,
    stamp: u32,
    queue: Vec<(i32, i32)>,
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch {
        seen: vec![0; SIDE * SIDE],
        from: vec![0; SIDE * SIDE],
        stamp: 0,
        queue: Vec::new(),
    });
}

fn passable(grid: &WorldGrid, x: i32, y: i32) -> bool {
    if !WorldGrid::in_bounds(x, y) {
        return false;
    }
    let tile = grid.get(x, y);
    tile.walkable() && tile != Tile::Fire && !(grid.is_wet(tile, x, y) && grid.depth_at(x, y) > FORDABLE)
}

fn swimmable(grid: &WorldGrid, x: i32, y: i32) -> bool {
    let tile = grid.get(x, y);
    WorldGrid::in_bounds(x, y) && tile.walkable() && tile != Tile::Fire
}

pub(crate) struct Way {
    pub(crate) steps: Vec<(i32, i32)>,
    pub(crate) found: bool,
}

pub(crate) fn way_to_nearest(
    grid: &WorldGrid,
    start: (i32, i32),
    want: Want,
    radius: i32,
    most: usize,
    otherwise: Option<(i32, i32)>,
) -> Way {
    let radius = radius.clamp(1, RADIUS);
    SCRATCH.with(|scratch| {
        let scratch = &mut *scratch.borrow_mut();
        scratch.stamp = scratch.stamp.wrapping_add(1);
        if scratch.stamp == 0 {
            scratch.seen.fill(0);
            scratch.stamp = 1;
        }
        let stamp = scratch.stamp;
        let index =
            |x: i32, y: i32| ((y - start.1 + RADIUS) as usize) * SIDE + (x - start.0 + RADIUS) as usize;
        scratch.queue.clear();
        scratch.queue.push(start);
        scratch.seen[index(start.0, start.1)] = stamp;
        scratch.from[index(start.0, start.1)] = u8::MAX;
        let mut head = 0;
        let mut found = None;
        let mut nearest = (i32::MAX, start);
        while head < scratch.queue.len() && head < most {
            let (x, y) = scratch.queue[head];
            head += 1;
            let left = match otherwise {
                Some(place) => (place.0 - x).abs().max((place.1 - y).abs()),
                None => -(head as i32),
            };
            if left < nearest.0 {
                nearest = (left, (x, y));
            }
            let tile = grid.get(x, y);
            if match want {
                Want::Water | Want::CleanWater => false,
                Want::Land => !grid.is_wet(tile, x, y),
                Want::Dry => !grid.is_wet(tile, x, y) && tile != Tile::Flooded,
                Want::Food | Want::Catch => tile == Tile::Food,
            } {
                found = Some((x, y));
                break;
            }
            let mut beside_water = false;
            for (dir, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
                let (nx, ny) = (x + dx, y + dy);
                if (dx, dy) == (0, 0) || (nx - start.0).abs() > radius || (ny - start.1).abs() > radius {
                    continue;
                }
                let drinkable = match want {
                    Want::Water | Want::Catch => grid.get(nx, ny) == Tile::Water,
                    Want::CleanWater => {
                        matches!(grid.get(nx, ny), Tile::Water | Tile::Ice) && !grid.looks_foul(nx, ny)
                    }
                    _ => false,
                };
                if drinkable {
                    beside_water = true;
                    break;
                }
                let at = index(nx, ny);
                let open = if want == Want::Land {
                    swimmable(grid, nx, ny)
                } else {
                    passable(grid, nx, ny)
                };
                if scratch.seen[at] == stamp || !open {
                    continue;
                }
                scratch.seen[at] = stamp;
                scratch.from[at] = dir as u8;
                scratch.queue.push((nx, ny));
            }
            if beside_water {
                found = Some((x, y));
                break;
            }
        }
        let mut at = found.unwrap_or(nearest.1);
        let mut way = Vec::new();
        while at != start {
            way.push(at);
            let (dx, dy) = DIRECTIONS[usize::from(scratch.from[index(at.0, at.1)])];
            at = (at.0 - dx, at.1 - dy);
        }
        way.reverse();
        Way {
            steps: way,
            found: found.is_some(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> WorldGrid {
        let mut grid = WorldGrid::new(3);
        for x in 80..140 {
            for y in 80..140 {
                grid.set(x, y, Tile::Grass);
            }
        }
        grid
    }

    #[test]
    fn the_way_goes_round_deep_water_to_the_food_behind_it() {
        let mut grid = field();
        for y in 90..=110 {
            grid.set(104, y, Tile::Water);
            let i = WorldGrid::idx(104, y);
            grid.depth[i] = 1.0;
        }
        grid.set(108, 100, Tile::Food);
        let way = way_to_nearest(&grid, (100, 100), Want::Food, 40, 4000, None);
        assert!(way.found);
        let way = way.steps;
        assert_eq!(way.last(), Some(&(108, 100)));
        assert!(way.len() > 8);
        assert!(way.iter().all(|&(x, y)| grid.get(x, y) != Tile::Water));
        let mut at = (100, 100);
        for &next in &way {
            assert!((next.0 - at.0).abs() <= 1 && (next.1 - at.1).abs() <= 1);
            at = next;
        }
    }

    #[test]
    fn the_thirsty_stop_at_the_shore_and_with_none_in_reach_head_for_the_place_given() {
        let mut grid = field();
        let dry = way_to_nearest(&grid, (100, 100), Want::Water, 12, 4000, Some((100, 130)));
        assert!(!dry.found);
        assert_eq!(dry.steps.last(), Some(&(100, 112)));
        for y in 90..=110 {
            grid.set(106, y, Tile::Water);
            let i = WorldGrid::idx(106, y);
            grid.depth[i] = 1.0;
        }
        let way = way_to_nearest(&grid, (100, 100), Want::Water, 12, 4000, None);
        assert!(way.found);
        assert_eq!(way.steps.last().map(|p| p.0), Some(105));
        let there = way_to_nearest(&grid, (105, 100), Want::Water, 12, 4000, None);
        assert!(there.found && there.steps.is_empty());
    }
}
