use super::super::{ctx::ActionCtx, sightings};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    sightings::look(ctx, 2168, "find water signs")
}
