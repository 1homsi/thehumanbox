//! What a tribe is: its name, government, era, plans and past.

mod state;
pub use state::{Crowns, Tribes};

pub mod crime;
pub mod customs;
pub mod customs_summary;
pub mod era_branches;
pub mod eras;
pub mod government;
pub mod hard_winters;
pub(crate) mod lineage;
pub(crate) mod milestones;
pub mod nations;
pub(crate) mod politics;
pub mod rulers;
pub mod standing_json;
pub(crate) mod strategy;
pub(crate) mod tribe_chronicle;
pub mod unrest;
pub mod world_milestones;
