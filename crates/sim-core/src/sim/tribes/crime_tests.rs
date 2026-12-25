use crate::organism::organism::Harm;
use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::organism::Organism;
use crate::organism::traits::Traits;
use crate::sim::tribes::government::Government;

fn person(id: &str, lid: &str, wealth: u32) -> Organism {
    let mut o = Organism::new(
        id,
        id.into(),
        0.0,
        0.0,
        0,
        String::new(),
        lid,
        9000,
        Traits::default(),
    );
    o.alive = true;
    o.age = 2000;
    o.max_age = 4000;
    o.health = 1.0;
    o.comfort = 0.5;
    o.belongings.set_wealth(wealth);
    o
}

fn tribe(sim: &mut Simulation, lid: &str, kind: GovernmentKind) {
    sim.organisms.clear();
    sim.events.clear();
    sim.headlines.clear();
    sim.organisms.push(person("rich", lid, 40));
    for i in 0..7 {
        sim.organisms.push(person(&format!("poor{i}"), lid, 0));
    }
    sim.tribes
        .governments
        .insert(lid.into(), Government::new(lid.into(), kind, 0));
}

fn total(sim: &Simulation, lid: &str) -> u64 {
    sim.organisms
        .iter()
        .filter(|o| o.lineage_id == lid)
        .map(|o| u64::from(o.belongings.wealth()))
        .sum()
}

#[test]
fn distance_and_family_limit_targets() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "stark", GovernmentKind::Tribal);
    sim.organisms[0].x = 50.;
    sim.organisms[2].belongings.set_wealth(8);
    assert_eq!(target_near(&sim, &[0, 1, 2], 1), Some(2));
    sim.organisms[1].parent_id = sim.organisms[2].id.to_string();
    assert_eq!(target_near(&sim, &[0, 1, 2], 1), None);
}

#[test]
fn local_witnesses_and_known_offenders_change_the_aftermath() {
    let mut s = Simulation::new(4);
    tribe(&mut s, "stark", GovernmentKind::Tribal);
    let members = [0, 1, 2];
    let civilian = witnesses(&s, &members, 1, 0);
    s.organisms[2].belongings.set_specialty(Some("officer".into()));
    assert!(witnesses(&s, &members, 1, 0) > civilian);
    s.organisms[2].x = 20.;
    assert_eq!(witnesses(&s, &members, 1, 0), 0.);
    for caught in [false, true] {
        settle_theft(
            &mut s,
            "stark",
            1,
            0,
            Roll {
                caught,
                murder: false,
            },
            1,
        );
        assert_eq!(s.organisms[0].org_trust.contains_key("poor0"), caught);
        assert_eq!(total(&s, "stark"), 40);
    }
}

#[test]
fn a_tribe_with_uneven_wealth_has_thefts_from_its_richest_member() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "stark", GovernmentKind::Tribal);
    let mut day = 0u64;
    while !sim.events.iter().any(|e| e.etype == "theft") && day < 400 {
        day += 1;
        tick_crime(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
    }
    assert!(
        sim.events.iter().any(|e| e.etype == "theft"),
        "a theft happens within 400 days"
    );
    assert!(sim.tribes.lineage_crime["stark"].thefts >= 1);
}

#[test]
fn an_even_tribe_has_no_thefts() {
    let mut sim = Simulation::new(4);
    sim.organisms.clear();
    for i in 0..9 {
        sim.organisms.push(person(&format!("p{i}"), "even", 5));
    }
    for day in 1..=200u64 {
        tick_crime(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
    }
    assert!(!sim.events.iter().any(|e| e.etype == "theft"));
}

#[test]
fn goods_are_kept_by_the_thief_when_unseen_and_conserved_always() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "clan", GovernmentKind::Monarchy);
    let before = total(&sim, "clan") + sim.tribes.governments["clan"].treasury;
    settle_theft(
        &mut sim,
        "clan",
        1,
        0,
        Roll {
            caught: false,
            murder: false,
        },
        100,
    );
    assert_eq!(sim.organisms[0].belongings.wealth(), 30);
    assert_eq!(sim.organisms[1].belongings.wealth(), 10);
    assert_eq!(
        total(&sim, "clan") + sim.tribes.governments["clan"].treasury,
        before
    );
    assert_eq!(sim.tribes.lineage_crime["clan"].punished, 0);
}

#[test]
fn a_tribe_with_no_state_gets_the_goods_back() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "band", GovernmentKind::Tribal);
    settle_theft(
        &mut sim,
        "band",
        1,
        0,
        Roll {
            caught: true,
            murder: false,
        },
        100,
    );
    assert_eq!(
        sim.organisms[0].belongings.wealth(),
        40,
        "the victim has the goods back"
    );
    assert_eq!(sim.organisms[1].belongings.wealth(), 0, "the thief keeps nothing");
    assert!(sim.organisms[1].comfort < 0.5, "the thief is shamed");
    assert_eq!(sim.tribes.lineage_crime["band"].punished, 1);
}

