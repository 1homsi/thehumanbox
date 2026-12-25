use super::*;
use crate::organism::organism::Organism;
use crate::sim::farming::agriculture::{CropKind, Farm};
use crate::sim::simulation::Simulation;

fn person(id: usize, lineage: &str) -> Organism {
    let mut o = Organism::new(
        format!("p{id}"),
        format!("p{id}"),
        50.0,
        50.0,
        0,
        String::new(),
        lineage.to_string(),
        20_000,
        Default::default(),
    );
    o.alive = true;
    o
}

fn plot(id: u32, x: i32, owner: &str, ready: u64, harvested: bool) -> Farm {
    Farm {
        id,
        x,
        y: 60,
        owner_lineage: owner.to_string(),
        crop: CropKind::Wheat,
        planted_tick: ready.saturating_sub(1200),
        ready_tick: ready,
        harvested,
        prepared: false,
        season_timed: false,
        withered: false,
    }
}

fn world(people: usize) -> Simulation {
    let mut sim = Simulation::new(12);
    sim.organisms = (0..people).map(|i| person(i, "clan")).collect();
    sim.farming.farms.clear();
    sim.events.clear();
    sim.tribes.lineage_names.insert("clan".into(), "Ashfolk".into());
    for x in 40..80 {
        sim.grid.set(x, 60, Tile::Grass);
    }
    sim
}

fn pass(sim: &mut Simulation, ticks: u64) {
    let end = sim.tick_count + ticks;
    while sim.tick_count < end {
        sim.tick_count += FIELD_STEP;
        tick_fields(sim);
    }
}

#[test]
fn ripe_crops_left_standing_rot_and_go_to_seed() {
    let mut sim = world(4);
    sim.tick_count = 10_000;
    for i in 0..3 {
        sim.farming
            .farms
            .push(plot(i + 1, 40 + i as i32, "clan", 10_000, false));
    }
    pass(&mut sim, ROT_AFTER - FIELD_STEP);
    assert!(sim.farming.farms.iter().all(|f| !f.harvested), "rotted too soon");
    pass(&mut sim, FIELD_STEP * 2);
    assert!(
        sim.farming.farms.iter().all(|f| f.harvested),
        "ripe crops waited forever"
    );
    assert_eq!(
        sim.grid.get(40, 60),
        Tile::Food,
        "the rotted grain seeded nothing"
    );
    assert!(sim
        .events
        .iter()
        .any(|e| e.actor == "Ashfolk" && e.detail == "let 3 ripe fields rot unharvested"));
}

#[test]
fn idle_fallow_goes_wild_and_a_vanished_tribes_fields_go_first() {
    let mut sim = world(4);
    sim.tick_count = 20_000;
    sim.farming.farms.push(plot(1, 40, "clan", 20_000, true));
    sim.farming.farms.push(plot(2, 41, "gone", 20_000, true));
    pass(&mut sim, ABANDONED_WILD_AFTER + FIELD_STEP);
    let ids: Vec<u32> = sim.farming.farms.iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![1], "the vanished tribe's field should go wild first");
    pass(&mut sim, WILD_AFTER);
    assert!(
        sim.farming.farms.is_empty(),
        "an unworked fallow plot never went wild"
    );
}

fn deer_at(sim: &mut Simulation, x: f32) {
    use crate::organism::animal::{Animal, AnimalKind};
    sim.wildlife.clear_animals();
    sim.wildlife.release(Animal::new(1, x, 60.0, AnimalKind::Deer));
}

#[test]
fn grazers_eat_ripe_crops_unless_a_fence_guards_them() {
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    let mut sim = world(4);
    sim.tick_count = 10_000;
    for i in 0..40u32 {
        sim.farming
            .farms
            .push(plot(i + 1, 40 + i as i32, "clan", 10_000, false));
    }
    deer_at(&mut sim, 50.0);
    let living: FxHashSet<String> = ["clan".to_string()].into_iter().collect();
    let eaten_before = sim.farming.farms.iter().filter(|f| f.harvested).count();
    raid_crops(&mut sim, &living);
    let eaten: Vec<i32> = sim
        .farming
        .farms
        .iter()
        .filter(|f| f.harvested)
        .map(|f| f.x)
        .collect();
    assert!(eaten.len() > eaten_before, "the deer ate nothing");
    assert!(
        eaten.iter().all(|&x| (x - 50).abs() <= 3),
        "a crop out of reach was eaten"
    );

    // A fence beside the field keeps them off it.
    let mut sim = world(4);
    sim.tick_count = 10_000;
    for i in 0..40u32 {
        sim.farming
            .farms
            .push(plot(i + 1, 40 + i as i32, "clan", 10_000, false));
    }
    for x in 40..80 {
        let mut fence = Building::new(500 + x as u32, BuildingKind::Fence, x, 61, Some("clan".into()), 0);
        fence.condition = 1.0;
        sim.settlements.buildings.push(fence);
    }
    deer_at(&mut sim, 50.0);
    raid_crops(&mut sim, &living);
    assert!(
        sim.farming.farms.iter().all(|f| !f.harvested),
        "a fenced field was raided"
    );
    assert!(fenced(&sim, 50, 60, "clan"));
    assert!(!fenced(&sim, 50, 60, "other"), "someone else's fence guarded it");
}

#[test]
fn a_tribe_breaks_new_ground_only_while_it_needs_more_fields() {
    let mut sim = world(2);
    for i in 0..plot_allowance(2) as u32 {
        assert!(can_open_new_plot(&sim, "clan"));
        sim.farming
            .farms
            .push(plot(i + 1, 40 + i as i32, "clan", 0, false));
    }
    assert!(!can_open_new_plot(&sim, "clan"));
}

#[test]
fn a_shrunken_tribe_lets_its_spare_fields_go_sooner() {
    let mut sim = world(1);
    sim.tick_count = 30_000;
    for i in 0..10 {
        sim.farming
            .farms
            .push(plot(i + 1, 40 + i as i32, "clan", 30_000, true));
    }
    pass(&mut sim, ABANDONED_WILD_AFTER + FIELD_STEP);
    assert_eq!(sim.farming.farms.len(), plot_allowance(1));
}
