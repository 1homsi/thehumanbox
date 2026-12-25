use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.wood() == 0 || ctx.org().belongings.stone() == 0 {
        return 0.0;
    }
    ctx.org_mut().belongings.take_wood(1);
    ctx.org_mut().belongings.take_stone(1);
    ctx.event("build", "constructing a siege weapon from timber and stone");
    ctx.discover("siege_weapon", "built a siege weapon for the first time");
    0.045
}
