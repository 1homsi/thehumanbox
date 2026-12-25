use super::*;
use crate::organism::animal::Animal;
use crate::organism::animal::AnimalKind;
use crate::sim::farming::village_fields::Tribe;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{fertile_ground, hut};

/// A tribe that has tamed animals, with a house and open grass round it, and a wild
/// sheep and cow a few steps away.
fn herding_tribe(seed: u64) -> (Simulation, Tribe) {
    let mut sim = Simulation::new(seed);
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
        o.knowledge
            .discoveries_mut()
            .insert("animal_domestication".to_string());
    }
    let (hx, hy) = (120, 120);
    fertile_ground(&mut sim, (hx, hy), 10);
    sim.farming.farms.clear();
    sim.settlements.buildings_mut().clear();
    sim.wildlife.clear_animals();
    let house = hut(900, hx, hy, lineage.as_str(), 0);
    sim.settlements.buildings_mut().push(house);
    sim.wildlife
        .release(Animal::new(1, (hx + 3) as f32, hy as f32, AnimalKind::Sheep));
    sim.wildlife
        .release(Animal::new(2, (hx - 4) as f32, (hy + 2) as f32, AnimalKind::Cow));
    let members: Vec<usize> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.lineage_id == lineage)
        .map(|(i, _)| i)
        .collect();
    let tribe = Tribe {
        lineage: lineage.to_string(),
        members,
        dwellings: vec![(hx, hy)],
    };
    (sim, tribe)
}

#[test]
fn a_tribe_fences_a_pen_and_takes_in_the_wild_animals_near_it() {
    let (mut sim, tribe) = herding_tribe(5_101);
    tick_livestock(&mut sim, &tribe);
    assert_eq!(pens_of(&sim, &tribe.lineage).len(), 1, "one pen for one house");
    assert!(
        sim.wildlife.animals()[0].is_kept() && sim.wildlife.animals()[1].is_kept(),
        "the sheep and the cow are kept"
    );
    assert!(head_of(&sim, &tribe.lineage) >= 2);
}

#[test]
fn an_animal_in_reach_of_the_houses_is_taken_into_a_pen_near_them() {
    // Pens are fenced where wild livestock roams within reach of the houses, and a pen sits a
    // few tiles off them: the herd must reach an animal that is far from the pen but near the
    // houses (16 tiles from the house at (120, 120), 20 from the pen at (100, 120)).
    let (mut sim, tribe) = herding_tribe(5_108);
    sim.wildlife.clear_animals();
    sim.wildlife
        .release(Animal::new(7, 136.0, 120.0, AnimalKind::Sheep));
    let mut pen = Building::new(702, BuildingKind::Pen, 100, 120, Some(tribe.lineage.clone()), 0);
    pen.condition = 1.0;
    sim.settlements.buildings_mut().push(pen);
    capture(&mut sim, &tribe);
    assert!(
        sim.wildlife.animals()[0].is_kept(),
        "the sheep near the houses is herded in"
    );
    assert_eq!(sim.wildlife.animals()[0].pen, Some((100, 120)));
}

#[test]
fn a_tribe_without_the_discovery_keeps_nothing() {
    let (mut sim, tribe) = herding_tribe(5_102);
    for o in sim.organisms.iter_mut() {
        o.knowledge.discoveries_mut().remove("animal_domestication");
    }
    tick_livestock(&mut sim, &tribe);
    assert!(pens_of(&sim, &tribe.lineage).is_empty());
    assert_eq!(head_of(&sim, &tribe.lineage), 0);
}

#[test]
fn a_lost_pen_turns_its_animals_wild_again() {
    let (mut sim, tribe) = herding_tribe(5_104);
    tick_livestock(&mut sim, &tribe);
    sim.settlements
        .buildings_mut()
        .retain(|b| b.kind != BuildingKind::Pen);
    release_orphans(&mut sim, &tribe.lineage);
    assert_eq!(
        head_of(&sim, &tribe.lineage),
        0,
        "the herd is wild again once its pen is gone"
    );
}

