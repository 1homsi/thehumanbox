use crate::sim::{adapters::knowledge::tick_forgetting, simulation::Simulation};

use super::*;
use crate::sim::simulation::civ_tick::tick_civ;

fn scholar_of_many_things() -> Simulation {
    let mut sim = Simulation::new(94);
    sim.organisms.truncate(1);
    let o = &mut sim.organisms[0];
    o.alive = true;
    o.belongings.set_specialty(None);
    o.skills = Default::default();
    o.knowledge.discoveries_mut().clear();
    o.discover("agriculture");
    o.discover("philosophy");
    for i in 0..64 {
        o.discover(&format!("test_lore_{i}"));
    }
    sim
}

#[test]
fn learning_one_more_thing_never_costs_a_farmer_farming() {
    let mut sim = scholar_of_many_things();
    let o = &mut sim.organisms[0];
    o.discover("zymurgy");
    assert!(o.knowledge.discoveries().contains("agriculture"));
    assert_eq!(o.knowledge.discoveries().len(), 67);
}

#[test]
fn unused_knowledge_fades_and_the_trade_stays() {
    let mut sim = scholar_of_many_things();
    sim.organisms[0].belongings.set_specialty(Some("farmer".into()));
    sim.organisms[0].discover("medicine");
    for _ in 0..FRESH_DAYS - 1 {
        tick_forgetting(&mut sim);
    }
    assert_eq!(
        sim.organisms[0].knowledge.discoveries().len(),
        67,
        "fresh for half a year"
    );
    for _ in 0..400 {
        sim.organisms[0].discover("test_lore_1");
        tick_forgetting(&mut sim);
    }
    let known = sim.organisms[0].knowledge.discoveries();
    assert!(known.contains("agriculture"), "a farmer's trade");
    assert!(known.contains("medicine"), "in daily use");
    assert!(known.contains("test_lore_1"), "used all along");
    assert!(!known.contains("philosophy"));
    assert_eq!(known.len(), 3);
    assert_eq!(sim.culture.forgotten(), 64);
}

#[test]
fn what_a_tribe_widely_knows_is_not_forgotten() {
    for (knowing, kept) in [(2, true), (1, false)] {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(9);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = "clan".into();
            o.belongings.set_specialty(None);
            o.skills = Default::default();
            o.knowledge.discoveries_mut().clear();
            if i <= knowing {
                o.discover("philosophy");
            }
        }
        for _ in 0..400 {
            tick_forgetting(&mut sim);
        }
        let left = sim
            .organisms
            .iter()
            .filter(|o| o.knowledge.discoveries().contains("philosophy"))
            .count();
        assert_eq!(left == knowing + 1, kept, "{left} of {} still know", knowing + 1);
    }
}

#[test]
fn a_long_stride_counts_every_day_it_covers() {
    use crate::sim::culture::tongues::{join_people, speak_apart};
    let mut sim = scholar_of_many_things();
    let mut native = Simulation::new(94).organisms.pop().unwrap();
    native.lineage_id = "hill".into();
    sim.organisms.push(native);
    sim.organisms[0].lineage_id = "river".into();
    speak_apart(&mut sim);
    join_people(&mut sim.organisms[0], "hill".into());
    let days = 5;
    sim.tick_count = days * crate::sim::cosmos::DAY_LENGTH;
    crate::sim::beat::set_span(sim.tick_count);
    tick_civ(&mut sim, None);
    crate::sim::beat::set_span(1);
    assert!(
        sim.organisms[0]
            .knowledge
            .discoveries()
            .unused_for(days as u8)
            .len()
            > 40
    );
    let fluency = sim.organisms[0].heritage.tongues()["hill"];
    assert!((fluency - 0.03 * days as f32).abs() < 0.001, "{fluency}");
}

#[test]
fn relearning_brings_no_second_joy() {
    let mut sim = scholar_of_many_things();
    let o = &mut sim.organisms[0];
    o.joy_ticks = 0;
    o.knowledge.discoveries_mut().forget("philosophy");
    assert!(o.discover("philosophy"));
    assert_eq!(o.joy_ticks, 0);
    o.discover("a_first");
    assert_eq!(o.joy_ticks, 220);
}

#[test]
fn days_unused_and_forgotten_things_survive_a_save() {
    let mut sim = scholar_of_many_things();
    let o = &mut sim.organisms[0];
    o.knowledge.discoveries_mut().pass_days(7);
    o.discover("agriculture");
    o.knowledge.discoveries_mut().forget("philosophy");
    o.heritage.learn_tongue("hill".into(), 0.5);
    let loaded = Simulation::from_save(94, sim.to_save_state());
    let (was, is) = (&sim.organisms[0], &loaded.organisms[0]);
    assert_eq!(
        is.knowledge.discoveries().days_unused(),
        was.knowledge.discoveries().days_unused()
    );
    assert_eq!(is.knowledge.discoveries().unused_for(7).len(), 64);
    assert!(is.knowledge.discoveries().once_knew("philosophy"));
    assert_eq!(is.heritage.tongues(), was.heritage.tongues());
}
