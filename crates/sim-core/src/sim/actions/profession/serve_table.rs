use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !super::street_kitchen::serve(
        ctx,
        Some(crate::sim::settlements::buildings::BuildingKind::Restaurant),
    ) {
        return 0.;
    }
    ctx.think("serve table");
    ctx.event("life", "serve table");
    0.005
}
