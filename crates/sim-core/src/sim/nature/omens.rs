//! Disasters announce themselves. A drought, a sickness, an earthquake or a falling star is decided some time
//! before it strikes, and until then the land shows its sign: lake beds crack, rats leave the brush, the birds
//! take flight, a red star hangs in the sky. A god who reads the sign has time to act.

use super::ports::*;
use crate::sim::config::{DROUGHT_BASE_PROB, OUTBREAK_BASE_PROB};
use crate::sim::cosmos::DAY_LENGTH;
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

/// How often a star falls, each tick.
pub(crate) const METEOR_BASE_PROB: f32 = 0.000012;
/// The young world is left alone by falling stars.
pub(crate) const FIRST_METEOR: u64 = 12_000;
/// Every so often the earth may shake.
pub(crate) const QUAKE_EVERY: u64 = 30_000;
/// Rain that must fall on the cracking ground to keep a drought from coming.
pub(crate) const SAVING_RAIN: u64 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OmenKind {
    Drought,
    Sickness,
    Earthquake,
    Meteor,
}

impl OmenKind {
    pub fn name(self) -> &'static str {
        match self {
            OmenKind::Drought => "drought",
            OmenKind::Sickness => "sickness",
            OmenKind::Earthquake => "earthquake",
            OmenKind::Meteor => "meteor",
        }
    }

    /// How long the sign is seen before the disaster strikes.
    pub fn warning(self) -> u64 {
        match self {
            OmenKind::Drought => 3 * DAY_LENGTH,
            OmenKind::Sickness => 3 * DAY_LENGTH / 2,
            OmenKind::Earthquake | OmenKind::Meteor => DAY_LENGTH,
        }
    }

    /// The sign, as the event log tells it.
    pub(crate) fn sign(self) -> &'static str {
        match self {
            OmenKind::Drought => {
                "lake beds crack and the wind turns dry: a drought is coming unless it rains"
            }
            OmenKind::Sickness => "rats leave the brush in daylight: sickness is gathering there",
            OmenKind::Earthquake => "the birds took flight all at once: the ground is about to shake",
            OmenKind::Meteor => "a red star hangs in the sky and grows: it will fall within a day",
        }
    }
}

/// A disaster on its way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Omen {
    pub kind: OmenKind,
    /// Where it will strike. A drought strikes everywhere and has a radius of 0.
    pub x: i32,
    pub y: i32,
    pub radius: i32,
    pub since: u64,
    pub at: u64,
    /// Ticks of rain that fell since the sign was seen.
    #[serde(default)]
    pub rain: u64,
}

impl Omen {
    pub(crate) fn covers(&self, x: f32, y: f32, margin: f32) -> bool {
        use crate::math::DetMath;
        self.radius > 0 && (x - self.x as f32).det_hypot(y - self.y as f32) <= self.radius as f32 + margin
    }
}

/// Whether a drought begins to brew in this call.
pub(crate) fn drought_brews(season: &str, disaster_mult: f32, rng: &mut impl Rng) -> bool {
    let prob = DROUGHT_BASE_PROB * disaster_mult * if season == "scarcity" { 3.0 } else { 1.0 };
    rng.random::<f32>() < Map::chance(prob, crate::sim::beat::span())
}

/// Whether a sickness begins to gather in this call.
pub(crate) fn sickness_brews(season: &str, disaster_mult: f32, rng: &mut impl Rng) -> bool {
    let worse = if matches!(season, "scarcity" | "recovery") {
        2.0
    } else {
        1.0
    };
    rng.random::<f32>()
        < Map::chance(
            OUTBREAK_BASE_PROB * disaster_mult * worse,
            crate::sim::beat::span(),
        )
}

/// Whether a star begins to fall in this call.
pub(crate) fn meteor_brews(tick: u64, disaster_mult: f32, rng: &mut impl Rng) -> bool {
    tick >= FIRST_METEOR
        && rng.random::<f32>() < Map::chance(METEOR_BASE_PROB * disaster_mult, crate::sim::beat::span())
}
