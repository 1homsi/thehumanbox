use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let has_mats =
        ctx.sim.organisms[ctx.idx].belongings.food() > 0 && ctx.sim.organisms[ctx.idx].belongings.wood() > 0;
    if !has_mats {
        ctx.think("need food and wood to mix antidote");
        return 0.0;
    }
    ctx.sim.organisms[ctx.idx].belongings.take_food(1);
    ctx.sim.organisms[ctx.idx].belongings.take_wood(1);
    {
        let me = &mut ctx.sim.organisms[ctx.idx];
        me.sickness.ease(0.15);
        me.health = (me.health + 0.05).min(1.0);
    }
    ctx.think("mixing an antidote");
    ctx.discover(
        "antidote_mixture",
        "mixed a powerful antidote from gathered materials",
    );
    0.015
}
