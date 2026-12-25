//! Battles, treaties and how tribes stand towards each other.

mod state;
pub use state::War;

pub mod diplomacy;
pub(crate) use diplomacy::Exchange;
pub mod relations;
pub mod vengeance;
pub mod war_weariness;
pub mod warfare;

mod conflict;
pub use conflict::Conflict;
pub(crate) mod ports;
