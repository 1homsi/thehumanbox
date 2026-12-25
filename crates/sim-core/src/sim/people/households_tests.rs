use super::*;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{grass_patch, index_of};

fn person(sim: &mut Simulation, i: usize, x: f32, y: f32, age: u32) {
    let o = &mut sim.organisms[i];
    o.alive = true;
    o.x = x;
    o.y = y;
    o.age = age;
    o.max_age = 4000;
    o.home_x = x;
    o.home_y = y;
    o.energy = 0.9;
    o.belongings.set_food(0);
    o.belongings.set_water(0);
    o.last_fed_kin = 0;
    o.health = 1.;
    o.intent = None;
    o.hydration = 0.9;
    o.fear_level = 0.0;
    o.journey = None;
    o.wander_target = None;
}

fn family() -> Simulation {
    let mut s = Simulation::new(99);
    s.organisms.truncate(3);
    person(&mut s, 0, 100., 100., 2000);
    person(&mut s, 1, 101., 100., 3200);
    person(&mut s, 2, 102., 100., 3200);
    s.organisms[0].parent_id = s.organisms[1].id.to_string();
    s.organisms[0].father_id = Some(s.organisms[2].id.to_string());
    s.tick_count = 4500;
    s
}

#[test]
fn reachable_need_beats_family_order_and_sharing_conserves_energy() {
    let mut s = family();
    s.organisms[1].energy = 0.05;
    s.organisms[1].x = 150.;
    s.organisms[2].energy = 0.2;
    s.organisms[0].energy = 0.62;
    let ids = index_of(&s);
    s.household_care(0, &ids);
    assert_eq!(s.organisms[1].energy, 0.05);
    assert_eq!(s.organisms[0].energy, RESERVE);
    assert!((s.organisms[2].energy - 0.27).abs() < 1e-6);
}

#[test]
fn the_store_beside_a_family_is_the_same_one_a_full_scan_finds() {
    // The search as it was before it used the position index.
    fn scan(s: &Simulation, at: (i32, i32), lineage: crate::intern::Sym) -> Option<usize> {
        s.settlements
            .buildings()
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                b.owner_lineage == Some(lineage)
                    && b.stock > 0
                    && matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
                    && b.is_operational()
                    && b.damage < 0.5
                    && chebyshev(at, (b.x, b.y)) <= 2
            })
            .min_by_key(|(_, b)| (std::cmp::Reverse(b.stock), b.id))
            .map(|(i, _)| i)
    }
    let mut s = family();
    s.settlements.buildings_mut().clear();
    for n in 0..60u32 {
        let kind = [
            BuildingKind::Granary,
            BuildingKind::Warehouse,
            BuildingKind::Bakery,
        ][n as usize % 3];
        let (x, y) = (100 + (n * 7 % 20) as i32, 100 + (n * 11 % 18) as i32);
        let owner = if n % 5 == 0 { "elm" } else { "oak" };
        let mut b =
            crate::sim::settlements::buildings::Building::new(200 - n, kind, x, y, Some(owner.into()), 0);
        b.condition = 1.;
        b.damage = if n % 8 == 0 { 0.6 } else { 0. };
        b.stock = n % 4;
        s.settlements.buildings_mut().push(b);
    }
    let mut found = 0;
    for x in 95..125 {
        for y in 95..122 {
            let store = fullest_store_beside(&s, (x, y), "oak".into());
            assert_eq!(store, scan(&s, (x, y), "oak".into()), "at {x},{y}");
            found += usize::from(store.is_some());
        }
    }
    assert!(found > 100, "a store was beside them {found} times");
}

#[test]
fn child_asks_the_parent_who_has_water_then_waits_for_food() {
    let mut s = family();
    s.organisms[0].age = 300;
    s.organisms[0].energy = 0.25;
    s.organisms[0].hydration = 0.1;
    s.organisms[2].belongings.set_water(1);
    s.organisms[2].belongings.set_food(1);
    let ids = index_of(&s);
    s.household_care(0, &ids);
    assert_eq!(s.organisms[2].belongings.water(), 0);
    assert!(s.organisms[0].hydration > 0.5);
    assert_eq!(s.organisms[0].energy, 0.25);
    s.organisms[1].alive = false;
    s.tick_count += CARE_STEP;
    s.household_care(0, &ids);
    assert_eq!(s.organisms[2].belongings.food(), 1);
    s.tick_count += 60;
    s.household_care(0, &ids);
    assert_eq!(s.organisms[2].belongings.food(), 0);
    assert!(s.organisms[0].energy > HUNGRY);
    assert!(s.organisms[0].life_log.iter().any(|e| e.category == "care"));
}

