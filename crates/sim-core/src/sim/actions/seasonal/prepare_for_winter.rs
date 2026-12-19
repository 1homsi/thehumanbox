use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !matches!(ctx.sim.season(), "abundance" | "decline") {
        return 0.0;
    }
    if !crate::sim::seasons::preserve_meal(ctx.org_mut()) {
        return 0.0;
    }
    ctx.think("storing food for the cold months ahead");
    ctx.discover("winter_preparation", "prepared food stores for the coming winter");
    ctx.event("build", "stockpiling provisions before winter arrives");
    0.010
}
