//! Applying actions: revalidation at apply time, resource use and outcomes.
use super::*;

#[test]
fn assisted_meals_go_to_the_hungriest_matching_relative_once() {
    let mut sim = Simulation::new(81);
    sim.organisms.truncate(4);
    let owner = sim.organisms[0].lineage_id;
    sim.tribes.enter_era(owner, Era::Iron);
    for o in &mut sim.organisms {
        o.lineage_id = owner;
        o.x = 100.;
        o.y = 100.;
        o.max_age = 10000;
        o.age = 4000;
        o.health = 1.;
        o.hydration = 1.;
        o.energy = 0.2;
        o.alive = true;
        o.sickness.set_infection(0.);
    }
    let giver = &mut sim.organisms[0];
    giver.energy = 0.9;
    giver.belongings.set_food(1);
    giver.belongings.set_specialty(Some("healer".into()));
    giver.knowledge.discoveries_mut().insert("herbalism".into());
    let tools = giver.belongings.tools().clone();
    sim.organisms[1].energy = 0.1;
    sim.organisms[2].energy = 0.05;
    sim.organisms[2].x = 103.;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let feed = |s: &mut Simulation, action| try_apply(s, 0, action, 100, 100, &spatial).unwrap_or_default();
    for action in [3420, 3435, 3436, 3450, 3459, 3467] {
        sim.tick_count += 180;
        for p in &mut sim.organisms[1..] {
            p.age = 4000;
            p.health = 1.;
            p.sickness.set_infection(0.);
            p.grief_ticks = 0;
        }
        sim.organisms[1].energy = 0.1;
        sim.organisms[0].belongings.set_food(3);
        assert_eq!(feed(&mut sim, action), 0.);
        assert_eq!(sim.organisms[0].belongings.food(), 3);
        for p in &mut sim.organisms[1..] {
            match action {
                3420 => p.age = 8500,
                3435 | 3436 => p.age = 200,
                3450 => p.sickness.set_infection(0.5),
                3459 => p.health = 0.3,
                _ => p.grief_ticks = 90,
            }
        }
        sim.organisms[0].belongings.set_food(1);
        assert_eq!(feed(&mut sim, action), 0.);
        sim.organisms[0].belongings.set_food(3);
        assert!(feed(&mut sim, action) > 0., "action {action}");
        assert_eq!(feed(&mut sim, action), 0.);
        assert_eq!(sim.organisms[0].belongings.food(), 2);
        assert_eq!(sim.organisms[0].belongings.tools(), &tools);
        assert_eq!(sim.organisms[1].energy, 0.4);
        assert_eq!(sim.organisms[2].energy, 0.05);
        assert_eq!(sim.organisms[3].energy, 0.2);
    }
}

#[test]
fn a_spare_tool_reaches_a_nearby_learner_and_works_without_a_discovery() {
    let mut sim = Simulation::new(81);
    sim.organisms.truncate(4);
    let owner = sim.organisms[0].lineage_id;
    for o in &mut sim.organisms {
        o.x = 100.;
        o.y = 100.;
        o.alive = true;
        o.lineage_id = owner;
        o.max_age = 10000;
        o.age = 3000;
        o.belongings.set_stone(0);
        o.belongings.set_wood(0);
        o.belongings.tools_mut().clear();
    }
    sim.organisms[0].age = 8500;
    sim.organisms[1].age = 100;
    sim.organisms[3].parent_id = sim.organisms[0].id.to_string();
    sim.organisms[3].lineage_id = "other".into();
    sim.organisms[3].x = 101.;
    sim.grid.set(101, 101, Tile::Rock);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let act = |s: &mut Simulation, i: usize, action| {
        let x = s.organisms[i].x as i32;
        try_apply(s, i, action, x, 100, &spatial).unwrap_or_default()
    };
    assert_eq!(act(&mut sim, 0, 55), 0.);
    sim.organisms[0].belongings.set_stone(3);
    assert!(act(&mut sim, 0, 55) > 0.);
    assert_eq!(act(&mut sim, 0, 269), 0.);
    assert!(act(&mut sim, 0, 55) > 0.);
    assert_eq!(act(&mut sim, 0, 55), 0.);
    assert_eq!(sim.organisms[0].belongings.stone(), 1);
    for o in &mut sim.organisms[2..] {
        o.x = 104.;
    }
    assert_eq!(act(&mut sim, 0, 269), 0.);
    sim.organisms[2].x = 100.;
    sim.organisms[3].x = 101.;
    let before = act(&mut sim, 3, 29);
    assert!(act(&mut sim, 0, 269) > 0.);
    assert_eq!(act(&mut sim, 0, 269), 0.);
    assert_eq!(sim.organisms[0].belongings.tools()["stone_tools"], 1);
    assert_eq!(sim.organisms[3].belongings.tools()["stone_tools"], 1);
    assert!(sim.organisms[1].belongings.tools().is_empty() && sim.organisms[2].belongings.tools().is_empty());
    assert!(!sim.organisms[3].knowledge.discoveries().contains("toolmaking"));
    let stone = sim.organisms[3].belongings.stone();
    assert!(before > 0. && act(&mut sim, 3, 29) > before);
    assert!(sim.organisms[3].belongings.stone() >= stone + 2);
    assert!(sim.organisms.iter().all(|o| o.belongings.wood() == 0));
}

