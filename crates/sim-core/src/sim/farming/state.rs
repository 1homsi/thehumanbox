use agriculture::Farm;
use land_memory::LandMemory;
use plantings::Planting;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
/// Grain waiting at a field for a cart: `grain` measures of the harvest of the field at `at`, brought in at
/// tick `since`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CartGrain {
    pub lineage: String,
    pub at: [i32; 2],
    pub grain: u32,
    #[serde(default)]
    pub since: u64,
}

/// Fields, planted crops and what people remember of the land.
pub struct Farming {
    /// Player-planted crops, orchards and saplings, keyed by tile index.
    plantings: std::collections::BTreeMap<u32, plantings::Planting>,
    farms: Vec<agriculture::Farm>,
    next_farm_id: u32,
    land: land_memory::LandMemory,
    /// Harvests waiting at their fields for a village cart.
    cart_grain: Vec<CartGrain>,
    /// Bumped whenever a planting is added, removed or changes stage.
    planting_revision: u64,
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

impl Farming {
    pub(crate) fn from_saved(
        plantings: BTreeMap<u32, Planting>,
        farms: Vec<Farm>,
        next_farm_id: u32,
        land: LandMemory,
        cart_grain: Vec<CartGrain>,
    ) -> Self {
        Self {
            plantings,
            planting_revision: 1,
            farms,
            next_farm_id,
            land,
            cart_grain,
        }
    }
    pub fn farms(&self) -> &[Farm] {
        &self.farms
    }
    pub(crate) fn plot_mut(&mut self, i: usize) -> &mut Farm {
        &mut self.farms[i]
    }
    pub(crate) fn migration_stats(&mut self) -> &mut land_memory::LandStats {
        &mut self.land.stats
    }
    pub(crate) fn take_migrations(&mut self) -> Vec<land_memory::Migration> {
        std::mem::take(&mut self.land.migrations)
    }
    pub fn farms_mut(&mut self) -> &mut [Farm] {
        &mut self.farms
    }
    pub fn open_plot(&mut self, farm: Farm) {
        self.farms.push(farm);
    }
    pub fn clear_fields(&mut self) {
        self.farms.clear();
    }
    pub(crate) fn allocate_plot_id(&mut self) -> u32 {
        let id = self.next_farm_id.max(1);
        self.next_farm_id = id.saturating_add(1);
        id
    }
    pub(crate) fn next_plot_id(&self) -> u32 {
        self.next_farm_id
    }
    pub fn land(&self) -> &LandMemory {
        &self.land
    }
    pub fn land_mut(&mut self) -> &mut LandMemory {
        &mut self.land
    }
    pub(crate) fn plantings(&self) -> &BTreeMap<u32, Planting> {
        &self.plantings
    }
    pub(crate) fn tend_plantings(&mut self) -> impl Iterator<Item = (&u32, &mut Planting)> {
        self.plantings.iter_mut()
    }
    pub(crate) fn remove_planting(&mut self, cell: &u32) -> Option<Planting> {
        self.plantings.remove(cell)
    }
    pub(crate) fn planting_revision(&self) -> u64 {
        self.planting_revision
    }
    pub(crate) fn plantings_changed(&mut self) {
        self.planting_revision = self.planting_revision.wrapping_add(1);
    }
    #[cfg(test)]
    pub(crate) fn add_planting(&mut self, cell: u32, planting: Planting) {
        self.plantings.insert(cell, planting);
    }
    #[cfg(test)]
    pub(crate) fn clear_plantings(&mut self) {
        self.plantings.clear();
    }
    pub fn waiting_grain(&self) -> &[CartGrain] {
        &self.cart_grain
    }
    pub(crate) fn loads_mut(&mut self) -> &mut [CartGrain] {
        &mut self.cart_grain
    }
    pub(crate) fn queue_grain(&mut self, load: CartGrain) {
        self.cart_grain.push(load);
    }
    pub(crate) fn retain_loads(&mut self, keep: impl FnMut(&CartGrain) -> bool) {
        self.cart_grain.retain(keep);
    }
}
