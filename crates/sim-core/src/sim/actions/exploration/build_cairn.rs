use super::super::ctx::ActionCtx;

/// Stack a stone where they stand. The first, where a cairn would help someone, raises one that guides.
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().inv_stone == 0 {
        ctx.think("no stone for a cairn");
        return 0.0;
    }
    if ctx.sim.wants_waymark(ctx.idx) {
        ctx.sim.raise_waymark(ctx.idx);
    }
    stack(ctx);
    0.004
}

/// Leave a cairn, and go on. Near home, or in sight of another, a second one tells nobody anything.
pub fn leave(ctx: &mut ActionCtx) -> f32 {
    if !ctx.sim.wants_waymark(ctx.idx) {
        ctx.think("the way is marked here");
        return 0.0;
    }
    if ctx.org().inv_stone == 0 {
        ctx.think("no stone for a cairn");
        return 0.0;
    }
    ctx.sim.raise_waymark(ctx.idx);
    stack(ctx);
    0.010
}

fn stack(ctx: &mut ActionCtx) {
    let here = (ctx.ix, ctx.iy);
    let o = ctx.org_mut();
    o.inv_stone -= 1;
    o.last_mark = Some(here);
    ctx.sim.grid.add_structure(here.0, here.1, 0.015);
    ctx.sim.settlements.active_structure_tiles.insert(here);
    ctx.think("stacking a cairn");
    ctx.discover("cairn", "built a navigation cairn");
}
