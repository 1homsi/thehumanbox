//! Intermediate eras keep the major technology tiers and their save IDs stable.
//! Each has its own discovery and residence time, even if knowledge was inherited.
use super::Era;
use crate::sim::config::DAY_LENGTH;
use serde::{Deserialize, Serialize};

mod long;

pub const RANK_STRIDE: u16 = 8;

#[derive(Clone, Copy)]
pub struct Age {
    pub name: &'static str,
    pub discovery: &'static str,
    service: Option<&'static str>,
    days: u64,
}
impl Age {
    /// These are already planned for the next major tier. Never require a
    /// building that the current tier cannot build.
    pub fn evidence(&self) -> &[&'static str] {
        if let Some(service) = &self.service {
            return std::slice::from_ref(service);
        }
        match self.discovery {
            "masonry" => &["workshop"],
            "feudalism" => &["market"],
            "railroad" => &["connected_road"],
            "factory" => &["school"],
            "electricity" => &["power_plant"],
            "internal_combustion" => &["factory", "paved_road"],
            "computer" => &["hospital"],
            "nuclear_fission" => &["datacenter"],
            "rocketry" => &["airport"],
            "satellite_network" => &["spaceport"],
            "spaceflight" => &["spaceport", "completed_launch"],
            "mobile" => &["datacenter"],
            "cloud" => &["two_inhabited_towns"],
            _ => &[],
        }
    }
}
const fn age(name: &'static str, discovery: &'static str) -> Age {
    Age {
        name,
        discovery,
        service: None,
        days: 0,
    }
}

pub fn ages(base: Era) -> Option<impl Iterator<Item = Age>> {
    let early = early_ages(base);
    let late = space_ages(base);
    let stages = long::stages(base);
    (early.is_some() || late.is_some() || !stages.is_empty()).then(|| {
        early
            .into_iter()
            .flatten()
            .chain(late.into_iter().flatten())
            .chain(stages.iter().copied())
    })
}

fn space_ages(base: Era) -> Option<[Age; 2]> {
    Some(match base {
        Era::Space => [age("Relay Stations", "mobile"), age("Orbital Surveys", "cloud")],
        Era::Digital => [
            age("Cloud Cities", "quantum_compute"),
            age("Machine Learning", "entanglement"),
        ],
        Era::Quantum => [
            age("Quantum Sensors", "battery_grid"),
            age("Quantum Relays", "smart_grid"),
        ],
        Era::Solar => [age("Solar Farms", "tokamak"), age("Light Sails", "helium3")],
        Era::Fusion => [
            age("Plasma Works", "biotech"),
            age("Fusion Transit", "genome_edit"),
        ],
        Era::Genetic => [
            age("Gene Clinics", "space_elevator"),
            age("Living Materials", "orbital_factory"),
        ],
        Era::Orbital => [age("Sky Docks", "moon_base"), age("Ring Habitats", "low_gravity")],
        Era::Lunar => [
            age("Ice Mines", "mars_colony"),
            age("Moon Gardens", "terraforming"),
        ],
        Era::Martian => [
            age("Dust Shelters", "cybernetics"),
            age("Terraforming", "augmentation"),
        ],
        Era::Cyber => [
            age("Prosthetics", "synthetic_mind"),
            age("Augmented Cities", "consciousness_net"),
        ],
        Era::Neural => [
            age("Brain Interfaces", "synthetic_body"),
            age("Shared Memory", "post_scarcity"),
        ],
        Era::Posthuman => [
            age("Synthetic Bodies", "generation_ship"),
            age("Mind Archives", "exoplanet"),
        ],
        Era::Interstellar => [
            age("Generation Ships", "agi"),
            age("Star Colonies", "self_improvement"),
        ],
        Era::Singularity => [
            age("Autonomous Labs", "dyson_swarm"),
            age("Collective Minds", "galactic_net"),
        ],
        Era::Galactic => [
            age("Star Routes", "stellar_engineering"),
            age("Galactic Councils", "megaswarm"),
        ],
        Era::Dyson => [
            age("Sun Collectors", "stellar_harvest"),
            age("Swarm Habitats", "planet_lift"),
        ],
        Era::Kardashev2 => [
            age("Stellar Engines", "galactic_engine"),
            age("Star Lifting", "star_forge"),
        ],
        Era::Kardashev3 => [
            age("Galaxy Grids", "star_lifting"),
            age("Deep Time", "stellar_remix"),
        ],
        Era::Stellar => [
            age("Star Nurseries", "nebula_weave"),
            age("Element Forges", "dustfold"),
        ],
        Era::Nebular => [
            age("Dust Harvesters", "vacuum_engineering"),
            age("Cloud Habitats", "cosmic_strings"),
        ],
        _ => return None,
    })
}

