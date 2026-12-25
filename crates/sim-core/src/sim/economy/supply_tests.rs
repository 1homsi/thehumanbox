use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::settlements::town::Town;
use crate::sim::settlements::town_roles::TownRole;
use crate::sim::simulation::Simulation;
use crate::sim::war::relations::MemoryKind;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;

fn town(id: u32, lineage: &str, center: [i32; 2]) -> Town {
    Town {
        id,
        lineage: lineage.into(),
        center,
        ..Default::default()
    }
}

fn world(tribes: &[(&str, usize, [i32; 2])]) -> Simulation {
    let mut sim = Simulation::new(43);
    let total: usize = tribes.iter().map(|t| t.1).sum();
    sim.organisms.truncate(total);
    let mut i = 0;
    for &(lineage, n, [x, y]) in tribes {
        for k in 0..n {
            let o = &mut sim.organisms[i];
            o.alive = true;
            o.age = o.max_age / 3;
            o.lineage_id = lineage.into();
            o.x = (x + (k % 3) as i32) as f32;
            o.y = (y + (k / 3) as i32 % 3) as f32;
            o.home_x = o.x;
            o.home_y = o.y;
            o.inv_food = 2;
            o.inv_wood = 1;
            o.inv_stone = 1;
            i += 1;
        }
        sim.tribes
            .lineage_names
            .insert(lineage.into(), format!("{lineage}folk"));
    }
    sim.settlements.towns.clear();
    sim.economy.caravans.clear();
    sim.war.clear_treaties();
    sim.war.clear_battles();
    sim.settlements.buildings.clear();
    sim.transport.road_net = Default::default();
    *sim.war.scenario() = Default::default();
    sim.tribes.crowns = Default::default();
    sim
}

fn granary(sim: &mut Simulation, id: u32, lineage: &str, at: [i32; 2], town: u32, stock: u32) {
    let mut b = Building::new(id, BuildingKind::Granary, at[0], at[1], Some(lineage.into()), 0);
    b.condition = 1.0;
    b.stock = stock;
    b.town = Some(town);
    sim.settlements.buildings.push(b);
}

fn day(sim: &mut Simulation, n: u64) {
    sim.tick_count = SUPPLY_STEP * n + SUPPLY_PHASE;
    sim.tick_supply();
}

fn food_near(sim: &Simulation, at: [i32; 2]) -> u32 {
    sim.organisms
        .iter()
        .filter(|o| o.alive && (o.home_x as i32 - at[0]).abs() <= 3 && (o.home_y as i32 - at[1]).abs() <= 3)
        .map(|o| u32::from(o.inv_food))
        .sum()
}

#[test]
fn mill_and_empty_bakery_order_grain_even_when_households_are_supplied() {
    let (full, bakery) = ([100, 100], [130, 100]);
    let mut sim = world(&[("clan", 6, full), ("clan", 6, bakery)]);
    sim.settlements.towns = vec![town(1, "clan", full), town(2, "clan", bakery)];
    granary(&mut sim, 900, "clan", full, 1, 80);
    granary(&mut sim, 901, "clan", bakery, 2, 0);
    for o in &mut sim.organisms {
        o.inv_food = 3;
    }
    for kind in [BuildingKind::Bakery, BuildingKind::Windmill] {
        let mut b = Building::new(
            901 + sim.settlements.buildings.len() as u32,
            kind,
            130,
            100,
            Some("clan".into()),
            0,
        );
        b.condition = 1.;
        b.town = Some(2);
        sim.settlements.buildings.push(b);
        let n = sim.settlements.buildings.len() as u64;
        day(&mut sim, n);
        if n == 3 {
            assert!(sim.economy.caravans.is_empty());
        }
    }
    assert_eq!(sim.economy.caravans.len(), 1);
    assert_eq!(sim.economy.caravans[0].to, bakery);
    assert_eq!(sim.settlements.buildings[0].stock, 74);
    let arrival = sim.economy.caravans[0].arrives_tick;
    sim.tick_count = arrival + 200;
    while !sim.economy.caravans.is_empty() && sim.tick_count < arrival + 2000 {
        crate::sim::adapters::economy::tick_trade(&mut sim);
        sim.tick_count += 1;
    }
    assert_eq!(sim.war.diplomacy().stats.supply_delivered, 1);
    let tomorrow = sim.tick_count / SUPPLY_STEP + 1;
    day(&mut sim, tomorrow);
    assert_eq!(sim.settlements.buildings[1].stock, 6);
    assert_eq!(food_near(&sim, bakery), 18);
    // Isolate the destination to prove the oven uses the delivered grain.
    sim.settlements.buildings.remove(0);
    let tribe = crate::sim::farming::village_fields::Tribe {
        lineage: "clan".into(),
        members: (6..12).collect(),
        dwellings: vec![(130, 100)],
    };
    crate::sim::settlements::village_stores::bake(&mut sim, &tribe);
    assert_eq!(sim.settlements.buildings[0].stock, 4);
    assert_eq!(sim.settlements.buildings[1].stock, 2);
}

