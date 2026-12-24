use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::Simulation;
use rand::RngExt;

mod ceremonies;
mod furniture;
mod inner_life;
mod mood;
mod relationships;
mod sky;
mod witness;

pub(crate) use ceremonies::*;
pub(crate) use furniture::*;
pub(crate) use inner_life::*;
pub(crate) use mood::*;
pub(crate) use relationships::*;
pub(crate) use sky::*;
pub(crate) use witness::*;
