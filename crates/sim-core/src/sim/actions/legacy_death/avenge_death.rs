use super::super::ctx::ActionCtx;

/// Someone whose close family was killed turns on the killer, or on the killer's people (civ/society/vengeance.rs).
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let Some(answer) = ctx.sim.who_answers(ctx.idx, &ctx.near) else {
        ctx.think("nobody here to answer for the dead");
        return 0.0;
    };
    let dead = ctx.sim.take_vengeance(ctx.idx, answer);
    ctx.think(&format!("avenging {dead}"));
    0.007
}
