use super::*;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::test_support::{grass_patch, index_of};

/// A small world of grass around (100, 100), with the first four people only,
/// so no stranger is near the test people.
fn open_ground() -> Simulation {
    let mut sim = Simulation::new(61);
    sim.organisms.truncate(4);
    grass_patch(&mut sim.grid, 90..=120, 90..=110);
    sim
}

fn place(sim: &mut Simulation, idx: usize, x: f32, y: f32) {
    let o = &mut sim.organisms[idx];
    o.alive = true;
    o.x = x;
    o.y = y;
    o.energy = 0.9;
    o.hydration = 0.9;
    o.fear_level = 0.0;
    o.journey = None;
    o.wander_target = None;
}

fn make_child(sim: &mut Simulation, child: usize, mother: usize) {
    let mother_id = sim.organisms[mother].id;
    let lineage = sim.organisms[mother].lineage_id;
    let (hx, hy) = (sim.organisms[mother].x, sim.organisms[mother].y);
    let o = &mut sim.organisms[child];
    o.parent_id = mother_id.to_string();
    o.father_id = None;
    o.lineage_id = lineage;
    o.max_age = 4000;
    o.age = 400;
    o.home_x = hx;
    o.home_y = hy;
}

/// A tick that is in the same cadence slot as `idx` for `modulus`, near `base`.
fn cadence_tick(base: u64, modulus: u64, idx: usize) -> u64 {
    base - base % modulus + idx as u64 % modulus
}

#[test]
fn a_child_rejoins_the_nearer_parent_instead_of_chasing_an_expedition() {
    let mut sim = open_ground();
    place(&mut sim, 0, 118., 100.);
    place(&mut sim, 1, 100., 100.);
    place(&mut sim, 2, 106., 100.);
    make_child(&mut sim, 1, 0);
    sim.organisms[1].father_id = Some(sim.organisms[2].id.to_string());
    sim.organisms[0].begin_journey((230, 100), "seeking open land", 5000);
    sim.tick_count = 5000;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let ids = index_of(&sim);
    sim.assign_family_outing(1, &spatial, &ids);
    let target = sim.organisms[1].intent.expect("finish the last few steps").target;
    assert!(chebyshev(target, (106, 100)) <= 1);
    assert!(sim.organisms[1].wander_target.is_none());
    sim.organisms[1].intent = None;
    sim.organisms[1].home_x = 102.;
    sim.organisms[2].alive = false;
    sim.assign_family_outing(1, &spatial, &ids);
    assert!(sim.organisms[1].wander_target.is_none());
}

#[test]
fn a_child_who_has_drifted_off_is_walked_back_beside_its_mother() {
    let mut sim = open_ground();
    let (mother, child) = (0, 1);
    place(&mut sim, mother, 100.0, 100.0);
    place(&mut sim, child, 112.0, 100.0);
    make_child(&mut sim, child, mother);
    sim.tick_count = 5000;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let ids = index_of(&sim);

    sim.assign_family_outing(child, &spatial, &ids);

    let target = sim.organisms[child]
        .wander_target
        .expect("the child is walked back");
    assert!(
        chebyshev(target, (100, 100)) <= 1,
        "target {target:?} is not beside the mother"
    );
}

#[test]
fn a_child_beside_its_mother_plays_with_a_playmate_near_home() {
    let mut sim = open_ground();
    let (mother, child, mate) = (0, 1, 2);
    place(&mut sim, mother, 100.0, 100.0);
    place(&mut sim, child, 101.0, 100.0);
    place(&mut sim, mate, 103.0, 102.0);
    make_child(&mut sim, child, mother);
    make_child(&mut sim, mate, mother);
    sim.organisms[mate].lineage_id = sim.organisms[mother].lineage_id;
    sim.tick_count = cadence_tick(5000, 120, child);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let ids = index_of(&sim);

    sim.assign_family_outing(child, &spatial, &ids);

    assert_eq!(sim.organisms[child].intent.unwrap().target, (103, 102));
    assert_eq!(sim.organisms[child].thought, "playing with friends");
}

