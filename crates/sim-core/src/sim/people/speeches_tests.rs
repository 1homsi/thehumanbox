use super::*;
use crate::sim::settlements::town::Town;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::test_support::{grass_patch, index_of};
use crate::sim::tribes::government::LawKind;
use crate::sim::tribes::government::{Government, GovernmentKind, Law};

fn town() -> Simulation {
    let mut s = Simulation::new(42);
    s.organisms.truncate(4);
    for o in s.organisms.iter_mut() {
        o.lineage_id = "oak".into();
        o.age = 1800;
        o.max_age = 4000;
        o.energy = 0.55;
        o.hydration = 0.8;
        o.x = 100.;
        o.y = 100.;
        o.home_x = 100.;
        o.home_y = 100.;
        o.belongings.set_wealth(0);
        o.belongings.set_food(0);
        o.wander_target = None;
        o.intent = None;
    }
    grass_patch(&mut s.grid, 95..=115, 95..=105);
    assert!(s.is_good_land_target(100, 100));
    assert!(fit_for_assembly(&s, 0));
    s.settlements.towns_mut().push(Town {
        lineage: "oak".into(),
        planned: true,
        center: [100, 100],
        ..Default::default()
    });
    let mut g = Government::new("oak".into(), GovernmentKind::Republic, 1);
    g.leader_id = Some(s.organisms[0].id.to_string());
    g.treasury = 6;
    g.laws.push(Law {
        kind: LawKind::SafetyNet,
        enacted_tick: 1,
    });
    s.tribes.establish("oak".into(), g);
    s.tick_count = DAY_LENGTH + INVITE + SESSION;
    s
}

fn check(s: &mut Simulation, i: usize) {
    let ids = index_of(s);
    s.assign_speech(i, &ids, &SpatialIndex::build(&s.organisms, 10));
}

#[test]
fn a_departure_or_empty_plaza_cannot_spend_public_money() {
    let mut s = town();
    s.organisms[0].x = 112.;
    s.tick_count -= SESSION;
    check(&mut s, 0);
    assert!(s.organisms[0].journey.is_some());
    s.tick_count += SESSION;
    check(&mut s, 0);
    s.organisms[0].x = 100.;
    for p in s.organisms.iter_mut().skip(1) {
        p.x = 115.;
    }
    check(&mut s, 0);
    assert_eq!(s.tribes.governments()["oak"].treasury, 6);
    assert!(!s.events.iter().any(|e| e.etype == "speech"));
}

#[test]
fn poorest_hungry_resident_is_helped_before_others_and_reserves_survive() {
    let mut s = town();
    s.organisms[2].energy = 0.4;
    s.organisms[3].energy = 0.36;
    s.organisms[3].belongings.set_food(1);
    check(&mut s, 0);
    assert_eq!(s.tribes.governments()["oak"].treasury, 5);
    assert_eq!(s.organisms[2].belongings.wealth(), 1);
    assert_eq!(s.organisms.iter().map(|o| o.belongings.wealth()).sum::<u32>(), 1);
    assert!(s.organisms[2].org_trust[s.organisms[0].id.as_str()] > 0.);
    assert_eq!(s.events.iter().filter(|e| e.etype == "speech").count(), 1);
}

#[test]
fn residents_can_petition_without_authorizing_spending() {
    let mut s = town();
    s.tribes.govern("oak").unwrap().laws[0].kind = LawKind::FreedomOfSpeech;
    check(&mut s, 0);
    assert_eq!(s.tribes.governments()["oak"].treasury, 6);
    assert!(s.organisms[1].org_trust[s.organisms[0].id.as_str()] > 0.);
}

#[test]
fn leaderless_plaza_does_not_draw_a_crowd() {
    let mut s = town();
    s.tick_count -= SESSION - 1;
    s.organisms[1].x = 112.;
    s.organisms[0].alive = false;
    check(&mut s, 1);
    assert!(s.organisms[1].journey.is_none());
    s.organisms[0].alive = true;
    check(&mut s, 1);
    assert!(s.organisms[1].journey.is_some());
}
