/// Fields, planted crops and what people remember of the land.
pub struct Farming {
    /// Player-planted crops, orchards and saplings, keyed by tile index.
    pub(crate) plantings: std::collections::BTreeMap<u32, crate::sim::farming::plantings::Planting>,
    pub farms: Vec<crate::sim::farming::agriculture::Farm>,
    pub(crate) next_farm_id: u32,
    pub land: crate::sim::farming::land_memory::LandMemory,
    /// Harvests waiting at their fields for a village cart (see `civ::land::village_carts`).
    pub cart_grain: Vec<crate::sim::economy::village_carts::CartGrain>,
    /// Bumped whenever a planting is added, removed or changes stage.
    pub(crate) planting_revision: u64,
}

impl Default for Farming {
    fn default() -> Self {
        Self {
            plantings: Default::default(),
            farms: Vec::new(),
            next_farm_id: 1,
            land: Default::default(),
            cart_grain: Vec::new(),
            planting_revision: 0,
        }
    }
}
