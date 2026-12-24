use super::super::ctx::ActionCtx;
use crate::organism::gear::Gear;
use crate::organism::organism::Carried;
use crate::organism::skills::{success_chance, Skill};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    // Berries grow on the wild food patches; picking one clears it.
    // A practised forager knows which bushes are ripe and finds more on each.
    let level = ctx.org().skills.level(Skill::Foraging);
    let picked = ctx.chance(success_chance(0.6, level)) && ctx.take_wild_food(2);
    let extra = ctx.practised(Skill::Foraging, picked);
    // With a basket on their arm they clear a second patch beside the first, if they can carry it.
    let basket = ctx.org().gear_for(Skill::Foraging);
    let room = ctx.org().room_for(Carried::Food) > u32::from(extra);
    let second = picked && room && basket == Some(Gear::Basket) && ctx.take_wild_food(2);
    let units = if picked { 1 + extra + u8::from(second) } else { 0 };
    ctx.sim.note_work(ctx.idx, Skill::Foraging, basket, units);
    if picked {
        let o = ctx.org_mut();
        o.inv_food = o.inv_food.saturating_add(extra);
        if matches!(
            ctx.biome(),
            crate::world::tiles::Biome::Jungle | crate::world::tiles::Biome::Savanna
        ) {
            // Hot ground grows spices, the luxury the cold tribes trade for.
            ctx.yield_land_good("spice", 0.3);
        }
        ctx.think("picking berries");
        ctx.discover("berry-picking", "found a berry patch");
        0.012
    } else {
        ctx.think("foraging for berries");
        0.0
    }
}
