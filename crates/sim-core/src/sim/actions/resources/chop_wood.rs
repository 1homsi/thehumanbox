use super::super::ctx::ActionCtx;
use crate::organism::skills::Skill;
use crate::world::tiles::Tile;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !matches!(ctx.tile, Tile::Grass) || ctx.org().room_for(crate::organism::organism::Carried::Wood) == 0 {
        return 0.0;
    }

    let disc = &ctx.sim.organisms[ctx.idx].discoveries;
    // Axe/stone tools improve wood yield and success rate
    let (success_p, yield_bonus): (f32, u8) = if disc.contains("axe") {
        (0.80, 1) // axe: high success, 2 wood
    } else if ctx.org().has_tool("stone_tools") || disc.contains("stone_tools") || disc.contains("toolmaking")
    {
        (0.65, 0) // stone tools: better success, 1 wood
    } else {
        (0.50, 0) // bare hands: baseline
    };

    let (felled, practised_extra) = ctx.attempt(Skill::Woodcutting, success_p);
    if felled {
        let o = ctx.org_mut();
        o.inv_wood = o.inv_wood.saturating_add(1 + yield_bonus + practised_extra);
        ctx.think("chopping wood");
        ctx.discover("woodcutting", "learned to fell wood");
        0.010 + yield_bonus as f32 * 0.005
    } else {
        ctx.think("gathering timber");
        0.0
    }
}