#[test]
fn an_orphan_keeps_to_the_family_home() {
    let mut sim = open_ground();
    let child = 1;
    place(&mut sim, child, 120.0, 100.0);
    make_child(&mut sim, child, 0);
    sim.organisms[child].parent_id = "gone".into();
    sim.organisms[child].home_x = 100.0;
    sim.organisms[child].home_y = 100.0;
    sim.tick_count = 5000;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let ids = index_of(&sim);

    sim.assign_family_outing(child, &spatial, &ids);

    let target = sim.organisms[child].wander_target.expect("walks home");
    assert!(chebyshev(target, (100, 100)) <= 1);
}

#[test]
fn a_skilled_elder_by_the_fire_passes_the_old_ways_to_the_children() {
    use crate::organism::skills::Skill;
    let mut sim = open_ground();
    let (elder, child) = (0, 1);
    place(&mut sim, elder, 103.0, 100.0);
    sim.organisms[elder].age = 3000;
    sim.organisms[elder].max_age = 4000;
    sim.organisms[elder].skills = Default::default();
    sim.organisms[elder].skills.set(Skill::Fishing, 0.8);
    make_child(&mut sim, child, elder);
    sim.organisms[child].skills = Default::default();
    sim.organisms[child].x = 104.0;
    sim.organisms[child].y = 101.0;
    sim.grid.set(104, 100, Tile::Campfire);
    let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
    let told = |sim: &Simulation| {
        sim.organisms[child]
            .life_log
            .iter()
            .filter(|e| e.text.starts_with("heard the old ways of fishing from"))
            .count()
    };
    teach_by_the_fire(&mut sim, elder, &spatial);
    assert_eq!(told(&sim), 1, "the first telling is remembered");
    for _ in 0..9 {
        teach_by_the_fire(&mut sim, elder, &spatial);
    }
    let learned = sim.organisms[child].skills.level(Skill::Fishing);
    assert!(learned > 0.01 && learned < 0.8, "{learned}");
    assert_eq!(told(&sim), 1, "and only the first");
}

#[test]
fn an_elder_who_saw_a_drowning_tells_the_children_and_they_grow_wary() {
    use crate::organism::lessons::{Lesson, HEEDED};
    let mut sim = open_ground();
    let (elder, child) = (0, 1);
    place(&mut sim, elder, 103.0, 100.0);
    sim.organisms[elder].age = 3000;
    sim.organisms[elder].max_age = 4000;
    *sim.organisms[elder].knowledge.lessons_mut() = Default::default();
    sim.organisms[elder]
        .knowledge
        .lessons_mut()
        .learn(Lesson::Water, 1.0);
    make_child(&mut sim, child, elder);
    *sim.organisms[child].knowledge.lessons_mut() = Default::default();
    sim.organisms[child].x = 104.0;
    sim.organisms[child].y = 101.0;
    sim.grid.set(104, 100, Tile::Campfire);
    let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
    teach_by_the_fire(&mut sim, elder, &spatial);
    assert!(sim.organisms[child].knowledge.lessons().strength(Lesson::Water) >= HEEDED);
    assert_eq!(
        sim.organisms[elder].thought,
        "telling the children of the drowning"
    );
}

