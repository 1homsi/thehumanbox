#[cfg(test)]
use crate::hashing::FxHashSet as HashSet;
use serde::{Deserialize, Serialize};

pub mod akashic;
pub mod atomic;
pub mod branches;
pub mod bronze;
pub mod chronal;
pub mod classical;
pub mod cyber;
pub mod demiurge;
pub mod digital;
pub mod dyson;
pub mod eldritch;
pub mod entropic;
mod flavour;
pub mod fusion;
pub mod galactic;
pub mod genetic;
pub mod history;
pub mod industrial;
pub mod information;
pub mod interstellar;
pub mod iron;
pub mod kardashev2;
pub mod kardashev3;
pub mod lunar;
pub mod martian;
pub mod medieval;
pub mod modern;
pub mod multiverse;
pub mod mythic;
pub mod nebular;
pub mod neural;
pub mod omega;
pub mod oneiric;
pub mod orbital;
pub mod pantheon;
pub mod posthuman;
pub mod pre_stone;
pub mod quantum;
pub mod rebirth;
pub mod renaissance;
pub mod singularity;
pub mod solar;
pub mod space;
pub mod stellar;
pub mod stone;
pub mod transcendent;
pub mod universal;
pub mod voidborn;

pub struct EraSpec {
    pub name: &'static str,
    pub discoveries: &'static [&'static str],
    pub pop_threshold: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Era {
    PreStone,
    Stone,
    Bronze,
    Iron,
    Classical,
    Medieval,
    Renaissance,
    Industrial,
    Modern,
    Information,
    Atomic,
    Space,
    Digital,
    Quantum,
    Solar,
    Fusion,
    Genetic,
    Orbital,
    Lunar,
    Martian,
    Cyber,
    Neural,
    Posthuman,
    Interstellar,
    Singularity,
    Galactic,
    Dyson,
    Kardashev2,
    Kardashev3,
    Stellar,
    Nebular,
    Universal,
    Multiverse,
    Transcendent,
    Eldritch,
    Voidborn,
    Chronal,
    Akashic,
    Entropic,
    Oneiric,
    Mythic,
    Demiurge,
    Pantheon,
    Omega,
    Rebirth,
    Bloom,
    Confluence,
    Starweave,
}

pub const LADDER: [Era; 48] = [
    Era::PreStone,
    Era::Stone,
    Era::Bronze,
    Era::Iron,
    Era::Classical,
    Era::Medieval,
    Era::Renaissance,
    Era::Industrial,
    Era::Modern,
    Era::Information,
    Era::Atomic,
    Era::Space,
    Era::Digital,
    Era::Quantum,
    Era::Solar,
    Era::Fusion,
    Era::Genetic,
    Era::Orbital,
    Era::Lunar,
    Era::Martian,
    Era::Cyber,
    Era::Neural,
    Era::Posthuman,
    Era::Interstellar,
    Era::Singularity,
    Era::Galactic,
    Era::Dyson,
    Era::Kardashev2,
    Era::Kardashev3,
    Era::Stellar,
    Era::Nebular,
    Era::Universal,
    Era::Multiverse,
    Era::Transcendent,
    Era::Eldritch,
    Era::Voidborn,
    Era::Chronal,
    Era::Akashic,
    Era::Entropic,
    Era::Oneiric,
    Era::Mythic,
    Era::Demiurge,
    Era::Pantheon,
    Era::Omega,
    Era::Rebirth,
    Era::Bloom,
    Era::Confluence,
    Era::Starweave,
];

/// The original technology ladder was balanced around the hosted world's
/// 350-person ceiling. Keep every established gate through Posthuman intact,
/// then spread the formerly unreachable late-game gates across the remaining
/// capacity selected for this world.
const BASELINE_WORLD_CAPACITY: usize = 350;
const FINAL_ERA_RAW_THRESHOLD: usize = 1260;

pub const ERA_FIRST_STAY_TICKS: u64 = crate::sim::config::SEASON_LENGTH;
pub const ERA_STAY_GROWTH_TICKS: u64 = crate::sim::config::SEASON_LENGTH / 4;

/// The population a living world can really be counted on to reach.
pub(crate) fn reachable_population(population_limit: usize) -> usize {
    (population_limit * 85).div_ceil(100)
}

