//! Fields, planted crops and what people remember of the land.

include!("state.rs");
pub(crate) mod ports;

pub mod agriculture;
pub mod fields;
pub mod land_memory;
#[cfg(test)]
pub(crate) mod plant_kinds_tests;
pub mod plantings;
pub mod village_failure;
pub mod village_fields;
pub mod village_irrigation;
pub mod village_livestock;
