use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let carrier = ctx.org();
    if carrier.belongings.water() < 2 || carrier.hydration < 0.5 || !carrier.age_stage().can_teach() {
        return 0.;
    }
    // Offer a free drink in emergencies. Ordinary deliveries require
    // a customer who can pay and a carrier able to accept the coin.
    let customer = ctx
        .near
        .iter()
        .copied()
        .filter_map(|i| {
            let o = &ctx.sim.organisms[i];
            let distance = (o.x - carrier.x).abs() + (o.y - carrier.y).abs();
            if i == ctx.idx || !o.alive || o.belongings.water() > 0 || o.hydration >= 0.5 || distance > 2. {
                return None;
            }
            let emergency = o.hydration < 0.2;
            if !emergency
                && (o.belongings.wealth() == 0
                    || carrier.belongings.wealth() == u32::MAX
                    || !o.age_stage().can_teach()
                    || carrier.attitude_toward(o.lineage_id.as_str()) < -0.2)
            {
                return None;
            }
            Some((!emergency, (o.hydration * 100.) as u32, distance as u32, i))
        })
        .min();
    let Some((paid, _, _, i)) = customer else {
        return 0.;
    };
    let id = carrier.id.to_string();
    ctx.org_mut().belongings.take_water(1);
    if paid {
        ctx.sim.organisms[i].belongings.spend(1);
        ctx.org_mut().belongings.earn(1);
    }
    let recipient = &mut ctx.sim.organisms[i];
    recipient.belongings.add_water(1);
    let trust = recipient.org_trust.entry(id).or_default();
    *trust = (*trust + if paid { 0.01 } else { 0.06 }).min(1.);
    if !paid {
        ctx.think("sharing water");
        return 0.005;
    }
    ctx.think("carry water for pay");
    ctx.event("life", "carry water for pay");
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};
    fn street() -> Simulation {
        let mut s = Simulation::new(91);
        s.organisms.truncate(3);
        for (i, o) in s.organisms.iter_mut().enumerate() {
            o.x = 100. + i as f32;
            o.y = 100.;
            o.alive = true;
            o.age = 2000;
            o.max_age = 4000;
            o.lineage_id = "river".into();
            o.belongings.set_wealth(2);
            o.belongings.set_water(0);
            o.hydration = 0.35;
        }
        s.organisms[0].belongings.set_water(3);
        s.organisms[0].hydration = 0.8;
        s
    }
    fn deliver(s: &mut Simulation) -> f32 {
        let index = SpatialIndex::build(&s.organisms, 8);
        apply(&mut ActionCtx::new(s, 0, 100, 100, &index))
    }
    #[test]
    fn emergency_precedes_paid_work_and_one_drink_stays_with_the_carrier() {
        let mut s = street();
        s.organisms[2].belongings.set_wealth(0);
        s.organisms[2].hydration = 0.1;
        assert!(deliver(&mut s) > 0.);
        assert_eq!(s.organisms[2].belongings.water(), 1);
        assert_eq!(s.organisms[0].belongings.wealth(), 2);
        assert!(deliver(&mut s) > 0.);
        assert_eq!(s.organisms[0].belongings.wealth(), 3);
        assert_eq!(s.organisms[1].belongings.wealth(), 1);
        assert_eq!(s.organisms[1].belongings.water(), 1);
        s.organisms[2].belongings.set_water(0);
        assert_eq!(deliver(&mut s), 0.);
        assert_eq!(s.organisms[0].belongings.water(), 1);
    }
    #[test]
    fn no_sale_at_distance_or_when_payment_cannot_clear() {
        let mut s = street();
        s.organisms[1].x = 105.;
        s.organisms[2].belongings.set_wealth(0);
        assert_eq!(deliver(&mut s), 0.);
        s.organisms[2].belongings.set_wealth(1);
        s.organisms[0].belongings.set_wealth(u32::MAX);
        assert_eq!(deliver(&mut s), 0.);
        assert_eq!(s.organisms[0].belongings.water(), 3);
    }
    #[test]
    fn filling_the_last_space_never_overloads_a_canteen() {
        let mut s = street();
        let limit = s.organisms[0].carry_max() as u8;
        s.organisms[0].belongings.set_water(limit - 1);
        let index = SpatialIndex::build(&s.organisms, 8);
        let mut ctx = ActionCtx::new(&mut s, 0, 100, 100, &index);
        ctx.water_near = true;
        use crate::sim::actions::resources::collect_water;
        assert!(collect_water::apply(&mut ctx) > 0.);
        assert_eq!(ctx.org().belongings.water(), limit);
        assert_eq!(collect_water::apply(&mut ctx), 0.);
    }
}
