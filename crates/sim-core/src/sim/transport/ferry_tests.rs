use super::*;
use crate::sim::simulation::Simulation;

/// Two islands of grass, rock all round, and a four-tile strait between them. Eight people of one
/// tribe (four on each island), all seafaring.
fn strait_world() -> Simulation {
    let mut sim = Simulation::new(42);
    sim.wildlife.clear_animals();
    for y in 80..=120 {
        for x in 80..=130 {
            sim.grid.set(x, y, Tile::Rock);
        }
    }
    for y in 90..=110 {
        for x in 85..=95 {
            sim.grid.set(x, y, Tile::Grass);
        }
        for x in 96..=99 {
            sim.grid.set(x, y, Tile::Water);
        }
        for x in 100..=110 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    assert!(sim.organisms.len() >= 8);
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    for (i, o) in sim.organisms.iter_mut().take(8).enumerate() {
        o.alive = true;
        o.lineage_id = "kin".to_string().into();
        o.x = if i < 4 {
            88.0 + i as f32
        } else {
            104.0 + (i - 4) as f32
        };
        o.y = 100.0;
        o.discover("fishing");
        o.journey = None;
        o.wander_target = None;
    }
    sim.tick_count = 200;
    sim
}

/// Runs the ferries from `from` to `to` (inclusive), one tick at a time.
fn run(sim: &mut Simulation, from: u64, to: u64) {
    for t in from..=to {
        sim.tick_count = t;
        sim.tick_ferries();
    }
}

#[test]
fn a_traveller_queues_at_the_pier_boards_when_the_boat_comes_and_lands_on_the_far_shore() {
    let mut sim = strait_world();
    for o in sim.organisms.iter_mut().take(4) {
        o.begin_journey((105, 100), "exploring distant land", 200);
    }
    sim.tick_count = 200;
    sim.tick_ferries();
    assert_eq!(sim.transport.vehicles.len(), 1, "a ferry is moored at the strait");
    let line = sim.transport.vehicles[0].ferry.expect("a ferry line");
    assert_eq!((line.a, line.b), ((96, 90), (99, 90)));
    run(&mut sim, 201, 204);
    let vid = sim.transport.vehicles[0].id;
    assert_eq!(
        sim.transport.ferry_queues.piers.get(&(vid, 0)).map(|q| q.len()),
        Some(4),
        "the four who need the far shore queue at its pier"
    );
    for o in sim.organisms.iter().take(4) {
        assert!(o
            .journey
            .as_ref()
            .is_some_and(|j| j.description == WAIT_FOR_FERRY && j.target == (95, 90)));
    }
    // The walk to the quay is not run here: they arrive, which clears the walk.
    for o in sim.organisms.iter_mut().take(4) {
        o.x = 95.0;
        o.y = 90.0;
        o.journey = None;
    }
    let mut boarded = false;
    let mut sailed = false;
    for t in 205..=520 {
        sim.tick_count = t;
        sim.tick_ferries();
        let v = &sim.transport.vehicles[0];
        if !v.occupants.is_empty() {
            boarded = true;
            let id = v.occupants[0].clone();
            let rider = sim
                .organisms
                .iter()
                .position(|o| o.id == id)
                .expect("rider exists");
            let (_, thought, origin) = sim.boat_action(rider).expect("a passenger rides");
            assert_eq!(origin, "ferry_ride");
            assert!(thought.is_some());
        }
        if !sim.transport.vehicles[0].route.is_empty() {
            sailed = true;
        }
    }
    assert!(
        boarded && sailed,
        "the queued people board the ferry and it sails"
    );
    let v = &sim.transport.vehicles[0];
    assert!(v.occupants.is_empty(), "every passenger landed");
    assert_eq!((v.x, v.y), (99, 90), "the ferry came to rest at the far landing");
    for o in sim.organisms.iter().take(4) {
        assert!(o.x >= 100.0, "landed on the far shore, at x {}", o.x);
        assert_eq!(
            o.journey.as_ref().map(|j| j.target),
            Some((105, 100)),
            "a passenger carries on with the errand that brought them to the water"
        );
    }
}

#[test]
fn a_visit_across_the_water_takes_the_ferry_and_resumes_as_a_walk() {
    let mut sim = strait_world();
    // A visit to kin on the far shore: a wander target, with no journey of its own.
    sim.organisms[0].wander_target = Some((105, 100));
    sim.tick_count = 200;
    sim.tick_ferries();
    run(&mut sim, 201, 204);
    let vid = sim.transport.vehicles[0].id;
    assert_eq!(
        sim.transport.ferry_queues.piers.get(&(vid, 0)).map(|q| q.len()),
        Some(1),
        "the visitor queues at the pier"
    );
    // Arriving on the quay ends the walk to it.
    sim.organisms[0].x = 95.0;
    sim.organisms[0].y = 90.0;
    sim.organisms[0].journey = None;
    sim.organisms[0].wander_target = None;
    run(&mut sim, 205, 520);
    let v = &sim.transport.vehicles[0];
    assert!(v.occupants.is_empty(), "the visitor landed");
    assert!(sim.organisms[0].x >= 100.0, "on the far shore");
    assert_eq!(
        sim.organisms[0].wander_target,
        Some((105, 100)),
        "and the visit carries on toward the friend"
    );
}

#[test]
fn a_full_pier_queue_leaves_the_rest_to_their_own_lives() {
    let mut sim = strait_world();
    // Sixteen more people on the west shore: with the four already there, twenty want the far shore.
    for (k, o) in sim.organisms.iter_mut().filter(|o| !o.alive).take(16).enumerate() {
        o.alive = true;
        o.lineage_id = "kin".to_string().into();
        o.discover("fishing");
        o.journey = None;
        o.wander_target = None;
        o.x = 86.0 + (k % 8) as f32;
        o.y = 95.0 + (k / 8) as f32;
    }
    for o in sim.organisms.iter_mut().filter(|o| o.alive && o.x < 100.0) {
        o.begin_journey((105, 100), "exploring distant land", 200);
    }
    let living_west = sim.organisms.iter().filter(|o| o.alive && o.x < 100.0).count();
    assert_eq!(living_west, 20);
    sim.tick_count = 200;
    sim.tick_ferries();
    run(&mut sim, 201, 204);
    let vid = sim.transport.vehicles[0].id;
    assert_eq!(
        sim.transport.ferry_queues.piers.get(&(vid, 0)).map(|q| q.len()),
        Some(QUEUE_CAP),
        "a pier queues about two boatloads"
    );
    let waiting = sim
        .organisms
        .iter()
        .filter(|o| {
            o.alive
                && o.journey
                    .as_ref()
                    .is_some_and(|j| j.description == WAIT_FOR_FERRY)
        })
        .count();
    assert_eq!(waiting, QUEUE_CAP, "only the queued walk to the pier");
    // Those who find no room give up the crossing for now and go on with their own life.
    let refused_and_free = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.x < 100.0 && o.journey.is_none())
        .count();
    assert_eq!(
        refused_and_free,
        20 - QUEUE_CAP,
        "the rest are free to carry on with their lives"
    );
}

