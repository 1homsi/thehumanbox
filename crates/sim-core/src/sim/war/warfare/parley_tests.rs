use super::super::wars_tests::{finish, world};
use super::*;
use crate::sim::actions::ctx::ActionCtx;
use crate::sim::actions::governance;
use crate::sim::culture::tongues::{speak_alike, speak_apart};
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;

/// Two tribes of twenty, thirty tiles apart, the river tribe on bad terms with the hill tribe over old raids.
/// Person 0 is of the river, person 20 of the hill, and they stand together and speak one language.
fn quarrel() -> Simulation {
    let mut sim = world(&[("river", 20, (30.0, 50.0)), ("hill", 20, (60.0, 50.0))]);
    for o in &mut sim.organisms {
        o.office.lead(false);
    }
    sim.tribes.seed_governments().clear();
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim.tick_count = 1_000;
    for _ in 0..3 {
        sim.remember("river", "hill", MemoryKind::Raid, -0.2);
    }
    (sim.organisms[20].x, sim.organisms[20].y) = (31.0, 50.0);
    speak_alike(&mut sim);
    sim
}

fn act(sim: &mut Simulation, action: usize) -> f32 {
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let (x, y) = (sim.organisms[0].x as i32, sim.organisms[0].y as i32);
    let mut ctx = ActionCtx::new(sim, 0, x, y, &spatial);
    governance::apply(action, &mut ctx)
}

fn front_battles(sim: &mut Simulation) -> Vec<Battle> {
    let from = sim.tick_count / WAR_STEP + 1;
    for step in from..from + 15 {
        sim.tick_count = step * WAR_STEP;
        let found = sim.tick_wars();
        if !found.is_empty() {
            return found;
        }
    }
    Vec::new()
}

#[test]
fn a_leaders_declaration_is_a_real_war_and_their_peace_ends_it() {
    let mut sim = quarrel();
    sim.organisms[0].office.lead(true);
    assert!(act(&mut sim, 307) > 0.0);
    assert_eq!(sim.war.diplomacy().wars.len(), 1);
    let war = &sim.war.diplomacy().wars[0];
    assert!(war.active() && war.between("river", "hill"));
    assert_eq!(
        (war.attacker.as_str(), war.reason),
        ("river", CasusBelli::Revenge)
    );

    let battles = front_battles(&mut sim);
    assert_eq!(battles.len(), 1, "a declared war is fought");
    let id = battles[0].id.clone();
    sim.war.mobilize(battles);
    assert_eq!(act(&mut sim, 308), 0.0, "no treaty in the middle of a battle");
    finish(&mut sim, &id, BattleOutcome::Stalemate);
    sim.settle_wars();
    assert!(sim.war.diplomacy().wars[0].active());

    assert!(act(&mut sim, 308) > 0.0);
    assert_eq!(sim.war.diplomacy().wars[0].outcome, Some(WarOutcome::Peace));
    assert!(has_active_treaty(
        sim.war.treaties(),
        "river",
        "hill",
        sim.tick_count
    ));
    assert!(front_battles(&mut sim).is_empty(), "no battle follows a peace");
}

#[test]
fn an_ordinary_person_can_neither_start_a_war_nor_end_one() {
    let mut sim = quarrel();
    assert_eq!(act(&mut sim, 307), 0.0);
    assert!(sim.war.diplomacy().wars.is_empty());
    assert_eq!(
        sim.organisms[5].attitude_toward("hill"),
        0.0,
        "and nobody is stirred up"
    );
    sim.declare_war("river", "hill", CasusBelli::Land, [45, 50]);
    assert_eq!(act(&mut sim, 308), 0.0);
    assert!(sim.war.diplomacy().wars[0].active());
    assert!(sim.war.treaties().is_empty());
}

#[test]
fn a_peace_signed_when_one_side_is_ahead_gives_it_what_it_won() {
    let mut sim = quarrel();
    sim.organisms[0].office.lead(true);
    let wi = sim.declare_war("river", "hill", CasusBelli::Revenge, [45, 50]);
    sim.war.scenario().wars[wi].score = 1;
    assert!(act(&mut sim, 308) > 0.0);
    assert_eq!(sim.war.diplomacy().wars[0].winner.as_deref(), Some("river"));
    assert_eq!(sim.war.diplomacy().wars[0].outcome, Some(WarOutcome::Tribute));
}