#[test]
fn a_local_emergency_ration_protects_the_last_meal() {
    use crate::sim::settlements::buildings::Building;
    let mut s = family();
    s.organisms[0].age = 650;
    s.organisms[0].energy = 0.2;
    s.organisms[1].energy = 0.65;
    s.organisms[1].belongings.set_food(1);
    s.organisms[2].alive = false;
    let owner = s.organisms[1].lineage_id.to_string();
    let mut store = Building::new(810, BuildingKind::Granary, 101, 101, Some(owner), 0);
    store.stock = 1;
    store.condition = 1.;
    s.settlements.buildings_mut().clear();
    s.settlements.buildings_mut().push(store);
    let ids = index_of(&s);
    s.settlements.buildings_mut()[0].damage = 0.8;
    s.household_care(0, &ids);
    assert_eq!(s.organisms[0].energy, 0.2);
    s.settlements.buildings_mut()[0].damage = 0.;
    s.household_care(0, &ids);
    assert_eq!(s.organisms[0].energy, 0.5);
    assert_eq!(s.settlements.buildings()[0].stock, 0);
    assert_eq!(s.organisms[1].belongings.food(), 1);
    assert_eq!(s.organisms[1].energy, 0.65);
}

#[test]
fn partner_care_respects_danger_and_personal_supplies() {
    let mut s = family();
    s.organisms[0].partner_id = Some(s.organisms[2].id.to_string());
    s.organisms[0].father_id = None;
    s.organisms[2].age = 1900;
    s.organisms[2].hydration = 0.1;
    s.organisms[0].belongings.set_water(1);
    s.organisms[0].fear_level = 0.8;
    let ids = index_of(&s);
    s.household_care(0, &ids);
    assert_eq!(s.organisms[0].belongings.water(), 1);
    s.organisms[0].fear_level = 0.;
    s.organisms[2].belongings.set_water(1);
    s.household_care(0, &ids);
    assert_eq!(s.organisms[0].belongings.water(), 1);
    s.organisms[2].belongings.set_water(0);
    s.household_care(0, &ids);
    assert_eq!(s.organisms[0].belongings.water(), 0);
    assert!(s.organisms[2].hydration > 0.5);
}

#[test]
fn the_younger_partner_moves_in_with_the_older_one() {
    let mut sim = Simulation::new(97);
    sim.organisms.truncate(2);
    person(&mut sim, 0, 100.0, 100.0, 1500);
    person(&mut sim, 1, 130.0, 100.0, 2600);

    sim.share_home(0, 1);

    assert_eq!((sim.organisms[0].home_x, sim.organisms[0].home_y), (130.0, 100.0));
    assert_eq!((sim.organisms[1].home_x, sim.organisms[1].home_y), (130.0, 100.0));
    assert!(sim.organisms[0]
        .life_log
        .iter()
        .any(|e| e.category == "household"));
}

#[test]
fn a_grown_child_walks_to_a_hungry_elder_parent_and_brings_food() {
    let mut sim = Simulation::new(99);
    sim.organisms.truncate(2);
    grass_patch(&mut sim.grid, 95..=110, 95..=105);
    let (elder, child) = (0, 1);
    person(&mut sim, elder, 100.0, 100.0, 3200);
    person(&mut sim, child, 104.0, 100.0, 2000);
    sim.organisms[elder].energy = 0.2;
    let elder_id = sim.organisms[elder].id;
    sim.organisms[child].parent_id = elder_id.to_string();
    let ids = index_of(&sim);
    // A tick on the child's care cadence.
    sim.tick_count = 15 * 300 + child as u64;

    sim.household_care(child, &ids);
    assert_eq!(sim.organisms[child].wander_target, Some((100, 100)));

    sim.tick_count += 1;
    sim.pick_a_walk(child);
    assert_eq!(sim.organisms[child].wander_target, Some((100, 100)));
    sim.organisms[child].x = 102.0;
    sim.pick_a_walk(child);
    assert!(sim.organisms[child].journey.is_none());
    sim.tick_count += CARE_STEP - 1;
    sim.household_care(child, &ids);
    assert!(sim.organisms[elder].energy > 0.2, "the elder is fed");
    sim.organisms[elder].life_log.clear();
    assert!(sim.organisms[elder].received_care_since(sim.tick_count - 1));
    assert!(!sim.organisms[elder].received_care_since(sim.tick_count));
}