#[test]
fn people_with_no_errand_across_the_water_do_not_walk_to_the_pier() {
    let mut sim = strait_world();
    sim.tick_count = 200;
    sim.tick_ferries();
    run(&mut sim, 201, 600);
    assert_eq!(sim.transport.vehicles.len(), 1, "the ferry is moored");
    assert!(sim.transport.ferry_queues.piers.values().all(|q| q.is_empty()));
    assert!(sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .all(|o| o.journey.is_none()));
}

#[test]
fn someone_who_waits_too_long_gives_up_and_may_not_queue_again_at_once() {
    let mut sim = strait_world();
    sim.organisms[0].begin_journey((105, 100), "exploring distant land", 200);
    let id = sim.organisms[0].id;
    sim.tick_count = 200;
    sim.tick_ferries();
    run(&mut sim, 201, 204);
    assert!(sim.organisms[0]
        .journey
        .as_ref()
        .is_some_and(|j| j.description == WAIT_FOR_FERRY));
    // Nobody comes to fetch the boat: the walk never ends, and the patience runs out.
    let gave_up = 204 + PATIENCE_TICKS + 3;
    sim.organisms[0].x = 88.0;
    sim.organisms[0].y = 100.0;
    run(&mut sim, 205, gave_up);
    let vid = sim.transport.vehicles[0].id;
    assert!(sim
        .transport
        .ferry_queues
        .piers
        .get(&(vid, 0))
        .is_some_and(|q| q.is_empty()));
    assert!(sim.organisms[0].journey.is_none(), "back to their own life");
    assert!(sim.transport.ferry_queues.cooldown.contains_key(id.as_str()));
    // Their errand still takes them across, but they may not queue again until the cooldown ends:
    // while they cool off, the errand is refused and dropped, so they go on with their life.
    sim.organisms[0].begin_journey((105, 100), "exploring distant land", gave_up);
    run(&mut sim, gave_up + 1, gave_up + 30);
    assert!(sim
        .transport
        .ferry_queues
        .piers
        .get(&(vid, 0))
        .is_some_and(|q| q.is_empty()));
    assert!(sim.organisms[0].journey.is_none(), "refused while cooling off");
    // The cooldown ends: the same errand is taken up again and they queue once more.
    let cooled = gave_up + COOLDOWN_TICKS;
    run(&mut sim, gave_up + 31, cooled - 1);
    sim.organisms[0].begin_journey((105, 100), "exploring distant land", cooled);
    run(&mut sim, cooled, cooled + 3);
    assert!(
        sim.transport
            .ferry_queues
            .piers
            .get(&(vid, 0))
            .is_some_and(|q| q.iter().any(|p| p.id == id)),
        "after the cooldown they queue again"
    );
}

#[test]
fn a_ferry_holds_in_a_storm() {
    let mut sim = strait_world();
    sim.tick_ferries();
    for t in 201..=260 {
        sim.tick_count = t;
        sim.nature.weather_mut().kind = 2;
        sim.tick_ferries();
    }
    assert!(sim.transport.vehicles[0].occupants.is_empty());
    assert_eq!(
        (sim.transport.vehicles[0].x, sim.transport.vehicles[0].y),
        (96, 90)
    );
}
