use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::transport::transportation::Vehicle;
use crate::sim::tribes::eras::Era;
use crate::world::tiles::Tile;

/// A lake with a grass shore on its western edge, and forty people of one tribe on the shore at
/// (89, 100), a fisher among them.
fn coastal_sim() -> (Simulation, String) {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    for y in 90..=110 {
        for x in 90..=120 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    for y in 88..=112 {
        for x in 80..=89 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim.organisms.truncate(40);
    assert_eq!(sim.organisms.len(), 40, "the world starts with forty people");
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut() {
        o.lineage_id = lineage;
        o.alive = true;
        o.home_x = 89.0;
        o.home_y = 100.0;
        o.x = 89.0;
        o.y = 100.0;
    }
    sim.organisms[0].discover("fishing");
    sim.transport.vehicles.clear();
    (sim, lineage.to_string())
}

/// Runs the harbour works at each check tick from `from` to `to`, inclusive.
fn run_works(sim: &mut Simulation, from: u64, to: u64) {
    for t in (from..=to).step_by(50) {
        sim.tick_count = t;
        tick_ports(sim);
    }
}

fn yard_stock(sim: &Simulation, lineage: &str) -> u32 {
    let i = building_within(sim, BuildingKind::Shipyard.into(), lineage, (90, 100), PORT_REACH).unwrap();
    sim.settlements.buildings()[i].stock
}

#[test]
fn a_harbour_town_shares_one_shipyard() {
    let (mut sim, lineage) = coastal_sim();
    sim.tribes.enter_era(lineage.clone().into(), Era::Bronze);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_wood(9);
    }
    // A second quay of the same tribe a few tiles along the shore, with its own yard already there.
    let mut yard = Building::new(900, BuildingKind::Shipyard, 80, 100, Some(lineage.clone()), 0);
    yard.condition = 1.0;
    sim.settlements.buildings_mut().push(yard);
    run_works(&mut sim, 0, 600);
    let yards = sim
        .settlements
        .buildings()
        .iter()
        .filter(|b| b.kind == BuildingKind::Shipyard && b.owner_lineage.as_deref() == Some(lineage.as_str()))
        .count();
    assert_eq!(
        yards, 1,
        "the quay in reach of the yard uses it: no second yard in the same town"
    );
}

#[test]
fn a_shipyard_stands_on_the_shore_with_open_water_along_its_side() {
    let (mut sim, lineage) = coastal_sim();
    sim.tribes.enter_era(lineage.clone().into(), Era::Bronze);
    run_works(&mut sim, 0, 100);
    let i = building_within(
        &sim,
        BuildingKind::Shipyard.into(),
        &lineage,
        (90, 100),
        PORT_REACH,
    )
    .expect("a bronze fishing tribe raises a yard");
    let yard = &sim.settlements.buildings()[i];
    assert!(
        sim.grid.open_water_around(yard.x, yard.y, 2, 2)
            >= crate::sim::settlements::buildings::SHORE_WATER_TILES,
        "the yard at ({}, {}) fronts the water",
        yard.x,
        yard.y
    );
}

#[test]
fn no_shipyard_before_the_bronze_age_and_no_boat_without_one() {
    let (mut sim, lineage) = coastal_sim();
    sim.tribes.enter_era(lineage.clone().into(), Era::PreStone);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_wood(9);
    }
    run_works(&mut sim, 0, 600);
    assert!(building_within(
        &sim,
        BuildingKind::Shipyard.into(),
        &lineage,
        (90, 100),
        PORT_REACH
    )
    .is_none());
    assert_eq!(
        sim.transport.vehicles.len(),
        1,
        "without a shipyard a tribe has its canoe and no more"
    );
}