impl Era {
    pub fn spec(self) -> &'static EraSpec {
        match self {
            Era::PreStone => &pre_stone::SPEC,
            Era::Stone => &stone::SPEC,
            Era::Bronze => &bronze::SPEC,
            Era::Iron => &iron::SPEC,
            Era::Classical => &classical::SPEC,
            Era::Medieval => &medieval::SPEC,
            Era::Renaissance => &renaissance::SPEC,
            Era::Industrial => &industrial::SPEC,
            Era::Modern => &modern::SPEC,
            Era::Information => &information::SPEC,
            Era::Atomic => &atomic::SPEC,
            Era::Space => &space::SPEC,
            Era::Digital => &digital::SPEC,
            Era::Quantum => &quantum::SPEC,
            Era::Solar => &solar::SPEC,
            Era::Fusion => &fusion::SPEC,
            Era::Genetic => &genetic::SPEC,
            Era::Orbital => &orbital::SPEC,
            Era::Lunar => &lunar::SPEC,
            Era::Martian => &martian::SPEC,
            Era::Cyber => &cyber::SPEC,
            Era::Neural => &neural::SPEC,
            Era::Posthuman => &posthuman::SPEC,
            Era::Interstellar => &interstellar::SPEC,
            Era::Singularity => &singularity::SPEC,
            Era::Galactic => &galactic::SPEC,
            Era::Dyson => &dyson::SPEC,
            Era::Kardashev2 => &kardashev2::SPEC,
            Era::Kardashev3 => &kardashev3::SPEC,
            Era::Stellar => &stellar::SPEC,
            Era::Nebular => &nebular::SPEC,
            Era::Universal => &universal::SPEC,
            Era::Multiverse => &multiverse::SPEC,
            Era::Transcendent => &transcendent::SPEC,
            Era::Eldritch => &eldritch::SPEC,
            Era::Voidborn => &voidborn::SPEC,
            Era::Chronal => &chronal::SPEC,
            Era::Akashic => &akashic::SPEC,
            Era::Entropic => &entropic::SPEC,
            Era::Oneiric => &oneiric::SPEC,
            Era::Mythic => &mythic::SPEC,
            Era::Demiurge => &demiurge::SPEC,
            Era::Pantheon => &pantheon::SPEC,
            Era::Omega => &omega::SPEC,
            Era::Rebirth => &rebirth::SPEC,
            Era::Bloom => &EraSpec {
                name: "bloom",
                discoveries: &["root_memory", "living_masonry", "canopy_cities"],
                pop_threshold: 1260,
            },
            Era::Confluence => &EraSpec {
                name: "confluence",
                discoveries: &["resonant_paths", "shared_horizons", "braided_cities"],
                pop_threshold: 1260,
            },
            Era::Starweave => &EraSpec {
                name: "starweave",
                discoveries: &["stellar_fibres", "sky_looms", "woven_suns"],
                pop_threshold: 1260,
            },
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name
    }
    pub fn required_discoveries(self) -> &'static [&'static str] {
        self.spec().discoveries
    }
    /// Raw, *unfiltered* threshold. Note this is not monotonic on its own —
    /// `modern` (30) is below `industrial` (40) — because
    /// [`Self::population_gate`] is the accessor callers should use. Use
    /// `population_gate` for gating; this is only for the world-size
    /// rescaling that `population_gate` is built on.
    pub fn pop_threshold(self) -> usize {
        self.spec().pop_threshold
    }

    pub fn population_gate(self, population_limit: usize) -> usize {
        // A later era must never demand fewer people than an earlier one.
        // (Modern historically listed 30 after Industrial's 40.)
        let raw = LADDER
            .iter()
            .copied()
            .take_while(|era| *era <= self)
            .map(Era::pop_threshold)
            .max()
            .unwrap_or(0);
        // Pending births count against the population limit, so a living
        // world never sits exactly at its cap. Gating late eras on the full
        // cap froze advancement; a living world hovers a little under it, so
        // 85% is reachable at any moment and still demanding.
        let reachable = reachable_population(population_limit);
        if raw <= BASELINE_WORLD_CAPACITY {
            return raw.min(reachable);
        }
        if reachable <= BASELINE_WORLD_CAPACITY {
            return reachable;
        }

        let raw_span = FINAL_ERA_RAW_THRESHOLD - BASELINE_WORLD_CAPACITY;
        let world_span = reachable - BASELINE_WORLD_CAPACITY;
        let late_progress = raw - BASELINE_WORLD_CAPACITY;
        BASELINE_WORLD_CAPACITY + late_progress.saturating_mul(world_span).div_ceil(raw_span)
    }

    pub fn minimum_stay(self) -> u64 {
        let base = ERA_FIRST_STAY_TICKS + ERA_STAY_GROWTH_TICKS * self as u64;
        match self {
            Era::PreStone | Era::Stone | Era::Bronze | Era::Iron => base,
            _ if self < Era::Space => base * 2,
            _ => base * 4,
        }
    }

    pub fn is_met(
        self,
        knows: impl Fn(&str) -> bool,
        world_population: usize,
        population_limit: usize,
    ) -> bool {
        self.required_discoveries().iter().all(|d| knows(d))
            && world_population >= self.population_gate(population_limit)
    }

    pub fn advance(&self) -> Option<Era> {
        let i = LADDER.iter().position(|e| e == self)?;
        LADDER.get(i + 1).copied()
    }

    pub fn from_name(s: &str) -> Option<Era> {
        LADDER.iter().copied().find(|e| e.name() == s)
    }
}

