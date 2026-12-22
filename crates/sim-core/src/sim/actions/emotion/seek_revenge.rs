use super::super::ctx::ActionCtx;

/// A grudge is kept against people one already resents or who killed one's kin, not against any passer-by.
const RESENTED: f32 = -0.1;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let lid = ctx.lid.clone();
    let wronged_by = ctx.sim.who_answers(ctx.idx, &ctx.near).map(|a| a.who);
    let resented = |&k: &usize| {
        let them = ctx.sim.organisms[k].lineage_id;
        them != lid && ctx.org().attitude_toward(&them) < RESENTED
    };
    let pick = wronged_by
        .filter(|&k| ctx.sim.organisms[k].lineage_id != lid)
        .or_else(|| ctx.near.iter().copied().find(resented));
    let Some(ki) = pick else {
        ctx.think("no enemy in sight");
        return 0.0;
    };
    let their_lid = ctx.sim.organisms[ki].lineage_id;
    ctx.sim.organisms[ctx.idx].update_attitude(&their_lid, -0.15);
    ctx.think("harbouring a burning grudge");
    ctx.event("warfare", "plotted revenge against a rival group");
    0.003
}