#[test]
fn a_bronze_tribe_raises_a_shipyard_and_builds_its_next_boat_from_wood_and_time() {
    let (mut sim, lineage) = coastal_sim();
    sim.tribes.enter_era(lineage.clone().into(), Era::Bronze);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_wood(10);
    }
    run_works(&mut sim, 0, 0);
    assert!(building_within(
        &sim,
        BuildingKind::Shipyard.into(),
        &lineage,
        (90, 100),
        PORT_REACH
    )
    .is_some());
    assert_eq!(
        sim.transport.vehicles.len(),
        1,
        "the first boat is a canoe hewn from four wood on the quay"
    );
    assert_eq!(
        yard_stock(&sim, &lineage),
        2,
        "two wood a check comes off the quay"
    );
    run_works(&mut sim, 50, 100);
    assert_eq!(
        yard_stock(&sim, &lineage),
        0,
        "six wood lays a hull, which takes the wood off the store"
    );
    let i = building_within(
        &sim,
        BuildingKind::Shipyard.into(),
        &lineage,
        (90, 100),
        PORT_REACH,
    )
    .unwrap();
    assert_eq!(
        sim.settlements.buildings()[i].hull_work,
        Some(HULL_TICKS - PORT_CHECK_TICKS),
        "the crew works on the quay at once"
    );
    run_works(&mut sim, 150, 300);
    assert_eq!(sim.transport.vehicles.len(), 1, "the hull takes time on the slip");
    run_works(&mut sim, 350, 350);
    let boats: Vec<&Vehicle> = sim
        .transport
        .vehicles
        .iter()
        .filter(|v| v.harbour.is_some())
        .collect();
    assert_eq!(boats.len(), 2, "the yard launches the second boat");
    assert!(boats
        .iter()
        .all(|b| b.harbour == Some((90, 100)) && b.owner_lineage == lineage));
    let i = building_within(
        &sim,
        BuildingKind::Shipyard.into(),
        &lineage,
        (90, 100),
        PORT_REACH,
    )
    .unwrap();
    assert!(sim.settlements.buildings()[i].hull_work.is_none());
}

#[test]
fn the_slip_shows_a_keel_then_ribs_then_a_planked_hull() {
    assert_eq!(slip_stage(None), None, "an empty slip shows no hull");
    assert_eq!(
        slip_stage(Some(HULL_TICKS)),
        Some(1),
        "a hull just laid is a keel"
    );
    assert_eq!(slip_stage(Some(HULL_TICKS - 50)), Some(1));
    assert_eq!(
        slip_stage(Some(HULL_TICKS / 2)),
        Some(2),
        "half done, the ribs stand"
    );
    assert_eq!(slip_stage(Some(50)), Some(3), "nearly done, the hull is planked");
    assert_eq!(
        slip_stage(Some(0)),
        Some(3),
        "a finished hull waiting for a berth stays planked"
    );
    assert_eq!(
        slip_stage(Some(HULL_TICKS * 4)),
        Some(1),
        "more work than a hull takes is still a keel"
    );
}

#[test]
fn laying_growing_and_launching_a_hull_resend_the_buildings() {
    let (mut sim, lineage) = coastal_sim();
    sim.tribes.enter_era(lineage.clone().into(), Era::Bronze);
    for o in sim.organisms.iter_mut() {
        o.belongings.set_wood(10);
    }
    run_works(&mut sim, 0, 50);
    let yard = building_within(
        &sim,
        BuildingKind::Shipyard.into(),
        &lineage,
        (90, 100),
        PORT_REACH,
    )
    .unwrap();
    assert!(
        sim.settlements.buildings()[yard].hull_work.is_none(),
        "no hull yet: the store is short of wood"
    );
    let mut stages = vec![];
    let mut revision = sim.settlements.building_state_revision();
    for t in (100..=350).step_by(50) {
        sim.tick_count = t;
        tick_ports(&mut sim);
        let stage = slip_stage(sim.settlements.buildings()[yard].hull_work);
        if stages.last() != Some(&stage) {
            assert_ne!(
                sim.settlements.building_state_revision(),
                revision,
                "a new slip stage at tick {t} resends the buildings"
            );
            stages.push(stage);
        } else {
            assert_eq!(
                sim.settlements.building_state_revision(),
                revision,
                "an unchanged slip at tick {t} sends nothing"
            );
        }
        revision = sim.settlements.building_state_revision();
    }
    assert_eq!(
        stages,
        vec![Some(1), Some(2), Some(3), None],
        "the hull goes keel, ribs, planks, and the slip empties at the launch"
    );
}

