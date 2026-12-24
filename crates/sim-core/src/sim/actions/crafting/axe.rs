use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::gear::make(ctx, Gear::Axe, "axe", 0.014, "hafting an axe")
}
