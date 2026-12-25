use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::test_support::{grass_patch, index_of};
use crate::world::tiles::Tile;

fn open_ground() -> Simulation {
    let mut sim = Simulation::new(71);
    sim.organisms.truncate(4);
    grass_patch(&mut sim.grid, 85..=120, 90..=110);
    for o in &mut sim.organisms {
        o.alive = true;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.journey = None;
        o.wander_target = None;
        o.age = 1500;
        o.max_age = 4000;
    }
    sim
}

#[test]
fn a_rival_within_three_tiles_is_stepped_away_from() {
    let mut sim = open_ground();
    sim.organisms[0].x = 100.0;
    sim.organisms[0].y = 100.0;
    sim.organisms[1].x = 102.0;
    sim.organisms[1].y = 100.0;
    let rival_id = sim.organisms[1].id;
    sim.organisms[0].org_trust.insert(rival_id.to_string(), -0.5);
    sim.tick_count = 5000;
    let ids = index_of(&sim);

    sim.keep_away_from_rivals(0, &ids);

    // The rival stands to the east, so the step is to the west.
    assert_eq!(sim.organisms[0].wander_target, Some((93, 100)));
    assert!(sim.organisms[0].thought.starts_with("keeping away from"));
}

#[test]
fn two_people_going_after_the_same_mate_become_rivals() {
    let mut sim = open_ground();
    let (a, b) = (0, 1);
    sim.organisms[a].sex = crate::organism::organism::Sex::Male;
    sim.organisms[b].sex = crate::organism::organism::Sex::Male;
    sim.organisms[a].x = 100.0;
    sim.organisms[a].y = 100.0;
    sim.organisms[b].x = 104.0;
    sim.organisms[b].y = 100.0;
    sim.organisms[a].wander_target = Some((110, 100));
    sim.organisms[b].wander_target = Some((110, 101));
    let spatial = SpatialIndex::build(&sim.organisms, 10);

    sim.mark_mate_rivals(a, (110, 100), &spatial);

    let (a_id, b_id) = (sim.organisms[a].id.to_string(), sim.organisms[b].id.to_string());
    assert!(sim.organisms[a].org_trust[&b_id] <= COMPETITOR_TRUST);
    assert!(sim.organisms[b].org_trust[&a_id] <= COMPETITOR_TRUST);
}

#[test]
fn friends_apart_walk_to_each_other_when_idle() {
    let mut sim = open_ground();
    let (me, friend) = (0, 1);
    sim.organisms[me].x = 100.0;
    sim.organisms[me].y = 100.0;
    sim.organisms[friend].x = 115.0;
    sim.organisms[friend].y = 100.0;
    let friend_id = sim.organisms[friend].id;
    sim.organisms[me]
        .friends
        .insert(friend_id.to_string(), "Friend".into());
    // A tick on this person's visit cadence, when the visit falls on the walk.
    sim.tick_count = 600;
    let ids = index_of(&sim);

    sim.walk_to_a_friend(me, &ids);

    let a = sim.organisms[me].intent.unwrap().target;
    let b = sim.organisms[friend].intent.unwrap().target;
    assert_eq!(chebyshev(a, b), 1);
    assert!(a.0 > 100 && b.0 < 115);
    sim.organisms[me].loneliness = 0.8;
    sim.organisms[friend].grief_ticks = 120;
    sim.walk_to_a_friend(me, &ids);
    assert_eq!(sim.organisms[me].loneliness, 0.8);
    for (i, target) in [(me, a), (friend, b)] {
        sim.organisms[i].x = target.0 as f32;
        sim.organisms[i].y = target.1 as f32;
    }
    sim.walk_to_a_friend(me, &ids);
    sim.walk_to_a_friend(friend, &ids);
    assert_eq!(sim.organisms[me].thought, "comforting a friend");
    assert_eq!(sim.organisms[friend].grief_ticks, 108);
    let after = sim.organisms[me].loneliness;
    assert!(after < 0.8);
    sim.walk_to_a_friend(me, &ids);
    assert_eq!(sim.organisms[me].loneliness, after);
    sim.organisms[friend].hydration = 0.1;
    sim.walk_to_a_friend(me, &ids);
    assert!(sim.organisms[me].intent.is_none());
}

