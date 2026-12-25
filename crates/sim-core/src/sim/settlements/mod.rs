//! Buildings, building sites, towns and the ground they claim.

mod state;
pub(crate) use state::Saved;
pub use state::Settlements;

pub mod building_damage;
pub mod buildings;
pub(crate) mod construction;
mod furniture;
pub(crate) mod homes;
pub(crate) mod infrastructure;
pub mod migration;
pub(crate) mod ports;
pub(crate) mod props;
pub mod refugees;
pub mod snapshots;
pub(crate) mod targets;
pub(crate) mod territory;
pub mod town;
pub mod town_roles;
pub mod vacancy;
pub mod village_stores;
