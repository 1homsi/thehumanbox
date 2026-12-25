use super::ports::*;
use serde::{Deserialize, Serialize};

mod building;
mod costs;
mod kind;
mod list;
mod profile;
mod slip;
#[cfg(test)]
mod tests;

pub use building::*;
pub use costs::*;
pub use kind::*;
pub use list::*;
pub use profile::*;
pub(crate) use slip::*;

/// Buildings that make electricity.
pub(crate) const POWER_SOURCES: [BuildingKind; 6] = [
    BuildingKind::PowerPlant,
    BuildingKind::FusionPlant,
    BuildingKind::WindFarm,
    BuildingKind::SolarArray,
    BuildingKind::WindTurbine,
    BuildingKind::SolarPanel,
];
