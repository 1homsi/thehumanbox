use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.water() == 0
        || ctx.org().hydration > 0.82
        || !super::safe_hearth(&ctx.sim.grid, ctx.ix, ctx.iy)
    {
        return 0.0;
    }
    let o = ctx.org_mut();
    o.belongings.take_water(1);
    o.hydration = (o.hydration + 0.18).min(1.0);
    ctx.think("boiling water clean");
    ctx.discover("sanitation", "learned to boil water");
    0.007
}
