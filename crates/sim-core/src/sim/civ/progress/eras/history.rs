//! Intermediate eras keep the major technology tiers and their save IDs stable.
//! Each has its own discovery and residence time, even if knowledge was inherited.
use super::Era;
use crate::sim::config::DAY_LENGTH;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy)]
pub struct Age {
    pub name: &'static str,
    pub discovery: &'static str,
}
impl Age {
    /// These are already planned for the next major tier. Never require a
    /// building that the current tier cannot build.
    pub fn evidence(self) -> &'static [&'static str] {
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
            _ => &[],
        }
    }
}
const fn age(name: &'static str, discovery: &'static str) -> Age {
    Age { name, discovery }
}

pub fn ages(base: Era) -> Option<[Age; 3]> {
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
        if self.index == 5 {
            return civic_successor(base);
        }
        if self.index == 4 {
            return city_age(base);
        }
        ages(base)?.get(usize::from(self.index.checked_sub(1)?)).copied()
    }

    pub fn next(self, base: Era) -> Option<Age> {
        if self.index == 4 {
            return civic_successor(base);
        }
        if self.index == 3 {
            return city_age(base);
        }
        ages(base)?.get(usize::from(self.index)).copied()
    }

    pub fn remaining(self, base: Era, entered: u64, now: u64) -> u64 {
        let stay = base.minimum_stay();
        if ages(base).is_none() {
            return stay.saturating_sub(now.saturating_sub(entered));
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
        } else if self.index == 3 && !paired {
            stay.div_ceil(4)
        } else if self.index == 0 {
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
    fn historical_eras_are_reachable_only_with_their_own_discovery() {
        let mut names = std::collections::BTreeSet::new();
        for &base in super::super::LADDER.iter() {
            let Some(sequence) = ages(base) else { continue };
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
