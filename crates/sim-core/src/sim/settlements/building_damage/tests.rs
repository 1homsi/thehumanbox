use super::*;
use crate::sim::simulation::Simulation;

/// Buildings stand on dry ground; standing water on a footprint is
/// flooding.
fn dry_footprint(sim: &mut Simulation, building: &Building) {
    let (w, h) = building.footprint();
    for ty in building.y..building.y + i32::from(h) {
        for tx in building.x..building.x + i32::from(w) {
            if matches!(sim.grid.get(tx, ty), Tile::Water | Tile::Flooded) {
                sim.grid.set(tx, ty, Tile::Grass);
            }
        }
    }
}

fn completed_house(sim: &mut Simulation, x: i32, y: i32) -> usize {
    let lineage = sim.organisms[0].lineage_id;
    let mut building = Building::new(900, BuildingKind::House, x, y, Some(lineage.to_string()), 1);
    building.condition = 1.0;
    dry_footprint(sim, &building);
    sim.settlements.buildings.push(building);
    sim.settlements.buildings.len() - 1
}

fn completed_building(sim: &mut Simulation, id: u32, kind: BuildingKind, x: i32, y: i32) -> usize {
    let lineage = sim.organisms[0].lineage_id;
    let mut building = Building::new(id, kind, x, y, Some(lineage.to_string()), 1);
    building.condition = 1.0;
    dry_footprint(sim, &building);
    sim.settlements.buildings.push(building);
    sim.settlements.buildings.len() - 1
}

fn prepare_worker(sim: &mut Simulation, x: i32, y: i32) {
    let worker = &mut sim.organisms[0];
    worker.alive = true;
    worker.age = worker.max_age / 2;
    worker.energy = 1.0;
    worker.health = 1.0;
    worker.x = x as f32;
    worker.y = y as f32;
}

#[test]
fn unmaintained_houses_age_into_ruins_and_stone_wonders_last_longer() {
    let mut sim = Simulation::new(701);
    sim.settlements.buildings.clear();
    sim.organisms.clear();
    sim.nature.weather_mut().kind = 0;
    for (id, kind, x) in [(1, BuildingKind::House, 30), (2, BuildingKind::Castle, 40)] {
        let mut b = Building::new(id, kind, x, 30, None, 0);
        b.condition = 1.0;
        let (w, h) = b.footprint();
        for y in 30..30 + i32::from(h) {
            for xx in x..x + i32::from(w) {
                sim.grid.set(xx, y, Tile::Grass);
            }
        }
        sim.settlements.buildings.push(b);
    }
    // Drive just the once-daily lifecycle, not millions of unrelated AI ticks.
    for day in 1..=201 * crate::sim::settlements::building_damage::exposure::BUILDING_WEAR_DAYS_PER_YEAR {
        sim.tick_count = day * crate::sim::cosmos::DAY_LENGTH;
        tick_building_damage(&mut sim);
    }
    assert!(sim.settlements.buildings[0].is_ruined());
    assert!(!sim.settlements.buildings[1].is_ruined());
    assert!(sim.settlements.buildings[1].damage_fraction() > 0.3);
}

#[test]
fn a_new_lineage_can_pay_to_reclaim_an_abandoned_ruin() {
    let mut sim = Simulation::new(702);
    sim.settlements.buildings.clear();
    let i = completed_house(&mut sim, 30, 30);
    sim.settlements.buildings[i].owner_lineage = Some("extinct-lineage".into());
    sim.settlements.buildings[i].damage = 1.0;
    sim.settlements.buildings[i].ruined_at_tick = Some(1);
    prepare_worker(&mut sim, 30, 30);
    sim.organisms[0].belongings.set_wood(100);
    sim.organisms[0].belongings.set_stone(100);
    sim.organisms[0].belongings.set_wealth(100);
    sim.tick_count = 10;
    apply_repairs(&mut sim, &HashSet::default());
    assert_eq!(
        sim.settlements.buildings[i].owner_lineage.as_deref(),
        Some(sim.organisms[0].lineage_id.as_str())
    );
    assert!(sim.settlements.buildings[i].damage < 1.0);
    assert!(sim.settlements.buildings[i].is_ruined());
    for _ in 0..repair_plan(BuildingKind::House).total_units() {
        sim.tick_count += REPAIR_TICK_INTERVAL;
        apply_repairs(&mut sim, &HashSet::default());
    }
    assert!(sim.settlements.buildings[i].is_operational());
    assert_eq!(
        (sim.settlements.buildings[i].x, sim.settlements.buildings[i].y),
        (30, 30)
    );
}

