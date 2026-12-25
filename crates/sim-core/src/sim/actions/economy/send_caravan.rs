use super::super::ctx::ActionCtx;
use crate::sim::adapters::economy::dispatch_caravan;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if dispatch_caravan(ctx.sim, ctx.idx) {
        ctx.think("dispatching goods along an established trade route");
        return 0.008;
    }

    ctx.think("no open route has capacity for the goods currently carried");
    0.0
}