#[test]
fn a_shared_pot_of_tea_uses_supplies_and_divides_one_drink() {
    let mut s = Simulation::new(81);
    s.organisms.truncate(3);
    let owner = s.organisms[0].lineage_id;
    for o in &mut s.organisms {
        o.x = 100.;
        o.y = 100.;
        o.lineage_id = owner;
        o.hydration = 0.6;
        o.energy = 0.8;
        o.age = o.max_age / 2;
        o.belongings.set_water(2);
        o.belongings.set_food(3);
        o.sleep_debt = 0.3;
        o.sickness.set_infection(0.4);
    }
    for x in 98..=102 {
        for y in 98..=102 {
            s.grid.set(x, y, Tile::Grass);
        }
    }
    s.organisms[1].hydration = 0.4;
    s.organisms[2].hydration = 0.1;
    s.organisms[2].x = 103.;
    s.tick_count = crate::sim::config::DAY_LENGTH / 2;
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let cook = |s: &mut Simulation, action| try_apply(s, 0, action, 100, 100, &spatial).unwrap_or_default();
    s.organisms[0].discover("medicinal_herbs");
    s.nature.weather_mut().kind = 1;
    assert_eq!(cook(&mut s, 144), 0.);
    s.nature.weather_mut().kind = 0;
    assert!(cook(&mut s, 144) > 0.);
    assert_eq!(cook(&mut s, 144), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 2);
    s.grid.set(101, 100, Tile::Campfire);
    s.grid.set(99, 100, Tile::Fire);
    assert_eq!(cook(&mut s, 148), 0.);
    assert_eq!(cook(&mut s, 141), 0.);
    assert_eq!(s.organisms[0].belongings.tools()["dried_herbs"], 2);
    assert_eq!(s.organisms[0].belongings.water(), 2);
    s.grid.set(99, 100, Tile::Grass);
    assert!(cook(&mut s, 148) > 0.);
    assert_eq!(cook(&mut s, 148), 0.);
    assert_eq!(s.organisms[0].belongings.tools()["dried_herbs"], 1);
    assert_eq!(s.organisms[0].belongings.water(), 1);
    assert!((s.organisms[0].hydration - 0.69).abs() < 1e-6);
    assert!((s.organisms[1].hydration - 0.49).abs() < 1e-6);
    assert_eq!(s.organisms[2].hydration, 0.1);
    assert!(cook(&mut s, 141) > 0.);
    assert_eq!(cook(&mut s, 141), 0.);
    assert_eq!(s.organisms[0].belongings.water(), 0);
    assert!((s.organisms[0].hydration - 0.87).abs() < 1e-6);
    assert_eq!(s.organisms[0].sickness.infection(), 0.4);
    assert_eq!(s.organisms[0].sleep_debt, 0.3);
}

#[test]
fn a_household_mills_surplus_and_bakes_only_what_it_can_carry() {
    let mut s = Simulation::new(81);
    s.settlements.buildings_mut().clear();
    for x in 98..=102 {
        for y in 98..=102 {
            s.grid.set(x, y, Tile::Grass);
        }
    }
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.energy = 0.7;
    o.hydration = 0.8;
    o.belongings.set_food(4);
    o.belongings.set_water(3);
    let owner = o.lineage_id.to_string();
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let act = |s: &mut Simulation, id| try_apply(s, 0, id, 100, 100, &spatial).unwrap_or_default();
    assert_eq!(act(&mut s, 149), 0.);
    let mut mill = Building::new(1, BuildingKind::Windmill, 101, 100, Some(owner.clone()), 0);
    mill.condition = 1.;
    s.settlements.buildings_mut().push(mill);
    assert!(act(&mut s, 149) > 0.);
    assert!(act(&mut s, 149) > 0.);
    assert_eq!(act(&mut s, 149), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 2);
    assert_eq!(s.organisms[0].belongings.tools()["flour"], 2);
    s.grid.set(99, 100, Tile::Fire);
    assert_eq!(act(&mut s, 142), 0.);
    s.grid.set(99, 100, Tile::Campfire);
    s.organisms[0].belongings.set_water(1);
    assert_eq!(act(&mut s, 142), 0.);
    s.organisms[0].belongings.set_water(3);
    let full = s.organisms[0].carry_max() as u8;
    s.organisms[0].belongings.set_food(full);
    assert_eq!(act(&mut s, 142), 0.);
    assert_eq!(s.organisms[0].belongings.tools()["flour"], 2);
    s.organisms[0].belongings.set_food(0);
    assert!(actions_for(&s, 0).contains(&142));
    assert!(act(&mut s, 142) > 0.);
    s.grid.set(99, 100, Tile::Grass);
    let mut bakery = Building::new(2, BuildingKind::Bakery, 100, 101, Some(owner), 0);
    bakery.condition = 1.;
    bakery.damage = 1.;
    s.settlements.buildings_mut().push(bakery);
    assert_eq!(act(&mut s, 142), 0.);
    s.settlements.buildings_mut()[1].damage = 0.;
    assert!(act(&mut s, 142) > 0.);
    assert_eq!(act(&mut s, 142), 0.);
    let o = &s.organisms[0];
    assert!(!o.has_tool("flour"));
    assert_eq!((o.belongings.food(), o.belongings.water(), o.energy), (2, 1, 0.7));
}

