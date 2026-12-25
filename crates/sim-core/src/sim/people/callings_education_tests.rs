use super::*;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

fn campus(kind: BuildingKind) -> Simulation {
    let mut s = Simulation::new(91);
    s.organisms.truncate(2);
    s.settlements.buildings_mut().clear();
    for o in s.organisms.iter_mut() {
        o.lineage_id = "oak".into();
        o.x = 101.;
        o.y = 101.;
        o.home_x = 101.;
        o.home_y = 101.;
        o.age = 1800;
        o.max_age = 4000;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.knowledge.set_literacy(0.8);
        o.belongings.set_specialty(None);
    }
    s.organisms[1].belongings.set_specialty(Some("teacher".into()));
    let mut b = Building::new(810, kind, 100, 100, Some("oak".into()), 0);
    b.condition = 1.;
    s.settlements.buildings_mut().push(b);
    s.tribes.enter_era("oak".into(), Era::Modern);
    s.tick_count = DAY_LENGTH / 2;
    s
}

#[test]
fn neighborhood_reading_needs_a_local_reader_and_an_open_school() {
    let mut s = campus(BuildingKind::School);
    s.organisms[0].knowledge.set_literacy(0.1);
    s.organisms[0].x = 120.;
    s.organisms[1].x = 121.;
    tick_education(&mut s);
    assert_eq!(s.organisms[0].knowledge.literacy(), 0.135);
    assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 0);
    s.organisms[1].x = 130.;
    tick_education(&mut s);
    s.organisms[1].x = 121.;
    s.settlements.buildings_mut()[0].damage = 0.7;
    tick_education(&mut s);
    assert!(s.organisms[0].knowledge.literacy() < 0.15);
    s.settlements.buildings_mut()[0].damage = 0.;
    s.organisms[0].knowledge.set_literacy(0.34);
    s.organisms[1].knowledge.set_literacy(0.35);
    tick_education(&mut s);
    assert_eq!(s.organisms[0].knowledge.literacy(), 0.35);
    assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 0);
}

#[test]
fn pupils_get_the_same_tutor_as_when_every_reader_was_asked() {
    use rand::{RngExt, SeedableRng};
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(94);
    let lineages: [crate::intern::Sym; 2] = ["oak".into(), "elm".into()];
    let mut readers = NeighborhoodReaders::default();
    // The search as it was: every reader of the tribe in one list.
    let mut lists = [Vec::new(), Vec::new()];
    // Whole tiles in a crowd put many pupils exactly at the reach.
    for _ in 0..400 {
        let (x, y) = (rng.random_range(0..60) as f32, rng.random_range(0..40) as f32);
        let (tribe, literacy) = (rng.random_range(0..2usize), rng.random_range(0.35f32..0.6));
        readers.add(lineages[tribe], (x, y), literacy);
        lists[tribe].push((x, y, 4u8, literacy));
    }
    let (mut taught, mut turned_away) = (0, 0);
    for _ in 0..3000 {
        let (x, y) = (rng.random_range(0..60) as f32, rng.random_range(0..40) as f32);
        let (tribe, literacy) = (rng.random_range(0..2usize), rng.random_range(0.0f32..0.5));
        let listed = lists[tribe]
            .iter_mut()
            .find(|r| r.2 > 0 && r.3 > literacy && (r.0 - x).abs().max((r.1 - y).abs()) <= 4.)
            .map(|r| {
                r.2 -= 1;
                r.3
            });
        assert_eq!(readers.take_lesson(lineages[tribe], (x, y), literacy), listed);
        match listed {
            Some(_) => taught += 1,
            None => turned_away += 1,
        }
    }
    assert!(
        taught > 500 && turned_away > 500,
        "{taught} taught, {turned_away} turned away"
    );
}

#[test]
fn no_credit_at_midnight_during_closure_or_in_a_foreign_school() {
    let mut s = campus(BuildingKind::School);
    s.tick_count = DAY_LENGTH;
    tick_education(&mut s);
    s.tick_count += DAY_LENGTH / 2;
    s.settlements.buildings_mut()[0].damage = 0.6;
    tick_education(&mut s);
    s.settlements.buildings_mut()[0].damage = 0.;
    s.organisms[0].lineage_id = "pine".into();
    tick_education(&mut s);
    assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 0);
    s.organisms[0].lineage_id = "oak".into();
    s.organisms[0].age = 650;
    tick_education(&mut s);
    assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 300);
    assert!(s.organisms[0].knowledge.literacy() > 0.88);
}

#[test]
fn repeated_terms_follow_ambition_then_branch_into_distinct_fields() {
    use crate::organism::skills::Skill;
    let mut s = campus(BuildingKind::University);
    s.organisms[0].aspiration = "healer".into();
    for day in 0..18 {
        s.tick_count = DAY_LENGTH * day + DAY_LENGTH / 2;
        tick_education(&mut s);
        assert_eq!(s.organisms[0].knowledge.degrees().len(), ((day + 1) / 6) as usize);
    }
    let graduate = &s.organisms[0];
    assert_eq!(graduate.knowledge.degrees()[0], "medicine");
    assert!(graduate.skills.level(Skill::Healing) > 0.);
    assert_eq!(
        graduate
            .life_log
            .iter()
            .filter(|e| e.category == "graduated")
            .count(),
        3
    );
}
