use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::gear::make(ctx, Gear::Basket, "basket", 0.010, "weaving a basket")
}