#[test]
fn crowded_suppers_divide_one_meal_and_share_a_cooldown() {
    let mut s = Simulation::new(81);
    s.organisms.truncate(7);
    let lineage = s.organisms[0].lineage_id;
    for (i, o) in s.organisms.iter_mut().enumerate() {
        o.x = 100.;
        o.y = 100.;
        o.lineage_id = lineage;
        o.energy = [0.6, 0.5, 0.3, 0.2, 0.1, 0.01, 0.02][i];
        o.hydration = 0.8;
        o.belongings.set_food(3);
    }
    s.organisms[5].x = 103.;
    s.organisms[6].lineage_id = "other".into();
    s.tick_count = 600;
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let serve = |s: &mut Simulation, id| try_apply(s, 0, id, 100, 100, &spatial).unwrap_or_default();
    let total = |s: &Simulation| s.organisms.iter().map(|o| o.energy).sum::<f32>();
    let before = total(&s);
    assert!(serve(&mut s, 147) > 0.);
    assert_eq!(serve(&mut s, 265), 0.);
    assert!((total(&s) - before - 0.3).abs() < 1e-5);
    assert_eq!(s.organisms[0].energy, 0.6);
    assert_eq!(s.organisms[1].energy, 0.5);
    assert_eq!(s.organisms[5].energy, 0.01);
    assert_eq!(s.organisms[6].energy, 0.02);
    s.tick_count += 180;
    assert!(serve(&mut s, 265) > 0.);
    assert!((total(&s) - before - 0.6).abs() < 1e-5);
    assert!((s.organisms[0].energy - 0.7).abs() < 1e-5);
    s.tick_count += 180;
    assert_eq!(serve(&mut s, 147), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 1);
    s.organisms[0].belongings.set_food(2);
    for o in &mut s.organisms[1..5] {
        o.energy = 0.95;
    }
    assert_eq!(serve(&mut s, 265), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 2);
}

#[test]
fn winter_preservation_conserves_meals_across_all_three_methods() {
    use crate::sim::tribes::eras::Era;
    let mut s = Simulation::new(81);
    s.tick_count = crate::sim::config::DAY_LENGTH / 2;
    s.nature.weather_mut().kind = 0;
    for x in 99..=101 {
        for y in 99..=101 {
            s.grid.set(x, y, Tile::Grass);
        }
    }
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.home_x = o.x;
    o.home_y = o.y;
    o.age = o.max_age / 2;
    o.energy = 0.8;
    o.hydration = 0.8;
    o.belongings.set_food(5);
    o.discover("agriculture");
    o.belongings.set_specialty(Some("farmer".into()));
    s.tribes.enter_era(o.lineage_id, Era::Iron);
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let act = |s: &mut Simulation, id| try_apply(s, 0, id, 100, 100, &spatial).unwrap_or_default();
    assert_eq!(act(&mut s, 61), 0.);
    assert_eq!(act(&mut s, 145), 0.);
    s.nature.weather_mut().kind = 2;
    assert_eq!(act(&mut s, 348), 0.);
    s.nature.weather_mut().kind = 0;
    assert!(act(&mut s, 348) > 0.);
    assert_eq!(s.organisms[0].belongings.food(), 4);
    s.grid.set(101, 100, Tile::Campfire);
    s.grid.set(99, 100, Tile::Fire);
    assert_eq!(act(&mut s, 61), 0.);
    s.grid.set(99, 100, Tile::Grass);
    assert!(act(&mut s, 61) > 0.);
    s.organisms[0].add_land_good("salt", 2);
    assert!(act(&mut s, 145) > 0.);
    assert_eq!(act(&mut s, 145), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 2);
    assert_eq!(s.organisms[0].belongings.tools()["winter_provisions"], 3);
    s.organisms[0].belongings.set_food(4);
    s.organisms[0]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 8);
    assert_eq!(act(&mut s, 145), 0.);
    assert_eq!(s.organisms[0].land_good_count("salt"), 1);
    assert_eq!(s.organisms[0].belongings.food(), 4);
}

#[test]
fn autumn_berries_go_from_one_patch_to_one_winter_meal() {
    use crate::sim::config::SEASON_LENGTH;
    use crate::sim::tribes::eras::Era;
    let mut s = Simulation::new(81);
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.home_x = o.x;
    o.home_y = o.y;
    o.age = o.max_age / 2;
    o.energy = 0.8;
    o.hydration = 0.8;
    o.belongings.set_specialty(Some("farmer".into()));
    o.discover("foraging");
    o.discover("food_preservation");
    o.belongings.set_food(o.carry_max() as u8);
    s.tribes.enter_era(o.lineage_id, Era::Iron);
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let act = |s: &mut Simulation, id| try_apply(s, 0, id, 100, 100, &spatial).unwrap_or_default();
    s.grid.set(100, 100, Tile::Food);
    s.tick_count = SEASON_LENGTH;
    assert_eq!(act(&mut s, 481), 0.);
    assert_eq!(s.grid.get(100, 100), Tile::Food);
    s.organisms[0].belongings.set_food(2);
    assert!(act(&mut s, 481) > 0.);
    assert_eq!(act(&mut s, 481), 0.);
    assert_eq!(s.grid.get(100, 100), Tile::Grass);
    assert_eq!(s.organisms[0].belongings.food(), 3);
    assert!(act(&mut s, 471) > 0.);
    assert_eq!(act(&mut s, 477), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 2);
    assert_eq!(s.organisms[0].belongings.tools()["winter_provisions"], 1);
    s.organisms[0].belongings.set_food(5);
    s.organisms[0]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 7);
    assert!(act(&mut s, 477) > 0.);
    assert_eq!(act(&mut s, 471), 0.);
    assert_eq!(s.organisms[0].belongings.tools()["winter_provisions"], 8);
    assert_eq!(s.organisms[0].belongings.food(), 4);
    s.organisms[0].belongings.tools_mut().clear();
    s.grid.set(100, 100, Tile::Food);
    for season in [0, 2, 3] {
        s.tick_count = season * SEASON_LENGTH;
        for id in [471, 477, 481] {
            assert_eq!(act(&mut s, id), 0.);
        }
    }
    assert_eq!(s.grid.get(100, 100), Tile::Food);
    assert_eq!(s.organisms[0].belongings.food(), 4);
    assert!(!s.organisms[0].has_tool("winter_provisions"));
}

