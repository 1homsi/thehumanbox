use crate::sim::simulation::Simulation;

use super::*;
use crate::organism::organism::Organism;
use crate::organism::traits::Traits;

fn person(id: &str, lid: &str, wealth: u32) -> Organism {
    let mut o = Organism::new(
        id,
        "x".into(),
        0.0,
        0.0,
        0,
        String::new(),
        lid,
        9000,
        Traits::default(),
    );
    o.alive = true;
    o.belongings.set_wealth(wealth);
    o
}

#[test]
fn a_stark_tribe_with_a_poor_majority_rises_and_shares_the_wealth() {
    let mut sim = Simulation::new(4);
    sim.organisms.clear();
    sim.events.clear();
    sim.organisms.push(person("rich", "stark", 40));
    for i in 0..9 {
        sim.organisms.push(person(&format!("poor{i}"), "stark", 0));
    }
    let mut day = 0u64;
    while !sim.events.iter().any(|e| e.etype == "rebellion") && day < 50 {
        day += 1;
        tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
    }
    assert!(
        sim.events.iter().any(|e| e.etype == "rebellion"),
        "the poor rise after {day} days"
    );
    assert!(
        sim.organisms[0].belongings.wealth() < 40,
        "the richest person lost some wealth"
    );
    let poor_total: u32 = sim.organisms[1..].iter().map(|o| o.belongings.wealth()).sum();
    assert!(poor_total > 0, "the poor received a share");
    assert!(day >= 5, "unrest builds over days, not at once");
}

#[test]
fn equal_rights_slow_the_rise_of_unrest() {
    use crate::sim::tribes::government::{GovernmentKind, Law};
    let days_to_rise = |equal: bool| {
        let mut sim = Simulation::new(4);
        sim.organisms.clear();
        sim.events.clear();
        sim.organisms.push(person("rich", "stark", 40));
        for i in 0..9 {
            sim.organisms.push(person(&format!("poor{i}"), "stark", 0));
        }
        let mut government = Government::new("stark".into(), GovernmentKind::Democracy, 0);
        if equal {
            government.laws.push(Law {
                kind: LawKind::EqualRights,
                enacted_tick: 0,
            });
        }
        sim.tribes.governments.insert("stark".into(), government);
        (1..50u64)
            .find(|day| {
                tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
                sim.events.iter().any(|e| e.etype == "rebellion")
            })
            .expect("a stark tribe rises in the end")
    };
    assert_eq!((days_to_rise(false), days_to_rise(true)), (5, 8));
}

#[test]
fn an_even_tribe_never_rises() {
    let mut sim = Simulation::new(4);
    sim.organisms.clear();
    sim.events.clear();
    for i in 0..9 {
        sim.organisms.push(person(&format!("p{i}"), "even", 3));
    }
    for day in 1..=60u64 {
        tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
    }
    assert!(!sim.events.iter().any(|e| e.etype == "rebellion"));
    assert!(sim.tribes.lineage_unrest.is_empty());
}

#[test]
fn a_ban_on_slavery_slows_unrest() {
    use crate::sim::tribes::government::{GovernmentKind, Law};
    let mut sim = Simulation::new(4);
    let before = daily_unrest(&sim, "free");
    let mut government = Government::new("free".into(), GovernmentKind::Democracy, 0);
    government.laws.push(Law {
        kind: LawKind::NoSlavery,
        enacted_tick: 0,
    });
    sim.tribes.governments.insert("free".into(), government);
    assert!(daily_unrest(&sim, "free") < before);
}
