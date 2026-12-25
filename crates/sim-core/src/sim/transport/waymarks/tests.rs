use super::*;
use crate::organism::animal::{Animal, AnimalKind};
use crate::sim::actions::{ctx::ActionCtx, travel_explore, try_apply};
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::world::grid::WorldGrid;

const STACK: usize = 216;
const CAIRN: usize = 1486;
const LANDMARK: usize = 220;
const PEAK: usize = 118;
const RETRACE: usize = 218;

/// A bare plain with `people` grown strangers to the land at (100, 100), all of one tribe, whose home is (40, 100).
fn plain(people: usize) -> Simulation {
    let mut sim = Simulation::new(77);
    sim.organisms.truncate(people);
    assert_eq!(sim.organisms.len(), people);
    sim.wildlife.clear_animals();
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
        o.belongings.set_stone(0);
        o.belongings.set_food(0);
        o.belongings.set_water(0);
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
    if action == CAIRN {
        // Leaving a cairn takes a later age and some knowledge, which a bare plain has not.
        let mut ctx = ActionCtx::new(sim, idx, x, y, &spatial);
        return travel_explore::apply(action, &mut ctx);
    }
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
    sim.organisms[0].belongings.set_stone(3);
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    sim.organisms[0].travel.set_food_seen(Some((92, 97, 0)));
    sim.organisms[0].food_memory.insert((108, 97), 0.9);
    sim.organisms[1].lineage_id = "strangers".into();
    (sim.organisms[1].x, sim.organisms[1].y) = (150.0, 150.0);
    for _ in 0..256 {
        act(&mut sim, 0, CAIRN);
    }
    assert_eq!(sim.transport.waymarks.len(), 1);
    assert_eq!(sim.organisms[0].belongings.stone(), 2, "one cairn, one stone");
    pass_by(&mut sim);
    assert!(sim.organisms[1].water_memory.is_empty(), "read from afar");
    (sim.organisms[1].x, sim.organisms[1].y) = (102.0, 101.0);
    pass_by(&mut sim);
    let stranger = &sim.organisms[1];
    assert!(stranger.water_memory.contains_key(&(110, 104)));
    assert!(stranger.food_memory.contains_key(&(92, 97)));
    assert_eq!(stranger.food_memory.len(), 1, "told of food not seen lately");

    let mut sim = plain(1);
    sim.organisms[0].belongings.set_stone(1);
    sim.organisms[0].travel.set_food_seen(Some((179, 159, 0)));
    act(&mut sim, 0, CAIRN);
    assert_eq!(
        sim.transport.waymarks[&patch((100, 100))].food,
        None,
        "food too far off"
    );
}

/// A field of food around `at`, `side` tiles each way from it.
fn grow(sim: &mut Simulation, at: Place, side: i32, tile: Tile) {
    for x in at.0 - side..=at.0 + side {
        for y in at.1 - side..=at.1 + side {
            sim.grid.set(x, y, tile);
        }
    }
}

#[test]
fn only_a_patch_walked_through_is_food_to_tell_of() {
    let mut sim = plain(1);
    grow(&mut sim, (100, 100), 0, Tile::Food);
    pass_by(&mut sim);
    assert_eq!(
        sim.organisms[0].travel.food_seen(),
        None,
        "a last bush is no news"
    );
    grow(&mut sim, (100, 100), 1, Tile::Food);
    pass_by(&mut sim);
    let seen = sim.organisms[0].travel.food_seen().expect("a patch underfoot");
    assert_eq!((seen.0, seen.1), (100, 100));
    // They tell of it at the cairn they stack on the way, and later passers-by know how old the news is.
    sim.organisms[0].x = 120.0;
    sim.organisms[0].belongings.set_stone(1);
    sim.tick_count += 90;
    act(&mut sim, 0, CAIRN);
    let mark = &sim.transport.waymarks[&patch((120, 100))];
    assert_eq!((mark.food, mark.told), (Some((100, 100)), seen.2));
}

