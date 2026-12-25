use super::super::ctx::ActionCtx;
use crate::organism::organism::Organism;

pub(crate) fn can_host(o: &Organism, tick: u64) -> bool {
    o.belongings.food() >= 2
        && o.energy >= 0.5
        && o.hydration >= 0.35
        && o.water_ticks == 0
        && o.travel.mounted_vehicle().is_none()
        && tick.saturating_sub(o.last_fed_kin) >= 180
}

pub(crate) fn guest(host: &Organism, other: &Organism) -> bool {
    other.alive
        && other.id != host.id
        && other.lineage_id == host.lineage_id
        && other.water_ticks == 0
        && other.travel.mounted_vehicle().is_none()
        && other.energy <= 0.7
        && (host.x - other.x).abs().max((host.y - other.y).abs()) <= 1.
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    serve(ctx, false)
}

pub(crate) fn serve(ctx: &mut ActionCtx, family: bool) -> f32 {
    let host = ctx.org();
    if !can_host(host, ctx.tick) {
        return 0.;
    }
    let people = &ctx.sim.organisms;
    let mut diners: Vec<_> = ctx
        .kin
        .iter()
        .copied()
        .filter(|&i| guest(host, &people[i]))
        .collect();
    if diners.is_empty() {
        return 0.;
    }
    diners.sort_unstable_by(|&a, &b| people[a].energy.total_cmp(&people[b].energy).then(a.cmp(&b)));
    // A family supper includes the cook when hungry. A gift goes entirely to guests.
    let joins = family && host.energy <= 0.7;
    diners.truncate(if joins { 2 } else { 3 });
    if joins {
        diners.push(ctx.idx);
    }
    let portion = 0.30 / diners.len() as f32;
    let tick = ctx.tick;
    let host = ctx.org_mut();
    host.belongings.take_food(1);
    host.last_fed_kin = tick;
    if !joins {
        host.comfort = (host.comfort + 0.03).min(1.);
    }
    for i in diners {
        let o = &mut ctx.sim.organisms[i];
        o.energy = (o.energy + portion).min(1.);
        o.comfort = (o.comfort + 0.04).min(1.);
        o.loneliness = (o.loneliness - 0.03).max(0.);
        o.joy_ticks = o.joy_ticks.saturating_add(18).min(1200);
    }
    if family {
        ctx.event("social", "shared a family meal");
    }
    ctx.think("sharing a meal");
    0.01
}
