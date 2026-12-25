use crate::sim::simulation::Simulation;

use super::*;

/// Four people each of the river and the hill, with no word in common.
fn strangers() -> Simulation {
    let mut sim = Simulation::new(94);
    sim.organisms.truncate(8);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
        o.heritage.languages().clear();
        for slot in 0..EVERYDAY.len() {
            let word = if i < 4 { "bababa" } else { "zuzuzu" };
            o.heritage.speech().take_up(slot, word, 1);
        }
    }
    sim
}

#[test]
fn peoples_with_the_same_words_understand_each_other_and_strangers_do_not() {
    let mut sim = strangers();
    assert_eq!(understanding(&sim, "river", "hill"), 0.0);
    assert_eq!(understanding(&sim, "river", "river"), 1.0);
    for slot in 0..EVERYDAY.len() {
        sim.take_up_word("hill", slot, "bababa");
    }
    assert_eq!(understanding(&sim, "river", "hill"), 1.0);
}

#[test]
fn a_new_world_has_one_language_a_tribe_and_a_daughter_tribe_keeps_it() {
    let mut sim = Simulation::new(94);
    let tribe = sim.organisms[0].lineage_id;
    let stranger = sim.organisms.iter().find(|o| o.lineage_id != tribe).unwrap();
    let stranger = stranger.lineage_id;
    let words = sim.organisms[0].heritage.vocabulary().words();
    for o in sim.organisms.iter().filter(|o| o.lineage_id == tribe) {
        assert_eq!(o.heritage.vocabulary().words(), words);
    }
    assert!(understanding(&sim, &tribe, &stranger) < 0.2);
    crate::sim::people::spawn::fork_new_tribe(&mut sim, 0, 200, 150);
    let daughter = sim.organisms[0].lineage_id;
    assert_ne!(daughter, tribe);
    assert_eq!(understanding(&sim, &tribe, &daughter), 1.0);
}

#[test]
fn an_interpreter_closes_part_of_the_gap() {
    let mut sim = strangers();
    practise(&mut sim.organisms[0], "hill".into(), 1.0);
    let helped = understanding(&sim, "river", "hill");
    assert!(helped > 0.2 && helped < INTERPRETED, "{helped}");
    assert_eq!(helped, understanding(&sim, "hill", "river"));
    practise(&mut sim.organisms[1], "hill".into(), 1.0);
    let more = understanding(&sim, "river", "hill");
    assert!(more > helped && more < INTERPRETED, "{more}");
}

#[test]
fn one_interpreter_does_less_for_a_large_tribe() {
    let helped = |hill: usize| {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(4 + hill);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
        }
        speak_apart(&mut sim);
        practise(&mut sim.organisms[0], "hill".into(), 1.0);
        understanding(&sim, "river", "hill")
    };
    assert!(helped(4) > 0.2);
    assert!(helped(44) < helped(4) / 2.0);
}

#[test]
fn a_couple_of_two_peoples_learn_each_others_language_over_time() {
    let mut sim = strangers();
    let (a, b) = (sim.organisms[0].id, sim.organisms[4].id);
    sim.organisms[0].partner_id = Some(b.to_string());
    sim.organisms[4].partner_id = Some(a.to_string());
    let fluency = |sim: &Simulation| {
        sim.organisms[0]
            .heritage
            .tongues()
            .get("hill")
            .copied()
            .unwrap_or(0.0)
    };
    sim.tick_tongues();
    assert!(fluency(&sim) < 0.05);
    for _ in 0..40 {
        sim.tick_tongues();
    }
    assert_eq!(fluency(&sim), 1.0);
    assert!(sim.organisms[1].heritage.tongues().is_empty());
}

#[test]
fn loaned_words_bring_two_languages_together() {
    let mut sim = strangers();
    for _ in 0..12 {
        assert!(sim.loan_word("river", "hill"));
    }
    assert_eq!(understanding(&sim, "river", "hill"), 0.5);
    for _ in 0..12 {
        sim.loan_word("river", "hill");
    }
    assert!(!sim.loan_word("river", "hill"), "nothing left to lend");
}

#[test]
fn tribes_left_to_themselves_drift_apart() {
    let mut sim = strangers();
    for slot in 0..EVERYDAY.len() {
        sim.take_up_word("hill", slot, "bababa");
    }
    for _ in 0..200 {
        sim.tick_tongues();
    }
    assert!(understanding(&sim, "river", "hill") < 0.8);
}

