//! Weekly worship has two phases: deciding to go, then meeting people on site.
//! An interrupted trip confers no comfort and generates no public event.

use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::settlements::buildings::BuildingKind as BK;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;

/// Every seventh day is the day of service.
const WEEK_DAYS: u64 = 7;
const SERVICE_DAY: u64 = 6;
/// The service runs from this fraction of the day to the second.
const GATHER: u64 = DAY_LENGTH * 45 / 100;
const SESSION: u64 = 60;
/// A temple must be this close to a tribe's home (in tiles) for the tribe to worship there.
const TEMPLE_REACH: i32 = 24;
/// People this close to the temple are in the congregation.
const CONGREGATION: i32 = 6;

/// Buildings where a tribe holds its weekly service.
fn is_temple(kind: BK) -> bool {
    matches!(
        kind,
        BK::Temple | BK::Cathedral | BK::Shrine | BK::Mosque | BK::Synagogue | BK::Pagoda
    )
}

impl Simulation {
    /// The centre of the nearest temple or shrine that `lineage` built, within `TEMPLE_REACH` of `home`. Shrines are
    /// decorative in this world (grave shrines, props), so this takes any finished building of the tribe, not only
    /// the operational ones: a tribe with no temple worships at its own shrine.
    fn temple_for(&self, lineage: &str, home: (i32, i32)) -> Option<(i32, i32)> {
        self.settlements
            .buildings
            .iter()
            .filter(|b| b.owner_lineage.as_deref() == Some(lineage) && b.is_complete() && !b.is_ruined())
            .filter(|b| b.is_operational() && b.damage < 0.5 && is_temple(b.kind))
            .map(|b| {
                let (fw, fh) = b.kind.footprint();
                (b.x + fw as i32 / 2, b.y + fh as i32 / 2)
            })
            .filter(|&p| chebyshev(p, home) <= TEMPLE_REACH)
            .min_by_key(|&p| (chebyshev(p, home), p))
    }

    fn attends_service(&self, idx: usize) -> bool {
        let o = &self.organisms[idx];
        if !o.alive
            || o.journey.is_some()
            || o.mounted_vehicle.is_some()
            || o.work.is_some()
            || self.settlements.construction_shift.contains_key(&o.id)
            || o.energy < 0.35
            || o.hydration < 0.35
            || o.fear_level > 0.5
            || o.health < 0.45
            || o.sickness.infection() > 0.4
            || o.water_ticks > 0
            || matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
        {
            return false;
        }
        if o.specialty.as_deref() == Some("priest") || o.grief_ticks > 0 {
            return true;
        }
        // A weekly choice stable across reordering, save/load and repeated checks.
        let week = self.tick_count / DAY_LENGTH / WEEK_DAYS;
        let key =
            o.id.as_str()
                .bytes()
                .fold(week, |h, b| (h ^ u64::from(b)).wrapping_mul(1099511628211));
        let interest = 0.55 * o.heritage.piety() + 0.25 * o.traits.social_tendency + 0.35 * o.loneliness;
        (((key ^ (key >> 32)) % 1000) as f32) < interest * 1000.
    }

    pub(crate) fn assign_service(&mut self, idx: usize, spatial: &SpatialIndex) {
        let tick = self.tick_count;
        if (tick / DAY_LENGTH) % WEEK_DAYS != SERVICE_DAY || !self.on_minute(SESSION, idx as u64) {
            return;
        }
        let phase = tick % DAY_LENGTH;
        if !(GATHER..GATHER + 2 * SESSION).contains(&phase) || !self.attends_service(idx) {
            return;
        }
        let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        let home = (
            self.organisms[idx].home_x as i32,
            self.organisms[idx].home_y as i32,
        );
        let lineage = self.organisms[idx].lineage_id;
        let priest = self.organisms[idx].specialty.as_deref() == Some("priest");
        let Some(temple) = self.temple_for(&lineage, home) else {
            return;
        };
        if phase >= GATHER + SESSION {
            if chebyshev(here, temple) <= CONGREGATION {
                self.join_service(idx, spatial, temple, priest);
            }
            return;
        }
        let o = &self.organisms[idx];
        // A planned walk must leave enough energy and water for the return.
        // People already at the shrine may still join a service nearby.
        let travel = chebyshev(here, temple);
        if travel > 20
            || o.energy < 0.5 + travel as f32 * 0.008
            || o.hydration < 0.45 + travel as f32 * 0.006
            || (o.inv_food == 0 && o.energy < 0.7)
            || self.nature.weather().kind >= 2
        {
            return;
        }
        if o.intent.is_some() || o.wander_target.is_some() || chebyshev(here, temple) <= CONGREGATION {
            return;
        }
        let target = (
            temple.0 + spread(idx, tick, 9, 2),
            temple.1 + spread(idx, tick, 10, 2),
        );
        if self.set_outing_target(idx, target) {
            self.organisms[idx].think("going to the service", tick);
        }
    }

