use super::super::ctx::ActionCtx;
use crate::organism::organism::Carried;
use crate::organism::skills::{success_chance, Skill};
use crate::sim::config::DAY_LENGTH;

const INTERVAL: u64 = DAY_LENGTH / 4;

pub(crate) fn due(o: &crate::organism::organism::Organism, now: u64) -> Option<(i32, i32)> {
    let (site, placed, checked) = o.hunting.snare()?;
    (now.saturating_sub(placed) < super::set_trap::LIFETIME
        && now.saturating_sub(checked) >= INTERVAL
        && o.travel.mounted_vehicle().is_none()
        && o.room_for(Carried::Food) > 0)
        .then_some(site)
}

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let Some((site, placed, _)) = ctx.org().hunting.snare() else {
        return 0.;
    };
    if ctx.tick.saturating_sub(placed) >= super::set_trap::LIFETIME {
        ctx.org_mut().hunting.set_snare(None);
        return 0.;
    }
    if due(ctx.org(), ctx.tick).is_none() || ctx.ix.abs_diff(site.0) + ctx.iy.abs_diff(site.1) > 1 {
        return 0.;
    }
    if !ctx.sim.grid.get(site.0, site.1).road_ground() {
        ctx.org_mut().hunting.set_snare(None);
        return 0.;
    }
    let trap = Some((site, placed, ctx.tick));
    ctx.org_mut().hunting.set_snare(trap);
    let level = ctx.org().skills.level(Skill::Hunting);
    let caught = ctx.chance(success_chance(0.35, level)) && ctx.check_snare(site) > 0;
    ctx.practised(Skill::Hunting, caught);
    if caught {
        ctx.org_mut().hunting.set_snare(None);
        ctx.think("a trap caught something");
        0.012
    } else {
        ctx.think("checking the traps");
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};
    use crate::world::tiles::Tile;

    #[test]
    fn a_snare_costs_wood_needs_a_return_visit_and_cannot_be_rerolled() {
        let mut sim = Simulation::new(81);
        sim.wildlife.clear_animals();
        for x in 95..106 {
            for y in 95..106 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        let o = &mut sim.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.belongings.set_food(0);
        o.belongings.set_wood(0);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        let set = super::super::set_trap::apply;
        assert_eq!(set(&mut ctx), 0.);
        ctx.org_mut().belongings.set_wood(2);
        assert!(set(&mut ctx) > 0.);
        assert_eq!(set(&mut ctx), 0.);
        assert_eq!(ctx.org().belongings.wood(), 1);
        let placed = ctx.tick;
        assert_eq!(apply(&mut ctx), 0.);
        ctx.tick += INTERVAL;
        ctx.ix = 105;
        assert_eq!(apply(&mut ctx), 0.);
        assert_eq!(ctx.org().hunting.snare().unwrap().2, placed);
        ctx.ix = 100;
        assert_eq!(apply(&mut ctx), 0.);
        assert_eq!(ctx.org().hunting.snare().unwrap().2, ctx.tick);
        ctx.sim
            .wildlife
            .release(Animal::new(1, 100., 100., AnimalKind::Deer));
        ctx.sim
            .wildlife
            .release(Animal::new(2, 102., 100., AnimalKind::Rabbit));
        assert_eq!(ctx.check_snare((100, 100)), 0);
        ctx.sim.wildlife.animals_mut()[1].x = 101.;
        assert_eq!(apply(&mut ctx), 0.);
        assert_eq!(ctx.check_snare((100, 100)), 1);
        assert!(ctx.sim.wildlife.animals()[0].alive && !ctx.sim.wildlife.animals()[1].alive);
        ctx.tick = placed + super::super::set_trap::LIFETIME;
        assert_eq!(apply(&mut ctx), 0.);
        assert!(ctx.org().hunting.snare().is_none());
    }
}