#[test]
fn a_newcomer_learns_the_language_over_time_and_interprets_once_they_know_both() {
    let mut sim = strangers();
    join_people(&mut sim.organisms[0], "hill".into());
    assert_eq!(understanding(&sim, "river", "hill"), 0.0, "no interpreter yet");
    assert_eq!(between(&sim.organisms[0], &sim.organisms[4]), 0.0);
    assert_eq!(between(&sim.organisms[0], &sim.organisms[1]), 1.0);
    for _ in 0..10 {
        sim.settle_newcomers();
    }
    let halfway = understanding(&sim, "river", "hill");
    assert!(halfway > 0.0);
    assert!((between(&sim.organisms[0], &sim.organisms[4]) - 0.3).abs() < 0.01);
    for _ in 0..30 {
        sim.settle_newcomers();
    }
    let o = &sim.organisms[0];
    assert!(settled(o));
    assert_eq!(o.heritage.vocabulary().everyday_word(0), Some("zuzuzu"));
    assert_eq!(
        o.heritage.tongues().get("river"),
        Some(&1.0),
        "and still speak their own"
    );
    assert_eq!(between(o, &sim.organisms[4]), 1.0);
    assert!(understanding(&sim, "river", "hill") > halfway);
}

#[test]
fn learning_other_languages_never_crowds_out_the_one_being_learned() {
    let mut sim = strangers();
    join_people(&mut sim.organisms[0], "hill".into());
    for people in ["a", "b", "c", "d"] {
        practise(&mut sim.organisms[0], people.into(), 0.1);
    }
    let o = &sim.organisms[0];
    assert!(!settled(o));
    assert_eq!(o.heritage.tongues().len(), MOST_TONGUES + 1);
    assert!(o.heritage.tongues().contains_key("river"));
}

#[test]
fn moving_on_before_learning_a_language_does_not_teach_it() {
    let mut sim = strangers();
    let o = &mut sim.organisms[0];
    join_people(o, "hill".into());
    join_people(o, "lake".into());
    assert_eq!(
        (speaks(o, "hill"), speaks(o, "lake"), speaks(o, "river")),
        (0.0, 0.0, 1.0)
    );
    join_people(o, "river".into());
    sim.settle_newcomers();
    assert!(settled(&sim.organisms[0]), "home again");
}

#[test]
fn newcomers_do_not_change_how_a_tribe_speaks() {
    let mut sim = strangers();
    for i in 0..3 {
        join_people(&mut sim.organisms[i], "hill".into());
    }
    sim.organisms[4].alive = false;
    sim.organisms[5].alive = false;
    assert_eq!(voice(&sim.organisms, "hill").unwrap()[0], Some("zuzuzu"));
}

#[test]
fn a_tribe_whose_last_speakers_are_gone_speaks_as_its_people_do() {
    let mut sim = strangers();
    for i in 0..3 {
        join_people(&mut sim.organisms[i], "hill".into());
    }
    for i in 4..8 {
        sim.organisms[i].alive = false;
    }
    sim.settle_newcomers();
    assert!((0..3).all(|i| settled(&sim.organisms[i])));
    assert_eq!(understanding(&sim, "river", "hill"), 1.0);
}

#[test]
fn founders_take_what_they_know_of_the_language_along() {
    let mut sim = strangers();
    let o = &mut sim.organisms[0];
    join_people(o, "hill".into());
    practise(o, "hill".into(), 0.4);
    found_people(o, "ridge".into());
    assert_eq!(
        (speaks(o, "ridge"), speaks(o, "hill"), speaks(o, "river")),
        (0.4, 0.0, 1.0)
    );
    found_people(&mut sim.organisms[4], "ridge".into());
    assert!(settled(&sim.organisms[4]));
}

#[test]
fn a_child_of_a_newcomer_grows_up_with_the_tribes_language_and_learns_their_mothers() {
    let mut sim = strangers();
    join_people(&mut sim.organisms[0], "hill".into());
    let mut child = sim.organisms.pop().unwrap();
    child
        .heritage
        .adopt_words(sim.organisms[0].heritage.vocabulary().clone());
    child.parent_id = sim.organisms[0].id.to_string();
    child.age = 0;
    raise_among(&mut child, &sim.organisms[0], &sim.organisms, 1);
    assert!(settled(&child));
    assert_eq!(child.heritage.vocabulary().everyday_word(0), Some("zuzuzu"));
    sim.organisms.push(child);
    sim.learn_at_home();
    assert_eq!(
        sim.organisms[7].heritage.tongues().get("river"),
        Some(&HOME_LESSON)
    );
}

#[test]
fn people_of_an_older_save_speak_their_own_tribes_language() {
    let mut sim = strangers();
    join_people(&mut sim.organisms[0], "hill".into());
    let mut old = serde_json::to_value(sim.to_save_state()).unwrap();
    let learning = Simulation::from_save(94, serde_json::from_value(old.clone()).unwrap());
    assert!(
        !settled(&learning.organisms[0]),
        "a newcomer goes on learning after a reload"
    );
    for o in old["organisms"].as_array_mut().unwrap() {
        o.as_object_mut().unwrap().remove("tongues");
    }
    let loaded = Simulation::from_save(94, serde_json::from_value(old).unwrap());
    for o in loaded.organisms.iter().filter(|o| o.alive) {
        assert_eq!(speaks(o, &o.lineage_id), 1.0);
    }
}
