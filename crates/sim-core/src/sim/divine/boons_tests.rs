use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

fn tribe() -> (Simulation, crate::intern::Sym) {
    let mut sim = Simulation::new(66);
    let lineage = sim.organisms[0].lineage_id;
    sim.rebuild_lineage_aggregates();
    sim.tick_boons();
    (sim, lineage)
}

fn enters(sim: &mut Simulation, lineage: crate::intern::Sym, era: Era) {
    sim.tribes.enter_era(lineage, era);
    sim.tick_count += BOON_STEP;
    sim.tick_boons();
}

fn options(sim: &Simulation, lineage: &str) -> Vec<Boon> {
    let offers = &sim.divine.boons().offers;
    offers
        .iter()
        .find(|o| o.lineage == lineage)
        .map(|o| o.options.clone())
        .unwrap_or_default()
}

#[test]
fn a_new_age_brings_one_gift_of_each_group_and_only_one_can_be_given() {
    let (mut sim, lineage) = tribe();
    assert!(
        sim.divine.boons().offers.is_empty(),
        "the age a tribe starts in is no news"
    );
    enters(&mut sim, lineage, Era::Stone);
    let offered = options(&sim, &lineage);
    assert_eq!(offered.len(), 3);
    for (group, boon) in GROUPS.iter().zip(&offered) {
        assert!(group.contains(boon));
    }
    let not_offered = GROUPS[0].iter().find(|b| **b != offered[0]).unwrap();
    assert!(!sim.choose_boon(&lineage, not_offered.name()));
    let cmd = format!(
        r#"{{"cmd":"choose_gift","lineage":"{lineage}","gift":"{}"}}"#,
        offered[1].name()
    );
    assert!(sim.apply_command_json(&cmd));
    assert!(!sim.apply_command_json(&cmd), "the choice is made once");
    for o in sim.organisms.iter().filter(|o| o.alive) {
        assert_eq!(o.boons.has(offered[1]), o.lineage_id == lineage);
        assert!(!o.boons.has(offered[0]) && !o.boons.has(offered[2]));
    }
}

#[test]
fn what_was_refused_never_comes_back_and_the_fourth_choice_is_the_last() {
    let (mut sim, lineage) = tribe();
    let mut seen = std::collections::BTreeSet::new();
    for era in [Era::Stone, Era::Bronze, Era::Iron, Era::Classical] {
        enters(&mut sim, lineage, era);
        for boon in options(&sim, &lineage) {
            assert!(seen.insert(boon), "{boon:?} was offered twice");
        }
        let first = options(&sim, &lineage)[0];
        assert!(sim.choose_boon(&lineage, first.name()));
    }
    assert_eq!(seen.len(), 12);
    enters(&mut sim, lineage, Era::Medieval);
    assert!(options(&sim, &lineage).is_empty());
    assert_eq!(sim.divine.boons().held[lineage.as_str()].len(), CHOICES);
}

#[test]
fn a_tribe_that_falls_back_and_climbs_again_is_not_asked_twice() {
    let (mut sim, lineage) = tribe();
    enters(&mut sim, lineage, Era::Bronze);
    let first = options(&sim, &lineage)[0];
    sim.choose_boon(&lineage, first.name());
    enters(&mut sim, lineage, Era::Stone);
    enters(&mut sim, lineage, Era::Bronze);
    assert!(options(&sim, &lineage).is_empty());
}

#[test]
fn the_elders_choose_when_the_gods_do_not() {
    let (mut sim, lineage) = tribe();
    enters(&mut sim, lineage, Era::Stone);
    let offered = options(&sim, &lineage);
    sim.tick_count += OFFER_TICKS;
    sim.tick_boons();
    assert!(options(&sim, &lineage).is_empty());
    let held = &sim.divine.boons().held[lineage.as_str()];
    assert!(held.len() == 1 && offered.contains(&held[0]));
}

#[test]
fn gifts_and_offers_survive_a_save() {
    let (mut sim, lineage) = tribe();
    enters(&mut sim, lineage, Era::Stone);
    let first = options(&sim, &lineage)[0];
    sim.choose_boon(&lineage, first.name());
    enters(&mut sim, lineage, Era::Bronze);
    let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
    let loaded = Simulation::from_save(66, serde_json::from_str(&saved).unwrap());
    assert_eq!(loaded.divine.boons(), sim.divine.boons());
    let member = loaded.organisms.iter().find(|o| o.lineage_id == lineage).unwrap();
    assert!(
        member.boons.has(first),
        "people carry the gift from the first tick"
    );
}

#[test]
fn every_gift_gives_something_and_asks_for_something() {
    use crate::organism::skills::Skill;
    // Devout asks through prayers: one left unanswered costs them double.
    for boon in GROUPS.into_iter().flatten().filter(|&b| b != Boon::Devout) {
        let b = Boons::of(&[boon]);
        let mut gains = vec![
            1.0 / b.hunger(),
            1.0 / b.birth_wait(),
            2.0 - b.mending(),
            b.learning(),
            b.might(),
            1.0 + b.standing(),
            b.wares(),
        ];
        gains.extend(Skill::ALL.map(|s| b.work(s.name())));
        assert!(gains.iter().any(|&g| g > 1.0), "{boon:?} gives nothing");
        assert!(gains.iter().any(|&g| g < 1.0), "{boon:?} asks for nothing");
    }
    assert_eq!(Boons::of(&[Boon::Devout]).prayer_weight(), 2);
}