#[test]
fn active_fire_damages_and_eventually_ruins_a_building() {
    let mut sim = Simulation::new(77);
    sim.settlements.buildings.clear();
    let index = completed_house(&mut sim, 120, 120);
    sim.grid.set(120, 120, Tile::Fire);
    *sim.grid.fire_intensity_mut(120, 120) = 1.0;

    for step in 1..=40 {
        sim.tick_count = step * DAMAGE_TICK_INTERVAL;
        tick_building_damage(&mut sim);
    }

    assert!(sim.settlements.buildings[index].is_ruined());
    assert!(!sim.settlements.buildings[index].is_operational());
    assert_eq!(
        sim.events
            .iter()
            .filter(|event| event.etype == "building_ruined")
            .count(),
        1,
        "a persistent hazard must not repeat the ruin event"
    );
}

#[test]
fn only_active_hazards_on_the_footprint_damage_supported_buildings() {
    let mut sim = Simulation::new(771);
    sim.settlements.buildings.clear();
    let adjacent = completed_house(&mut sim, 100, 100);
    let campfire = completed_house(&mut sim, 110, 100);
    let bridge = completed_building(&mut sim, 901, BuildingKind::Bridge, 120, 100);
    let well = completed_building(&mut sim, 902, BuildingKind::Well, 130, 100);
    let decorative = completed_house(&mut sim, 140, 100);
    sim.settlements.buildings[decorative].decorative = true;
    let incomplete = completed_house(&mut sim, 150, 100);
    sim.settlements.buildings[incomplete].condition = 0.5;

    sim.grid.set(99, 100, Tile::Fire);
    *sim.grid.fire_intensity_mut(99, 100) = 1.0;
    sim.grid.set(110, 100, Tile::Campfire);
    for x in [120, 130, 140, 150] {
        sim.grid.set(x, 100, Tile::Fire);
        *sim.grid.fire_intensity_mut(x, 100) = 1.0;
    }
    sim.tick_count = DAMAGE_TICK_INTERVAL;
    tick_building_damage(&mut sim);

    for index in [adjacent, campfire, bridge, well, decorative, incomplete] {
        assert_eq!(
            sim.settlements.buildings[index].damage_fraction(),
            0.0,
            "{} should not have taken structural damage",
            sim.settlements.buildings[index].kind.name()
        );
    }
}

#[test]
fn an_operational_fire_station_reduces_same_lineage_fire_damage() {
    let mut sim = Simulation::new(772);
    sim.settlements.buildings.clear();
    let house = completed_house(&mut sim, 120, 120);
    completed_building(&mut sim, 902, BuildingKind::FireStation, 110, 120);
    sim.grid.set(120, 120, Tile::Fire);
    *sim.grid.fire_intensity_mut(120, 120) = 1.0;
    sim.tick_count = DAMAGE_TICK_INTERVAL;

    tick_building_damage(&mut sim);

    assert!((sim.settlements.buildings[house].damage_fraction() - 0.0105).abs() < 0.000_01);
}

