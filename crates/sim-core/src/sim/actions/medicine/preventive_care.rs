use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    {
        let me = &mut ctx.sim.organisms[ctx.idx];
        me.sickness.ease(0.05);
        me.health = (me.health + 0.02).min(1.0);
    }
    ctx.think("staying healthy");
    0.005
}