#[test]
fn a_leader_needs_a_quarrel_people_and_the_will_to_fight() {
    let mut sim = quarrel();
    sim.organisms[0].office.lead(true);
    let mut calm = quarrel();
    calm.organisms[0].office.lead(true);
    *calm.war.scenario() = Default::default();
    calm.tribes.set_crowns(Default::default());
    assert!(calm.proclaim_war(0, "hill").is_err(), "no quarrel");

    let mut few = quarrel();
    few.organisms[0].office.lead(true);
    for o in &mut few.organisms[25..40] {
        o.alive = false;
    }
    assert!(few.proclaim_war(0, "hill").is_err(), "too few to fight");

    for _ in 0..5 {
        sim.mourn_war_dead("river");
    }
    assert!(sim.proclaim_war(0, "hill").is_err(), "too weary");
    sim.war.clear_weariness();
    assert!(sim.proclaim_war(0, "hill").is_ok());
    assert!(sim.proclaim_war(0, "hill").is_err(), "one war at a time");
}

#[test]
fn a_vassal_goes_free_only_when_the_overlord_agrees() {
    let mut sim = quarrel();
    sim.organisms[0].office.lead(true);
    let vassalage = Treaty {
        lineage_a: "river".into(),
        lineage_b: "hill".into(),
        kind: TreatyKind::Vassalage,
        signed_tick: 0,
        expires_tick: 100_000,
    };
    sim.war.record_treaty(vassalage);
    assert_eq!(act(&mut sim, 308), 0.0);
    assert_eq!(sim.war.treaties()[0].kind, TreatyKind::Vassalage);
    sim.remember("hill", "river", MemoryKind::Aid, 0.3);
    assert!(act(&mut sim, 308) > 0.0);
    assert_eq!(sim.war.treaties()[0].kind, TreatyKind::NonAggression);
}

#[test]
fn a_vassal_that_rises_fights_for_its_freedom() {
    let mut sim = quarrel();
    sim.organisms[0].office.lead(true);
    sim.war.record_treaty(Treaty {
        lineage_a: "river".into(),
        lineage_b: "hill".into(),
        kind: TreatyKind::Vassalage,
        signed_tick: 0,
        expires_tick: 100_000,
    });
    assert_eq!(sim.proclaim_war(0, "hill"), Ok(1));
    assert_eq!(sim.war.diplomacy().wars[0].reason, CasusBelli::Independence);
    assert!(sim.war.treaties().is_empty());
}

#[test]
fn a_wedding_between_two_tribes_at_war_ends_the_war() {
    let mut sim = quarrel();
    for o in &mut sim.organisms {
        let other = if o.lineage_id == "river" { "hill" } else { "river" };
        o.update_attitude(other, -0.6);
    }
    speak_apart(&mut sim); // A wedding needs no talk of terms.
    sim.declare_war("river", "hill", CasusBelli::Land, [45, 50]);
    sim.join_tribes_by_marriage(1, 21);
    assert!(has_active_treaty(
        sim.war.treaties(),
        "river",
        "hill",
        sim.tick_count
    ));
    assert!(
        front_battles(&mut sim).is_empty(),
        "nobody fights on after the wedding"
    );
    assert_eq!(sim.war.diplomacy().wars[0].outcome, Some(WarOutcome::Peace));
    let ended = sim.war.diplomacy().wars[0].ended_tick.unwrap();
    assert!(
        sim.war.treaties()[0].expires_tick >= ended + 5_000,
        "as long a peace as any war's end"
    );
}

#[test]
fn an_alliance_sworn_during_a_war_ends_it_and_stands() {
    let mut sim = quarrel();
    sim.declare_war("river", "hill", CasusBelli::Land, [45, 50]);
    let now = sim.tick_count;
    let kind = TreatyKind::Alliance;
    establish_treaty_from(
        (&mut sim.war, &mut sim.organisms),
        "river",
        "hill",
        kind,
        now,
        now + 12_000,
    );
    assert!(front_battles(&mut sim).is_empty());
    assert!(!sim.war.diplomacy().wars[0].active());
    assert_eq!(sim.war.treaties()[0].kind, TreatyKind::Alliance);
}

#[test]
fn an_ally_can_leave_a_war_that_goes_on_without_it() {
    let mut sim = quarrel();
    let wi = sim.declare_war("ford", "hill", CasusBelli::Land, [45, 50]);
    sim.war.scenario().wars[wi].attacker_allies.push("river".into());
    sim.organisms[0].office.lead(true);
    assert_eq!(sim.conclude_peace(0, "hill"), Ok(()));
    let war = &sim.war.diplomacy().wars[0];
    assert!(war.active() && !war.fights("river"));
}

