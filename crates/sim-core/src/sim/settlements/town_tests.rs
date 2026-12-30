use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::simulation::civ_tick::lineage_center;
use crate::sim::simulation::Simulation;
use crate::sim::storage::persistence::SaveState;
use crate::sim::test_support::{grass_patch, person};
use crate::sim::tribes::eras::Era;
use crate::world::grid::WorldGrid;
use crate::world::grid::ROAD_NONE;
use crate::world::tiles::Tile;

/// A grassy site with a clan of `people` clustered near (50, 50), at settlement tier `tier`.
fn clan_sim(people: usize, tier: u8) -> Simulation {
    let mut sim = Simulation::new(0x70_4E);
    sim.organisms.clear();
    sim.settlements.buildings.clear();
    grass_patch(&mut sim.grid, 30..=70, 30..=70);
    for id in 0..people {
        let mut org = person(
            format!("clan-{id}"),
            "Clansman",
            "clan",
            (48.0 + (id % 5) as f32, 48.0 + (id / 5) as f32),
            0,
            20_000,
        );
        org.alive = true;
        org.age = 10_000;
        org.energy = 0.8;
        org.belongings.set_wood(40);
        org.belongings.set_stone(40);
        org.belongings.set_wealth(20);
        sim.organisms.push(org);
    }
    sim.settlements.settlement_tiers.insert("clan".into(), tier);
    sim.tribes.enter_era("clan".into(), Era::Stone);
    sim
}

fn in_plaza(town: &Town, x: i32, y: i32) -> bool {
    (x - town.center[0]).abs() <= PLAZA_RADIUS && (y - town.center[1]).abs() <= PLAZA_RADIUS
}

#[test]
fn frontage_reaches_a_street_without_leaving_a_path_into_water() {
    let mut sim = clan_sim(12, TOWN_TIER);
    tick_towns(&mut sim);
    let [x, y] = sim.settlements.towns[0].center;
    let before = sim.settlements.towns[0].streets.len();
    sim.grid.set(x + 2, y + 5, Tile::Water);
    sim.grid.set(x + 5, y + 2, Tile::Water);
    connect_frontage(&mut sim, BuildingKind::House, x + 4, y + 4, "clan");
    assert_eq!(sim.settlements.towns[0].streets.len(), before);
    sim.grid.set(x + 2, y + 5, Tile::Grass);
    connect_frontage(&mut sim, BuildingKind::House, x + 4, y + 4, "clan");
    for i in 1..=3 {
        assert_eq!(sim.grid.road_at(x + i, y + 5), ROAD_TRACK);
        assert!(sim.settlements.towns[0].reserves(x + i, y + 5));
    }
}

#[test]
fn growing_city_extends_connected_streets() {
    let mut sim = clan_sim(11, TOWN_TIER);
    tick_towns(&mut sim);
    let [x, y] = sim.settlements.towns[0].center;
    let id = sim.settlements.towns[0].id;
    let mut counts = vec![sim.settlements.towns[0].streets.len()];
    for (people, step) in CROSS_STREETS {
        grow_towns(&mut sim, &[(id, people)].into_iter().collect());
        counts.push(sim.settlements.towns[0].streets.len());
        if step <= 17 {
            for k in STREET_START..=step {
                assert!(sim.settlements.towns[0].streets.contains(&[x + k, y]));
            }
        }
    }
    println!("street counts {counts:?}");
    assert!(counts[..5].windows(2).all(|a| a[1] > a[0]));
    assert_eq!(town_limit(300), 10);
}

