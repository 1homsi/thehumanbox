use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !super::street_kitchen::serve(
        ctx,
        Some(crate::sim::settlements::buildings::BuildingKind::Bakery),
    ) {
        return 0.;
    }
    ctx.think("bake for sale");
    ctx.event("life", "bake for sale");
    0.005
}
