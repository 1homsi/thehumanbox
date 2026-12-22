use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;
use crate::organism::organism::Carried;
use crate::organism::skills::Skill;

/// A hook and line reaches the fish that keep off the bank.
const HOOK_EDGE: f32 = 0.10;
/// What a net adds for each fish of the shoal it is cast into.
const NET_EDGE_PER_FISH: f32 = 0.02;
/// A shoal this big can fill a net with two at a cast.
const NETFUL: usize = 3;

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
    // A net sweeps a shoal and is no use without one; a hook draws the odd fish anywhere.
    // With a full pack they fish at leisure, by hand.
    let room = ctx.org().room_for(Carried::Food);
    let gear = if room == 0 {
        None
    } else if ctx.org().holds(Gear::Net) && school > 0 {
        Some(Gear::Net)
    } else if ctx.org().holds(Gear::Hook) {
        Some(Gear::Hook)
    } else {
        None
    };
    let edge = match gear {
        Some(Gear::Net) => NET_EDGE_PER_FISH * school as f32,
        Some(_) => HOOK_EDGE,
        None => 0.0,
    };
    let (landed, extra) = ctx.attempt(Skill::Fishing, 0.20 + 0.04 * school as f32 + edge);
    // The second fish in the net comes out of the same shoal, for whoever has room to carry it.
    let netful = landed && gear == Some(Gear::Net) && school >= NETFUL && room > 1;
    let units = if landed { 1 + extra + u8::from(netful) } else { 0 };
    if room > 0 {
        ctx.sim.note_work(ctx.idx, Skill::Fishing, gear, units);
    }
    if landed {
        let o = ctx.org_mut();
        o.inv_food = o.inv_food.saturating_add(units);
        if school > 0 {
            ctx.sim.take_nearest_fish(x, y);
        }
        if netful {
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