#[test]
fn flood_storm_and_active_battles_leave_distinct_damage() {
    use crate::sim::war::warfare::{Battle, BattleScale};

    let mut sim = Simulation::new(773);
    sim.settlements.buildings.clear();
    let flooded = completed_building(&mut sim, 903, BuildingKind::House, 180, 120);
    let stormed = completed_building(&mut sim, 900, BuildingKind::House, 200, 120);
    let besieged = completed_building(&mut sim, 905, BuildingKind::House, 220, 120);
    sim.grid.set(180, 120, Tile::Flooded);
    sim.nature.weather_mut().kind = 2;
    sim.nature.weather_mut().start_tick = 0;
    sim.nature.weather_mut().duration = 1_000;
    sim.nature.weather_mut().intensity = 1.0;
    sim.war.mobilize(vec![Battle {
        id: "damage-test".into(),
        attackers: vec!["attackers".into()],
        defenders: vec!["defenders".into()],
        attacker_orgs: Vec::new(),
        defender_orgs: Vec::new(),
        scale: BattleScale::Siege,
        location: (220, 120),
        started_tick: 1,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 10,
        initial_d: 10,
    }]);
    // Building 900's deterministic storm lane is active on step 12.
    sim.tick_count = 60;

    tick_building_damage(&mut sim);

    assert!(sim.settlements.buildings[flooded].damage_fraction() >= 0.004);
    assert!(sim.settlements.buildings[stormed].damage_fraction() > 0.0);
    assert!(
        (sim.settlements.buildings[besieged].damage_fraction()
            - battle_damage(crate::sim::settlements::ports::Fight::Siege))
        .abs()
            < 0.000_01
    );
}

#[test]
fn wear_below_a_drawn_damage_step_does_not_resend_the_buildings() {
    let mut sim = Simulation::new(773);
    sim.settlements.buildings.clear();
    let stormed = completed_building(&mut sim, 900, BuildingKind::House, 200, 120);
    sim.nature.weather_mut().kind = 2;
    sim.nature.weather_mut().start_tick = 0;
    sim.nature.weather_mut().duration = 1_000;
    sim.nature.weather_mut().intensity = 1.0;
    // Building 900's deterministic storm lane runs at full intensity on
    // step 23 (tick 115), so each call chips exactly 0.006 off it.
    sim.tick_count = 115;

    // Two chips inside one of the renderer's 32 damage steps (0.196 is
    // step 6, 0.202 rounds back to step 6) draw the same, so the frames
    // keep the last buildings section.
    sim.settlements.buildings[stormed].damage = 0.196;
    let revision = sim.settlements.building_state_revision;
    tick_building_damage(&mut sim);
    let worn = sim.settlements.buildings[stormed].damage_fraction();
    assert!(
        worn > 0.196 && worn < 0.2021,
        "the storm chipped the house: {worn}"
    );
    assert_eq!(
        sim.settlements.building_state_revision, revision,
        "0.196 -> {worn} still draws step 6"
    );

    // The next chip carries it over a step (0.323 -> 0.329 crosses 10.5/32),
    // and that is news the next frame has to carry.
    sim.settlements.buildings[stormed].damage = 0.323;
    tick_building_damage(&mut sim);
    assert!(sim.settlements.buildings[stormed].damage_fraction() > 0.329);
    assert_eq!(sim.settlements.building_state_revision, revision.wrapping_add(1));
}

#[test]
fn public_repairs_pay_for_work_and_preserve_the_reserve() {
    use crate::sim::tribes::government::{Government, GovernmentKind};
    let mut sim = Simulation::new(703);
    sim.settlements.buildings.clear();
    sim.organisms.truncate(1);
    let index = completed_house(&mut sim, 130, 130);
    sim.settlements.buildings[index].damage = 0.8;
    prepare_worker(&mut sim, 129, 130);
    let o = &mut sim.organisms[0];
    o.belongings.set_specialty(None);
    o.aspiration.clear();
    o.sickness.set_infection(0.);
    o.belongings.set_wealth(0);
    o.belongings.set_wood(0);
    o.belongings.set_stone(0);
    let id = o.lineage_id.to_string();
    let mut gov = Government::new(id.clone(), GovernmentKind::Republic, 1);
    gov.treasury = 6;
    sim.tribes.establish(id.clone(), gov);
    sim.economy.market_mut(&id).recession = true;
    apply_repairs(&mut sim, &HashSet::default());
    assert_eq!(sim.tribes.governments()[&id].treasury, 6);
    sim.organisms[0].belongings.set_wood(10);
    sim.organisms[0].belongings.set_stone(10);
    apply_repairs(&mut sim, &HashSet::default());
    assert!(sim.settlements.buildings[index].damage < 0.8);
    assert_eq!(sim.organisms[0].belongings.wealth(), 1);
    apply_repairs(&mut sim, &HashSet::default());
    assert_eq!(sim.tribes.governments()[&id].treasury, 5);
}

