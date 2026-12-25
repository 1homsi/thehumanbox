use crate::hashing::FxHashMap as HashMap;

/// Faiths, art, festivals, books and burial.
pub struct Culture {
    library_tally: self::library::LibraryTally,
    religions: Vec<self::works::Religion>,
    next_religion_id: u32,
    artworks: Vec<self::works::Artwork>,
    next_artwork_id: u32,
    festivals: Vec<self::works::Festival>,
    next_festival_id: u32,
    books: Vec<self::language_tech::Book>,
    next_book_id: u32,
    /// When each tribe last began a festival (runtime).
    festival_last: HashMap<String, u64>,
    /// Where each tribe gathers this evening (runtime; worked out at dusk).
    evening_places: std::collections::BTreeMap<String, (i32, i32)>,
    /// Where grown people died, waiting for a gravestone (runtime).
    grave_queue: Vec<(String, f32, f32)>,
    /// Where each tribe's cemetery lies (runtime; found again after a load).
    cemeteries: HashMap<String, (i32, i32)>,
    /// When each faith lost its last follower (runtime).
    faith_empty_since: HashMap<String, u64>,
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

impl Culture {
    pub(crate) fn gathering_for(&self, lineage: &str) -> Option<(i32, i32)> {
        self.evening_places.get(lineage).copied()
    }

    pub(crate) fn from_saved(
        faiths: (Vec<works::Religion>, u32),
        art: (Vec<works::Artwork>, u32),
        feasts: (Vec<works::Festival>, u32),
        library: (Vec<language_tech::Book>, u32),
    ) -> Self {
        let (religions, next_religion_id) = faiths;
        let (artworks, next_artwork_id) = art;
        let (festivals, next_festival_id) = feasts;
        let (books, next_book_id) = library;
        Self {
            religions,
            next_religion_id,
            artworks,
            next_artwork_id,
            festivals,
            next_festival_id,
            books,
            next_book_id,
            ..Default::default()
        }
    }
    pub fn religions(&self) -> &[works::Religion] {
        &self.religions
    }
    pub fn artworks(&self) -> &[works::Artwork] {
        &self.artworks
    }
    pub fn books(&self) -> &[language_tech::Book] {
        &self.books
    }
    pub fn festivals(&self) -> &[works::Festival] {
        &self.festivals
    }
    pub(crate) fn next_religion_id(&self) -> u32 {
        self.next_religion_id
    }
    pub(crate) fn next_artwork_id(&self) -> u32 {
        self.next_artwork_id
    }
    pub fn next_book_id(&self) -> u32 {
        self.next_book_id
    }
    pub(crate) fn next_festival_id(&self) -> u32 {
        self.next_festival_id
    }
    pub(crate) fn await_burial(&mut self, person: (String, f32, f32)) {
        if self.grave_queue.len() < 200 {
            self.grave_queue.push(person);
        }
    }
    #[cfg(test)]
    pub(crate) fn forgotten(&self) -> u64 {
        self.library_tally.forgotten
    }
    #[cfg(test)]
    pub(crate) fn sightings(&self) -> u64 {
        self.library_tally.sightings
    }
    pub(crate) fn sighting(&mut self) {
        self.library_tally.sightings += 1;
    }
    pub(crate) fn lost_knowledge(&mut self, name: &str) {
        self.library_tally.forgotten += 1;
        self.library_tally.forgotten_farming += u64::from(name == "agriculture");
    }
    #[cfg(test)]
    pub(crate) fn set_copies(&mut self, i: usize, n: u32) {
        self.books[i].copies = n;
    }
    #[cfg(test)]
    pub(crate) fn reset_festivals(&mut self) {
        self.festival_last.clear();
        self.festivals.clear();
    }
    #[cfg(test)]
    pub(crate) fn reset_faiths(&mut self) {
        self.religions.clear();
    }
    #[cfg(test)]
    pub(crate) fn seed_faith(&mut self, religion: works::Religion) {
        self.religions.push(religion);
    }
    #[cfg(test)]
    pub(crate) fn seed_faith_id(&mut self, id: u32) {
        self.next_religion_id = id;
    }
}

#[path = "arts.rs"]
pub(crate) mod arts;
#[cfg(test)]
#[path = "faith_tests.rs"]
pub(crate) mod faith_tests;
#[path = "festivals.rs"]
pub mod festivals;
#[path = "gatherings.rs"]
pub mod gatherings;
#[path = "graves.rs"]
pub mod graves;
#[path = "heritage.rs"]
mod heritage;
#[path = "language_tech.rs"]
pub mod language_tech;
#[path = "library.rs"]
pub(crate) mod library;
#[path = "religion.rs"]
pub(crate) mod religion;
#[path = "tongues.rs"]
pub(crate) mod tongues;
#[path = "vocabulary.rs"]
pub mod vocabulary;
#[path = "works.rs"]
pub mod works;
pub use heritage::Heritage;
#[path = "ports.rs"]
pub(crate) mod ports;
