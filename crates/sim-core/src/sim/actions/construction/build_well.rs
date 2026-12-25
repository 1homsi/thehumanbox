use super::super::ctx::ActionCtx;
use super::start_project;
use crate::sim::settlements::buildings::BuildingKind;
use crate::world::tiles::Tile;

/// Nobody digs a new well within this many tiles of a standing one.
pub(crate) const WELL_SPACING: i32 = 10;

/// True when a standing well, finished or still being dug, is close enough
/// to draw from.
pub(crate) fn well_within_reach(sim: &crate::sim::simulation::Simulation, x: i32, y: i32) -> bool {
    sim.settlements.buildings().iter().any(|b| {
        b.kind == BuildingKind::Well && !b.is_ruined() && (b.x - x).abs() + (b.y - y).abs() <= WELL_SPACING
    })
}

pub(super) fn dig(ctx: &mut ActionCtx, deep: bool) -> f32 {
    if well_within_reach(ctx.sim, ctx.ix, ctx.iy) {
        ctx.think("the well is close enough");
        return 0.0;
    }
    let chance = if deep { 0.30 } else { 0.4 };
    if !matches!(ctx.tile, Tile::Sand | Tile::Grass) || !ctx.chance(chance) {
        if deep {
            ctx.think("digging deeper");
        }
        return 0.0;
    }
    if deep {
        start_project(ctx, BuildingKind::Well, "striking groundwater", 0.04)
    } else {
        start_project(ctx, BuildingKind::Well, "digging a well", 0.05)
    }
}
