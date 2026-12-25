use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;
use crate::sim::tribes::eras::Era;

#[test]
fn a_new_barn_never_stands_over_a_standing_pen() {
    // A 2x2 pen at (10, 10) covers (10..=11, 10..=11). A barn (2x2) starting at (9, 10) or
    // (11, 11) would overlap it: those sites must not fit. A clear site must still fit.
    let mut sim = Simulation::new(9);
    sim.farming.clear_fields();
    sim.settlements.buildings.clear();
    grass_patch(&mut sim.grid, 8..24, 8..16);
    sim.settlements
        .buildings
        .push(Building::new(1, BuildingKind::Pen, 10, 10, None, 0));
    let occupied = OccupiedMap::of(&sim);
    for tile in [(10, 10), (11, 10), (10, 11), (11, 11)] {
        assert!(occupied.contains(tile.0, tile.1), "the pen covers {tile:?}");
    }
    assert!(!fits(&sim, 9, 10, BuildingKind::Barn, &occupied));
    assert!(!fits(&sim, 11, 11, BuildingKind::Barn, &occupied));
    assert!(fits(&sim, 13, 13, BuildingKind::Barn, &occupied));
}

#[test]
fn the_occupied_map_holds_the_same_tiles_as_the_occupied_set() {
    use crate::world::grid::{HEIGHT, WIDTH};
    let mut sim = Simulation::new(4);
    let (w, h) = (WIDTH as i32, HEIGHT as i32);
    let spots = [
        (0, 0),
        (-1, 5),
        (w - 1, h - 1),
        (w - 2, 7),
        (17, h - 1),
        (40, 60),
        (-3, -3),
    ];
    for (id, &(x, y)) in spots.iter().enumerate() {
        sim.settlements
            .buildings
            .push(Building::new(1000 + id as u32, BuildingKind::Pen, x, y, None, 0));
        sim.settlements.buildings.push(Building::new(
            2000 + id as u32,
            BuildingKind::Hut,
            x + 3,
            y,
            None,
            0,
        ));
    }
    let set = occupied_tiles(&sim);
    let map = OccupiedMap::of(&sim);
    for y in -4..h + 4 {
        for x in -4..w + 4 {
            assert_eq!(map.contains(x, y), set.contains(&(x, y)), "({x}, {y})");
        }
    }
}

fn granary(id: u32, owner: &str, stock: u32) -> Building {
    let mut b = Building::new(
        id,
        BuildingKind::Granary,
        10 + id as i32,
        10,
        Some(owner.to_string()),
        0,
    );
    b.condition = 1.0;
    b.stock = stock;
    b
}

#[test]
fn deposits_fill_granaries_in_order_and_return_the_rest() {
    let mut sim = Simulation::new(5_001);
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(granary(1, "t", 50));
    sim.settlements.buildings.push(granary(2, "t", 0));
    let left = deposit(&mut sim, "t", 30);
    assert_eq!(left, 0);
    assert_eq!(stock_of(&sim, "t"), 80);
    let left = deposit(&mut sim, "t", 100);
    assert_eq!(stock_of(&sim, "t"), 2 * GRANARY_CAP);
    assert_eq!(left, 100 - (2 * GRANARY_CAP - 80));
    assert_eq!(
        deposit(&mut sim, "other", 5),
        5,
        "another tribe's granary is no use"
    );
}

#[test]
fn a_ruined_or_unfinished_granary_holds_nothing() {
    let mut sim = Simulation::new(5_002);
    sim.settlements.buildings.clear();
    let mut b = granary(1, "t", 0);
    b.condition = 0.4;
    sim.settlements.buildings.push(b);
    assert_eq!(deposit(&mut sim, "t", 10), 10);
    assert!(food_stores(&sim).is_empty());
}

#[test]
fn stores_and_factors_follow_the_buildings_a_tribe_owns() {
    let mut sim = Simulation::new(5_003);
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(granary(1, "a", 12));
    sim.settlements.buildings.push(granary(2, "b", 7));
    assert_eq!(
        food_stores(&sim),
        vec![("a".to_string(), 12), ("b".to_string(), 7)]
    );
    assert!((yield_factor(&sim, "a") - 1.25).abs() < 1e-6);
    assert!((yield_factor(&sim, "c") - 1.0).abs() < 1e-6);
}

