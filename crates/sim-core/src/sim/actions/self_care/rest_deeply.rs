use super::super::ctx::ActionCtx;
use crate::world::tiles::Tile;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    rest(ctx, true)
}

pub(super) fn rest(ctx: &mut ActionCtx, deep: bool) -> f32 {
    let o = ctx.org();
    if o.sleep_debt <= 0.
        || o.travel.mounted_vehicle().is_some()
        || o.fear_level >= 0.5
        || o.water_ticks > 0
        || !ctx.tile.walkable()
        || matches!(ctx.tile, Tile::Water | Tile::Fire | Tile::Flooded)
        || ctx.sim.grid.hazard_at(ctx.ix, ctx.iy) >= 0.45
        || [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .any(|(dx, dy)| ctx.sim.grid.get(ctx.ix + dx, ctx.iy + dy) == Tile::Fire)
    {
        return 0.;
    }
    let sheltered = o.near_shelter(&ctx.sim.grid, ctx.sim.settlements.buildings());
    if !sheltered && (deep || ctx.sim.nature.weather().kind != 0 || ctx.is_night()) {
        return 0.;
    }
    let limit = match (deep, sheltered) {
        (true, _) => 0.20,
        (false, true) => 0.15,
        (false, false) => 0.075,
    };
    let recovered = o.sleep_debt.min(limit);
    let o = ctx.org_mut();
    o.sleep_debt -= recovered;
    o.energy = (o.energy + recovered * 0.2).min(1.0);
    o.comfort = (o.comfort + recovered * 0.25).min(1.);
    ctx.think(if deep { "resting deeply" } else { "taking a nap" });
    0.003 * (recovered / limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{config::DAY_LENGTH, simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn sleep_needs_fatigue_and_a_safe_place_for_the_weather() {
        let mut s = Simulation::new(81);
        s.settlements.buildings_mut().clear();
        s.tick_count = DAY_LENGTH / 2;
        s.nature.weather_mut().kind = 0;
        for x in 97..=103 {
            for y in 97..=103 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        let o = &mut s.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.energy = 0.4;
        o.fear_level = 0.;
        o.sleep_debt = 0.4;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let sleep = |s: &mut Simulation, deep| rest(&mut ActionCtx::new(s, 0, 100, 100, &spatial), deep);
        assert_eq!(sleep(&mut s, true), 0.);
        assert!(sleep(&mut s, false) > 0.);
        assert!((s.organisms[0].sleep_debt - 0.325).abs() < 1e-6);
        s.nature.weather_mut().kind = 2;
        assert_eq!(sleep(&mut s, false), 0.);
        s.grid.set(101, 100, Tile::Hut);
        s.grid.set(100, 101, Tile::Fire);
        assert_eq!(sleep(&mut s, true), 0.);
        s.grid.set(100, 101, Tile::Grass);
        assert!(sleep(&mut s, true) > 0.);
        assert!(sleep(&mut s, false) > 0.);
        assert_eq!(s.organisms[0].sleep_debt, 0.);
        assert_eq!(sleep(&mut s, true), 0.);
        assert!((s.organisms[0].energy - 0.48).abs() < 1e-6);
    }
}
