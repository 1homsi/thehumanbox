use super::super::ctx::ActionCtx;
use crate::organism::skills::{success_chance, Skill};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let weapon = ctx.org().gear_for(Skill::Hunting);
    let disc = ctx.org().knowledge.discoveries();
    // A spear or bow in hand > sharpened stones and know-how > bare hands
    let success_p: f32 = if weapon.is_some() {
        0.40
    } else if ["bow", "spear", "stone_tools", "trap"]
        .iter()
        .any(|known| disc.contains(*known))
    {
        0.28
    } else {
        0.12 // bare hands - hard without tools
    };

    // Game has to be there to be caught: the animal dies and feeds the hunter.
    let level = ctx.org().skills.level(Skill::Hunting);
    let food = if ctx.chance(success_chance(success_p, level)) {
        ctx.catch_small_prey(5.0)
    } else {
        0
    };
    let caught = food > 0;
    ctx.sim.note_work(ctx.idx, Skill::Hunting, weapon, food);
    ctx.practised(Skill::Hunting, caught);
    if caught {
        ctx.think("caught small game");
        ctx.discover("trapping-game", "learned to hunt small game");
        0.012 + (success_p - 0.12) * 0.05
    } else {
        ctx.think("tracking small game");
        0.0
    }
}
