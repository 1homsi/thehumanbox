use super::*;
use crate::sim::settlements::buildings::Building;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::world::grid::WorldGrid;

/// A tribe that knows farming, with one house and open grass round it.
fn farming_tribe(seed: u64) -> (Simulation, String, (i32, i32)) {
    let mut sim = Simulation::new(seed);
    let lineage = sim.organisms[0].lineage_id;
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
        o.knowledge.discoveries_mut().insert("agriculture".to_string());
        o.inv_food = 3;
    }
    sim.tribes
        .lineage_eras
        .insert(lineage.to_string().into(), Era::Bronze);
    let (hx, hy) = (120, 120);
    for dy in -8..=8 {
        for dx in -8..=8 {
            sim.grid.set(hx + dx, hy + dy, Tile::Grass);
            sim.grid.fertility[WorldGrid::idx(hx + dx, hy + dy)] = 0.8;
        }
    }
    sim.farming.farms.clear();
    sim.settlements.buildings.clear();
    let mut house = Building::new(900, BuildingKind::Hut, hx, hy, Some(lineage.to_string()), 0);
    house.condition = 1.0;
    sim.settlements.buildings.push(house);
    (sim, lineage.to_string(), (hx, hy))
}

/// Tick of the first spring pass in the second year (season "recovery").
const SPRING: u64 = 9_000;

#[test]
fn spring_uses_saved_seeds_before_surplus_and_leaves_meals_for_families() {
    let (mut sim, lineage, home) = farming_tribe(4242);
    sim.tick_count = SPRING;
    let tribe = Tribe {
        lineage: lineage.clone(),
        members: vec![0, 1, 2],
        dwellings: vec![home],
    };
    for o in &mut sim.organisms[..3] {
        o.lineage_id = lineage.clone().into();
        o.energy = 0.8;
        o.inv_food = 2;
        o.tools.clear();
    }
    sim.organisms[0].inv_food = 1;
    sim.organisms[1].inv_food = 5;
    sim.organisms[2].tools.insert("seeds".into(), 2);
    sow_fields(&mut sim, &tribe, SPRING, &[]);
    assert_eq!(sim.farming.farms.len(), 2);
    assert!(!sim.organisms[2].has_tool("seeds"));
    assert_eq!(sim.organisms[0].inv_food, 1);
    assert_eq!(sim.organisms[1].inv_food, 5);
    assert_eq!(seed_supplier(&sim, &tribe), Some(1));
    sim.organisms[1].energy = 0.2;
    assert_eq!(seed_supplier(&sim, &tribe), None);
    sim.organisms[1].energy = 0.8;
    sim.organisms[1].inv_food = 2;
    assert_eq!(seed_supplier(&sim, &tribe), None);
}

#[test]
fn the_autumn_after_a_tick_is_the_next_decline_season() {
    assert_eq!(next_autumn(SPRING), 15_000);
    assert_eq!(next_autumn(14_999), 15_000);
    assert_eq!(
        next_autumn(15_000),
        27_000,
        "the autumn that starts a year is already past"
    );
    assert_eq!(next_autumn(0), 3_000);
}

#[test]
fn a_farming_town_opens_new_fields_in_its_belt_when_the_ground_by_the_houses_is_taken() {
    let (mut sim, lineage, (hx, hy)) = farming_tribe(7);
    for dy in -16..=16 {
        for dx in -16..=16 {
            sim.grid.set(hx + dx, hy + dy, Tile::Grass);
            sim.grid.fertility[WorldGrid::idx(hx + dx, hy + dy)] = 0.8;
        }
    }
    let mut occupied = sim.occupied();
    for dy in -8..=8 {
        for dx in -8..=8 {
            occupied.insert(hx + dx, hy + dy);
        }
    }
    assert_eq!(field_site(&sim, &[(hx, hy)], &occupied), None);
    let site = belt_site(&sim, &[(hx, hy)], &occupied).expect("a belt field");
    let ring = (site.0 - hx).abs().max((site.1 - hy).abs());
    assert!((BELT_REACH.0..=BELT_REACH.1).contains(&ring), "ring {ring}");
    assert!(!farm_belts(&sim).contains_key(&lineage), "no farming town yet");
}

#[test]
fn a_tribe_sows_its_first_field_in_spring_and_times_it_to_autumn() {
    let (mut sim, lineage, (hx, hy)) = farming_tribe(4_242);
    sim.tick_count = SPRING;
    assert_eq!(sim.season(), SOWING_SEASON);
    tick_village_fields(&mut sim);
    assert!(
        !sim.farming.farms.is_empty(),
        "a farming tribe with a house sows a field in spring"
    );
    let farm = &sim.farming.farms[0];
    assert!(
        (farm.x - hx).abs().max((farm.y - hy).abs()) >= SOW_MIN_REACH,
        "beside the house, not on it"
    );
    assert_eq!(farm.owner_lineage, lineage);
    assert!(farm.season_timed);
    assert_eq!(farm.ready_tick, next_autumn(SPRING) + AUTUMN_LEAD);
    assert!(
        farm.progress(SPRING + 1_000) < 1.0,
        "a spring field is still growing"
    );
}

