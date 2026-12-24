use std::collections::VecDeque;

/// What is kept about daily life beyond the people themselves.
#[derive(Default)]
pub struct People {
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