#[test]
fn winter_pickups_use_only_the_surplus_until_someone_is_hungry() {
    let mut sim = Simulation::new(5015);
    sim.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(granary(1, "oak", 5));
    let tribe = Tribe {
        lineage: "oak".into(),
        members: (0..4).collect(),
        dwellings: vec![],
    };
    for &i in &tribe.members {
        let o = &mut sim.organisms[i];
        o.lineage_id = "oak".into();
        o.belongings.set_food(0);
        o.energy = 0.8;
    }
    ration(&mut sim, &tribe);
    assert_eq!(sim.organisms[0].belongings.food(), 1);
    assert_eq!(stock_of(&sim, "oak"), 4);
    sim.organisms[3].energy = 0.2;
    ration(&mut sim, &tribe);
    assert_eq!(sim.organisms[3].belongings.food(), 1);
    assert_eq!(stock_of(&sim, "oak"), 3);
}

#[test]
fn winter_rations_cover_immediate_need_beyond_the_daily_limit() {
    let mut sim = Simulation::new(5014);
    sim.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(granary(1, "oak", 10));
    let tribe = Tribe {
        lineage: "oak".into(),
        members: (0..8).collect(),
        dwellings: vec![],
    };
    for &i in &tribe.members {
        let o = &mut sim.organisms[i];
        o.lineage_id = "oak".into();
        o.belongings.set_food(0);
        o.energy = 0.2;
    }
    sim.organisms[0].energy = 0.9;
    sim.organisms[1]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    ration(&mut sim, &tribe);
    assert!(sim.organisms[2..8].iter().all(|o| o.belongings.food() == 1));
    assert_eq!(sim.organisms[0].belongings.food(), 0);
    assert_eq!(sim.organisms[1].belongings.food(), 0);
    assert_eq!(stock_of(&sim, "oak"), 4);
    ration(&mut sim, &tribe);
    assert_eq!(stock_of(&sim, "oak"), 4);
}

#[test]
fn emergency_pickup_requires_local_need_and_debits_only_once() {
    let mut s = Simulation::new(5013);
    s.settlements.buildings.clear();
    s.settlements.buildings.push(granary(1, "oak", 3));
    s.settlements.buildings.push(granary(2, "elm", 3));
    let o = &mut s.organisms[0];
    o.lineage_id = "oak".into();
    o.energy = 0.1;
    o.belongings.set_food(0);
    o.x = s.settlements.buildings[0].x as f32 + 12.;
    o.y = s.settlements.buildings[0].y as f32;
    emergency_pickup(&mut s, 0);
    assert_eq!(s.organisms[0].belongings.food(), 0);
    s.organisms[0].x -= 10.;
    s.organisms[0]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    emergency_pickup(&mut s, 0);
    assert_eq!(s.organisms[0].belongings.food(), 0);
    s.organisms[0].belongings.tools_mut().remove("winter_provisions");
    emergency_pickup(&mut s, 0);
    emergency_pickup(&mut s, 0);
    assert_eq!(s.organisms[0].belongings.food(), 1);
    assert_eq!(s.settlements.buildings[0].stock, 2);
    assert_eq!(s.settlements.buildings[1].stock, 3);
}

#[test]
fn the_nearby_store_search_picks_the_same_store_as_a_full_scan() {
    // The search as it was before it used the position index.
    fn scan(sim: &Simulation, lineage: &str, (x, y): (i32, i32)) -> Option<usize> {
        sim.settlements
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                b.stock > 0
                    && matches!(
                        b.kind,
                        BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
                    )
                    && b.owner_lineage.as_deref() == Some(lineage)
                    && b.is_operational()
            })
            .map(|(i, b)| {
                let (bx, by) = b.closest_footprint_tile(x, y);
                (i, (bx - x).abs().max((by - y).abs()), b.id)
            })
            .filter(|&(_, d, _)| d <= 6)
            .min_by_key(|&(_, d, id)| (d, id))
            .map(|(i, _, _)| i)
    }
    let mut sim = Simulation::new(5016);
    sim.settlements.buildings.clear();
    // Ids run against list order so ties are settled by id, not position.
    for n in 0..60u32 {
        let kind = [
            BuildingKind::Granary,
            BuildingKind::Warehouse,
            BuildingKind::Bakery,
            BuildingKind::Hut,
        ][n as usize % 4];
        let (x, y) = (100 + (n * 7 % 40) as i32, 100 + (n * 11 % 36) as i32);
        let owner = if n % 5 == 0 { "elm" } else { "oak" };
        let mut b = Building::new(200 - n, kind, x, y, Some(owner.into()), 0);
        b.condition = if n % 9 == 0 { 0. } else { 1. };
        b.stock = u32::from(!n.is_multiple_of(7));
        sim.settlements.buildings.push(b);
    }
    let mut found = 0;
    for x in 90..150 {
        for y in 90..145 {
            let near = nearest_open_store(&sim, "oak".into(), (x, y));
            assert_eq!(near, scan(&sim, "oak", (x, y)), "at {x},{y}");
            found += usize::from(near.is_some());
        }
    }
    assert!(found > 500, "stores were in reach {found} times");
}

