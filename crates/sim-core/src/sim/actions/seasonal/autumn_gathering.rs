use super::super::ctx::ActionCtx;
use crate::organism::organism::Carried;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.sim.season() != "decline" || ctx.org().room_for(Carried::Food) == 0 || !ctx.take_wild_food(0) {
        return 0.0;
    }
    ctx.think("gathering autumn fruits and berries");
    ctx.discover("gathering_tradition", "established an autumn gathering tradition");
    0.008
}
