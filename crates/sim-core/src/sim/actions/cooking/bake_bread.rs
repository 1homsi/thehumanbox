use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    use crate::organism::organism::Carried;
    use crate::sim::settlements::buildings::BuildingKind::Bakery;
    use crate::world::tiles::Tile;
    if ctx.org().belongings.water() < 2
        || ctx.org().hydration < 0.35
        || ctx.org().room_for(Carried::Food) == 0
        || !super::safe_to_cook(ctx)
        || !(ctx.fire_near || ctx.tile == Tile::Campfire || super::at_workplace(ctx, &[Bakery]))
        || !ctx.take_good("flour", 1)
    {
        return 0.0;
    }
    let o = ctx.org_mut();
    o.belongings.take_water(1);
    o.belongings.add_food(1);
    o.comfort = (o.comfort + 0.03).min(1.);
    ctx.think("baking bread");
    ctx.discover("bread", "baked the first bread");
    0.012
}