#[test]
fn crews_wait_for_a_safe_approach_then_use_an_open_factory_side() {
    let mut sim = Simulation::new(703);
    sim.settlements.buildings.clear();
    sim.organisms.truncate(1);
    let i = completed_building(&mut sim, 901, BuildingKind::Factory, 130, 130);
    sim.settlements.buildings[i].damage = 0.5;
    let (w, h) = sim.settlements.buildings[i].footprint();
    let right = 130 + i32::from(w);
    let bottom = 130 + i32::from(h);
    for y in 130..bottom {
        sim.grid.set(129, y, Tile::Fire);
        sim.grid.set(right, y, Tile::Water);
    }
    for x in 130..right {
        sim.grid.set(x, 129, Tile::Flooded);
        sim.grid.set(x, bottom, Tile::Rock);
    }
    prepare_worker(&mut sim, 120, 130);
    sim.organisms[0].belongings.set_wood(50);
    sim.organisms[0].belongings.set_stone(50);
    sim.organisms[0].belongings.set_wealth(50);
    sim.tick_count = REPAIR_TICK_OFFSET;
    apply_repairs(&mut sim, &HashSet::default());
    assert!(sim.organisms[0].journey.is_none());
    assert!(w > 1);
    sim.grid.set(right - 1, bottom, Tile::Grass);
    apply_repairs(&mut sim, &HashSet::default());
    let worker = &sim.organisms[0];
    assert_eq!(worker.journey.as_ref().unwrap().target, (right - 1, bottom));
    assert_eq!(
        (
            worker.belongings.wood(),
            worker.belongings.stone(),
            worker.belongings.wealth()
        ),
        (50, 50, 50)
    );
    assert_eq!(sim.settlements.buildings[i].damage, 0.5);
}

#[test]
fn repair_crews_travel_before_spending_materials() {
    let mut sim = Simulation::new(703);
    sim.settlements.buildings.clear();
    sim.organisms.truncate(1);
    let index = completed_house(&mut sim, 130, 130);
    sim.settlements.buildings[index].damage = 0.5;
    prepare_worker(&mut sim, 120, 130);
    sim.organisms[0].belongings.set_wood(100);
    sim.organisms[0].belongings.set_stone(100);
    sim.organisms[0].belongings.set_wealth(100);
    sim.grid.set(129, 130, Tile::Grass);
    sim.tick_count = REPAIR_TICK_OFFSET;
    apply_repairs(&mut sim, &HashSet::default());
    assert_eq!(sim.settlements.buildings[index].damage_fraction(), 0.5);
    assert_eq!(sim.organisms[0].belongings.wood(), 100);
    assert_eq!(sim.organisms[0].belongings.stone(), 100);
    assert_eq!(sim.organisms[0].belongings.wealth(), 100);
    assert!(sim.organisms[0].journey.is_some());
    assert!(sim.organisms[0].thought.contains("going to repair"));
    prepare_worker(&mut sim, 129, 130);
    apply_repairs(&mut sim, &HashSet::default());
    assert!(sim.settlements.buildings[index].damage_fraction() < 0.5);
    assert!(sim.organisms[0].thought.contains("repairing"));
}

#[test]
fn repairs_require_a_nearby_worker_and_real_materials() {
    let mut sim = Simulation::new(78);
    sim.settlements.buildings.clear();
    let index = completed_house(&mut sim, 130, 130);
    sim.settlements.buildings[index].damage = 0.5;
    prepare_worker(&mut sim, 130, 130);
    sim.tick_count = REPAIR_TICK_OFFSET;

    tick_building_damage(&mut sim);
    assert_eq!(sim.settlements.buildings[index].damage_fraction(), 0.5);

    let plan = repair_plan(BuildingKind::House);
    let unit = plan
        .next_unit(sim.settlements.buildings[index].damage_fraction())
        .unwrap();
    match unit {
        RepairUnit::Wood => {
            sim.organisms[0].belongings.set_wood(1);
            sim.organisms[0].belongings.set_stone(0);
            sim.organisms[0].belongings.set_wealth(0);
        }
        RepairUnit::Stone => {
            sim.organisms[0].belongings.set_wood(0);
            sim.organisms[0].belongings.set_stone(1);
            sim.organisms[0].belongings.set_wealth(0);
        }
        RepairUnit::Wealth => {
            sim.organisms[0].belongings.set_wood(0);
            sim.organisms[0].belongings.set_stone(0);
            sim.organisms[0].belongings.set_wealth(1);
        }
    }
    sim.tick_count += REPAIR_TICK_INTERVAL;
    tick_building_damage(&mut sim);

    assert!(sim.settlements.buildings[index].damage_fraction() < 0.5);
    match unit {
        RepairUnit::Wood => assert_eq!(sim.organisms[0].belongings.wood(), 0),
        RepairUnit::Stone => assert_eq!(sim.organisms[0].belongings.stone(), 0),
        RepairUnit::Wealth => assert_eq!(sim.organisms[0].belongings.wealth(), 0),
    }
}

