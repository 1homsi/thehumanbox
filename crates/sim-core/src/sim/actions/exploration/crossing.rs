use super::super::ctx::ActionCtx;
use crate::sim::people::age_stage::AgeStage;
use crate::world::{grid::TrailKind, tiles::Tile};

/// A discretionary crossing is one channel wide, with both banks in sight.
/// Longer trips and passengers belong to the route and ferry systems.
pub(super) fn cross(ctx: &mut ActionCtx, swim: bool) -> f32 {
    let o = ctx.org();
    if !ctx.water_near
        || !ctx.tile.road_ground()
        || o.journey.is_some()
        || o.travel.mounted_vehicle().is_some()
        || matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
        || o.health < 0.6
        || o.hydration < 0.25
        || o.energy < 0.28
        || o.sickness.infection() >= 0.5
    {
        return 0.;
    }
    let (x, y) = (ctx.ix, ctx.iy);
    // A nearby channel alone is no reason to leave town or double back.
    let Some(goal) = o.intent.as_ref().map(|i| i.target).or(o.wander_target) else {
        return 0.;
    };
    let remaining = |a: i32, b: i32| a.abs_diff(goal.0).saturating_add(b.abs_diff(goal.1));
    let limit = if !swim { 0.18 } else { 0.3 + 0.35 * o.swim };
    let grid = &ctx.sim.grid;
    let bank = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .filter_map(|(dx, dy)| {
            let (wx, wy) = (x + dx, y + dy);
            let (tx, ty) = (wx + dx, wy + dy);
            let depth = grid.depth_at(wx, wy);
            (remaining(tx, ty) < remaining(x, y)
                && grid.get(wx, wy) == Tile::Water
                && depth <= limit
                && grid.hazard_at(wx, wy) < 0.45
                && grid.get(tx, ty).road_ground()
                && ctx.sim.is_good_land_target(tx, ty))
            .then_some((depth, tx, ty))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, tx, ty)) = bank else {
        ctx.think("looking for a safer crossing");
        return 0.;
    };
    let o = ctx.org_mut();
    o.energy -= if swim { 0.04 } else { 0.015 };
    o.x = tx as f32;
    o.y = ty as f32;
    o.route = Default::default();
    o.water_ticks = 0;
    ctx.sim.grid.stamp_pressure(tx, ty);
    let stats = &mut ctx.sim.nature.waters_mut().stats;
    *(if swim { &mut stats.swims } else { &mut stats.fords }) += 1;
    if swim {
        ctx.think("swimming across");
        ctx.sim.practise_swimming(ctx.idx, 1.0);
    } else {
        for (bx, by) in [(x, y), (tx, ty)] {
            ctx.sim.grid.leave_trail(bx, by, TrailKind::Path, 0.8);
        }
        ctx.think("fording the river");
        ctx.discover("fords", "found a ford");
    }
    0.004
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};
    use crate::world::grid::WorldGrid;

    #[test]
    fn crossing_requires_safe_banks_and_an_able_traveller() {
        let mut sim = Simulation::new(42);
        for x in 95..=105 {
            for y in 95..=105 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        let o = &mut sim.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.max_age = 10000;
        o.age = 1;
        o.wander_target = Some((104, 100));
        o.energy = 0.8;
        o.health = 1.;
        o.hydration = 1.;
        o.sickness.set_infection(0.);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let attempt = |s: &mut Simulation, swim| cross(&mut ActionCtx::new(s, 0, 100, 100, &spatial), swim);
        sim.grid.set(101, 100, Tile::Water);
        let channel = WorldGrid::idx(101, 100);
        sim.grid.depth[channel] = 0.1;
        assert_eq!(attempt(&mut sim, true), 0.);
        sim.organisms[0].age = 4000;
        sim.organisms[0].wander_target = None;
        assert_eq!(attempt(&mut sim, true), 0.);
        sim.organisms[0].wander_target = Some((98, 100));
        assert_eq!(attempt(&mut sim, false), 0.);
        sim.organisms[0].wander_target = Some((104, 100));
        sim.grid.set(102, 100, Tile::Fire);
        assert_eq!(attempt(&mut sim, false), 0.);
        sim.grid.set(102, 100, Tile::Sand);
        sim.grid.depth[channel] = 0.8;
        assert_eq!(attempt(&mut sim, true), 0.);
        sim.grid.depth[channel] = 0.22;
        assert_eq!(attempt(&mut sim, false), 0.);
        assert_eq!(sim.organisms[0].energy, 0.8);
        assert_eq!(sim.organisms[0].x, 100.);
        // Deeper than someone new to it can swim, and within a good swimmer's reach.
        sim.grid.depth[channel] = 0.45;
        assert_eq!(attempt(&mut sim, true), 0.);
        sim.organisms[0].swim = 0.9;
        assert!(attempt(&mut sim, true) > 0.);
        (sim.organisms[0].x, sim.organisms[0].energy) = (100., 0.8);
        sim.grid.depth[channel] = 0.12;
        assert!(attempt(&mut sim, false) > 0.);
        assert_eq!(sim.organisms[0].x, 102.);
        assert!(sim.organisms[0].knowledge.discoveries().contains("fords"));
    }
}
