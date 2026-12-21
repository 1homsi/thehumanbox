use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::super::self_care::bathe::wash(ctx, false)
}