#[test]
fn a_monarchy_fines_the_thief_into_its_treasury() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "realm", GovernmentKind::Monarchy);
    let before_health = sim.organisms[1].health;
    settle_theft(
        &mut sim,
        "realm",
        1,
        0,
        Roll {
            caught: true,
            murder: false,
        },
        100,
    );
    assert_eq!(sim.organisms[0].belongings.wealth(), 30);
    assert_eq!(sim.organisms[1].belongings.wealth(), 0);
    assert_eq!(sim.tribes.governments["realm"].treasury, 10);
    assert!(sim.organisms[1].health < before_health, "the thief is flogged");
    assert!(sim.organisms[1].health >= 0.05, "the flogging is never fatal");
}

fn enact(sim: &mut Simulation, lid: &str, kind: LawKind) {
    let law = crate::sim::tribes::government::Law {
        kind,
        enacted_tick: 0,
    };
    sim.tribes.governments.get_mut(lid).unwrap().laws.push(law);
}

#[test]
fn the_law_against_theft_catches_more_thieves() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "clan", GovernmentKind::Tribal);
    let caught = |sim: &Simulation| {
        (0..100)
            .filter(|&i| {
                roll_theft(
                    sim.tribes.governments.get("clan"),
                    1.0,
                    (i as f32 + 0.5) / 100.0,
                    0.99,
                )
                .caught
            })
            .count()
    };
    assert_eq!(caught(&sim), 40);
    enact(&mut sim, "clan", LawKind::NoTheft);
    assert_eq!(caught(&sim), 55);
}

#[test]
fn the_law_against_murder_spares_victims_and_finds_killers() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "clan", GovernmentKind::Tribal);
    let killings = |sim: &Simulation| {
        (0..1000)
            .filter(|&i| {
                roll_theft(
                    sim.tribes.governments.get("clan"),
                    0.0,
                    0.99,
                    (i as f32 + 0.5) / 1000.0,
                )
                .murder
            })
            .count()
    };
    let killers_caught = |sim: &Simulation| {
        (0..100)
            .filter(|&i| {
                roll_theft(
                    sim.tribes.governments.get("clan"),
                    0.0,
                    (i as f32 + 0.5) / 100.0,
                    0.0,
                )
                .caught
            })
            .count()
    };
    assert_eq!((killings(&sim), killers_caught(&sim)), (50, 10));
    enact(&mut sim, "clan", LawKind::NoMurder);
    assert_eq!((killings(&sim), killers_caught(&sim)), (30, 15));
    assert!(
        !roll_theft(sim.tribes.governments.get("clan"), 1.0, 0.5, 0.99).caught,
        "a plain theft is no easier to see"
    );
}

#[test]
fn property_rights_send_half_of_the_goods_back_to_their_owner() {
    for kind in [GovernmentKind::Monarchy, GovernmentKind::Republic] {
        let mut sim = Simulation::new(4);
        tribe(&mut sim, "realm", kind);
        enact(&mut sim, "realm", LawKind::PropertyRights);
        let roll = Roll {
            caught: true,
            murder: false,
        };
        settle_theft(&mut sim, "realm", 1, 0, roll, 100);
        assert_eq!(sim.organisms[0].belongings.wealth(), 35);
        assert_eq!(sim.organisms[1].belongings.wealth(), 0);
        assert_eq!(sim.tribes.governments["realm"].treasury, 5);
    }
}

#[test]
fn a_thief_who_is_unseen_can_kill_the_victim() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "fierce", GovernmentKind::Tribal);
    settle_theft(
        &mut sim,
        "fierce",
        1,
        0,
        Roll {
            caught: false,
            murder: true,
        },
        100,
    );
    assert_eq!(sim.organisms[0].health, 0.0);
    assert_eq!(sim.organisms[0].fatal_harm(100), Some(Harm::Murder));
    assert_eq!(sim.tribes.lineage_crime["fierce"].murders, 1);
    assert!(sim.events.iter().any(|e| e.etype == "murder"));
    assert_eq!(sim.organisms[1].health, 1.0, "the killer is not hurt when unseen");
}

#[test]
fn a_killer_caught_by_a_state_is_executed() {
    let mut sim = Simulation::new(4);
    tribe(&mut sim, "throne", GovernmentKind::Empire);
    settle_theft(
        &mut sim,
        "throne",
        1,
        0,
        Roll {
            caught: true,
            murder: true,
        },
        100,
    );
    assert_eq!(sim.organisms[0].health, 0.0);
    assert_eq!(sim.organisms[1].health, 0.0);
    assert_eq!(sim.organisms[1].fatal_harm(100), Some(Harm::Execution));
}

#[test]
fn the_same_seed_gives_the_same_crimes() {
    let run = || {
        let mut sim = Simulation::new(9);
        tribe(&mut sim, "same", GovernmentKind::Republic);
        for day in 1..=300u64 {
            tick_crime(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
        }
        sim.events
            .iter()
            .map(|e| format!("{}{}{}", e.tick, e.actor, e.detail))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}
