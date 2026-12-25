use super::*;
use crate::sim::simulation::Simulation;

fn two_tribes() -> Simulation {
    let mut sim = Simulation::new(17);
    sim.organisms.truncate(6);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.age = o.max_age / 3;
        o.skills = Default::default();
        o.lineage_id = if i < 3 { "river".into() } else { "hill".into() };
        o.x = if i < 3 { 20.0 } else { 50.0 + i as f32 };
        o.y = 50.0;
    }
    sim.tribes.name_tribe("river".into(), "Ash".into());
    sim
}

#[test]
fn a_buyer_and_those_around_learn_the_traders_craft() {
    let mut sim = two_tribes();
    sim.people.lineage_crafts.insert("river".into(), Skill::Fishing);
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    sim.organisms[0].x = 52.;
    for _ in 0..30 {
        sim.share_craft_by_trade("river", 3, Some(0));
    }
    for i in 3..6 {
        let level = sim.organisms[i].skills.level(Skill::Fishing);
        assert!(level > 0.05 && level < 0.8, "person {i}: {level}");
    }
    assert!(sim.organisms[3]
        .life_log
        .iter()
        .any(|e| e.text == "learned the Ash way of fishing from a trader"));
    assert_eq!(
        sim.organisms[1].skills.level(Skill::Fishing),
        0.0,
        "the trader's own tribe at home learns nothing"
    );
}

#[test]
fn visiting_artisans_can_learn_in_return_but_absent_sellers_cannot() {
    let mut s = two_tribes();
    s.people.lineage_crafts.insert("river".into(), Skill::Fishing);
    s.people.lineage_crafts.insert("hill".into(), Skill::Building);
    s.organisms[3].skills.set(Skill::Building, 0.9);
    s.organisms[0].skills.set(Skill::Fishing, 0.9);
    s.share_craft_by_trade("river", 3, Some(0));
    let remote = s.organisms[3].skills.level(Skill::Fishing);
    assert_eq!(s.organisms[0].skills.level(Skill::Building), 0.);
    s.organisms[0].x = 52.;
    s.share_craft_by_trade("river", 3, Some(0));
    assert!(s.organisms[0].skills.level(Skill::Building) > 0.);
    assert!(s.organisms[3].skills.level(Skill::Fishing) > 2. * remote);
    assert!(s.organisms[3].org_trust[s.organisms[0].id.as_str()] > 0.);
}

#[test]
fn frightened_or_reluctant_onlookers_do_not_learn() {
    let mut s = two_tribes();
    s.people.lineage_crafts.insert("river".into(), Skill::Fishing);
    s.organisms[4].fear_level = 0.8;
    s.organisms[5].skills.set_feeling(Skill::Fishing, -1.);
    s.share_craft_by_trade("river", 3, None);
    assert!(s.organisms[3].skills.level(Skill::Fishing) > 0.);
    assert_eq!(s.organisms[4].skills.level(Skill::Fishing), 0.);
    assert_eq!(s.organisms[5].skills.level(Skill::Fishing), 0.);
}

#[test]
fn a_tribe_known_for_nothing_passes_nothing_on() {
    let mut sim = two_tribes();
    sim.organisms[0].skills.set(Skill::Fishing, 0.8);
    sim.share_craft_by_trade("river", 3, Some(0));
    assert_eq!(sim.organisms[3].skills.level(Skill::Fishing), 0.0);
}
