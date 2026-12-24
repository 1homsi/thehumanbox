use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BookTopic {
    History,
    Philosophy,
    Science,
    Medicine,
    Religion,
    Poetry,
    Law,
    Engineering,
    Geography,
    Mathematics,
    Astronomy,
    Fiction,
    Biography,
    Economics,
    Drama,
}

impl BookTopic {
    pub fn name(self) -> &'static str {
        match self {
            BookTopic::History => "history",
            BookTopic::Philosophy => "philosophy",
            BookTopic::Science => "science",
            BookTopic::Medicine => "medicine",
            BookTopic::Religion => "religion",
            BookTopic::Poetry => "poetry",
            BookTopic::Law => "law",
            BookTopic::Engineering => "engineering",
            BookTopic::Geography => "geography",
            BookTopic::Mathematics => "mathematics",
            BookTopic::Astronomy => "astronomy",
            BookTopic::Fiction => "fiction",
            BookTopic::Biography => "biography",
            BookTopic::Economics => "economics",
            BookTopic::Drama => "drama",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub author_org_id: String,
    pub author_name: String,
    pub written_tick: u64,
    pub lineage_id: String,
    pub topic: BookTopic,
    pub copies: u32,
    /// The discoveries it explains. Empty for books from before they held any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<String>,
    /// The building its copies stand in, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf: Option<u32>,
}

pub const BOOK_TITLE_PREFIX: &[&str] = &[
    "On",
    "The Book of",
    "Of",
    "Notes on",
    "Letters from",
    "Songs of",
    "Tales of",
    "A Treatise on",
    "Reflections upon",
];

pub const BOOK_TITLE_TOPIC: &[&str] = &[
    "the River",
    "the Sky",
    "the Hearth",
    "the Wandering",
    "the Coming",
    "the Long Road",
    "the Stone",
    "the Star",
    "the First Word",
    "the Old Year",
    "the Hunters",
    "the Builders",
    "the Sea",
    "the Mountain",
    "the Forest",
];

pub fn pick_book_title(seed: u64) -> String {
    let p = BOOK_TITLE_PREFIX[(seed % BOOK_TITLE_PREFIX.len() as u64) as usize];
    let t = BOOK_TITLE_TOPIC[((seed / 7) % BOOK_TITLE_TOPIC.len() as u64) as usize];
    format!("{} {}", p, t)
}
