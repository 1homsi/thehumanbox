use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.is_night() || ctx.sim.nature.weather().kind != 0 {
        ctx.think("waiting for the sun");
        return 0.0;
    }
    if ctx.tick < ctx.sim.nature.weather().heat_until
        || !ctx.tile.road_ground()
        || ctx.sim.grid.hazard_at(ctx.ix, ctx.iy) >= 0.45
        || ctx.org().hydration < 0.5
        || ctx.org().travel.mounted_vehicle().is_some()
        || ctx.org().comfort >= 0.8
    {
        return 0.;
    }
    let o = ctx.org_mut();
    o.comfort = (o.comfort + 0.04).min(0.8);
    ctx.think("basking in the sun");
    0.002
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{config::DAY_LENGTH, simulation::Simulation, spatial::SpatialIndex};
    use crate::world::tiles::Tile;

    #[test]
    fn basking_requires_mild_daylight_and_cannot_replace_food() {
        let mut s = Simulation::new(81);
        s.tick_count = DAY_LENGTH / 2;
        s.grid.set(100, 100, Tile::Grass);
        s.organisms[0].comfort = 0.4;
        s.organisms[0].hydration = 0.9;
        s.organisms[0].energy = 0.3;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let bask = |s: &mut Simulation| apply(&mut ActionCtx::new(s, 0, 100, 100, &spatial));
        s.nature.weather_mut().kind = 1;
        assert_eq!(bask(&mut s), 0.);
        s.nature.weather_mut().kind = 0;
        s.nature.weather_mut().heat_until = s.tick_count + 1;
        assert_eq!(bask(&mut s), 0.);
        s.tick_count += 1;
        assert!(bask(&mut s) > 0.);
        for _ in 0..64 {
            bask(&mut s);
        }
        assert_eq!(s.organisms[0].energy, 0.3);
        assert_eq!(s.organisms[0].comfort, 0.8);
        assert_eq!(bask(&mut s), 0.);
    }
}
