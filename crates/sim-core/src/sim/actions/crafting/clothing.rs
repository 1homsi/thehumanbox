use super::super::ctx::ActionCtx;
use crate::sim::people::age_stage::AgeStage;

pub(crate) const COAT: &str = "winter_coat";

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let maker = ctx.org();
    if maker.water_ticks > 0 || maker.travel.mounted_vehicle().is_some() || maker.energy < 0.35 {
        return 0.;
    }
    let material = if maker.has_tool("leather") {
        "leather"
    } else if maker.has_tool("cloth") {
        "cloth"
    } else {
        return 0.;
    };
    // One fitting per decision, even when work repeats in accelerated time.
    if maker.last_coat_tick == Some(ctx.tick) {
        return 0.;
    }
    let child = if matches!(maker.age_stage(), AgeStage::Adult | AgeStage::Elder) {
        ctx.near
            .iter()
            .copied()
            .filter_map(|i| {
                let o = &ctx.sim.organisms[i];
                let parent = o.parent_id == maker.id || o.father_id.as_deref() == Some(maker.id.as_str());
                (o.alive
                    && (parent || o.lineage_id == maker.lineage_id)
                    && matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
                    && !o.has_tool(COAT)
                    && o.water_ticks == 0
                    && o.travel.mounted_vehicle().is_none()
                    && (o.x - maker.x).abs().max((o.y - maker.y).abs()) <= 1.)
                    .then_some((!parent, o.age, i))
            })
            .min()
            .map(|(_, _, i)| i)
    } else {
        None
    };
    let Some(wearer) = child.or_else(|| (!maker.has_tool(COAT)).then_some(ctx.idx)) else {
        return 0.;
    };
    let tick = ctx.tick;
    if !ctx.take_good(material, 1) {
        return 0.;
    }
    ctx.org_mut().last_coat_tick = Some(tick);
    ctx.sim.organisms[wearer].give_tool(COAT);
    if wearer != ctx.idx {
        let maker = ctx.org();
        let (id, name) = (maker.id.to_string(), maker.name.clone());
        ctx.sim.organisms[wearer].log_life_rel(
            tick,
            "family",
            format!("{name} made me a warm coat"),
            Some(id),
            Some(name),
        );
    }
    let r = ctx.craft("clothing", 0.012);
    ctx.think(if wearer == ctx.idx {
        "making a warm coat"
    } else {
        "fitting a child for a warm coat"
    });
    r
}