#[test]
fn winter_circle_needs_a_shared_safe_fire_and_charges_once() {
    use crate::sim::config::{DAY_LENGTH, SEASON_LENGTH};
    use crate::sim::tribes::eras::Era;
    let mut s = Simulation::new(81);
    s.organisms.truncate(4);
    let owner = s.organisms[0].lineage_id;
    s.tribes.enter_era(owner, Era::Iron);
    for o in &mut s.organisms {
        o.lineage_id = owner;
        o.age = o.max_age / 2;
        o.x = 100.;
        o.y = 100.;
        o.home_x = 100.;
        o.home_y = 100.;
        o.energy = 0.8;
        o.hydration = 0.8;
        o.comfort = 0.2;
        o.boredom = 0.6;
        o.belongings.set_wood(3);
        o.discover("fire");
        o.discover("language");
    }
    s.organisms[3].x = 105.;
    for x in 97..=106 {
        for y in 98..=102 {
            s.grid.set(x, y, Tile::Grass);
        }
    }
    s.grid.set(100, 100, Tile::Hut);
    s.grid.set(101, 100, Tile::Campfire);
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let act = |s: &mut Simulation, id| try_apply(s, 0, id, 100, 100, &spatial).unwrap_or_default();
    s.tick_count = 3 * SEASON_LENGTH + DAY_LENGTH - 1;
    assert_eq!(act(&mut s, 478), 0.);
    s.tick_count = 2 * SEASON_LENGTH;
    assert_eq!(act(&mut s, 478), 0.);
    s.tick_count += DAY_LENGTH - 1;
    s.grid.set(102, 100, Tile::Fire);
    assert_eq!(act(&mut s, 478), 0.);
    assert_eq!(s.organisms[0].belongings.wood(), 3);
    s.grid.set(102, 100, Tile::Grass);
    assert!(act(&mut s, 478) > 0.);
    assert_eq!(act(&mut s, 478), 0.);
    assert_eq!(act(&mut s, 482), 0.);
    assert_eq!(s.organisms[0].belongings.wood(), 2);
    assert!(s.organisms[1].comfort > 0.2);
    assert_eq!(s.organisms[3].comfort, 0.2);
    s.tick_count += DAY_LENGTH;
    s.organisms[1].energy = 0.1;
    assert_eq!(act(&mut s, 482), 0.);
    s.organisms[1].energy = 0.8;
    assert!(act(&mut s, 482) > 0.);
    assert_eq!(act(&mut s, 482), 0.);
    assert!(s.organisms[1].boredom < 0.6);
    assert_eq!(s.organisms[3].boredom, 0.6);
    assert_eq!(s.organisms[0].belongings.wood(), 2);
}

#[test]
fn saving_seed_keeps_two_meals_and_never_discards_half_a_batch() {
    use crate::sim::tribes::eras::Era;
    let mut s = Simulation::new(81);
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.home_x = 100.;
    o.home_y = 100.;
    o.age = o.max_age / 2;
    o.belongings.set_specialty(Some("farmer".into()));
    o.discover("agriculture");
    o.energy = 0.8;
    o.belongings.set_food(3);
    o.belongings.tools_mut().insert("seeds".into(), 7);
    s.tribes.enter_era(o.lineage_id, Era::Bronze);
    let spatial = SpatialIndex::build(&s.organisms, 10);
    let save = |s: &mut Simulation| try_apply(s, 0, 355, 100, 100, &spatial).unwrap_or_default();
    assert!(!actions_for(&s, 0).contains(&355));
    assert_eq!(save(&mut s), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 3);
    s.organisms[0].belongings.tools_mut().insert("seeds".into(), 4);
    assert!(actions_for(&s, 0).contains(&355));
    assert!(save(&mut s) > 0.);
    assert_eq!(save(&mut s), 0.);
    assert_eq!(s.organisms[0].belongings.food(), 2);
    assert_eq!(s.organisms[0].belongings.tools()["seeds"], 6);
}

#[test]
fn advanced_craft_revalidates_context_and_reserves_materials_atomically() {
    let mut sim = Simulation::new(17);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Iron);
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("smith".to_string()));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("ironworking".to_string());
    sim.organisms[idx].belongings.set_stone(2);
    sim.organisms[idx].belongings.set_wealth(2);
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    let mut forge = Building::new(
        100,
        BuildingKind::Forge,
        x + 1,
        y,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    forge.condition = 1.0;
    sim.settlements.buildings_mut().push(forge);
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    assert!(try_apply(&mut sim, idx, 1202, x, y, &spatial).is_some());
    assert_eq!(sim.organisms[idx].belongings.stone(), 1);
    assert_eq!(sim.organisms[idx].belongings.wealth(), 1);

    sim.organisms[idx]
        .belongings
        .set_specialty(Some("weaver".to_string()));
    assert!(try_apply(&mut sim, idx, 1202, x, y, &spatial).is_none());
    assert_eq!(sim.organisms[idx].belongings.stone(), 1);
    assert_eq!(sim.organisms[idx].belongings.wealth(), 1);
}

#[test]
fn successful_experiments_record_recent_research_but_generic_study_does_not() {
    let mut sim = Simulation::new(18);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tick_count = 777;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Classical);
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("scholar".to_string()));
    sim.organisms[idx].knowledge.set_literacy(0.4);
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("mathematics".to_string());
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    sim.grid.set(x + 2, y, Tile::Water);
    let mut lab = Building::new(
        101,
        BuildingKind::ResearchLab,
        x + 1,
        y,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    lab.condition = 1.0;
    sim.settlements.buildings_mut().push(lab);
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    assert!(actions_for(&sim, idx).contains(&67));
    assert!(try_apply(&mut sim, idx, 67, x, y, &spatial).is_some());
    assert_eq!(sim.organisms[idx].knowledge.last_experiment_tick(), 777);

    sim.tick_count = 888;
    assert!(try_apply(&mut sim, idx, 66, x, y, &spatial).is_some());
    assert_eq!(sim.organisms[idx].knowledge.last_experiment_tick(), 777);
}

