//! Animals and what they do to the land: herds, predators, kills and pasture.

include!("state.rs");
pub mod animal;
pub mod ports;
mod schools;

/// Preserve population order while limiting lineage-wide reads to its members.
pub(crate) mod animals;
pub(crate) mod carcasses;
pub(crate) mod census;
pub(crate) mod flocks;
pub(crate) mod herds;
pub(crate) mod pasture;
pub(crate) mod wary_game;
pub(crate) mod wild_herds;
pub(crate) mod wolf_packs;