#[test]
fn a_field_is_never_sown_under_a_larger_building() {
    let (mut sim, lineage, (hx, hy)) = farming_tribe(4_247);
    sim.tick_count = SPRING;
    // A 2x2 house east of the hut, covering (hx+2..=hx+3, hy..=hy+1). Everything else
    // but one open tile beyond it is sand, so the house's own outer tiles are the only
    // appealing ground in between.
    for dy in -8..=8 {
        for dx in -8..=8 {
            sim.grid.set(hx + dx, hy + dy, Tile::Sand);
            sim.grid.fertility[WorldGrid::idx(hx + dx, hy + dy)] = 0.0;
        }
    }
    let mut house = Building::new(901, BuildingKind::House, hx + 2, hy, Some(lineage.clone()), 0);
    house.condition = 1.0;
    sim.settlements.buildings.push(house);
    for (x, y) in [(hx + 2, hy), (hx + 3, hy), (hx + 2, hy + 1), (hx + 3, hy + 1)] {
        sim.grid.set(x, y, Tile::Grass);
        sim.grid.fertility[WorldGrid::idx(x, y)] = 0.8;
    }
    sim.grid.set(hx + 4, hy, Tile::Grass);
    sim.grid.fertility[WorldGrid::idx(hx + 4, hy)] = 0.8;
    let members: Vec<usize> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.lineage_id == lineage)
        .map(|(i, _)| i)
        .collect();
    let tribe = Tribe {
        lineage,
        members,
        dwellings: vec![(hx, hy)],
    };
    sow_fields(&mut sim, &tribe, SPRING, &[]);
    for farm in &sim.farming.farms {
        for building in &sim.settlements.buildings {
            let (fw, fh) = building.kind.footprint();
            let under = farm.x >= building.x
                && farm.x < building.x + i32::from(fw)
                && farm.y >= building.y
                && farm.y < building.y + i32::from(fh);
            assert!(
                !under,
                "a field at {:?} lies under a {:?}",
                (farm.x, farm.y),
                building.kind
            );
        }
    }
    assert_eq!(
        sim.farming.farms.first().map(|f| (f.x, f.y)),
        Some((hx + 4, hy)),
        "the only open ground past the house's footprint"
    );
}

#[test]
fn a_calendar_timed_field_ignores_weather_and_tending() {
    let (mut sim, _, _) = farming_tribe(4_243);
    sim.tick_count = SPRING;
    tick_village_fields(&mut sim);
    let ready = sim.farming.farms[0].ready_tick;
    assert_eq!(sim.farming.farms[0].adjust_ready_tick(SPRING + 100, -500), 0);
    assert_eq!(
        sim.farming.farms[0].ready_tick, ready,
        "the autumn harvest stays on its date"
    );
}

#[test]
fn nothing_is_sown_outside_spring() {
    let (mut sim, _, _) = farming_tribe(4_244);
    for tick in [0, 3_000, 6_000] {
        sim.tick_count = tick;
        tick_village_fields(&mut sim);
    }
    assert!(
        sim.farming.farms.is_empty(),
        "summer, autumn and winter sow nothing"
    );
}

#[test]
fn the_field_is_brought_in_in_autumn_then_sown_again_next_spring() {
    let (mut sim, lineage, _) = farming_tribe(4_245);
    sim.tick_count = SPRING;
    tick_village_fields(&mut sim);
    let ripe = sim.farming.farms[0].ready_tick;
    let food_before: u32 = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
        .map(|o| o.inv_food as u32)
        .sum::<u32>()
        + sim.stock_of(&lineage);

    sim.tick_count = ripe;
    tick_village_fields(&mut sim);
    let food_after: u32 = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
        .map(|o| o.inv_food as u32)
        .sum::<u32>()
        + sim.stock_of(&lineage);
    assert!(sim.farming.farms[0].harvested, "the ripe field is brought in");
    assert!(food_after > food_before, "the harvest adds food to the tribe");
    assert!(
        sim.organisms.iter().any(|o| o.thought == "harvesting the field"),
        "a person is seen working the harvest"
    );

    // Autumn and winter: the stubble stays fallow.
    sim.tick_count = ripe + 3_000;
    tick_village_fields(&mut sim);
    assert!(sim.farming.farms[0].harvested);

    // The next spring the plot is sown again.
    sim.tick_count = SPRING + 12_000;
    tick_village_fields(&mut sim);
    assert!(
        !sim.farming.farms[0].harvested,
        "the next spring re-sows the plot"
    );
    assert!(sim.organisms.iter().any(|o| o.thought == "sowing the field"));
}

#[test]
fn a_tribe_without_the_discovery_or_a_house_sows_nothing() {
    let mut sim = Simulation::new(4_246);
    sim.farming.farms.clear();
    sim.settlements.buildings.clear();
    sim.tick_count = SPRING;
    tick_village_fields(&mut sim);
    assert!(sim.farming.farms.is_empty());
}
