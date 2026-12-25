use super::super::ctx::ActionCtx;
pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.water() < 2
        || ctx.org().hydration > 0.82
        || !super::safe_hearth(&ctx.sim.grid, ctx.ix, ctx.iy)
        || !ctx.take_good("dried_herbs", 1)
    {
        return 0.0;
    }
    let host = ctx.org();
    let people = &ctx.sim.organisms;
    let guest = ctx
        .near
        .iter()
        .copied()
        .filter(|&i| {
            let o = &people[i];
            i != ctx.idx
                && o.alive
                && o.hydration <= 0.82
                && o.travel.mounted_vehicle().is_none()
                && o.water_ticks == 0
                && o.age_stage() != crate::sim::people::age_stage::AgeStage::Infant
                && (host.x - o.x).abs().max((host.y - o.y).abs()) <= 1.
                && (o.lineage_id == host.lineage_id || host.friends.contains_key(o.id.as_str()))
        })
        .min_by(|&a, &b| {
            people[a]
                .hydration
                .total_cmp(&people[b].hydration)
                .then(a.cmp(&b))
        });
    // A very thirsty host needs the whole drink.
    let guest = guest.filter(|_| host.hydration >= 0.5);
    if let Some(i) = guest {
        let other = &mut ctx.sim.organisms[i];
        other.hydration += 0.09;
        other.comfort = (other.comfort + 0.04).min(1.);
        other.loneliness = (other.loneliness - 0.05).max(0.);
    }
    let o = ctx.org_mut();
    o.belongings.take_water(1);
    o.hydration += if guest.is_some() { 0.09 } else { 0.18 };
    if guest.is_some() {
        o.loneliness = (o.loneliness - 0.05).max(0.);
    }
    o.comfort = (o.comfort + 0.04).min(1.0);
    o.boredom = (o.boredom - 0.05).max(0.0);
    o.fear_level = (o.fear_level - 0.02).max(0.0);
    ctx.think(if guest.is_some() {
        "sharing tea by the fire"
    } else {
        "brewing tea"
    });
    ctx.discover("tea", "brewed the first tea");
    0.004
}