#[test]
fn advanced_buildings_revalidate_era_training_knowledge_and_materials() {
    let mut sim = Simulation::new(0xB011D);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Classical);
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx].knowledge.set_literacy(0.8);
    sim.organisms[idx].belongings.set_wood(10);
    sim.organisms[idx].belongings.set_stone(10);
    sim.organisms[idx].knowledge.discoveries_mut().extend(
        [
            "engineering",
            "irrigation",
            "barter",
            "writing",
            "chronicle",
            "astronomy",
            "mathematics",
        ]
        .into_iter()
        .map(str::to_string),
    );
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    sim.organisms[idx].home_x = x as f32;
    sim.organisms[idx].home_y = y as f32;
    sim.organisms[1].lineage_id = sim.organisms[idx].lineage_id;
    sim.organisms[1].x = x as f32 + 1.0;
    sim.organisms[1].y = y as f32;
    sim.grid.set(x, y, Tile::Grass);
    sim.grid.set(x + 1, y, Tile::Rock);
    sim.grid.set(x, y + 1, Tile::Water);

    for (action, specialty) in [
        (167, "engineer"),
        (172, "merchant"),
        (174, "scholar"),
        (175, "scholar"),
    ] {
        sim.organisms[idx]
            .belongings
            .set_specialty(Some(specialty.to_string()));
        assert!(
            actions_for(&sim, idx).contains(&action),
            "qualified specialist should receive action {action}"
        );
        sim.organisms[idx].belongings.set_specialty(None);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        assert!(
            try_apply(&mut sim, idx, action, x, y, &spatial).is_none(),
            "action {action} must revalidate profession at apply time"
        );
    }
}

#[test]
fn bridge_action_requires_the_exact_buildable_crossing_it_will_use() {
    let mut sim = Simulation::new(0xB21D_6E51);
    sim.settlements.buildings_mut().clear();
    sim.organisms.truncate(1);
    let idx = 0;
    let (x, y) = (120, 120);
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Classical);
    let bridge_cost = BuildingKind::Bridge.construction_cost();
    let builder = &mut sim.organisms[idx];
    builder.x = x as f32;
    builder.y = y as f32;
    builder.age = builder.max_age / 2;
    builder.energy = 1.0;
    builder.health = 1.0;
    builder.belongings.set_specialty(Some("engineer".into()));
    builder.knowledge.discoveries_mut().insert("engineering".into());
    builder.knowledge.discoveries_mut().insert("masonry".into());
    builder
        .belongings
        .set_wood(u8::try_from(bridge_cost.wood).expect("bridge wood cost fits inventory"));
    builder
        .belongings
        .set_stone(u8::try_from(bridge_cost.stone).expect("bridge stone cost fits inventory"));
    builder.belongings.set_wealth(bridge_cost.wealth);
    for tile_y in y - 3..=y + 3 {
        for tile_x in x - 3..=x + 7 {
            sim.grid.set(tile_x, tile_y, Tile::Grass);
        }
    }

    // Nearby water alone is insufficient: the action creates its project
    // at the actor's exact tile and the bridge footprint extends east.
    sim.grid.set(x, y - 1, Tile::Water);
    assert!(!actions_for(&sim, idx).contains(&41));

    // A dry anchor, water channel, and dry far anchor match the canonical
    // construction validator, so availability and application now agree.
    sim.grid.set(x, y - 1, Tile::Grass);
    sim.grid.set(x + 1, y, Tile::Water);
    sim.grid.set(x + 2, y, Tile::Water);
    assert!(bridge_cost.stone > 0);
    sim.organisms[idx]
        .belongings
        .set_stone(u8::try_from(bridge_cost.stone - 1).expect("bridge stone cost fits inventory"));
    assert!(!actions_for(&sim, idx).contains(&41));
    sim.organisms[idx]
        .belongings
        .set_stone(u8::try_from(bridge_cost.stone).expect("bridge stone cost fits inventory"));
    assert!(actions_for(&sim, idx).contains(&41));
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 41, x, y, &spatial).is_some_and(|reward| reward > 0.0));
    assert!(sim
        .settlements
        .buildings()
        .iter()
        .any(|building| building.kind == BuildingKind::Bridge && !building.is_complete()));
}

#[test]
fn immediate_infrastructure_commits_its_declared_resource_once() {
    let mut sim = Simulation::new(0xAC71_0042);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Iron);
    let builder = &mut sim.organisms[idx];
    builder.age = builder.max_age / 2;
    builder.belongings.set_specialty(Some("builder".into()));
    builder.knowledge.discoveries_mut().insert("road_building".into());
    builder.knowledge.discoveries_mut().insert("wheel".into());
    builder.belongings.set_stone(1);
    let (x, y) = (builder.x as i32, builder.y as i32);
    sim.grid.set(x, y, Tile::Grass);

    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 42, x, y, &spatial).is_some_and(|reward| reward > 0.0));
    assert_eq!(sim.organisms[idx].belongings.stone(), 0);

    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 42, x, y, &spatial).is_none());
    assert_eq!(sim.organisms[idx].belongings.stone(), 0);
}

#[test]
fn greenhouse_and_siege_require_their_exact_semantic_context_at_apply_time() {
    let mut sim = Simulation::new(0x51E6E);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Medieval);
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx].belongings.set_wood(3);
    sim.organisms[idx].belongings.set_stone(3);
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("farmer".to_string()));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .extend(["agriculture", "irrigation"].into_iter().map(str::to_string));
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    sim.grid.set(x, y, Tile::Grass);
    sim.grid.set(x + 1, y, Tile::Rock);

    assert!(actions_for(&sim, idx).contains(&353));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .remove("irrigation");
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 353, x, y, &spatial).is_none());

    sim.organisms[idx]
        .belongings
        .set_specialty(Some("engineer".to_string()));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .extend(["engineering", "ironworking"].into_iter().map(str::to_string));
    let mut barracks = Building::new(
        501,
        BuildingKind::Barracks,
        x + 1,
        y + 1,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    barracks.condition = 1.0;
    sim.settlements.buildings_mut().push(barracks);
    assert!(actions_for(&sim, idx).contains(&438));

    sim.settlements.buildings_mut()[0].decorative = true;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 438, x, y, &spatial).is_none());
}