#[test]
fn a_herd_feeds_the_hungry_when_there_is_no_granary() {
    let (mut sim, tribe) = herding_tribe(5_105);
    tick_livestock(&mut sim, &tribe);
    for &i in &tribe.members {
        sim.organisms[i].belongings.set_food(0);
    }
    tick_livestock(&mut sim, &tribe);
    let fed: u32 = tribe
        .members
        .iter()
        .map(|&i| sim.organisms[i].belongings.food() as u32)
        .sum();
    assert!(fed >= 3, "a sheep and a cow give food to the people with none");
}

#[test]
fn empty_handed_herders_can_milk_and_shear_but_not_do_work_that_takes_food() {
    use crate::sim::actions::try_apply;
    use crate::sim::spatial::SpatialIndex;
    use crate::sim::tribes::eras::Era;
    for (action, kind) in [
        (2000, AnimalKind::Cow),
        (2001, AnimalKind::Goat),
        (2005, AnimalKind::Sheep),
    ] {
        let (mut sim, tribe) = herding_tribe(5109);
        let o = &mut sim.organisms[0];
        o.x = 120.;
        o.y = 120.;
        o.belongings.set_food(0);
        o.energy = 0.8;
        o.age = o.max_age / 2;
        o.belongings.set_specialty(Some("farmer".into()));
        o.belongings.tools_mut().clear();
        sim.tribes.enter_era(o.lineage_id, Era::Bronze);
        sim.tick_count = 300;
        sim.nature.weather_mut().kind = 0;
        sim.wildlife.truncate_animals(1);
        let a = &mut sim.wildlife.animals_mut()[0];
        a.kind = kind;
        a.x = 121.;
        a.y = 120.;
        a.energy = 0.8;
        a.keeper = Some(tribe.lineage.clone());
        a.pen = Some((121, 120));
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        // Slopping the pigs still takes feed in hand.
        assert_eq!(try_apply(&mut sim, 0, 2021, 120, 120, &spatial), None);
        let reward = try_apply(&mut sim, 0, action, 120, 120, &spatial);
        assert!(reward.is_some_and(|r| r > 0.), "action {action} gave {reward:?}");
        let o = &sim.organisms[0];
        let wool = o.belongings.tools().get("wool").copied().unwrap_or_default();
        let expected = if kind == AnimalKind::Sheep { (0, 1) } else { (1, 0) };
        assert_eq!((o.belongings.food(), wool), expected);
    }
}

