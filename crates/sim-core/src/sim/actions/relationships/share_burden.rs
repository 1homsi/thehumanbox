use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.kin.is_empty() {
        ctx.think("bearing burdens alone");
        return 0.0;
    }
    let my_food = ctx.sim.organisms[ctx.idx].belongings.food();
    let my_wood = ctx.sim.organisms[ctx.idx].belongings.wood();
    let my_stone = ctx.sim.organisms[ctx.idx].belongings.stone();

    if my_food == 0 && my_wood == 0 && my_stone == 0 {
        ctx.think("nothing to share");
        return 0.0;
    }

    let ki = ctx.kin[0];
    if my_food > 0 {
        ctx.sim.organisms[ctx.idx].belongings.take_food(1);
        ctx.sim.organisms[ki].belongings.add_food(1);
    } else if my_wood > 0 {
        ctx.sim.organisms[ctx.idx].belongings.take_wood(1);
        ctx.sim.organisms[ki].belongings.add_wood(1);
    } else if my_stone > 0 {
        ctx.sim.organisms[ctx.idx].belongings.take_stone(1);
        ctx.sim.organisms[ki].belongings.add_stone(1);
    }
    ctx.sim.organisms[ctx.idx].comfort = (ctx.sim.organisms[ctx.idx].comfort + 0.04).min(1.0);
    ctx.think("sharing the burden with kin");
    ctx.event("social", "redistributed supplies among kin");
    0.006
}
