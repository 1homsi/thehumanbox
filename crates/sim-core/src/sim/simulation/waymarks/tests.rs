use super::*;
use crate::organism::animal::{Animal, AnimalKind};
use crate::sim::actions::try_apply;
use crate::sim::spatial::SpatialIndex;

const CAIRN: usize = 216;
const LANDMARK: usize = 220;
const PEAK: usize = 118;
const RETRACE: usize = 218;

/// A bare plain with `people` grown strangers to the land at (100, 100), all of one tribe, whose home is (40, 100).
fn plain(people: usize) -> Simulation {
    let mut sim = Simulation::new(77);
    sim.organisms.truncate(people);
    assert_eq!(sim.organisms.len(), people);
    sim.animals.clear();
    for x in 20..180 {
        for y in 40..160 {
            sim.grid.set(x, y, Tile::Sand);
            let at = WorldGrid::idx(x, y);
            sim.grid.elevation[at] = 0.3;
            sim.grid.hazard[at] = 0.0;
        }
    }
    let lineage = sim.organisms[0].lineage_id;
    for o in &mut sim.organisms {
        o.alive = true;
        (o.x, o.y) = (100.0, 100.0);
        (o.home_x, o.home_y) = (40.0, 100.0);
        o.max_age = 6000;
        o.age = 2400;
        o.lineage_id = lineage;
        o.inv_stone = 0;
        o.inv_food = 0;
        o.inv_water = 0;
        o.journey = None;
        o.wander_target = None;
        o.food_memory.clear();
        o.water_memory.clear();
        o.danger_memory.clear();
    }
    sim
}

fn act(sim: &mut Simulation, idx: usize, action: usize) -> f32 {
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
    try_apply(sim, idx, action, x, y, &spatial).unwrap_or_default()
}

/// Let everyone look around once, whatever their turn.
fn pass_by(sim: &mut Simulation) {
    for _ in 0..LOOK_EVERY {
        sim.tick_count += 1;
        sim.tick_waymarks(&[]);
    }
}

#[test]
fn a_stranger_at_a_cairn_learns_the_water_and_food_its_builder_knew() {
    let mut sim = plain(2);
    sim.organisms[0].inv_stone = 3;
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    sim.organisms[0].food_memory.insert((92, 97), 0.9);
    sim.organisms[0].food_memory.insert((179, 159), 0.9);
    sim.organisms[1].lineage_id = "strangers".into();
    (sim.organisms[1].x, sim.organisms[1].y) = (150.0, 150.0);
    for _ in 0..256 {
        act(&mut sim, 0, CAIRN);
    }
    assert_eq!(sim.waymarks.len(), 1);
    assert_eq!(sim.organisms[0].inv_stone, 2, "one cairn, one stone");
    pass_by(&mut sim);
    assert!(sim.organisms[1].water_memory.is_empty(), "read from afar");
    (sim.organisms[1].x, sim.organisms[1].y) = (102.0, 101.0);
    pass_by(&mut sim);
    let stranger = &sim.organisms[1];
    assert!(stranger.water_memory.contains_key(&(110, 104)));
    assert!(stranger.food_memory.contains_key(&(92, 97)));
    assert_eq!(stranger.food_memory.len(), 1, "told of food a day's walk away");
}

#[test]
fn word_of_food_goes_stale_but_word_of_water_stays() {
    let mut sim = plain(2);
    sim.organisms[0].inv_stone = 1;
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    sim.organisms[0].food_memory.insert((92, 97), 0.9);
    act(&mut sim, 0, CAIRN);
    sim.organisms[0].alive = false;
    sim.organisms[1].lineage_id = "strangers".into();
    sim.tick_count += FOOD_NEWS + 1;
    pass_by(&mut sim);
    assert!(sim.organisms[1].food_memory.is_empty());
    assert!(sim.organisms[1].water_memory.contains_key(&(110, 104)));
}

#[test]
fn a_hungry_traveller_makes_for_the_cairn_and_then_the_home_it_points_to() {
    let mut sim = plain(2);
    sim.organisms[0].inv_stone = 1;
    act(&mut sim, 0, CAIRN);
    sim.organisms[0].alive = false;
    let lost = &mut sim.organisms[1];
    lost.x = 110.0;
    (lost.home_x, lost.home_y) = (170.0, 50.0);
    lost.energy = 0.9;
    lost.hydration = 0.9;
    pass_by(&mut sim);
    assert_eq!(sim.organisms[1].wander_target, None, "well fed, they walk on");
    sim.organisms[1].energy = 0.2;
    sim.organisms[1].food_memory.insert((179, 159), 0.9);
    pass_by(&mut sim);
    assert_eq!(sim.organisms[1].wander_target, Some((100, 100)));
    sim.organisms[1].x = 100.0;
    sim.organisms[1].wander_target = None;
    pass_by(&mut sim);
    assert_eq!(sim.organisms[1].wander_target, Some((40, 100)));
    // Nor do they turn back to a cairn that has told them all it can.
    sim.organisms[1].x = 90.0;
    pass_by(&mut sim);
    assert_eq!(sim.organisms[1].wander_target, Some((40, 100)));
}

#[test]
fn someone_racing_past_still_reads_the_cairns_on_the_way() {
    let mut sim = plain(2);
    sim.organisms[0].inv_stone = 1;
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    act(&mut sim, 0, CAIRN);
    sim.organisms[0].alive = false;
    sim.organisms[1].x = 170.0;
    sim.tick_count += 256;
    let stood = [(100, 100), (60, 100)];
    crate::sim::beat::set_span(256);
    sim.tick_waymarks(&stood);
    crate::sim::beat::set_span(1);
    assert!(sim.organisms[1].water_memory.contains_key(&(110, 104)));
}

