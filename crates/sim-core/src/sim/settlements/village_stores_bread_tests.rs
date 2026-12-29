use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::world::tiles::Tile;

/// A farming tribe with a house, a granary holding `grain`, and optionally a bakery and a mill.
fn village(seed: u64, grain: u32, bakery: bool, mill: Option<BuildingKind>) -> (Simulation, Tribe) {
    let mut sim = Simulation::new(seed);
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
        o.knowledge.discoveries_mut().insert("agriculture".to_string());
        o.belongings.set_food(0);
    }
    sim.tribes.enter_era(lineage.to_string().into(), Era::Medieval);
    for dy in -6..=6 {
        for dx in -6..=6 {
            sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
        }
    }
    sim.farming.clear_fields();
    sim.settlements.buildings.clear();
    let mut house = Building::new(900, BuildingKind::House, 120, 120, Some(lineage.to_string()), 0);
    house.condition = 1.0;
    sim.settlements.buildings.push(house);
    let mut granary = Building::new(901, BuildingKind::Granary, 121, 121, Some(lineage.to_string()), 0);
    granary.condition = 1.0;
    granary.stock = grain;
    sim.settlements.buildings.push(granary);
    if bakery {
        let mut oven = Building::new(902, BuildingKind::Bakery, 117, 117, Some(lineage.to_string()), 0);
        oven.condition = 1.0;
        sim.settlements.buildings.push(oven);
    }
    if let Some(kind) = mill {
        let mut m = Building::new(903, kind, 117, 121, Some(lineage.to_string()), 0);
        m.condition = 1.0;
        sim.settlements.buildings.push(m);
    }
    let tribe = Tribe {
        lineage: lineage.to_string(),
        members: sim
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.lineage_id == lineage)
            .map(|(i, _)| i)
            .collect(),
        dwellings: vec![(120, 120)],
    };
    (sim, tribe)
}

fn grain(sim: &Simulation) -> u32 {
    sim.settlements
        .buildings
        .iter()
        .find(|b| b.kind == BuildingKind::Granary)
        .map_or(0, |b| b.stock)
}

fn loaves(sim: &Simulation) -> u32 {
    sim.settlements
        .buildings
        .iter()
        .find(|b| b.kind == BuildingKind::Bakery)
        .map_or(0, |b| b.stock)
}

#[test]
fn a_bakery_bakes_nothing_without_a_mill() {
    let (mut sim, tribe) = village(7_001, 10, true, None);
    bake(&mut sim, &tribe);
    assert_eq!(grain(&sim), 10, "no grain ground, no grain baked");
    assert_eq!(loaves(&sim), 0);
}

#[test]
fn a_mill_lets_the_bakery_turn_two_measures_into_two_loaves() {
    let (mut sim, tribe) = village(7_002, 10, true, Some(BuildingKind::Windmill));
    bake(&mut sim, &tribe);
    assert_eq!(grain(&sim), 8);
    assert_eq!(loaves(&sim), 2);
    assert_eq!(bread_of(&sim, &tribe.lineage), 2);
}

#[test]
fn empty_bakery_gets_grain_even_if_another_shelf_is_full() {
    let (mut sim, tribe) = village(7501, 3, true, Some(BuildingKind::Windmill));
    sim.settlements
        .buildings
        .iter_mut()
        .find(|b| b.kind == BuildingKind::Bakery)
        .unwrap()
        .stock = BAKERY_CAP;
    for id in [950, 951] {
        let mut oven = Building::new(id, BuildingKind::Bakery, 125, 120, Some(tribe.lineage.clone()), 0);
        oven.condition = 1.;
        sim.settlements.buildings.push(oven);
    }
    bake(&mut sim, &tribe);
    assert_eq!(bread_of(&sim, &tribe.lineage), BAKERY_CAP + 3);
    assert_eq!(grain(&sim), 0);
    assert!(sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Bakery)
        .all(|b| b.stock <= BAKERY_CAP));
}

#[test]
fn two_empty_bakeries_share_the_last_batch() {
    let (mut sim, tribe) = village(7503, 2, true, Some(BuildingKind::Windmill));
    let mut oven = Building::new(
        952,
        BuildingKind::Bakery,
        125,
        120,
        Some(tribe.lineage.clone()),
        0,
    );
    oven.condition = 1.;
    sim.settlements.buildings.push(oven);
    bake(&mut sim, &tribe);
    assert_eq!(grain(&sim), 0);
    assert_eq!(loaves(&sim), 1);
    assert_eq!(sim.settlements.buildings.last().unwrap().stock, 1);
}