#[test]
fn base_communication_revalidates_era_knowledge_profession_and_workspace() {
    let mut sim = Simulation::new(19);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("scholar".to_string()));
    sim.organisms[idx].knowledge.set_literacy(0.8);
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .extend(["writing".to_string(), "mathematics".to_string()]);
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    assert!(try_apply(&mut sim, idx, 418, x, y, &spatial).is_none());
    sim.tribes.enter_era(lineage.to_string().into(), Era::Classical);
    assert!(try_apply(&mut sim, idx, 418, x, y, &spatial).is_none());

    let mut library = Building::new(
        101,
        BuildingKind::Library,
        x + 1,
        y,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    library.condition = 1.0;
    sim.settlements.buildings_mut().push(library);
    assert!(try_apply(&mut sim, idx, 418, x, y, &spatial).is_some());
    assert!(sim.organisms[idx].knowledge.discoveries().contains("secret_code"));
}

#[test]
fn formal_science_requires_an_operational_research_workspace_at_apply_time() {
    let mut sim = Simulation::new(20);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Renaissance);
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("scholar".to_string()));
    sim.organisms[idx].knowledge.set_literacy(0.8);
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("mathematics".to_string());
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    assert!(!actions_for(&sim, idx).contains(&421));
    let mut lab = Building::new(
        102,
        BuildingKind::ResearchLab,
        x + 1,
        y,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    lab.condition = 1.0;
    sim.settlements.buildings_mut().push(lab);
    assert!(actions_for(&sim, idx).contains(&421));

    sim.settlements.buildings_mut()[0].decorative = true;
    assert!(try_apply(&mut sim, idx, 421, x, y, &spatial).is_none());
}

#[test]
fn butchery_consumes_one_carried_food_for_each_successful_output() {
    let mut sim = Simulation::new(21);
    let idx = 0;
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Medieval);
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("hunter".to_string()));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("hunting".to_string());
    sim.organisms[idx].belongings.set_food(1);
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    let mut butcher = Building::new(
        103,
        BuildingKind::Butcher,
        x + 1,
        y,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    butcher.condition = 1.0;
    sim.settlements.buildings_mut().push(butcher);

    let selected_tick = (0..50)
        .find_map(|phase| {
            sim.tick_count = phase * 30;
            actions_for(&sim, idx).contains(&5866).then_some(sim.tick_count)
        })
        .expect("rotating butchery family should eventually include package_roasts");
    sim.tick_count = selected_tick;
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    assert!(try_apply(&mut sim, idx, 5866, x, y, &spatial).is_some());
    assert_eq!(sim.organisms[idx].belongings.food(), 0);
    assert_eq!(sim.organisms[idx].belongings.tools().get("roasts"), Some(&1));

    sim.organisms[idx].belongings.set_food(1);
    sim.organisms[idx]
        .belongings
        .tools_mut()
        .insert("roasts".to_string(), butchery::OUTPUT_CAP);
    assert!(!actions_for(&sim, idx).contains(&5866));
    assert!(eligible_band_for_action(&sim, idx, 5866, x, y, &spatial).is_none());
    assert!(try_apply(&mut sim, idx, 5866, x, y, &spatial).is_none());
    assert_eq!(sim.organisms[idx].belongings.food(), 1);
    assert_eq!(
        sim.organisms[idx].belongings.tools().get("roasts"),
        Some(&butchery::OUTPUT_CAP)
    );
}

#[test]
fn school_and_academy_require_a_hut_and_their_exact_kin_counts() {
    let mut sim = Simulation::new(22);
    let idx = 0;
    assert!(sim.organisms.len() >= 4);
    move_other_organisms_far_away(&mut sim, idx);
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Renaissance);
    sim.organisms[idx].x = 100.0;
    sim.organisms[idx].y = 100.0;
    sim.organisms[idx].age = sim.organisms[idx].max_age.saturating_mul(4) / 5;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("scholar".to_string()));
    sim.organisms[idx].knowledge.set_literacy(0.8);
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .extend(["writing".to_string(), "philosophy".to_string()]);
    sim.grid.set(100, 100, Tile::Hut);

    for (neighbor, x) in [(1, 101.0), (2, 102.0)] {
        sim.organisms[neighbor].alive = true;
        sim.organisms[neighbor].lineage_id.clone_from(&lineage);
        sim.organisms[neighbor].x = x;
        sim.organisms[neighbor].y = 100.0;
    }
    let two_kin = actions_for(&sim, idx);
    assert!(two_kin.contains(&501));
    assert!(!two_kin.contains(&510));

    sim.organisms[3].alive = true;
    sim.organisms[3].lineage_id.clone_from(&lineage);
    sim.organisms[3].x = 103.0;
    sim.organisms[3].y = 100.0;
    let three_kin = actions_for(&sim, idx);
    assert!(three_kin.contains(&501));
    assert!(three_kin.contains(&510));

    sim.grid.set(100, 100, Tile::Grass);
    let no_hut = actions_for(&sim, idx);
    assert!(!no_hut.contains(&501));
    assert!(!no_hut.contains(&510));
}

