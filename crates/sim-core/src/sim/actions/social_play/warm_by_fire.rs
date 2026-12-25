use super::super::ctx::ActionCtx;
use crate::world::tiles::Tile;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.tick < ctx.sim.nature.weather().heat_until
        || ctx.org().travel.mounted_vehicle().is_some()
        || !(ctx.tile.road_ground() || ctx.tile == Tile::Campfire)
        || ctx.sim.grid.hazard_at(ctx.ix, ctx.iy) >= 0.45
    {
        return 0.;
    }
    let mut hearth = ctx.tile == Tile::Campfire;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        match ctx.sim.grid.get(ctx.ix + dx, ctx.iy + dy) {
            Tile::Fire => return 0.,
            Tile::Campfire => hearth = true,
            _ => {}
        }
    }
    let cold = ctx.is_night() || ctx.sim.season() == "scarcity";
    let ceiling = if cold { 0.85 } else { 0.65 };
    if !hearth || ctx.org().comfort >= ceiling {
        return 0.;
    }
    let gain = if cold { 0.04 } else { 0.02 };
    ctx.org_mut().comfort = (ctx.org().comfort + gain).min(ceiling);
    ctx.think("warming up by the campfire");
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{config::DAY_LENGTH, simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn only_a_safe_campfire_warms_a_cold_traveller() {
        let mut s = Simulation::new(81);
        s.tick_count = DAY_LENGTH * 9 / 10;
        assert!(s.is_night());
        for x in 99..=101 {
            for y in 99..=101 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        s.organisms[0].comfort = 0.6;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let warm = |s: &mut Simulation| apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial));
        assert_eq!(warm(&mut s), 0.);
        s.grid.set(101, 100, Tile::Campfire);
        s.grid.set(99, 100, Tile::Fire);
        assert_eq!(warm(&mut s), 0.);
        s.grid.set(99, 100, Tile::Grass);
        s.nature.weather_mut().heat_until = s.tick_count + 1;
        assert_eq!(warm(&mut s), 0.);
        assert_eq!(s.organisms[0].comfort, 0.6);
        s.tick_count += 1;
        assert!(warm(&mut s) > 0.);
        assert!((s.organisms[0].comfort - 0.64).abs() < 0.001);
        for _ in 0..64 {
            warm(&mut s);
        }
        assert_eq!(s.organisms[0].comfort, 0.85);
        assert_eq!(warm(&mut s), 0.);
    }
}
