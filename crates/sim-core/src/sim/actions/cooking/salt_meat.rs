use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !super::preserve(ctx, super::Preservation::Salt) {
        return 0.0;
    }
    ctx.think("salting meat");
    ctx.discover("salt-curing", "learned to salt meat");
    0.008
}
