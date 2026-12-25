use crate::hashing::FxHashMap as HashMap;
use crate::organism::skills::Skill;
use std::collections::VecDeque;

/// What is kept about daily life beyond the people themselves.
#[derive(Default)]
pub struct People {
    /// The craft each tribe is known for (see `tribe_crafts`). Runtime only, worked out daily.
    pub(crate) lineage_crafts: HashMap<String, Skill>,
    /// Whether `lineage_crafts` has been worked out since the world was made or loaded. Runtime only.
    pub(crate) lineage_crafts_ready: bool,
    pub gear_tally: crate::sim::people::gear::GearTally,
    pub(crate) pending_learning: Vec<crate::sim::simulation::organism_tick::PendingLearn>,
    /// Times someone learned a skill by watching kin or a friend work. Runtime only, for reports.
    pub lessons_watched: u64,
    pub(crate) last_witness_tick: u64,
    /// Local campuses by owner during school hours. Rebuilt after loading.
    pub(crate) school_places: std::collections::BTreeMap<crate::intern::Sym, Vec<(i32, i32)>>,
    /// The recently dead, newest last: who died and when (runtime).
    pub(crate) fallen: VecDeque<(String, u64)>,
}
