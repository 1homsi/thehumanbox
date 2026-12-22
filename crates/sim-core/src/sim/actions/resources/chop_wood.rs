use super::super::ctx::ActionCtx;
use crate::organism::skills::Skill;
use crate::world::tiles::Tile;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let room = ctx.org().room_for(crate::organism::organism::Carried::Wood);
    if !matches!(ctx.tile, Tile::Grass) || room == 0 {
        return 0.0;
    }

    let axe = ctx.org().gear_for(Skill::Woodcutting);
    let disc = &ctx.org().discoveries;
    // An axe in hand fells surely and yields more; knowing of one is worth no more than stone tools.
    let (success_p, yield_bonus): (f32, u8) = if axe.is_some() {
        (0.80, 1) // axe: high success, 2 wood
    } else if ctx.org().has_tool("stone_tools")
        || ["axe", "stone_tools", "toolmaking"]
            .iter()
            .any(|known| disc.contains(*known))
    {
        (0.65, 0) // stone tools: better success, 1 wood
    } else {
        (0.50, 0) // bare hands: baseline
    };

    let (felled, practised_extra) = ctx.attempt(Skill::Woodcutting, success_p);
    let units = if felled {
        (1 + yield_bonus + practised_extra).min(room.min(255) as u8)
    } else {
        0
    };
    ctx.sim.note_work(ctx.idx, Skill::Woodcutting, axe, units);
    if felled {
        let o = ctx.org_mut();
        o.inv_wood = o.inv_wood.saturating_add(units);
        ctx.think("chopping wood");
        ctx.discover("woodcutting", "learned to fell wood");
        0.010 + yield_bonus as f32 * 0.005
    } else {
        ctx.think("gathering timber");
        0.0
    }
}
