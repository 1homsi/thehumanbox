use super::super::ctx::ActionCtx;
use crate::sim::config::DAY_LENGTH;

pub(super) const LIFETIME: u64 = 3 * DAY_LENGTH;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !ctx.tile.road_ground()
        || ctx.org().travel.mounted_vehicle().is_some()
        || ctx.org().belongings.wood() == 0
        || !ctx.sim.is_good_land_target(ctx.ix, ctx.iy)
        || ctx
            .org()
            .hunting
            .snare()
            .is_some_and(|(_, placed, _)| ctx.tick.saturating_sub(placed) < LIFETIME)
    {
        return 0.;
    }
    // A trap is not a food source until there is a real catch.
    ctx.org_mut().belongings.take_wood(1);
    let trap = Some(((ctx.ix, ctx.iy), ctx.tick, ctx.tick));
    ctx.org_mut().hunting.set_snare(trap);
    ctx.think("setting a trap");
    ctx.discover("trap", "set a hunting trap");
    0.004
}