#[test]
fn a_hamlet_paves_a_plaza_with_four_streets_round_its_centre() {
    let mut sim = clan_sim(CROSS_STREETS[0].0 - 1, TOWN_TIER);
    tick_towns(&mut sim);
    assert_eq!(sim.settlements.towns.len(), 1, "one plaza for the clan");
    let town = sim.settlements.towns[0].clone();
    for dy in -PLAZA_RADIUS..=PLAZA_RADIUS {
        for dx in -PLAZA_RADIUS..=PLAZA_RADIUS {
            let (x, y) = (town.center[0] + dx, town.center[1] + dy);
            assert_eq!(sim.grid.road_at(x, y), ROAD_TRACK, "plaza tile {x},{y} is paved");
        }
    }
    assert_eq!(
        town.streets.len(),
        4 * STREET_LENGTH as usize,
        "every arm runs its full length"
    );
    for &[x, y] in &town.streets {
        assert_eq!(sim.grid.road_at(x, y), ROAD_TRACK, "street tile {x},{y} is paved");
        assert!(!in_plaza(&town, x, y));
    }
    // Founding again changes nothing: a lineage gets one plaza.
    tick_towns(&mut sim);
    assert_eq!(sim.settlements.towns.len(), 1);
}

#[test]
fn a_town_laid_out_on_a_rail_line_keeps_the_line_whole() {
    use crate::world::grid::ROAD_RAIL;
    let mut sim = clan_sim(12, TOWN_TIER);
    let (cx, cy) = lineage_center(&sim, "clan");
    let line: Vec<(i32, i32)> = (30..=70)
        .map(|x| (x, cy))
        .chain((30..=70).map(|y| (cx, y)))
        .collect();
    for &(x, y) in &line {
        sim.grid.road[WorldGrid::idx(x, y)] = ROAD_RAIL;
    }
    tick_towns(&mut sim);
    assert_eq!(sim.settlements.towns.len(), 1);
    let town = sim.settlements.towns[0].clone();
    for &(x, y) in &line {
        assert_eq!(sim.grid.road_at(x, y), ROAD_RAIL, "the rail at {x},{y} stays");
        assert!(
            !in_plaza(&town, x, y),
            "the plaza is paved over the line at {x},{y}"
        );
    }
}

#[test]
fn a_camp_gets_an_anchor_but_no_plaza() {
    let mut sim = clan_sim(12, TOWN_TIER - 1);
    tick_towns(&mut sim);
    assert_eq!(sim.settlements.towns.len(), 1);
    assert!(!sim.settlements.towns[0].planned);
    assert!(sim.settlements.towns[0].streets.is_empty());
    let [cx, cy] = sim.settlements.towns[0].center;
    assert_eq!(sim.grid.road_at(cx, cy), ROAD_NONE);
}

#[test]
fn a_town_centre_stays_put_while_its_people_wander() {
    let mut sim = clan_sim(12, TOWN_TIER);
    tick_towns(&mut sim);
    let centre = sim.settlements.towns[0].center;
    let id = sim.settlements.towns[0].id;
    for step in 0..40 {
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.x = 35.0 + ((i * 7 + step * 3) % 30) as f32;
            o.y = 35.0 + ((i * 11 + step * 5) % 30) as f32;
        }
        sim.tick_count += 240;
        tick_towns(&mut sim);
    }
    assert_eq!(sim.settlements.towns.len(), 1);
    assert_eq!(
        (sim.settlements.towns[0].id, sim.settlements.towns[0].center),
        (id, centre)
    );
}

#[test]
fn a_tribe_that_spreads_far_founds_a_second_town() {
    let mut sim = clan_sim(12, TOWN_TIER);
    grass_patch(&mut sim.grid, 100..=140, 30..=70);
    tick_towns(&mut sim);
    assert_eq!(sim.settlements.towns.len(), 1);
    for (i, o) in sim.organisms.iter_mut().enumerate().take(NEW_TOWN_PEOPLE) {
        o.home_x = 118.0 + (i % 4) as f32;
        o.home_y = 48.0 + (i / 4) as f32;
    }
    for _ in 0..3 {
        tick_towns(&mut sim);
    }
    assert_eq!(
        sim.settlements.towns.len(),
        2,
        "a second town where the settlers live"
    );
    let far = sim
        .settlements
        .towns
        .iter()
        .find(|t| t.center[0] > 100)
        .expect("the new town");
    assert_eq!(far.lineage, "clan");
    assert_ne!(far.id, sim.settlements.towns[0].id);
}

