use super::*;

#[test]
fn classify_extinct_when_extinction_tick_set() {
    let v = classify(Some(5_000), &[100, 80, 50, 0], &[12, 10, 8, 0], 5_000, 0, 350);
    assert_eq!(v, Verdict::Extinct);
}

#[test]
fn classify_runaway_when_capped_at_max_pop_majority_of_run() {
    let samples = vec![250, 300, 300, 300, 300, 300, 300, 300, 300, 280];
    let v = classify(None, &samples, &[12; 10], 60_000, 8, 300);
    assert_eq!(v, Verdict::Runaway);
}

#[test]
fn classify_healthy_when_settled_below_the_population_limit() {
    let samples = vec![250, 320, 331, 340, 328, 335, 322, 330, 338, 326];
    let v = classify(None, &samples, &[12; 10], 60_000, 8, 350);
    assert_eq!(v, Verdict::Healthy);
}

#[test]
fn classify_runaway_when_pinned_at_the_population_limit() {
    let samples = vec![300, 350, 350, 350, 350, 350, 350, 350, 349, 350];
    let v = classify(None, &samples, &[12; 10], 60_000, 8, 350);
    assert_eq!(v, Verdict::Runaway);
}

#[test]
fn classify_stagnant_when_peak_under_30() {
    let samples = vec![25, 22, 20, 18, 15, 12, 10, 9];
    let v = classify(None, &samples, &[6; 8], 60_000, 4, 350);
    assert_eq!(v, Verdict::Stagnant);
}

#[test]
fn classify_stagnant_when_second_half_collapses() {
    let samples = vec![80, 90, 85, 70, 14, 12, 10, 11];
    let v = classify(None, &samples, &[8; 8], 60_000, 5, 350);
    assert_eq!(v, Verdict::Stagnant);
}

#[test]
fn classify_homogenized_when_lineages_collapse_in_long_run() {
    let samples = vec![80, 85, 90, 95, 100, 105];
    let lineages = vec![12, 10, 8, 5, 3, 2];
    let v = classify(None, &samples, &lineages, 60_000, 2, 350);
    assert_eq!(v, Verdict::Homogenized);
}

#[test]
fn classify_homogenized_only_after_long_run() {
    let samples = vec![80, 85];
    let lineages = vec![12, 2];
    let v = classify(None, &samples, &lineages, 10_000, 2, 350);
    assert_eq!(
        v,
        Verdict::Healthy,
        "short run shouldn't trigger homogenization verdict"
    );
}

#[test]
fn classify_healthy_when_population_is_stable() {
    let samples = vec![80, 90, 100, 110, 120, 115, 105, 100];
    let v = classify(None, &samples, &[10; 8], 60_000, 8, 350);
    assert_eq!(v, Verdict::Healthy);
}

#[test]
fn world_report_verdict_marks_harsh_worlds() {
    let report = WorldReport {
        land_tiles: 10_000,
        livable_tiles: 4_000,
        harsh_tiles: 6_000,
        water_tiles: 20_000,
        coastline_tiles: 900,
        land_components: 12,
        largest_land_component: 7_000,
        grassland_tiles: 4_000,
        forest_tiles: 0,
        wetland_tiles: 0,
        desert_tiles: 4_000,
        tundra_tiles: 2_000,
        volcanic_tiles: 0,
        jungle_tiles: 0,
        savanna_tiles: 0,
        taiga_tiles: 0,
        badlands_tiles: 0,
    };

    assert_eq!(report.verdict(), WorldVerdict::Harsh);
}

#[test]
fn world_report_verdict_marks_fragmented_worlds() {
    let report = WorldReport {
        land_tiles: 10_000,
        livable_tiles: 8_000,
        harsh_tiles: 2_000,
        water_tiles: 20_000,
        coastline_tiles: 1_100,
        land_components: 72,
        largest_land_component: 4_000,
        grassland_tiles: 6_000,
        forest_tiles: 2_000,
        wetland_tiles: 0,
        desert_tiles: 1_500,
        tundra_tiles: 500,
        volcanic_tiles: 0,
        jungle_tiles: 0,
        savanna_tiles: 0,
        taiga_tiles: 0,
        badlands_tiles: 0,
    };

    assert_eq!(report.verdict(), WorldVerdict::Fragmented);
}

#[test]
fn a_crowd_is_the_same_people_in_the_same_places_every_time() {
    let spawn = || {
        let mut sim = Simulation::new(42);
        let placed = crowd::spawn_crowd(&mut sim, 230);
        let spots: Vec<(String, i32, i32)> = sim
            .organisms
            .iter()
            .map(|o| (o.lineage_id.to_string(), o.x as i32, o.y as i32))
            .collect();
        (placed, spots)
    };
    let (placed, spots) = spawn();
    assert_eq!(placed, 230);
    assert_eq!(spawn(), (placed, spots));
}
