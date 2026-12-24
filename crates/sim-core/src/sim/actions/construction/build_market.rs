use super::super::ctx::ActionCtx;
use super::{start_project, ProjectSpec};
use crate::sim::settlements::buildings::BuildingKind;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.kin.is_empty() {
        return 0.0;
    }
    start_project(
        ctx,
        ProjectSpec {
            kind: BuildingKind::Market,
            thought: "setting up a market",
            reward: 0.012,
        },
    )
}
