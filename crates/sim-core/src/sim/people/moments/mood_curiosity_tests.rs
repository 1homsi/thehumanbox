use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::person;
use crate::world::grid::{HEIGHT, WIDTH};

#[test]
fn curiosity_angle_changes_with_the_tick() {
    let hash = "org-1234"
        .bytes()
        .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
    let angles: std::collections::BTreeSet<u32> = (0..20u64)
        .map(|t| curiosity_angle(hash, 1_000 + t).to_bits())
        .collect();
    assert!(
        angles.len() > 10,
        "angles should vary with the tick, got {angles:?}"
    );
    for t in 0..20u64 {
        assert!((0.0..6.3).contains(&curiosity_angle(hash, t)));
    }
}

#[test]
fn exploration_targets_reach_the_south_east_of_the_map() {
    let mut sim = Simulation::new(7);
    sim.organisms.clear();
    let mut o = person(
        "explorer",
        "explorer",
        "clan",
        (WIDTH as f32 - 20.0, HEIGHT as f32 - 20.0),
        0,
        20_000,
    );
    o.alive = true;
    o.energy = 1.0;
    sim.organisms.push(o);
    let mut south_east = 0;
    for t in 0..40u64 {
        sim.tick_count = 10_000 + t;
        sim.organisms[0].wander_target = None;
        sim.organisms[0].curiosity_drive = 1.0;
        tick_curiosity_exploration(&mut sim);
        let (tx, ty) = sim.organisms[0].wander_target.expect("curious and rested");
        assert!((5..=WIDTH as i32 - 5).contains(&tx) && (5..=HEIGHT as i32 - 5).contains(&ty));
        if tx > 595 && ty > 295 {
            south_east += 1;
        }
    }
    assert!(south_east > 0, "no target ever landed past the old 600x300 edge");
}

#[test]
fn a_settled_curious_person_takes_a_day_out_and_comes_home() {
    let mut sim = Simulation::new(7);
    let i = (0..sim.organisms.len())
        .find(|&i| {
            let o = &sim.organisms[i];
            crate::sim::people::wander::is_good_land_target(&sim, o.x as i32, o.y as i32)
        })
        .unwrap();
    sim.tick_n(1);
    let fit = |sim: &mut Simulation, curiosity: f32| {
        let o = &mut sim.organisms[i];
        (o.energy, o.hydration, o.health, o.fear_level) = (1.0, 1.0, 1.0, 0.0);
        (o.age, o.max_age, o.grief_ticks, o.pregnant) = (3_000, 12_000, 0, false);
        (o.journey, o.intent, o.wander_target, o.settled_until) = (None, None, None, 0);
        (o.traits.curiosity, o.curiosity_drive) = (curiosity, 1.0);
        let here = (o.x as i32, o.y as i32);
        o.routine = Some(crate::sim::people::routine::Routine {
            day: 0,
            group: crate::sim::people::routine::Group::Child,
            season: 0,
            home: here,
            play: here,
            workshop: None,
            work_spot: None,
            gather: None,
            school: None,
            festival: None,
            centre: None,
            water: None,
        });
        assert!(o.is_rooted());
    };
    let set_out = |sim: &Simulation| sim.organisms[i].journey.as_ref().map(|j| j.target);
    // Winter trips need food packed first; this one is in summer.
    fit(&mut sim, 0.8);
    sim.tick_count = 600 + 200;
    tick_curiosity_exploration(&mut sim);
    let to = set_out(&sim).expect("curious, free and well");
    let o = &sim.organisms[i];
    assert!((to.0 - o.x as i32).abs() + (to.1 - o.y as i32).abs() > crate::organism::mind::ERRAND_REACH);
    assert!(o.curiosity_drive < 0.5);
    for (curiosity, at) in [(0.3, 200), (0.8, 400)] {
        fit(&mut sim, curiosity);
        sim.tick_count = 600 + at;
        tick_curiosity_exploration(&mut sim);
        assert_eq!(
            set_out(&sim),
            None,
            "not the incurious, and not so late in the day"
        );
    }
}
