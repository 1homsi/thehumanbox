use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.wood() == 0 {
        return 0.0;
    }
    ctx.org_mut().belongings.take_wood(1);
    ctx.event("build", "constructing a fortified war camp");
    ctx.discover("war_camp", "established the first war camp");
    0.012
}
