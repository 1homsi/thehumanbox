use super::*;
use crate::sim::simulation::Simulation;
use crate::world::grid::WorldGrid;

/// Grass with a river `width` tiles across from x = 101, and one person on its west bank who is bound
/// for the far side.
fn riverside(width: i32) -> Simulation {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    sim.transport.vehicles.clear();
    sim.settlements.buildings_mut().clear();
    sim.nature.weather_mut().kind = 0;
    sim.tick_count = 1_000;
    for y in 80..=120 {
        for x in 80..=130 {
            let i = WorldGrid::idx(x, y);
            sim.grid.set(x, y, Tile::Grass);
            (sim.grid.hazard[i], sim.grid.depth[i]) = (0.0, 0.0);
        }
        for x in 101..101 + width {
            sim.grid.set(x, y, Tile::Water);
            sim.grid.depth[WorldGrid::idx(x, y)] = 0.8;
        }
    }
    sim.organisms.truncate(8);
    let tribe = sim.organisms[0].lineage_id;
    for o in &mut sim.organisms {
        (o.x, o.y, o.home_x, o.home_y) = (90.0, 90.0, 90.0, 90.0);
        (o.age, o.max_age, o.lineage_id) = (6_000, 20_000, tribe);
        (o.energy, o.health, o.hydration, o.fear_level) = (0.9, 1.0, 1.0, 0.0);
        (o.wander_target, o.intent, o.journey) = (None, None, None);
    }
    (sim.organisms[0].x, sim.organisms[0].y) = (100.0, 100.0);
    sim.organisms[0].wander_target = Some((118, 100));
    sim
}

#[test]
fn someone_with_a_canoe_crosses_a_river_and_someone_without_does_not() {
    let mut sim = riverside(3);
    assert!(sim.own_boat_action(0).is_none());
    assert!(sim.leave_boat(0, false));
    let (_, thought, origin) = sim.own_boat_action(0).expect("they have a boat here");
    assert_eq!((thought.as_deref(), origin), (Some("paddling across"), ORIGIN));
    assert_eq!((sim.organisms[0].x, sim.organisms[0].y), (104.0, 100.0));
    let boat = &sim.transport.vehicles[0];
    assert_eq!((boat.x, boat.y), (104, 100), "the boat is on the far bank now");
    // A neighbour may take it only while its keeper is away, and a stranger never.
    sim.tick_count += 1_000;
    let o = &mut sim.organisms[1];
    (o.x, o.y, o.wander_target) = (104.0, 100.0, Some((82, 100)));
    assert!(sim.own_boat_action(1).is_none());
    (sim.organisms[0].x, sim.organisms[0].y) = (120.0, 100.0);
    let tribe = sim.organisms[1].lineage_id;
    sim.organisms[1].lineage_id = "strangers".into();
    assert!(sim.own_boat_action(1).is_none());
    sim.organisms[1].lineage_id = tribe;
    assert!(sim.own_boat_action(1).is_some());
    assert_eq!(sim.organisms[1].x, 100.0);
}

#[test]
fn a_boatbuilder_stopped_by_a_river_builds_and_crosses() {
    for (wood, knows, crosses) in [(1, true, true), (0, true, false), (1, false, false)] {
        let mut sim = riverside(2);
        let o = &mut sim.organisms[0];
        *o.knowledge.discoveries_mut() = Default::default();
        o.belongings.set_wood(wood);
        if knows {
            o.discover("raft");
        }
        assert_eq!(sim.own_boat_action(0).is_some(), crosses, "{wood} wood, {knows}");
        assert_eq!(sim.transport.vehicles.len(), usize::from(crosses));
        assert_eq!(sim.organisms[0].belongings.wood(), wood - u8::from(crosses));
    }
    let mut sim = riverside(2);
    sim.organisms[0].discover("raft");
    sim.organisms[0].belongings.set_wood(1);
    sim.organisms[0].wander_target = Some((90, 100));
    assert!(sim.own_boat_action(0).is_none(), "nothing over there for them");
}

#[test]
fn a_boat_waits_out_a_storm_and_does_not_reach_across_a_lake() {
    let mut sim = riverside(3);
    assert!(sim.leave_boat(0, false));
    sim.nature.weather_mut().kind = 2;
    assert!(sim.own_boat_action(0).is_none(), "nobody paddles in a storm");
    let mut lake = riverside(9);
    assert!(!lake.leave_boat(0, false), "no far bank to reach");
}

#[test]
fn a_child_at_the_boat_comes_along() {
    let mut sim = riverside(2);
    assert!(sim.leave_boat(0, true));
    let id = sim.organisms[0].id.to_string();
    let child = &mut sim.organisms[1];
    (child.x, child.y, child.age, child.parent_id) = (99.0, 100.0, 1_200, id);
    assert!(sim.own_boat_action(0).is_some());
    assert_eq!(sim.organisms[1].x, 103.0);
}

