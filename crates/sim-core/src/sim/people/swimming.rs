//! Swimming. Time in the water makes a swimmer: the young learn fastest, and faster still beside someone
//! who already can. Someone who swims well tires slowly, keeps their head in deep water, and goes in after
//! a neighbour who is drowning. In cold water even they last only half as well.

use crate::organism::organism::Organism;
use crate::organism::skills::aptitude;
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::*;
use crate::world::tiles::Tile;

/// What one spell of practice teaches an adult who has never swum.
const LESSON: f32 = 0.02;
/// The same for one tick spent out of their depth or crossing.
const IN_THE_WATER: f32 = 0.001;
/// Longest a dip lasts, in ticks: a raced turn stands for more, but nobody spends all of it in the water.
const DIP: u64 = 12;
/// How much faster people learn beside a swimmer.
const TAUGHT: f32 = 2.5;
/// Someone this good can teach.
const TEACHES: f32 = 0.5;
/// Someone this good goes in after the drowning, from this far.
const RESCUES: f32 = 0.45;
const RESCUE_REACH: f32 = 5.0;
/// How near a learner has to be to a swimmer.
const BESIDE: f32 = 4.0;
/// Good enough to say they can swim.
const CAN_SWIM: f32 = 0.2;
/// Water colder than this (degrees) saps a swimmer.
const COLD_WATER: f32 = 8.0;

impl Simulation {
    pub(crate) fn water_is_cold(&self, x: i32, y: i32) -> bool {
        self.grid.temp_at(x, y) + self.season_temperature_now() < COLD_WATER
    }

    fn beside(&self, a: usize, b: usize, reach: f32) -> bool {
        let (a, b) = (&self.organisms[a], &self.organisms[b]);
        (a.x - b.x).abs().max((a.y - b.y).abs()) <= reach
    }

    fn swims_better(&mut self, idx: usize, gain: f32) {
        let o = &mut self.organisms[idx];
        let gain = gain * aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
        o.swim = (o.swim + gain * (1.0 - o.swim)).clamp(0.0, 1.0);
        if o.swim >= CAN_SWIM && o.discover("swimming") {
            o.log_event("learned to swim".into());
        }
    }

    /// A person practises swimming for `spells`, and the young ones of their tribe beside them learn by it.
    pub(crate) fn practise_swimming(&mut self, idx: usize, spells: f32) {
        let tribe = self.organisms[idx].lineage_id;
        let beside: Vec<usize> = (0..self.organisms.len())
            .filter(|&i| {
                i != idx
                    && self.organisms[i].alive
                    && self.organisms[i].lineage_id == tribe
                    && self.beside(idx, i, BESIDE)
            })
            .collect();
        let taught = beside.iter().any(|&i| self.organisms[i].swim >= TEACHES);
        self.swims_better(idx, LESSON * spells * if taught { TAUGHT } else { 1.0 });
        if self.organisms[idx].swim < TEACHES {
            return;
        }
        for i in beside {
            let young = matches!(self.organisms[i].age_stage(), AgeStage::Child | AgeStage::Teen);
            if young && self.organisms[i].swim < self.organisms[idx].swim {
                self.swims_better(i, LESSON * spells);
            }
        }
    }

    pub(crate) fn apply_water_fatigue(&mut self, idx: usize, x: i32, y: i32) {
        if self.grid.get(x, y) != Tile::Water
            || self.transport.vehicles.iter().any(|v| {
                v.kind == crate::sim::transport::transportation::TransportKind::Boat
                    && v.x == x
                    && v.y == y
                    && v.occupants
                        .first()
                        .is_some_and(|id| self.organisms[idx].id == *id)
            })
        {
            self.organisms[idx].water_ticks = 0;
            return;
        }

        let depth = self.grid.depth_at(x, y);
        let swim = self.organisms[idx].swim * if self.water_is_cold(x, y) { 0.5 } else { 1.0 };
        let ticks = self.organisms[idx].water_ticks.saturating_add(1);
        self.organisms[idx].water_ticks = ticks;
        self.swims_better(idx, IN_THE_WATER * self.turn_every().min(DIP) as f32);

        let tires_after = 4 + (20.0 * swim) as u32;
        let fatigue = (ticks.saturating_sub(tires_after) as f32 * 0.00045) + 0.0015 + depth * 0.004;
        let o = &mut self.organisms[idx];
        o.energy = (o.energy - fatigue * (1.0 - 0.6 * swim)).max(0.0);

        let panics_after = 12 + (50.0 * swim) as u32;
        if ticks > panics_after || depth > 0.45 + 0.4 * swim {
            let panic = (ticks.saturating_sub(panics_after) as f32 * 0.0007) + depth * 0.0025;
            let o = &mut self.organisms[idx];
            o.health = (o.health - panic * (1.0 - 0.6 * swim)).max(0.0);
            o.mark_harm(crate::organism::organism::Harm::Drowning, self.tick_count);
            o.fear_level = (o.fear_level + 0.025 + depth * 0.04).min(1.0);
            o.think("struggling in water", self.tick_count);
            let ms = o.traits.memory_strength;
            Organism::remember(&mut o.danger_memory, x, y, 0.85, ms);
            // Nobody comes back from this: they are gone before help reaches them.
            let lives = o.health > 0.0 && o.energy > 0.0;
            if lives && (o.health < 0.6 || o.energy < 0.15) && self.pull_ashore(idx) {
                return;
            }
        }

        if ticks > 6 {
            if let Some(land) = self.nearest_land_from(x, y, 18) {
                self.organisms[idx].wander_target = Some(land);
            }
        }
    }

