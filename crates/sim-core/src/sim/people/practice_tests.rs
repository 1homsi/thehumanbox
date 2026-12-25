use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::test_support::grass_patch;
use crate::sim::tribes::eras::Era;
pub(crate) fn factory_world() -> Simulation {
    let mut s = Simulation::new(71);
    grass_patch(&mut s.grid, 95..120, 95..120);
    s.settlements.buildings_mut().clear();
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.energy = 0.9;
    o.hydration = 0.9;
    o.health = 1.;
    o.age = 1800;
    o.max_age = 4000;
    o.wander_target = None;
    o.intent = None;
    o.work = None;
    o.fear_level = 0.;
    o.sleep_debt = 0.;
    let owner = o.lineage_id;
    o.home_x = 100.;
    o.home_y = 100.;
    o.belongings.set_specialty(None);
    s.nature.weather_mut().kind = 0;
    s.tribes.enter_era(owner, Era::Industrial);
    let mut b = Building::new(91, BuildingKind::Factory, 108, 100, Some(owner.to_string()), 0);
    b.condition = 1.;
    s.settlements.buildings_mut().push(b);
    s
}
#[test]
fn each_space_age_has_distinct_work_at_an_unlocked_site() {
    use Kind::*;
    let mut s = factory_world();
    let owner = s.organisms[0].lineage_id;
    let progress = s.tribes.seed_historical_eras().entry(owner).or_default();
    let mut tasks = std::collections::HashSet::new();
    for (base, first, second) in [
        (Era::Space, Workshop, Spaceport),
        (Era::Digital, Datacenter, AiCore),
        (Era::Quantum, ResearchLab, Datacenter),
        (Era::Solar, SolarArray, Factory),
        (Era::Fusion, FusionPlant, Maglev),
        (Era::Genetic, Clinic, Biodome),
        (Era::Orbital, OrbitalLift, Workshop),
        (Era::Lunar, Mine, Greenhouse),
        (Era::Martian, Factory, Biodome),
        (Era::Cyber, Hospital, Workshop),
        (Era::Neural, NeuralHub, Datacenter),
        (Era::Posthuman, NanoFab, Cryolab),
        (Era::Interstellar, Granary, Spaceport),
        (Era::Singularity, ResearchLab, NeuralHub),
        (Era::Galactic, Observatory, CityHall),
        (Era::Dyson, SolarArray, Biodome),
        (Era::Kardashev2, Megastructure, FusionPlant),
        (Era::Kardashev3, Substation, University),
        (Era::Stellar, Observatory, Forge),
        (Era::Nebular, Refinery, Megastructure),
    ] {
        for (index, site) in [(1, first), (2, second)] {
            progress.index = index;
            let age = progress.current(base).unwrap();
            assert!(BuildingKind::from(site).era_unlock() <= base);
            let (_, task) = future_opening(age.name, site).expect(age.name);
            assert!(tasks.insert(task), "duplicate activity for {}", age.name);
            assert!(future_opening(age.name, Hut).is_none());
        }
    }
    assert_eq!(tasks.len(), 40);
}

#[test]
fn dust_harvesters_practise_quarrying_only_after_a_full_factory_shift() {
    let mut s = factory_world();
    let owner = s.organisms[0].lineage_id;
    s.tribes.enter_era(owner, Era::Nebular);
    s.tribes.seed_historical_eras().entry(owner).or_default().index = 1;
    s.tick_count = 120;
    let before = s.organisms[0].skills.level(Skill::Quarrying);
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    let goal = s.organisms[0].intent.unwrap().target;
    s.organisms[0].x = goal.0 as f32;
    s.organisms[0].y = goal.1 as f32;
    let local = SpatialIndex::build(&s.organisms, 10);
    s.practice_trade(0, &local);
    assert_eq!(s.organisms[0].thought, "grading mineral grains from nebular dust");
    assert_eq!(s.organisms[0].skills.level(Skill::Quarrying), before);
    s.tick_count += 10;
    s.practice_trade(0, &local);
    assert!(s.organisms[0].skills.level(Skill::Quarrying) > before);
    assert_eq!(s.organisms[0].skills.good_spot(Skill::Quarrying).unwrap().0, goal);
}

