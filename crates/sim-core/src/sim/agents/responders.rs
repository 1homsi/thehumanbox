//! Staff from working stations answer nearby calls. Travel remains an
//! ordinary outing. The effect needs a responder physically at the scene.
use super::family_outings::chebyshev;
use crate::sim::{age_stage::AgeStage, buildings::BuildingKind as Kind, simulation::Simulation};
use crate::world::tiles::Tile;

impl Simulation {
    pub(crate) fn respond_locally(&mut self, i: usize) {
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
            if o.infection >= 0.1 {
                return;
            }
            let patient = self.organisms.iter().position(|p| {
                p.alive
                    && p.lineage_id == o.lineage_id
                    && p.infection > 0.2
                    && chebyshev(here, (p.x as i32, p.y as i32)) <= 1
            });
            if let Some(j) = patient {
                let amount = if o.specialty.as_deref() == Some("doctor") {
                    0.05
                } else {
                    0.025
                };
                self.organisms[j].infection -= amount;
                self.organisms[j].think("receiving care", tick);
                self.organisms[i].think("treating a neighbor", tick);
            }
            return;
        }
        let Some(base) = self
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
            let Some(neighbor) = self.organisms.iter().position(|p| {
                p.alive
                    && p.lineage_id == o.lineage_id
                    && p.id != o.id
                    && p.fear_level >= 0.5
                    && chebyshev(base, (p.x as i32, p.y as i32)) <= 12
            }) else {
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
                    && self.buildings.iter().any(|b| {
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
