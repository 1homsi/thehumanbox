//! Autonomous diplomacy, religion founding, schisms and recounts.

use super::*;
use crate::sim::culture::works::Religion;
use crate::sim::culture::works::ReligionKind;
use crate::sim::tribes::government::Government;
use crate::sim::tribes::government::GovernmentKind;
use crate::sim::tribes::government::Law;
use crate::sim::tribes::government::LawKind;

#[test]
fn autonomous_diplomacy_respects_active_battles_and_keeps_one_treaty() {
    use crate::sim::war::warfare::{Battle, BattleScale, TreatyKind};

    let mut sim = Simulation::new(0xD1_9101);
    sim.organisms.clear();
    let mut river = test_org("river-one", "River", "river", 50.0, 50.0);
    let mut hill = test_org("hill-one", "Hill", "hill", 51.0, 50.0);
    river.conflict.feel("hill".into(), 0.8);
    hill.conflict.feel("river".into(), 0.8);
    sim.organisms.extend([river, hill]);
    sim.war.mobilize(vec![Battle {
        id: "battle-river-hill".into(),
        attackers: vec!["river".into()],
        defenders: vec!["hill".into()],
        attacker_orgs: vec!["river-one".into()],
        defender_orgs: vec!["hill-one".into()],
        scale: BattleScale::Skirmish,
        location: (50, 50),
        started_tick: 100,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 1,
        initial_d: 1,
    }]);

    sim.tick_count = 800;
    tick_diplomacy(&mut sim);
    assert!(sim.war.treaties().is_empty());

    sim.war.staged_battles()[0].ended_tick = Some(900);
    sim.tick_count = 1_600;
    tick_diplomacy(&mut sim);
    assert_eq!(sim.war.treaties().len(), 1);
    assert_eq!(sim.war.treaties()[0].kind, TreatyKind::Alliance);

    sim.tick_count = 2_400;
    tick_diplomacy(&mut sim);
    assert_eq!(sim.war.treaties().len(), 1);
}

#[test]
fn autonomous_religion_founding_assigns_a_real_founder() {
    let mut sim = Simulation::new(0xFA_1001);
    sim.organisms.truncate(5);
    sim.culture.reset_faiths();
    sim.culture.seed_faith(Religion {
        id: "rel1".into(),
        kind: ReligionKind::Animism,
        name: "Existing Path".into(),
        founded_tick: 1,
        founder_lineage: "other-lineage".into(),
        adherents: 0,
        last_milestone: None,
    });
    sim.culture.seed_faith_id(1);
    let lineage = "autonomous-faith-lineage";
    for organism in &mut sim.organisms {
        organism.alive = true;
        organism.lineage_id = lineage.into();
        organism.heritage.follow(None);
        organism.heritage.devotion(0.0);
    }
    sim.tribes.lineage_aggregates.clear();
    sim.tribes.lineage_eras.insert(lineage.into(), Era::PreStone);

    for attempt in 1..=500 {
        sim.tick_count = attempt * 2_400;
        tick_religion_founding(&mut sim);
        if sim.culture.religions().len() > 1 {
            break;
        }
    }

    let religion = sim
        .culture
        .religions()
        .iter()
        .find(|religion| religion.founder_lineage == lineage)
        .expect("a faith should eventually be founded");
    assert_eq!(religion.id, "rel2");
    let followers: Vec<_> = sim
        .organisms
        .iter()
        .filter(|organism| organism.alive && organism.heritage.faith() == Some(religion.id.as_str()))
        .collect();
    assert_eq!(followers.len(), 1);
    assert!(followers[0].heritage.piety() >= 0.30);
    assert_eq!(religion.adherents, 1);
}

#[test]
fn autonomous_schism_uses_unique_ids_and_recounts_both_faiths() {
    let mut sim = Simulation::new(0xFA_1003);
    sim.organisms.clear();
    for index in 0..12 {
        let mut follower = test_org(
            &format!("follower-{index}"),
            &format!("Follower {index}"),
            "shared-lineage",
            20.0 + index as f32,
            20.0,
        );
        follower.heritage.follow(Some("rel1".into()));
        sim.organisms.push(follower);
    }
    sim.culture.reset_faiths();
    sim.culture.seed_faith(Religion {
        id: "rel1".into(),
        kind: ReligionKind::Animism,
        name: "Parent Path".into(),
        founded_tick: 1,
        founder_lineage: "shared-lineage".into(),
        adherents: 12,
        last_milestone: None,
    });
    sim.culture.seed_faith_id(1);

    for attempt in 1..=1_000 {
        sim.tick_count = attempt * 1_600;
        tick_religion_schism(&mut sim);
        if sim.culture.religions().len() > 1 {
            break;
        }
    }

    assert_eq!(sim.culture.religions().len(), 2);
    assert!(sim
        .culture
        .religions()
        .iter()
        .any(|religion| religion.id == "rel2"));
    assert_eq!(
        sim.culture
            .religions()
            .iter()
            .map(|religion| religion.adherents)
            .sum::<u32>(),
        12
    );
    assert!(sim
        .culture
        .religions()
        .iter()
        .find(|religion| religion.id == "rel1")
        .is_some_and(|religion| religion.adherents > 0));
}

#[test]
fn periodic_religion_recount_sets_extinct_faiths_to_zero() {
    let mut sim = Simulation::new(0xFA_1002);
    for organism in &mut sim.organisms {
        organism.heritage.follow(None);
    }
    sim.culture.reset_faiths();
    sim.culture.seed_faith(Religion {
        id: "rel-extinct".into(),
        kind: ReligionKind::Animism,
        name: "Forgotten Path".into(),
        founded_tick: 1,
        founder_lineage: "extinct-lineage".into(),
        adherents: 42,
        last_milestone: None,
    });

    tick_religion_adherents(&mut sim);

    assert_eq!(sim.culture.religions()[0].adherents, 0);
}

#[test]
fn a_state_religion_draws_the_undecided_to_the_tribes_own_faith() {
    let believers = |state: bool| {
        let mut sim = Simulation::new(0xC1_0009);
        sim.organisms = (0..300)
            .map(|i| {
                Organism::new(
                    format!("p{i}"),
                    String::new(),
                    0.0,
                    0.0,
                    0,
                    String::new(),
                    "clan",
                    4000,
                    Traits::default(),
                )
            })
            .collect();
        sim.culture.reset_faiths();
        sim.culture.seed_faith(Religion {
            id: "own".into(),
            kind: ReligionKind::Animism,
            name: "Own Way".into(),
            founded_tick: 0,
            founder_lineage: "clan".into(),
            adherents: 0,
            last_milestone: None,
        });
        let mut government = Government::new("clan".into(), GovernmentKind::Monarchy, 0);
        if state {
            government.laws.push(Law {
                kind: LawKind::Religion,
                enacted_tick: 0,
            });
        }
        sim.tribes.governments.insert("clan".into(), government);
        for _ in 0..20 {
            tick_religion_adherents(&mut sim);
        }
        sim.culture.religions()[0].adherents
    };
    let (free, state) = (believers(false), believers(true));
    assert!(free > 0 && state > free, "{state} believers against {free}");
}