#[test]
fn urgent_cases_go_first_without_reordering_ordinary_pickups() {
    let mut sim = Simulation::new(5012);
    let tribe = Tribe {
        lineage: "t".into(),
        members: vec![0, 1, 2, 3],
        dwellings: vec![],
    };
    for i in 0..4 {
        sim.organisms[i].lineage_id = "t".into();
        sim.organisms[i].belongings.set_food(0);
        sim.organisms[i].energy = [0.9, 0.55, 0.3, 0.1][i];
    }
    assert_eq!(ration_line(&sim, &tribe), vec![3, 2, 0, 1]);
    sim.organisms[3]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 1);
    assert_eq!(ration_line(&sim, &tribe), vec![2, 0, 1]);
}

#[test]
fn a_hungry_member_takes_a_ration_from_the_granary() {
    let mut sim = Simulation::new(5_004);
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(granary(1, "t", 3));
    let idx = sim.organisms.iter().position(|o| o.alive).unwrap();
    sim.organisms[idx].lineage_id = "t".to_string().into();
    sim.organisms[idx].belongings.set_food(0);
    let tribe = Tribe {
        lineage: "t".to_string(),
        members: vec![idx],
        dwellings: Vec::new(),
    };
    ration(&mut sim, &tribe);
    assert_eq!(sim.organisms[idx].belongings.food(), 1);
    assert_eq!(stock_of(&sim, "t"), 2);
    ration(&mut sim, &tribe);
    assert_eq!(
        sim.organisms[idx].belongings.food(),
        1,
        "someone with food takes none"
    );
}

#[test]
fn a_tribe_with_two_fields_and_a_house_builds_one_granary_beside_it() {
    let mut sim = Simulation::new(5_005);
    sim.settlements.buildings.clear();
    sim.farming.clear_fields();
    for dy in -6..=6 {
        for dx in -6..=6 {
            sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
        }
    }
    let mut house = Building::new(1, BuildingKind::Hut, 120, 120, Some("t".to_string()), 0);
    house.condition = 1.0;
    sim.settlements.buildings.push(house);
    for i in 0..2 {
        sim.farming.open_plot(crate::sim::farming::agriculture::Farm {
            id: i + 1,
            x: 130 + i as i32,
            y: 130,
            owner_lineage: "t".to_string(),
            crop: crate::sim::farming::agriculture::CropKind::Wheat,
            planted_tick: 0,
            ready_tick: 100,
            harvested: false,
            prepared: false,
            season_timed: false,
            withered: false,
        });
    }
    let tribe = Tribe {
        lineage: "t".to_string(),
        members: Vec::new(),
        dwellings: vec![(120, 120)],
    };
    build_stores(&mut sim, &tribe);
    build_stores(&mut sim, &tribe);
    let granaries: Vec<&Building> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Granary && b.owner_lineage.as_deref() == Some("t"))
        .collect();
    assert_eq!(
        granaries.len(),
        1,
        "one granary per tribe, however often the pass runs"
    );
    assert!(granaries[0].is_operational());
    assert!((granaries[0].x - 120).abs().max((granaries[0].y - 120).abs()) >= BUILD_REACH.0);
}

/// A tribe with one house at (120, 120) and open grass round it.
fn tribe_by_a_house(seed: u64, water: &[(i32, i32)]) -> (Simulation, Tribe) {
    use crate::world::grid::WorldGrid;
    let mut sim = Simulation::new(seed);
    let lineage = "river-folk".to_string();
    for dy in -10..=10 {
        for dx in -10..=10 {
            sim.grid.set(120 + dx, 120 + dy, Tile::Grass);
            sim.grid.fertility[WorldGrid::idx(120 + dx, 120 + dy)] = 0.8;
        }
    }
    for &(x, y) in water {
        sim.grid.set(x, y, Tile::Water);
    }
    sim.farming.clear_fields();
    sim.settlements.buildings.clear();
    let tribe = Tribe {
        lineage,
        members: Vec::new(),
        dwellings: vec![(120, 120)],
    };
    (sim, tribe)
}

