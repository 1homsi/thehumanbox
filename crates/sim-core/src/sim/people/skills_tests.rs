use super::*;
use crate::sim::simulation::Simulation;

fn village() -> Simulation {
    let mut sim = Simulation::new(5);
    let lineage = sim.organisms[0].lineage_id;
    for (i, o) in sim.organisms.iter_mut().enumerate().take(4) {
        o.alive = true;
        o.x = 50.0 + i as f32;
        o.y = 50.0;
        o.age = o.max_age / 3;
        o.lineage_id = lineage;
        o.skills = Default::default();
    }
    sim
}

#[test]
fn working_makes_the_worker_better() {
    let mut sim = village();
    for _ in 0..200 {
        sim.practise_skill(0, Skill::Fishing, true, &[]);
    }
    let level = sim.organisms[0].skills.level(Skill::Fishing);
    assert!(level > skills::SKILLED, "{level}");
    assert!(
        sim.organisms[0]
            .life_log
            .iter()
            .any(|e| e.text == "became a skilled fisher"),
        "the milestone was not remembered"
    );
}

#[test]
fn kin_who_watch_learn_and_strangers_far_away_do_not() {
    let mut sim = village();
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    sim.organisms[3].x = 80.0;
    for _ in 0..20 {
        sim.practise_skill(0, Skill::Fishing, true, &[1, 2, 3]);
    }
    assert!(sim.organisms[1].skills.level(Skill::Fishing) > 0.05);
    assert_eq!(
        sim.organisms[3].skills.level(Skill::Fishing),
        0.0,
        "learned from afar"
    );
    let first = sim.organisms[1].life_log.iter().find(|e| e.category == "learned");
    assert!(first.is_some_and(|e| e.related_id.as_deref() == Some(sim.organisms[0].id.as_str())));
}

#[test]
fn a_child_born_into_another_line_still_learns_from_their_father() {
    let mut sim = village();
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    let father = sim.organisms[0].id;
    for i in [1, 2] {
        sim.organisms[i].lineage_id = "mothers_line".into();
        sim.organisms[i].friends.clear();
    }
    sim.organisms[1].father_id = Some(father.to_string());
    for _ in 0..20 {
        sim.practise_skill(0, Skill::Fishing, true, &[1, 2]);
    }
    assert!(sim.organisms[1].skills.level(Skill::Fishing) > 0.05);
    assert_eq!(
        sim.organisms[2].skills.level(Skill::Fishing),
        0.0,
        "a stranger learned"
    );
}

#[test]
fn a_failure_teaches_the_worker_but_shows_nobody_anything() {
    let mut sim = village();
    sim.organisms[0].skills.set(Skill::Hunting, 0.8);
    assert_eq!(sim.practise_skill(0, Skill::Hunting, false, &[1]), 0);
    assert_eq!(sim.organisms[1].skills.level(Skill::Hunting), 0.0);
    assert!(sim.organisms[0].skills.level(Skill::Hunting) > 0.8);
}

#[test]
fn masters_are_named_and_announced() {
    let mut sim = village();
    sim.organisms[0].skills.set(Skill::Building, 0.899);
    for _ in 0..50 {
        sim.practise_skill(0, Skill::Building, true, &[]);
    }
    assert!(sim.organisms[0].attributes.contains("master builder"));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("became a master builder")));
}
