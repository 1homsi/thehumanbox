use super::super::wars_tests::{border_battle, finish, world};
use super::*;
use crate::sim::simulation::Simulation;

/// River attacks hill; ford stands by, in reach of the front and one nation with river.
fn nation_at_war() -> Simulation {
    let mut sim = world(&[
        ("river", 20, (30.0, 50.0)),
        ("hill", 12, (70.0, 50.0)),
        ("ford", 12, (40.0, 60.0)),
    ]);
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim.tribes.seed_crowns().include("river".into(), 1);
    sim.tribes.seed_crowns().include("ford".into(), 1);
    sim.tick_count = 1_000;
    sim
}

fn go_to_war(sim: &mut Simulation, reason: CasusBelli) -> Battle {
    let battle = border_battle("river", "hill", (50, 50), sim);
    let id = battle.id.clone();
    let mut battles = sim.enter_wars(vec![battle], &[(id, reason)], true);
    battles.remove(0)
}

#[test]
fn a_tribe_of_the_same_nation_marches_with_the_attacker() {
    let mut sim = nation_at_war();
    let battle = go_to_war(&mut sim, CasusBelli::Land);
    assert_eq!(battle.attackers, vec!["river".to_string(), "ford".to_string()]);
    assert_eq!(battle.initial_a as usize, battle.attacker_orgs.len());
    assert!(battle.initial_a > 4);
    let war = &sim.war.diplomacy().wars[0];
    assert_eq!(war.attacker_allies, vec!["ford".to_string()]);
    assert!(war.opposes("ford", "hill") && !war.opposes("ford", "river"));
    assert!(sim.lineages_at_war().contains("ford"));
    assert!(
        sim.war
            .diplomacy()
            .relations
            .weight("river", "ford", MemoryKind::Aid)
            > 0.0
    );
}

#[test]
fn a_weary_one_stays_home_and_loses_standing_once() {
    let mut sim = nation_at_war();
    for _ in 0..4 {
        sim.mourn_war_dead("ford");
    }
    let mut battle = go_to_war(&mut sim, CasusBelli::Land);
    assert_eq!(battle.attackers, vec!["river".to_string()]);
    let standing = sim.war.diplomacy().relations.standing("river", "ford");
    assert!(standing < 0.0);
    sim.join_allies(&mut battle, 0);
    assert_eq!(sim.war.diplomacy().relations.standing("river", "ford"), standing);
    assert_eq!(sim.war.diplomacy().stats.calls_refused, 1);
}

#[test]
fn a_sworn_ally_weighs_the_reason_and_what_it_thinks_of_both() {
    let call = |kind: TreatyKind, reason: CasusBelli, dislikes: bool| {
        let mut sim = nation_at_war();
        sim.tribes.seed_crowns().clear_membership();
        sim.war.record_treaty(Treaty {
            lineage_a: "ford".into(),
            lineage_b: "river".into(),
            kind,
            signed_tick: 0,
            expires_tick: 100_000,
        });
        if dislikes {
            sim.remember("ford", "hill", MemoryKind::Raid, -0.4);
        }
        go_to_war(&mut sim, reason).attackers.len() == 2
    };
    assert!(call(TreatyKind::Alliance, CasusBelli::Revenge, false));
    assert!(
        !call(TreatyKind::Alliance, CasusBelli::Ambition, false),
        "not for a chief's glory"
    );
    assert!(
        call(TreatyKind::Alliance, CasusBelli::Ambition, true),
        "unless they are a foe too"
    );
    assert!(
        !call(TreatyKind::Defensive, CasusBelli::Revenge, true),
        "a defensive pact is for defence"
    );
}

#[test]
fn a_friend_of_both_sides_fights_for_neither() {
    let mut sim = nation_at_war();
    sim.war.record_treaty(Treaty {
        lineage_a: "ford".into(),
        lineage_b: "hill".into(),
        kind: TreatyKind::NonAggression,
        signed_tick: 0,
        expires_tick: 100_000,
    });
    assert_eq!(go_to_war(&mut sim, CasusBelli::Revenge).attackers.len(), 1);
}