#[test]
fn buildings_get_their_town_as_parent_and_keep_to_its_zones() {
    let mut sim = clan_sim(30, TOWN_TIER);
    sim.tribes.enter_era("clan".into(), Era::Bronze);
    tick_towns(&mut sim);
    for _ in 0..60 {
        tick_towns(&mut sim);
        tick_buildings_construct(&mut sim);
        arrive_at_planned_sites(&mut sim);
        for building in sim.settlements.buildings.iter_mut() {
            building.condition = 1.0;
        }
    }
    let town = sim.settlements.towns[0].clone();
    assert!(
        sim.settlements.buildings.len() >= 5,
        "the clan builds, {} stand",
        sim.settlements.buildings.len()
    );
    for b in &sim.settlements.buildings {
        assert_eq!(
            b.town,
            Some(town.id),
            "{:?} at {},{} has its town",
            b.kind,
            b.x,
            b.y
        );
    }
    let counts = town_counts(&sim);
    assert_eq!(counts.without_town, 0);
    assert!(
        counts.outside_zone * 10 <= counts.buildings,
        "most buildings keep to their zone: {counts:?}"
    );
}

#[test]
fn an_old_save_gets_anchors_and_parents_on_load() {
    let mut sim = clan_sim(12, TOWN_TIER);
    let mut hut = Building::new(7, BuildingKind::Hut, 49, 52, Some("clan".into()), 0);
    hut.condition = 1.0;
    sim.settlements.buildings.push(hut);
    let mut value = serde_json::to_value(sim.to_save_state()).expect("save state as a value");
    let object = value.as_object_mut().expect("object");
    object.remove("towns");
    object.remove("next_town_id");
    let loaded: SaveState = serde_json::from_value(value).expect("an old save parses");
    let back = Simulation::from_save(0x70_4E, loaded);
    assert_eq!(back.settlements.towns.len(), 1, "the clan gets an anchor");
    assert!(!back.settlements.towns[0].planned, "no paving happens on load");
    assert_eq!(
        back.settlements.buildings[0].town,
        Some(back.settlements.towns[0].id)
    );
    assert!(back.settlements.next_town_id > back.settlements.towns[0].id);
}

#[test]
fn an_old_plaza_becomes_a_planned_town_with_an_id() {
    let mut value = serde_json::to_value(clan_sim(12, TOWN_TIER).to_save_state()).expect("a value");
    let object = value.as_object_mut().expect("object");
    object.remove("towns");
    object.remove("next_town_id");
    object.insert(
        "town_plazas".into(),
        serde_json::json!([{"lineage": "clan", "center": [50, 50], "streets": [[52, 50]]}]),
    );
    let loaded: SaveState = serde_json::from_value(value).expect("an old save parses");
    let back = Simulation::from_save(0x70_4E, loaded);
    assert_eq!(back.settlements.towns.len(), 1);
    assert!(back.settlements.towns[0].planned);
    assert_eq!(back.settlements.towns[0].center, [50, 50]);
    assert!(back.settlements.towns[0].id > 0);
}

#[test]
fn homes_stand_along_the_streets_and_keep_off_the_plaza() {
    let mut sim = clan_sim(12, TOWN_TIER);
    tick_towns(&mut sim);
    for _ in 0..60 {
        tick_buildings_construct(&mut sim);
        arrive_at_planned_sites(&mut sim);
        // Workers finish each project between passes, so the next pass can start another.
        for building in sim.settlements.buildings.iter_mut() {
            building.condition = 1.0;
        }
    }
    let town = sim.settlements.towns[0].clone();
    let homes: Vec<Building> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| HOME_KINDS.contains(&b.kind))
        .cloned()
        .collect();
    assert!(homes.len() >= 3, "the clan builds homes, {} stand", homes.len());
    let mut on_street = 0;
    for home in &homes {
        let (w, h) = home.footprint();
        for y in home.y..home.y + i32::from(h) {
            for x in home.x..home.x + i32::from(w) {
                assert!(!in_plaza(&town, x, y), "a home covers the plaza at {x},{y}");
                assert!(
                    !town.streets.contains(&[x, y]),
                    "a home covers a street at {x},{y}"
                );
            }
        }
        let beside_street = (home.x - 1..=home.x + i32::from(w))
            .flat_map(|x| (home.y - 1..=home.y + i32::from(h)).map(move |y| (x, y)))
            .any(|(x, y)| town.streets.contains(&[x, y]));
        if beside_street {
            on_street += 1;
        }
    }
    assert!(
        on_street * 2 >= homes.len(),
        "most homes front a street: {on_street} of {}",
        homes.len()
    );
}