/// Finds the highest era supported by one lineage's discoveries and the
/// living world's civilization capacity. Knowledge remains lineage-specific,
/// while population gates represent the people available across the world to
/// sustain increasingly complex technology.
#[cfg(test)]
pub(crate) fn determine_era_for_lineage(
    discoveries: &HashSet<String>,
    world_population: usize,
    population_limit: usize,
) -> Era {
    determine_era_from(|d| discoveries.contains(d), world_population, population_limit)
}

pub fn next_era_step(
    current: Era,
    entered_tick: u64,
    now: u64,
    knows: impl Fn(&str) -> bool,
    world_population: usize,
    population_limit: usize,
) -> Option<Era> {
    let next = current.advance()?;
    let stayed = now.saturating_sub(entered_tick) >= current.minimum_stay();
    (stayed && next.is_met(knows, world_population, population_limit)).then_some(next)
}

#[cfg(test)]
pub(crate) fn determine_era_from(
    knows: impl Fn(&str) -> bool,
    world_population: usize,
    population_limit: usize,
) -> Era {
    let mut best = Era::PreStone;
    for era in LADDER.iter().copied() {
        let has_all = era.required_discoveries().iter().all(|d| knows(d));
        if has_all && world_population >= era.population_gate(population_limit) {
            best = era;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pre_stone_with_no_discoveries() {
        let d: HashSet<String> = HashSet::default();
        assert_eq!(determine_era_for_lineage(&d, 0, 350), Era::PreStone);
        assert_eq!(determine_era_for_lineage(&d, 100, 350), Era::PreStone);
    }

    #[test]
    fn later_eras_require_longer_generations() {
        assert_eq!(Era::PreStone.minimum_stay(), 3_000);
        assert_eq!(Era::Stone.minimum_stay(), 3_750);
        assert!(LADDER
            .windows(2)
            .all(|pair| pair[1].minimum_stay() > pair[0].minimum_stay()));
        let whole_ladder: u64 = LADDER[..LADDER.len() - 1]
            .iter()
            .map(|era| era.minimum_stay())
            .sum();
        assert!(whole_ladder > 3_000_000);
    }

    #[test]
    fn the_next_step_is_only_ever_the_next_era_and_only_after_the_stay() {
        let knows_all = |_: &str| true;
        assert_eq!(
            next_era_step(Era::PreStone, 0, 2_999, knows_all, 10_000, 10_000),
            None
        );
        assert_eq!(
            next_era_step(Era::PreStone, 0, 3_000, knows_all, 10_000, 10_000),
            Some(Era::Stone)
        );
        assert_eq!(
            next_era_step(Era::Industrial, 0, u64::MAX, knows_all, 10_000, 10_000),
            Some(Era::Modern)
        );
        assert_eq!(
            next_era_step(Era::Stone, 0, u64::MAX, |_| false, 10_000, 10_000),
            None
        );
        assert_eq!(
            next_era_step(Era::Starweave, 0, u64::MAX, knows_all, 10_000, 10_000),
            None
        );
        assert_eq!(determine_era_from(knows_all, 10_000, 10_000), Era::Starweave);
    }

    #[test]
    fn stone_with_stone_discoveries() {
        let mut d: HashSet<String> = HashSet::default();
        d.insert("fire".to_string());
        d.insert("stone_tools".to_string());
        d.insert("shelter".to_string());
        assert_eq!(determine_era_for_lineage(&d, 1, 350), Era::Stone);
    }

    #[test]
    fn every_world_size_can_reach_the_full_ladder_without_weakening_early_eras() {
        for population_limit in [120, 350, 500, 1000, 2000, 5000] {
            let gates: Vec<usize> = LADDER
                .iter()
                .map(|era| era.population_gate(population_limit))
                .collect();
            assert!(gates.windows(2).all(|window| window[0] <= window[1]));
            let reachable = reachable_population(population_limit);
            assert_eq!(Era::Starweave.population_gate(population_limit), reachable);
            assert!(
                reachable < population_limit,
                "the final era never needs a full cap"
            );
        }

        assert_eq!(Era::Atomic.population_gate(500), Era::Atomic.pop_threshold());
        assert_eq!(
            Era::Posthuman.population_gate(500),
            Era::Posthuman.pop_threshold()
        );
        assert_eq!(Era::Interstellar.population_gate(500), 352);
        // A hosted 350 world can reach Posthuman with pending births.
        assert!(Era::Posthuman.population_gate(350) <= reachable_population(350));
        assert_eq!(Era::Modern.population_gate(500), Era::Industrial.pop_threshold());
    }
}
