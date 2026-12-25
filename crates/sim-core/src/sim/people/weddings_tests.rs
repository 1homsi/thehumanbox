use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::grass_patch;

/// Eight adults of one tribe on open grass around (100, 100): the couple are 0 and 1 at home.
fn village() -> Simulation {
    let mut sim = Simulation::new(94);
    sim.organisms.truncate(8);
    grass_patch(&mut sim.grid, 80..=130, 80..=120);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = "clan".into();
        o.energy = 0.9;
        o.hydration = 0.9;
        o.health = 0.9;
        o.age = 2000;
        o.max_age = 4000;
        o.journey = None;
        o.wander_target = None;
        o.home_x = 100.0;
        o.home_y = 100.0;
        o.x = 100.0 + i as f32;
        o.y = 100.0;
        o.fear_level = 0.0;
    }
    sim.organisms[0].x = 100.0;
    sim.organisms[1].x = 101.0;
    sim.organisms[7].x = 125.0;
    sim.organisms[7].home_x = 125.0;
    sim
}

/// The village split in two tribes, river (0..4) and hill (4..8), with every
/// one feeling `attitude` toward the other tribe.
fn two_tribes(attitude: f32) -> Simulation {
    let mut sim = village();
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
        o.conflict.forget_all();
        let other = if i < 4 { "hill" } else { "river" };
        o.conflict.feel(other.into(), attitude);
    }
    sim
}

#[test]
fn a_marriage_between_tribes_at_odds_brings_peace() {
    use crate::sim::war::warfare::has_active_treaty;
    let mut sim = two_tribes(-0.5);
    sim.join_tribes_by_marriage(0, 4);
    assert!(has_active_treaty(
        sim.war.treaties(),
        "river",
        "hill",
        sim.tick_count
    ));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("brings peace between")));
    let warmer = sim.organisms[5].attitude_toward("river");
    assert!(warmer > -0.5, "{warmer}");
}

#[test]
fn a_marriage_between_friendly_tribes_joins_them_without_a_treaty() {
    use crate::sim::war::warfare::has_active_treaty;
    let mut sim = two_tribes(0.2);
    sim.join_tribes_by_marriage(0, 4);
    assert!(!has_active_treaty(
        sim.war.treaties(),
        "river",
        "hill",
        sim.tick_count
    ));
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("are joined by the marriage of")));
}

#[test]
fn a_marriage_within_a_tribe_binds_no_tribes() {
    let mut sim = village();
    let before = sim.events.len();
    sim.join_tribes_by_marriage(0, 1);
    assert_eq!(sim.events.len(), before);
}

#[test]
fn neighbours_come_to_the_wedding_and_far_people_stay() {
    let mut sim = village();
    sim.gather_wedding(0, 1);
    let near = sim.organisms[2].wander_target.expect("a neighbour comes over");
    assert!(chebyshev(near, (100, 100)) <= 3, "target {near:?}");
    assert!(sim.organisms[7].wander_target.is_none(), "someone far off stays");
    assert!(sim.organisms[0].wander_target.is_none(), "the couple do not walk");
}

#[test]
fn wedding_trip_survives_a_save_and_gift_changes_hands_once_at_arrival() {
    let mut s = village();
    s.organisms[0].partner_id = Some(s.organisms[1].id.to_string());
    s.organisms[1].partner_id = Some(s.organisms[0].id.to_string());
    s.organisms[0].belongings.set_wealth(3);
    s.organisms[1].belongings.set_wealth(0);
    s.organisms[2].belongings.set_wealth(6);
    s.gather_wedding(0, 1);
    let saved = serde_json::to_string(&s.organisms[2].journey).unwrap();
    s.organisms[2].journey = serde_json::from_str(&saved).unwrap();
    assert_eq!(s.organisms[2].belongings.wealth(), 6);
    let target = s.organisms[2].journey.as_ref().unwrap().target;
    s.organisms[2].x = target.0 as f32;
    s.organisms[2].y = target.1 as f32;
    s.pick_a_walk(2);
    assert!(s.organisms[2].journey.is_none());
    assert_eq!(s.organisms[2].belongings.wealth(), 5);
    assert_eq!(s.organisms[1].belongings.wealth(), 1);
    assert_eq!(s.organisms[0].belongings.wealth(), 3);
    assert!(s.organisms[2]
        .life_log
        .iter()
        .any(|e| e.text.contains("celebrated the wedding")));
}

#[test]
fn both_families_and_distant_friends_can_come_but_rivals_stay_away() {
    let mut s = two_tribes(0.);
    s.organisms[7].x = 114.;
    let friend = s.organisms[7].id.to_string();
    s.organisms[0].friends.insert(friend, "friend".into());
    let rival = s.organisms[2].id.to_string();
    s.organisms[4].org_trust.insert(rival, -0.8);
    s.gather_wedding(0, 4);
    assert!(s.organisms[7].journey.is_some());
    assert!(s.organisms[5].journey.is_some());
    assert!(s.organisms[1].journey.is_some());
    assert!(s.organisms[2].journey.is_none());
}

#[test]
fn cancelled_wedding_cannot_collect_a_gift() {
    let mut s = village();
    s.organisms[2].belongings.set_wealth(9);
    s.gather_wedding(0, 1);
    let target = s.organisms[2].journey.as_ref().unwrap().target;
    s.organisms[2].x = target.0 as f32;
    s.organisms[2].y = target.1 as f32;
    s.organisms[0].alive = false;
    s.pick_a_walk(2);
    assert_eq!(s.organisms[2].belongings.wealth(), 9);
    assert!(!s.organisms[2]
        .life_log
        .iter()
        .any(|e| e.text.contains("celebrated the wedding")));
}

#[test]
fn no_more_than_six_guests_come() {
    let mut sim = village();
    sim.gather_wedding(0, 1);
    let guests = sim.organisms.iter().filter(|o| o.wander_target.is_some()).count();
    assert!(guests <= GUESTS, "guests {guests}");
}

#[test]
fn a_guest_who_arrived_since_their_last_turn_still_joins_the_wedding() {
    for stride in [1, 256] {
        for (late, joins) in [(false, true), (true, false)] {
            let mut s = village();
            s.pace.set_stride(stride);
            s.organisms[0].partner_id = Some(s.organisms[1].id.to_string());
            s.organisms[1].partner_id = Some(s.organisms[0].id.to_string());
            s.gather_wedding(0, 1);
            let trip = s.organisms[2].journey.clone().unwrap();
            (s.organisms[2].x, s.organisms[2].y) = (trip.target.0 as f32, trip.target.1 as f32);
            s.tick_count = trip.expires_at + s.turn_every() - 2 + u64::from(late);
            s.pick_a_walk(2);
            let joined = s.organisms[2]
                .life_log
                .iter()
                .any(|e| e.text.contains("celebrated the wedding"));
            assert_eq!(joined, joins, "stride {stride}, late {late}");
        }
    }
}
