use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    build(ctx, false)
}

/// Makes a raft or a canoe and leaves it on the bank (see `sim/transport/own_boats.rs`). A family with a boat
/// already, or a bank with nothing to cross to, uses no wood: they only practise the craft.
pub(super) fn build(ctx: &mut ActionCtx, raft: bool) -> f32 {
    if !ctx.water_near || ctx.org().belongings.wood() == 0 {
        ctx.think("needing wood and water");
        return 0.0;
    }
    let built = ctx.sim.leave_boat(ctx.idx, raft);
    if built {
        ctx.org_mut().belongings.take_wood(1);
    }
    let (name, thought, reward) = if raft {
        ("raft", "lashing a raft", 0.016)
    } else {
        ("canoe", "hollowing a canoe", 0.018)
    };
    let r = ctx.craft(name, reward);
    ctx.think(thought);
    if built {
        ctx.event("build", &format!("left a new {name} on the bank"));
    }
    r
}