#[test]
fn blame_and_peace_cover_everyone_who_fought() {
    let mut sim = nation_at_war();
    let battle = go_to_war(&mut sim, CasusBelli::Land);
    let id = battle.id.clone();
    sim.war.mobilize(vec![battle]);
    finish(&mut sim, &id, BattleOutcome::DefenderVictory);
    sim.settle_wars();
    assert!(!sim.war.diplomacy().wars[0].active());
    assert!(sim.war.diplomacy().wars[0].won_by("hill"));
    let relations = &sim.war.diplomacy().relations;
    assert!(relations.weight("ford", "hill", MemoryKind::BattleLost) < 0.0);
    assert!(relations.weight("hill", "ford", MemoryKind::BattleWon) < 0.0);
    assert!(has_active_treaty(
        sim.war.treaties(),
        "ford",
        "hill",
        sim.tick_count
    ));
}

#[test]
fn no_more_than_two_tribes_march_beside_a_side() {
    let mut sim = world(&[
        ("river", 9, (30.0, 50.0)),
        ("hill", 8, (70.0, 50.0)),
        ("ford", 8, (40.0, 60.0)),
        ("marsh", 8, (40.0, 40.0)),
        ("dune", 8, (30.0, 60.0)),
    ]);
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    for l in ["river", "ford", "marsh", "dune"] {
        sim.tribes.seed_crowns().include(l.into(), 1);
    }
    assert_eq!(go_to_war(&mut sim, CasusBelli::Revenge).attackers.len(), 3);
    assert_eq!(
        sim.war.diplomacy().stats.calls_refused,
        0,
        "the third was willing"
    );
}

#[test]
fn allies_who_have_signed_with_each_other_are_not_called_to_opposite_sides() {
    let sides = |signed: bool| {
        let mut sim = world(&[
            ("river", 20, (30.0, 50.0)),
            ("hill", 12, (70.0, 50.0)),
            ("ford", 12, (40.0, 60.0)),
            ("marsh", 12, (60.0, 60.0)),
        ]);
        *sim.war.scenario() = Default::default();
        sim.tribes.set_crowns(Default::default());
        for (l, nation) in [("river", 1), ("ford", 1), ("hill", 2), ("marsh", 2)] {
            sim.tribes.seed_crowns().include(l.into(), nation);
        }
        sim.tick_count = 1_000;
        if signed {
            sim.war.record_treaty(Treaty {
                lineage_a: "ford".into(),
                lineage_b: "marsh".into(),
                kind: TreatyKind::NonAggression,
                signed_tick: 0,
                expires_tick: 100_000,
            });
        }
        let battle = go_to_war(&mut sim, CasusBelli::Land);
        (battle.attackers.join(" "), battle.defenders.join(" "))
    };
    assert_eq!(sides(false), ("river ford".into(), "hill marsh".into()));
    // The defender calls first, so it is the attacker's ally who stays home.
    assert_eq!(sides(true), ("river".into(), "hill marsh".into()));
}

#[test]
fn a_tribe_with_its_own_war_that_day_is_not_called_to_another() {
    let mut sim = world(&[
        ("river", 20, (30.0, 50.0)),
        ("hill", 12, (70.0, 50.0)),
        ("ford", 12, (40.0, 60.0)),
        ("dune", 12, (70.0, 70.0)),
    ]);
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim.tribes.seed_crowns().include("river".into(), 1);
    sim.tribes.seed_crowns().include("ford".into(), 1);
    sim.tick_count = 1_000;
    let day = vec![
        border_battle("river", "hill", (50, 50), &sim),
        border_battle("ford", "dune", (55, 65), &sim),
    ];
    let reasons: Vec<_> = day.iter().map(|b| (b.id.clone(), CasusBelli::Land)).collect();
    let day = sim.enter_wars(day, &reasons, true);
    let sides: Vec<_> = day.iter().map(|b| b.attackers.clone()).collect();
    assert_eq!(sides, vec![vec!["river".to_string()], vec!["ford".to_string()]]);
}
