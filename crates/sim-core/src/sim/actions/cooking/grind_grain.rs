use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    use crate::sim::settlements::buildings::BuildingKind::{Watermill, Windmill};
    // Preserve two immediately edible meals. Flour itself cannot feed a
    // traveller until they reach an oven or campfire.
    if ctx.org().belongings.food() <= 2
        || ctx.org().energy < 0.55
        || ctx.good("flour") >= 2
        || !super::safe_to_cook(ctx)
        || !(ctx.rock_near || super::at_workplace(ctx, &[Windmill, Watermill]))
    {
        return 0.0;
    }
    ctx.org_mut().belongings.take_food(1);
    ctx.add_good("flour", 1);
    ctx.think("grinding grain");
    ctx.discover("milling", "ground the first grain");
    0.005
}