#[test]
fn a_mining_town_raises_its_quarry_and_a_farming_town_its_granary() {
    use crate::sim::settlements::town_roles::TownRole;
    let mut sim = clan_sim(12, TOWN_TIER);
    sim.tribes.enter_era("clan".into(), Era::Bronze);
    for y in 30..=70 {
        for x in 30..=70 {
            if !(40..=60).contains(&x) || !(40..=60).contains(&y) {
                sim.grid.set(x, y, Tile::Rock);
            }
        }
    }
    tick_towns(&mut sim);
    assert_eq!(sim.settlements.towns[0].role, TownRole::Mining);
    assert_eq!(
        role_targets(&sim, "clan", Age::Bronze, false),
        vec![(0, BuildingKind::Quarry)]
    );
    sim.settlements.towns[0].role = TownRole::Farming;
    assert_eq!(
        role_targets(&sim, "clan", Age::Bronze, false),
        vec![(0, BuildingKind::Granary)]
    );
    assert!(role_targets(&sim, "clan", Age::Stone, false).is_empty());
    sim.settlements.towns[0].role = TownRole::Mining;
    let mut started = Vec::new();
    for _ in 0..30 {
        sim.settlements.towns[0].role = TownRole::Mining;
        sim.settlements.towns[0].role_tick = sim.tick_count.max(1);
        tick_buildings_construct(&mut sim);
        arrive_at_planned_sites(&mut sim);
        for building in sim.settlements.buildings.iter_mut() {
            building.condition = 1.0;
        }
        sim.tick_count += 240;
        started = sim.settlements.buildings.iter().map(|b| b.kind).collect();
        if started.contains(&BuildingKind::Quarry) {
            break;
        }
    }
    assert!(started.contains(&BuildingKind::Quarry), "built {started:?}");
    assert!(sim.war.diplomacy().stats.role_buildings >= 1);
}

#[test]
fn civic_buildings_take_the_corners_of_the_plaza() {
    let mut sim = clan_sim(12, TOWN_TIER);
    tick_towns(&mut sim);
    let town = sim.settlements.towns[0].clone();
    let [cx, cy] = town.center;
    let (w, h) = BuildingKind::Temple.footprint();
    let mut corners = Vec::new();
    for k in 0..4 {
        let (x, y) = civic_anchors(&sim, "clan", BuildingKind::Temple)[0];
        for ty in y..y + i32::from(h) {
            for tx in x..x + i32::from(w) {
                assert!(
                    !in_plaza(&town, tx, ty),
                    "a corner building covers the plaza at {tx},{ty}"
                );
                assert!(
                    tx != cx && ty != cy,
                    "a corner building covers a street at {tx},{ty}"
                );
            }
        }
        corners.push((x, y));
        sim.settlements.buildings.push(Building::new(
            k + 1,
            BuildingKind::Temple,
            x,
            y,
            Some("clan".into()),
            0,
        ));
    }
    let distinct: HashSet<(i32, i32)> = corners.iter().copied().collect();
    assert_eq!(distinct.len(), 4, "four corners, four sites: {corners:?}");
}

#[test]
fn a_town_survives_a_save_and_load() {
    let mut sim = clan_sim(12, TOWN_TIER);
    tick_towns(&mut sim);
    let json = serde_json::to_string(&sim.to_save_state()).expect("save state serialises");
    let loaded: SaveState = serde_json::from_str(&json).expect("save state parses");
    let back = Simulation::from_save(0x70_4E, loaded);
    assert_eq!(back.settlements.towns, sim.settlements.towns);
}

