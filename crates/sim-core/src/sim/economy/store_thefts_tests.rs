use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};

fn pantry() -> Simulation {
    let mut s = Simulation::new(91);
    s.settlements.buildings_mut().clear();
    s.organisms.truncate(6);
    for (i, o) in s.organisms.iter_mut().enumerate() {
        o.lineage_id = "oak".into();
        o.alive = true;
        o.age = 2000;
        o.max_age = 4000;
        o.energy = 0.8;
        o.belongings.set_food(0);
        o.x = if i == 0 { 101. } else { 140. };
        o.y = 100.;
    }
    let mut b = Building::new(91, BuildingKind::Bakery, 100, 100, Some("oak".into()), 0);
    b.condition = 1.;
    b.stock = 10;
    s.settlements.buildings_mut().push(b);
    s
}

#[test]
fn patrol_training_and_distance_matter() {
    assert_eq!(catch_chance(&[]), 0.);
    assert!(catch_chance(&[(false, 1, 0)]) > catch_chance(&[(true, 1, 0)]));
    assert!(catch_chance(&[(false, 1, 0)]) > catch_chance(&[(false, 10, 0)]));
}
#[test]
fn hungry_people_keep_the_actual_loaves_if_no_guard_can_intervene() {
    let mut s = pantry();
    for t in 1..101 {
        tick_store_thefts(&mut s, t);
    }
    assert_eq!(s.settlements.buildings()[0].stock, 10);
    s.organisms[0].energy = 0.2;
    for t in 101..201 {
        tick_store_thefts(&mut s, t);
    }
    let taken = 10 - s.settlements.buildings()[0].stock;
    assert!(taken > 0);
    assert_eq!(s.organisms[0].belongings.food() as u32, taken * 2);
    assert_eq!(s.organisms[0].energy, 0.2);
    assert!(s.organisms[0].journey.is_none());
}
#[test]
fn a_safety_net_opens_the_store_without_a_chase() {
    let mut s = pantry();
    let mut g = Government::new("oak".into(), GovernmentKind::Republic, 1);
    g.laws.push(Law {
        kind: LawKind::SafetyNet,
        enacted_tick: 1,
    });
    s.tribes.establish("oak".into(), g);
    s.organisms[0].energy = 0.2;
    for t in 1..101 {
        tick_store_thefts(&mut s, t);
    }
    assert_eq!(s.settlements.buildings()[0].stock, 9);
    assert_eq!(s.organisms[0].belongings.food(), 2);
    assert!(!s.events.iter().any(|e| e.etype == "theft"));
}
#[test]
fn the_law_against_theft_guards_the_store_better() {
    let caught = |law: bool| {
        let mut s = pantry();
        s.organisms[1].x = 101.;
        let mut g = Government::new("oak".into(), GovernmentKind::Tribal, 1);
        if law {
            g.laws.push(Law {
                kind: LawKind::NoTheft,
                enacted_tick: 1,
            });
        }
        s.tribes.establish("oak".into(), g);
        let mut caught = 0;
        for t in 1..=8000 {
            s.events.clear();
            s.settlements.buildings_mut()[0].stock = 10;
            for (i, o) in s.organisms.iter_mut().enumerate().take(2) {
                o.energy = if i == 0 { 0.2 } else { 0.8 };
                o.belongings.set_food(0);
                o.fear_level = 0.;
                o.journey = None;
                o.wander_target = None;
            }
            tick_store_thefts(&mut s, t);
            caught += usize::from(s.events.iter().any(|e| e.detail.contains("caught them")));
        }
        caught
    };
    let (free, law) = (caught(false), caught(true));
    assert!(free > 0 && law * 10 > free * 11, "{law} caught against {free}");
}
