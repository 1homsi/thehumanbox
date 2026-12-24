//! The dead are remembered, and kept in one place. A tribe lays its grown
//! dead in a cemetery: a shrine in the middle of a gridded yard a little way
//! from the houses, filled from the heart outwards. When the yard is full the
//! oldest stones weather away to make room, so a village that has lasted for
//! generations has a graveyard to show for it and not a scatter of stones
//! across its streets.

use crate::hashing::FxHashSet;
use crate::math::DetMath;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::simulation::civ_tick::{footprint_cells, footprint_set, prop_site_is_clear};
use crate::sim::simulation::Simulation;

/// Ticks between burials.
pub(crate) const GRAVE_STEP: u64 = 120;
/// Gravestones laid per pass.
const PER_PASS: usize = 4;
/// Most gravestones one tribe's cemetery holds.
const MAX_PER_TRIBE: usize = 48;
/// Farthest from its home a death is still carried to the cemetery, in tiles.
const HOME_RANGE: f32 = 18.0;
/// How far from the tribe's home its cemetery lies, in tiles.
const CEMETERY_DISTANCE: f32 = 13.0;
/// How far the yard reaches from its shrine, in tiles.
const YARD_REACH: i32 = 6;

/// A stable angle for a tribe's cemetery, so it is always on the same side.
fn cemetery_angle(lineage: &str) -> f32 {
    let mut h: u32 = 2166136261;
    for b in lineage.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16777619);
    }
    (h % 360) as f32 * std::f32::consts::PI / 180.0
}

/// Plots of a yard around its shrine at (cx, cy): every other tile in rows
/// and columns, nearest the shrine first.
fn yard_plots(cx: i32, cy: i32) -> Vec<(i32, i32)> {
    let mut plots: Vec<(i32, i32)> = (-YARD_REACH..=YARD_REACH)
        .step_by(2)
        .flat_map(|dy| (-YARD_REACH..=YARD_REACH).step_by(2).map(move |dx| (dx, dy)))
        .filter(|&(dx, dy)| (dx, dy) != (0, 0))
        .collect();
    plots.sort_by_key(|&(dx, dy)| (dx * dx + dy * dy, dy, dx));
    plots.into_iter().map(|(dx, dy)| (cx + dx, cy + dy)).collect()
}