    /// The nearest good swimmer in reach brings someone who is drowning to land.
    fn pull_ashore(&mut self, idx: usize) -> bool {
        if self.nature.weather().kind == 2 {
            return false;
        }
        let (x, y) = (self.organisms[idx].x, self.organisms[idx].y);
        let away = |o: &Organism| (o.x - x).abs().max((o.y - y).abs());
        let rescuer = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(i, o)| {
                *i != idx
                    && o.alive
                    && o.swim >= RESCUES
                    && o.energy > 0.4
                    && o.health > 0.6
                    && o.water_ticks <= 12
                    && matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult)
                    && away(o) <= RESCUE_REACH
            })
            .min_by(|(i, a), (j, b)| away(a).total_cmp(&away(b)).then(i.cmp(j)))
            .map(|(i, _)| i);
        let Some(rescuer) = rescuer else {
            return false;
        };
        let Some((lx, ly)) = self.nearest_land_from(x as i32, y as i32, 18) else {
            return false;
        };
        let now = self.tick_count;
        let saved = self.organisms[idx].name.clone();
        let hero = &mut self.organisms[rescuer];
        let hero_name = hero.name.clone();
        hero.energy -= 0.08;
        hero.think("helping someone out of the water", now);
        hero.log_event(format!("pulled {saved} out of the water"));
        let hero_id = hero.id.to_string();
        let o = &mut self.organisms[idx];
        o.x = lx as f32;
        o.y = ly as f32;
        o.route = Default::default();
        o.water_ticks = 0;
        let trust = o.org_trust.entry(hero_id).or_insert(0.0);
        *trust = (*trust + 0.4).min(1.0);
        o.think("pulled out of the water", now);
        o.log_event(format!("was pulled out of the water by {hero_name}"));
        self.nature.waters_mut().stats.rescues += 1;
        push_event(
            &mut self.events,
            now,
            "life",
            &hero_name,
            &format!("pulled {saved} out of the water"),
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::grid::WorldGrid;

    fn lake() -> (Simulation, usize) {
        let mut sim = Simulation::new(33);
        sim.wildlife.clear_animals();
        for y in 30..=90 {
            for x in 30..=90 {
                let i = WorldGrid::idx(x, y);
                sim.grid.set(x, y, Tile::Water);
                sim.grid.depth[i] = 0.4;
                sim.grid.temperature[i] = 25.0;
            }
        }
        for y in 55..=65 {
            for x in 60..=70 {
                sim.grid.set(x, y, Tile::Grass);
                sim.grid.depth[WorldGrid::idx(x, y)] = 0.0;
            }
        }
        sim.organisms.truncate(2);
        for o in &mut sim.organisms {
            (o.x, o.y, o.age, o.max_age) = (55.0, 60.0, 10_000, 20_000);
            (o.energy, o.health, o.hydration) = (0.9, 0.9, 0.9);
        }
        sim.organisms[1].x = 200.0;
        (sim, 0)
    }

    fn soak(sim: &mut Simulation, idx: usize, ticks: u32) -> bool {
        for _ in 0..ticks {
            sim.apply_water_fatigue(idx, 55, 60);
            if sim.organisms[idx].health <= 0.0 || sim.organisms[idx].energy <= 0.0 {
                return false;
            }
        }
        true
    }

    #[test]
    fn a_practised_swimmer_lives_through_water_that_drowns_someone_who_cannot_swim() {
        let (mut sim, i) = lake();
        assert!(!soak(&mut sim, i, 80), "the lake drowns someone who cannot swim");
        let (mut sim, i) = lake();
        sim.organisms[i].swim = 0.9;
        assert!(soak(&mut sim, i, 80), "a swimmer drowned as fast");
    }

    #[test]
    fn a_swimmer_beside_them_pulls_the_drowning_ashore_and_someone_who_cannot_swim_does_not() {
        for (ability, saved) in [(0.9, true), (0.1, false)] {
            let (mut sim, i) = lake();
            (sim.organisms[1].x, sim.organisms[1].y) = (60.0, 60.0);
            sim.organisms[1].swim = ability;
            soak(&mut sim, i, 80);
            assert_eq!(sim.nature.waters().stats.rescues > 0, saved, "ability {ability}");
            if saved {
                assert!(sim.organisms[i].health > 0.0);
            }
        }
    }

    #[test]
    fn the_young_learn_fastest_and_faster_beside_a_swimmer() {
        let learned = |age: u32, teacher: bool| {
            let (mut sim, i) = lake();
            sim.organisms[i].age = age;
            sim.organisms[1].lineage_id = sim.organisms[i].lineage_id;
            if teacher {
                (sim.organisms[1].x, sim.organisms[1].swim) = (56.0, 0.9);
                sim.organisms[1].y = 60.0;
            }
            sim.practise_swimming(i, 1.0);
            sim.organisms[i].swim
        };
        let (child, adult) = (3_000, 10_000);
        assert!(learned(child, false) > learned(adult, false));
        assert!(learned(adult, true) > learned(adult, false) * 2.0);
    }

    #[test]
    fn nobody_is_rescued_after_they_have_drowned() {
        for (health, saved) in [(0.0005, false), (0.4, true)] {
            let (mut sim, i) = lake();
            sim.grid.depth[WorldGrid::idx(55, 60)] = 0.6;
            (sim.organisms[1].x, sim.organisms[1].y, sim.organisms[1].swim) = (60.0, 60.0, 0.9);
            sim.organisms[i].health = health;
            sim.apply_water_fatigue(i, 55, 60);
            assert_eq!(
                sim.nature.waters().stats.rescues,
                u32::from(saved),
                "health {health}"
            );
            assert_eq!(
                sim.organisms[1].energy < 0.9,
                saved,
                "nobody tires themselves for the dead"
            );
        }
    }
}
