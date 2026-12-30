use super::*;
use crate::organism::organism::Organism;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::test_support;
use crate::sim::tribes::eras::Era;

fn person(id: &str, age: u32, x: f32, y: f32) -> Organism {
    let mut o = test_support::person(id, id, "lin", (x, y), 0, 9000);
    o.alive = true;
    o.max_age = 10_000;
    o.age = age;
    o
}

#[test]
fn older_encounters_shape_belief_once_when_coming_of_age() {
    for (kind, positive) in [("harm", false), ("answered", true)] {
        let mut sim = Simulation::new(8);
        sim.tick_count = 10;
        sim.adjust_faith("lin", 1, kind);
        let mut teen = person("teen", 3000, 10., 10.);
        teen.birth_tick = 100;
        teen.heritage.devotion(0.5);
        sim.organisms = vec![teen];
        sim.tick_count = 3100;
        tick_age_stages(&mut sim);
        let belief = sim.organisms[0].heritage.piety();
        assert_ne!(belief, 0.5);
        assert_eq!(belief > 0.5, positive);
        tick_age_stages(&mut sim);
        assert_eq!(sim.organisms[0].heritage.piety(), belief);
    }
}

#[test]
fn a_practised_neighbor_changes_careers_then_qualifies() {
    use crate::organism::skills::{Skill, HANDY, SKILLED};
    let mut sim = Simulation::new(3);
    sim.settlements.buildings_mut().clear();
    sim.tribes.enter_era("lin".into(), Era::Stone);
    let mut worker = person("neighbor", 6000, 10.0, 10.0);
    worker.belongings.set_specialty(Some("baker".into()));
    let mut patient = person("patient", 6000, 11.0, 10.0);
    patient.sickness.set_infection(0.45);
    patient.aspiration = "wanderer".into();
    sim.organisms = vec![worker, patient];
    staff_projects(&mut sim);
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("baker"));
    sim.organisms[0].skills.set(Skill::Healing, HANDY);
    staff_projects(&mut sim);
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("healer"));
    sim.tribes.enter_era("lin".into(), Era::Renaissance);
    staff_projects(&mut sim);
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("healer"));
    sim.organisms[0].skills.set(Skill::Healing, SKILLED);
    staff_projects(&mut sim);
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("doctor"));
}

#[test]
fn a_wanderer_can_stay_independent_even_when_the_clan_needs_staff() {
    let mut sim = Simulation::new(5);
    let mut free = person("free", 6000, 10.0, 10.0);
    free.aspiration = "wanderer".into();
    sim.organisms = vec![free];
    sim.tribes.enter_era("lin".into(), Era::Stone);
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::House,
        10,
        10,
        Some("lin".into()),
        0,
    ));
    for _ in 0..50 {
        tick_specialties(&mut sim);
    }
    assert!(sim.organisms[0].belongings.specialty().is_none());
}

#[test]
fn staff_only_missing_trades_and_leave_room_for_free_adults() {
    let mut sim = Simulation::new(3);
    sim.settlements.buildings_mut().clear();
    sim.organisms = (0..4)
        .map(|i| person(&format!("p{i}"), 6000, 10.0, 10.0))
        .collect();
    sim.tribes.enter_era("lin".into(), Era::Renaissance);
    sim.organisms[3].sickness.set_infection(0.4);
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::House,
        10,
        10,
        Some("lin".into()),
        0,
    ));
    staff_projects(&mut sim);
    staff_projects(&mut sim);
    assert_eq!(sim.organisms[0].belongings.specialty(), Some("doctor"));
    assert_eq!(sim.organisms[1].belongings.specialty(), Some("builder"));
    assert!(sim.organisms[2].belongings.specialty().is_none());
}

