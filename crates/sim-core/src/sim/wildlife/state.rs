use crate::hashing::FxHashMap;
use crate::organism::animal::Animal;
use crate::organism::animal::AnimalKind;

/// Animals and what they do to the land: herds, predators, kills and pasture.
#[derive(Default)]
pub struct Wildlife {
    pub animals: Vec<Animal>,
    /// How wary the game in each patch of land has grown of hunters (see `wary_game`).
    pub(crate) game_wariness: crate::hashing::FxHashMap<(i32, i32), f32>,
    /// Where predators made kills, and what is left of the prey (see `carcasses`).
    pub(crate) carcasses: Vec<crate::sim::wildlife::carcasses::Carcass>,
    /// Where the animals are, while people choose and act. None the rest of the time.
    pub(crate) animals_about: Option<crate::sim::spatial::SpatialIndex>,
    pub(crate) next_animal_id: usize,
    /// Wild animals of each censused kind at the last census (not saved: a
    /// reload takes a fresh census before it announces anything).
    pub(crate) animal_census: Vec<u32>,
    /// How cropped the land is where wild animals graze.
    pub(crate) pasture: crate::sim::wildlife::pasture::Pasture,
    /// Kinds with no wild pair left, and since when.
    pub(crate) wild_gone_since: FxHashMap<AnimalKind, u64>,
}
