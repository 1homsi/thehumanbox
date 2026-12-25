use super::ports::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AgriEra {
    Foraging,
    Horticulture,
    Subsistence,
    Plough,
    CropRotation,
    Industrial,
    Genetic,
}

impl AgriEra {
    pub fn from_era(era: Era) -> AgriEra {
        match era {
            Era::PreStone | Era::Stone => AgriEra::Foraging,
            Era::Bronze => AgriEra::Horticulture,
            Era::Iron => AgriEra::Subsistence,
            Era::Classical => AgriEra::Plough,
            Era::Medieval | Era::Renaissance => AgriEra::CropRotation,
            Era::Industrial | Era::Modern => AgriEra::Industrial,
            Era::Information => AgriEra::Genetic,
            _ => AgriEra::Genetic,
        }
    }
    pub fn yield_multiplier(self) -> f32 {
        match self {
            AgriEra::Foraging => 1.0,
            AgriEra::Horticulture => 1.4,
            AgriEra::Subsistence => 1.8,
            AgriEra::Plough => 2.5,
            AgriEra::CropRotation => 3.5,
            AgriEra::Industrial => 7.0,
            AgriEra::Genetic => 12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CropKind {
    Wheat,
    Rice,
    Maize,
    Barley,
    Potato,
    Beans,
    Cotton,
    Tobacco,
    Sugarcane,
    Coffee,
    Tea,
}

impl CropKind {
    pub fn name(self) -> &'static str {
        match self {
            CropKind::Wheat => "wheat",
            CropKind::Rice => "rice",
            CropKind::Maize => "maize",
            CropKind::Barley => "barley",
            CropKind::Potato => "potato",
            CropKind::Beans => "beans",
            CropKind::Cotton => "cotton",
            CropKind::Tobacco => "tobacco",
            CropKind::Sugarcane => "sugarcane",
            CropKind::Coffee => "coffee",
            CropKind::Tea => "tea",
        }
    }
    pub fn era_introduced(self) -> Era {
        match self {
            CropKind::Wheat | CropKind::Barley | CropKind::Rice => Era::Bronze,
            CropKind::Maize | CropKind::Beans => Era::Iron,
            CropKind::Potato => Era::Classical,
            CropKind::Cotton | CropKind::Tobacco | CropKind::Sugarcane => Era::Renaissance,
            CropKind::Coffee | CropKind::Tea => Era::Industrial,
        }
    }
    pub fn yield_per_tile(self) -> u32 {
        match self {
            CropKind::Wheat | CropKind::Rice | CropKind::Barley => 4,
            CropKind::Maize | CropKind::Beans | CropKind::Potato => 5,
            CropKind::Cotton | CropKind::Tobacco | CropKind::Sugarcane => 3,
            CropKind::Coffee | CropKind::Tea => 2,
        }
    }
    pub fn growth_ticks(self) -> u32 {
        match self {
            CropKind::Wheat | CropKind::Barley => 1200,
            CropKind::Rice => 1400,
            CropKind::Maize => 1300,
            CropKind::Potato | CropKind::Beans => 900,
            CropKind::Cotton => 1800,
            CropKind::Tobacco | CropKind::Sugarcane => 2000,
            CropKind::Coffee | CropKind::Tea => 3000,
        }
    }
}

/// What breaks the ground for a sowing pass: an ox pulls a plough from the plough age, a tractor from the
/// industrial age. With one, a tribe sows more plots in a pass and can keep more of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Plough {
    Ox,
    Tractor,
}

impl Plough {
    pub fn name(self) -> &'static str {
        match self {
            Plough::Ox => "ox",
            Plough::Tractor => "tractor",
        }
    }
    /// Plots a sowing pass sows with this plough (the hand sows two).
    pub fn sows_per_pass(self) -> usize {
        match self {
            Plough::Ox => 3,
            Plough::Tractor => 4,
        }
    }
    /// Plots one more per dwelling that the tribe may keep under the plough (the hand keeps two).
    pub fn extra_plots_per_dwelling(self) -> usize {
        match self {
            Plough::Ox => 1,
            Plough::Tractor => 2,
        }
    }
}

