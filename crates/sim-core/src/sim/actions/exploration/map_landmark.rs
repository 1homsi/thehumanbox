use super::super::ctx::ActionCtx;
use crate::organism::memory::{MemoryEntry, MemoryKind};
use crate::organism::mind::chebyshev;
use crate::sim::transport::waymarks::{HIGH_GROUND, SPACING};

/// Remember a rock, a hill or a shore as a place to steer by. It says nothing about food.
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let here = (ctx.ix, ctx.iy);
    let height = ctx.sim.grid.elevation.get(ctx.fidx).copied().unwrap_or(0.0);
    let landmark = if height > HIGH_GROUND {
        "hill"
    } else if ctx.rock_near {
        "rocks"
    } else if ctx.water_near {
        "shore"
    } else {
        ctx.think("nothing here to steer by");
        return 0.0;
    };
    if ctx
        .org()
        .travel
        .last_mark()
        .is_some_and(|mark| chebyshev(mark, here) < SPACING)
    {
        ctx.think("I know this place");
        return 0.0;
    }
    let tick = ctx.tick;
    let o = ctx.org_mut();
    o.travel.set_last_mark(Some(here));
    o.memories.insert(MemoryEntry::new(
        MemoryKind::Place,
        format!("the {landmark} at ({}, {})", here.0, here.1),
        tick,
    ));
    ctx.think("noting a landmark");
    ctx.discover("landmarks", "noted a landmark");
    0.003
}
