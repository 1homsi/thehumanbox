use crate::hashing::FxHashMap as HashMap;
use world_events::DroughtState;
use world_events::WeatherState;

/// Weather, water, disasters and what they leave behind.
#[derive(Default)]
pub struct Nature {
    drought: DroughtState,
    weather: WeatherState,
    flood_tiles: Vec<(i32, i32, u64)>,
    /// Poisoned ground a bomb left behind (see `world_events::fallout`).
    fallout: Vec<world_events::Fallout>,
    /// Today's smoke from industry (runtime; recomputed daily).
    smog: Vec<smog::SmogSource>,
    /// This winter is a hard one: colder, hungrier, sicker.
    hard_winter: bool,
    /// Autumn's forecast that the coming winter will be hard.
    hard_winter_ahead: bool,
    /// Disasters on their way, each with its sign (see `omens`).
    omens: Vec<omens::Omen>,
    waters: waters::Waters,
    water_use: HashMap<(i32, i32), u32>,
}

type Weir = (i32, i32, u64, u64);
#[derive(Clone, Debug, Default)]
pub struct Watercraft {
    fishing_weir: Option<Weir>,
    flood_escape: Option<(i32, i32)>,
}
impl Watercraft {
    pub fn weir(&self) -> Option<Weir> {
        self.fishing_weir
    }
    pub(crate) fn set_weir(&mut self, weir: Option<Weir>) {
        self.fishing_weir = weir;
    }
    pub fn escape(&self) -> Option<(i32, i32)> {
        self.flood_escape
    }
    pub(crate) fn flee_to(&mut self, at: Option<(i32, i32)>) {
        self.flood_escape = at;
    }
}
impl Nature {
    pub(crate) fn take_fouled(&mut self) -> Vec<waters::Fouled> {
        std::mem::take(&mut self.waters.fouled)
    }
    pub(crate) fn from_saved(
        drought: DroughtState,
        weather: WeatherState,
        flood_tiles: Vec<(i32, i32, u64)>,
        fallout: Vec<world_events::Fallout>,
        winter: (bool, bool),
        omens: Vec<omens::Omen>,
        waters: waters::Waters,
        water_use: HashMap<(i32, i32), u32>,
    ) -> Self {
        Self {
            drought,
            weather,
            flood_tiles,
            fallout,
            hard_winter: winter.0,
            hard_winter_ahead: winter.1,
            omens,
            waters,
            water_use,
            ..Default::default()
        }
    }
    pub fn weather(&self) -> &WeatherState {
        &self.weather
    }
    pub fn weather_mut(&mut self) -> &mut WeatherState {
        &mut self.weather
    }
    pub(crate) fn drought(&self) -> &DroughtState {
        &self.drought
    }
    pub(crate) fn drought_mut(&mut self) -> &mut DroughtState {
        &mut self.drought
    }
    pub fn waters(&self) -> &waters::Waters {
        &self.waters
    }
    pub fn waters_mut(&mut self) -> &mut waters::Waters {
        &mut self.waters
    }
    pub(crate) fn flooding(&self) -> &[(i32, i32, u64)] {
        &self.flood_tiles
    }
    pub(crate) fn flood(&mut self, at: (i32, i32, u64)) {
        self.flood_tiles.push(at);
    }
    #[cfg(test)]
    pub(crate) fn set_flooding(&mut self, tiles: Vec<(i32, i32, u64)>) {
        self.flood_tiles = tiles;
    }
    pub(crate) fn fallout(&self) -> &[world_events::Fallout] {
        &self.fallout
    }
    pub(crate) fn smoke(&self) -> &[smog::SmogSource] {
        &self.smog
    }
    #[cfg(test)]
    pub(crate) fn set_smoke(&mut self, sources: Vec<smog::SmogSource>) {
        self.smog = sources;
    }
    pub(crate) fn omens(&self) -> &[omens::Omen] {
        &self.omens
    }
    pub(crate) fn omens_mut(&mut self) -> &mut Vec<omens::Omen> {
        &mut self.omens
    }
    pub(crate) fn hard_winter(&self) -> bool {
        self.hard_winter
    }
    pub(crate) fn hard_winter_ahead(&self) -> bool {
        self.hard_winter_ahead
    }
    #[cfg(test)]
    pub(crate) fn set_hard_winter(&mut self, hard: bool) {
        self.hard_winter = hard;
    }
    pub(crate) fn water_use(&self) -> &HashMap<(i32, i32), u32> {
        &self.water_use
    }
    pub(crate) fn draw_water(&mut self, cell: (i32, i32), n: u32) {
        *self.water_use.entry(cell).or_default() += n;
    }
    pub(crate) fn forget_source(&mut self, cell: (i32, i32)) {
        self.water_use.swap_remove(&cell);
    }
    pub(crate) fn water_use_mut(&mut self) -> &mut HashMap<(i32, i32), u32> {
        &mut self.water_use
    }
    pub(crate) fn drought_weather(&mut self) -> (&mut DroughtState, &WeatherState) {
        (&mut self.drought, &self.weather)
    }
    pub(crate) fn drought_waters(&mut self) -> (&mut DroughtState, &mut waters::Waters) {
        (&mut self.drought, &mut self.waters)
    }
    pub(crate) fn heat(&mut self) -> (&mut WeatherState, &mut waters::Waters) {
        (&mut self.weather, &mut self.waters)
    }
    pub(crate) fn evolution(
        &mut self,
    ) -> (
        &mut Vec<(i32, i32, u64)>,
        &mut waters::Waters,
        bool,
        &WeatherState,
    ) {
        (
            &mut self.flood_tiles,
            &mut self.waters,
            self.drought.active,
            &self.weather,
        )
    }
}
