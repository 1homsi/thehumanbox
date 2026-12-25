use super::*;
use crate::sim::adapters::economy::run;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;

fn ship(s: &mut Simulation, to: [i32; 2], want: u32) -> u32 {
    run(s, |economy, world| {
        ship_surplus(
            economy,
            world,
            "oak",
            "ash",
            [100, 100],
            to,
            want,
            CaravanKind::Relief,
        )
    })
}

#[test]
fn rejected_route_preserves_every_source_and_valid_route_spends_once() {
    let mut s = Simulation::new(91);
    s.settlements.buildings_mut().clear();
    s.organisms.truncate(2);
    s.organisms[0].lineage_id = "oak".into();
    s.organisms[0].belongings.set_food(5);
    s.organisms[0].energy = 0.9;
    s.organisms[0].health = 0.9;
    s.organisms[1].lineage_id = "ash".into();
    let mut store = Building::new(101, BuildingKind::Warehouse, 100, 100, Some("oak".into()), 0);
    store.condition = 1.;
    store.stock = 3;
    s.settlements.buildings_mut().push(store);
    assert_eq!(ship(&mut s, [-1, 5], 8), 0);
    assert_eq!(s.organisms[0].belongings.food(), 5);
    assert_eq!(s.settlements.buildings()[0].stock, 3);
    assert_eq!(ship(&mut s, [120, 100], 8), 6);
    assert_eq!(s.organisms[0].belongings.food(), 1);
    assert_eq!(s.settlements.buildings()[0].stock, 1);
    assert_eq!(s.economy.caravans.last().unwrap().amount, 6);
}

#[test]
fn winter_exports_leave_each_neighborhood_and_household_supplied() {
    let mut s = Simulation::new(42);
    s.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
    s.organisms.truncate(2);
    s.settlements.buildings_mut().clear();
    for o in &mut s.organisms {
        o.lineage_id = "oak".into();
        o.energy = 0.9;
        o.health = 0.9;
        o.belongings.set_food(4);
    }
    s.organisms[1].energy = 0.3;
    for i in 0..2 {
        let mut b = Building::new(
            i,
            BuildingKind::Granary,
            100 + i as i32 * 10,
            100,
            Some("oak".into()),
            0,
        );
        b.condition = 1.;
        b.stock = 6;
        s.settlements.buildings_mut().push(b);
    }
    assert_eq!(larders(&s)["oak"].stock, 7);
    assert_eq!(ship(&mut s, [120, 100], 40), 7);
    assert!(s.settlements.buildings().iter().all(|b| b.stock == 4));
    assert_eq!(
        (s.organisms[0].belongings.food(), s.organisms[1].belongings.food()),
        (2, 3)
    );
    assert_eq!(larders(&s)["oak"].stock, 0);
}

#[test]
fn large_donor_keeps_a_public_reserve_and_food_for_its_hungry() {
    let mut l = Larder {
        pop: 100,
        hungry: 8,
        stock: 40,
        ..Default::default()
    };
    assert_eq!(l.exportable(), 7);
    l.stock = 32;
    assert_eq!(l.exportable(), 0);
}

#[test]
fn a_raced_tribe_counts_as_starving_only_once_its_people_have_looked_for_food() {
    use crate::world::tiles::Tile;
    for (food, hungry) in [(true, 0), (false, 2)] {
        let mut s = Simulation::new(42);
        s.organisms.truncate(2);
        for y in 60..140 {
            for x in 60..140 {
                let ripe = food && (x + y) % 5 == 0;
                s.grid.set(x, y, if ripe { Tile::Food } else { Tile::Grass });
            }
        }
        for (o, x) in s.organisms.iter_mut().zip([98., 104.]) {
            (o.x, o.y, o.water_ticks) = (x, 100., 0);
            o.lineage_id = "oak".into();
            o.belongings.tools_mut().clear();
            (o.energy, o.hydration) = (0.45, 1.0);
            o.belongings.set_food(0);
            o.belongings.set_water(4);
            (o.intent, o.journey, o.wander_target) = (None, None, None);
        }
        assert_eq!(larders(&s)["oak"].hungry, 2, "before they look, food {food}");
        let spatial = crate::sim::spatial::SpatialIndex::build(&s.organisms, 10);
        s.carry_walks(255, &spatial);
        assert_eq!(larders(&s)["oak"].hungry, hungry, "food {food}");
    }
}
