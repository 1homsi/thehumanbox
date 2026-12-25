use super::super::ctx::ActionCtx;
use crate::organism::organism::{Carried, Organism};
use crate::world::{grid::TrailKind, tiles::Tile};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let fill = ctx.org().room_for(Carried::Water).min(2) as u8;
    if fill == 0 {
        return 0.;
    }
    let Some((x, y)) = ctx.org().drinks_here(&ctx.sim.grid) else {
        ctx.think("seeking water to carry");
        return 0.;
    };
    let o = ctx.org_mut();
    o.belongings.add_water(fill);
    if ctx.sim.drink_foul_water(ctx.idx, x, y) {
        return 0.;
    }
    let o = ctx.org_mut();
    Organism::remember(&mut o.water_memory, x, y, 1., o.traits.memory_strength);
    if ctx.sim.grid.get(x, y) == Tile::Water {
        ctx.sim.nature.draw_water((x, y), 1);
        ctx.sim.grid.leave_trail(x, y, TrailKind::Water, 1.);
        ctx.think("filling a canteen");
    } else {
        ctx.think("breaking ice to fill a canteen");
    }
    0.008
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn a_canteen_needs_reachable_water_and_only_takes_what_fits() {
        let mut s = Simulation::new(81);
        for y in 98..=102 {
            for x in 98..=102 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        let o = &mut s.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.belongings.set_water(0);
        o.water_memory.clear();
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let fill = |s: &mut Simulation| apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial));
        s.grid.set(102, 100, Tile::Water);
        assert_eq!(fill(&mut s), 0.);
        assert_eq!(s.organisms[0].belongings.water(), 0);
        assert!(s.organisms[0].water_memory.is_empty());
        s.grid.set(101, 100, Tile::Ice);
        assert!(fill(&mut s) > 0.);
        assert_eq!(s.organisms[0].belongings.water(), 2);
        assert!(s.organisms[0].water_memory.contains_key(&(101, 100)));
        s.grid.set(99, 100, Tile::Water);
        let cap = s.organisms[0].carry_max() as u8;
        s.organisms[0].belongings.set_water(cap - 1);
        assert!(fill(&mut s) > 0.);
        assert_eq!(fill(&mut s), 0.);
        assert_eq!(s.organisms[0].belongings.water(), cap);
        assert_eq!(s.nature.water_use()[&(99, 100)], 1);
        assert!(s.organisms[0].water_memory.contains_key(&(99, 100)));
    }
}
