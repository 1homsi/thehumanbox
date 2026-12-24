use crate::hashing::FxHashMap as HashMap;

/// Faiths, art, festivals, books and burial.
pub struct Culture {
    pub(crate) library_tally: crate::sim::culture::library::LibraryTally,
    pub religions: Vec<crate::sim::culture::works::Religion>,
    pub(crate) next_religion_id: u32,
    pub artworks: Vec<crate::sim::culture::works::Artwork>,
    pub(crate) next_artwork_id: u32,
    pub festivals: Vec<crate::sim::culture::works::Festival>,
    pub(crate) next_festival_id: u32,
    pub books: Vec<crate::sim::culture::language_tech::Book>,
    pub next_book_id: u32,
    /// When each tribe last began a festival (runtime).
    pub(crate) festival_last: HashMap<String, u64>,
    /// Where each tribe gathers this evening (runtime; worked out at dusk).
    pub(crate) evening_places: std::collections::BTreeMap<String, (i32, i32)>,
    /// Where grown people died, waiting for a gravestone (runtime).
    pub(crate) grave_queue: Vec<(String, f32, f32)>,
    /// Where each tribe's cemetery lies (runtime; found again after a load).
    pub(crate) cemeteries: HashMap<String, (i32, i32)>,
    /// When each faith lost its last follower (runtime).
    pub(crate) faith_empty_since: HashMap<String, u64>,
}

impl Default for Culture {
    fn default() -> Self {
        Self {
            library_tally: Default::default(),
            religions: Vec::new(),
            next_religion_id: 1,
            artworks: Vec::new(),
            next_artwork_id: 1,
            festivals: Vec::new(),
            next_festival_id: 1,
            books: Vec::new(),
            next_book_id: 1,
            festival_last: HashMap::default(),
            evening_places: Default::default(),
            grave_queue: Vec::new(),
            cemeteries: HashMap::default(),
            faith_empty_since: HashMap::default(),
        }
    }
}
