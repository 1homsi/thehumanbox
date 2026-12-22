use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let here = (ctx.ix, ctx.iy);
    if !ctx.sim.wants_waymark(ctx.idx) {
        // Near home, or in sight of another cairn, a second one tells nobody anything.
        ctx.org_mut().last_mark = Some(here);
        ctx.think("the way is marked here");
        return 0.0;
    }
    if ctx.org().inv_stone == 0 {
        ctx.think("no stone for a cairn");
        return 0.0;
    }
    ctx.org_mut().inv_stone -= 1;
    ctx.org_mut().last_mark = Some(here);
    ctx.sim.raise_waymark(ctx.idx);
    ctx.sim.grid.add_structure(here.0, here.1, 0.015);
    ctx.sim.active_structure_tiles.insert(here);
    ctx.think("stacking a cairn");
    ctx.discover("cairn", "built a navigation cairn");
    0.010
}
