//! Staff from working stations answer nearby calls. Travel remains an
//! ordinary outing. The effect needs a responder physically at the scene.
use super::family_outings::chebyshev;
use crate::organism::skills::Skill;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::settlements::buildings::BuildingKind as Kind;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::world::tiles::Tile;

impl Simulation {
    /// A house call needs a functioning local practice. Neighbors can still
    /// receive first aid in person before the town has a clinic.
    fn medical_round(&mut self, i: usize, spatial: &SpatialIndex) {
        let medic = &self.organisms[i];
        if medic.sickness.infection() >= 0.1 || medic.water_ticks > 0 {
            return;
        }
        let here = (medic.x as i32, medic.y as i32);
        let doctor = medic.specialty.as_deref() == Some("doctor");
        let mut radius = 1;
        self.settlements.buildings.any_near(here.0, here.1, 16, |b| {
            if b.owner_lineage == Some(medic.lineage_id)
                && b.is_operational()
                && b.damage < 0.5
                && chebyshev(here, (b.x, b.y)) <= 16
            {
                radius = radius.max(match b.kind {
                    Kind::Hospital => 14,
                    Kind::Clinic => 8,
                    _ => 1,
                });
            }
            radius == 14
        });
        let candidates = spatial.query(here.0, here.1, radius);
        let mut calls = Vec::new();
        for j in candidates {
            let p = &self.organisms[j];
            if !p.alive
                || i == j
                || p.lineage_id != medic.lineage_id
                || p.sickness.infection() <= 0.2
                || p.journey.is_some()
                || p.water_ticks > 0
            {
                continue;
            }
            let at = (p.x as i32, p.y as i32);
            let d = chebyshev(here, at);
            if d > radius || (d > 1 && medic.wander_target.is_some()) {
                continue;
            }
            // Finish bedside work before traveling. Within each group prefer
            // severe infection, frail patients and then the shorter walk.
            let severity = p.sickness.infection()
                + (1. - p.health) * 0.5
                + if matches!(p.age_stage(), AgeStage::Infant | AgeStage::Elder) {
                    0.1
                } else {
                    0.
                };
            calls.push((d > 1, -(severity * 100.) as i32, d, j, at));
        }
        calls.sort_unstable();
        for (travel, _, _, j, (x, y)) in calls {
            if travel {
                let mut sites = [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                sites.sort_by_key(|&p| chebyshev(here, p));
                if sites.into_iter().any(|p| self.set_outing_target(i, p)) {
                    self.organisms[i].think("making a house call", self.tick_count);
                    return;
                }
                continue;
            }
            let medic = &self.organisms[i];
            let skill = medic.skills.level(Skill::Healing);
            let dose = if doctor { 0.05 } else { 0.025 };
            let id = medic.id.to_string();
            let patient = &mut self.organisms[j];
            patient.sickness.ease(dose * (1. + 0.25 * skill));
            let trust = patient.org_trust.entry(id).or_default();
            *trust = (*trust + 0.02).min(1.);
            patient.think("receiving care", self.tick_count);
            self.organisms[i].think("treating a neighbor", self.tick_count);
            let witnesses = spatial.query(here.0, here.1, 3);
            self.learn_from_work(i, Skill::Healing, true, &witnesses);
            return;
        }
    }

    pub(crate) fn respond_locally(&mut self, i: usize, spatial: &SpatialIndex) {
        let o = &self.organisms[i];
        let station = match o.specialty.as_deref() {
            Some("officer") => Kind::FireStation,
            Some("soldier") => Kind::PoliceStation,
            Some("doctor" | "healer") => Kind::Clinic,
            _ => return,
        };
        if !self.on_minute(20, i as u64)
            || !o.alive
            || o.age_stage() != AgeStage::Adult
            || o.journey.is_some()
            || o.mounted_vehicle.is_some()
            || o.energy < 0.45
            || o.hydration < 0.45
            || o.fear_level > 0.55
            || o.health < 0.5
            || o.shift.is_some()
            || o.intent.is_some()
        {
            return;
        }
        let here = (o.x as i32, o.y as i32);
        let tick = self.tick_count;
        if station == Kind::Clinic {
            self.medical_round(i, spatial);
            return;
        }
        let Some(base) = self
            .settlements
            .buildings
            .iter()
            .filter(|b| {
                b.kind == station
                    && b.is_operational()
                    && b.damage < 0.5
                    && b.owner_lineage == Some(o.lineage_id)
            })
            .map(|b| (b.x, b.y))
            .filter(|&p| chebyshev(here, p) <= 14)
            .min_by_key(|&p| chebyshev(here, p))
        else {
            return;
        };
        if station == Kind::PoliceStation {
            if o.wander_target.is_some() {
                return;
            }
            let Some(neighbor) = spatial
                .query(base.0, base.1, 12)
                .into_iter()
                .filter(|&j| {
                    let p = &self.organisms[j];
                    p.alive
                        && p.lineage_id == o.lineage_id
                        && p.id != o.id
                        && p.fear_level >= 0.5
                        && chebyshev(base, (p.x as i32, p.y as i32)) <= 12
                })
                .max_by(|&a, &b| {
                    self.organisms[a]
                        .fear_level
                        .total_cmp(&self.organisms[b].fear_level)
                })
            else {
                return;
            };
            let person = &self.organisms[neighbor];
            let target = (person.x as i32, person.y as i32);
            if chebyshev(here, target) <= 1 {
                self.organisms[neighbor].fear_level -= 0.1;
                self.organisms[i].think("helping a frightened neighbor", tick);
            } else if self.set_outing_target(i, target) {
                self.organisms[i].think("answering a call for help", tick);
            }
            return;
        }
        let mut nearest = None;
        for y in base.1 - 10..=base.1 + 10 {
            for x in base.0 - 10..=base.0 + 10 {
                if self.grid.get(x, y) == Tile::Fire {
                    let d = chebyshev(here, (x, y));
                    if nearest.is_none_or(|(best, _, _)| d < best) {
                        nearest = Some((d, x, y));
                    }
                }
            }
        }
        let Some((d, x, y)) = nearest else { return };
        if o.inv_water == 0 {
            if self.grid.water_beside(here.0, here.1).is_some()
                || (chebyshev(here, base) <= 2
                    && self.settlements.buildings.iter().any(|b| {
                        b.kind == Kind::Well
                            && b.owner_lineage == Some(o.lineage_id)
                            && b.is_operational()
                            && chebyshev((b.x, b.y), base) <= 12
                    }))
            {
                self.organisms[i].inv_water = 1;
                self.organisms[i].think("filling a fire bucket", tick);
            } else if o.wander_target.is_none() {
                self.set_outing_target(i, base);
            }
        } else if d <= 1 {
            self.organisms[i].inv_water -= 1;
            self.grid.set(x, y, Tile::Ash);
            *self.grid.fire_intensity_mut(x, y) = 0.;
            self.organisms[i].think("putting out a fire", tick);
        } else if o.wander_target.is_none() {
            let mut points = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
            points.sort_by_key(|&p| chebyshev(here, p));
            if points.into_iter().any(|p| self.set_outing_target(i, p)) {
                self.organisms[i].think("carrying water to a fire", tick);
            }
        }
    }
}
