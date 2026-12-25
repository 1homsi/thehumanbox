use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !ctx.org().has_tool("hand_loom") {
        if ctx.org().belongings.wood() < 2 {
            return 0.;
        }
        ctx.org_mut().belongings.take_wood(2);
        ctx.add_good("hand_loom", 1);
        ctx.think("setting up a loom");
        return ctx.craft("loom", 0.014);
    }
    if ctx.good("cloth") >= 8 || !ctx.take_good("wool", 1) {
        return 0.;
    }
    ctx.add_good("cloth", 1);
    ctx.think("weaving wool into cloth");
    ctx.craft("weaving", 0.014)
}
