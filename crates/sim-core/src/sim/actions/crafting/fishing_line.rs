use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::gear::make(ctx, Gear::Hook, "fishing-line", 0.008, "twisting a fishing line")
}
