use crate::hashing::FxHashMap as HashMap;
use crate::sim::nature::world_events::DroughtState;
use crate::sim::nature::world_events::WeatherState;

/// Weather, water, disasters and what they leave behind.
#[derive(Default)]
pub struct Nature {
    pub(crate) drought: DroughtState,
    pub weather: WeatherState,
    pub(crate) flood_tiles: Vec<(i32, i32, u64)>,
    /// Poisoned ground a bomb left behind (see `world_events::fallout`).
    pub(crate) fallout: Vec<crate::sim::nature::world_events::Fallout>,
    /// Today's smoke from industry (runtime; recomputed daily).
    pub(crate) smog: Vec<crate::sim::nature::smog::SmogSource>,
    /// This winter is a hard one: colder, hungrier, sicker.
    pub(crate) hard_winter: bool,
    /// Autumn's forecast that the coming winter will be hard.
    pub(crate) hard_winter_ahead: bool,
    pub waters: crate::sim::nature::waters::Waters,
    pub(crate) water_use: HashMap<(i32, i32), u32>,
}
