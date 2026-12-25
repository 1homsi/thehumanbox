use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::test_support::grass_patch;
use crate::world::tiles::Tile;

/// Four adults of one tribe on open grass at (100, 100), a temple at (110, 100), person 0 a priest.
fn temple_town() -> Simulation {
    let mut sim = Simulation::new(93);
    sim.organisms.truncate(4);
    grass_patch(&mut sim.grid, 85..=125, 85..=115);
    sim.tribes.settle("clan".into(), [100, 100, 0]);
    for o in sim.organisms.iter_mut() {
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
        o.x = 100.0;
        o.y = 100.0;
        o.belongings.set_specialty(None);
    }
    sim.organisms[0].belongings.set_specialty(Some("priest".into()));
    let mut temple = Building::new(901, BuildingKind::Temple, 110, 100, Some("clan".into()), 0);
    temple.condition = 1.0;
    sim.settlements.buildings_mut().push(temple);
    sim
}

/// A midday tick on the day of service whose minute matches person `idx`.
fn service_tick(idx: usize) -> u64 {
    let base = 6 * DAY_LENGTH + GATHER;
    base + (idx as u64 + 60 - base % 60) % 60
}

#[test]
fn dispatch_requires_a_station_and_a_fire_is_not_doused_from_afar() {
    let mut sim = temple_town();
    sim.tick_count = 120;
    sim.organisms[0].belongings.set_specialty(Some("officer".into()));
    sim.organisms[0].belongings.set_water(1);
    sim.grid.set(106, 100, Tile::Fire);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.respond_locally(0, &spatial);
    assert!(sim.organisms[0].wander_target.is_none());
    let mut station = Building::new(902, BuildingKind::FireStation, 100, 101, Some("clan".into()), 0);
    station.condition = 1.;
    sim.settlements.buildings_mut().push(station);
    sim.respond_locally(0, &spatial);
    assert_eq!(sim.grid.get(106, 100), Tile::Fire);
    let (x, y) = sim.organisms[0].wander_target.unwrap();
    sim.organisms[0].x = x as f32;
    sim.organisms[0].y = y as f32;
    sim.tick_count += 20;
    sim.respond_locally(0, &spatial);
    assert_eq!(sim.grid.get(106, 100), Tile::Ash);
    assert_eq!(sim.organisms[0].belongings.water(), 0);
}

#[test]
fn nearby_patient_with_greatest_need_is_treated_first() {
    use crate::organism::skills::Skill;
    let mut sim = temple_town();
    sim.tick_count = 120;
    sim.organisms[0].belongings.set_specialty(Some("healer".into()));
    sim.organisms[0].skills.set(Skill::Healing, 0.);
    sim.organisms[1].sickness.set_infection(0.3);
    sim.organisms[2].sickness.set_infection(0.7);
    sim.organisms[3].sickness.set_infection(0.9);
    sim.organisms[3].lineage_id = "other".into();
    sim.respond_locally(0, &SpatialIndex::build(&sim.organisms, 10));
    assert_eq!(sim.organisms[1].sickness.infection(), 0.3);
    assert!(sim.organisms[2].sickness.infection() < 0.7);
    assert_eq!(sim.organisms[3].sickness.infection(), 0.9);
    assert!(sim.organisms[0].skills.level(Skill::Healing) > 0.);
    assert!(sim.organisms[2]
        .org_trust
        .contains_key(sim.organisms[0].id.as_str()));
}

#[test]
fn house_call_range_depends_on_live_facilities_and_treatment_on_arrival() {
    let mut sim = temple_town();
    sim.tick_count = 120;
    sim.organisms[0].belongings.set_specialty(Some("doctor".into()));
    sim.organisms[1].x = 112.;
    sim.organisms[1].sickness.set_infection(0.8);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let mut clinic = Building::new(902, BuildingKind::Clinic, 98, 100, Some("clan".into()), 0);
    clinic.condition = 1.;
    sim.settlements.buildings_mut().push(clinic);
    sim.respond_locally(0, &spatial);
    assert!(sim.organisms[0].wander_target.is_none());
    let mut hospital = Building::new(903, BuildingKind::Hospital, 98, 103, Some("clan".into()), 0);
    hospital.condition = 1.;
    hospital.damage = 0.8;
    sim.settlements.buildings_mut().push(hospital);
    sim.respond_locally(0, &spatial);
    assert!(sim.organisms[0].wander_target.is_none());
    sim.settlements.buildings_mut().last_mut().unwrap().damage = 0.;
    sim.respond_locally(0, &spatial);
    let (x, y) = sim.organisms[0].wander_target.unwrap();
    assert_eq!(sim.organisms[1].sickness.infection(), 0.8);
    sim.organisms[0].x = x as f32;
    sim.organisms[0].y = y as f32;
    sim.tick_count += 20;
    sim.respond_locally(0, &SpatialIndex::build(&sim.organisms, 10));
    assert!(sim.organisms[1].sickness.infection() < 0.8);
}