/// The plough a tribe of this era works with, if any.
pub fn plough_for(era: Era) -> Option<Plough> {
    match AgriEra::from_era(era) {
        AgriEra::Plough | AgriEra::CropRotation => Some(Plough::Ox),
        AgriEra::Industrial | AgriEra::Genetic => Some(Plough::Tractor),
        AgriEra::Foraging | AgriEra::Horticulture | AgriEra::Subsistence => None,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Farm {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub owner_lineage: String,
    pub crop: CropKind,
    pub planted_tick: u64,
    pub ready_tick: u64,
    pub harvested: bool,
    /// A harvested plot must be plowed once before the dedicated sow action
    /// can reuse it. Older saves predate this bit and safely load as
    /// unprepared; the general planting action can still reclaim them.
    #[serde(default)]
    pub prepared: bool,
    /// A field the village sowed in spring is timed to ripen in autumn: its
    /// deadline is set by the calendar, so weather and tending leave it alone.
    /// Older saves load as false and keep their weather-driven deadlines.
    #[serde(default)]
    pub season_timed: bool,
    /// A field a blight, a locust swarm, a flood or a dry spell ruined. It keeps its place and
    /// shows dead stalks until it is due, then it is brought in with nothing to show for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withered: bool,
}

impl Farm {
    pub fn progress(&self, tick: u64) -> f32 {
        if self.harvested {
            return 0.0;
        }
        let duration = self.ready_tick.saturating_sub(self.planted_tick);
        if duration == 0 {
            return 1.0;
        }
        tick.saturating_sub(self.planted_tick) as f32 / duration as f32
    }

    pub fn stage(&self, tick: u64) -> &'static str {
        if self.harvested {
            return "fallow";
        }
        let progress = self.progress(tick);
        if progress >= 1.0 {
            "mature"
        } else if progress <= 0.05 {
            "seeded"
        } else {
            "growing"
        }
    }

    pub fn is_mature(&self, tick: u64) -> bool {
        !self.harvested && tick >= self.ready_tick
    }

    pub fn projected_yield(&self, era: Era, fertility: f32) -> u8 {
        let fertility_factor = 0.45 + fertility.clamp(0.0, 1.0) * 0.80;
        let raw =
            self.crop.yield_per_tile() as f32 * AgriEra::from_era(era).yield_multiplier() * fertility_factor;
        raw.round().clamp(1.0, 64.0) as u8
    }

    pub fn soil_depletion(&self, era: Era, fertility: f32) -> f32 {
        let fertility = fertility.clamp(0.0, 1.0);
        let crop_pressure = self.crop.yield_per_tile() as f32 / 5.0;
        let production_pressure = self.projected_yield(era, fertility) as f32 / 64.0;
        let conservation = match AgriEra::from_era(era) {
            AgriEra::CropRotation => 0.78,
            AgriEra::Industrial => 0.90,
            AgriEra::Genetic => 0.68,
            _ => 1.0,
        };
        ((0.045 + crop_pressure * 0.055 + production_pressure * 0.080)
            * (0.70 + fertility * 0.60)
            * conservation)
            .clamp(0.03, 0.20)
    }

    /// Move a growing crop's deadline while keeping all weather and care
    /// effects inside 60%-180% of its crop's natural growth time. Returning
    /// the actual signed movement makes repeated tending deterministic and
    /// prevents it from accelerating forever.
    pub fn adjust_ready_tick(&mut self, tick: u64, delta: i64) -> i64 {
        if self.harvested || tick >= self.ready_tick || self.season_timed {
            return 0;
        }
        let base = self.crop.growth_ticks() as u64;
        let earliest = self.planted_tick.saturating_add(base.saturating_mul(3) / 5);
        let latest = self.planted_tick.saturating_add(base.saturating_mul(9) / 5);
        let old = self.ready_tick.clamp(earliest, latest);
        let proposed = (old as i128 + delta as i128).clamp(earliest as i128, latest as i128) as u64;
        self.ready_tick = proposed;
        proposed as i64 - old as i64
    }
}

/// Weather changes crop timing on a low cadence, and `Farm::adjust_ready_tick`
/// keeps even a very long drought or a heavily tended crop within sane limits.
pub fn tick_farm_weather(farms: &mut [Farm], tick: u64, drought: bool, wet: bool, season: &str) {
    let passes = crate::sim::beat::beats(tick, 120, 0) as i64;
    if passes == 0 {
        return;
    }
    let mut delta = 0i64;
    if drought {
        delta += 18;
    }
    if wet {
        delta -= 10;
    }
    delta += match season {
        "abundance" => -3,
        "scarcity" => 6,
        _ => 0,
    };
    if delta == 0 {
        return;
    }
    for farm in farms {
        farm.adjust_ready_tick(tick, delta * passes);
    }
}

/// Imported and legacy worlds can contain multiple records for one tile.
/// Prefer a live crop, then the newest record, so every coordinate has one
/// deterministic plot before gameplay resumes.
pub fn deduplicate_farm_plots(farms: &mut Vec<Farm>) {
    use std::cmp::Reverse;

    farms.sort_by_key(|farm| (farm.y, farm.x, farm.harvested, Reverse(farm.id)));
    farms.dedup_by_key(|farm| (farm.x, farm.y));
}

#[cfg(test)]
#[path = "agriculture_tests.rs"]
mod tests;