#[test]
fn a_worker_reaches_a_real_shift_during_regular_ticks() {
    let mut s = factory_world();
    s.tick_count = 119;
    let before = s.organisms[0].skills.level(Skill::Crafting);
    let mut arrived = false;
    for _ in 0..44 {
        s.tick();
        let o = &s.organisms[0];
        if o.shift.is_some_and(|shift| shift.started.is_some()) {
            arrived = true;
        }
        if o.skills.level(Skill::Crafting) > before && arrived {
            break;
        }
    }
    let o = &s.organisms[0];
    eprintln!(
        "tick {} at ({},{}) thought {} skill {}->{} arrived {}",
        s.tick_count,
        o.x,
        o.y,
        o.thought,
        before,
        o.skills.level(Skill::Crafting),
        arrived
    );
    assert!(arrived && o.skills.level(Skill::Crafting) > before);
}
#[test]
fn recession_training_pays_only_after_work() {
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
    let mut s = factory_world();
    s.tick_count = 120;
    let id = s.organisms[0].lineage_id.to_string();
    s.organisms[0].belongings.set_wealth(0);
    s.organisms[0].aspiration.clear();
    s.organisms[0].sickness.set_infection(0.);
    let mut g = Government::new(id.clone(), GovernmentKind::Republic, 1);
    g.laws.push(Law {
        kind: LawKind::Education,
        enacted_tick: 1,
    });
    g.treasury = 6;
    s.tribes.establish(id.clone(), g);
    s.economy.market_mut(&id).recession = true;
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    let goal = s.organisms[0].intent.unwrap().target;
    s.organisms[0].x = goal.0 as f32;
    s.organisms[0].y = goal.1 as f32;
    let near = SpatialIndex::build(&s.organisms, 10);
    s.practice_trade(0, &near);
    assert_eq!(s.organisms[0].belongings.wealth(), 0);
    s.tick_count += 10;
    s.practice_trade(0, &near);
    assert_eq!(s.organisms[0].belongings.wealth(), 1);
    assert_eq!(s.tribes.governments()[&id].treasury, 5);
}
#[test]
fn workers_remember_a_shop_and_teach_nearby_apprentices() {
    let mut s = factory_world();
    s.tick_count = 120;
    let owner = s.organisms[0].lineage_id;
    s.organisms[0].skills.set(Skill::Crafting, 0.8);
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    let goal = s.organisms[0].intent.unwrap().target;
    for (i, o) in s.organisms.iter_mut().take(3).enumerate() {
        o.lineage_id = owner;
        o.x = goal.0 as f32 + if i == 2 { 12. } else { i as f32 };
        o.y = goal.1 as f32;
        if i > 0 {
            o.age = 1800;
            o.max_age = 4000;
            o.skills.set(Skill::Crafting, 0.);
        }
    }
    let local = SpatialIndex::build(&s.organisms, 10);
    s.practice_trade(0, &local);
    assert_eq!(s.organisms[1].skills.level(Skill::Crafting), 0.);
    s.tick_count += 10;
    s.practice_trade(0, &local);
    assert!(s.organisms[0].skills.level(Skill::Crafting) > 0.8);
    assert!(s.organisms[0].skills.feeling(Skill::Crafting) > 0.);
    let learned = s.organisms[1].skills.level(Skill::Crafting);
    assert!(learned > 0.);
    assert_eq!(s.organisms[2].skills.level(Skill::Crafting), 0.);
    let mut s = Simulation::from_save(71, s.to_save_state());
    assert_eq!(s.organisms[1].skills.level(Skill::Crafting), learned);
    assert_eq!(s.organisms[0].skills.good_spot(Skill::Crafting).unwrap().0, goal);
    // The alternative is one tile closer, so only the saved experience
    // makes the old shop win. Damage must override that preference.
    let mut other = Building::new(90, BuildingKind::Factory, 99, 100, Some(owner.to_string()), 0);
    other.condition = 1.;
    s.settlements.buildings_mut().push(other);
    s.tick_count = 720;
    s.organisms[0].x = 103.;
    s.organisms[0].y = 104.;
    let local = SpatialIndex::build(&s.organisms, 10);
    s.practice_trade(0, &local);
    assert_eq!(s.organisms[0].shift.unwrap().site, 91);
    s.organisms[0].shift = None;
    s.organisms[0].intent = None;
    s.settlements.buildings_mut()[0].damage = 1.;
    s.practice_trade(0, &local);
    assert_eq!(s.organisms[0].shift.unwrap().site, 90);
}

