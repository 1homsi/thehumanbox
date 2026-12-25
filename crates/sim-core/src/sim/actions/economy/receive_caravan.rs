use super::super::ctx::ActionCtx;
use crate::sim::adapters::economy::receive_due;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let lineage_id = ctx.lid.clone();
    if !receive_due(ctx.sim, &lineage_id) {
        ctx.think("no caravan has reached this lineage and is ready to unload");
        return 0.0;
    }

    ctx.think("receiving caravan goods");
    0.008
}
