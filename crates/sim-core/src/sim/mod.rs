pub mod actions;
pub(crate) mod adapters;
pub mod beat;
pub mod calendar;
pub mod command;
pub mod config;
pub mod cosmos;
pub mod culture;
pub mod divine;
pub mod economy;
pub mod farming;
pub mod health;
pub mod knowledge;
pub mod nature;
pub mod omens;
pub mod pace;
pub mod par;
pub mod people;
pub mod settlements;
pub mod simulation;
pub mod spatial;
pub mod storage;
#[cfg(test)]
pub(crate) mod test_support;
pub mod transport;
pub mod tribes;
pub mod utils;
pub mod war;
pub mod wildlife;
pub mod wire;
pub mod world_ways;

// Storage keeps its old paths (sim::persistence, sim::serialize).
pub use storage::{persistence, serialize};

pub use adapters::tribes::leanings;
