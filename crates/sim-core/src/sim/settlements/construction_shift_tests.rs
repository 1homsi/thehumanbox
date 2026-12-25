use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;

fn crew(n: usize) -> Simulation {
    let mut sim = Simulation::new(706);
    sim.settlements.buildings.clear();
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 30..60, 30..60);
    for i in 0..n {
        let mut o = crate::sim::simulation::civ_tick::tests::test_org(
            &format!("hand-{i}"),
            "Hand",
            "crew",
            40.0,
            40.0,
        );
        o.age = 10000;
        o.belongings.set_wood(60);
        o.belongings.set_stone(60);
        o.belongings.set_wealth(500);
        sim.organisms.push(o);
    }
    sim
}

#[test]
fn a_waiting_request_neither_occupies_land_nor_spends_materials() {
    let mut sim = crew(1);
    sim.settlements.buildings.push(Building::new(
        12,
        BuildingKind::House,
        40,
        40,
        Some("crew".into()),
        0,
    ));
    tick_building_progress(&mut sim);
    let wood = sim.organisms[0].belongings.wood();
    HANDS.set(Some(Hands::default()));
    let started = start_building_at_valid_site(&mut sim, "crew", BuildingKind::Hut, 46, 40);
    HANDS.set(None);
    assert!(!started);
    assert_eq!(sim.settlements.construction_queue.len(), 1);
    assert_eq!(sim.settlements.buildings.len(), 1);
    assert_eq!(sim.organisms[0].belongings.wood(), wood);
    sim.settlements.buildings[0].condition = 0.999;
    tick_building_progress(&mut sim);
    assert!(sim.settlements.buildings[0].is_complete());
    tick_building_progress(&mut sim);
    assert_eq!(sim.settlements.buildings.len(), 1);
    assert_eq!(sim.organisms[0].belongings.wood(), wood);
    sim.organisms[0].x = 46.0;
    tick_building_progress(&mut sim);
    assert!(sim.settlements.construction_queue.is_empty());
    assert_eq!(sim.settlements.buildings.len(), 2);
    assert!(sim.organisms[0].belongings.wood() < wood);
}

#[test]
fn two_sites_get_a_worker_each_and_stale_sites_return_materials_once() {
    let mut sim = crew(2);
    for (id, x) in [(1, 39), (2, 42)] {
        sim.settlements.buildings.push(Building::new(
            id,
            BuildingKind::House,
            x,
            40,
            Some("crew".into()),
            0,
        ));
    }
    tick_building_progress(&mut sim);
    assert!(sim.settlements.buildings.iter().all(|b| b.occupants.len() == 1));
    assert_ne!(
        sim.settlements.buildings[0].occupants,
        sim.settlements.buildings[1].occupants
    );
    let wood = sim.organisms[0].belongings.wood();
    sim.tick_count = 3 * BUILD_PASS_TICKS;
    sim.settlements.buildings[1].last_work_tick = Some(sim.tick_count);
    clear_abandoned_sites(&mut sim);
    assert_eq!(sim.settlements.buildings.len(), 1);
    assert_eq!(sim.settlements.buildings[0].id, 2);
    let returned = sim.organisms[0].belongings.wood() - wood;
    assert_eq!(returned, 1);
    assert_eq!(sim.organisms[0].belongings.stone(), 60);
    clear_abandoned_sites(&mut sim);
    assert_eq!(sim.organisms[0].belongings.wood(), wood + returned);
}
