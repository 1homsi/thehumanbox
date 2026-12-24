//! Sickness, medicine and those who care for the ill.

mod state;
pub use state::Health;

pub(crate) mod disease;
#[cfg(test)]
pub(crate) mod disease_tests;
pub mod medicine;
pub(crate) mod watches;
