use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let target = ctx
        .kin
        .iter()
        .find(|&&ki| ctx.sim.organisms[ki].sickness.infection() > 0.3)
        .copied();
    let Some(ti) = target else {
        return 0.0;
    };
    ctx.sim.organisms[ti].sickness.ease(0.1);
    ctx.event("ritual", "performing a ritual exorcism to drive out sickness");
    0.012
}