#[test]
fn milk_taken_at_the_pen_is_not_counted_again_after_reload() {
    use crate::sim::actions::try_apply;
    use crate::sim::spatial::SpatialIndex;
    use crate::sim::tribes::eras::Era;
    let (mut sim, tribe) = herding_tribe(5107);
    let o = &mut sim.organisms[0];
    o.x = 120.;
    o.y = 120.;
    o.belongings.set_food(1);
    o.age = o.max_age / 2;
    o.belongings.set_specialty(Some("farmer".into()));
    sim.tribes.enter_era(o.lineage_id, Era::Bronze);
    sim.tick_count = 300;
    sim.wildlife.animals_mut()[0].kind = AnimalKind::Goat;
    for a in sim.wildlife.animals_mut() {
        a.x = 121.;
        a.y = 120.;
        a.keeper = Some(tribe.lineage.clone());
        a.pen = Some((121, 120));
    }
    for (id, kind) in [(700, BuildingKind::Granary), (701, BuildingKind::Barn)] {
        let mut b = Building::new(id, kind, 130, 130, Some(tribe.lineage.clone()), 0);
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    let milk = |s: &mut Simulation, id| {
        let spatial = SpatialIndex::build(&s.organisms, 10);
        try_apply(s, 0, id, 120, 120, &spatial).unwrap_or_default()
    };
    sim.wildlife.animals_mut()[0].born_tick = 200;
    sim.wildlife.animals_mut()[1].energy = 0.1;
    assert_eq!(milk(&mut sim, 358), 0.);
    sim.wildlife.animals_mut()[1].energy = 0.8;
    assert_eq!(milk(&mut sim, 2001), 0.);
    assert!(milk(&mut sim, 2000) > 0.);
    assert_eq!(milk(&mut sim, 358), 0.);
    sim.wildlife.animals_mut()[0].born_tick = 0;
    assert!(milk(&mut sim, 2001) > 0.);
    assert_eq!(sim.organisms[0].belongings.food(), 3);
    let bytes = serde_json::to_vec(&sim.to_save_state()).unwrap();
    let mut sim = Simulation::from_save(5107, serde_json::from_slice(&bytes).unwrap());
    assert_eq!(milk(&mut sim, 358), 0.);
    yield_food(&mut sim, &tribe);
    assert_eq!(sim.stock_of(&tribe.lineage), 2);
    assert!(milk(&mut sim, 358) > 0.);
    assert_eq!(sim.organisms[0].belongings.food(), 4);
    yield_food(&mut sim, &tribe);
    assert_eq!(sim.stock_of(&tribe.lineage), 5);
}

#[test]
fn only_unallocated_eggs_can_be_collected_from_the_home_pen() {
    use crate::sim::actions::try_apply;
    use crate::sim::spatial::SpatialIndex;
    use crate::sim::tribes::eras::Era;
    let (mut sim, tribe) = herding_tribe(5107);
    sim.tick_count = 300;
    sim.wildlife.truncate_animals(1);
    let hen = &mut sim.wildlife.animals_mut()[0];
    hen.kind = AnimalKind::Chicken;
    hen.keeper = Some(tribe.lineage.clone());
    hen.pen = Some((121, 120));
    let mut pen = Building::new(701, BuildingKind::Pen, 121, 120, Some(tribe.lineage.clone()), 0);
    pen.condition = 1.;
    sim.settlements.buildings_mut().push(pen);
    for &i in &tribe.members {
        sim.organisms[i].belongings.set_food(HUNGRY_CAP);
    }
    let o = &mut sim.organisms[0];
    o.x = 120.;
    o.y = 120.;
    o.age = o.max_age / 2;
    o.belongings.set_specialty(Some("farmer".into()));
    o.belongings.set_food(HUNGRY_CAP - 1);
    sim.tribes.enter_era(o.lineage_id, Era::Bronze);
    yield_food(&mut sim, &tribe);
    assert_eq!(sim.organisms[0].belongings.food(), HUNGRY_CAP);
    assert_eq!(sim.settlements.buildings()[1].stock, 0);
    sim.wildlife.animals_mut()[0].born_tick = 250;
    yield_food(&mut sim, &tribe);
    assert_eq!(sim.settlements.buildings()[1].stock, 0);
    sim.wildlife.animals_mut()[0].born_tick = 0;
    yield_food(&mut sim, &tribe);
    assert_eq!(sim.settlements.buildings()[1].stock, 1);
    let collect = |s: &mut Simulation| {
        let spatial = SpatialIndex::build(&s.organisms, 10);
        let x = s.organisms[0].x as i32;
        try_apply(s, 0, 2015, x, 120, &spatial).unwrap_or_default()
    };
    sim.organisms[0].belongings.set_food(0);
    sim.organisms[0].x = 115.;
    assert_eq!(collect(&mut sim), 0.);
    sim.organisms[0].x = 120.;
    sim.settlements.buildings_mut()[1].damage = 1.;
    assert_eq!(collect(&mut sim), 0.);
    sim.settlements.buildings_mut()[1].damage = 0.;
    assert!(collect(&mut sim) > 0.);
    assert_eq!(collect(&mut sim), 0.);
    assert_eq!(sim.organisms[0].belongings.food(), 1);
    assert_eq!(sim.settlements.buildings()[1].stock, 0);
}

#[test]
fn a_barn_raises_the_herds_yield_by_half() {
    let (mut sim, tribe) = herding_tribe(5_107);
    for a in sim.wildlife.animals_mut().iter_mut().take(2) {
        a.keeper = Some(tribe.lineage.clone());
        a.pen = Some((120, 120));
    }
    let mut granary = Building::new(
        700,
        BuildingKind::Granary,
        130,
        130,
        Some(tribe.lineage.clone()),
        0,
    );
    granary.condition = 1.0;
    sim.settlements.buildings_mut().push(granary);
    yield_food(&mut sim, &tribe);
    assert_eq!(
        sim.stock_of(&tribe.lineage),
        3,
        "a sheep and a cow give three measures"
    );
    let mut barn = Building::new(701, BuildingKind::Barn, 132, 130, Some(tribe.lineage.clone()), 0);
    barn.condition = 1.0;
    sim.settlements.buildings_mut().push(barn);
    yield_food(&mut sim, &tribe);
    assert_eq!(
        sim.stock_of(&tribe.lineage),
        3 + 4,
        "a barn gives half as much again"
    );
}

#[test]
fn a_herd_with_room_breeds_its_kind() {
    let (mut sim, tribe) = herding_tribe(5_106);
    sim.wildlife.animals_mut()[0].kind = AnimalKind::Cow;
    tick_livestock(&mut sim, &tribe);
    sim.tick_count = 600;
    tick_livestock(&mut sim, &tribe);
    assert!(head_of(&sim, &tribe.lineage) > 2, "two head breed a young one");
    assert!(sim
        .wildlife
        .animals()
        .iter()
        .any(|a| a.is_kept() && a.born_tick > 0));
    breed(&mut sim, &tribe, 1200);
    assert_eq!(sim.wildlife.animals().len(), 3);
    breed(&mut sim, &tribe, 2400);
    assert_eq!(sim.wildlife.animals().len(), 4);
}

#[test]
fn mixed_pen_waits_for_a_mature_pair() {
    let (mut sim, tribe) = herding_tribe(5108);
    tick_livestock(&mut sim, &tribe);
    breed(&mut sim, &tribe, 600);
    assert_eq!(sim.wildlife.animals().len(), 2);
    sim.wildlife.animals_mut()[1].kind = AnimalKind::Sheep;
    sim.wildlife.animals_mut()[1].born_tick = 500;
    breed(&mut sim, &tribe, 1200);
    assert_eq!(sim.wildlife.animals().len(), 2);
    breed(&mut sim, &tribe, 1800);
    assert_eq!(sim.wildlife.animals().len(), 3);
    assert!(sim.wildlife.animals()[2].kind == AnimalKind::Sheep);
}

#[test]
fn dry_pasture_needs_barn_fodder_and_newborns_produce_no_food() {
    let (mut sim, tribe) = herding_tribe(5109);
    sim.wildlife.animals_mut()[1].kind = AnimalKind::Sheep;
    tick_livestock(&mut sim, &tribe);
    sim.nature.drought_mut().active = true;
    sim.tick_count = 600;
    breed(&mut sim, &tribe, 600);
    assert_eq!(sim.wildlife.animals().len(), 2);
    for (id, kind) in [(921, BuildingKind::Barn), (922, BuildingKind::Granary)] {
        let mut b = Building::new(id, kind, 125, 125, Some(tribe.lineage.clone()), 0);
        b.condition = 1.;
        sim.settlements.buildings_mut().push(b);
    }
    breed(&mut sim, &tribe, 600);
    assert_eq!(sim.wildlife.animals().len(), 3);
    yield_food(&mut sim, &tribe);
    assert_eq!(sim.stock_of(&tribe.lineage), 3);
}