    fn join_service(&mut self, idx: usize, spatial: &SpatialIndex, temple: (i32, i32), priest: bool) {
        let tick = self.tick_count;
        let me = &self.organisms[idx];
        let lineage = me.lineage_id;
        let here = (me.x as i32, me.y as i32);
        let companion = spatial
            .query(temple.0, temple.1, CONGREGATION)
            .into_iter()
            .filter(|&j| j != idx && self.organisms[j].lineage_id == lineage && self.attends_service(j))
            .filter_map(|j| {
                let other = &self.organisms[j];
                let at = (other.x as i32, other.y as i32);
                let distance = chebyshev(here, at);
                (chebyshev(temple, at) <= CONGREGATION && distance <= 4).then_some((
                    other.grief_ticks == 0,
                    distance,
                    j,
                ))
            })
            .min();
        let Some((_, _, j)) = companion else {
            self.organisms[idx].think("a quiet moment at the shrine", tick);
            return;
        };
        let other = &self.organisms[j];
        let id = other.id.to_string();
        let name = other.name.clone();
        let mourning = other.grief_ticks > 0;
        let share = me.energy < 0.5 && me.inv_food == 0 && other.inv_food >= 2 && other.energy > 0.65;
        if share {
            self.organisms[j].inv_food -= 1;
            self.organisms[idx].inv_food += 1;
        }
        let me = &mut self.organisms[idx];
        me.loneliness = (me.loneliness - 0.16).max(0.);
        me.grief_ticks = me.grief_ticks.saturating_sub(30);
        let trust = me.org_trust.entry(id.clone()).or_default();
        *trust = (*trust + 0.04).min(1.);
        me.think(
            if priest {
                "leading the service"
            } else if mourning {
                "sitting with a mourner"
            } else {
                "at the service"
            },
            tick,
        );
        me.log_life_rel(
            tick,
            "religion",
            format!("sat with {name} at the weekly service"),
            Some(id),
            Some(name),
        );
        if priest {
            let name = self
                .tribes
                .lineage_names
                .get(lineage.as_str())
                .cloned()
                .unwrap_or_else(|| "A tribe".to_string());
            crate::sim::nature::world_events::push_event(
                &mut self.events,
                tick,
                "service",
                &name,
                "the priest leads the weekly service at the temple",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::spatial::SpatialIndex;
    use crate::world::tiles::Tile;

    /// Four adults of one tribe on open grass at (100, 100), a temple at (110, 100), person 0 a priest.
    fn temple_town() -> Simulation {
        let mut sim = Simulation::new(93);
        sim.organisms.truncate(4);
        for x in 85..=125 {
            for y in 85..=115 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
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
            o.specialty = None;
        }
        sim.organisms[0].specialty = Some("priest".into());
        let mut temple = Building::new(901, BuildingKind::Temple, 110, 100, Some("clan".into()), 0);
        temple.condition = 1.0;
        sim.settlements.buildings.push(temple);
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
        sim.organisms[0].specialty = Some("officer".into());
        sim.organisms[0].inv_water = 1;
        sim.grid.set(106, 100, Tile::Fire);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        sim.respond_locally(0, &spatial);
        assert!(sim.organisms[0].wander_target.is_none());
        let mut station = Building::new(902, BuildingKind::FireStation, 100, 101, Some("clan".into()), 0);
        station.condition = 1.;
        sim.settlements.buildings.push(station);
        sim.respond_locally(0, &spatial);
        assert_eq!(sim.grid.get(106, 100), Tile::Fire);
        let (x, y) = sim.organisms[0].wander_target.unwrap();
        sim.organisms[0].x = x as f32;
        sim.organisms[0].y = y as f32;
        sim.tick_count += 20;
        sim.respond_locally(0, &spatial);
        assert_eq!(sim.grid.get(106, 100), Tile::Ash);
        assert_eq!(sim.organisms[0].inv_water, 0);
    }

    #[test]
    fn nearby_patient_with_greatest_need_is_treated_first() {
        use crate::organism::skills::Skill;
        let mut sim = temple_town();
        sim.tick_count = 120;
        sim.organisms[0].specialty = Some("healer".into());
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
        sim.organisms[0].specialty = Some("doctor".into());
        sim.organisms[1].x = 112.;
        sim.organisms[1].sickness.set_infection(0.8);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut clinic = Building::new(902, BuildingKind::Clinic, 98, 100, Some("clan".into()), 0);
        clinic.condition = 1.;
        sim.settlements.buildings.push(clinic);
        sim.respond_locally(0, &spatial);
        assert!(sim.organisms[0].wander_target.is_none());
        let mut hospital = Building::new(903, BuildingKind::Hospital, 98, 103, Some("clan".into()), 0);
        hospital.condition = 1.;
        hospital.damage = 0.8;
        sim.settlements.buildings.push(hospital);
        sim.respond_locally(0, &spatial);
        assert!(sim.organisms[0].wander_target.is_none());
        sim.settlements.buildings.last_mut().unwrap().damage = 0.;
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
        sim.organisms[0].specialty = Some("doctor".into());
        sim.organisms[0].sickness.set_infection(0.);
        sim.organisms[1].sickness.set_infection(0.7);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        sim.respond_locally(0, &spatial);
        assert!(sim.organisms[1].sickness.infection() < 0.7);
        sim.organisms[0].specialty = Some("soldier".into());
        sim.organisms[1].fear_level = 0.7;
        let mut station = Building::new(903, BuildingKind::PoliceStation, 100, 101, Some("clan".into()), 0);
        station.condition = 1.;
        sim.settlements.buildings.push(station);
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
        sim.settlements.buildings.last_mut().unwrap().damage = 0.8;
        sim.assign_service(1, &spatial);
        assert_eq!(sim.organisms[1].loneliness, 0.9);
        sim.settlements.buildings.last_mut().unwrap().damage = 0.;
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
        sim.organisms[1].inv_food = 0;
        sim.organisms[0].inv_food = 2;
        sim.tick_count = service_tick(1);
        sim.assign_service(1, &SpatialIndex::build(&sim.organisms, 10));
        assert!(sim.organisms[1].wander_target.is_none());
        sim.organisms[0].x = 110.;
        sim.organisms[1].x = 111.;
        sim.tick_count += SESSION;
        sim.assign_service(1, &SpatialIndex::build(&sim.organisms, 10));
        assert_eq!(sim.organisms[0].inv_food, 1);
        assert_eq!(sim.organisms[1].inv_food, 1);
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
}
