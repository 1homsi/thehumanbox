use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use serde::{Deserialize, Serialize};

use super::relations::{self, Diplomacy};
use super::war_weariness::Weariness;
use super::{ports::*, War as Campaigns};
pub(crate) use coalitions::Coalitions;
pub(crate) use councils::Councils;
pub(crate) use march::March;
pub(crate) use parley::Parley;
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
