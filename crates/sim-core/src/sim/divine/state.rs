use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldMod {
    pub raw: String,
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldMods {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub mods: Vec<WorldMod>,
}

impl WorldMods {
    pub fn is_empty(&self) -> bool {
        self.mods.is_empty()
    }
}

/// A handler's own note on what it did. `code` is a fixed word the client maps to a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub code: &'static str,
    pub count: u32,
    pub name: Option<String>,
    /// Buildings a disaster damaged or destroyed, told beside whom it killed or hurt.
    pub buildings: u32,
    pub tribe: Option<String>,
    pub homes: bool,
    /// Faith the tribe paid for it (see `favours`).
    pub faith: u32,
}

use crate::hashing::FxHashMap as HashMap;

/// The player as a god: prayers, wards, goals and the powers that need rest.
#[derive(Default)]
pub struct Divine {
    /// The gods' wards over the land (see `civ::wards`).
    wards: Vec<wards::Ward>,
    /// Prayers tribes send the player, and the faith answering them earns.
    prayers: prayers::PrayerState,
    /// The gifts tribes were given and are waiting for (see `boons`).
    boons: boons::BoonBook,
    /// What the command in progress reported about itself (see `command/outcome.rs`). Runtime only.
    command_report: Option<Report>,
    /// The player's goals, difficulty and whether the world is lost (saved).
    goals: goals::GoalBook,
    /// When each tribe last had someone raised from the dead (runtime).
    revive_cooldown: HashMap<String, u64>,
    /// When each tribe was last taught by the gods (runtime).
    teach_cooldown: HashMap<String, u64>,
    world_mods: WorldMods,
    /// Tribes on the brink, whom the world has warned about (see `peril`). Runtime only.
    perils: HashMap<String, peril::Peril>,
    /// Each tribe's recent dead and their causes. Runtime only.
    recent_deaths: ports::Deaths,
}

impl Divine {
    pub(crate) fn from_saved(
        wards: Vec<wards::Ward>,
        prayers: prayers::PrayerState,
        goals: goals::GoalBook,
        world_mods: WorldMods,
        boons: boons::BoonBook,
    ) -> Self {
        Self {
            wards,
            prayers,
            boons,
            goals,
            world_mods,
            ..Default::default()
        }
    }
    pub fn prayers(&self) -> &prayers::PrayerState {
        &self.prayers
    }
    pub fn boons(&self) -> &boons::BoonBook {
        &self.boons
    }
    #[cfg(test)]
    pub(crate) fn set_faith(&mut self, lineage: String, value: i32) {
        self.prayers.faith.insert(lineage, value);
    }
    pub(crate) fn perils(&self) -> &HashMap<String, peril::Peril> {
        &self.perils
    }
    pub(crate) fn perils_mut(&mut self) -> &mut HashMap<String, peril::Peril> {
        &mut self.perils
    }
    pub(crate) fn recent_deaths(&self) -> &ports::Deaths {
        &self.recent_deaths
    }
    pub(crate) fn recent_deaths_mut(&mut self) -> &mut ports::Deaths {
        &mut self.recent_deaths
    }
    pub(crate) fn lift_warning(&mut self, tribe: &str) {
        self.perils.swap_remove(tribe);
    }
    pub(crate) fn wards(&self) -> &[wards::Ward] {
        &self.wards
    }
    pub(crate) fn goals(&self) -> &goals::GoalBook {
        &self.goals
    }
    pub(crate) fn mods(&self) -> &WorldMods {
        &self.world_mods
    }
    pub(crate) fn set_mods(&mut self, mods: WorldMods) {
        self.world_mods = mods;
    }
    pub(crate) fn record(&mut self, report: Report) {
        self.command_report = Some(report);
    }
    pub(crate) fn report_mut(&mut self) -> Option<&mut Report> {
        self.command_report.as_mut()
    }
    pub(crate) fn reported(&self) -> bool {
        self.command_report.is_some()
    }
    pub(crate) fn take_report(&mut self) -> Option<Report> {
        self.command_report.take()
    }
}
