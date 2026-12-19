use super::super::{cooking::share_meal, ctx::ActionCtx};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    share_meal::serve(ctx, true)
}