#[test]
fn someone_who_finds_the_food_gone_stops_believing_that_cairn() {
    for gone in [false, true] {
        let mut sim = plain(2);
        grow(&mut sim, (80, 100), 2, Tile::Food);
        sim.organisms[0].belongings.set_stone(1);
        sim.organisms[0].travel.set_food_seen(Some((80, 100, 0)));
        act(&mut sim, 0, CAIRN);
        sim.organisms[0].alive = false;
        sim.organisms[1].lineage_id = "strangers".into();
        pass_by(&mut sim);
        assert!(sim.organisms[1].food_memory.contains_key(&(80, 100)));
        if gone {
            grow(&mut sim, (80, 100), 2, Tile::Sand);
        }
        sim.organisms[1].x = 81.0;
        pass_by(&mut sim);
        let o = &sim.organisms[1];
        assert_eq!(o.food_memory.contains_key(&(80, 100)), !gone);
        assert_eq!(o.travel.cairn_false(), gone.then_some((100, 100, 0)));
        assert_eq!(o.travel.cairn_food(), None);
        // Back at the cairn a day later: they do not fall for it again, nor leave it for the next.
        sim.tick_count += DAY_LENGTH;
        sim.organisms[1].food_memory.clear();
        sim.organisms[1].x = 100.0;
        pass_by(&mut sim);
        assert_eq!(sim.organisms[1].food_memory.contains_key(&(80, 100)), !gone);
        assert_eq!(sim.transport.waymarks[&patch((100, 100))].food.is_some(), !gone);
    }
}

#[test]
fn word_of_food_goes_stale_but_word_of_water_stays() {
    let mut sim = plain(2);
    sim.organisms[0].belongings.set_stone(1);
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    sim.organisms[0].travel.set_food_seen(Some((92, 97, 0)));
    act(&mut sim, 0, CAIRN);
    assert!(sim.transport.waymarks[&patch((100, 100))].food.is_some());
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
    sim.organisms[0].belongings.set_stone(1);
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
    sim.organisms[0].belongings.set_stone(1);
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
    assert!(sim.transport.waymarks.is_empty(), "a cairn of no stone");
    sim.organisms[0].belongings.set_stone(9);
    sim.organisms[0].x = 45.0;
    act(&mut sim, 0, CAIRN);
    assert!(sim.transport.waymarks.is_empty(), "a cairn at the doorstep");
    for x in 60..160 {
        sim.organisms[0].x = x as f32;
        act(&mut sim, 0, CAIRN);
    }
    let mut stones: Vec<i32> = sim.transport.waymarks.values().map(|mark| mark.x).collect();
    stones.sort_unstable();
    assert!(stones.len() >= 5, "{stones:?}");
    assert!(
        stones.windows(2).all(|pair| pair[1] - pair[0] >= SPACING),
        "{stones:?}"
    );
    assert_eq!(sim.organisms[0].belongings.stone() as usize, 9 - stones.len());
}

#[test]
fn stacking_stones_uses_every_stone_and_raises_one_guiding_cairn() {
    let mut sim = plain(1);
    let at = WorldGrid::idx(100, 100);
    sim.grid.structure[at] = 0.0;
    sim.organisms[0].belongings.set_stone(3);
    for _ in 0..5 {
        act(&mut sim, 0, STACK);
    }
    assert_eq!(sim.organisms[0].belongings.stone(), 0);
    assert!((sim.grid.structure[at] - 0.045).abs() < 1e-4);
    assert_eq!(
        (sim.transport.waymarks.len(), sim.transport.waymark_tally.raised),
        (1, 1)
    );
    // Close to home they stack stones all the same, but no cairn.
    let mut sim = plain(1);
    sim.organisms[0].x = 45.0;
    sim.organisms[0].belongings.set_stone(2);
    act(&mut sim, 0, STACK);
    assert_eq!(
        (sim.organisms[0].belongings.stone(), sim.transport.waymarks.len()),
        (1, 0)
    );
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
        sim.transport.waymarks.insert((1000 + i, 0), mark);
    }
    sim.organisms[0].belongings.set_stone(1);
    sim.tick_count = 200;
    act(&mut sim, 0, CAIRN);
    assert_eq!(sim.transport.waymarks.len(), MOST);
    assert!(
        !sim.transport.waymarks.contains_key(&(1005, 0)),
        "the least travelled goes"
    );
    sim.organisms[0].alive = false;
    sim.tick_count = DAY_LENGTH * 62;
    sim.tick_waymarks(&[]);
    assert!(sim.transport.waymarks.is_empty());
}

