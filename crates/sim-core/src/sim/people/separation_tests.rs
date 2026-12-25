use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{self, grass_patch};
use crate::world::tiles::Tile;

/// Copy the people into the columns, as the tick does, then ease the crowd.
fn separate_crowds(sim: &mut Simulation) {
    sim.organism_columns.sync_from(&sim.organisms);
    separate_crowds_indexed(sim);
}

fn person(id: &str, x: f32, y: f32) -> Organism {
    let mut o = test_support::person(id, "x", "lin", (x, y), 0, 9000);
    o.alive = true;
    o
}

#[test]
fn two_people_on_one_tile_move_apart() {
    let mut sim = Simulation::new(5);
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 40..44, 40..44);
    sim.organisms.push(person("a", 41.5, 41.5));
    sim.organisms.push(person("b", 41.5, 41.5));
    separate_crowds(&mut sim);
    let gap = (sim.organisms[1].x - sim.organisms[0].x).abs();
    assert!(gap > 0.1, "people on one spot are eased apart, gap {gap}");
}

#[test]
fn someone_walking_to_a_goal_is_not_pushed_off_their_tile() {
    use crate::organism::mind::{Intent, Purpose};
    let mut sim = Simulation::new(5);
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 40..44, 40..44);
    let mut walker = person("a", 41.0, 41.0);
    walker.intent = Some(Intent::new(
        Purpose::Roam,
        (41, 41),
        (43, 41),
        1,
        None,
        "taking a walk",
        0,
    ));
    sim.organisms.push(walker);
    sim.organisms.push(person("b", 41.3, 41.0));
    for _ in 0..12 {
        separate_crowds(&mut sim);
    }
    let walker = &sim.organisms[0];
    assert_eq!((walker.x as i32, walker.y as i32), (41, 41));
    assert!(sim.organisms[1].x - walker.x > 0.5);
}

#[test]
fn someone_aboard_a_boat_stays_on_it_while_the_crowd_eases_apart() {
    use crate::sim::transport::transportation::{TransportKind, Vehicle};
    let mut sim = Simulation::new(5);
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 40..44, 40..44);
    sim.organisms.push(person("a", 41.0, 41.0));
    sim.organisms.push(person("b", 41.0, 41.0));
    sim.transport.add_vehicle(Vehicle {
        id: 1,
        kind: TransportKind::Boat,
        owner_lineage: "lin".into(),
        x: 41,
        y: 41,
        occupants: vec!["a".into()],
        cargo: 0,
        route: vec![(41, 42)],
        ready_tick: 0,
        harbour: None,
        bound_for: None,
        ferry: None,
        rail_line: None,
        keeper: None,
    });
    for _ in 0..30 {
        separate_crowds(&mut sim);
    }
    assert_eq!(
        (sim.organisms[0].x, sim.organisms[0].y),
        (41.0, 41.0),
        "the passenger stays aboard"
    );
    assert!(sim.organisms[1].x != 41.0, "the one on foot still steps aside");
}

#[test]
fn a_close_pair_is_eased_apart_but_not_pushed_into_water() {
    let mut sim = Simulation::new(5);
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 40..44, 40..44);
    sim.organisms.push(person("a", 41.3, 41.5));
    sim.organisms.push(person("b", 41.7, 41.5));
    let gap = |sim: &Simulation| sim.organisms[1].x - sim.organisms[0].x;
    let before = gap(&sim);
    separate_crowds(&mut sim);
    assert!(
        gap(&sim) > before,
        "the pair moved apart ({before} -> {})",
        gap(&sim)
    );
    assert!(gap(&sim) <= PERSONAL_SPACE + 0.2, "and not past personal space");
}

#[test]
fn nobody_is_pushed_onto_unwalkable_ground() {
    let mut sim = Simulation::new(5);
    sim.organisms.clear();
    grass_patch(&mut sim.grid, 40..44, 40..44);
    // Rock lies just left of the pair; the left-hand person would be
    // pushed onto it, so that move is refused.
    sim.grid.set(39, 41, Tile::Rock);
    sim.organisms.push(person("a", 40.05, 41.5));
    sim.organisms.push(person("b", 40.35, 41.5));
    separate_crowds(&mut sim);
    assert!(
        (sim.organisms[0].x - 40.05).abs() < 1e-6,
        "the left person did not move onto rock"
    );
    for o in &sim.organisms {
        assert_ne!(
            sim.grid.get(o.x as i32, o.y as i32),
            Tile::Rock,
            "{} stepped onto rock",
            o.id
        );
    }
}