#[test]
fn a_watermill_stands_on_a_river_bank_and_only_there() {
    let (mut sim, tribe) = tribe_by_a_house(5_201, &[(124, 120), (124, 121)]);
    assert!(
        place_watermill(&mut sim, &tribe),
        "a bank is within reach of the house"
    );
    let mill = sim
        .settlements
        .buildings
        .iter()
        .find(|b| b.kind == BuildingKind::Watermill)
        .expect("a watermill is built");
    assert!(
        water_within(&sim, mill.x, mill.y, 2),
        "the mill is beside the water"
    );
    assert_eq!(
        yield_factor(&sim, &tribe.lineage),
        1.5,
        "a watermill adds half again"
    );

    let (mut dry, dry_tribe) = tribe_by_a_house(5_202, &[]);
    assert!(!place_watermill(&mut dry, &dry_tribe), "no river, no watermill");
    assert!(dry.settlements.buildings.is_empty());
}

#[test]
fn placing_a_store_advances_the_building_id_counter() {
    let (mut sim, tribe) = tribe_by_a_house(5_205, &[]);
    sim.settlements.next_building_id = 7;
    place_at(&mut sim, &tribe, BuildingKind::Granary, 126, 120);
    place_at(&mut sim, &tribe, BuildingKind::Windmill, 126, 122);
    let ids: Vec<u32> = sim.settlements.buildings.iter().map(|b| b.id).collect();
    assert_eq!(ids, vec![7, 8], "each store takes the next id");
    assert_eq!(
        sim.settlements.next_building_id, 9,
        "and leaves the counter clear of every id it gave out"
    );
}

#[test]
fn a_barn_adds_a_fifth_to_the_harvest_on_top_of_the_granary() {
    let (mut sim, tribe) = tribe_by_a_house(5_203, &[]);
    sim.settlements.buildings.push(granary(1, &tribe.lineage, 0));
    assert_eq!(yield_factor(&sim, &tribe.lineage), 1.25);
    let mut barn = Building::new(2, BuildingKind::Barn, 130, 130, Some(tribe.lineage.clone()), 0);
    barn.condition = 1.0;
    sim.settlements.buildings.push(barn);
    assert!((yield_factor(&sim, &tribe.lineage) - 1.45).abs() < 1e-6);
}

#[test]
fn a_medieval_farming_village_with_a_watermill_still_gets_a_windmill() {
    let (mut sim, tribe) = tribe_by_a_house(5_204, &[(124, 120), (124, 121)]);
    sim.settlements.buildings.push(granary(1, &tribe.lineage, 0));
    for i in 0..MILL_MIN_PLOTS as u32 {
        sim.farming.open_plot(crate::sim::farming::agriculture::Farm {
            id: i + 1,
            x: 116 + i as i32,
            y: 116,
            owner_lineage: tribe.lineage.clone(),
            crop: crate::sim::farming::agriculture::CropKind::Wheat,
            planted_tick: 0,
            ready_tick: 100,
            harvested: false,
            prepared: false,
            season_timed: false,
            withered: false,
        });
    }
    // The Iron-age watermill comes first, on the river bank.
    sim.tribes.enter_era(tribe.lineage.clone().into(), Era::Iron);
    build_stores(&mut sim, &tribe);
    assert!(owns(&sim, &tribe.lineage, BuildingKind::Watermill));
    assert!(!owns(&sim, &tribe.lineage, BuildingKind::Windmill));
    // The Medieval era brings the windmill beside it, and each mill adds its own half.
    sim.tribes.enter_era(tribe.lineage.clone().into(), Era::Medieval);
    build_stores(&mut sim, &tribe);
    assert!(owns(&sim, &tribe.lineage, BuildingKind::Windmill));
    assert!((yield_factor(&sim, &tribe.lineage) - 2.25).abs() < 1e-6);
    build_stores(&mut sim, &tribe);
    let mills = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| matches!(b.kind, BuildingKind::Windmill | BuildingKind::Watermill))
        .count();
    assert_eq!(
        mills, 2,
        "one windmill and one watermill, however often the pass runs"
    );
}
