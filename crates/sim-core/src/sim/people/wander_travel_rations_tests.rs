use super::*;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;

fn winter() -> Simulation {
    let mut s = Simulation::new(42);
    s.tick_count = 2 * SEASON_LENGTH;
    s.nature.set_hard_winter(false);
    s.settlements.buildings_mut().clear();
    let o = &mut s.organisms[0];
    o.x = 100.;
    o.y = 100.;
    o.belongings.set_food(0);
    o.belongings.tools_mut().clear();
    o.journey = None;
    o.wander_target = None;
    s
}

#[test]
fn pack_only_the_shortfall_and_leave_village_rations() {
    let mut s = winter();
    s.nature.set_hard_winter(true);
    let o = &mut s.organisms[0];
    o.belongings.set_food(1);
    o.belongings.tools_mut().insert("winter_provisions".into(), 1);
    let mut store = Building::new(
        1,
        BuildingKind::Granary,
        101,
        100,
        Some(o.lineage_id.to_string()),
        0,
    );
    store.condition = 1.;
    store.stock = 5;
    s.settlements.buildings_mut().push(store);
    set_out_to_explore(&mut s, 0, (220, 100));
    assert!(s.organisms[0].journey.is_none());
    assert_eq!(s.settlements.buildings()[0].stock, 5);
    s.settlements.buildings_mut()[0].stock = 6;
    s.organisms[0].route.borrow_mut().mark_blocked((220, 100));
    set_out_to_explore(&mut s, 0, (220, 100));
    assert_eq!(s.settlements.buildings()[0].stock, 6);
    set_out_to_explore(&mut s, 0, (100, 220));
    assert_eq!(s.organisms[0].journey.as_ref().unwrap().target, (100, 220));
    assert_eq!(s.organisms[0].belongings.food(), 3);
    assert_eq!(s.organisms[0].belongings.tools()["winter_provisions"], 1);
    assert_eq!(s.settlements.buildings()[0].stock, 4);
}

#[test]
fn winter_explorers_cannot_draw_from_remote_foreign_or_ruined_stores() {
    let mut s = winter();
    let owner = s.organisms[0].lineage_id;
    for (id, x, lid, damage) in [
        (1, 105, owner, 0.),
        (2, 101, "other".into(), 0.),
        (3, 100, owner, 1.),
    ] {
        let mut b = Building::new(id, BuildingKind::Granary, x, 100, Some(lid.to_string()), 0);
        b.condition = 1.;
        b.damage = damage;
        b.stock = 20;
        s.settlements.buildings_mut().push(b);
    }
    set_out_to_explore(&mut s, 0, (180, 100));
    assert!(s.organisms[0].journey.is_none());
    assert!(s.settlements.buildings().iter().all(|b| b.stock == 20));
    s.organisms[0]
        .belongings
        .tools_mut()
        .insert("winter_provisions".into(), 2);
    set_out_to_explore(&mut s, 0, (180, 100));
    assert!(s.organisms[0].journey.is_some());
    assert_eq!(s.organisms[0].belongings.food(), 0);
}

#[test]
fn summer_exploration_does_not_require_a_granary() {
    let mut s = winter();
    s.tick_count = 0;
    set_out_to_explore(&mut s, 0, (180, 100));
    assert!(s.organisms[0].journey.is_some());
    assert_eq!(s.organisms[0].belongings.food(), 0);
}

#[test]
fn a_raced_world_does_not_send_everyone_exploring_every_turn() {
    let mut s = Simulation::new(42);
    s.pace.set_stride(256);
    crate::sim::beat::set_span(256);
    let mut set_out = 0;
    for turn in 1..=128u64 {
        s.tick_count = turn * s.turn_every();
        for i in 0..8 {
            let o = &mut s.organisms[i];
            (o.age, o.max_age, o.energy, o.hydration) = (2500, 6000, 0.9, 0.9);
            (o.traits.curiosity, o.fear_level, o.settled_until) = (0.8, 0., 0);
            (o.journey, o.wander_target) = (None, None);
            o.belongings.set_food(9);
            s.pick_a_walk(i);
            let trip = s.organisms[i].journey.as_ref();
            set_out += u32::from(trip.is_some_and(|j| j.description == "exploring distant land"));
        }
    }
    crate::sim::beat::set_span(1);
    assert!((30..=200).contains(&set_out), "{set_out} trips in 1024 turns");
}