#[test]
fn interfaith_needs_both_groups_and_teach_language_needs_a_stranger() {
    let mut sim = Simulation::new(23);
    let idx = 0;
    assert!(sim.organisms.len() >= 3);
    move_other_organisms_far_away(&mut sim, idx);
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Classical);
    sim.organisms[idx].x = 100.0;
    sim.organisms[idx].y = 100.0;
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("priest".to_string()));
    sim.organisms[idx].knowledge.set_literacy(0.8);
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("ritual".to_string());

    sim.organisms[1].alive = true;
    sim.organisms[1].lineage_id.clone_from(&lineage);
    sim.organisms[1].x = 101.0;
    sim.organisms[1].y = 100.0;
    sim.organisms[2].alive = true;
    sim.organisms[2].lineage_id = "visiting-lineage".to_string().into();
    sim.organisms[2].x = 102.0;
    sim.organisms[2].y = 100.0;

    let mut temple = Building::new(
        104,
        BuildingKind::Temple,
        99,
        100,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    temple.condition = 1.0;
    let mut school = Building::new(
        105,
        BuildingKind::School,
        100,
        101,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    school.condition = 1.0;
    sim.settlements.buildings_mut().extend([temple, school]);

    assert!(actions_for(&sim, idx).contains(&470));
    sim.organisms[1].x = 300.0;
    sim.organisms[1].y = 300.0;
    assert!(!actions_for(&sim, idx).contains(&470));

    sim.organisms[idx]
        .belongings
        .set_specialty(Some("scholar".to_string()));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("language".to_string());
    assert!(actions_for(&sim, idx).contains(&520));
    sim.organisms[2].x = 310.0;
    sim.organisms[2].y = 310.0;
    assert!(!actions_for(&sim, idx).contains(&520));
}

#[test]
fn a_teacher_chooses_to_teach_a_newcomer_of_their_own_tribe() {
    let mut sim = Simulation::new(23);
    move_other_organisms_far_away(&mut sim, 0);
    sim.tribes.enter_era("river".into(), Era::Classical);
    let teacher = &mut sim.organisms[0];
    teacher.lineage_id = "river".into();
    (teacher.x, teacher.y) = (100.0, 100.0);
    teacher.age = teacher.max_age / 2;
    teacher.belongings.set_specialty(Some("teacher".to_string()));
    teacher.knowledge.set_literacy(0.8);
    teacher.knowledge.discoveries_mut().insert("language".to_string());
    let pupil = &mut sim.organisms[1];
    pupil.alive = true;
    pupil.lineage_id = "river".into();
    (pupil.x, pupil.y) = (101.0, 100.0);
    let mut school = Building::new(
        105,
        BuildingKind::School,
        100,
        101,
        Some("river".to_string()),
        sim.tick_count,
    );
    school.condition = 1.0;
    sim.settlements.buildings_mut().push(school);
    assert!(
        !actions_for(&sim, 0).contains(&520),
        "everyone here already speaks the language"
    );

    sim.organisms[1].lineage_id = "hill".into();
    crate::sim::culture::tongues::join_people(&mut sim.organisms[1], "river".into());
    assert!(actions_for(&sim, 0).contains(&520));
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, 0, 520, 100, 100, &spatial).is_some_and(|reward| reward > 0.0));
    assert_eq!(sim.organisms[1].heritage.tongues().get("river"), Some(&0.25));
}

#[test]
fn religion_actions_filter_and_revalidate_canonical_membership_requirements() {
    let mut sim = Simulation::new(24);
    let idx = 0;
    assert!(sim.organisms.len() >= 3);
    move_other_organisms_far_away(&mut sim, idx);
    let lineage = sim.organisms[idx].lineage_id;
    sim.tribes.enter_era(lineage.to_string().into(), Era::Stone);
    sim.organisms[idx].alive = true;
    sim.organisms[idx].x = 100.0;
    sim.organisms[idx].y = 100.0;
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    sim.organisms[idx].office.serve_as_elder(true);
    sim.organisms[idx]
        .belongings
        .set_specialty(Some("priest".to_string()));
    sim.organisms[idx]
        .knowledge
        .discoveries_mut()
        .insert("ritual".to_string());
    for (neighbor, x) in [(1, 101.0), (2, 102.0)] {
        sim.organisms[neighbor].alive = true;
        sim.organisms[neighbor].lineage_id.clone_from(&lineage);
        sim.organisms[neighbor].x = x;
        sim.organisms[neighbor].y = 100.0;
    }

    assert!(actions_for(&sim, idx).contains(&456));
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 456, 100, 100, &spatial).is_some());
    assert_eq!(sim.culture.religions().len(), 1);

    assert!(!actions_for(&sim, idx).contains(&456));
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 456, 100, 100, &spatial).is_none());

    sim.organisms[3].alive = true;
    sim.organisms[3].lineage_id = "foreign-faith-lineage".to_string().into();
    sim.organisms[3].x = 103.0;
    sim.organisms[3].y = 100.0;
    let mut temple = Building::new(
        999,
        BuildingKind::Temple,
        100,
        100,
        Some(lineage.to_string()),
        sim.tick_count,
    );
    temple.condition = 1.0;
    sim.settlements.buildings_mut().push(temple);
    assert!(actions_for(&sim, idx).contains(&458));

    sim.organisms[idx]
        .heritage
        .follow(Some("dangling-religion".to_string()));
    assert!(!actions_for(&sim, idx).contains(&458));
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 458, 100, 100, &spatial).is_none());

    sim.culture.reset_faiths();
    sim.organisms[idx].office.serve_as_elder(false);
    assert!(!actions_for(&sim, idx).contains(&456));
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    assert!(try_apply(&mut sim, idx, 456, 100, 100, &spatial).is_none());
}