#[test]
fn cairns_and_what_travellers_carry_in_mind_survive_a_save() {
    let mut sim = plain(1);
    sim.organisms[0].belongings.set_stone(1);
    sim.organisms[0].water_memory.insert((110, 104), 0.9);
    act(&mut sim, 0, CAIRN);
    sim.organisms[0].travel.set_scouted(true);
    sim.organisms[0].travel.set_outlook(Some((100, 100, 7)));
    sim.organisms[0].travel.set_cairn_way(Some((40, 100)));
    sim.organisms[0].travel.set_food_seen(Some((92, 97, 3)));
    sim.organisms[0].travel.set_cairn_false(Some((50, 60, 2)));
    sim.organisms[0].travel.set_cairn_food(Some(FoodWord {
        place: (70, 71),
        mark: (72, 73),
        told: 5,
    }));
    let loaded = Simulation::from_save(77, sim.to_save_state());
    assert_eq!(loaded.transport.waymarks, sim.transport.waymarks);
    let (was, is) = (&sim.organisms[0], &loaded.organisms[0]);
    assert_eq!(
        (
            is.travel.last_mark(),
            is.travel.outlook(),
            is.travel.scouted(),
            is.travel.cairn_way()
        ),
        (
            was.travel.last_mark(),
            was.travel.outlook(),
            was.travel.scouted(),
            was.travel.cairn_way()
        )
    );
    assert_eq!(is.travel.last_mark(), Some((100, 100)));
    assert_eq!(
        (
            is.travel.food_seen(),
            is.travel.cairn_food(),
            is.travel.cairn_false()
        ),
        (
            was.travel.food_seen(),
            was.travel.cairn_food(),
            was.travel.cairn_false()
        )
    );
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
    assert_eq!(o.travel.last_mark(), Some((100, 100)));
    assert_eq!(sim.grid.structure[WorldGrid::idx(100, 100)], 0.0);
    assert_eq!(act(&mut sim, 0, LANDMARK), 0.0, "noted twice");
}

#[test]
fn a_peak_shows_food_water_and_danger_further_than_flat_ground() {
    let mut sim = plain(1);
    sim.grid.set(122, 100, Tile::Food);
    sim.grid.set(100, 122, Tile::Water);
    sim.wildlife
        .release(Animal::new(9001, 80.0, 100.0, AnimalKind::Wolf));
    sim.look_over(0);
    let o = &sim.organisms[0];
    assert!(o.food_memory.is_empty() && o.water_memory.is_empty() && o.danger_memory.is_empty());

    sim.organisms[0].travel.set_outlook(None);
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
    grow(&mut sim, (105, 100), 1, Tile::Food);
    sim.organisms[0].begin_journey((100, 100), "scouting new land", 0);
    sim.pick_a_walk(0);
    assert!(sim.organisms[0].travel.scouted());
    for o in &mut sim.organisms {
        o.x = 41.0;
    }
    sim.organisms[2].lineage_id = "strangers".into();
    pass_by(&mut sim);
    assert!(sim.organisms[1].food_memory.contains_key(&(104, 100)));
    assert!(sim.organisms[2].food_memory.is_empty());
    assert!(!sim.organisms[0].travel.scouted(), "the same story twice");
}

#[test]
fn retracing_steps_leads_home_by_the_last_mark() {
    let mut sim = plain(1);
    sim.organisms[0].travel.set_last_mark(Some((70, 100)));
    act(&mut sim, 0, RETRACE);
    assert_eq!(sim.organisms[0].wander_target, Some((70, 100)));
    sim.organisms[0].wander_target = None;
    sim.organisms[0].travel.set_last_mark(Some((160, 100)));
    act(&mut sim, 0, RETRACE);
    assert_eq!(
        sim.organisms[0].wander_target,
        Some((40, 100)),
        "sent the wrong way"
    );
}

