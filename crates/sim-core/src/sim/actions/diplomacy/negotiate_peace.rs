use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let lid = ctx.lid.clone();
    if let Some(mourner) = ctx.sim.owed_blood_price(ctx.idx, &ctx.near) {
        if ctx.sim.pay_blood_price(ctx.idx, mourner) {
            ctx.think("paying for a death our people caused");
            ctx.discover("peacemaking", "paid a grieving family for their dead");
            return 0.012;
        }
    }
    let pick = ctx.near.iter().copied().find(|&k| {
        let o = &ctx.sim.organisms[k];
        o.lineage_id != lid && ctx.sim.organisms[ctx.idx].attitude_toward(&o.lineage_id) < -0.1
    });
    let Some(ki) = pick else {
        ctx.think("hoping for peace");
        return 0.0;
    };
    let their = ctx.sim.organisms[ki].lineage_id;
    ctx.sim.organisms[ctx.idx].update_attitude(&their, 0.12);
    ctx.sim.organisms[ki].update_attitude(&lid, 0.10);
    ctx.think("negotiating peace");
    ctx.discover("peacemaking", "negotiated a truce");
    0.012
}
