use super::super::ctx::ActionCtx;
use super::farm_ops::FarmCare;
use crate::sim::actions::agriculture::farm_ops;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !farm_ops::tend_crop(ctx.sim, ctx.idx, ctx.ix, ctx.iy, FarmCare::Weed) {
        return 0.0;
    }
    ctx.practised(crate::organism::skills::Skill::Farming, true);
    ctx.think("tending crops");
    ctx.discover("horticulture", "learned careful crop tending");
    0.006
}
