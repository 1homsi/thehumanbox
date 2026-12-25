//! Children stay with a familiar guardian after losing both parents.
//! Biological ancestry remains intact when a household takes someone in.

use crate::math::DetMath;
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::Simulation;

/// Ticks between checks.
pub(crate) const ORPHAN_STEP: u64 = 120;
/// An orphan hungrier than this is fed.
const HUNGRY: f32 = 0.55;
/// An orphan farther than this from its guardian is called home.
const STRAY: f32 = 7.0;
/// Farthest a guardian may be found, in tiles.
const GUARDIAN_RANGE: f32 = 40.0;

impl Simulation {
    pub(crate) fn tick_orphans(&mut self) {
        let now = self.tick_count;
        let alive_ids: crate::hashing::FxHashSet<&str> = self
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| o.id.as_str())
            .collect();
        let orphans: Vec<usize> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive)
            .filter(|(_, o)| {
                matches!(
                    AgeStage::from_age(o.age, o.max_age),
                    AgeStage::Infant | AgeStage::Child
                )
            })
            .filter(|(_, o)| !o.parent_id.is_empty() && o.parent_id != "genesis")
            .filter(|(_, o)| {
                !alive_ids.contains(o.parent_id.as_str())
                    && o.father_id.as_deref().is_none_or(|f| !alive_ids.contains(f))
            })
            .map(|(i, _)| i)
            .collect();
        drop(alive_ids);
        if orphans.is_empty() {
            return;
        }
        let guardians: Vec<usize> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive && matches!(o.age_stage(), AgeStage::Adult | AgeStage::Elder))
            .map(|(i, _)| i)
            .collect();
        let mut placements = crate::hashing::FxHashMap::default();
        let mut load = vec![0usize; self.organisms.len()];
        for &i in &orphans {
            let kid = &self.organisms[i];
            if let Some(id) = &kid.guardian_id {
                if let Some(&g) = guardians.iter().find(|&&g| self.organisms[g].id.as_str() == id) {
                    placements.insert(kid.parent_id.clone(), g);
                    load[g] += 1;
                }
            }
        }
        for oi in orphans {
            let (ox, oy, lineage) = {
                let o = &self.organisms[oi];
                (o.x, o.y, o.lineage_id)
            };
            let guardian = guardians
                .iter()
                .copied()
                .filter_map(|g| {
                    let a = &self.organisms[g];
                    let kid = &self.organisms[oi];
                    let established = kid.guardian_id.as_deref() == Some(a.id.as_str());
                    let family = crate::sim::people::lessons::close_kin(kid, a);
                    let sibling = placements.get(&kid.parent_id) == Some(&g);
                    let d = (a.x - ox).det_hypot(a.y - oy);
                    if d > GUARDIAN_RANGE
                        || (a.lineage_id != lineage && !family && !established && !sibling)
                        || kid.org_trust.get(a.id.as_str()).is_some_and(|&t| t <= -0.2)
                        || (!established
                            && (a.health < 0.45
                                || a.sickness.infection() > 0.5
                                || a.fear_level > 0.6
                                || a.journey.is_some()))
                    {
                        return None;
                    }
                    let emergency = kid.energy < 0.25 || kid.hydration < 0.25;
                    let can_help = d <= STRAY
                        && ((kid.energy < 0.25 && a.inv_food > 0)
                            || (kid.hydration < 0.25 && a.inv_water > 0));
                    let rank = (
                        !established,
                        emergency && !can_help,
                        !sibling,
                        !family,
                        load[g] >= 3,
                        !kid.friends.contains_key(a.id.as_str()),
                    );
                    Some((g, d, rank))
                })
                .min_by(|a, b| a.2.cmp(&b.2).then(a.1.total_cmp(&b.1)).then(a.0.cmp(&b.0)));
            let Some((g, dist, _)) = guardian else {
                continue;
            };
            if dist > STRAY {
                let (gx, gy) = (self.organisms[g].x as i32, self.organisms[g].y as i32);
                if self.organisms[oi].journey.is_none() && self.organisms[oi].mounted_vehicle.is_none() {
                    self.organisms[oi].begin_journey((gx, gy), "following the one who took me in", now);
                }
                continue;
            }
            if self.organisms[oi].energy < HUNGRY
                && self.organisms[oi].inv_food == 0
                && (self.organisms[g].inv_food > 1
                    || (self.organisms[g].inv_food == 1 && self.organisms[g].energy >= 0.7))
            {
                self.organisms[g].inv_food -= 1;
                let kid = &mut self.organisms[oi];
                kid.energy = (kid.energy + 0.3).min(1.0);
                kid.comfort = (kid.comfort + 0.05).min(1.0);
                self.organisms[g].think("feeding an orphan", now);
            }
            if self.organisms[oi].hydration < 0.45
                && self.organisms[oi].inv_water == 0
                && (self.organisms[g].inv_water > 1
                    || (self.organisms[g].inv_water == 1 && self.organisms[g].hydration >= 0.7))
            {
                self.organisms[g].inv_water -= 1;
                self.organisms[oi].hydration += 0.18;
            }
            let id = self.organisms[g].id.to_string();
            if self.organisms[oi].guardian_id.as_deref() != Some(&id) {
                load[g] += 1;
                placements.insert(self.organisms[oi].parent_id.clone(), g);
                self.organisms[oi].guardian_id = Some(id.clone());
                self.organisms[oi].home_x = self.organisms[g].home_x;
                self.organisms[oi].home_y = self.organisms[g].home_y;
                let trust = self.organisms[oi].org_trust.entry(id).or_default();
                *trust = (*trust + 0.15).min(1.);
                let name = self
                    .tribes
                    .lineage_names
                    .get(lineage.as_str())
                    .cloned()
                    .unwrap_or_else(|| "a tribe".to_string());
                let who = self.organisms[g].name.clone();
                let kid = self.organisms[oi].name.clone();
                push_event(
                    &mut self.events,
                    now,
                    "life",
                    &name,
                    &format!("{who} took in {kid}, who had lost both parents"),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::organism::Organism;

    fn person(id: &str, lineage: &str, age: u32, x: f32) -> Organism {
        let mut o = Organism::new(
            id,
            id.into(),
            x,
            50.0,
            1,
            String::new(),
            lineage,
            20_000,
            Default::default(),
        );
        o.alive = true;
        o.age = age;
        o.energy = 0.9;
        o
    }

    fn world() -> Simulation {
        let mut sim = Simulation::new(95);
        sim.organisms.clear();
        sim.events.clear();
        sim
    }

    #[test]
    fn an_orphan_is_taken_in_and_fed_by_the_nearest_adult() {
        let mut sim = world();
        let mut kid = person("kid", "clan", 1_500, 50.0);
        kid.parent_id = "dead-mother".into();
        kid.father_id = Some("dead-father".into());
        kid.energy = 0.2;
        sim.organisms.push(kid);
        let mut near = person("near", "clan", 9_000, 54.0);
        near.inv_food = 3;
        sim.organisms.push(near);
        sim.organisms.push(person("far", "clan", 9_000, 90.0));
        sim.organisms.push(person("stranger", "other", 9_000, 51.0));
        sim.tick_orphans();
        assert!(sim.organisms[0].energy > 0.4, "the orphan was never fed");
        assert_eq!(sim.organisms[1].inv_food, 2, "the guardian did not share");
        assert_eq!(sim.organisms[3].inv_food, 0, "a stranger fed the orphan");
        assert!(sim
            .events
            .iter()
            .any(|e| e.detail == "near took in kid, who had lost both parents"));
        // Told once, not every check.
        sim.tick_orphans();
        assert_eq!(
            sim.events.iter().filter(|e| e.detail.contains("took in")).count(),
            1
        );
    }

    #[test]
    fn siblings_stay_together_until_the_guardian_dies() {
        let mut s = world();
        for (id, x) in [("one", 50.), ("two", 55.)] {
            let mut kid = person(id, "oak", 1500, x);
            kid.parent_id = "lost".into();
            s.organisms.push(kid);
        }
        s.organisms.push(person("a", "oak", 9000, 51.));
        s.organisms.push(person("b", "oak", 9000, 55.));
        s.tick_orphans();
        assert!(s.organisms[..2]
            .iter()
            .all(|o| o.guardian_id.as_deref() == Some("a")));
        s.organisms[3].x = 50.;
        s.tick_orphans();
        assert_eq!(s.events.len(), 2);
        s.organisms[2].alive = false;
        s.tick_orphans();
        assert!(s.organisms[..2]
            .iter()
            .all(|o| o.guardian_id.as_deref() == Some("b") && o.parent_id == "lost"));
    }

    #[test]
    fn distant_guardians_wait_for_a_reunion_and_protect_their_last_meal() {
        let mut s = world();
        let mut kid = person("kid", "oak", 1500, 50.);
        kid.parent_id = "lost".into();
        kid.energy = 0.2;
        kid.hydration = 0.2;
        let mut a = person("a", "oak", 9000, 70.);
        a.inv_water = 2;
        a.inv_food = 1;
        a.energy = 0.3;
        s.organisms = vec![kid, a];
        s.tick_orphans();
        assert!(s.events.is_empty());
        assert_eq!(s.organisms[1].inv_water, 2);
        s.organisms[0].x = 69.;
        s.tick_orphans();
        assert_eq!(s.organisms[1].inv_water, 1);
        assert_eq!(s.organisms[1].inv_food, 1);
        assert!(s.organisms[0].hydration > 0.3);
    }

    #[test]
    fn a_child_with_a_living_parent_is_nobodys_orphan() {
        let mut sim = world();
        let mut kid = person("kid", "clan", 1_500, 50.0);
        kid.parent_id = "mum".into();
        kid.father_id = Some("dead-father".into());
        kid.energy = 0.2;
        sim.organisms.push(kid);
        sim.organisms.push(person("mum", "clan", 9_000, 90.0));
        sim.organisms.push(person("near", "clan", 9_000, 53.0));
        sim.tick_orphans();
        assert!(sim.events.is_empty());
        assert_eq!(sim.organisms[0].energy, 0.2);
    }
}
