use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;

fn adult(sim: &mut Simulation, i: usize, x: f32, y: f32) {
    let o = &mut sim.organisms[i];
    o.alive = true;
    o.x = x;
    o.y = y;
    o.lineage_id = "clan".into();
    o.age = 2000;
    o.max_age = 4000;
    o.energy = 0.9;
    o.hydration = 0.9;
    o.fear_level = 0.0;
    o.journey = None;
    o.wander_target = None;
}

#[test]
fn an_idle_adult_beside_a_leader_on_a_journey_sets_out_for_the_same_place() {
    let mut sim = Simulation::new(93);
    sim.organisms.truncate(3);
    let (leader, follower) = (0, 1);
    adult(&mut sim, leader, 100.0, 100.0);
    adult(&mut sim, follower, 103.0, 100.0);
    sim.organisms[leader].office.lead(true);
    sim.organisms[leader].begin_journey((140, 100), "exploring distant land", 4000);
    sim.tick_count = 4000 + follower as u64;
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    sim.fall_in_behind_leader(follower, &spatial);

    let journey = sim.organisms[follower]
        .journey
        .clone()
        .expect("the follower sets out");
    assert_eq!(journey.target, (140, 100));
    assert!(journey.description.starts_with("travelling behind"));
}

#[test]
fn care_visits_and_expired_expeditions_never_recruit_followers() {
    let mut s = Simulation::new(93);
    s.organisms.truncate(2);
    adult(&mut s, 0, 100., 100.);
    adult(&mut s, 1, 101., 100.);
    s.tick_count = 4001;
    s.organisms[0].office.lead(true);
    let spatial = SpatialIndex::build(&s.organisms, 10);
    for (label, when) in [
        ("visiting family", 4000),
        ("chasing a thief", 4000),
        ("on an expedition", 0),
    ] {
        s.organisms[0].begin_journey((130, 100), label, when);
        s.fall_in_behind_leader(1, &spatial);
        assert!(s.organisms[1].journey.is_none());
    }
}

#[test]
fn long_expeditions_require_supplies_and_a_willing_companion() {
    let mut s = Simulation::new(94);
    s.organisms.truncate(2);
    adult(&mut s, 0, 100., 100.);
    adult(&mut s, 1, 101., 100.);
    s.tick_count = 4001;
    s.organisms[0].office.lead(true);
    let id = s.organisms[0].id.to_string();
    s.organisms[0].begin_journey((180, 100), "on an expedition", 4000);
    let spatial = SpatialIndex::build(&s.organisms, 10);
    s.organisms[1].traits.curiosity = 0.1;
    s.organisms[1].belongings.set_water(0);
    s.fall_in_behind_leader(1, &spatial);
    assert!(s.organisms[1].journey.is_none());
    s.organisms[1].belongings.set_food(2);
    s.organisms[1].belongings.set_water(2);
    s.organisms[1].org_trust.insert(id.clone(), -0.4);
    s.fall_in_behind_leader(1, &spatial);
    assert!(s.organisms[1].journey.is_none());
    s.organisms[1].org_trust.insert(id, 0.6);
    s.fall_in_behind_leader(1, &spatial);
    assert_eq!(s.organisms[1].journey.as_ref().unwrap().target, (180, 100));
}

#[test]
fn a_leader_who_is_not_travelling_leaves_the_others_alone() {
    let mut sim = Simulation::new(93);
    sim.organisms.truncate(3);
    let (leader, follower) = (0, 1);
    adult(&mut sim, leader, 100.0, 100.0);
    adult(&mut sim, follower, 103.0, 100.0);
    sim.organisms[leader].office.lead(true);
    sim.tick_count = 4000 + follower as u64;
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    sim.fall_in_behind_leader(follower, &spatial);

    assert!(sim.organisms[follower].journey.is_none());
}
