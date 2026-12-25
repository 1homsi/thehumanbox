use super::super::ctx::ActionCtx;
use super::{start_project, ProjectSpec};
use crate::sim::settlements::buildings::BuildingKind;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !ctx.org().knowledge.discoveries().contains("astronomy") {
        return 0.0;
    }
    start_project(
        ctx,
        ProjectSpec {
            kind: BuildingKind::Observatory,
            thought: "building an observatory",
            reward: 0.018,
        },
    )
}
