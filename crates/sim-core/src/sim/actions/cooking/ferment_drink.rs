use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.food() == 0 {
        return 0.0;
    }
    let o = ctx.org_mut();
    o.belongings.take_food(1);
    o.comfort = (o.comfort + 0.05).min(1.0);
    let cur = o.belongings.tools().get("ale").copied().unwrap_or(0);
    o.belongings
        .tools_mut()
        .insert("ale".to_string(), (cur + 1).min(15));
    ctx.think("fermenting a drink");
    ctx.discover("fermentation", "fermented the first drink");
    0.008
}