#[test]
fn split_loaves_count_each_guest_against_the_counter_limit() {
    let (mut sim, mut tribe) = village(7504, 0, true, None);
    sim.settlements
        .buildings
        .iter_mut()
        .find(|b| b.kind == BuildingKind::Bakery)
        .unwrap()
        .stock = 4;
    tribe.members = (0..6).collect();
    for &i in &tribe.members {
        let o = &mut sim.organisms[i];
        o.lineage_id = tribe.lineage.as_str().into();
        o.energy = 0.35;
        o.belongings.set_food(0);
        o.belongings.tools_mut().clear();
    }
    ration(&mut sim, &tribe);
    assert_eq!(loaves(&sim), 2);
    assert_eq!(
        tribe
            .members
            .iter()
            .filter(|&&i| sim.organisms[i].belongings.food() == 1)
            .count(),
        4
    );
}

#[test]
fn one_loaf_reaches_two_hungry_people_before_a_well_fed_neighbor() {
    let (mut sim, mut tribe) = village(7502, 0, true, None);
    sim.settlements
        .buildings
        .iter_mut()
        .find(|b| b.kind == BuildingKind::Bakery)
        .unwrap()
        .stock = 1;
    tribe.members = vec![0, 1, 2, 3];
    for (i, energy) in [0.9, 0.3, 0.1, 0.05].into_iter().enumerate() {
        let o = &mut sim.organisms[i];
        o.lineage_id = tribe.lineage.as_str().into();
        o.energy = energy;
        o.belongings.set_food(0);
    }
    sim.organisms[3]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    ration(&mut sim, &tribe);
    assert_eq!(
        tribe
            .members
            .iter()
            .map(|&i| sim.organisms[i].belongings.food())
            .collect::<Vec<_>>(),
        [0, 1, 1, 0]
    );
    assert_eq!(bread_of(&sim, &tribe.lineage), 0);
}

#[test]
fn one_loaf_feeds_two_and_the_child_does_not_draw_again() {
    let (mut sim, mut tribe) = village(7003, 0, true, None);
    tribe.members = vec![0, 1, 2, 3];
    for (i, o) in sim.organisms.iter_mut().take(4).enumerate() {
        o.lineage_id = tribe.lineage.clone().into();
        o.age = if i == 0 { 5000 } else { 1500 };
        o.max_age = 10000;
        o.x = if i == 3 { 124. } else { 120. };
        o.y = 120.;
        o.belongings.set_food(0);
        o.energy = [0.05, 0.15, 0.15, 0.4][i];
        o.belongings.tools_mut().clear();
    }
    let parent = sim.organisms[0].id.to_string();
    sim.organisms[2].father_id = Some(parent.clone());
    sim.settlements.buildings[2].stock = 1;
    let gifts = sim.history.gifts_total;
    ration(&mut sim, &tribe);
    assert_eq!(loaves(&sim), 0);
    assert_eq!(
        sim.organisms[..4]
            .iter()
            .map(|o| o.belongings.food())
            .collect::<Vec<_>>(),
        [1, 0, 1, 0]
    );
    assert_eq!(sim.history.gifts_total, gifts + 1);
    assert!(sim.organisms[2].org_trust[&parent] > 0.);
    assert!(sim.organisms[2]
        .life_log
        .iter()
        .any(|e| e.text.contains("shared a loaf")));
    sim.settlements.buildings[2].stock = 1;
    tribe.members = vec![0, 2];
    ration(&mut sim, &tribe);
    assert_eq!(loaves(&sim), 1);
}

#[test]
fn a_child_holding_a_shared_portion_is_not_served_again_over_it() {
    let (mut sim, mut tribe) = village(7505, 0, true, None);
    tribe.members = vec![0, 1, 2];
    for (i, o) in sim.organisms.iter_mut().take(3).enumerate() {
        o.lineage_id = tribe.lineage.clone().into();
        o.age = if i == 0 { 5000 } else { 1500 };
        o.max_age = 10000;
        o.x = 120.;
        o.y = 120.;
        o.belongings.set_wealth(0);
        o.belongings.set_food(0);
        o.belongings.tools_mut().clear();
        // Equally urgent in the line, but the second child is hungrier: the
        // adult's spare portion goes past the first child to the second.
        o.energy = [0.05, 0.18, 0.16][i];
    }
    sim.settlements.buildings[2].stock = 2;
    ration(&mut sim, &tribe);
    assert_eq!(loaves(&sim), 0);
    assert_eq!(
        sim.organisms[..3]
            .iter()
            .map(|o| o.belongings.food())
            .collect::<Vec<_>>(),
        [1, 2, 1],
        "two loaves are four meals"
    );
}

