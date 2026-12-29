use serde::{Deserialize, Serialize};

use crate::sim::config::SEASON_LENGTH;

pub const DAY_LENGTH: u64 = 600;
pub const LUNAR_CYCLE_DAYS: u64 = 28;
/// A year is the four seasons of the world: the same cycle the weather,
/// food and winters run on. (It was 84 days, which left the calendar and the
/// seasons disagreeing about when a year ended.)
pub const YEAR_LENGTH_TICKS: u64 = 4 * SEASON_LENGTH;
pub const YEAR_LENGTH_DAYS: u64 = YEAR_LENGTH_TICKS / DAY_LENGTH;
pub const LUNAR_CYCLE_TICKS: u64 = LUNAR_CYCLE_DAYS * DAY_LENGTH;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum MoonPhase {
    NewMoon,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    FullMoon,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

impl MoonPhase {
    pub fn label(self) -> &'static str {
        match self {
            MoonPhase::NewMoon => "new_moon",
            MoonPhase::WaxingCrescent => "waxing_crescent",
            MoonPhase::FirstQuarter => "first_quarter",
            MoonPhase::WaxingGibbous => "waxing_gibbous",
            MoonPhase::FullMoon => "full_moon",
            MoonPhase::WaningGibbous => "waning_gibbous",
            MoonPhase::LastQuarter => "last_quarter",
            MoonPhase::WaningCrescent => "waning_crescent",
        }
    }

    pub fn illumination(self) -> f32 {
        match self {
            MoonPhase::NewMoon => 0.00,
            MoonPhase::WaxingCrescent => 0.25,
            MoonPhase::FirstQuarter => 0.50,
            MoonPhase::WaxingGibbous => 0.75,
            MoonPhase::FullMoon => 1.00,
            MoonPhase::WaningGibbous => 0.75,
            MoonPhase::LastQuarter => 0.50,
            MoonPhase::WaningCrescent => 0.25,
        }
    }
}

pub fn moon_phase_at(tick: u64) -> MoonPhase {
    let phase_ticks = LUNAR_CYCLE_TICKS / 8;
    let p = (tick % LUNAR_CYCLE_TICKS) / phase_ticks;
    match p {
        0 => MoonPhase::NewMoon,
        1 => MoonPhase::WaxingCrescent,
        2 => MoonPhase::FirstQuarter,
        3 => MoonPhase::WaxingGibbous,
        4 => MoonPhase::FullMoon,
        5 => MoonPhase::WaningGibbous,
        6 => MoonPhase::LastQuarter,
        _ => MoonPhase::WaningCrescent,
    }
}

use crate::organism::traits::Trait;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum ZodiacSign {
    Ember,
    Wave,
    Stone,
    Root,
    Bough,
    Crane,
    Wolf,
    Dawn,
    Hearth,
    Veil,
    Spear,
    Seed,
}

impl ZodiacSign {
    pub const ALL: [ZodiacSign; 12] = [
        ZodiacSign::Ember,
        ZodiacSign::Wave,
        ZodiacSign::Stone,
        ZodiacSign::Root,
        ZodiacSign::Bough,
        ZodiacSign::Crane,
        ZodiacSign::Wolf,
        ZodiacSign::Dawn,
        ZodiacSign::Hearth,
        ZodiacSign::Veil,
        ZodiacSign::Spear,
        ZodiacSign::Seed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ZodiacSign::Ember => "ember",
            ZodiacSign::Wave => "wave",
            ZodiacSign::Stone => "stone",
            ZodiacSign::Root => "root",
            ZodiacSign::Bough => "bough",
            ZodiacSign::Crane => "crane",
            ZodiacSign::Wolf => "wolf",
            ZodiacSign::Dawn => "dawn",
            ZodiacSign::Hearth => "hearth",
            ZodiacSign::Veil => "veil",
            ZodiacSign::Spear => "spear",
            ZodiacSign::Seed => "seed",
        }
    }

    /// How being born under this sign leans someone, as it is told of them. Over a year the signs even out, so a
    /// people as a whole is no bolder or shyer for them.
    pub fn leanings(self) -> &'static [(Trait, f32)] {
        use Trait::*;
        match self {
            ZodiacSign::Ember => &[(Aggression, 1.0), (Sociability, 1.0), (Memory, -1.0)],
            ZodiacSign::Wave => &[(Memory, 1.0), (Aggression, -1.0)],
            ZodiacSign::Stone => &[(Resilience, 1.0), (Aggression, -1.0), (Curiosity, -1.0)],
            ZodiacSign::Root => &[(Sociability, 1.0), (Curiosity, -1.0)],
            ZodiacSign::Bough => &[(Curiosity, 1.0), (Memory, -1.0)],
            ZodiacSign::Crane => &[(Memory, 1.0), (Fear, 1.0), (Sociability, -1.0)],
            ZodiacSign::Wolf => &[(Aggression, 1.0), (Fear, -1.0)],
            ZodiacSign::Dawn => &[(Curiosity, 1.0), (Sociability, -1.0)],
            ZodiacSign::Hearth => &[(Sociability, 1.0), (Aggression, -1.0), (Curiosity, -1.0)],
            ZodiacSign::Veil => &[(Fear, 1.0), (Sociability, -1.0)],
            ZodiacSign::Spear => &[(Aggression, 1.0), (Fear, -1.0)],
            ZodiacSign::Seed => &[(Curiosity, 1.0), (Resilience, -1.0)],
        }
    }

    pub fn from_birth_tick(tick: u64) -> Self {
        let day_of_year = (tick / DAY_LENGTH) % YEAR_LENGTH_DAYS;
        let idx = (day_of_year * 12 / YEAR_LENGTH_DAYS) as usize;
        Self::ALL[idx.min(11)]
    }
}

pub fn current_year(tick: u64) -> u64 {
    tick / YEAR_LENGTH_TICKS
}

pub fn day_of_year(tick: u64) -> u64 {
    (tick / DAY_LENGTH) % YEAR_LENGTH_DAYS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lunar_cycle_visits_all_phases() {
        let mut seen = crate::hashing::FxHashSet::default();
        for d in 0..LUNAR_CYCLE_DAYS {
            seen.insert(moon_phase_at(d * DAY_LENGTH));
        }
        assert_eq!(seen.len(), 8, "every moon phase must appear inside one cycle");
    }

    #[test]
    fn moon_phase_wraps() {
        assert_eq!(moon_phase_at(0), moon_phase_at(LUNAR_CYCLE_TICKS));
        assert_eq!(moon_phase_at(123), moon_phase_at(LUNAR_CYCLE_TICKS + 123));
    }

    #[test]
    fn the_signs_even_out_over_a_year() {
        for of in Trait::ALL {
            let sum: f32 = (ZodiacSign::ALL.iter())
                .flat_map(|s| s.leanings())
                .filter(|(t, _)| *t == of)
                .map(|(_, by)| by)
                .sum();
            assert_eq!(sum, 0.0, "{of:?}");
        }
        assert!(ZodiacSign::ALL.iter().all(|s| !s.leanings().is_empty()));
    }

    #[test]
    fn zodiac_covers_year() {
        let mut seen = crate::hashing::FxHashSet::default();
        for d in 0..YEAR_LENGTH_DAYS {
            seen.insert(ZodiacSign::from_birth_tick(d * DAY_LENGTH));
        }
        assert_eq!(seen.len(), 12, "all 12 signs must cover the year");
    }
}