fn early_ages(base: Era) -> Option<[Age; 3]> {
    Some(match base {
        Era::Stone => [
            age("Cultivation", "agriculture"),
            age("Pottery", "pottery"),
            age("Copper", "smelting"),
        ],
        Era::Bronze => [
            age("Wheel", "wheel"),
            age("Scribes", "writing"),
            age("Ironworking", "ironworking"),
        ],
        Era::Iron => [
            age("Masonry", "masonry"),
            age("Geometry", "mathematics"),
            age("Philosophers", "philosophy"),
        ],
        Era::Classical => [
            age("Plough", "plow"),
            age("Millers", "mill"),
            age("Feudal", "feudalism"),
        ],
        Era::Medieval => [
            age("Gunpowder", "gunpowder"),
            age("Printing", "printing"),
            age("Astronomy", "astronomy"),
        ],
        Era::Renaissance => [
            age("Steam", "steam_engine"),
            age("Rail", "railroad"),
            age("Mechanisation", "factory"),
        ],
        Era::Industrial => [
            age("Electric", "electricity"),
            age("Motor", "internal_combustion"),
            age("Antibiotics", "antibiotics"),
        ],
        Era::Modern => [
            age("Broadcast", "radio"),
            age("Computing", "computer"),
            age("Networks", "internet"),
        ],
        Era::Information => [
            age("Fission", "nuclear_fission"),
            age("Rocketry", "rocketry"),
            age("Satellites", "satellite"),
        ],
        Era::Atomic => [
            age("Deep Sky", "telescopes"),
            age("Spaceflight", "spaceflight"),
            age("Constellations", "satellite_network"),
        ],
        _ => return None,
    })
}

/// City-scale changes require the entire next tier's technology, population
/// and infrastructure together. Keep the prior technology ID until they settle.
pub fn city_age(base: Era) -> Option<Age> {
    Some(match base {
        Era::Stone => age("Granaries", "agriculture"),
        Era::Bronze => age("Caravans", "wheel"),
        Era::Iron => age("Aqueducts", "masonry"),
        Era::Classical => age("Commerce", "feudalism"),
        Era::Medieval => age("Universities", "printing"),
        Era::Renaissance => age("Public Works", "factory"),
        Era::Industrial => age("Power Grid", "electricity"),
        Era::Modern => age("Telemedicine", "internet"),
        Era::Information => age("Earth Observation", "satellite"),
        Era::Atomic => age("Mission Control", "satellite_network"),
        _ => return None,
    })
}