#[test]
fn a_new_warning_interrupts_training_before_any_credit() {
    let mut s = factory_world();
    s.tick_count = 120;
    let spatial = SpatialIndex::build(&s.organisms, 10);
    s.practice_trade(0, &spatial);
    let goal = s.organisms[0].intent.unwrap().target;
    let before = s.organisms[0].skills.level(Skill::Crafting);
    s.organisms[0].danger_memory.insert(goal, 0.9);
    s.practice_trade(0, &spatial);
    assert!(s.organisms[0].shift.is_none());
    assert!(s.organisms[0].intent.is_none());
    s.tick_count += DAY_LENGTH;
    s.practice_trade(0, &spatial);
    assert!(s.organisms[0].shift.is_none());
    assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
}

#[test]
fn a_shift_requires_an_open_site_and_time_on_the_job() {
    let mut s = factory_world();
    let before = s.organisms[0].skills.level(Skill::Crafting);
    s.tick_count = 120;
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    let goal = s.organisms[0].intent.unwrap().target;
    assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
    s.organisms[0].x = goal.0 as f32;
    s.organisms[0].y = goal.1 as f32;
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    assert_eq!(s.organisms[0].thought, "fitting gears");
    s.tick_count += 10;
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    assert!(s.organisms[0].skills.level(Skill::Crafting) > before);
    assert!(s.organisms[0].intent.is_none());
    s.tick_count += 590;
    s.settlements.buildings_mut()[0].damage = 1.;
    s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
    assert!(s.organisms[0].intent.is_none());
}

#[test]
fn a_raced_worker_finishes_the_shift_they_walked_to() {
    for stride in [1, 256] {
        let mut s = factory_world();
        s.pace.set_stride(stride);
        s.pace.set_turn_ticks(s.turn_every());
        s.tick_count = 120;
        let spatial = SpatialIndex::build(&s.organisms, 8);
        s.practice_trade(0, &spatial);
        let target = s.organisms[0].intent.expect("a shift to walk to").target;
        (s.organisms[0].x, s.organisms[0].y) = (target.0 as f32, target.1 as f32);
        for _ in 0..11 {
            s.tick_count += s.turn_every();
            if s.is_night() {
                s.tick_count += 200;
            }
            assert!(s.organisms[0].intent.is_none_or(|i| s.tick_count < i.until));
            s.practice_trade(0, &spatial);
            if s.organisms[0].shift.is_none() {
                break;
            }
        }
        assert_eq!(s.organisms[0].thought, "finished a shift", "stride {stride}");
    }
}

#[test]
fn a_child_labour_ban_ends_a_shift_and_a_working_day_already_begun() {
    use crate::sim::people::routine::Group;
    use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
    for banned in [false, true] {
        let mut s = factory_world();
        s.tick_count = 120;
        s.organisms[0].age = 1200;
        let id = s.organisms[0].lineage_id.to_string();
        s.organisms[0].routine = None;
        s.keep_routine(0);
        assert!(s.organisms[0].routine.is_some_and(|r| r.group == Group::Worker));
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        assert!(s.organisms[0].shift.is_some());
        let mut g = Government::new(id.clone(), GovernmentKind::Republic, 1);
        if banned {
            g.laws.push(Law {
                kind: LawKind::ChildLabour,
                enacted_tick: 121,
            });
        }
        s.tribes.establish(id, g);
        s.organisms[0].work = Some(crate::sim::people::daily_work::WorkPlan {
            skill: Skill::Woodcutting,
            spot: (101, 100),
            until: 500,
            harvest: false,
            misses: 0,
        });
        s.tick_count = 121;
        s.keep_routine(0);
        let o = &s.organisms[0];
        assert_eq!(o.shift.is_none(), banned);
        assert_eq!(o.intent.is_none(), banned);
        assert_eq!(o.work.is_none(), banned);
        assert_eq!(o.routine.is_some_and(|r| r.group == Group::Child), banned);
    }
}
