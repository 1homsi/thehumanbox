//! The last few of a tribe that can no longer raise children do not wait
//! alone to die out: they seek a willing household with room to help.
//! Kin and friends can sponsor the whole group. A god who wants the old
//! tribe to go on has to send it newcomers first.

use crate::hashing::FxHashMap;
use crate::math::DetMath;
use crate::organism::organism::Sex;
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::Simulation;

/// Ticks between checks.
pub(crate) const REFUGE_STEP: u64 = 600;
/// A tribe this small, and unable to have children, seeks refuge.
const REMNANT: usize = 3;
/// A host must be at least this large to take others in.
const HOST_MIN: usize = 6;
/// Farthest a remnant will travel to its hosts, in tiles.
const REFUGE_RANGE: f32 = 60.0;
/// The remnant must not feel worse than this about its hosts.
const MIN_GOODWILL: f32 = -0.2;

#[derive(Default)]
struct Tribe {
    members: Vec<usize>,
    x: f32,
    y: f32,
    women: usize,
    men: usize,
    hungry: usize,
}

impl Simulation {
    pub(crate) fn tick_refugees(&mut self) {
        let mut tribes: FxHashMap<String, Tribe> = FxHashMap::default();
        for (i, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            let t = tribes.entry(o.lineage_id.to_string()).or_default();
            t.members.push(i);
            t.x += o.x;
            t.y += o.y;
            t.hungry += usize::from(o.inv_food == 0 && o.energy < 0.4);
            if AgeStage::from_age(o.age, o.max_age).can_reproduce() {
                match o.sex {
                    Sex::Female => t.women += 1,
                    Sex::Male => t.men += 1,
                }
            }
        }
        for t in tribes.values_mut() {
            t.x /= t.members.len() as f32;
            t.y /= t.members.len() as f32;
        }
        let mut remnants: Vec<&String> = tribes
            .iter()
            .filter(|(_, t)| t.members.len() <= REMNANT && (t.women == 0 || t.men == 0))
            .map(|(l, _)| l)
            .collect();
        remnants.sort();

        let mut moves = Vec::new();
        let mut promised = FxHashMap::<String, usize>::default();
        for lineage in remnants {
            let remnant = &tribes[lineage];
            let goodwill = |host: &str| {
                remnant
                    .members
                    .iter()
                    .map(|&i| self.organisms[i].attitude_toward(host))
                    .sum::<f32>()
                    / remnant.members.len() as f32
            };
            let host = tribes
                .iter()
                .filter(|(l, t)| *l != lineage && t.members.len() >= HOST_MIN)
                .filter(|(l, t)| {
                    t.hungry * 3 < t.members.len()
                        && goodwill(l) >= MIN_GOODWILL
                        && promised.get(*l).copied().unwrap_or_default() + remnant.members.len()
                            <= t.members.len() / 2
                        && !self
                            .war
                            .diplomacy
                            .wars
                            .iter()
                            .any(|w| w.active() && w.opposes(lineage, l))
                        && t.members
                            .iter()
                            .map(|&i| self.organisms[i].attitude_toward(lineage))
                            .sum::<f32>()
                            >= MIN_GOODWILL * t.members.len() as f32
                })
                .filter_map(|(l, t)| {
                    let sponsor = t
                        .members
                        .iter()
                        .filter_map(|&i| {
                            let o = &self.organisms[i];
                            if !o.age_stage().can_teach()
                                || o.energy < 0.45
                                || o.health < 0.5
                                || o.sickness.infection() > 0.4
                                || o.attitude_toward(lineage) < MIN_GOODWILL
                            {
                                return None;
                            }
                            let d = (o.x - remnant.x).det_hypot(o.y - remnant.y);
                            if d > REFUGE_RANGE {
                                return None;
                            }
                            let mut tie = 2;
                            for &m in &remnant.members {
                                let guest = &self.organisms[m];
                                if o.org_trust.get(guest.id.as_str()).is_some_and(|&v| v <= -0.2) {
                                    return None;
                                }
                                if crate::sim::people::lessons::close_kin(o, guest) {
                                    tie = 0;
                                } else if guest.friends.contains_key(o.id.as_str())
                                    || o.friends.contains_key(guest.id.as_str())
                                {
                                    tie = tie.min(1);
                                }
                            }
                            let at = (o.x as i32, o.y as i32);
                            let dest = if self.is_good_land_target(at.0, at.1) {
                                at
                            } else {
                                self.nearest_land_from(at.0, at.1, 5)?
                            };
                            Some((tie, d as u32, i, dest))
                        })
                        .min()?;
                    Some((sponsor.0, sponsor.1, l, sponsor.2, sponsor.3))
                })
                .min();
            if let Some((_, _, host, sponsor, destination)) = host {
                *promised.entry(host.clone()).or_default() += remnant.members.len();
                moves.push((lineage.clone(), host.clone(), sponsor, destination));
            }
        }

        let now = self.tick_count;
        for (lineage, host, sponsor, (hx, hy)) in moves {
            let sponsor_id = self.organisms[sponsor].id.to_string();
            let members = tribes[&lineage].members.clone();
            for &i in &members {
                let o = &mut self.organisms[i];
                crate::sim::culture::tongues::join_people(o, host.as_str().into());
                o.home_x = hx as f32;
                o.home_y = hy as f32;
                o.is_leader = false;
                let trust = o.org_trust.entry(sponsor_id.clone()).or_default();
                *trust = (*trust + 0.12).min(1.);
                o.begin_journey((hx, hy), "seeking refuge", now);
            }
            // They were taken in, not wiped out: no dynasty-death notice.
            self.tribes.lineage_peak_pop.swap_remove(&lineage);
            self.tribes.tribe_peril.swap_remove(&lineage);
            let from = self
                .tribes
                .lineage_names
                .get(&lineage)
                .cloned()
                .unwrap_or_else(|| "a tribe".to_string());
            let to = self
                .tribes
                .lineage_names
                .get(&host)
                .cloned()
                .unwrap_or_else(|| "their neighbours".to_string());
            let who = if members.len() == 1 {
                format!("The last of the {from} was")
            } else {
                format!("The last {} of the {from} were", members.len())
            };
            push_event(
                &mut self.events,
                now,
                "milestone",
                &from,
                &format!("found refuge among the {to}"),
            );
            self.add_headline((now, format!("\u{1F3D5}\u{FE0F} {who} taken in by the {to}.")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::organism::Organism;

    fn person(id: &str, lineage: &str, x: f32, sex: Sex) -> Organism {
        let mut o = Organism::new(
            id,
            id.into(),
            x,
            50.0,
            0,
            String::new(),
            lineage,
            20_000,
            Default::default(),
        );
        o.alive = true;
        o.age = 9_000;
        o.sex = sex;
        o
    }

    fn world() -> Simulation {
        let mut sim = Simulation::new(61);
        sim.organisms.clear();
        sim.events.clear();
        sim.headlines.clear();
        for x in 55..=85 {
            for y in 45..=55 {
                sim.grid.set(x, y, crate::world::tiles::Tile::Grass);
            }
        }
        sim.tribes.lineage_names.insert("last".into(), "Ashfolk".into());
        sim.tribes.lineage_names.insert("host".into(), "Lupif".into());
        for i in 0..8 {
            let sex = if i % 2 == 0 { Sex::Female } else { Sex::Male };
            sim.organisms.push(person(&format!("h{i}"), "host", 80.0, sex));
        }
        sim
    }

    #[test]
    fn the_last_of_a_tribe_find_refuge_with_a_friendly_neighbour() {
        let mut sim = world();
        sim.organisms.push(person("a", "last", 60.0, Sex::Male));
        sim.organisms.push(person("b", "last", 61.0, Sex::Male));
        sim.tribes.lineage_peak_pop.insert("last".into(), 20);
        sim.tick_refugees();
        assert!(sim.organisms.iter().all(|o| o.lineage_id == "host"));
        assert!(
            !sim.tribes.lineage_peak_pop.contains_key("last"),
            "they would be mourned as dead"
        );
        assert!(sim
            .events
            .iter()
            .any(|e| e.actor == "Ashfolk" && e.detail == "found refuge among the Lupif"));
        assert!(sim
            .headlines
            .iter()
            .any(|(_, h)| h.contains("The last 2 of the Ashfolk were taken in by the Lupif")));
    }

    #[test]
    fn a_remnant_that_can_still_have_children_stays_its_own() {
        let mut sim = world();
        sim.organisms.push(person("a", "last", 60.0, Sex::Male));
        sim.organisms.push(person("b", "last", 61.0, Sex::Female));
        sim.tick_refugees();
        assert_eq!(sim.organisms.iter().filter(|o| o.lineage_id == "last").count(), 2);
    }

    #[test]
    fn a_willing_relative_outweighs_a_closer_stranger() {
        let mut s = world();
        for i in 0..8 {
            s.organisms
                .push(person(&format!("n{i}"), "near", 65., Sex::Female));
        }
        let mut guest = person("guest", "last", 60., Sex::Male);
        guest.parent_id = "h2".into();
        guest.is_leader = true;
        s.organisms.push(guest);
        s.tick_refugees();
        let guest = s.organisms.last().unwrap();
        assert_eq!(guest.lineage_id.as_str(), "host");
        assert!(!guest.is_leader);
        assert!(guest.org_trust["h2"] > 0.);
        assert!(s.is_good_land_target(guest.home_x as i32, guest.home_y as i32));
    }

    #[test]
    fn host_consent_and_food_security_are_required() {
        let mut s = world();
        for o in &mut s.organisms {
            o.lineage_attitudes.insert("last".into(), -0.8);
        }
        s.organisms.push(person("guest", "last", 60., Sex::Male));
        s.tick_refugees();
        assert!(s.events.is_empty());
        for o in &mut s.organisms[..8] {
            o.lineage_attitudes.clear();
            o.energy = 0.2;
        }
        s.tick_refugees();
        assert!(s.events.is_empty());
        assert_eq!(s.organisms[8].lineage_id.as_str(), "last");
    }

    #[test]
    fn a_submerged_host_cannot_offer_a_landing() {
        let mut s = world();
        for x in 75..=85 {
            for y in 45..=55 {
                s.grid.set(x, y, crate::world::tiles::Tile::Water);
            }
        }
        s.organisms.push(person("guest", "last", 60., Sex::Male));
        s.tick_refugees();
        assert_eq!(s.organisms[8].lineage_id.as_str(), "last");
    }

    #[test]
    fn enemies_are_no_refuge() {
        let mut sim = world();
        for id in ["a", "b"] {
            let mut o = person(id, "last", 60.0, Sex::Male);
            o.lineage_attitudes.insert("host".into(), -0.8);
            sim.organisms.push(o);
        }
        sim.tick_refugees();
        assert_eq!(sim.organisms.iter().filter(|o| o.lineage_id == "last").count(), 2);
    }
}
