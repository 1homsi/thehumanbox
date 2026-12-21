use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    use super::super::cooking::{preserve, Preservation};
    if !preserve(ctx, Preservation::Smoke) {
        return 0.0;
    }
    ctx.think("smoking meat");
    ctx.discover("preservation", "learned to preserve food");
    0.008
}
