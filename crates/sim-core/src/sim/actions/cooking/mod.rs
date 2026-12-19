pub mod bake_bread;
pub mod boil_water;
pub mod brew_tea;
pub mod dry_herbs;
pub mod ferment_drink;
pub mod grind_grain;
pub mod salt_meat;
pub mod share_meal;
pub mod stockpile_food;
pub mod taste_test;

use super::ctx::ActionCtx;
use crate::world::{grid::WorldGrid, tiles::Tile};

/// The planner and the cook must agree about which hearth is within reach.
pub(crate) fn safe_hearth(grid: &WorldGrid, x: i32, y: i32) -> bool {
    let tile = grid.get(x, y);
    if !(tile.road_ground() || tile == Tile::Campfire) || grid.hazard_at(x, y) >= 0.45 {
        return false;
    }
    let mut found = tile == Tile::Campfire;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        match grid.get(x + dx, y + dy) {
            Tile::Fire => return false,
            Tile::Campfire => found = true,
            _ => {}
        }
    }
    found
}
use crate::sim::buildings::BuildingKind;
use crate::world::tiles::Tile;

fn at_workplace(ctx: &ActionCtx, kinds: &[BuildingKind]) -> bool {
    ctx.sim.buildings.any_near(ctx.ix, ctx.iy, 1, |b| {
        if !kinds.contains(&b.kind) || !b.is_operational() || b.owner_lineage != Some(ctx.org().lineage_id) {
            return false;
        }
        let (x, y) = b.closest_footprint_tile(ctx.ix, ctx.iy);
        x.abs_diff(ctx.ix) + y.abs_diff(ctx.iy) <= 1
    })
}

fn safe_to_cook(ctx: &ActionCtx) -> bool {
    (ctx.tile.road_ground() || ctx.tile == Tile::Campfire)
        && ctx.org().mounted_vehicle.is_none()
        && ctx.sim.grid.hazard_at(ctx.ix, ctx.iy) < 0.45
        && ![(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .any(|(dx, dy)| ctx.sim.grid.get(ctx.ix + dx, ctx.iy + dy) == Tile::Fire)
}

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        141 => boil_water::apply(ctx),
        142 => bake_bread::apply(ctx),
        143 => ferment_drink::apply(ctx),
        144 => dry_herbs::apply(ctx),
        145 => salt_meat::apply(ctx),
        146 => stockpile_food::apply(ctx),
        147 => share_meal::apply(ctx),
        148 => brew_tea::apply(ctx),
        149 => grind_grain::apply(ctx),
        150 => taste_test::apply(ctx),
        _ => 0.0,
    }
}
