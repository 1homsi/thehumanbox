use super::super::ctx::ActionCtx;
use crate::organism::animal::PASTURE_REACH;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let o = ctx.org();
    if o.energy < 0.35 || o.hydration < 0.35 || o.travel.mounted_vehicle().is_some() {
        return 0.;
    }
    // Daytime grazing is normal. Gather strays first, then bring animals
    // at the pasture edge closer to shelter at night or in a storm.
    let shelter = ctx.sim.is_night() || ctx.sim.nature.weather().kind >= 2;
    let grid = &ctx.sim.grid;
    let step = ctx
        .sim
        .wildlife
        .animals()
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            let (px, py) = a.pen?;
            if !a.alive
                || a.away
                || a.sleeping
                || a.keeper.as_deref() != Some(o.lineage_id.as_str())
                || (a.x - o.x).abs() + (a.y - o.y).abs() > 3.
            {
                return None;
            }
            let (x, y) = (a.x as i32, a.y as i32);
            let distance = x.abs_diff(px).max(y.abs_diff(py));
            if distance <= if shelter { 1 } else { PASTURE_REACH as u32 } {
                return None;
            }
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .map(|(dx, dy)| (x + dx, y + dy))
                .find(|&(nx, ny)| {
                    (nx.abs_diff(px) < x.abs_diff(px) || ny.abs_diff(py) < y.abs_diff(py))
                        && grid.get(nx, ny).road_ground()
                        && a.kind.fits_ground(grid.get(nx, ny))
                        && grid.hazard_at(nx, ny) < 0.45
                })
                .map(|pos| (distance, i, pos))
        })
        .max_by_key(|entry| entry.0);
    let Some((_, i, (x, y))) = step else {
        return 0.;
    };
    let a = &mut ctx.sim.wildlife.animals_mut()[i];
    a.x = x as f32;
    a.y = y as f32;
    ctx.think("guiding livestock home");
    ctx.discover("herding", "began herding animals");
    0.006
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};
    use crate::world::tiles::Tile;

    #[test]
    fn shepherds_lead_only_their_own_strays_over_safe_ground() {
        let mut s = Simulation::new(81);
        let o = &mut s.organisms[0];
        o.x = 104.;
        o.y = 100.;
        o.energy = 0.9;
        o.hydration = 0.9;
        let mut sheep = Animal::new(1, 104., 100., AnimalKind::Sheep);
        sheep.pen = Some((100, 100));
        sheep.keeper = Some(o.lineage_id.to_string());
        let mut neighbor = Animal::new(2, 105., 100., AnimalKind::Sheep);
        neighbor.keeper = Some("neighbor".into());
        neighbor.pen = sheep.pen;
        s.wildlife.replace_animals(vec![sheep, neighbor]);
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let mut ctx = ActionCtx::new(&mut s, 0, 104, 100, &spatial);
        ctx.sim.grid.set(103, 100, Tile::Fire);
        assert_eq!(apply(&mut ctx), 0.);
        assert!(!ctx.org().knowledge.discoveries().contains("herding"));
        ctx.sim.grid.set(103, 100, Tile::Grass);
        assert!(apply(&mut ctx) > 0.);
        assert_eq!(ctx.sim.wildlife.animals()[0].x, 103.);
        assert_eq!(ctx.sim.wildlife.animals()[1].x, 105.);
        assert!(ctx.org().knowledge.discoveries().contains("herding"));
    }
}