#[test]
fn established_route_dispatches_tool_cargo_without_a_foreign_visitor() {
    let mut sim = Simulation::new(25);
    sim.organisms.truncate(2);
    for (index, organism) in sim.organisms.iter_mut().enumerate() {
        organism.alive = true;
        organism.lineage_id = if index == 0 { "river" } else { "hill" }.into();
        organism.x = if index == 0 { 100.0 } else { 220.0 };
        organism.y = if index == 0 { 100.0 } else { 160.0 };
        organism.home_x = organism.x;
        organism.home_y = organism.y;
        organism.age = organism.max_age / 2;
        organism.belongings.set_food(0);
        organism.belongings.set_water(0);
        organism.belongings.set_wood(0);
        organism.belongings.set_stone(0);
        organism.belongings.tools_mut().clear();
    }
    sim.organisms[0].belongings.set_specialty(Some("merchant".into()));
    sim.organisms[0]
        .knowledge
        .discoveries_mut()
        .insert("currency".into());
    sim.organisms[0].belongings.tools_mut().insert("cloth".into(), 2);
    sim.tribes.enter_era("river".into(), Era::Iron);
    sim.tribes.enter_era("hill".into(), Era::Iron);

    let mut market = Building::new(
        1,
        BuildingKind::MarketStall,
        100,
        100,
        Some("river".into()),
        sim.tick_count,
    );
    market.condition = 1.0;
    let mut river_hut = Building::new(
        2,
        BuildingKind::Hut,
        101,
        100,
        Some("river".into()),
        sim.tick_count,
    );
    river_hut.condition = 1.0;
    let mut hill_hut = Building::new(
        3,
        BuildingKind::Hut,
        220,
        160,
        Some("hill".into()),
        sim.tick_count,
    );
    hill_hut.condition = 1.0;
    sim.settlements
        .buildings_mut()
        .extend([market, river_hut, hill_hut]);

    assert!(crate::sim::adapters::economy::establish_route(&mut sim, 0, 1));
    assert!(actions_for(&sim, 0).contains(&288));

    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let reward = try_apply(&mut sim, 0, 288, 100, 100, &spatial);
    assert!(reward.is_some_and(|reward| reward > 0.0));
    assert_eq!(sim.organisms[0].belongings.tools().get("cloth"), None);
    assert_eq!(sim.economy.caravans().len(), 1);
    assert_eq!(sim.economy.caravans()[0].cargo, "cloth");
    assert_eq!(sim.economy.caravans()[0].amount, 2);
}

/// A practised healer restores more health with the same remedy than a novice.
#[test]
fn a_practised_healer_restores_more_health_with_the_same_remedy() {
    let restored = |level: f32| {
        let mut sim = Simulation::new(17);
        let idx = 0;
        let lineage = sim.organisms[idx].lineage_id;
        let (x, y) = (sim.organisms[idx].x, sim.organisms[idx].y);
        let patient = (1..sim.organisms.len())
            .find(|&i| sim.organisms[i].alive)
            .expect("a second person");
        for i in [idx, patient] {
            let o = &mut sim.organisms[i];
            o.alive = true;
            o.age = o.max_age / 2;
            o.lineage_id = lineage;
        }
        sim.organisms[patient].x = x + 1.0;
        sim.organisms[patient].y = y;
        sim.organisms[patient].health = 0.5;
        sim.organisms[idx].belongings.set_food(3);
        sim.organisms[idx]
            .skills
            .set(crate::organism::skills::Skill::Healing, level);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let applied = try_apply(&mut sim, idx, 246, x as i32, y as i32, &spatial);
        assert!(applied.is_some_and(|r| r > 0.0), "tending did not happen");
        sim.organisms[patient].health - 0.5
    };
    let novice = restored(0.0);
    let master = restored(1.0);
    assert!(novice > 0.0);
    assert!(
        (master - novice * 1.5).abs() < 1e-4,
        "novice {novice}, master {master}"
    );
}

/// Care that heals nobody is not healing practice.
#[test]
fn care_that_heals_nobody_teaches_no_healing() {
    let mut sim = Simulation::new(17);
    let idx = 0;
    sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    for action in 1320..=1369 {
        let _ = try_apply(&mut sim, idx, action, x, y, &spatial);
        for o in sim.organisms.iter_mut() {
            o.health = 1.0;
        }
    }
    assert_eq!(
        sim.organisms[idx]
            .skills
            .level(crate::organism::skills::Skill::Healing),
        0.0,
        "healing learned from care that healed nobody"
    );
}

#[test]
fn a_pack_heavy_with_stone_and_food_still_takes_wood() {
    let mut sim = Simulation::new(21);
    let idx = 0;
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    sim.grid.set(x, y, Tile::Grass);
    sim.organisms[idx].belongings.set_wood(0);
    sim.organisms[idx].belongings.set_stone(60);
    sim.organisms[idx].belongings.set_food(40);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    for _ in 0..40 {
        try_apply(&mut sim, idx, 27, x, y, &spatial);
    }
    assert!(sim.organisms[idx].belongings.wood() > 0, "wood was never felled");

    let full = sim.organisms[idx].carry_max() as u8;
    sim.organisms[idx].belongings.set_wood(full);
    for _ in 0..40 {
        try_apply(&mut sim, idx, 27, x, y, &spatial);
    }
    assert_eq!(
        sim.organisms[idx].belongings.wood(),
        full,
        "wood was felled into a full pack"
    );
}

#[test]
fn a_heavy_pack_still_has_room_for_a_canteen() {
    use crate::organism::organism::Carried;
    let mut sim = Simulation::new(21);
    let o = &mut sim.organisms[0];
    o.belongings.set_water(0);
    o.belongings.set_stone(60);
    o.belongings.set_food(40);
    o.belongings.set_wood(9);
    assert_eq!(o.room_for(Carried::Water), o.carry_max());
    o.belongings.set_water(o.carry_max() as u8);
    assert_eq!(o.room_for(Carried::Water), 0);
}
