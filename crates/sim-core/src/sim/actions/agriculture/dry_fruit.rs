use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    use super::super::cooking::{preserve, Preservation};
    if !preserve(ctx, Preservation::Dry) {
        return 0.0;
    }
    ctx.think("drying fruit for winter");
    ctx.discover("food_preservation", "preserved food by drying for the first time");
    0.008
}