#[test]
fn a_ruler_keeps_a_signed_peace_until_it_runs_out() {
    let mut sim = quarrel();
    sim.organisms[0].office.lead(true);
    let wi = sim.declare_war("river", "hill", CasusBelli::Land, [45, 50]);
    sim.end_war(wi, None);
    for _ in 0..3 {
        sim.remember("river", "hill", MemoryKind::Raid, -0.3);
    }
    assert!(sim.proclaim_war(0, "hill").is_err());
    assert!(has_active_treaty(
        sim.war.treaties(),
        "river",
        "hill",
        sim.tick_count
    ));
    sim.tick_count = sim.war.treaties()[0].expires_tick;
    assert!(sim.proclaim_war(0, "hill").is_ok());
}

#[test]
fn an_ally_cannot_leave_in_the_middle_of_a_battle() {
    let mut sim = world(&[
        ("river", 20, (30.0, 50.0)),
        ("hill", 12, (60.0, 50.0)),
        ("ford", 12, (40.0, 60.0)),
        ("marsh", 12, (60.0, 60.0)),
    ]);
    speak_alike(&mut sim);
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim.tick_count = 1_000;
    let wi = sim.declare_war("ford", "hill", CasusBelli::Land, [45, 50]);
    sim.war.scenario().wars[wi].attacker_allies.push("river".into());
    sim.war.scenario().wars[wi].allies.push("marsh".into());
    sim.organisms[0].office.lead(true);
    // River fights hill today while marsh sits it out.
    let battle = super::super::wars_tests::border_battle("river", "hill", (45, 50), &sim);
    let id = battle.id.clone();
    sim.war.mobilize(vec![battle]);
    assert!(sim.conclude_peace(0, "marsh").is_err());
    assert!(sim.war.diplomacy().wars[0].fights("river") && sim.war.treaties().is_empty());
    finish(&mut sim, &id, BattleOutcome::DefenderVictory);
    assert_eq!(sim.conclude_peace(0, "marsh"), Ok(()));
    assert!(!sim.war.diplomacy().wars[0].fights("river"));
}

#[test]
fn no_peace_of_any_kind_is_signed_on_terms_the_two_do_not_follow() {
    // A draw that peoples without a word in common fail on.
    let unlucky = (0..)
        .map(<rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64)
        .find(|rng| rng.clone().random::<f32>() >= FOLLOWED)
        .unwrap();
    let their_war = |sim: &mut Simulation| {
        sim.declare_war("river", "hill", CasusBelli::Land, [45, 50]);
    };
    let an_allys_war = |sim: &mut Simulation| {
        let wi = sim.declare_war("ford", "hill", CasusBelli::Land, [45, 50]);
        sim.war.scenario().wars[wi].attacker_allies.push("river".into());
    };
    let no_war = |_: &mut Simulation| {};
    let a_vassals_bond = |sim: &mut Simulation| {
        sim.remember("hill", "river", MemoryKind::Aid, 0.3);
        sim.war.record_treaty(Treaty {
            lineage_a: "river".into(),
            lineage_b: "hill".into(),
            kind: TreatyKind::Vassalage,
            signed_tick: 0,
            expires_tick: 100_000,
        });
    };
    type SetUp = fn(&mut Simulation);
    let paths: [(&str, SetUp); 4] = [
        ("their own war", their_war),
        ("an ally's war", an_allys_war),
        ("no war", no_war),
        ("a vassal's bond", a_vassals_bond),
    ];
    for (path, set_up) in paths {
        let mut sim = quarrel();
        sim.organisms[0].office.lead(true);
        set_up(&mut sim);
        let treaties = sim.war.treaties().len();

        speak_apart(&mut sim);
        sim.rng = unlucky.clone();
        let refused = sim.conclude_peace(0, "hill");
        assert!(
            refused.is_err_and(|why| why.contains("follow our terms")),
            "{path}"
        );
        assert!(sim.war.diplomacy().wars.iter().all(|w| w.active()), "{path}");
        assert!(
            sim.war.diplomacy().wars.iter().all(|w| w.fights("river")),
            "{path}"
        );
        assert_eq!(sim.war.diplomacy().stats.wars_ended_by_signing, 0, "{path}");
        assert_eq!(sim.war.diplomacy().stats.peace_talks_failed, 1, "{path}");
        assert_eq!(sim.war.treaties().len(), treaties, "{path}");
        assert!(
            sim.war.treaties().iter().all(|t| t.kind == TreatyKind::Vassalage),
            "{path}"
        );

        speak_alike(&mut sim);
        sim.rng = unlucky.clone();
        assert_eq!(sim.conclude_peace(0, "hill"), Ok(()), "{path}, in one language");
        assert!(
            has_active_treaty(sim.war.treaties(), "river", "hill", sim.tick_count),
            "{path}"
        );
        assert!(
            sim.war
                .treaties()
                .iter()
                .all(|t| t.kind == TreatyKind::NonAggression),
            "{path}"
        );
    }
}
