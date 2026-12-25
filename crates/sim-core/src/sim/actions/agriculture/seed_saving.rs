use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;

/// One food measure yields two planting portions. Leave room for both,
/// and keep two meals ready to eat through the lean season.
pub(super) fn can_save(o: &Organism) -> bool {
    o.belongings.food() > 2
        && o.energy >= 0.45
        && o.belongings.tools().get("seeds").copied().unwrap_or(0) <= 6
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if !can_save(ctx.org()) {
        return 0.0;
    }
    ctx.org_mut().belongings.take_food(1);
    ctx.add_good("seeds", 2);
    ctx.think("planning ahead by saving seeds");
    ctx.discover("seed_saving", "learned to save seeds for next season");
    ctx.event("build", "carefully selected and stored seeds for next planting");
    0.008
}
