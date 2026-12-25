use super::super::ctx::ActionCtx;
use crate::organism::organism::Carried;
use crate::sim::settlements::buildings::BuildingKind;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let o = ctx.org();
    if ctx.is_night()
        || o.room_for(Carried::Food) == 0
        || o.water_ticks > 0
        || o.travel.mounted_vehicle().is_some()
    {
        return 0.;
    }
    let mut best = None;
    ctx.sim
        .settlements
        .buildings()
        .visit_near(ctx.ix, ctx.iy, 1, |i, b| {
            if b.kind == BuildingKind::Pen
                && b.is_operational()
                && b.stock > 0
                && b.owner_lineage == Some(o.lineage_id)
            {
                let (x, y) = b.closest_footprint_tile(ctx.ix, ctx.iy);
                let distance = x.abs_diff(ctx.ix) + y.abs_diff(ctx.iy);
                let key = (distance, b.id, i);
                if distance <= 1 && best.is_none_or(|old| key < old) {
                    best = Some(key);
                }
            }
            false
        });
    let Some((_, _, i)) = best else {
        return 0.;
    };
    ctx.sim.settlements.buildings_mut()[i].stock -= 1;
    ctx.org_mut().belongings.add_food(1);
    ctx.think("collecting eggs from the pen");
    ctx.discover("egg_collection", "gathered eggs for the household");
    0.007
}