/// The step `idx` chooses by day, among walking and resting.
fn step(sim: &Simulation, idx: usize) -> (i32, i32) {
    use crate::organism::organism::DIRECTIONS;
    let mut rng = <rand_chacha::ChaCha8Rng as rand::SeedableRng>::seed_from_u64(7);
    let (action, thought) = sim.organisms[idx].choose_action(
        &sim.grid,
        &Default::default(),
        sim.tick_count,
        0.0,
        &[],
        false,
        0,
        &mut rng,
        false,
        "test",
        &[0, 1, 2, 3, 4, 5, 6, 7, 17],
    );
    assert!(action < 8, "{action} {thought:?}");
    DIRECTIONS[action]
}

/// A cairn at (100, 100) pointing to (40, 100), and someone in need ten tiles east of it, far from home.
fn lost(hungry: bool) -> Simulation {
    let mut sim = plain(2);
    sim.organisms[0].belongings.set_stone(1);
    act(&mut sim, 0, CAIRN);
    sim.organisms[0].alive = false;
    let o = &mut sim.organisms[1];
    o.x = 110.0;
    (o.home_x, o.home_y) = (170.0, 50.0);
    (o.energy, o.hydration) = if hungry { (0.3, 0.9) } else { (0.9, 0.3) };
    (o.health, o.fear_level) = (1.0, 0.0);
    o.sickness.set_infection(0.0);
    o.intent = None;
    sim
}

#[test]
fn someone_in_need_goes_by_the_cairn_before_a_far_memory_but_after_what_is_near() {
    for hungry in [true, false] {
        let recall = |sim: &mut Simulation, place| {
            let o = &mut sim.organisms[1];
            let memory = if hungry {
                &mut o.food_memory
            } else {
                &mut o.water_memory
            };
            memory.clear();
            memory.insert(place, 0.9);
        };
        let mut sim = lost(hungry);
        recall(&mut sim, (170, 100));
        assert_eq!(step(&sim, 1).0, 1, "nothing but the memory to go by");
        pass_by(&mut sim);
        assert_eq!(step(&sim, 1).0, -1, "hungry {hungry}: the cairn was passed over");

        let mut near = lost(hungry);
        recall(&mut near, (170, 100));
        pass_by(&mut near);
        recall(&mut near, (140, 100));
        assert_eq!(
            step(&near, 1).0,
            1,
            "hungry {hungry}: a place they know close by was passed over"
        );

        let mut seen = lost(hungry);
        recall(&mut seen, (170, 100));
        pass_by(&mut seen);
        let tile = if hungry { Tile::Food } else { Tile::Water };
        seen.grid.set(114, 100, tile);
        assert_eq!(
            step(&seen, 1).0,
            1,
            "hungry {hungry}: walked away from what they need"
        );
    }
}

#[test]
fn a_lost_traveller_walks_by_the_cairn_to_the_home_it_points_to() {
    let mut sim = lost(true);
    sim.organisms[1].food_memory.insert((170, 100), 0.9);
    let mut read = false;
    for _ in 0..90 {
        pass_by(&mut sim);
        read |= sim.organisms[1].travel.cairn_read().is_some();
        if (sim.organisms[1].x - 40.0).abs() <= READ_WITHIN as f32 {
            break;
        }
        let (dx, dy) = step(&sim, 1);
        sim.organisms[1].x += dx as f32;
        sim.organisms[1].y += dy as f32;
    }
    assert!(read);
    assert!(sim.organisms[1].x <= 44.0, "strayed to {}", sim.organisms[1].x);
    assert_eq!(sim.organisms[1].travel.cairn_way(), None, "there");
}