#[test]
fn storms_wreck_boats_and_a_family_inherits_one() {
    let mut sim = riverside(3);
    assert!(sim.leave_boat(0, true));
    let id = sim.organisms[0].id.to_string();
    sim.organisms[1].parent_id = id;
    sim.organisms[0].alive = false;
    sim.tick_count = 1_200;
    sim.tick_own_boats();
    let keeper = sim.transport.vehicles[0].keeper.clone().expect("still kept");
    assert_eq!(keeper.id, sim.organisms[1].id.to_string());
    sim.nature.weather_mut().kind = 2;
    for _ in 0..400 {
        sim.tick_count += LOOK_AFTER_EVERY;
        sim.transport.vehicles.iter_mut().for_each(|v| {
            if let Some(k) = &mut v.keeper {
                k.built = sim.tick_count;
            }
        });
        sim.tick_own_boats();
    }
    assert!(sim.transport.vehicles.is_empty(), "no boat outlasts every storm");
    assert_eq!(sim.nature.waters().stats.boats_wrecked, 1);
}

#[test]
fn a_boat_and_its_keeper_survive_a_save() {
    let mut sim = riverside(3);
    assert!(sim.leave_boat(0, false));
    let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
    let loaded = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
    assert_eq!(
        loaded.transport.vehicles[0].keeper,
        sim.transport.vehicles[0].keeper
    );
}

#[test]
fn a_paddle_counts_when_a_boat_is_built() {
    for (width, paddle, crosses) in [(5, true, true), (5, false, false), (7, true, false)] {
        let mut sim = riverside(width);
        let o = &mut sim.organisms[0];
        *o.knowledge.discoveries_mut() = Default::default();
        o.discover("canoe");
        o.belongings.set_wood(1);
        if paddle {
            o.discover("paddle");
        }
        assert_eq!(
            sim.own_boat_action(0).is_some(),
            crosses,
            "{width} wide, paddle {paddle}"
        );
    }
}

#[test]
fn a_boat_that_cannot_make_the_crossing_does_not_hide_one_that_can() {
    let mut sim = riverside(4);
    assert!(sim.leave_boat(0, false));
    let mut raft = sim.transport.vehicles[0].clone();
    raft.id += 1;
    raft.keeper = Some(Keeper {
        id: "someone far away".into(),
        raft: true,
        built: 0,
    });
    sim.transport.vehicles.insert(0, raft);
    assert!(
        sim.own_boat_action(0).is_some(),
        "the raft is too short for this river"
    );
    assert_eq!(sim.organisms[0].x, 105.0);

    let mut sim = riverside(3);
    assert!(sim.leave_boat(0, false));
    let mut wet = sim.transport.vehicles[0].clone();
    wet.id += 1;
    wet.ready_tick = sim.tick_count + 100;
    sim.transport.vehicles.insert(0, wet);
    assert!(sim.own_boat_action(0).is_some(), "the first boat is not ready");
}

#[test]
fn nobody_leaves_a_ferry_for_a_boat_beside_it() {
    let mut sim = riverside(2);
    assert!(sim.leave_boat(0, true));
    let (parent, id) = (sim.organisms[0].id.to_string(), sim.organisms[1].id.to_string());
    let child = &mut sim.organisms[1];
    (child.x, child.y, child.age, child.parent_id) = (99.0, 100.0, 1_200, parent.clone());
    let mut ferry = sim.transport.vehicles[0].clone();
    (ferry.id, ferry.keeper, ferry.occupants) = (ferry.id + 1, None, vec![id]);
    sim.transport.vehicles.push(ferry);
    sim.transport.vehicles[1].occupants.push(parent);
    assert!(sim.own_boat_action(0).is_none(), "they are aboard themselves");
    sim.transport.vehicles[1].occupants.pop();
    assert!(sim.own_boat_action(0).is_some());
    assert_eq!(sim.organisms[1].x, 99.0, "the child stays aboard the ferry");
    assert_eq!(sim.nature.waters().stats.passengers, 0);
}

#[test]
fn a_keeper_is_found_again_when_the_population_list_shifts() {
    let mut sim = riverside(3);
    assert!(sim.leave_boat(0, true));
    assert!(sim.keeper_about(0));
    sim.organisms[0].x = 10.0;
    assert!(!sim.keeper_about(0), "walked away in the same tick");
    sim.organisms[0].x = 100.0;
    sim.tick_count += 1;
    sim.organisms.swap(0, 1);
    assert!(
        sim.keeper_about(0),
        "still beside the boat, further down the list"
    );
    sim.organisms[1].alive = false;
    assert!(!sim.keeper_about(0), "dead");
    sim.tick_count += 1;
    sim.organisms.truncate(1);
    assert!(!sim.keeper_about(0), "gone from the list");
}

#[test]
fn a_keeper_who_shares_an_id_with_someone_dead_is_still_about() {
    let mut sim = riverside(3);
    assert!(sim.leave_boat(0, true));
    sim.organisms.swap(0, 1);
    sim.organisms[0].id = sim.organisms[1].id;
    sim.organisms[0].alive = false;
    assert!(sim.keeper_about(0));
    // The same when the other one joins the population later in the tick.
    sim.tick_count += 1;
    let keeper = sim.organisms.remove(1);
    assert!(!sim.keeper_about(0));
    sim.organisms.push(keeper);
    assert!(sim.keeper_about(0));
}
