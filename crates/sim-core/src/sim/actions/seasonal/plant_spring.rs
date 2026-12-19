use super::super::agriculture::farm_ops;
use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let crop = farm_ops::crop_for_plot(ctx.sim, ctx.idx, ctx.ix, ctx.iy, ctx.water_near);
    if !crate::sim::civ::land::village_fields::sow_for_autumn(ctx.sim, ctx.idx, ctx.ix, ctx.iy, crop) {
        return 0.0;
    }
    ctx.think(&format!("planting {} in the spring soil", crop.name()));
    ctx.discover("spring_planting", "planted the first spring crop");
    ctx.event("build", "sowed seeds in fertile ground at the start of spring");
    0.010
}
