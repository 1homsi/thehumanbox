//! Sickness, medicine and those who care for the ill.
//!
//! This domain knows nothing of the others. What it needs from them is in `ports`, and
//! `sim::adapters::health` connects the two.

mod disease;
mod medicine;
mod ports;
mod sickness;
mod state;
mod watches;

#[cfg(test)]
mod disease_tests;

pub(crate) use disease::{introduce_disease, spread_disease, DISEASE_STEP};
pub use medicine::{DiseaseKind, Outbreak};
pub(crate) use ports::{Age, Chance, Healing, News, Patients};
pub use sickness::Sickness;
pub use state::Health;
pub(crate) use watches::watch_for_plague;
