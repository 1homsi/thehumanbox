use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    // Keep one working set and at most one spare for a learner.
    if ctx.org().belongings.stone() == 0 || ctx.good("stone_tools") >= 2 {
        return 0.;
    }
    ctx.org_mut().belongings.take_stone(1);
    ctx.org_mut().give_tool("stone_tools");
    let r = ctx.craft("toolmaking", 0.014);
    ctx.think("knapping stone tools");
    r
}
