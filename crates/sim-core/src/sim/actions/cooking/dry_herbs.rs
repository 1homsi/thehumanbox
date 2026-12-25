use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    // Wild herbs are gathered into the shared food inventory by action 249.
    // Only preserve surplus after the household has learned to identify them.
    if ctx.is_night()
        || ctx.sim.nature.weather().kind != 0
        || !ctx.tile.road_ground()
        || !ctx.org().knowledge.discoveries().contains("medicinal_herbs")
        || ctx.org().belongings.food() < 3
        || ctx.org().energy < 0.55
        || ctx.good("dried_herbs") >= 2
    {
        return 0.0;
    }
    ctx.org_mut().belongings.take_food(1);
    ctx.add_good("dried_herbs", 2);
    ctx.think("drying herbs in the sun");
    ctx.discover("herbalism", "learned to dry herbs");
    0.004
}