#[test]
fn an_elder_walks_to_the_campfire_after_dark_and_children_there_learn_a_little() {
    let mut sim = open_ground();
    let (elder, child) = (0, 1);
    place(&mut sim, elder, 100.0, 100.0);
    place(&mut sim, child, 110.0, 100.0);
    sim.organisms[elder].age = 3000;
    sim.organisms[elder].max_age = 4000;
    make_child(&mut sim, child, elder);
    sim.grid.set(104, 100, Tile::Campfire);
    let night = 3 * DAY_LENGTH + DAY_LENGTH * 9 / 10;
    sim.tick_count = cadence_tick(night, 90, elder);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let ids = index_of(&sim);

    sim.assign_family_outing(elder, &spatial, &ids);
    assert_eq!(sim.organisms[elder].wander_target, Some((104, 100)));

    // Sitting by the fire, the elder teaches the child nearby.
    sim.organisms[elder].x = 104.0;
    sim.organisms[elder].wander_target = None;
    sim.organisms[child].x = 106.0;
    sim.organisms[child].knowledge.set_literacy(0.0);
    sim.tick_count = cadence_tick(night, 30, elder);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.assign_family_outing(elder, &spatial, &ids);
    assert!(sim.organisms[child].knowledge.literacy() > 0.0);
}

#[test]
fn an_elder_does_not_leave_its_place_for_the_fire_by_day() {
    let mut sim = open_ground();
    let elder = 0;
    place(&mut sim, elder, 100.0, 100.0);
    sim.organisms[elder].age = 3000;
    sim.organisms[elder].max_age = 4000;
    sim.grid.set(104, 100, Tile::Campfire);
    sim.tick_count = cadence_tick(DAY_LENGTH * 3 + 10, 90, elder);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let ids = index_of(&sim);

    sim.assign_family_outing(elder, &spatial, &ids);

    assert!(sim.organisms[elder].wander_target.is_none());
}

#[test]
fn tag_turns_the_chaser_into_the_runner() {
    let mut sim = open_ground();
    for idx in 0..3 {
        place(&mut sim, idx, 100.0 + idx as f32, 100.0);
    }
    make_child(&mut sim, 1, 0);
    make_child(&mut sim, 2, 0);
    sim.tick_count = cadence_tick(5000, 120, 1);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.assign_family_outing(1, &spatial, &index_of(&sim));
    assert_eq!(sim.organisms[2].intent.unwrap().target, (101, 100));
    let tick = sim.tick_count + 1;
    for child in [1, 2] {
        let o = &mut sim.organisms[child];
        o.tick_inner_state(0, false, false, 0, tick, false, &sim.grid);
        assert!(matches!(
            o.pursue(&o.intent.unwrap(), &sim.grid, tick, true),
            crate::organism::mind::Pursuit::Step(_)
        ));
    }
    let escape = sim.organisms[1].intent.unwrap().target;
    assert!(chebyshev(escape, (100, 100)) <= PLAY_RANGE && chebyshev(escape, (102, 100)) >= 2);
}

#[test]
fn partners_walk_abreast_without_interrupting_a_trip() {
    let mut sim = open_ground();
    for i in 0..2 {
        place(&mut sim, i, 100.0, 100.0 + i as f32);
        sim.organisms[i].partner_id = Some(sim.organisms[1 - i].id.to_string());
    }
    let ids = index_of(&sim);
    sim.organisms[1].wander_target = Some((111, 102));
    walk_with_partner(&mut sim, 0, &ids);
    assert_eq!(sim.organisms[0].wander_target, None);
    sim.organisms[1].wander_target = None;
    walk_with_partner(&mut sim, 0, &ids);
    assert_eq!(
        chebyshev(
            sim.organisms[0].intent.unwrap().target,
            sim.organisms[1].intent.unwrap().target
        ),
        1
    );
}

#[test]
fn a_fire_seat_is_an_exact_night_destination() {
    let mut sim = open_ground();
    place(&mut sim, 0, 100., 100.);
    sim.tick_count = DAY_LENGTH * 3 + 450;
    sim.grid.set(104, 100, Tile::Campfire);
    join_fire(&mut sim, 0);
    let walk = sim.organisms[0].intent.unwrap();
    assert!(walk.purpose.fits_night());
    assert_eq!(walk.reach, 0);
    assert_eq!(chebyshev(walk.target, (104, 100)), 1);
}