#[test]
fn repair_activity_expires_on_the_hot_wire_and_new_damage_cancels_it() {
    let mut sim = Simulation::new(781);
    sim.settlements.buildings.clear();
    let index = completed_house(&mut sim, 135, 135);
    sim.settlements.buildings[index].damage = 0.5;
    sim.settlements.buildings[index].last_damage_tick = Some(5);
    sim.settlements.buildings[index].last_repair_tick = Some(12);
    sim.tick_count = 50;
    assert!(sim.settlements.buildings[index].is_repairing_at(sim.tick_count));

    sim.tick_count = 55;
    let revision = sim.settlements.building_state_revision;
    tick_building_damage(&mut sim);
    assert!(!sim.settlements.buildings[index].is_repairing_at(sim.tick_count));
    assert_eq!(sim.settlements.building_state_revision, revision.wrapping_add(1));

    sim.settlements.buildings[index].last_damage_tick = Some(60);
    sim.settlements.buildings[index].last_repair_tick = Some(59);
    sim.tick_count = 60;
    assert!(
        !sim.settlements.buildings[index].is_repairing_at(sim.tick_count),
        "new hazard damage must override an older repair animation"
    );
}

#[test]
fn ruins_stay_closed_until_rebuilding_crosses_the_threshold() {
    let mut sim = Simulation::new(79);
    sim.settlements.buildings.clear();
    let index = completed_house(&mut sim, 140, 140);
    sim.settlements.buildings[index].damage = 1.0;
    sim.settlements.buildings[index].ruined_at_tick = Some(5);
    prepare_worker(&mut sim, 140, 140);
    let plan = repair_plan(BuildingKind::House);

    for step in 0..plan.total_units() {
        sim.organisms[0].belongings.set_wood(u8::MAX);
        sim.organisms[0].belongings.set_stone(u8::MAX);
        sim.organisms[0].belongings.set_wealth(100);
        sim.tick_count = u64::from(step) * REPAIR_TICK_INTERVAL + REPAIR_TICK_OFFSET;
        tick_building_damage(&mut sim);
        if sim.settlements.buildings[index].damage_fraction() > RUIN_REOPEN_DAMAGE {
            assert!(!sim.settlements.buildings[index].is_operational());
        }
    }

    assert!(!sim.settlements.buildings[index].is_ruined());
    assert!(sim.settlements.buildings[index].is_operational());
    assert!(sim.events.iter().any(|event| event.etype == "building_restored"));
}

#[test]
fn full_damage_without_a_timestamp_still_latches_as_a_ruin() {
    let mut sim = Simulation::new(80);
    sim.settlements.buildings.clear();
    let index = completed_building(&mut sim, 906, BuildingKind::Factory, 145, 145);
    sim.settlements.buildings[index].damage = 1.0;
    prepare_worker(&mut sim, 145, 145);
    sim.organisms[0].belongings.set_wood(u8::MAX);
    sim.organisms[0].belongings.set_stone(u8::MAX);
    sim.organisms[0].belongings.set_wealth(100);
    sim.tick_count = REPAIR_TICK_OFFSET;

    tick_building_damage(&mut sim);

    assert!(sim.settlements.buildings[index].damage_fraction() < 1.0);
    assert!(sim.settlements.buildings[index].ruined_at_tick.is_some());
    assert!(sim.settlements.buildings[index].is_ruined());
    assert!(!sim.settlements.buildings[index].is_operational());
}