#[test]
fn no_cairn_near_home_or_near_another_or_without_a_stone() {
    let mut sim = plain(1);
    act(&mut sim, 0, CAIRN);
    assert!(sim.waymarks.is_empty(), "a cairn of no stone");
    sim.organisms[0].inv_stone = 9;
    sim.organisms[0].x = 45.0;
    act(&mut sim, 0, CAIRN);
    assert!(sim.waymarks.is_empty(), "a cairn at the doorstep");
    for x in 60..160 {
        sim.organisms[0].x = x as f32;
        act(&mut sim, 0, CAIRN);
    }
    let mut stones: Vec<i32> = sim.waymarks.values().map(|mark| mark.x).collect();
    stones.sort_unstable();
    assert!(stones.len() >= 5, "{stones:?}");
    assert!(
        stones.windows(2).all(|pair| pair[1] - pair[0] >= SPACING),
        "{stones:?}"
    );
    assert_eq!(sim.organisms[0].inv_stone as usize, 9 - stones.len());
}

#[test]
fn cairns_are_capped_and_fall_when_nobody_passes() {
    let mut sim = plain(1);
    for i in 0..MOST as i32 {
        let mark = Waymark {
            x: 300 + i,
            y: 0,
            lineage: "clan".into(),
            home: (0, 0),
            water: None,
            food: None,
            told: 0,
            passed: if i == 5 { 0 } else { 100 },
        };
        sim.waymarks.insert((1000 + i, 0), mark);
    }
    sim.organisms[0].inv_stone = 1;
    sim.tick_count = 200;
    act(&mut sim, 0, CAIRN);
    assert_eq!(sim.waymarks.len(), MOST);
    assert!(!sim.waymarks.contains_key(&(1005, 0)), "the least travelled goes");
    sim.organisms[0].alive = false;
    sim.tick_count = DAY_LENGTH * 62;
    sim.tick_waymarks(&[]);
    assert!(sim.waymarks.is_empty());
}

#[test]
fn cairns_and_what_travellers_carry_in_mind_survive_a_save() {
    let mut sim = plain(1);
    sim.organisms[0].inv_stone = 1;
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    act(&mut sim, 0, CAIRN);
    sim.organisms[0].scouted = true;
    sim.organisms[0].outlook = Some((100, 100, 7));
    let loaded = Simulation::from_save(77, sim.to_save_state());
    assert_eq!(loaded.waymarks, sim.waymarks);
    let (was, is) = (&sim.organisms[0], &loaded.organisms[0]);
    assert_eq!(
        (is.last_mark, is.outlook, is.scouted),
        (was.last_mark, was.outlook, was.scouted)
    );
    assert_eq!(is.last_mark, Some((100, 100)));
}

#[test]
fn noting_a_landmark_says_nothing_of_food() {
    let mut sim = plain(1);
    for at in [(99, 100), (101, 100), (100, 99), (100, 101)] {
        sim.grid.set(at.0, at.1, Tile::Rock);
    }
    assert!(act(&mut sim, 0, LANDMARK) > 0.0);
    let o = &sim.organisms[0];
    assert!(o.food_memory.is_empty());
    assert_eq!(o.last_mark, Some((100, 100)));
    assert_eq!(sim.grid.structure[WorldGrid::idx(100, 100)], 0.0);
    assert_eq!(act(&mut sim, 0, LANDMARK), 0.0, "noted twice");
}

#[test]
fn a_peak_shows_food_water_and_danger_further_than_flat_ground() {
    let mut sim = plain(1);
    sim.grid.set(122, 100, Tile::Food);
    sim.grid.set(100, 122, Tile::Water);
    sim.animals.push(Animal::new(9001, 80.0, 100.0, AnimalKind::Wolf));
    sim.look_over(0);
    let o = &sim.organisms[0];
    assert!(o.food_memory.is_empty() && o.water_memory.is_empty() && o.danger_memory.is_empty());

    sim.organisms[0].outlook = None;
    sim.grid.elevation[WorldGrid::idx(100, 100)] = 1.0;
    assert!(act(&mut sim, 0, PEAK) > 0.0);
    let o = &sim.organisms[0];
    assert!(o.food_memory.contains_key(&(122, 100)));
    assert!(o.water_memory.contains_key(&(100, 122)));
    assert!(o.danger_memory.contains_key(&(80, 100)));
    assert_eq!(act(&mut sim, 0, PEAK), 0.0, "the same view twice in a day");
}

#[test]
fn a_scout_back_home_tells_the_family_what_they_saw() {
    let mut sim = plain(3);
    sim.grid.set(104, 100, Tile::Food);
    sim.organisms[0].begin_journey((100, 100), "scouting new land", 0);
    sim.validate_or_assign_wander_target(0, None, None);
    assert!(sim.organisms[0].scouted);
    for o in &mut sim.organisms {
        o.x = 41.0;
    }
    sim.organisms[2].lineage_id = "strangers".into();
    pass_by(&mut sim);
    assert!(sim.organisms[1].food_memory.contains_key(&(104, 100)));
    assert!(sim.organisms[2].food_memory.is_empty());
    assert!(!sim.organisms[0].scouted, "the same story twice");
}

#[test]
fn retracing_steps_leads_home_by_the_last_mark() {
    let mut sim = plain(1);
    sim.organisms[0].last_mark = Some((70, 100));
    act(&mut sim, 0, RETRACE);
    assert_eq!(sim.organisms[0].wander_target, Some((70, 100)));
    sim.organisms[0].wander_target = None;
    sim.organisms[0].last_mark = Some((160, 100));
    act(&mut sim, 0, RETRACE);
    assert_eq!(
        sim.organisms[0].wander_target,
        Some((40, 100)),
        "sent the wrong way"
    );
}