impl Simulation {
    /// A funeral helps only on reaching the cemetery. A companion already
    /// there can offer more comfort than a solitary visit.
    pub(crate) fn pay_respects(&mut self, idx: usize) {
        let me = &self.organisms[idx];
        let here = (me.x as i32, me.y as i32);
        let near = |x: i32, y: i32| (here.0 - x).abs().max((here.1 - y).abs());
        if !me.alive
            || me.grief_ticks == 0
            || !self.settlements.buildings.iter().any(|b| {
                b.kind == BuildingKind::GraveStone
                    && b.owner_lineage.as_deref() == Some(me.lineage_id.as_str())
                    && near(b.x, b.y) <= 4
            })
        {
            return;
        }
        let companion = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(j, o)| {
                *j != idx
                    && o.alive
                    && o.lineage_id == me.lineage_id
                    && o.grief_ticks > 0
                    && near(o.x as i32, o.y as i32) <= 2
                    && me.org_trust.get(o.id.as_str()).is_none_or(|&t| t > -0.2)
            })
            .min_by_key(|(j, o)| {
                (
                    !crate::sim::people::lessons::close_kin(me, o),
                    !me.friends.contains_key(o.id.as_str()),
                    *j,
                )
            })
            .map(|(_, o)| o.id.to_string());
        let me = &mut self.organisms[idx];
        me.comfort = (me.comfort + 0.05).min(1.);
        me.grief_ticks = me
            .grief_ticks
            .saturating_sub(if companion.is_some() { 36 } else { 12 });
        if let Some(id) = companion {
            let trust = me.org_trust.entry(id).or_default();
            *trust = (*trust + 0.05).min(1.);
            me.loneliness = (me.loneliness - 0.1).max(0.);
            me.think("remembering someone together", self.tick_count);
        } else {
            me.think("paying my respects", self.tick_count);
        }
    }

    /// Where a tribe's cemetery lies: the first of eight bearings from its
    /// home whose shrine tile and most of whose yard are clear.
    fn cemetery_site(
        &mut self,
        lineage: &str,
        home: (f32, f32),
        occupied: &FxHashSet<(i32, i32)>,
    ) -> Option<(i32, i32)> {
        if let Some(&site) = self.culture.cemeteries.get(lineage) {
            return Some(site);
        }
        let start = cemetery_angle(lineage);
        for step in 0..8 {
            let a = start + step as f32 * std::f32::consts::FRAC_PI_4;
            let c = (
                (home.0 + a.det_cos() * CEMETERY_DISTANCE).round() as i32,
                (home.1 + a.det_sin() * CEMETERY_DISTANCE).round() as i32,
            );
            if !prop_site_is_clear(&self.grid, occupied, BuildingKind::Shrine, c.0, c.1) {
                continue;
            }
            let room = yard_plots(c.0, c.1)
                .into_iter()
                .filter(|&(x, y)| prop_site_is_clear(&self.grid, occupied, BuildingKind::GraveStone, x, y))
                .count();
            if room >= 16 {
                self.culture.cemeteries.insert(lineage.to_string(), c);
                return Some(c);
            }
        }
        None
    }

    pub(crate) fn tick_graves(&mut self) {
        if self.culture.grave_queue.is_empty() {
            return;
        }
        let queue: Vec<(String, f32, f32)> = std::mem::take(&mut self.culture.grave_queue);
        let mut occupied = footprint_set(self.settlements.buildings.iter());
        let mut laid = 0;
        for (lineage, x, y) in queue {
            if laid >= PER_PASS {
                self.culture.grave_queue.push((lineage, x, y));
                continue;
            }
            let Some(home) = self
                .tribes
                .lineage_homes
                .get(&lineage)
                .map(|h| (h[0] as f32, h[1] as f32))
            else {
                continue;
            };
            if (x - home.0).det_hypot(y - home.1) > HOME_RANGE {
                continue;
            }
            let Some((cx, cy)) = self.cemetery_site(&lineage, home, &occupied) else {
                continue;
            };
            // A cemetery has its shrine before its first grave.
            let has_shrine = self
                .settlements
                .buildings
                .iter()
                .any(|b| b.kind == BuildingKind::Shrine && b.decorative && (b.x, b.y) == (cx, cy));
            if !has_shrine {
                let id = self.settlements.next_building_id;
                self.settlements.next_building_id += 1;
                let mut shrine = Building::new(
                    id,
                    BuildingKind::Shrine,
                    cx,
                    cy,
                    Some(lineage.clone()),
                    self.tick_count,
                );
                shrine.condition = 1.0;
                shrine.decorative = true;
                self.settlements.buildings.push(shrine);
                occupied.extend(footprint_cells(BuildingKind::Shrine, cx, cy));
            }
            // A full yard lets its oldest stone weather away.
            let mut mine: Vec<(u64, u32)> = self
                .settlements
                .buildings
                .iter()
                .filter(|b| {
                    b.kind == BuildingKind::GraveStone && b.owner_lineage.as_deref() == Some(lineage.as_str())
                })
                .map(|b| (b.built_at_tick, b.id))
                .collect();
            if mine.len() >= MAX_PER_TRIBE {
                mine.sort();
                let (_, oldest) = mine[0];
                if let Some(old) = self.settlements.buildings.iter().find(|b| b.id == oldest) {
                    for cell in footprint_cells(old.kind, old.x, old.y) {
                        occupied.swap_remove(&cell);
                    }
                }
                self.settlements.buildings.retain(|b| b.id != oldest);
            }
            let Some((sx, sy)) = yard_plots(cx, cy).into_iter().find(|&(px, py)| {
                prop_site_is_clear(&self.grid, &occupied, BuildingKind::GraveStone, px, py)
            }) else {
                continue;
            };
            let id = self.settlements.next_building_id;
            self.settlements.next_building_id += 1;
            let mut mourners: Vec<_> = self
                .organisms
                .iter()
                .enumerate()
                .filter(|(_, o)| {
                    o.alive
                        && o.lineage_id.as_str() == lineage
                        && o.grief_ticks > 0
                        && o.sickness.infection() < 0.4
                        && o.health > 0.45
                        && o.work.is_none()
                        && o.fear_level < 0.4
                        && o.energy > 0.5
                        && o.hydration > 0.5
                        && o.intent.is_none()
                        && o.journey.is_none()
                        && o.wander_target.is_none()
                        && o.mounted_vehicle.is_none()
                        && (o.x - x).det_hypot(o.y - y) <= HOME_RANGE
                })
                .map(|(i, o)| {
                    (
                        std::cmp::Reverse(o.grief_ticks),
                        (o.x - x).det_hypot(o.y - y) as u32,
                        i,
                    )
                })
                .collect();
            mourners.sort_unstable();
            let mut places = yard_plots(sx, sy)
                .into_iter()
                .filter(|&(x, y)| {
                    (x, y) != (sx, sy)
                        && (x - sx).abs().max((y - sy).abs()) <= 2
                        && !occupied.contains(&(x, y))
                        && self.is_good_land_target(x, y)
                })
                .take(5)
                .collect::<Vec<_>>()
                .into_iter();
            for (_, _, i) in mourners {
                let Some(place) = places.next() else {
                    break;
                };
                self.organisms[i].begin_journey(place, "walking with the mourners", self.tick_count);
                if self.organisms[i].journey.is_some() {
                    self.organisms[i].think("walking with the mourners", self.tick_count);
                }
            }
            let mut grave = Building::new(
                id,
                BuildingKind::GraveStone,
                sx,
                sy,
                Some(lineage),
                self.tick_count,
            );
            grave.condition = 1.0;
            grave.decorative = true;
            self.settlements.buildings.push(grave);
            occupied.insert((sx, sy));
            laid += 1;
        }
        if laid > 0 {
            self.settlements.building_state_revision =
                self.settlements.building_state_revision.wrapping_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tiles::Tile;

    fn world() -> Simulation {
        let mut sim = Simulation::new(33);
        sim.settlements.buildings.clear();
        for y in 40..160 {
            for x in 40..160 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
        sim
    }

    fn graves(sim: &Simulation) -> Vec<(i32, i32)> {
        sim.settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::GraveStone)
            .map(|b| (b.x, b.y))
            .collect()
    }

    #[test]
    fn a_funeral_requires_arrival_and_a_real_grave() {
        let mut s = world();
        s.organisms.truncate(2);
        for o in &mut s.organisms {
            o.lineage_id = "clan".into();
            o.x = 100.;
            o.y = 100.;
            o.energy = 1.;
            o.hydration = 1.;
            o.grief_ticks = 100;
            o.fear_level = 0.;
            o.wander_target = None;
        }
        s.culture.grave_queue.push(("clan".into(), 100., 100.));
        s.tick_graves();
        let at = s.organisms[0].journey.as_ref().unwrap().target;
        assert_eq!(s.organisms[0].grief_ticks, 100);
        for o in &mut s.organisms {
            o.x = at.0 as f32;
            o.y = at.1 as f32;
        }
        s.validate_or_assign_wander_target(0, None, None);
        assert_eq!(s.organisms[0].grief_ticks, 64);
        assert!(s.organisms[0].org_trust[s.organisms[1].id.as_str()] > 0.);
        s.settlements.buildings.clear();
        s.pay_respects(1);
        assert_eq!(s.organisms[1].grief_ticks, 100);
    }

    #[test]
    fn a_mourner_who_arrived_since_their_last_turn_still_pays_respects() {
        for stride in [1, 256] {
            for (late, grief) in [(false, 88), (true, 100)] {
                let mut s = world();
                s.pace.stride = stride;
                s.organisms.truncate(1);
                let o = &mut s.organisms[0];
                (o.lineage_id, o.x, o.y) = ("clan".into(), 100., 100.);
                (o.energy, o.hydration, o.grief_ticks) = (1., 1., 100);
                (o.fear_level, o.wander_target) = (0., None);
                s.culture.grave_queue.push(("clan".into(), 100., 100.));
                s.tick_graves();
                let trip = s.organisms[0].journey.clone().unwrap();
                (s.organisms[0].x, s.organisms[0].y) = (trip.target.0 as f32, trip.target.1 as f32);
                s.tick_count = trip.expires_at + s.turn_every() - 2 + u64::from(late);
                s.validate_or_assign_wander_target(0, None, None);
                assert_eq!(s.organisms[0].grief_ticks, grief, "stride {stride}, late {late}");
            }
        }
    }

    #[test]
    fn grieving_neighbors_walk_to_the_burial_and_overflow_waits() {
        let mut sim = world();
        for o in sim.organisms.iter_mut().take(3) {
            o.alive = true;
            o.x = 100.;
            o.y = 100.;
            o.lineage_id = "clan".into();
            o.grief_ticks = 100;
            o.fear_level = 0.;
            o.energy = 1.;
            o.hydration = 1.;
            o.wander_target = None;
        }
        sim.culture.grave_queue = vec![("clan".into(), 100., 100.); 5];
        sim.tick_graves();
        assert_eq!(sim.culture.grave_queue.len(), 1);
        assert!(sim
            .organisms
            .iter()
            .take(3)
            .all(|o| o.thought == "walking with the mourners"));
        sim.tick_graves();
        assert_eq!(graves(&sim).len(), 5);
    }

    #[test]
    fn the_dead_lie_together_in_one_cemetery_with_a_shrine_apart_from_the_houses() {
        let mut sim = world();
        // Deaths all over the village still end in one yard.
        for (dx, dy) in [(1.0, 0.0), (-6.0, 3.0), (5.0, -7.0), (0.0, 9.0), (-8.0, -8.0)] {
            sim.culture
                .grave_queue
                .push(("clan".into(), 100.0 + dx, 100.0 + dy));
        }
        sim.tick_graves();
        let stones = graves(&sim);
        assert_eq!(stones.len(), 4, "four graves per pass");
        let shrines: Vec<&Building> = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::Shrine)
            .collect();
        assert_eq!(shrines.len(), 1, "a cemetery has one shrine");
        let (cx, cy) = (shrines[0].x, shrines[0].y);
        let away = (f64::from(cx - 100).det_powi(2) + f64::from(cy - 100).det_powi(2)).sqrt();
        assert!(away > 8.0, "the cemetery sits on the houses: {away}");
        for (x, y) in &stones {
            assert!(
                (x - cx).abs() <= YARD_REACH && (y - cy).abs() <= YARD_REACH,
                "a stone strayed from the yard"
            );
        }
        let distinct: std::collections::HashSet<_> = stones.iter().collect();
        assert_eq!(distinct.len(), stones.len());
        // The fifth burial waits for the next pass alongside a new arrival.
        assert_eq!(sim.culture.grave_queue.len(), 1);
        sim.culture.grave_queue.push(("clan".into(), 101.0, 100.0));
        sim.tick_graves();
        assert_eq!(graves(&sim).len(), 6);
        assert!(sim.culture.grave_queue.is_empty());
        assert_eq!(
            sim.settlements
                .buildings
                .iter()
                .filter(|b| b.kind == BuildingKind::Shrine)
                .count(),
            1
        );
    }

    #[test]
    fn a_full_cemetery_lets_its_oldest_stone_weather_away() {
        let mut sim = world();
        for round in 0..(MAX_PER_TRIBE as u64 + 6) {
            sim.tick_count = 1_000 + round * 10;
            sim.culture.grave_queue.push(("clan".into(), 101.0, 100.0));
            sim.tick_graves();
        }
        let stones: Vec<&Building> = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| b.kind == BuildingKind::GraveStone)
            .collect();
        assert_eq!(stones.len(), MAX_PER_TRIBE);
        let oldest = stones.iter().map(|b| b.built_at_tick).min().unwrap();
        assert!(
            oldest >= 1_000 + 6 * 10,
            "the first stones were not the ones to go"
        );
    }

    #[test]
    fn a_grown_person_who_dies_is_buried_and_a_child_is_not() {
        use crate::organism::organism::Organism;
        let mut sim = world();
        sim.organisms.clear();
        for (id, age) in [("adult", 9_000u32), ("child", 1_000)] {
            let mut o = Organism::new(
                id,
                id.into(),
                100.0,
                100.0,
                0,
                String::new(),
                "clan",
                20_000,
                Default::default(),
            );
            o.alive = true;
            o.age = age;
            o.health = -1.0;
            sim.organisms.push(o);
        }
        for _ in 0..30 {
            sim.tick();
            if sim.organisms.iter().all(|o| !o.alive) {
                break;
            }
        }
        assert!(sim.organisms.iter().all(|o| !o.alive), "they did not die");
        sim.tick_graves();
        assert_eq!(graves(&sim).len(), 1, "one grown person died, so one grave");
    }

    #[test]
    fn far_from_home_or_without_a_home_nobody_is_buried() {
        let mut sim = world();
        sim.culture.grave_queue.push(("clan".into(), 45.0, 45.0));
        sim.culture.grave_queue.push(("nomads".into(), 101.0, 100.0));
        sim.tick_graves();
        assert!(sim.settlements.buildings.is_empty());
    }
}
