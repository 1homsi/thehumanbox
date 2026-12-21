use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::rest_deeply::rest(ctx, false)
}
