use super::super::ctx::ActionCtx;
use crate::sim::war::warfare::FieldFortification;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().inv_stone == 0 && ctx.org().inv_wood == 0 {
        return 0.0;
    }
    let (ix, iy) = (ctx.ix, ctx.iy);
    let lineage_id = ctx.lid.to_string();
    // One dig makes the position. It can be dug again once it has worn away (see `tick`).
    if ctx
        .sim
        .war
        .field_fortifications
        .iter()
        .any(|f| f.x == ix && f.y == iy && f.lineage_id == lineage_id)
    {
        ctx.think("the position is already dug");
        return 0.0;
    }
    ctx.consume_material();
    ctx.sim.grid.add_structure(ix, iy, 0.12);
    ctx.sim.settlements.active_structure_tiles.insert((ix, iy));
    if let Some(fortification) = ctx
        .sim
        .war
        .field_fortifications
        .iter_mut()
        .find(|fortification| fortification.x == ix && fortification.y == iy)
    {
        fortification.lineage_id = lineage_id;
    } else {
        ctx.sim.war.field_fortifications.push(FieldFortification {
            x: ix,
            y: iy,
            lineage_id,
        });
    }
    ctx.think("digging in");
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;

    fn dig(sim: &mut Simulation) -> f32 {
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(sim, 0, 100, 100, &spatial);
        apply(&mut ctx)
    }

    #[test]
    fn a_tribe_digs_a_position_once_until_it_wears_away_or_another_tribe_takes_it() {
        let mut sim = Simulation::new(42);
        let o = &mut sim.organisms[0];
        (o.x, o.y, o.inv_stone, o.inv_wood) = (100.0, 100.0, 5, 0);
        assert!(dig(&mut sim) > 0.0);
        let dug = sim.grid.structure_at(100, 100);
        assert_eq!(sim.organisms[0].inv_stone, 4);

        assert_eq!(dig(&mut sim), 0.0, "nothing is left to dig");
        assert_eq!(sim.organisms[0].inv_stone, 4, "and it costs nothing");
        assert_eq!(sim.grid.structure_at(100, 100), dug);

        sim.organisms[0].lineage_id = "strangers".into();
        assert!(dig(&mut sim) > 0.0, "another tribe takes it over");
        assert_eq!(sim.war.field_fortifications.len(), 1);

        sim.war.field_fortifications.clear();
        assert!(dig(&mut sim) > 0.0, "a worn-away position is dug again");
    }
}
