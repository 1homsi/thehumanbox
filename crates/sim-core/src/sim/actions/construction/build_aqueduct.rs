use super::super::ctx::ActionCtx;
use super::{start_project, ProjectSpec};
use crate::sim::settlements::buildings::BuildingKind;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !ctx.water_near {
        return 0.0;
    }
    start_project(
        ctx,
        ProjectSpec {
            kind: BuildingKind::Aqueduct,
            thought: "laying an aqueduct",
            reward: 0.012,
        },
    )
}
