use super::super::wars_tests::world;
use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::war::relations::MemoryKind;

fn realm(boldness: f32) -> Simulation {
    let mut sim = world(&[("river", 20, (30.0, 50.0)), ("hill", 20, (60.0, 50.0))]);
    for o in &mut sim.organisms {
        o.office.lead(false);
    }
    sim.tribes.seed_governments().clear();
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim.organisms[0].office.lead(true);
    sim.organisms[0].traits.aggression = boldness;
    sim.organisms[20].office.lead(true);
    sim.organisms[20].traits.aggression = 0.0;
    sim
}

/// Sixty days of councils, with one call every `stride` ticks.
fn sixty_days(sim: &mut Simulation, stride: u64) -> bool {
    crate::sim::beat::set_span(stride);
    for turn in 1..=60 * DAY_LENGTH / stride {
        sim.tick_count = turn * stride;
        sim.tick_councils();
    }
    crate::sim::beat::set_span(1);
    !sim.war.diplomacy().wars.is_empty()
}

#[test]
fn a_bold_ruler_with_a_quarrel_goes_to_war_at_either_speed_and_a_mild_or_contented_one_does_not() {
    for stride in [1, 256] {
        let mut bold = realm(0.8);
        bold.remember("river", "hill", MemoryKind::Raid, -0.6);
        assert!(sixty_days(&mut bold, stride), "stride {stride}");
        assert_eq!(bold.war.diplomacy().wars[0].attacker, "river");
        assert_eq!(bold.war.diplomacy().stats.wars_proclaimed, 1);
        assert!(bold
            .events
            .iter()
            .any(|e| e.detail.contains("called their people to war")));

        let mut mild = realm(0.0);
        mild.remember("river", "hill", MemoryKind::Raid, -0.6);
        assert!(!sixty_days(&mut mild, stride));

        assert!(!sixty_days(&mut realm(0.8), stride), "no quarrel, no war");
    }
}

#[test]
fn a_ruler_who_is_losing_sues_for_peace_and_one_who_is_not_fights_on() {
    let mut sim = realm(0.0);
    let wi = sim.declare_war("river", "hill", CasusBelli::Land, [45, 50]);
    sim.war.scenario().wars[wi].fought = 1;
    sixty_days(&mut sim, 1);
    assert!(sim.war.diplomacy().wars[0].active(), "nobody is losing");

    sim.war.scenario().wars[0].score = 1;
    sixty_days(&mut sim, 1);
    let war = &sim.war.diplomacy().wars[0];
    assert_eq!(war.winner.as_deref(), Some("river"));
    assert_eq!(sim.war.diplomacy().stats.wars_ended_by_signing, 1);
}
