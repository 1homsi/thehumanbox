use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let o = ctx.org_mut();
    o.sickness.fade(0.94);
    o.comfort = (o.comfort + 0.02).min(1.0);
    ctx.think("grooming");
    0.002
}
