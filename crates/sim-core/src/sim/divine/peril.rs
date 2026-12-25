//! A tribe on the brink is announced while it can still be saved, with what
//! is killing it, so its god has time to act. Before this the world only
//! spoke up once a dynasty had already died out.

use super::ports::*;
use crate::hashing::FxHashMap;

/// Ticks of a tribe's deaths that its peril looks back over.
pub(crate) const DEATH_WINDOW: u64 = 3_000;

/// Smallest peak a tribe must have reached for its decline to be news.
const PERIL_MIN_PEAK: u32 = 8;
/// Ticks between checks.
pub(crate) const PERIL_STEP: u64 = 300;

/// What a tribe on the brink is dying of, as the player reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerilCause {
    Sickness,
    Hunger,
    Thirst,
    NoChildren,
    OldAge,
    Dwindling,
    War,
    Beasts,
    Drowning,
    Fire,
    Disaster,
}

impl PerilCause {
    pub fn name(self) -> &'static str {
        match self {
            PerilCause::Sickness => "sickness",
            PerilCause::Hunger => "hunger",
            PerilCause::Thirst => "thirst",
            PerilCause::NoChildren => "no_children",
            PerilCause::OldAge => "old_age",
            PerilCause::Dwindling => "dwindling",
            PerilCause::War => "war",
            PerilCause::Beasts => "beasts",
            PerilCause::Drowning => "drowning",
            PerilCause::Fire => "fire",
            PerilCause::Disaster => "disaster",
        }
    }

    pub fn phrase(self) -> &'static str {
        match self {
            PerilCause::Sickness => "sickness is taking them",
            PerilCause::Hunger => "they are starving",
            PerilCause::Thirst => "they have no water",
            PerilCause::NoChildren => "no one is left to raise children",
            PerilCause::OldAge => "they are growing old",
            PerilCause::Dwindling => "their numbers keep falling",
            PerilCause::War => "war is killing them",
            PerilCause::Beasts => "beasts are hunting them",
            PerilCause::Drowning => "the water is taking them",
            PerilCause::Fire => "fire is taking them",
            PerilCause::Disaster => "disaster after disaster strikes them",
        }
    }
}

/// A tribe the world has warned about.
#[derive(Clone, Debug)]
pub struct Peril {
    pub population: u32,
    pub peak: u32,
    pub cause: PerilCause,
    pub since: u64,
}

/// On the brink: down to a quarter of its peak, or three people.
pub(crate) fn in_peril(population: u32, peak: u32) -> bool {
    peak >= PERIL_MIN_PEAK && population > 0 && population <= (peak / 4).max(3)
}

/// Out of danger again: back to half its peak, or six people.
pub(crate) fn recovered(population: u32, peak: u32) -> bool {
    population >= (peak / 2).max(6)
}

#[derive(Default)]
pub(crate) struct Census {
    population: u32,
    sick: u32,
    hungry: u32,
    thirsty: u32,
    elders: u32,
    fertile_women: u32,
    fertile_men: u32,
}

impl Census {
    fn cause(&self) -> PerilCause {
        let third = self.population.div_ceil(3);
        if self.sick >= third {
            PerilCause::Sickness
        } else if self.thirsty >= third {
            PerilCause::Thirst
        } else if self.hungry >= third {
            PerilCause::Hunger
        } else if self.fertile_women == 0 || self.fertile_men == 0 {
            if self.elders * 2 >= self.population {
                PerilCause::OldAge
            } else {
                PerilCause::NoChildren
            }
        } else {
            PerilCause::Dwindling
        }
    }
}

pub(crate) trait PerilRules: World {
    /// Remember a death in its tribe's recent history.
    fn note_death(&mut self, lineage: &str, cause: &'static str) {
        let now = self.now();
        let deaths = self.deaths_mut().entry(lineage.to_string()).or_default();
        deaths.push_back((now, cause));
        while deaths.len() > 64
            || deaths
                .front()
                .is_some_and(|&(t, _)| now.saturating_sub(t) > DEATH_WINDOW)
        {
            deaths.pop_front();
        }
    }

