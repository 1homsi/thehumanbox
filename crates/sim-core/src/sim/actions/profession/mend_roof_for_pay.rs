use super::super::ctx::ActionCtx;
use crate::organism::skills::Skill;
use crate::sim::settlements::vacancy::is_home;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let worker = ctx.org();
    if !worker.age_stage().can_teach()
        || worker.energy < 0.35
        || worker.health < 0.45
        || worker.belongings.wood() == 0
        || worker.belongings.wealth() == u32::MAX
        || worker.skills.dreads(Skill::Building)
    {
        return 0.;
    }
    // A repair contract needs a resident at home with a coin to spare.
    let job = ctx
        .sim
        .settlements
        .buildings()
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            if !is_home(b.kind)
                || b.decorative
                || !b.is_operational()
                || !b.is_damaged()
                || b.is_repairing_at(ctx.tick)
            {
                return None;
            }
            let (x, y) = b.closest_footprint_tile(ctx.ix, ctx.iy);
            if (x - ctx.ix).abs().max((y - ctx.iy).abs()) > 2 {
                return None;
            }
            let customer = ctx
                .near
                .iter()
                .copied()
                .filter(|&j| {
                    let o = &ctx.sim.organisms[j];
                    o.alive
                        && j != ctx.idx
                        && o.age_stage().can_teach()
                        && o.belongings.wealth() >= 2
                        && b.owner_lineage.as_deref() == Some(o.lineage_id.as_str())
                        && (o.x - x as f32).abs().max((o.y - y as f32).abs()) <= 3.
                        && (o.home_x - x as f32).abs().max((o.home_y - y as f32).abs()) <= 4.
                        && o.org_trust.get(worker.id.as_str()).is_none_or(|&v| v > -0.2)
                })
                .min_by_key(|&j| (std::cmp::Reverse(ctx.sim.organisms[j].belongings.wealth()), j))?;
            Some((
                std::cmp::Reverse((b.damage_fraction() * 1000.) as u32),
                i,
                customer,
            ))
        })
        .min();
    let Some((_, i, j)) = job else {
        return 0.;
    };
    let id = worker.id.to_string();
    let amount = 0.06 + worker.skills.level(Skill::Building) * 0.09;
    let roof = &mut ctx.sim.settlements.buildings_mut()[i];
    roof.damage = (roof.damage_fraction() - amount).max(0.);
    roof.last_repair_tick = Some(ctx.tick);
    *ctx.sim.settlements.building_state_revision_mut() =
        ctx.sim.settlements.building_state_revision().wrapping_add(1);
    let customer = &mut ctx.sim.organisms[j];
    customer.belongings.spend(1);
    customer.comfort = (customer.comfort + 0.05).min(1.);
    let trust = customer.org_trust.entry(id).or_default();
    *trust = (*trust + 0.03).min(1.);
    ctx.org_mut().belongings.take_wood(1);
    ctx.org_mut().belongings.earn(1);
    ctx.sim.economy.earn(&ctx.lid, 1);
    ctx.think("mend roof for pay");
    ctx.event("life", "mend roof for pay");
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;
    fn street() -> Simulation {
        let mut s = Simulation::new(17);
        s.tick_count = 600;
        s.organisms.truncate(2);
        s.settlements.buildings_mut().clear();
        for o in &mut s.organisms {
            o.age = 2000;
            o.max_age = 4000;
            o.alive = true;
            o.x = 100.;
            o.y = 100.;
            o.home_x = 100.;
            o.home_y = 100.;
            o.lineage_id = "oak".into();
            o.belongings.set_wealth(3);
            o.belongings.set_wood(2);
            o.health = 1.;
            o.energy = 1.;
        }
        for i in 0..2 {
            let mut b = Building::new(
                i,
                BuildingKind::Hut,
                100 + i as i32 * 2,
                100,
                Some("oak".into()),
                0,
            );
            b.condition = 1.;
            b.damage = 0.15 + i as f32 * 0.2;
            s.settlements.buildings_mut().push(b);
        }
        s
    }
    fn repair(s: &mut Simulation) -> f32 {
        let spatial = SpatialIndex::build(&s.organisms, 8);
        apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial))
    }
    #[test]
    fn repairs_the_worst_roof_and_pays_once() {
        let mut s = street();
        assert!(repair(&mut s) > 0.);
        assert_eq!(s.settlements.buildings()[0].damage, 0.15);
        assert!(s.settlements.buildings()[1].damage < 0.35);
        assert!(s.settlements.buildings()[1].is_repairing_at(600));
        s.settlements.buildings_mut()[0].damage = 0.;
        assert_eq!(repair(&mut s), 0.);
        assert_eq!(s.organisms[0].belongings.wood(), 1);
        assert_eq!(s.economy.markets()["oak"].receipts, 1);
        assert_eq!(
            (
                s.organisms[0].belongings.wealth(),
                s.organisms[1].belongings.wealth()
            ),
            (4, 2)
        );
    }
    #[test]
    fn no_contract_without_materials_residency_and_spare_money() {
        let mut s = street();
        s.organisms[0].belongings.set_wood(0);
        assert_eq!(repair(&mut s), 0.);
        s.organisms[0].belongings.set_wood(2);
        s.organisms[1].home_x = 150.;
        assert_eq!(repair(&mut s), 0.);
        s.organisms[1].home_x = 100.;
        s.organisms[1].belongings.set_wealth(1);
        assert_eq!(repair(&mut s), 0.);
        assert_eq!(s.organisms[0].belongings.wood(), 2);
    }
}
