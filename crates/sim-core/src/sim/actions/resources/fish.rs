use super::super::ctx::ActionCtx;
use crate::organism::skills::Skill;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().fishing_weir.is_some() {
        if ctx.org().room_for(crate::organism::organism::Carried::Food) == 0 {
            return 0.;
        }
        if let Some(reward) = super::super::survival::set_fishing_weir::inspect(ctx) {
            return reward;
        }
    }
    if !ctx.water_near {
        ctx.think("looking for water to fish");
        return 0.0;
    }
    // A shoal in reach makes the catch: the more fish swim near the line,
    // the more likely a fish is landed, and the net takes one from the shoal.
    let (x, y) = (ctx.org().x, ctx.org().y);
    let school = ctx.sim.fish_school_near(x, y).min(12);
    // A practised fisher lands more of what bites, and now and then two.
    let (landed, extra) = ctx.attempt(Skill::Fishing, 0.20 + 0.04 * school as f32);
    if landed {
        let o = ctx.org_mut();
        o.inv_food = o.inv_food.saturating_add(1 + extra);
        if school > 0 {
            ctx.sim.take_nearest_fish(x, y);
        }
        // Sea salt is panned from the shallows as well as fished.
        ctx.yield_land_good("salt", 0.15);
        ctx.think("caught a fish");
        ctx.discover("fishing", "learned to fish");
        0.02
    } else {
        ctx.think("fishing the shallows");
        0.0
    }
}
