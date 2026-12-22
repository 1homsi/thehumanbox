use super::super::ctx::ActionCtx;

/// A leader or council member takes the tribe to war with the people of a stranger near (warfare/parley.rs).
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let lid = ctx.lid.clone();
    let pick = ctx
        .near
        .iter()
        .copied()
        .find(|&k| ctx.sim.organisms[k].lineage_id != lid);
    let Some(ki) = pick else {
        ctx.think("no enemy lineage to declare war on");
        return 0.0;
    };
    let their = ctx.sim.organisms[ki].lineage_id;
    match ctx.sim.proclaim_war(ctx.idx, &their) {
        Err(why) => {
            ctx.think(why);
            0.0
        }
        Ok(broken) => {
            ctx.think("declaring war");
            let broken = if broken > 0 { ", breaking a treaty" } else { "" };
            let them = ctx.sim.tribe_name(&their);
            ctx.event("warfare", &format!("declared war on the {them}{broken}"));
            0.01
        }
    }
}
