use super::super::ctx::ActionCtx;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;

const SHELF_SPACE: u32 = 6;

/// A household uses the same hut for deposits and withdrawals even when
/// neighboring houses overlap its doorstep. Stock stays behind when moving.
fn pantry(sim: &Simulation, idx: usize) -> Option<usize> {
    let o = &sim.organisms[idx];
    if !o.alive || o.water_ticks > 0 || o.travel.mounted_vehicle().is_some() {
        return None;
    }
    let home = (o.home_x as i32, o.home_y as i32);
    let (x, y) = (o.x as i32, o.y as i32);
    // Avoid a building lookup for hungry travelers far from their home.
    let (width, height) = BuildingKind::Hut.footprint();
    if x.abs_diff(home.0) > u32::from(width) + 1 || y.abs_diff(home.1) > u32::from(height) + 1 {
        return None;
    }
    let mut best = None;
    sim.settlements.buildings().visit_near(home.0, home.1, 1, |i, b| {
        if b.kind == BuildingKind::Hut
            && !b.decorative
            && b.is_operational()
            && b.owner_lineage == Some(o.lineage_id)
        {
            let (x, y) = b.closest_footprint_tile(home.0, home.1);
            let distance = home.0.abs_diff(x) + home.1.abs_diff(y);
            let key = (distance, b.id, i);
            if distance <= 1 && best.is_none_or(|old| key < old) {
                best = Some(key);
            }
        }
        false
    });
    let (_, _, i) = best?;
    let (a, b) = sim.settlements.buildings()[i].closest_footprint_tile(x, y);
    (x.abs_diff(a) + y.abs_diff(b) <= 1).then_some(i)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let o = ctx.org();
    if o.belongings.food() <= 2 || o.energy < 0.55 || o.hydration < 0.35 {
        return 0.;
    }
    let Some(i) = pantry(ctx.sim, ctx.idx) else {
        return 0.;
    };
    let amount = SHELF_SPACE
        .saturating_sub(ctx.sim.settlements.buildings()[i].stock)
        .min(u32::from(o.belongings.food() - 2));
    if amount == 0 {
        return 0.;
    }
    ctx.org_mut().belongings.take_food(amount as u8);
    ctx.sim.settlements.buildings_mut()[i].stock += amount;
    ctx.think("putting grain away at home");
    ctx.discover("grain_storage", "stored grain reserves for the first time");
    ctx.event("life", "put spare grain in the household pantry");
    0.008
}

/// Put one portion in the pouch. Ordinary metabolism handles eating it.
pub(crate) fn take_home_meal(sim: &mut Simulation, idx: usize) {
    let o = &sim.organisms[idx];
    if o.belongings.food() != 0 || o.energy >= 0.45 || o.has_tool("winter_provisions") {
        return;
    }
    let Some(i) = pantry(sim, idx) else {
        return;
    };
    if sim.settlements.buildings()[i].stock > 0 {
        sim.settlements.buildings_mut()[i].stock -= 1;
        sim.organisms[idx].belongings.set_food(1);
        sim.organisms[idx].think("taking a meal from the pantry", sim.tick_count);
    }
}
