use super::super::ctx::ActionCtx;
use crate::sim::config::DAY_LENGTH;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    wash(ctx, true)
}

pub(crate) fn wash(ctx: &mut ActionCtx, allow_canteen: bool) -> f32 {
    let tick = ctx.tick;
    if ctx.org().washed.is_some_and(|(_, end)| tick < end)
        || !ctx.tile.road_ground()
        || ctx.org().travel.mounted_vehicle().is_some()
        || ctx.sim.grid.hazard_at(ctx.ix, ctx.iy) >= 0.45
    {
        return 0.;
    }
    if let Some(source) = ctx.sim.grid.water_beside(ctx.ix, ctx.iy) {
        ctx.sim.nature.draw_water(source, 1);
    } else if allow_canteen && ctx.org().belongings.water() > 1 && ctx.org().hydration >= 0.5 {
        ctx.org_mut().belongings.take_water(1);
    } else {
        ctx.think("looking for clean water");
        return 0.0;
    }
    let soap = ctx.take_good("soap", 1);
    let duration = if soap { DAY_LENGTH / 4 } else { DAY_LENGTH / 8 };
    let o = ctx.org_mut();
    o.washed = Some((tick, tick.saturating_add(duration)));
    o.comfort = (o.comfort + 0.05).min(1.0);
    ctx.think(if soap { "washing with soap" } else { "bathing" });
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};
    use crate::world::tiles::Tile;

    #[test]
    fn soap_and_washing_spend_supplies_once_and_leave_a_drink() {
        use crate::sim::actions::{creative_make::pour_soap, nature_walk::bathe_in_river};
        let mut sim = Simulation::new(81);
        for x in 98..=102 {
            for y in 98..=102 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        ctx.org_mut().hydration = 0.9;
        ctx.org_mut().sickness.set_infection(0.6);
        ctx.org_mut().belongings.set_water(3);
        ctx.add_good("fat", 2);
        assert_eq!(pour_soap::apply(&mut ctx), 0.);
        ctx.sim.grid.set(101, 100, Tile::Campfire);
        assert!(pour_soap::apply(&mut ctx) > 0.);
        assert_eq!(pour_soap::apply(&mut ctx), 0.);
        assert_eq!(
            (ctx.good("fat"), ctx.good("soap"), ctx.org().belongings.water()),
            (1, 2, 2)
        );
        ctx.sim.grid.set(102, 100, Tile::Water);
        assert_eq!(bathe_in_river::apply(&mut ctx), 0.);
        assert!(apply(&mut ctx) > 0.);
        for _ in 0..64 {
            assert_eq!(apply(&mut ctx), 0.);
        }
        assert_eq!((ctx.org().belongings.water(), ctx.good("soap")), (1, 1));
        assert_eq!(ctx.org().sickness.infection(), 0.6);
        ctx.tick += DAY_LENGTH / 4;
        assert_eq!(apply(&mut ctx), 0.);
        ctx.sim.grid.set(99, 100, Tile::Water);
        assert!(bathe_in_river::apply(&mut ctx) > 0.);
        assert_eq!(ctx.sim.nature.water_use()[&(99, 100)], 1);
        assert_eq!(ctx.org().belongings.water(), 1);
        ctx.tick += DAY_LENGTH / 4;
        assert!(apply(&mut ctx) > 0.);
        assert_eq!(ctx.org().washed, Some((ctx.tick, ctx.tick + DAY_LENGTH / 8)));
    }
}
