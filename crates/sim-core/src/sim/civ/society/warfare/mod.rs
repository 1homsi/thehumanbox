use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde::{Deserialize, Serialize};

use super::government::{Government, LawKind};
use crate::sim::agents::gear::take_from_the_fallen;
use crate::sim::era::Era;
use crate::sim::tech::buildings::{Building, BuildingKind};
use crate::sim::world_events::push_event;
use crate::world::grid::WorldGrid;

mod aggressor;
mod battles;
mod coalitions;
mod councils;
mod march;
mod parley;
mod spawning;
#[cfg(test)]
mod tests;
mod treaties;
mod types;
mod wars;
#[cfg(test)]
pub(crate) mod wars_tests;

pub use battles::*;
pub use spawning::*;
pub use treaties::*;
pub use types::*;
pub use wars::*;
