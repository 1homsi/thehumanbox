use super::super::ctx::ActionCtx;
use super::{start_project, ProjectSpec};
use crate::sim::settlements::buildings::BuildingKind;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    start_project(
        ctx,
        ProjectSpec {
            kind: BuildingKind::Shrine,
            thought: "building a shrine",
            reward: 0.008,
        },
    )
}
