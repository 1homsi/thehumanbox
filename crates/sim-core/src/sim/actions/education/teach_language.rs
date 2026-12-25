use super::super::ctx::ActionCtx;
use crate::sim::culture::tongues;

const WORDS_A_LESSON: usize = 4;

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    // What a teacher passes on is the language they speak, also in a tribe they are new to.
    let ours = tongues::spoken(&ctx.sim.organisms[ctx.idx]);
    let stranger = ctx
        .near
        .iter()
        .copied()
        .find(|&n| tongues::spoken(&ctx.sim.organisms[n]) != ours);
    let Some(si) = stranger else {
        return 0.0;
    };
    let slid = ctx.sim.organisms[si].lineage_id;
    let (theirs, tick) = (tongues::spoken(&ctx.sim.organisms[si]), ctx.tick);
    let lesson = ctx.sim.organisms[ctx.idx].heritage.vocabulary().clone();
    let sim = &mut *ctx.sim;
    let pupil = &mut sim.organisms[si];
    pupil
        .heritage
        .speech()
        .learn_everyday(&lesson, WORDS_A_LESSON, tick, &mut sim.rng);
    tongues::practise(pupil, ours, 0.25);
    tongues::practise(&mut sim.organisms[ctx.idx], theirs, 0.05);
    if slid != ctx.lid {
        ctx.sim.organisms[ctx.idx].update_attitude(&slid, 0.08);
    }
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
                o.heritage
                    .speech()
                    .take_up(slot, if i == 0 { "bababa" } else { "zuzuzu" }, 1);
            }
        }
        let shared = |sim: &Simulation| tongues::between(&sim.organisms[0], &sim.organisms[1]);
        assert_eq!(shared(&sim), 0.0);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        assert!(apply(&mut ctx) > 0.0);
        let ours = sim.organisms[1].heritage.vocabulary().words();
        assert_eq!(ours.values().filter(|w| *w == "bababa").count(), WORDS_A_LESSON);
        assert_eq!(sim.organisms[1].heritage.tongues().get("river"), Some(&0.25));
        assert_eq!(shared(&sim), 0.25);
    }

    #[test]
    fn a_lesson_helps_a_newcomer_of_the_same_tribe() {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(2);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = "river".into();
            (o.x, o.y) = (100.0 + i as f32, 100.0);
        }
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        assert_eq!(apply(&mut ActionCtx::new(&mut sim, 0, 100, 100, &spatial)), 0.0);
        sim.organisms[1].lineage_id = "hill".into();
        tongues::join_people(&mut sim.organisms[1], "river".into());
        assert!(apply(&mut ActionCtx::new(&mut sim, 0, 100, 100, &spatial)) > 0.0);
        assert_eq!(sim.organisms[1].heritage.tongues().get("river"), Some(&0.25));
        assert_eq!(sim.organisms[0].heritage.tongues().get("hill"), Some(&0.05));
    }
}
