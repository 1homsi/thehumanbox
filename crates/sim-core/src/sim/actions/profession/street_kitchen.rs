use super::ActionCtx;
use crate::sim::settlements::buildings::BuildingKind;
use crate::world::tiles::Tile;

/// Small vendors cook from their own provisions. Public bakery stocks
/// remain available for the village ration rounds.
pub(super) fn serve(ctx: &mut ActionCtx, venue: Option<BuildingKind>) -> bool {
    let cook = ctx.org();
    if !cook.age_stage().can_teach()
        || cook.belongings.food() < 3
        || cook.energy < 0.5
        || cook.sickness.infection() > 0.3
        || cook.health < 0.5
        || cook.belongings.wealth() == u32::MAX
    {
        return false;
    }
    let Some((_, _, customer)) = ctx
        .near
        .iter()
        .copied()
        .filter_map(|i| {
            let o = &ctx.sim.organisms[i];
            let distance = (o.x - cook.x).abs().max((o.y - cook.y).abs());
            if !o.alive
                || i == ctx.idx
                || distance > 2.
                || o.energy >= 0.55
                || o.belongings.food() > 0
                || o.belongings.wealth() == 0
                || !o.age_stage().can_teach()
                || o.org_trust.get(cook.id.as_str()).is_some_and(|&t| t <= -0.2)
                || o.attitude_toward(cook.lineage_id.as_str()) < -0.2
            {
                return None;
            }
            Some(((o.energy * 100.) as u32, distance as u32, i))
        })
        .min()
    else {
        return false;
    };
    let open = match venue {
        Some(kind) => ctx.sim.settlements.buildings().iter().any(|b| {
            if b.kind != kind
                || !b.is_operational()
                || b.decorative
                || b.owner_lineage.as_deref() != Some(cook.lineage_id.as_str())
            {
                return false;
            }
            let (x, y) = b.closest_footprint_tile(ctx.ix, ctx.iy);
            (x - ctx.ix).abs().max((y - ctx.iy).abs()) <= 2
        }),
        None => {
            (-1..=1).any(|dx| (-1..=1).any(|dy| ctx.sim.grid.get(ctx.ix + dx, ctx.iy + dy) == Tile::Campfire))
        }
    };
    if !open {
        return false;
    }
    let id = cook.id.to_string();
    ctx.org_mut().belongings.take_food(1);
    ctx.org_mut().belongings.earn(1);
    let diner = &mut ctx.sim.organisms[customer];
    diner.belongings.spend(1);
    diner.energy += 0.3;
    diner.comfort = (diner.comfort + 0.04).min(1.);
    let trust = diner.org_trust.entry(id).or_default();
    *trust = (*trust + 0.02).min(1.);
    ctx.sim.economy.earn(&ctx.lid, 1);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::Building;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;
    fn street() -> Simulation {
        let mut s = Simulation::new(42);
        s.settlements.buildings_mut().clear();
        s.organisms.truncate(3);
        for (i, o) in s.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.age = 2000;
            o.max_age = 4000;
            o.lineage_id = "oak".into();
            o.energy = [0.9, 0.45, 0.1][i];
            o.health = 1.;
            o.sickness.set_infection(0.);
            o.x = 100. + i as f32;
            o.y = 100.;
            o.belongings.set_wealth(2);
            o.belongings.set_food(0);
        }
        s.organisms[0].belongings.set_food(3);
        for x in 99..=101 {
            for y in 99..=101 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        s
    }
    fn attempt(s: &mut Simulation, kind: Option<BuildingKind>) -> bool {
        let index = SpatialIndex::build(&s.organisms, 8);
        serve(&mut ActionCtx::new(s, 0, 100, 100, &index), kind)
    }
    #[test]
    fn a_campfire_cooks_one_meal_for_the_hungriest_customer() {
        let mut s = street();
        s.grid.set(99, 100, Tile::Fire);
        assert!(!attempt(&mut s, None));
        s.grid.set(99, 100, Tile::Campfire);
        assert!(attempt(&mut s, None));
        assert_eq!(s.organisms[2].energy, 0.4);
        assert_eq!(
            (
                s.organisms[2].belongings.wealth(),
                s.organisms[0].belongings.wealth()
            ),
            (1, 3)
        );
        assert_eq!(s.organisms[0].belongings.food(), 2);
        assert!(!attempt(&mut s, None));
        assert_eq!(s.economy.markets()["oak"].receipts, 1);
    }
    #[test]
    fn private_sales_require_an_open_local_kitchen_and_leave_public_food_alone() {
        let mut s = street();
        let mut b = Building::new(2, BuildingKind::Bakery, 100, 100, Some("oak".into()), 0);
        b.stock = 7;
        b.condition = 0.1;
        s.settlements.buildings_mut().push(b);
        assert!(!attempt(&mut s, Some(BuildingKind::Bakery)));
        s.settlements.buildings_mut()[0].condition = 1.;
        assert!(!attempt(&mut s, Some(BuildingKind::Restaurant)));
        assert!(attempt(&mut s, Some(BuildingKind::Bakery)));
        assert_eq!(s.settlements.buildings()[0].stock, 7);
    }
    #[test]
    fn absent_or_broke_customers_cannot_be_charged() {
        let mut s = street();
        s.grid.set(99, 100, Tile::Campfire);
        s.organisms[1].belongings.set_wealth(0);
        s.organisms[2].x = 105.;
        assert!(!attempt(&mut s, None));
        assert_eq!(s.organisms[0].belongings.food(), 3);
        assert_eq!(s.organisms[0].belongings.wealth(), 2);
    }
}
