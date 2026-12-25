use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::storage::persistence::SaveState;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;

fn grassland() -> Simulation {
    let mut sim = Simulation::new(0x5_7A7);
    sim.settlements.buildings_mut().clear();
    sim.transport.rail_lines.clear();
    for y in 40..=60 {
        for x in 40..=60 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim
}

fn standing(sim: &mut Simulation, kind: BuildingKind, x: i32, y: i32, owner: &str) -> u32 {
    let id = sim.settlements.next_building_id();
    *sim.settlements.next_building_id_mut() += 1;
    let mut b = Building::new(id, kind, x, y, Some(owner.to_string()), 0);
    b.condition = 1.0;
    sim.settlements.buildings_mut().push(b);
    id
}

#[test]
fn scenery_far_from_any_town_fades_while_town_scenery_stays() {
    let mut sim = grassland();
    let owner = sim.organisms[0].lineage_id;
    sim.settlements
        .towns_mut()
        .push(crate::sim::settlements::town::Town {
            id: 1,
            lineage: owner.to_string().into(),
            center: [50, 50],
            streets: Vec::new(),
            founded_tick: 0,
            planned: false,
            growth: 0,
            ..Default::default()
        });
    let kept = standing(&mut sim, BuildingKind::Bench, 52, 50, &owner);
    let stray = standing(&mut sim, BuildingKind::Bench, 80, 80, &owner);
    let site = standing(&mut sim, BuildingKind::Castle, 120, 120, &owner);
    for b in sim.settlements.buildings_mut().iter_mut() {
        b.decorative = b.kind == BuildingKind::Bench;
        b.town = (b.id == kept).then_some(1);
    }
    sim.settlements
        .buildings_mut()
        .iter_mut()
        .find(|b| b.id == site)
        .unwrap()
        .condition = 0.2;
    for day in 1..=45u64 {
        sim.tick_count = day * crate::sim::cosmos::DAY_LENGTH;
        crate::sim::settlements::vacancy::tick_vacancy(&mut sim);
    }
    assert!(
        sim.settlements.buildings().iter().any(|b| b.id == kept),
        "town scenery stays"
    );
    assert!(
        !sim.settlements.buildings().iter().any(|b| b.id == stray),
        "a stray prop crumbles away"
    );
    assert!(
        !sim.settlements.buildings().iter().any(|b| b.id == site),
        "an abandoned far site is cleared"
    );
}

#[test]
fn a_substation_is_an_orphan_until_its_tribe_has_a_power_source() {
    let mut sim = grassland();
    let owner = sim.organisms[0].lineage_id;
    let sub = standing(&mut sim, BuildingKind::Substation, 42, 42, &owner);
    assert!(orphaned_infrastructure(&sim).contains(&sub));
    assert_eq!(network_strays(&sim).substations_without_grid, 1);
    standing(&mut sim, BuildingKind::PowerPlant, 50, 50, &owner);
    assert!(!orphaned_infrastructure(&sim).contains(&sub));
    assert_eq!(network_strays(&sim).substations_without_grid, 0);
}

#[test]
fn stray_rail_is_counted_turns_to_a_bed_and_is_saved_while_it_fades() {
    let mut sim = grassland();
    for x in 44..=49 {
        sim.grid.road[WorldGrid::idx(x, 50)] = ROAD_RAIL;
    }
    assert_eq!(network_strays(&sim).stray_rail, 6);
    sim.tend_rail();
    assert_eq!(sim.transport.rail_remnants.len(), 6);
    sim.tend_rail();
    assert_eq!(network_strays(&sim).stray_rail, 0);
    assert_eq!(sim.grid.road_at(46, 50), ROAD_TRACK);
    let json = serde_json::to_string(&sim.to_save_state()).expect("save state serialises");
    let loaded: SaveState = serde_json::from_str(&json).expect("save state parses");
    let mut back = Simulation::from_save(0x5_7A7, loaded);
    assert_eq!(back.transport.rail_remnants, sim.transport.rail_remnants);
    for _ in 0..3 {
        back.tend_rail();
    }
    assert_eq!(back.grid.road_at(46, 50), ROAD_NONE);
    assert!(back.transport.rail_remnants.is_empty());
}

#[test]
fn a_save_without_rail_remnants_loads_with_none() {
    let sim = grassland();
    let mut value = serde_json::to_value(sim.to_save_state()).expect("save state as a value");
    value.as_object_mut().expect("object").remove("rail_remnants");
    let loaded: SaveState = serde_json::from_value(value).expect("an old save parses");
    assert!(Simulation::from_save(0x5_7A7, loaded)
        .transport
        .rail_remnants
        .is_empty());
}

#[test]
fn buildings_on_ways_are_counted_but_gates_and_fountains_are_not() {
    let mut sim = grassland();
    let owner = sim.organisms[0].lineage_id;
    for x in 40..=60 {
        sim.grid.road[WorldGrid::idx(x, 45)] = ROAD_TRACK;
    }
    standing(&mut sim, BuildingKind::Hut, 42, 45, &owner);
    standing(&mut sim, BuildingKind::Gate, 50, 45, &owner);
    standing(&mut sim, BuildingKind::Fountain, 55, 45, &owner);
    assert_eq!(network_strays(&sim).ways_under_buildings, 1);
}
