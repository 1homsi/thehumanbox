use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    super::gear::make(ctx, Gear::Net, "net", 0.012, "knotting a net")
}
