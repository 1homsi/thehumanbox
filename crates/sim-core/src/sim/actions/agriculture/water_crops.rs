use super::super::ctx::ActionCtx;
use super::farm_ops::FarmCare;
use crate::sim::actions::agriculture::farm_ops;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !ctx.water_near {
        return 0.0;
    }
    let has_irrigation = ctx.sim.organisms[ctx.idx]
        .knowledge
        .discoveries()
        .contains("irrigation_farming")
        || ctx.sim.organisms[ctx.idx]
            .knowledge
            .discoveries()
            .contains("irrigation");
    if !farm_ops::tend_crop(
        ctx.sim,
        ctx.idx,
        ctx.ix,
        ctx.iy,
        FarmCare::Water {
            irrigated: has_irrigation,
        },
    ) {
        return 0.0;
    }
    ctx.practised(crate::organism::skills::Skill::Farming, true);
    ctx.think("watering the crops");
    ctx.discover("irrigation_farming", "discovered irrigation farming");
    0.012
}
