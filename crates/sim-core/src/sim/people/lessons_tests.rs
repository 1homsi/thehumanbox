use super::*;
use crate::sim::simulation::Simulation;

fn tribe() -> Simulation {
    let mut sim = Simulation::new(7);
    let lineage = sim.organisms[0].lineage_id;
    for (i, o) in sim.organisms.iter_mut().enumerate().take(4) {
        o.alive = true;
        o.x = 50.0 + i as f32;
        o.y = 50.0;
        o.age = o.max_age / 3;
        o.lineage_id = lineage;
        *o.knowledge.lessons_mut() = Default::default();
    }
    sim
}

#[test]
fn a_child_who_saw_their_mother_drown_heeds_it_more_than_a_neighbour() {
    let mut sim = tribe();
    let mother = sim.organisms[0].id;
    sim.organisms[1].parent_id = mother.to_string();
    sim.take_lesson(1, 0, Lesson::Water, (50, 50));
    sim.take_lesson(2, 0, Lesson::Water, (50, 50));
    let child = sim.organisms[1].knowledge.lessons().heeds(Lesson::Water);
    let neighbour = sim.organisms[2].knowledge.lessons().heeds(Lesson::Water);
    assert!(child > neighbour && neighbour > 0.0, "{child} vs {neighbour}");
    assert!(sim.organisms[1]
        .life_log
        .iter()
        .any(|e| e.category == "lesson" && e.text.starts_with("learned to fear deep water after")));
}

#[test]
fn a_death_by_hunger_in_the_village_teaches_those_who_saw_it() {
    let mut sim = tribe();
    sim.organisms[0].energy = 0.0;
    sim.organisms[0].hydration = 0.9;
    sim.tick();
    assert!(!sim.organisms[0].alive);
    assert_eq!(sim.organisms[0].death_cause, "starvation");
    assert!(sim.organisms[1].knowledge.lessons().heeds(Lesson::Hunger) > 0.0);
}

#[test]
fn a_sibling_who_saw_it_takes_it_as_kin() {
    let mut sim = tribe();
    sim.organisms[0].parent_id = "mother".into();
    sim.organisms[1].parent_id = "mother".into();
    sim.organisms[2].parent_id = "genesis".into();
    sim.organisms[0].parent_id = "genesis".into();
    sim.take_lesson(2, 0, Lesson::Water, (50, 50));
    sim.organisms[0].parent_id = "mother".into();
    sim.take_lesson(1, 0, Lesson::Water, (50, 50));
    assert_eq!(
        sim.organisms[1].knowledge.lessons().strength(Lesson::Water),
        FROM_KIN
    );
    assert_eq!(
        sim.organisms[2].knowledge.lessons().strength(Lesson::Water),
        FROM_NEIGHBOUR,
        "the founders' shared marker is no family tie"
    );
}

#[test]
fn a_stranger_from_another_tribe_who_saw_it_learns_too() {
    let mut sim = tribe();
    sim.organisms[2].lineage_id = "other".into();
    sim.organisms[2].friends.clear();
    sim.organisms[0].energy = 0.0;
    sim.organisms[0].hydration = 0.9;
    sim.tick();
    assert_eq!(sim.organisms[0].death_cause, "starvation");
    assert!(sim.organisms[2].knowledge.lessons().heeds(Lesson::Hunger) > 0.0);
}

#[test]
fn a_parent_far_away_hears_of_it() {
    let mut sim = tribe();
    let parent = sim.organisms[3].id;
    sim.organisms[0].parent_id = parent.to_string();
    sim.organisms[3].x = 95.0;
    sim.organisms[0].energy = 0.0;
    sim.organisms[0].hydration = 0.9;
    sim.tick();
    assert_eq!(sim.organisms[0].death_cause, "starvation");
    assert!(sim.organisms[3].knowledge.lessons().heeds(Lesson::Hunger) > 0.0);
}

#[test]
fn a_stranger_far_away_learns_nothing() {
    let mut sim = tribe();
    sim.organisms[3].x = 90.0;
    sim.take_lesson(3, 0, Lesson::Hunger, (50, 50));
    assert_eq!(sim.organisms[3].knowledge.lessons().strength(Lesson::Hunger), 0.0);
}
