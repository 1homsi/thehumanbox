use super::super::ctx::ActionCtx;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::lessons::close_kin;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let elder = ctx.org();
    if elder.age_stage() != AgeStage::Elder
        || ctx.good("stone_tools") < 2
        || elder.travel.mounted_vehicle().is_some()
    {
        return 0.0;
    }
    let people = &ctx.sim.organisms;
    let pick = ctx
        .near
        .iter()
        .copied()
        .filter_map(|i| {
            let learner = &people[i];
            if !learner.alive
                || learner.travel.mounted_vehicle().is_some()
                || !matches!(learner.age_stage(), AgeStage::Teen | AgeStage::Adult)
                || (learner.x - elder.x).abs().max((learner.y - elder.y).abs()) > 1.
                || learner.has_tool("stone_tools")
            {
                return None;
            }
            let family = close_kin(elder, learner);
            (family || learner.lineage_id == elder.lineage_id).then_some((
                !family,
                learner.age_stage() != AgeStage::Teen,
                i,
            ))
        })
        .min();
    let Some((_, _, i)) = pick else {
        return 0.0;
    };
    let (giver, from) = (elder.name.clone(), elder.id.to_string());
    let (recipient, to) = (people[i].name.clone(), people[i].id.to_string());
    let tick = ctx.tick;
    if !ctx.take_good("stone_tools", 1) {
        return 0.;
    }
    let learner = &mut ctx.sim.organisms[i];
    learner.give_tool("stone_tools");
    learner.log_life_rel(
        tick,
        "family",
        format!("received stone tools from {giver}"),
        Some(from),
        Some(giver),
    );
    let detail = format!("passed stone tools on to {recipient}");
    ctx.org_mut()
        .log_life_rel(tick, "family", detail.clone(), Some(to), Some(recipient));
    ctx.think("passing on my tools");
    ctx.event("legacy", &detail);
    0.010
}
