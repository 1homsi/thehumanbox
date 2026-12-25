use crate::hashing::FxHashMap as HashMap;
use crate::organism::skills::Skill;
use crate::sim::people::gear::GearTally;
use std::collections::VecDeque;

/// What is kept about daily life beyond the people themselves.
#[derive(Default)]
pub struct People {
    /// The craft each tribe is known for (see `tribe_crafts`). Runtime only, worked out daily.
    pub(super) lineage_crafts: HashMap<String, Skill>,
    /// Whether `lineage_crafts` has been worked out since the world was made or loaded. Runtime only.
    pub(super) lineage_crafts_ready: bool,
    pub(super) gear_tally: GearTally,
    pub(super) pending_learning: Vec<PendingLearn>,
    /// Times someone learned a skill by watching kin or a friend work. Runtime only, for reports.
    pub(super) lessons_watched: u64,
    pub(super) last_witness_tick: u64,
    /// Local campuses by owner during school hours. Rebuilt after loading.
    pub(super) school_places: std::collections::BTreeMap<crate::intern::Sym, Vec<(i32, i32)>>,
    /// The recently dead, newest last: who died and when (runtime).
    pub(super) fallen: VecDeque<(String, u64)>,
    /// Living homes, sorted by x then y, for telling empty land from settled.
    pub(super) home_spots: Vec<(i32, i32)>,
    pub(super) home_spots_ok: bool,
}

impl People {
    pub(crate) fn from_saved(fallen: VecDeque<(String, u64)>, last_witness_tick: u64) -> Self {
        Self {
            fallen,
            last_witness_tick,
            ..Default::default()
        }
    }
    pub(crate) fn lineage_crafts(&self) -> &HashMap<String, Skill> {
        &self.lineage_crafts
    }
    #[cfg(test)]
    pub(crate) fn recount_crafts(&mut self) {
        self.lineage_crafts_ready = false;
    }
    #[cfg(test)]
    pub(crate) fn crafts_counted(&self) -> bool {
        self.lineage_crafts_ready
    }
    pub fn gear_tally(&self) -> &GearTally {
        &self.gear_tally
    }
    /// Counts a try at an animal someone came upon.
    pub(crate) fn count_passing(&mut self, armed: bool, caught: bool) {
        let count = &mut self.gear_tally.passing[usize::from(armed)];
        count.tries += 1;
        count.landed += u64::from(caught);
    }
    pub(crate) fn discount_passing_catch(&mut self) {
        self.gear_tally.passing[1].landed -= 1;
    }
    #[cfg(test)]
    pub(crate) fn gear_tally_mut(&mut self) -> &mut GearTally {
        &mut self.gear_tally
    }
    pub fn lessons_watched(&self) -> u64 {
        self.lessons_watched
    }
    pub(crate) fn last_witness_tick(&self) -> u64 {
        self.last_witness_tick
    }
    pub(crate) fn learn_later(&mut self, lesson: PendingLearn) {
        self.pending_learning.push(lesson);
    }
    pub(crate) fn take_pending_learning(&mut self) -> Vec<PendingLearn> {
        std::mem::take(&mut self.pending_learning)
    }
    pub(crate) fn fallen(&self) -> &VecDeque<(String, u64)> {
        &self.fallen
    }
    /// Remember who died and when, for the last few dozen deaths.
    pub(crate) fn remember_fallen(&mut self, id: String, tick: u64) {
        self.fallen.push_back((id, tick));
        while self.fallen.len() > 96 {
            self.fallen.pop_front();
        }
    }
    pub(crate) fn forget_fallen(&mut self, id: &str) {
        self.fallen.retain(|(fallen, _)| fallen != id);
    }
    /// Homes have moved, so `home_spots` is worked out again when next needed.
    pub(crate) fn forget_homes(&mut self) {
        self.home_spots_ok = false;
    }
}

/// Something someone did and how it went, still to be learned from.
pub(crate) struct PendingLearn {
    pub idx: usize,
    pub perception: String,
    pub action: usize,
    pub reward: f32,
    pub succeeded: bool,
    pub terminal: bool,
    pub night: bool,
    pub animal_near: bool,
}