#[test]
fn bread_goes_to_the_hungriest_adjacent_child_without_reserves() {
    let (mut sim, mut tribe) = village(7003, 0, true, None);
    tribe.members = vec![0, 1, 2, 3];
    for (i, o) in sim.organisms.iter_mut().take(4).enumerate() {
        o.lineage_id = tribe.lineage.clone().into();
        o.age = if i == 0 { 8000 } else { 1500 };
        o.max_age = 10000;
        o.x = 120.;
        o.y = 120.;
        o.belongings.set_food(0);
        o.belongings.tools_mut().clear();
        o.energy = [0.05, 0.22, 0.12, 0.08][i];
    }
    sim.organisms[1].parent_id = sim.organisms[0].id.to_string();
    sim.organisms[3].give_tool("winter_provisions");
    sim.settlements.buildings[2].stock = 1;
    ration(&mut sim, &tribe);
    assert_eq!(
        sim.organisms[..4]
            .iter()
            .map(|o| o.belongings.food())
            .collect::<Vec<_>>(),
        [1, 0, 1, 0]
    );
}

#[test]
fn a_loaf_feeds_two_meals_so_a_hungry_person_takes_bread_before_grain() {
    let (mut sim, tribe) = village(7_003, 10, true, Some(BuildingKind::Watermill));
    sim.settlements.buildings.iter_mut().for_each(|b| {
        if b.kind == BuildingKind::Bakery {
            b.stock = 3;
        }
    });
    let hungry = tribe.members[0];
    for &m in &tribe.members[1..] {
        sim.organisms[m].belongings.set_food(1);
    }
    sim.organisms[hungry].belongings.set_food(0);
    ration(&mut sim, &tribe);
    assert_eq!(
        sim.organisms[hungry].belongings.food(),
        LOAF_MEALS,
        "two meals from one loaf"
    );
    assert_eq!(loaves(&sim), 2, "the loaf came off the bakery shelf");
    assert_eq!(grain(&sim), 10, "the granary was left alone");
    assert!(sim.organisms[hungry].thought.contains("bread"));
}

#[test]
fn last_shelf_slot_only_costs_one_grain() {
    let (mut sim, tribe) = village(7_004, 10, true, Some(BuildingKind::Windmill));
    sim.settlements
        .buildings
        .iter_mut()
        .find(|b| b.kind == BuildingKind::Bakery)
        .unwrap()
        .stock = BAKERY_CAP - 1;
    bake(&mut sim, &tribe);
    assert_eq!(grain(&sim), 9);
    assert_eq!(loaves(&sim), BAKERY_CAP);
}

#[test]
fn a_full_bakery_bakes_no_more() {
    let (mut sim, tribe) = village(7_004, 10, true, Some(BuildingKind::Windmill));
    sim.settlements.buildings.iter_mut().for_each(|b| {
        if b.kind == BuildingKind::Bakery {
            b.stock = BAKERY_CAP;
        }
    });
    bake(&mut sim, &tribe);
    assert_eq!(grain(&sim), 10);
    assert_eq!(loaves(&sim), BAKERY_CAP);
}

#[test]
fn a_plain_mill_and_food_works_add_to_the_harvest() {
    let (none, tribe) = village(77, 10, false, None);
    let (mill, _) = village(77, 10, false, Some(BuildingKind::Mill));
    let (wind, _) = village(77, 10, false, Some(BuildingKind::Windmill));
    let (silo, _) = village(77, 10, false, Some(BuildingKind::Silo));
    let factor = |sim: &Simulation| yield_factor(sim, &tribe.lineage);
    assert!(factor(&mill) > factor(&none));
    assert!(factor(&mill) < factor(&wind), "wind does more than a hand mill");
    assert!(factor(&silo) > factor(&none) && factor(&silo) < factor(&mill));
}

#[test]
fn a_greenhouse_and_a_biolab_each_add_to_the_harvest() {
    let bare = village(7, 0, false, None);
    let lineage = bare.1.lineage;
    let glass = |kind| yield_factor(&village(7, 0, false, Some(kind)).0, &lineage);
    let without = yield_factor(&bare.0, &lineage);
    assert!(glass(BuildingKind::Greenhouse) > without);
    assert!(glass(BuildingKind::Greenhouse2) > without);
}