/// Append after the original city stages so an old index 4 save still
/// opens in exactly the same era, with its original residence clock.
pub fn civic_successor(base: Era) -> Option<Age> {
    Some(match base {
        Era::Classical => age("Guilds", "mill"),
        Era::Renaissance => age("Sanitation", "steam_engine"),
        Era::Industrial => age("Mass Transit", "internal_combustion"),
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Progress {
    pub index: u8,
    since: u64,
}

impl Progress {
    pub fn current(self, base: Era) -> Option<Age> {
        Self::at(base, self.index.checked_sub(1)?)
    }

    pub fn next(self, base: Era) -> Option<Age> {
        Self::at(base, self.index)
    }

    fn at(base: Era, offset: u8) -> Option<Age> {
        ages(base)?
            .chain(city_age(base))
            .chain(civic_successor(base))
            .nth(offset.into())
    }

    pub fn remaining(self, base: Era, entered: u64, now: u64) -> u64 {
        let stay = base.minimum_stay();
        if self.index > 0 && base >= Era::Universal {
            if let Some(age) = self.current(base) {
                // Late discoveries never consume the following stage's residence.
                return (age.days * DAY_LENGTH).saturating_sub(now.saturating_sub(entered.max(self.since)));
            }
        }
        if space_ages(base).is_some() {
            // Keep the major deadline even when discoveries arrive late.
            let third = stay / (3 * DAY_LENGTH) * DAY_LENGTH;
            let deadline = match self.index {
                0 => third,
                1 => 2 * third,
                _ => stay,
            };
            let remaining = deadline.saturating_sub(now.saturating_sub(entered));
            return if self.index == 0 {
                remaining
            } else {
                remaining.max(DAY_LENGTH.saturating_sub(now.saturating_sub(self.since)))
            };
        }
        if early_ages(base).is_none() {
            return stay.saturating_sub(now.saturating_sub(entered));
        }
        // Late modern discoveries can arrive together after a long wait for
        // research capacity. Keep the original milestones relative to entry,
        // with a full day of observation for each newly reached stage.
        if (Era::Modern..=Era::Atomic).contains(&base) && self.index < 4 {
            let index = u64::from(self.index);
            let deadline = (index + 1) * stay.div_ceil(4) + index.min(2) * DAY_LENGTH;
            let remaining = deadline.saturating_sub(now.saturating_sub(entered));
            return if index == 0 {
                remaining
            } else {
                remaining.max(DAY_LENGTH.saturating_sub(now.saturating_sub(self.since)))
            };
        }
        // Split the original stay across four periods, adding a day per new era.
        let elapsed = now.saturating_sub(entered.max(self.since));
        // Share the old residence budget. Delaying Bronze also delays markets
        // and food distribution. Keep at least one daily observation per age.
        let paired = civic_successor(base).is_some();
        let duration = if self.index >= 4 && paired {
            let budget = stay.div_ceil(2).max(crate::sim::config::SEASON_LENGTH * 2);
            let first = budget / (2 * DAY_LENGTH) * DAY_LENGTH;
            if self.index == 4 {
                first
            } else {
                budget - first
            }
        } else if self.index == 4 {
            DAY_LENGTH
        } else if self.index == 0 || (self.index == 3 && !paired) {
            stay.div_ceil(4)
        } else {
            stay.div_ceil(4) + DAY_LENGTH
        };
        duration.saturating_sub(elapsed)
    }

    pub fn advance(
        &mut self,
        base: Era,
        entered: u64,
        now: u64,
        knows: impl Fn(&str) -> bool,
    ) -> Option<Age> {
        let next = self.next(base)?;
        if self.remaining(base, entered, now) > 0 || !knows(next.discovery) {
            return None;
        }
        self.index += 1;
        self.since = now;
        Some(next)
    }

    pub fn finished(self, base: Era, entered: u64, now: u64) -> bool {
        self.next(base).is_none() && self.remaining(base, entered, now) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_ages_add_full_residences_even_after_a_late_discovery() {
        let mut names = std::collections::BTreeSet::new();
        let mut durations = std::collections::BTreeSet::new();
        for base in super::super::LADDER
            .into_iter()
            .filter(|e| (Era::Universal..=Era::Confluence).contains(e))
        {
            let target = base.advance().unwrap();
            let mut progress = Progress::default();
            let entered = 123;
            let mut now = entered + base.minimum_stay();
            assert_eq!(progress.remaining(base, entered, entered), base.minimum_stay());
            for age in ages(base).unwrap() {
                assert!(names.insert(age.name));
                assert!(target.required_discoveries().contains(&age.discovery));
                assert!(!age.evidence().is_empty());
                assert_eq!(progress.next(base).unwrap().name, age.name);
                assert!(progress.advance(base, entered, now - 1, |_| true).is_none());
                assert!(progress.advance(base, entered, now, |_| false).is_none());
                now += 13 * DAY_LENGTH;
                progress
                    .advance(base, entered, now, |d| d == age.discovery)
                    .unwrap();
                let stay = progress.remaining(base, entered, now);
                assert_eq!(stay % DAY_LENGTH, 0);
                assert!((40..=60).contains(&(stay / DAY_LENGTH)));
                durations.insert(stay);
                progress = serde_json::from_value(serde_json::to_value(progress).unwrap()).unwrap();
                assert_eq!(progress.current(base).unwrap().name, age.name);
                now += stay;
                assert_eq!(progress.remaining(base, entered, now - 1), 1);
                assert!(!progress.finished(base, entered, now - 1));
            }
            assert_eq!(progress.index, if base <= Era::Eldritch { 7 } else { 6 });
            assert!(progress.finished(base, entered, now));
        }
        assert_eq!(names.len(), 100);
        assert!(durations.len() > 1);
        assert!(ages(Era::Starweave).is_none());
    }

    #[test]
    fn space_ages_share_the_major_stay_and_survive_saves() {
        let mut names = std::collections::BTreeSet::new();
        for &base in super::super::LADDER
            .iter()
            .filter(|&&e| (Era::Space..=Era::Nebular).contains(&e))
        {
            let target = base.advance().unwrap();
            let mut progress = Progress::default();
            let entered = 123;
            let mut now = entered;
            for age in ages(base).unwrap() {
                assert!(names.insert(age.name));
                assert!(target.required_discoveries().contains(&age.discovery));
                now += progress.remaining(base, entered, now);
                assert!(progress.advance(base, entered, now - 1, |_| true).is_none());
                assert!(progress.advance(base, entered, now, |_| false).is_none());
                assert_eq!(
                    progress
                        .advance(base, entered, now, |d| d == age.discovery)
                        .unwrap()
                        .name,
                    age.name
                );
                progress = serde_json::from_value(serde_json::to_value(progress).unwrap()).unwrap();
                assert_eq!(progress.current(base).unwrap().name, age.name);
                assert!(!progress.finished(base, entered, now));
            }
            assert_eq!(progress.index, 2);
            now += progress.remaining(base, entered, now);
            assert_eq!(now - entered, base.minimum_stay());
            assert!(progress.finished(base, entered, now));
        }
        assert_eq!(names.len(), 40);
    }

    #[test]
    fn delayed_modern_discoveries_preserve_each_stage_and_the_city_gate() {
        for base in [Era::Modern, Era::Information, Era::Atomic] {
            let entered = 1200;
            let mut now = entered + 2 * base.minimum_stay();
            let mut progress = Progress::default();
            for index in 1..=4 {
                assert!(progress.advance(base, entered, now, |_| false).is_none());
                assert!(progress.advance(base, entered, now, |_| true).is_some());
                assert_eq!(progress.index, index);
                assert_eq!(progress.remaining(base, entered, now), DAY_LENGTH);
                assert!(!progress.finished(base, entered, now + DAY_LENGTH - 1));
                now += DAY_LENGTH;
            }
            assert!(progress.finished(base, entered, now));
        }
    }

    #[test]
    fn historical_eras_are_reachable_only_with_their_own_discovery() {
        let mut names = std::collections::BTreeSet::new();
        for &base in super::super::LADDER.iter() {
            let Some(sequence) = early_ages(base) else {
                continue;
            };
            let target = base.advance().unwrap();
            let mut progress = Progress::default();
            let mut now = 0;
            for a in sequence {
                assert!(names.insert(a.name));
                assert!(target.required_discoveries().contains(&a.discovery));
                now += progress.remaining(base, 0, now);
                assert!(progress.advance(base, 0, now, |_| false).is_none());
                assert_eq!(
                    progress.advance(base, 0, now, |d| d == a.discovery).unwrap().name,
                    a.name
                );
                assert!(progress.advance(base, 0, now, |_| true).is_none());
                assert!(!progress.finished(base, 0, now));
            }
            now += progress.remaining(base, 0, now);
            if let Some(city) = city_age(base) {
                assert!(names.insert(city.name));
                assert!(!progress.finished(base, 0, now));
                assert_eq!(progress.advance(base, 0, now, |_| true).unwrap().name, city.name);
                assert!(progress.remaining(base, 0, now) >= DAY_LENGTH);
                now += progress.remaining(base, 0, now);
                if let Some(age) = civic_successor(base) {
                    assert!(names.insert(age.name));
                    assert!(progress.advance(base, 0, now, |_| false).is_none());
                    assert_eq!(progress.advance(base, 0, now, |_| true).unwrap().name, age.name);
                    let saved = serde_json::to_string(&progress).unwrap();
                    progress = serde_json::from_str(&saved).unwrap();
                    assert_eq!(progress.current(base).unwrap().name, age.name);
                    now += progress.remaining(base, 0, now);
                }
            }
            assert!(progress.finished(base, 0, now));
            let prior_city_stay = if civic_successor(base).is_some() {
                base.minimum_stay()
                    .div_ceil(2)
                    .max(crate::sim::config::SEASON_LENGTH * 2)
            } else {
                0
            };
            assert_eq!(
                now,
                4 * base.minimum_stay().div_ceil(4) + 3 * DAY_LENGTH + prior_city_stay
            );
        }
        assert_eq!(names.len(), 43);
    }
}
