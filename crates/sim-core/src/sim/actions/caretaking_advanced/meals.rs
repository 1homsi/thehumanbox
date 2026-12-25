use super::ActionCtx;
use crate::organism::organism::Organism;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::social::FOOD_RECIPIENT_ENERGY;

pub(super) enum Need {
    Infant,
    Elder,
    Ill,
    Frail,
    Grieving,
}

impl Need {
    fn matches(&self, person: &Organism) -> bool {
        match self {
            Self::Infant => person.age_stage() == AgeStage::Infant,
            Self::Elder => person.age_stage() == AgeStage::Elder,
            Self::Ill => person.sickness.infection() >= 0.15,
            Self::Frail => person.health < 0.45,
            Self::Grieving => person.grief_ticks > 0,
        }
    }
}

pub(super) fn serve(ctx: &mut ActionCtx, need: Need) -> f32 {
    let giver = ctx.org();
    // Share the cooldown with ordinary food sharing. A long decision may
    // attempt the same action many times before anyone moves again.
    if giver.belongings.food() < 2
        || giver.energy < 0.5
        || giver.hydration < 0.35
        || giver.travel.mounted_vehicle().is_some()
        || giver.water_ticks > 0
        || ctx.tick.saturating_sub(giver.last_fed_kin) < 180
    {
        return 0.;
    }
    let people = &ctx.sim.organisms;
    let recipient = ctx
        .kin
        .iter()
        .copied()
        .filter(|&i| {
            let p = &people[i];
            i != ctx.idx
                && p.alive
                && p.health > 0.
                && p.lineage_id == giver.lineage_id
                && p.energy < FOOD_RECIPIENT_ENERGY
                && p.travel.mounted_vehicle().is_none()
                && p.water_ticks == 0
                && (p.x - giver.x).abs().max((p.y - giver.y).abs()) <= 1.
                && need.matches(p)
        })
        .min_by(|&a, &b| people[a].energy.total_cmp(&people[b].energy).then(a.cmp(&b)));
    let Some(i) = recipient else {
        return 0.;
    };
    let name = giver.name.clone();
    let id = giver.id.to_string();
    let tick = ctx.tick;
    let giver = ctx.org_mut();
    giver.belongings.take_food(1);
    giver.last_fed_kin = tick;
    let p = &mut ctx.sim.organisms[i];
    // One carried meal, the same energy as eating it from one's own pack.
    p.energy += 0.30;
    p.comfort = (p.comfort + 0.03).min(1.);
    p.log_life_rel(
        tick,
        "family",
        format!("{name} helped me eat"),
        Some(id),
        Some(name),
    );
    let detail = format!("helped {} eat a meal", p.name);
    ctx.think(&detail);
    ctx.event("social", &detail);
    0.008
}
