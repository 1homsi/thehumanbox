use super::super::{ctx::ActionCtx, sightings};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    sightings::look(ctx, 911, "spot rabbit")
}
