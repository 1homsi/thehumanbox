use crate::organism::organism::Organism;
use crate::physics::engine::PhysicsEngine;
use crate::sim::config::{DROUGHT_BASE_PROB, DROUGHT_DURATION, OUTBREAK_BASE_PROB};
use crate::world::{
    grid::{WorldGrid, HEIGHT, WIDTH},
    tiles::{Biome, Tile},
};
use rand::{Rng, RngExt};

mod climate;
#[cfg(test)]
mod climate_tests;
mod disasters;
mod evolution;
mod fallout;
mod heat;
mod ice;
mod lava;
mod log;
#[cfg(test)]
mod tests;
mod weather;

pub use climate::*;
pub use disasters::*;
pub use evolution::*;
pub use fallout::*;
pub use heat::*;
pub use ice::*;
pub use lava::*;
pub use log::*;
pub use weather::*;
