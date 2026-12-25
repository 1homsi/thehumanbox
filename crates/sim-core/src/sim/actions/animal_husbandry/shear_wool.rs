use super::super::ctx::ActionCtx;
use crate::organism::animal::{AnimalKind, HUNGRY_ENERGY};
use crate::sim::config::SEASON_LENGTH;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let o = ctx.org();
    if !matches!(ctx.sim.season(), "recovery" | "abundance")
        || ctx.is_night()
        || ctx.sim.nature.weather().kind != 0
        || o.travel.mounted_vehicle().is_some()
        || o.water_ticks > 0
        || o.energy < 0.35
        || ctx.good("wool") >= 8
    {
        return 0.;
    }
    let sheep = ctx
        .sim
        .wildlife
        .animals()
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            a.kind == AnimalKind::Sheep
                && a.alive
                && !a.away
                && !a.sleeping
                && a.keeper.as_deref() == Some(o.lineage_id.as_str())
                && !a.is_young(ctx.tick)
                && a.energy > HUNGRY_ENERGY
                && a.fleece_ready_tick <= ctx.tick
                && (a.x - o.x).abs().max((a.y - o.y).abs()) <= 1.
        })
        .min_by_key(|(_, a)| a.id)
        .map(|(i, _)| i);
    let Some(i) = sheep else {
        return 0.;
    };
    // Regrowth follows the sheep through changes of keeper and save/reload.
    ctx.sim.wildlife.animals_mut()[i].fleece_ready_tick = ctx.tick.saturating_add(4 * SEASON_LENGTH);
    ctx.add_good("wool", 1);
    ctx.think("shearing wool for weaving");
    ctx.discover("shearing", "gathered a fleece from the flock");
    0.008
}