#[test]
fn a_teen_takes_up_the_trade_of_a_working_parent_nearby() {
    let mut sim = Simulation::new(8);
    sim.organisms.clear();
    let mut parent = person("parent", 6000, 10.0, 10.0);
    parent.belongings.set_specialty(Some("baker".into()));
    sim.organisms.push(parent);
    let mut teen = person("teen", 3000, 14.0, 10.0);
    teen.parent_id = "parent".into();
    sim.organisms.push(teen);
    for _ in 0..200 {
        tick_apprenticeships(&mut sim);
        sim.tick_count += 1;
        if sim.organisms[1].belongings.specialty().is_some() {
            break;
        }
    }
    assert_eq!(sim.organisms[1].belongings.specialty(), Some("baker"));
    assert!(sim.organisms[1]
        .life_log
        .iter()
        .any(|e| e.text.contains("apprenticed to parent")));
}

#[test]
fn an_elder_teaches_one_local_apprentice_and_defers_to_parents() {
    use crate::organism::skills::Skill;
    let mut sim = Simulation::new(8);
    let mut elder = person("elder", 8000, 10.0, 10.0);
    elder.belongings.set_specialty(Some("builder".into()));
    elder.skills.set(Skill::Building, 0.9);
    let mut parent = person("mum", 6000, 17.0, 10.0);
    parent.belongings.set_specialty(Some("baker".into()));
    let mut child = person("child", 3000, 10.0, 10.0);
    child.parent_id = "mum".into();
    sim.organisms = vec![
        elder,
        parent,
        child,
        person("a", 3000, 11.0, 10.0),
        person("b", 3000, 12.0, 10.0),
    ];
    tick_apprenticeships(&mut sim);
    assert_eq!(sim.organisms[2].belongings.specialty(), Some("baker"));
    assert_eq!(sim.organisms[3].belongings.specialty(), Some("builder"));
    assert!(sim.organisms[3].skills.level(Skill::Building) > 0.0);
    assert!(sim.organisms[4].belongings.specialty().is_none());
}

#[test]
fn introductions_leave_room_for_a_lesson_and_siblings_take_turns() {
    use crate::organism::skills::Skill;
    let mut sim = Simulation::new(8);
    let mut parent = person("mum", 6000, 10., 10.);
    parent.belongings.set_specialty(Some("farmer".into()));
    parent.skills.set(Skill::Farming, 0.9);
    let mut older = person("older", 3000, 11., 10.);
    older.parent_id = "mum".into();
    older.belongings.set_specialty(Some("farmer".into()));
    let mut younger = person("younger", 3000, 12., 10.);
    younger.parent_id = "mum".into();
    let mut distant = person("distant", 3000, 22., 10.);
    distant.parent_id = "mum".into();
    sim.organisms = vec![parent, older, distant, younger];
    sim.tick_count = 0;
    tick_apprenticeships(&mut sim);
    assert_eq!(sim.organisms[2].belongings.specialty(), Some("farmer"));
    assert_eq!(sim.organisms[2].skills.level(Skill::Farming), 0.);
    assert!(sim.organisms[3].skills.level(Skill::Farming) > 0.);
    assert_eq!(sim.organisms[1].skills.level(Skill::Farming), 0.);
    assert_eq!(sim.people.lessons_watched, 1);
    for tick in [120, 240, 360] {
        sim.tick_count = tick;
        tick_apprenticeships(&mut sim);
    }
    assert!(sim.organisms[1].skills.level(Skill::Farming) > 0.);
    assert_eq!(sim.people.lessons_watched, 4);
}

#[test]
fn practical_lessons_continue_without_repeating_the_life_event() {
    use crate::organism::skills::Skill;
    let mut sim = Simulation::new(8);
    let mut p = person("mum", 6000, 10., 10.);
    p.belongings.set_specialty(Some("farmer".into()));
    p.skills.set(Skill::Farming, 0.9);
    let mut t = person("teen", 3000, 19., 10.);
    t.parent_id = "mum".into();
    sim.organisms = vec![p, t];
    tick_apprenticeships(&mut sim);
    assert_eq!(sim.organisms[1].skills.level(Skill::Farming), 0.);
    sim.organisms[1].x = 11.;
    for tick in [120, 240] {
        sim.tick_count = tick;
        let before = sim.organisms[1].skills.level(Skill::Farming);
        tick_apprenticeships(&mut sim);
        assert!(sim.organisms[1].skills.level(Skill::Farming) > before);
    }
    assert_eq!(
        sim.organisms[1]
            .life_log
            .iter()
            .filter(|e| e.category == "apprenticeship")
            .count(),
        1
    );
    assert!(sim.organisms[1].org_trust["mum"] > 0.);
}