#[test]
fn piers_for_many_harbours_match_a_walk_over_everyone_for_each() {
    let (mut sim, lineage) = coastal_sim();
    let other = sim.organisms[39].lineage_id;
    let other = if other.as_str() == lineage {
        crate::intern::Sym::new("ports-test-other-tribe")
    } else {
        other
    };
    // Townsfolk of two tribes spread along the coast, some dead, some out of reach.
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.home_x = 70.0 + (i * 7 % 30) as f32;
        o.home_y = 85.0 + (i * 11 % 30) as f32;
        o.alive = i % 9 != 0;
        if i % 3 == 0 {
            o.lineage_id = other;
        }
    }
    let harbours: Vec<((i32, i32), &str)> = vec![
        ((90, 100), lineage.as_str()),
        ((90, 100), other.as_str()),
        ((84, 96), lineage.as_str()),
        ((100, 112), other.as_str()),
        ((90, 100), "a tribe no one belongs to"),
        ((90, 100), lineage.as_str()),
    ];
    let walked: Vec<u32> = harbours
        .iter()
        .map(|&(harbour, tribe)| {
            let town = sim
                .organisms
                .iter()
                .filter(|o| {
                    o.alive
                        && o.lineage_id == tribe
                        && (o.home_x - harbour.0 as f32)
                            .abs()
                            .max((o.home_y - harbour.1 as f32).abs())
                            <= TOWN_REACH as f32
                })
                .count();
            (1 + (town / PEOPLE_PER_PIER) as u32).min(MAX_PIERS)
        })
        .collect();
    assert_eq!(piers_at_each(&sim, &harbours), walked);
    assert!(
        walked.iter().any(|&piers| piers > 1),
        "the test has a harbour with more than one pier: {walked:?}"
    );
    for (&(harbour, tribe), &piers) in harbours.iter().zip(&walked) {
        assert_eq!(piers_at(&sim, harbour, tribe), piers);
    }
    assert!(piers_at_each(&sim, &[]).is_empty());
}

#[test]
fn piers_grow_with_the_townsfolk_who_live_near_the_harbour() {
    let (mut sim, lineage) = coastal_sim();
    for o in sim.organisms.iter_mut().skip(8) {
        o.home_x = 10.0;
    }
    assert_eq!(
        piers_at(&sim, (90, 100), &lineage),
        2,
        "eight townsfolk make a second pier"
    );
    for o in sim.organisms.iter_mut() {
        o.home_x = 10.0;
    }
    assert_eq!(
        piers_at(&sim, (90, 100), &lineage),
        1,
        "a town out of reach leaves one pier"
    );
    for o in sim.organisms.iter_mut() {
        o.home_x = 89.0;
    }
    assert_eq!(
        piers_at(&sim, (90, 100), &lineage),
        MAX_PIERS,
        "forty townsfolk fill the piers up to the most a harbour holds"
    );
}

#[test]
fn a_warehouse_takes_another_tribes_goods_and_gives_them_back_to_its_own_tribe() {
    let (mut sim, lineage) = coastal_sim();
    sim.tribes.enter_era(lineage.clone().into(), Era::Iron);
    run_works(&mut sim, 0, 0);
    assert!(building_within(
        &sim,
        BuildingKind::Warehouse.into(),
        &lineage,
        (90, 100),
        PORT_REACH
    )
    .is_some());
    assert_eq!(
        unload_into_warehouse(&mut sim, &lineage, (90, 100), 5),
        5,
        "a tribe's own boat is not a stranger"
    );
    assert_eq!(
        unload_into_warehouse(&mut sim, "a stranger", (90, 100), 5),
        0,
        "a stranger's cargo fits"
    );
    assert_eq!(take_from_warehouse(&mut sim, &lineage, (90, 100), 3), 3);
    assert_eq!(take_from_warehouse(&mut sim, &lineage, (90, 100), 9), 2);
}
