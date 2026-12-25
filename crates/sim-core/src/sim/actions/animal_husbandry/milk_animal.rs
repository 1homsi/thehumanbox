use super::super::ctx::ActionCtx;
use crate::organism::{
    animal::{AnimalKind, HUNGRY_ENERGY},
    organism::Carried,
};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    collect(ctx, None)
}

pub(crate) fn collect(ctx: &mut ActionCtx, species: Option<AnimalKind>) -> f32 {
    let o = ctx.org();
    if o.room_for(Carried::Food) == 0 || o.water_ticks > 0 || o.travel.mounted_vehicle().is_some() {
        return 0.;
    }
    let pick = ctx
        .sim
        .wildlife
        .animals()
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            matches!(a.kind, AnimalKind::Cow | AnimalKind::Goat)
                && species.is_none_or(|kind| kind == a.kind)
                && a.alive
                && !a.away
                && !a.sleeping
                && !a.milk_collected
                && a.is_kept()
                && a.keeper.as_deref() == Some(o.lineage_id.as_str())
                && !a.is_young(ctx.tick)
                && a.energy > HUNGRY_ENERGY
                && (a.x - o.x).abs().max((a.y - o.y).abs()) <= 1.
        })
        .min_by_key(|(_, a)| a.id)
        .map(|(i, _)| i);
    let Some(i) = pick else {
        return 0.;
    };
    let a = &mut ctx.sim.wildlife.animals_mut()[i];
    a.milk_collected = true;
    let cow = a.kind == AnimalKind::Cow;
    ctx.org_mut().belongings.add_food(1);
    ctx.think(if cow { "milking a cow" } else { "milking a goat" });
    ctx.discover("milking", "collected fresh milk from the herd");
    0.008
}