#[test]
fn a_lineage_that_dies_out_loses_its_plaza_record() {
    let mut sim = clan_sim(12, TOWN_TIER);
    tick_towns(&mut sim);
    let center = sim.settlements.towns[0].center;
    for org in sim.organisms.iter_mut() {
        org.alive = false;
    }
    tick_towns(&mut sim);
    assert!(sim.settlements.towns.is_empty());
    assert_eq!(
        sim.grid.road_at(center[0], center[1]),
        ROAD_TRACK,
        "the paving stays on the map"
    );
    assert_ne!(sim.grid.road_at(center[0], center[1]), ROAD_NONE);
}

#[test]
fn no_town_is_founded_out_at_sea_and_old_ones_are_forgotten() {
    let mut sim = clan_sim(12, TOWN_TIER);
    for x in 180..=240 {
        for y in 180..=240 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    for org in &mut sim.organisms {
        (org.home_x, org.home_y) = (210.0, 210.0);
    }
    tick_towns(&mut sim);
    assert!(sim.settlements.towns.is_empty(), "{:?}", sim.settlements.towns);

    let sea = Town {
        id: 1,
        lineage: "clan".into(),
        center: [210, 210],
        ..Default::default()
    };
    let square = Town {
        id: 2,
        center: [50, 50],
        ..sea.clone()
    };
    sim.grid.set(50, 50, Tile::Water);
    sim.settlements.towns = vec![sea, square];
    sim.settlements.next_town_id = 3;
    let mut store = Building::new(7, BuildingKind::Hut, 52, 52, Some("clan".into()), 0);
    store.town = Some(1);
    sim.settlements.buildings = vec![store].into();
    settle_loaded_towns(&mut sim);
    assert_eq!(
        sim.settlements.buildings[0].town,
        Some(2),
        "its building joins the town nearby"
    );
    let kept: Vec<u32> = sim.settlements.towns.iter().map(|t| t.id).collect();
    assert_eq!(kept, [2], "a well in the square does not make a town a sea town");
}

#[test]
fn an_older_world_opens_with_its_sea_homes_brought_ashore() {
    let mut sim = clan_sim(4, TOWN_TIER);
    for x in 71..=330 {
        for y in 10..=130 {
            sim.grid.set(x, y, Tile::Water);
        }
    }
    // One home a short way off the coast, one too far out for any shore, one inland by a pond.
    sim.grid.set(40, 40, Tile::Water);
    let homes = [(90.0, 50.0), (200.0, 60.0), (40.0, 40.0), (45.0, 45.0)];
    let mut unborn = person("unborn".to_string(), "Child", "clan", (48.0, 48.0), 0, 20_000);
    unborn.alive = false;
    unborn.age = 0;
    unborn.parent_id = sim.organisms[0].id.to_string();
    unborn.father_id = Some(sim.organisms[1].id.to_string());
    (unborn.home_x, unborn.home_y) = homes[0];
    sim.organisms.push(unborn);
    for (org, home) in sim.organisms.iter_mut().zip(homes) {
        (org.home_x, org.home_y) = home;
    }
    let json = serde_json::to_string(&sim.to_save_state()).expect("save state serialises");
    let loaded: SaveState = serde_json::from_str(&json).expect("save state parses");
    let back = Simulation::from_save(0x70_4E, loaded);
    let home = |i: usize| (back.organisms[i].home_x, back.organisms[i].home_y);
    let (x, y) = home(0);
    assert!(
        (60.0..=70.0).contains(&x) && (45.0..=55.0).contains(&y),
        "{x},{y} is the shore nearby"
    );
    assert_eq!(
        home(1),
        (sim.organisms[1].x, sim.organisms[1].y),
        "home is where they stand"
    );
    assert_eq!(home(2), homes[2], "a pond by the door moves nobody");
    assert_eq!(home(3), homes[3]);
    let unborn = back
        .organisms
        .iter()
        .position(|o| o.id == *"unborn")
        .expect("still on the way");
    assert_eq!(home(unborn), home(0), "a child on the way moves with its mother");
}
