use super::super::ctx::ActionCtx;
use crate::world::grid::TrailKind;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let (ix, iy) = (ctx.ix, ctx.iy);
    ctx.sim.grid.leave_trail(ix, iy, TrailKind::Path, 1.8);
    ctx.sim.grid.add_structure(ix, iy, 0.015);
    ctx.sim.settlements.active_structure_tiles_mut().insert((ix, iy));
    ctx.think("claiming this land");
    ctx.discover("territory", "claimed new territory");
    let lid = ctx.lid.clone();
    ctx.sim.claim_territory(&lid, ix, iy, 3);
    0.008
}