#[test]
fn a_fed_traveller_forgets_the_way_the_cairn_showed() {
    let mut sim = lost(true);
    pass_by(&mut sim);
    assert_eq!(sim.organisms[1].travel.cairn_way(), Some((100, 100)));
    sim.organisms[1].energy = 0.9;
    pass_by(&mut sim);
    assert_eq!(sim.organisms[1].travel.cairn_way(), None);
}

#[test]
fn someone_racing_home_reads_the_cairns_they_passed() {
    let mut sim = lost(true);
    sim.transport.waymarks[&patch((100, 100))].water = Some((110, 104));
    let o = &mut sim.organisms[1];
    (o.x, o.y) = (170.0, 100.0);
    (o.home_x, o.home_y) = (170.0, 100.0);
    sim.tick_count += 256;
    crate::sim::beat::set_span(256);
    sim.tick_waymarks(&[(100, 100), (60, 100)]);
    crate::sim::beat::set_span(1);
    assert!(sim.organisms[1].water_memory.contains_key(&(110, 104)));
}

#[test]
fn climbing_higher_the_same_day_shows_more() {
    let mut sim = plain(1);
    sim.grid.set(122, 100, Tile::Food);
    assert!(sim.look_over(0));
    assert!(sim.organisms[0].food_memory.is_empty());
    sim.organisms[0].x = 102.0;
    assert!(!sim.look_over(0), "the same flat ground twice");
    sim.grid.elevation[WorldGrid::idx(102, 100)] = 1.0;
    assert!(sim.look_over(0));
    assert!(sim.organisms[0].food_memory.contains_key(&(122, 100)));
    sim.organisms[0].x = 100.0;
    assert!(!sim.look_over(0), "back down there is nothing new");
}

#[test]
fn a_scout_who_had_already_looked_around_still_brings_the_news_home() {
    let mut sim = plain(2);
    sim.grid.set(104, 100, Tile::Food);
    assert!(sim.look_over(0));
    sim.organisms[0].begin_journey((100, 100), "scouting new land", 0);
    sim.pick_a_walk(0);
    assert!(sim.organisms[0].travel.scouted());
}

#[test]
fn a_scout_keeps_the_news_until_someone_hears_it() {
    let mut sim = plain(3);
    sim.organisms[2].lineage_id = "strangers".into();
    let scout = &mut sim.organisms[0];
    scout.travel.set_food_seen(Some((104, 100, 0)));
    scout.travel.set_scouted(true);
    scout.x = 41.0;
    sim.organisms[2].x = 41.0;
    pass_by(&mut sim);
    assert!(sim.organisms[0].travel.scouted(), "told to nobody");
    assert_eq!(sim.transport.waymark_tally.reports, 0);
    sim.organisms[1].x = 43.0;
    pass_by(&mut sim);
    assert!(sim.organisms[1].food_memory.contains_key(&(104, 100)));
    assert!(!sim.organisms[0].travel.scouted());
    assert_eq!(sim.transport.waymark_tally.reports, 1);

    // With nothing to tell there is nothing to keep.
    sim.organisms[0].travel.set_food_seen(None);
    sim.organisms[0].travel.set_scouted(true);
    pass_by(&mut sim);
    assert!(!sim.organisms[0].travel.scouted());
}

#[test]
fn a_scout_never_tells_of_food_remembered_from_long_ago() {
    // What an old save holds is undated: theirs to go by, but not to pass on.
    for seen in [None, Some((104, 100, 0))] {
        let mut sim = plain(2);
        sim.tick_count = FOOD_NEWS + 1;
        let scout = &mut sim.organisms[0];
        scout.food_memory.insert((104, 100), 0.9);
        scout.water_memory.insert((110, 104), 0.9);
        scout.travel.set_food_seen(seen);
        scout.travel.set_scouted(true);
        for o in &mut sim.organisms {
            o.x = 41.0;
        }
        pass_by(&mut sim);
        assert!(sim.organisms[1].water_memory.contains_key(&(110, 104)));
        assert!(sim.organisms[1].food_memory.is_empty());
        assert!(sim.organisms[0].food_memory.contains_key(&(104, 100)));
    }
}