#[test]
fn care_and_reassurance_require_contact() {
    let mut sim = temple_town();
    sim.tick_count = 120;
    sim.organisms[0].belongings.set_specialty(Some("doctor".into()));
    sim.organisms[0].sickness.set_infection(0.);
    sim.organisms[1].sickness.set_infection(0.7);
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.respond_locally(0, &spatial);
    assert!(sim.organisms[1].sickness.infection() < 0.7);
    sim.organisms[0].belongings.set_specialty(Some("soldier".into()));
    sim.organisms[1].fear_level = 0.7;
    let mut station = Building::new(903, BuildingKind::PoliceStation, 100, 101, Some("clan".into()), 0);
    station.condition = 1.;
    sim.settlements.buildings_mut().push(station);
    sim.respond_locally(0, &spatial);
    assert!(sim.organisms[1].fear_level < 0.7);
}

#[test]
fn the_priest_walks_to_the_temple_on_the_day_of_service() {
    let mut sim = temple_town();
    sim.tick_count = service_tick(0);
    sim.assign_service(0, &SpatialIndex::build(&sim.organisms, 10));
    let target = sim.organisms[0].wander_target.expect("the priest sets out");
    assert!(chebyshev(target, (110, 100)) <= 3, "target {target:?}");
}

#[test]
fn bereavement_and_belief_replace_seat_number() {
    let mut sim = temple_town();
    sim.organisms[2].heritage.devotion(0.);
    sim.organisms[2].traits.social_tendency = 0.;
    sim.organisms[2].loneliness = 0.;
    sim.organisms[1].grief_ticks = 100;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.tick_count = service_tick(2);
    sim.assign_service(2, &spatial);
    assert!(sim.organisms[2].wander_target.is_none());
    sim.tick_count = service_tick(1);
    sim.assign_service(1, &spatial);
    assert!(sim.organisms[1].wander_target.is_some());
}

#[test]
fn comfort_requires_a_real_meeting_and_a_standing_temple() {
    let mut sim = temple_town();
    sim.organisms[1].grief_ticks = 100;
    sim.organisms[1].loneliness = 0.9;
    sim.organisms[1].x = 110.;
    sim.tick_count = service_tick(1) + SESSION;
    sim.assign_service(1, &SpatialIndex::build(&sim.organisms, 10));
    assert_eq!(sim.organisms[1].grief_ticks, 100);
    sim.organisms[0].x = 111.;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.settlements.buildings_mut().last_mut().unwrap().damage = 0.8;
    sim.assign_service(1, &spatial);
    assert_eq!(sim.organisms[1].loneliness, 0.9);
    sim.settlements.buildings_mut().last_mut().unwrap().damage = 0.;
    sim.assign_service(1, &spatial);
    assert_eq!(sim.organisms[1].grief_ticks, 70);
    assert!(sim.organisms[1].loneliness < 0.9);
    assert!(sim.organisms[1].org_trust[sim.organisms[0].id.as_str()] > 0.);
    assert!(sim.organisms[1].life_log.iter().any(|e| e.category == "religion"));
}

#[test]
fn a_mourner_stays_near_food_but_can_accept_a_meal_in_person() {
    let mut sim = temple_town();
    sim.organisms[1].energy = 0.42;
    sim.organisms[1].grief_ticks = 100;
    sim.organisms[1].belongings.set_food(0);
    sim.organisms[0].belongings.set_food(2);
    sim.tick_count = service_tick(1);
    sim.assign_service(1, &SpatialIndex::build(&sim.organisms, 10));
    assert!(sim.organisms[1].wander_target.is_none());
    sim.organisms[0].x = 110.;
    sim.organisms[1].x = 111.;
    sim.tick_count += SESSION;
    sim.assign_service(1, &SpatialIndex::build(&sim.organisms, 10));
    assert_eq!(sim.organisms[0].belongings.food(), 1);
    assert_eq!(sim.organisms[1].belongings.food(), 1);
}

#[test]
fn a_departure_is_not_a_public_ceremony() {
    let mut sim = temple_town();
    sim.tick_count = service_tick(0);
    sim.assign_service(0, &SpatialIndex::build(&sim.organisms, 10));
    assert!(!sim.events.iter().any(|e| e.etype == "service"));
    sim.tick_count += SESSION;
    sim.organisms[0].x = 111.;
    sim.organisms[1].x = 110.;
    sim.organisms[1].grief_ticks = 50;
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    sim.organisms[1].sickness.set_infection(0.8);
    sim.assign_service(0, &spatial);
    assert!(!sim.events.iter().any(|e| e.etype == "service"));
    sim.organisms[1].sickness.set_infection(0.);
    sim.assign_service(0, &spatial);
    assert_eq!(sim.events.iter().filter(|e| e.etype == "service").count(), 1);
}

#[test]
fn no_service_on_other_days() {
    let mut sim = temple_town();
    // The sixth day (index 5) is an ordinary day: the same midday hour sets nobody out.
    let other = 5 * DAY_LENGTH + GATHER;
    sim.tick_count = other + (60 - other % 60) % 60;
    sim.assign_service(0, &SpatialIndex::build(&sim.organisms, 10));
    assert!(sim.organisms[0].wander_target.is_none());
}
