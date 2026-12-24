use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde::{Deserialize, Serialize};

use crate::sim::nature::world_events::push_event;
use crate::sim::people::gear::take_from_the_fallen;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::{Government, LawKind};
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