#[test]
fn a_visit_shares_one_real_meal_and_a_verified_fishing_tip_once() {
    use crate::organism::skills::Skill;
    let mut s = open_ground();
    s.tick_count = 600;
    let ids = index_of(&s);
    let id = s.organisms[1].id;
    s.organisms[0].friends.insert(id.to_string(), "Friend".into());
    for (i, o) in s.organisms.iter_mut().take(2).enumerate() {
        o.x = 100. + i as f32 * 15.;
        o.y = 100.;
    }
    s.organisms[0].energy = 0.56;
    s.organisms[0].belongings.set_food(0);
    s.organisms[1].belongings.set_food(3);
    s.grid.set(110, 101, Tile::Water);
    for _ in 0..5 {
        s.organisms[1].skills.note_spot(Skill::Fishing, (110, 100), true);
    }
    s.walk_to_a_friend(0, &ids);
    s.walk_to_a_friend(0, &ids);
    assert_eq!(s.organisms[0].belongings.food(), 0);
    s.organisms[0].x = 114.;
    s.walk_to_a_friend(0, &ids);
    assert_eq!(s.organisms[0].belongings.food(), 1);
    assert_eq!(s.organisms[1].belongings.food(), 2);
    assert_eq!(
        s.organisms[0].skills.good_spot(Skill::Fishing),
        Some(((110, 100), 0.2))
    );
    let bond = s.organisms[0].org_trust[id.as_str()];
    s.walk_to_a_friend(0, &ids);
    assert_eq!(s.organisms[0].org_trust[id.as_str()], bond);
    assert_eq!(s.organisms[1].belongings.food(), 2);
}

#[test]
fn friends_keep_last_supplies_and_do_not_relay_hearsay() {
    use crate::organism::skills::Skill;
    let mut s = open_ground();
    s.organisms[0].x = 100.;
    s.organisms[0].y = 100.;
    s.organisms[0].hydration = 0.5;
    s.organisms[0].belongings.set_water(0);
    s.organisms[1].belongings.set_water(1);
    s.organisms[1]
        .skills
        .note_spot(Skill::Woodcutting, (103, 100), true);
    receive_visit_help(&mut s, 0, 1);
    assert_eq!(s.organisms[0].belongings.water(), 0);
    assert_eq!(s.organisms[0].skills.good_spot(Skill::Woodcutting), None);
    s.organisms[1].belongings.set_water(2);
    receive_visit_help(&mut s, 0, 1);
    assert_eq!(s.organisms[0].belongings.water(), 1);
    assert_eq!(s.organisms[1].belongings.water(), 1);
}

#[test]
fn friends_reach_each_other_during_regular_ticks() {
    let mut sim = open_ground();
    sim.tick_count = 199;
    sim.nature.weather_mut().kind = 0;
    let owner = sim.organisms[0].lineage_id;
    for (i, o) in sim.organisms.iter_mut().take(2).enumerate() {
        o.x = 100. + i as f32 * 15.;
        o.y = 100.;
        o.home_x = o.x;
        o.home_y = o.y;
        o.health = 1.;
        o.fear_level = 0.;
        o.sleep_debt = 0.;
        o.sickness.set_infection(0.);
        o.lineage_id = owner;
        o.partner_id = None;
        o.belongings.set_specialty(None);
    }
    let id = sim.organisms[1].id;
    sim.organisms[0].friends.insert(id.to_string(), "Friend".into());
    sim.organisms[1].grief_ticks = 150;
    let mut met = false;
    for _ in 0..42 {
        sim.tick();
        let a = &sim.organisms[0];
        let b = &sim.organisms[1];
        eprintln!(
            "visit {} {},{} {},{} {} / {}",
            sim.tick_count, a.x, a.y, b.x, b.y, a.thought, b.thought
        );
        if a.thought == "comforting a friend" && b.thought == "remembering someone together" {
            assert!(chebyshev(grid_pos(&sim, 0), grid_pos(&sim, 1)) <= 1);
            met = true;
            break;
        }
    }
    assert!(met);
}
