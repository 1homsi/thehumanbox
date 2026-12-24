use crate::hashing::FxHashMap as HashMap;

/// The player as a god: prayers, wards, goals and the powers that need rest.
#[derive(Default)]
pub struct Divine {
    /// The gods' wards over the land (see `civ::wards`).
    pub(crate) wards: Vec<crate::sim::divine::wards::Ward>,
    /// Prayers tribes send the player, and the faith answering them earns.
    pub prayers: crate::sim::divine::prayers::PrayerState,
    /// What the command in progress reported about itself (see `command/outcome.rs`). Runtime only.
    pub(crate) command_report: Option<crate::sim::command::outcome::Report>,
    /// The player's goals, difficulty and whether the world is lost (saved).
    pub(crate) goals: crate::sim::divine::goals::GoalBook,
    /// When each tribe last had someone raised from the dead (runtime).
    pub(crate) revive_cooldown: HashMap<String, u64>,
    /// When each tribe was last taught by the gods (runtime).
    pub(crate) teach_cooldown: HashMap<String, u64>,
    pub(crate) world_mods: crate::sim::command::world_mods::WorldMods,
}
