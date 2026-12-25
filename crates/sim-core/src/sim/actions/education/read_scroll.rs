use super::super::ctx::ActionCtx;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let Some(book) = ctx.sim.book_at_hand(ctx.idx, |_| true) else {
        ctx.think("nothing here to read");
        return 0.0;
    };
    let learned = ctx.sim.study_book(ctx.idx, book);
    ctx.org_mut().boredom = (ctx.org().boredom - 0.10).max(0.0);
    ctx.think("absorbing the words of those who came before");
    ctx.discover("scroll_reading", "read a scroll and absorbed its knowledge");
    match learned {
        Some(what) => {
            let what = what.replace('_', " ");
            ctx.event("culture", &format!("learned {what} from a scroll"));
            0.020
        }
        None => 0.008,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;

    #[test]
    fn a_scroll_teaches_what_it_records_and_needs_to_be_there() {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(2);
        sim.settlements.buildings.clear();
        for o in &mut sim.organisms {
            o.alive = true;
            o.lineage_id = "clan".into();
            (o.x, o.y, o.home_x, o.home_y) = (100.0, 100.0, 100.0, 100.0);
            o.knowledge.discoveries_mut().clear();
        }
        sim.tribes
            .lineage_eras
            .insert("clan".into(), crate::sim::tribes::eras::Era::Classical);
        let mut library = Building::new(1, BuildingKind::Library, 101, 100, Some("clan".into()), 1);
        library.condition = 1.0;
        sim.settlements.buildings.push(library);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        assert_eq!(apply(&mut ActionCtx::new(&mut sim, 1, 100, 100, &spatial)), 0.0);
        sim.organisms[0].discover("herding");
        sim.write_books(&[0]);
        assert!(apply(&mut ActionCtx::new(&mut sim, 1, 100, 100, &spatial)) > 0.0);
        assert!(sim.organisms[1].knowledge.discoveries().contains("herding"));
    }
}
