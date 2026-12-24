use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::gear::make(ctx, Gear::Hook, "fishing-hook", 0.010, "knapping a fishhook")
}