#[test]
fn a_town_with_grain_to_spare_sends_some_to_a_hungry_town_of_its_tribe() {
    let (full, hungry) = ([100, 100], [130, 100]);
    let mut sim = world(&[("clan", 6, full), ("clan", 6, hungry)]);
    sim.settlements.towns = vec![town(1, "clan", full), town(2, "clan", hungry)];
    granary(&mut sim, 900, "clan", [104, 100], 1, 80);
    for o in sim.organisms.iter_mut().filter(|o| o.home_x as i32 >= 120) {
        o.inv_food = 0;
    }
    day(&mut sim, 3);
    let caravan = sim
        .economy
        .caravans
        .iter()
        .find(|c| c.kind == CaravanKind::Supply)
        .cloned()
        .expect("a supply caravan sets out");
    assert_eq!(caravan.cargo, "food");
    assert_eq!((caravan.from, caravan.to), (full, hungry));
    assert!(caravan.amount >= MIN_LOAD);
    assert_eq!(sim.settlements.towns[1].short & 1, 1);
    assert_eq!(sim.settlements.towns[0].spare & 1, 1);
    assert_eq!(sim.war.diplomacy().stats.supply_within, 1);
    let before = food_near(&sim, hungry);
    sim.tick_count = caravan.arrives_tick + 200;
    let amount = caravan.amount;
    while sim.economy.caravans.iter().any(|c| c.kind == CaravanKind::Supply)
        && sim.tick_count < caravan.arrives_tick + 2_000
    {
        crate::sim::adapters::economy::tick_trade(&mut sim);
        sim.tick_count += 1;
    }
    assert!(food_near(&sim, hungry) >= before + amount.min(12));
    assert_eq!(sim.war.diplomacy().stats.supply_delivered, 1);
}

#[test]
fn nothing_goes_to_a_tribe_with_a_grudge_or_further_than_a_cart_goes_off_the_roads() {
    let mut sim = world(&[
        ("east", 6, [100, 100]),
        ("west", 6, [130, 100]),
        ("far", 6, [100, 180]),
    ]);
    sim.settlements.towns = vec![
        town(1, "east", [100, 100]),
        town(2, "west", [130, 100]),
        town(3, "far", [100, 180]),
    ];
    granary(&mut sim, 900, "east", [104, 100], 1, 80);
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id != "east") {
        o.inv_food = 0;
    }
    sim.remember("east", "west", MemoryKind::Raid, -0.6);
    day(&mut sim, 3);
    assert!(sim.economy.caravans.iter().all(|c| c.kind != CaravanKind::Supply));
    *sim.war.scenario() = Default::default();
    sim.tribes.crowns = Default::default();
    for other in ["west", "far"] {
        sim.war.record_treaty(crate::sim::war::warfare::Treaty {
            lineage_a: "east".into(),
            lineage_b: other.into(),
            kind: crate::sim::war::warfare::TreatyKind::Trade,
            signed_tick: 0,
            expires_tick: 1_000_000,
        });
    }
    day(&mut sim, 4);
    let sent: Vec<&str> = sim
        .economy
        .caravans
        .iter()
        .filter(|c| c.kind == CaravanKind::Supply)
        .map(|c| c.receiver_lineage.as_str())
        .collect();
    assert_eq!(sent, vec!["west"]);
}

#[test]
fn the_land_round_a_town_gives_it_its_role_and_its_buildings() {
    let mut sim = world(&[("clan", 9, [100, 100])]);
    sim.settlements.towns = vec![town(1, "clan", [100, 100])];
    for y in 86..=114 {
        for x in 86..=114 {
            sim.grid.set(x, y, Tile::Grass);
            sim.grid.fertility[WorldGrid::idx(x, y)] = 0.0;
            sim.grid.biome[WorldGrid::idx(x, y)] = crate::world::tiles::Biome::Grassland as u8;
        }
    }
    for y in 106..=114 {
        for x in 86..=114 {
            sim.grid.set(x, y, Tile::Rock);
        }
    }
    sim.tick_count = 100;
    sim.score_town_roles();
    assert_eq!(sim.settlements.towns[0].role, TownRole::Mining);
    assert_eq!(sim.home_town_role(0), TownRole::Mining);
    assert_eq!(
        TownRole::Mining.skill(),
        Some(crate::organism::skills::Skill::Quarrying)
    );
    for y in 86..=114 {
        for x in 86..=114 {
            sim.grid.set(x, y, Tile::Grass);
            sim.grid.fertility[WorldGrid::idx(x, y)] = 0.8;
        }
    }
    sim.tick_count = 100 + 5 * DAY_LENGTH;
    sim.score_town_roles();
    assert_eq!(sim.settlements.towns[0].role, TownRole::Farming);
    assert_eq!(sim.war.diplomacy().stats.role_changes, 1);
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("became a farming town")));
}

#[test]
fn a_town_role_is_saved_and_an_old_town_reads_as_mixed() {
    let mut t = town(4, "clan", [10, 10]);
    t.role = TownRole::Harbour;
    t.role_tick = 900;
    t.short = 0b101;
    let back: Town = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
    assert_eq!(back, t);
    let old: Town = serde_json::from_str(r#"{"id":4,"lineage":"clan","center":[10,10]}"#).unwrap();
    assert_eq!(old.role, TownRole::Mixed);
    assert_eq!((old.role_tick, old.short, old.spare), (0, 0, 0));
}
