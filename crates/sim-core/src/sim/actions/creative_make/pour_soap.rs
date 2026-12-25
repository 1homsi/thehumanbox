use super::super::ctx::ActionCtx;
use crate::world::tiles::Tile;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    // Keep the last drink and make only a small household supply.
    if ctx.org().belongings.water() < 2 || ctx.good("soap") >= 2 || !ctx.tile.road_ground() {
        return 0.;
    }
    let mut hearth = false;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        match ctx.sim.grid.get(ctx.ix + dx, ctx.iy + dy) {
            Tile::Campfire => hearth = true,
            Tile::Fire => return 0.,
            _ => {}
        }
    }
    if !hearth || !ctx.take_good("fat", 1) {
        return 0.;
    }
    ctx.org_mut().belongings.take_water(1);
    ctx.add_good("soap", 2);
    ctx.think("making soap by the hearth");
    0.005
}
