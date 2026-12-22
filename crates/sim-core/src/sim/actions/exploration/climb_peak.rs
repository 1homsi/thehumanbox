use super::super::ctx::ActionCtx;
use crate::sim::simulation::waymarks::HIGH_GROUND;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let here = ctx.sim.grid.elevation.get(ctx.fidx).copied().unwrap_or(0.0);
    if here <= HIGH_GROUND {
        ctx.think("climbing higher");
        return 0.0;
    }
    if !ctx.sim.look_over(ctx.idx) {
        ctx.think("resting on the heights");
        return 0.0;
    }
    ctx.org_mut().comfort = (ctx.org().comfort + 0.05).min(1.0);
    ctx.think("looking out from the peak");
    ctx.discover("mountaineering", "climbed the highest peak");
    0.006
}
