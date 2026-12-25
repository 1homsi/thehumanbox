use super::*;
use crate::sim::farming::agriculture::{CropKind, Farm};
use crate::sim::farming::CartGrain;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::world::grid::{WorldGrid, ROAD_TRACK};
use crate::world::tiles::Tile;

const TRIBE: &str = "carters";

/// Grass with a dirt road along y = 100 from a granary at (92, 98) to a field at (116, 100), and a tribe
/// whose first person knows the wheel.
fn village() -> Simulation {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    sim.transport.vehicles.clear();
    sim.farming.clear_fields();
    for y in 90..=110 {
        for x in 88..=130 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    for x in 94..=116 {
        sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_TRACK;
    }
    sim.organisms.truncate(20);
    for o in sim.organisms.iter_mut() {
        o.alive = true;
        o.lineage_id = TRIBE.to_string().into();
    }
    sim.tribes.enter_era(TRIBE.to_string().into(), Era::Iron);
    let mut granary = Building::new(9001, BuildingKind::Granary, 92, 97, Some(TRIBE.to_string()), 0);
    granary.condition = 1.0;
    sim.settlements.buildings_mut().push(granary);
    sim
}

/// A ripe field of the tribe at (116, 100), at the end of the road.
fn field(sim: &mut Simulation) {
    sim.farming.open_plot(Farm {
        id: 1,
        x: 116,
        y: 100,
        owner_lineage: TRIBE.to_string(),
        crop: CropKind::Wheat,
        planted_tick: 0,
        ready_tick: 0,
        harvested: false,
        prepared: false,
        season_timed: false,
        withered: false,
    });
}

fn wheeled(sim: &mut Simulation) {
    sim.organisms[0].discover(WHEEL);
}

fn run_to(sim: &mut Simulation, until: u64) {
    for t in sim.tick_count..=until {
        sim.tick_count = t;
        if t > 0 && t.is_multiple_of(CART_STEP) {
            spawn_carts(sim);
        }
        if t.is_multiple_of(CART_STEP_TICKS) {
            run_carts(sim);
        }
    }
}

fn stock(sim: &Simulation) -> u32 {
    sim.settlements
        .buildings()
        .iter()
        .find(|b| b.kind == BuildingKind::Granary)
        .map(|b| b.stock)
        .unwrap_or(0)
}

#[test]
fn no_cart_before_the_wheel() {
    let mut sim = village();
    field(&mut sim);
    spawn_carts(&mut sim);
    assert_eq!(
        carts_of(&sim, TRIBE),
        0,
        "a tribe without the wheel builds no carts"
    );
    assert!(!haul_harvest(&mut sim, TRIBE, (116, 100), 10));
}

#[test]
fn a_harvest_waits_at_the_field_and_the_cart_brings_it_to_the_granary() {
    let mut sim = village();
    wheeled(&mut sim);
    field(&mut sim);
    spawn_carts(&mut sim);
    assert_eq!(carts_of(&sim, TRIBE), 1, "one cart for the tribe");
    assert!(
        haul_harvest(&mut sim, TRIBE, (116, 100), 10),
        "the cart can reach the field"
    );
    assert_eq!(stock(&sim), 0, "the grain is not in the stores yet");
    run_to(&mut sim, 400);
    assert_eq!(stock(&sim), 10, "the cart brought the whole harvest in");
    assert!(sim.farming.waiting_grain().is_empty());
}

#[test]
fn a_field_with_no_road_back_is_brought_in_by_hand() {
    let mut sim = village();
    wheeled(&mut sim);
    field(&mut sim);
    spawn_carts(&mut sim);
    for x in 94..=116 {
        sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_NONE;
    }
    assert!(!haul_harvest(&mut sim, TRIBE, (116, 100), 10));
    assert!(sim.farming.waiting_grain().is_empty());
}

#[test]
fn grain_no_cart_can_reach_is_brought_in_by_hand() {
    let mut sim = village();
    wheeled(&mut sim);
    field(&mut sim);
    spawn_carts(&mut sim);
    assert!(haul_harvest(&mut sim, TRIBE, (116, 100), 10));
    for x in 94..=116 {
        sim.grid.road[WorldGrid::idx(x, 100)] = ROAD_NONE;
    }
    run_to(&mut sim, 60 + STRANDED_GRAIN);
    assert!(
        sim.farming.waiting_grain().is_empty(),
        "the stranded harvest is released"
    );
    assert_eq!(stock(&sim), 10, "and the hands bring it in");
}

#[test]
fn a_cart_at_the_field_loads_without_waiting_for_a_route() {
    let mut s = village();
    wheeled(&mut s);
    field(&mut s);
    spawn_carts(&mut s);
    s.transport.vehicles[0].x = 116;
    s.transport.vehicles[0].y = 100;
    s.farming.queue_grain(CartGrain {
        lineage: TRIBE.into(),
        at: [116, 100],
        grain: 15,
        since: 0,
    });
    run_carts(&mut s);
    assert_eq!(s.transport.vehicles[0].cargo, 12);
    assert_eq!(s.farming.waiting_grain()[0].grain, 3);
    assert_eq!(s.transport.vehicles[0].bound_for, None);
}

#[test]
fn a_stranded_cart_only_feeds_nearby_people_without_supplies() {
    let mut s = village();
    wheeled(&mut s);
    field(&mut s);
    spawn_carts(&mut s);
    s.settlements.buildings_mut().clear();
    s.transport.vehicles[0].cargo = 1;
    s.organisms.truncate(4);
    for (i, o) in s.organisms.iter_mut().enumerate() {
        o.x = s.transport.vehicles[0].x as f32;
        o.y = s.transport.vehicles[0].y as f32;
        o.energy = [0.23, 0.15, 0.1, 0.05][i];
        o.belongings.set_food(0);
    }
    s.organisms[2]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    s.organisms[3].x += 10.;
    run_carts(&mut s);
    assert_eq!(s.transport.vehicles[0].cargo, 0);
    assert_eq!(
        s.organisms
            .iter()
            .map(|o| o.belongings.food())
            .collect::<Vec<_>>(),
        [0, 1, 0, 0]
    );
}

#[test]
fn storage_filling_during_transit_keeps_the_balance_on_board() {
    let mut s = village();
    wheeled(&mut s);
    field(&mut s);
    spawn_carts(&mut s);
    assert!(haul_harvest(&mut s, TRIBE, (116, 100), 10));
    run_to(&mut s, 60);
    let store = s
        .settlements
        .buildings()
        .iter()
        .position(|b| b.id == 9001)
        .unwrap();
    s.settlements.buildings_mut()[store].stock = Map::GRANARY_CAP - 2;
    run_to(&mut s, 300);
    assert_eq!(s.transport.vehicles[0].cargo, 8);
    assert_eq!(stock(&s), Map::GRANARY_CAP);
    s.settlements.buildings_mut()[store].stock -= 8;
    run_to(&mut s, 500);
    assert_eq!(s.transport.vehicles[0].cargo, 0);
    assert_eq!(stock(&s), Map::GRANARY_CAP);
}

#[test]
fn stranded_grain_retries_only_the_unstored_balance() {
    let mut s = village();
    let store = s
        .settlements
        .buildings()
        .iter()
        .position(|b| b.id == 9001)
        .unwrap();
    s.settlements.buildings_mut()[store].stock = Map::GRANARY_CAP - 1;
    s.farming.queue_grain(CartGrain {
        lineage: TRIBE.into(),
        at: [116, 100],
        since: 0,
        grain: 6,
    });
    s.tick_count = STRANDED_GRAIN;
    release_stranded(&mut s);
    assert_eq!(s.farming.waiting_grain()[0].grain, 5);
    s.settlements.buildings_mut()[store].stock -= 5;
    s.tick_count += STRANDED_GRAIN;
    release_stranded(&mut s);
    assert!(s.farming.waiting_grain().is_empty());
    assert_eq!(stock(&s), Map::GRANARY_CAP);
}

#[test]
fn a_cart_takes_no_more_than_its_load() {
    let mut sim = village();
    wheeled(&mut sim);
    field(&mut sim);
    spawn_carts(&mut sim);
    assert!(haul_harvest(&mut sim, TRIBE, (116, 100), 20));
    run_to(&mut sim, 60);
    let left: u32 = sim.farming.waiting_grain().iter().map(|w| w.grain).sum();
    assert_eq!(
        left,
        20 - CART_CAP,
        "one trip carries the cart's load and no more"
    );
}