    /// A violent cause behind at least half a tribe's recent deaths.
    fn violent_cause(&self, lineage: &str) -> Option<PerilCause> {
        let now = self.now();
        let deaths = self.deaths().get(lineage)?;
        let recent: Vec<&str> = deaths
            .iter()
            .filter(|&&(t, _)| now.saturating_sub(t) <= DEATH_WINDOW)
            .map(|&(_, c)| c)
            .collect();
        let mut best: Option<(PerilCause, usize)> = None;
        for (name, cause) in [
            ("war", PerilCause::War),
            ("combat", PerilCause::War),
            ("beasts", PerilCause::Beasts),
            ("drowning", PerilCause::Drowning),
            ("fire", PerilCause::Fire),
            ("disaster", PerilCause::Disaster),
        ] {
            let n = recent.iter().filter(|&&c| c == name).count();
            let n = n + best.filter(|(c, _)| *c == cause).map_or(0, |(_, m)| m);
            if n > best.map_or(0, |(_, m)| m) {
                best = Some((cause, n));
            }
        }
        best.filter(|&(_, n)| n >= 2 && n * 2 >= recent.len())
            .map(|(c, _)| c)
    }

    fn census(&self) -> FxHashMap<String, Census> {
        let mut census: FxHashMap<String, Census> = FxHashMap::default();
        for o in self.people().iter().filter(|o| o.alive()) {
            let c = census.entry(o.lineage_id().to_string()).or_default();
            c.population += 1;
            c.sick += u32::from(o.infection() > 0.3 || o.diseased());
            c.hungry += u32::from(o.energy() < 0.45);
            c.thirsty += u32::from(o.hydration() < 0.35);

            c.elders += u32::from(o.elder());
            if o.fertile() {
                if o.female() {
                    c.fertile_women += 1;
                } else {
                    c.fertile_men += 1;
                }
            }
        }
        census
    }

    /// Warn when a tribe falls to the brink, and again when it recovers.
    fn tick_tribe_peril(&mut self) {
        let now = self.now();
        let census = self.census();
        let mut lineages: Vec<&String> = census.keys().collect();
        lineages.sort();
        let mut news: Vec<(&'static str, String, String, String)> = Vec::new();
        for lineage in lineages {
            let c = &census[lineage];
            let peak = self.peak(lineage).max(c.population);
            let name = self.name_of(lineage).unwrap_or_else(|| "a tribe".to_string());
            let violent = self.violent_cause(lineage);
            match self.perils().get_mut(lineage) {
                Some(_) if recovered(c.population, peak) => {
                    news.push((
                        "milestone",
                        name.clone(),
                        format!("are recovering, {} strong again", c.population),
                        format!(
                            "\u{1F331} The {name} are recovering: {} strong again.",
                            c.population
                        ),
                    ));
                    self.perils().swap_remove(lineage);
                }
                Some(peril) => {
                    peril.population = c.population;
                    peril.peak = peak;
                    peril.cause = violent.unwrap_or_else(|| c.cause());
                }
                None if in_peril(c.population, peak) => {
                    let cause = violent.unwrap_or_else(|| c.cause());
                    let remain = if c.population == 1 {
                        "only one remains".to_string()
                    } else {
                        format!("only {} remain", c.population)
                    };
                    news.push((
                        "danger",
                        name.clone(),
                        format!("are dwindling: {remain}, and {}", cause.phrase()),
                        format!(
                            "\u{26A0}\u{FE0F} The {name} are dwindling: {remain}, and {}.",
                            cause.phrase()
                        ),
                    ));
                    self.perils().insert(
                        lineage.clone(),
                        Peril {
                            population: c.population,
                            peak,
                            cause,
                            since: now,
                        },
                    );
                    if cause == PerilCause::Hunger {
                        self.famine(lineage);
                    }
                }
                None => {}
            }
        }
        // Tribes that are gone are mourned by the dynasty watch instead.
        self.perils().retain(|lineage, _| census.contains_key(lineage));
        self.deaths_mut()
            .retain(|lineage, _| census.contains_key(lineage));
        for (kind, actor, detail, headline) in news {
            self.event(kind, &actor, &detail);
            self.headline((now, headline));
        }
    }
}

#[cfg(test)]
#[path = "cause_tests.rs"]
mod cause_tests;
#[cfg(test)]
#[path = "peril_tests.rs"]
mod tests;