#[test]
fn a_teen_can_decline_a_family_trade_and_choose_a_trusted_neighbor() {
    use crate::organism::skills::Skill;
    let mut sim = Simulation::new(9);
    let mut p = person("mum", 6000, 10., 10.);
    p.belongings.set_specialty(Some("farmer".into()));
    let mut t = person("teen", 3000, 11., 10.);
    t.parent_id = "mum".into();
    t.skills.set_feeling(Skill::Farming, -1.);
    let mut n = person("neighbor", 6000, 12., 10.);
    n.belongings.set_specialty(Some("doctor".into()));
    n.skills.set(Skill::Healing, 0.9);
    sim.organisms = vec![p, t, n];
    tick_apprenticeships(&mut sim);
    assert!(sim.organisms[1].belongings.specialty().is_none());
    sim.organisms[1].org_trust.insert("neighbor".into(), 0.6);
    sim.organisms[2].sickness.set_infection(0.8);
    tick_apprenticeships(&mut sim);
    assert!(sim.organisms[1].belongings.specialty().is_none());
    sim.organisms[2].sickness.set_infection(0.);
    tick_apprenticeships(&mut sim);
    assert_eq!(sim.organisms[1].belongings.specialty(), Some("doctor"));
    assert!(sim.organisms[1].skills.level(Skill::Healing) > 0.);
}

#[test]
fn a_parent_out_of_reach_teaches_nobody() {
    let mut sim = Simulation::new(8);
    sim.organisms.clear();
    let mut parent = person("parent", 6000, 10.0, 10.0);
    parent.belongings.set_specialty(Some("baker".into()));
    sim.organisms.push(parent);
    let mut teen = person("teen", 3000, 90.0, 90.0);
    teen.parent_id = "parent".into();
    sim.organisms.push(teen);
    for _ in 0..200 {
        tick_apprenticeships(&mut sim);
        sim.tick_count += 1;
    }
    assert!(sim.organisms[1].belongings.specialty().is_none());
}

#[test]
fn leaving_home_never_claims_ground_out_at_sea() {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(8);
    // An island from 100 to 110, with a stream through it and open sea around.
    for x in 20..=190 {
        for y in 20..=190 {
            let land = (100..=110).contains(&x) && (100..=110).contains(&y) && x != 105;
            sim.grid.set(x, y, if land { Tile::Grass } else { Tile::Water });
        }
    }
    sim.organisms = (0..60)
        .map(|i| {
            let mut teen = person(&format!("teen{i}"), 3000, 102., 102.);
            (teen.home_x, teen.home_y) = (102., 102.);
            teen
        })
        .collect();
    tick_age_stages(&mut sim);
    let homes: Vec<_> = sim
        .organisms
        .iter()
        .map(|o| (o.home_x as i32, o.home_y as i32))
        .collect();
    assert!(
        homes.iter().all(|&(x, y)| sim.grid.get(x, y) == Tile::Grass),
        "{homes:?}"
    );
    assert!(homes.iter().any(|&(x, _)| x > 105), "a stream stops nobody");
    assert!(homes.iter().any(|&h| h != (102, 102)), "they still leave home");
}

#[test]
fn a_stream_three_tiles_wide_is_crossed_from_anywhere_on_the_bank() {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(8);
    for x in 95..=115 {
        let stream = (101..=103).contains(&x);
        sim.grid
            .set(x, 100, if stream { Tile::Water } else { Tile::Grass });
    }
    for from in [100.0, 100.5, 100.9] {
        let to = (104.6, 100.0);
        assert_eq!(ground_of_my_own(&sim, (from, 100.0), to), Some(to), "from {from}");
    }
    sim.grid.set(104, 100, Tile::Water);
    let stopped = ground_of_my_own(&sim, (100.5, 100.0), (110.0, 100.0));
    assert_eq!(stopped.map(|h| h.0 as i32), Some(100), "four tiles are too wide");
}
