use super::super::ctx::ActionCtx;
use crate::sim::simulation::Simulation;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    if ctx.org().belongings.wood() == 0 {
        return 0.0;
    }
    if !ctx.org().knowledge.discoveries().contains("scroll_writing") {
        return 0.0;
    }
    let Some(book) = ctx.sim.book_at_hand(ctx.idx, Simulation::wants_copying) else {
        ctx.think("no scroll here to copy");
        return 0.0;
    };
    ctx.sim.copy_book(book);
    ctx.org_mut().belongings.take_wood(1);
    ctx.think("making a copy so knowledge can spread");
    ctx.discover("scroll_copying", "copied a scroll to spread knowledge further");
    ctx.event("build", "a scroll is copied to preserve and share knowledge");
    0.008
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::spatial::SpatialIndex;

    #[test]
    fn a_book_with_copies_enough_gives_way_to_the_next() {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(1);
        sim.settlements.buildings_mut().clear();
        let o = &mut sim.organisms[0];
        o.alive = true;
        o.lineage_id = "clan".into();
        (o.x, o.y, o.home_x, o.home_y) = (100.0, 100.0, 100.0, 100.0);
        o.discover("scroll_writing");
        o.belongings.set_wood(5);
        sim.tribes
            .enter_era("clan".into(), crate::sim::tribes::eras::Era::Classical);
        let mut library = Building::new(1, BuildingKind::Library, 101, 100, Some("clan".into()), 1);
        library.condition = 1.0;
        sim.settlements.buildings_mut().push(library);
        sim.write_books(&[0, 0]);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let copy = |sim: &mut Simulation| apply(&mut ActionCtx::new(sim, 0, 100, 100, &spatial));
        sim.culture.set_copies(0, 20);
        assert!(copy(&mut sim) > 0.0);
        assert_eq!(
            (sim.culture.books()[0].copies, sim.culture.books()[1].copies),
            (20, 2)
        );
        sim.culture.set_copies(1, 20);
        assert_eq!(copy(&mut sim), 0.0);
        assert_eq!(sim.organisms[0].belongings.wood(), 4, "no wood spent on nothing");
    }
}
