use super::super::ctx::ActionCtx;
use crate::sim::civ::society::tongues;

const WORDS_A_LESSON: usize = 4;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let stranger = ctx
        .near
        .iter()
        .copied()
        .find(|&n| ctx.sim.organisms[n].lineage_id != ctx.lid);
    let Some(si) = stranger else {
        return 0.0;
    };
    let slid = ctx.sim.organisms[si].lineage_id;
    let (ours, tick) = (ctx.sim.organisms[ctx.idx].lineage_id, ctx.tick);
    let lesson = ctx.sim.organisms[ctx.idx].vocabulary.clone();
    let sim = &mut *ctx.sim;
    let pupil = &mut sim.organisms[si];
    pupil
        .vocabulary
        .learn_everyday(&lesson, WORDS_A_LESSON, tick, &mut sim.rng);
    tongues::practise(pupil, ours, 0.25);
    tongues::practise(&mut sim.organisms[ctx.idx], slid, 0.05);
    ctx.sim.organisms[ctx.idx].update_attitude(&slid, 0.08);
    ctx.think("bridging the gap between us through shared words");
    ctx.discover(
        "language_teaching",
        "taught our language to someone from another group",
    );
    ctx.event("culture", "language lessons bridge two groups together");
    0.012
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::spatial::SpatialIndex;

    #[test]
    fn a_lesson_passes_on_words_and_some_of_the_language() {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(2);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = if i == 0 { "river".into() } else { "hill".into() };
            (o.x, o.y) = (100.0 + i as f32, 100.0);
            for slot in 0..24 {
                o.vocabulary
                    .take_up(slot, if i == 0 { "bababa" } else { "zuzuzu" }, 1);
            }
        }
        let shared = |sim: &Simulation| tongues::between(&sim.organisms[0], &sim.organisms[1]);
        assert_eq!(shared(&sim), 0.0);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        assert!(apply(&mut ctx) > 0.0);
        let ours = sim.organisms[1].vocabulary.words();
        assert_eq!(ours.values().filter(|w| *w == "bababa").count(), WORDS_A_LESSON);
        assert_eq!(sim.organisms[1].tongues.get("river"), Some(&0.25));
        assert_eq!(shared(&sim), 0.25);
    }
}
