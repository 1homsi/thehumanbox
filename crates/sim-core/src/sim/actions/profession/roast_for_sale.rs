use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !super::street_kitchen::serve(ctx, None) {
        return 0.;
    }
    ctx.think("roast for sale");
    ctx.event("life", "roast for sale");
    0.005
}
