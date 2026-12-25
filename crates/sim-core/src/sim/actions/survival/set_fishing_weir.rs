use super::super::ctx::ActionCtx;
use crate::organism::{animal::AnimalKind, organism::Carried, skills::Skill};
use crate::sim::config::DAY_LENGTH;
use crate::world::tiles::Tile;

fn shallow(ctx: &ActionCtx, x: i32, y: i32) -> bool {
    let grid = &ctx.sim.grid;
    grid.get(x, y) == Tile::Water && grid.depth_at(x, y) <= 0.35 && grid.hazard_at(x, y) < 0.45
}

/// An inspection replaces a cast, even when the basket comes up empty.
pub(crate) fn inspect(ctx: &mut ActionCtx) -> Option<f32> {
    let (x, y, set, last) = ctx.org().water.weir()?;
    let now = ctx.tick;
    if now.saturating_sub(set) >= 3 * DAY_LENGTH {
        ctx.org_mut().water.set_weir(None);
        return None;
    }
    if now.saturating_sub(last) < DAY_LENGTH / 4
        || ctx.ix.abs_diff(x) + ctx.iy.abs_diff(y) != 1
        || !safe_bank(ctx)
        || !shallow(ctx, x, y)
        || ctx.org().room_for(Carried::Food) == 0
    {
        return None;
    }
    ctx.org_mut().water.set_weir(Some((x, y, set, now)));
    let caught = ctx
        .sim
        .wildlife
        .animals_mut()
        .iter_mut()
        .filter(|a| {
            a.kind == AnimalKind::Fish
                && a.alive
                && !a.away
                && !a.is_tame()
                && !a.is_young(now)
                && (a.x as i32, a.y as i32) == (x, y)
        })
        .min_by_key(|a| a.id);
    let Some(fish) = caught else {
        ctx.think("checking an empty fish basket");
        return Some(0.);
    };
    fish.alive = false;
    ctx.org_mut().belongings.add_food(1);
    ctx.practised(Skill::Fishing, true);
    ctx.think("taking a fish from the weir");
    ctx.discover("fishing", "landed a fish in a basket");
    Some(0.02)
}

fn safe_bank(ctx: &ActionCtx) -> bool {
    ctx.tile.road_ground()
        && !ctx.is_night()
        && ctx.sim.nature.weather().kind < 2
        && ctx.org().water_ticks == 0
        && ctx.org().travel.mounted_vehicle().is_none()
        && ctx.sim.grid.hazard_at(ctx.ix, ctx.iy) < 0.45
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if let Some(reward) = inspect(ctx) {
        return reward;
    }
    if ctx.org().water.weir().is_some()
        || ctx.good("fish_basket") == 0
        || ctx.org().belongings.wood() == 0
        || !safe_bank(ctx)
    {
        return 0.;
    }
    let Some((x, y)) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(dx, dy)| (ctx.ix + dx, ctx.iy + dy))
        .find(|&(x, y)| shallow(ctx, x, y))
    else {
        return 0.;
    };
    let now = ctx.tick;
    ctx.take_good("fish_basket", 1);
    ctx.org_mut().belongings.take_wood(1);
    ctx.org_mut().water.set_weir(Some((x, y, now, now)));
    ctx.think("staking a fish basket in the shallows");
    ctx.event("life", "set a fishing weir");
    0.005
}
