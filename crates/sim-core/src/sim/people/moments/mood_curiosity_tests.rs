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
