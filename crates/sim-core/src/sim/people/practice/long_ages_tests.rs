use super::super::tests::factory_world;
use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::spatial::SpatialIndex;
use crate::sim::tribes::eras::Era;

#[test]
fn every_long_age_teaches_two_distinct_tasks_at_unlocked_sites() {
    use Era::*;
    let mut s = factory_world();
    let owner = s.organisms[0].lineage_id;
    let mut tasks = std::collections::HashSet::new();
    for base in [
        Universal,
        Multiverse,
        Transcendent,
        Eldritch,
        Voidborn,
        Chronal,
        Akashic,
        Entropic,
        Oneiric,
        Mythic,
        Demiurge,
        Pantheon,
        Omega,
        Rebirth,
        Bloom,
        Confluence,
    ] {
        s.tribes.enter_era(owner, base);
        let count = if base <= Eldritch { 7 } else { 6 };
        for index in 1..=count {
            let progress = s.tribes.seed_historical_eras().entry(owner).or_default();
            progress.index = index;
            let age = progress.current(base).unwrap();
            let l = lesson(age.name).expect(age.name);
            assert_ne!(l.specialist, l.local);
            assert!(l.opening(Kind::Hut, 0.).is_none());
            for (level, task) in [(0., l.beginner), (0.8, l.experienced)] {
                assert!(tasks.insert(task), "{task}");
                for site in [l.local, l.specialist] {
                    assert!(BuildingKind::from(site).era_unlock() <= base, "{}", age.name);
                    assert_eq!(l.opening(site, level), Some((l.skill, task)));
                }
                s.settlements.buildings_mut().clear();
                let mut b = Building::new(91, l.local.into(), 108, 100, Some(owner.to_string()), 0);
                b.condition = 1.;
                s.settlements.buildings_mut().push(b);
                s.tick_count = 120;
                s.organisms[0].skills.set(l.skill, level);
                s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
                let intent = s.organisms[0].intent.expect(age.name);
                assert_eq!(intent.thought, task);
                s.organisms[0].x = intent.target.0 as f32;
                s.organisms[0].y = intent.target.1 as f32;
                let local = SpatialIndex::build(&s.organisms, 10);
                s.practice_trade(0, &local);
                assert_eq!(s.organisms[0].skills.level(l.skill), level);
                s.tick_count += 10;
                s.practice_trade(0, &local);
                assert!(s.organisms[0].skills.level(l.skill) > level, "{task}");
            }
        }
    }
    assert_eq!(tasks.len(), 200);
}

#[test]
fn damaged_mill_interrupts_practice_without_credit() {
    let mut s = factory_world();
    let owner = s.organisms[0].lineage_id;
    s.tribes.enter_era(owner, Era::Universal);
    s.tribes.seed_historical_eras().entry(owner).or_default().index = 1;
    s.settlements.buildings_mut()[0].kind = BuildingKind::Workshop;
    s.tick_count = 120;
    let before = s.organisms[0].skills.level(Skill::Crafting);
    let wealth = s.organisms[0].belongings.wealth();
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    let goal = s.organisms[0].intent.unwrap().target;
    s.organisms[0].x = goal.0 as f32;
    s.organisms[0].y = goal.1 as f32;
    let local = SpatialIndex::build(&s.organisms, 10);
    s.practice_trade(0, &local);
    assert!(s.organisms[0].shift.unwrap().started.is_some());
    s.settlements.buildings_mut()[0].damage = 0.6;
    s.tick_count += 10;
    s.practice_trade(0, &local);
    assert!(s.organisms[0].shift.is_none());
    assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
    assert_eq!(s.organisms[0].belongings.wealth(), wealth);
}
