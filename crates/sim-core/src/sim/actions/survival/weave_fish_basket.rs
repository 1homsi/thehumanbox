use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.wood() == 0 || ctx.good("fish_basket") > 0 || ctx.org().water_ticks > 0 {
        return 0.;
    }
    ctx.org_mut().belongings.take_wood(1);
    ctx.add_good("fish_basket", 1);
    ctx.think("weaving a fish basket");
    ctx.discover("basket", "wove a basket for fishing");
    0.005
}
